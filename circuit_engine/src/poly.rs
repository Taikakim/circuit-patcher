//! Several voices of one patch. Every voice is an `Engine` with its own part values; circuits outside feedback loops are taken out of
//! the engines and solved for all voices of a team together (`circuit::bank`). Eight voices are two teams of four, the second on
//! a helper thread if that one gets to it in time: voices have nothing to do with each other, so a whole stretch of audio can be
//! handed over at once.
use crate::blocks::{control::Clock, stage::Stage};
use crate::circuit::{
    bank::{bank, Voices},
    Spread,
};
use crate::engine::{Detail, Down, Engine, Up};
use crate::patch::Patch;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, Ordering::*};
use std::sync::Arc;

pub const COUNTS: [usize; 4] = [1, 2, 4, 8];
/// Copies of every voice, side by side between left and right, each with its own settings.
pub const COPIES: [usize; 3] = [1, 2, 4];
/// Longest stretch `render` does in one go.
pub const LONGEST: usize = 1024;
const TEAM: usize = 4;
/// Can this processor run eight voices as one group?
pub fn takes_eight() -> bool {
    use crate::circuit::bank::Level;
    Level::best() == Level::Avx512
}
const WORTH_SHARING: usize = 16; // samples; waking a thread takes some microseconds

/// What the player sets per voice.
#[derive(Clone, Copy, Default)]
pub struct Key {
    pub pitch: f64, // volts
    pub gate: bool,
    pub velocity: f64,
    /// Keep the gate down for one sample first, so that a new note starts anew.
    pub gap: bool,
    /// Start the envelopes anew although the key before is still down.
    pub strike: bool,
}

struct Shared {
    node: usize,
    bank: Box<dyn Voices>,
    x: Vec<f64>,
    y: Vec<f64>,
    k: Vec<f64>, // knobs of all voices, for when they stand apart
    /// after a change of model: what its outputs jumped by, and how much of that is left
    off: Vec<f64>,
    fade: f64,
    hold: usize, // steps for which the output stays where it was, while the new circuit settles
}
const HOLD_S: f64 = 0.001;
const FADE_S: f64 = 0.005;

/// Notices when there is nothing left to hear, so that a team can stop computing. Three seconds, because an echo may come back after most of one.
#[derive(Default)]
struct Nap {
    asleep: bool,
    level: f64, // fades the sound out before sleep, and in again
    low: [f64; 2], // left and right
    high: [f64; 2],
    done: usize, // samples of the current window
    swings: [f64; WINDOWS],
    quiet: usize, // windows in a row without anything going in
}
const WINDOWS: usize = 6;
const WINDOW_S: f64 = 0.5;
const SILENT_V: f64 = 3e-4; // peak to peak; 10 V is full scale
/// Delay chips and tape hiss for ever. That counts as nothing too, if it is soft and has stopped getting softer.
const HISS_V: f64 = 0.06;
const STEADY: f64 = 1.6;
const HEARD: f64 = 1e-5; // what has to come in to count, 1.0 = full scale

impl Nap {
    fn new() -> Nap {
        Nap { level: 1.0, ..Nap::default() }
    }
    fn stir(&mut self) {
        (self.asleep, self.done, self.quiet) = (false, 0, 0);
    }
    fn is_deep(&self) -> bool {
        self.asleep && self.level == 0.0
    }
    fn listen(&mut self, out: &mut [f64], mut right: Option<&mut [f64]>, rate: f64) {
        for (i, v) in out.iter_mut().enumerate() {
            let now = [*v, right.as_ref().map_or(*v, |r| r[i])];
            if !self.asleep {
                if self.done == 0 {
                    (self.low, self.high) = (now, now);
                }
                for (c, v) in now.into_iter().enumerate() {
                    (self.low[c], self.high[c]) = (self.low[c].min(v), self.high[c].max(v));
                }
                self.done += 1;
                if self.done as f64 >= WINDOW_S * rate {
                    self.done = 0;
                    self.swings.rotate_left(1);
                    self.swings[WINDOWS - 1] = (self.high[0] - self.low[0]).max(self.high[1] - self.low[1]);
                    self.quiet += 1;
                    let (least, most) = self.swings.iter().fold((f64::MAX, 0.0f64), |s, v| (s.0.min(*v), s.1.max(*v)));
                    self.asleep = self.quiet >= WINDOWS && (most < SILENT_V || (most < HISS_V && most < STEADY * least));
                }
            }
            let step = if self.asleep { -1.0 / (0.3 * rate) } else { 1.0 / (0.005 * rate) };
            self.level = (self.level + step).clamp(0.0, 1.0);
            *v *= self.level;
            if let Some(r) = &mut right {
                r[i] *= self.level;
            }
        }
    }
}

/// What a team needs besides, to play in stereo.
struct Wide {
    down: Down,
    out: Vec<f64>,
    /// Where each stands at full spread, -1 = left; and what to multiply all with.
    places: Vec<f64>,
    level: Level,
    /// How far apart they stand, 0 to 1: where it is going, and where it is now (it glides, so that it can be swept).
    spread: [f64; 2],
    /// per voice: how loud it is left and right, and how much of the right side it hears
    gain: Vec<[f64; 2]>,
    hears: Vec<f64>,
    ear: Option<Up>,
    heard: Vec<f64>,
}

/// Copies share the loudness of one and hear the side they stand on. Voices are as loud as in the middle and hear both sides alike.
#[derive(Clone, Copy, PartialEq)]
enum Level {
    Copies(usize),
    Voices,
}

/// Where voice `i` of `n` stands at full spread. Voices are taken in turn, so neighbours stand on opposite sides: the notes of an arpeggio jump about, and any
/// few of them are about as loud left as right.
fn seat(i: usize, n: usize) -> f64 {
    let from_outside = [0, 2, 1, 3][i / 2 % 4].min((n / 2).max(1) - 1);
    let far = 1.0 - 2.0 * if n == 4 { i / 2 } else { from_outside } as f64 / (n - 1) as f64;
    if i % 2 == 0 { -far } else { far }
}

impl Wide {
    fn place(&mut self) {
        let raw = |i: usize| {
            let at = self.spread[1] * self.places[i];
            ([(1.0 - at).min(1.0), (1.0 + at).min(1.0)], if self.level == Level::Voices { 0.5 } else { 0.5 + 0.5 * at })
        };
        let all = match self.level {
            Level::Copies(n) => (0..n).map(|i| raw(i).0[0].powi(2)).sum::<f64>().sqrt(), // as loud as one, if they are out of step
            Level::Voices => 1.0,
        };
        for i in 0..self.gain.len() {
            let (gain, hears) = raw(i);
            (self.gain[i], self.hears[i]) = (gain.map(|g| g / all), hears);
        }
    }
    fn glide(&mut self, rate: f64) {
        let [to, now] = self.spread;
        if to != now {
            let next = now + (to - now) / (0.01 * rate);
            self.spread[1] = if (to - next).abs() < 1e-6 { to } else { next };
            self.place();
        }
    }
}

struct Team {
    nap: Nap,
    rate: f64,
    voices: Vec<Engine>,
    keys: Vec<Key>, // `copies` voices one after the other have one key
    copies: usize,
    /// the blocks that hear their copies
    meet: Vec<usize>,
    wide: Option<Wide>,
    tune: Vec<f64>,
    bend: f64,
    /// Do the voices' knobs differ? Set by `set_knob_of`.
    apart: bool,
    /// per group: which of `shared` it is, if any
    banks: Vec<Option<usize>>,
    shared: Vec<Shared>,
    down: Down,
    os: usize,
    ear: Option<Up>, // if the patch uses the audio input
    heard: Vec<f64>,
    out: Vec<f64>,
    n: usize,
}

impl Team {
    fn step(&mut self) {
        self.voices.iter_mut().for_each(Engine::glide);
        for (g, bank) in self.banks.iter().enumerate() {
            let Some(b) = bank.map(|i| &mut self.shared[i]) else {
                self.voices.iter_mut().for_each(|v| v.run_group(g));
                continue;
            };
            let w = self.voices.len();
            let (ni, no) = (b.x.len() / w, b.y.len() / w);
            for (i, v) in self.voices.iter_mut().enumerate() {
                v.gather(b.node);
                b.x[i * ni..][..ni].copy_from_slice(&v.nodes[b.node].in_buf);
            }
            if self.apart {
                let nk = b.k.len() / w;
                self.voices.iter().enumerate().for_each(|(i, v)| b.k[i * nk..][..nk].copy_from_slice(&v.nodes[b.node].knobs));
                b.bank.eval(&b.x, &b.k, &mut b.y);
            } else {
                b.bank.eval(&b.x, &self.voices[0].nodes[b.node].knobs, &mut b.y);
            }
            b.bank.commit();
            if b.fade > 0.0 {
                for (i, v) in self.voices.iter().enumerate() {
                    for o in 0..no {
                        let (y, off) = (&mut b.y[i * no + o], &mut b.off[i * no + o]);
                        if b.hold > 0 {
                            *off = v.slots[v.nodes[b.node].out_at + o] - *y;
                        }
                        *y += *off * b.fade;
                    }
                }
                if b.hold > 0 {
                    b.hold -= 1;
                } else {
                    b.fade = if b.fade < 1e-4 { 0.0 } else { b.fade * (1.0 - 1.0 / (FADE_S * self.rate * self.os as f64)) };
                }
            }
            for (i, v) in self.voices.iter_mut().enumerate() {
                let at = v.nodes[b.node].out_at;
                v.slots[at..at + no].copy_from_slice(&b.y[i * no..][..no]);
            }
        }
        for &n in &self.meet {
            for copies in self.voices.chunks_mut(self.copies) {
                let all = copies.iter().map(|v| v.nodes[n].block.says()[0]).sum::<f64>() / copies.len() as f64;
                let mut before = copies[copies.len() - 1].nodes[n].block.says()[1];
                for (i, v) in copies.iter_mut().enumerate() {
                    let b = &mut v.nodes[n].block;
                    let own = b.says()[1];
                    b.told(i, all, before);
                    before = own;
                }
            }
        }
        match &mut self.wide {
            Some(w) => {
                let two = self.voices.iter().zip(&w.gain).fold([0.0; 2], |s, (v, g)| std::array::from_fn(|c| s[c] + g[c] * v.slots[v.out]));
                self.down.push(two[0]);
                w.down.push(two[1]);
            }
            None => self.down.push(self.voices.iter().map(|v| v.slots[v.out]).sum()),
        }
    }

    /// `n` samples into `out`. `look` gets the voltages inside one block of one voice after every sample.
    fn render(&mut self, mut look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>) {
        let busy = look.is_some() || self.keys.iter().any(|k| k.gate || k.gap || k.strike) || (self.ear.is_some() && self.heard[..self.n].iter().chain(self.wide.iter().flat_map(|w| &w.heard[..self.n])).any(|v| v.abs() > HEARD));
        if busy {
            self.nap.stir();
        }
        if self.nap.is_deep() {
            self.heard[..self.n].fill(0.0);
            self.out[..self.n].fill(0.0);
            if let Some(w) = &mut self.wide {
                w.heard[..self.n].fill(0.0);
                w.out[..self.n].fill(0.0);
            }
            return;
        }
        if self.apart {
            let (first, others) = self.voices.split_first().unwrap();
            self.apart = !others.iter().all(|v| v.stands_like(first));
        }
        for i in 0..self.n {
            if let Some(w) = &mut self.wide {
                w.glide(self.rate);
            }
            for ((voices, k), tune) in self.voices.chunks_mut(self.copies).zip(&mut self.keys).zip(self.tune.chunks(self.copies)) {
                let (strike, gap) = (std::mem::take(&mut k.strike), std::mem::take(&mut k.gap));
                for (v, t) in voices.iter_mut().zip(tune) {
                    v.set_bend(self.bend + t);
                    if strike {
                        v.strike();
                    }
                    v.set_host(k.pitch, k.gate && !gap, k.velocity);
                }
            }
            if let Some(up) = &mut self.ear {
                up.push(std::mem::take(&mut self.heard[i]));
            }
            if let Some((up, heard)) = self.wide.as_mut().and_then(|w| Some((w.ear.as_mut()?, &mut w.heard))) {
                up.push(std::mem::take(&mut heard[i]));
            }
            for o in 0..self.os {
                if let Some(up) = &self.ear {
                    let x = up.out(o);
                    match self.wide.as_ref().and_then(|w| Some((w.ear.as_ref()?.out(o), &w.hears))) {
                        Some((right, share)) => self.voices.iter_mut().zip(share).for_each(|(v, s)| v.hear(x + s * (right - x))),
                        None => self.voices.iter_mut().for_each(|v| v.hear(x)),
                    }
                }
                self.step();
            }
            self.out[i] = self.down.out();
            let right = self.wide.as_mut().map_or(0.0, |w| {
                w.out[i] = w.down.out();
                w.out[i]
            });
            if !(self.out[i] + right).is_finite() {
                self.reset();
                self.out[i] = 0.0;
                self.wide.iter_mut().for_each(|w| w.out[i] = 0.0);
            }
            if let Some((voice, block, f)) = &mut look {
                f(self.inside(*voice, *block));
            }
        }
        self.nap.listen(&mut self.out[..self.n], self.wide.as_mut().map(|w| &mut w.out[..self.n]), self.rate);
    }

    /// Nothing for a circuit that runs as Draft or HQ: its nodes are not those of the drawing.
    fn inside(&mut self, voice: usize, block: usize) -> &[f64] {
        if self.voices[0].nodes.get(block).is_some_and(|n| n.stage != Stage::Normal) {
            return &[];
        }
        match self.shared.iter_mut().find(|s| s.node == block) {
            Some(s) => s.bank.state(voice).0,
            None => self.voices[voice].taps(block),
        }
    }

    fn reset(&mut self) {
        self.voices.iter_mut().for_each(Engine::reset);
        self.shared.iter_mut().for_each(|s| s.bank.reset());
        self.down.hist.fill(0.0);
        self.ear.iter_mut().for_each(Up::reset);
        if let Some(w) = &mut self.wide {
            w.down.hist.fill(0.0);
            w.ear.iter_mut().for_each(Up::reset);
        }
        self.nap = Nap::new();
    }

    fn adopt(&mut self, old: &mut Team, same_parts: bool) {
        for s in &mut self.shared {
            let me = &self.voices[0].nodes[s.node];
            let Some(o) = old.shared.iter_mut().find(|o| { let n = &old.voices[0].nodes[o.node]; (&n.id, &n.kind) == (&me.id, &me.kind) }) else { continue };
            if me.stage != old.voices[0].nodes[o.node].stage {
                (s.fade, s.hold) = (1.0, (HOLD_S * self.rate * self.os as f64) as usize); // another circuit inside: it starts from rest
            } else if same_parts && old.voices[0].nodes[o.node].bom == me.bom {
                std::mem::swap(&mut s.bank, &mut o.bank);
            } else {
                s.bank.take_state(&mut *o.bank);
            }
        }
        for (v, o) in self.voices.iter_mut().zip(&mut old.voices) {
            v.adopt(o);
        }
        self.keys.copy_from_slice(&old.keys);
        self.bend = old.bend;
        self.apart |= old.apart;
        self.down.follow(&old.down);
        if let (Some(new), Some(old)) = (&mut self.ear, &old.ear) {
            new.follow(old);
        }
        if let (Some(new), Some(old)) = (&mut self.wide, &old.wide) {
            new.down.follow(&old.down);
            new.spread[1] = old.spread[1];
            new.place();
            if let (Some(new), Some(old)) = (&mut new.ear, &old.ear) {
                new.follow(old);
            }
        }
    }
}

pub struct Poly {
    teams: Vec<Team>,
    size: usize, // voices per team
    rate: (f64, usize),
    spread: Spread,
    copies: usize,
    helpers: Vec<Helper>, // one for every team but the first
}

impl Poly {
    /// Allocates and starts threads; call it off the audio thread.
    pub fn build(patch: &Patch, sample_rate: f64, oversample: usize, voices: usize, spread: &Spread) -> Result<Poly, String> {
        Self::build_at(patch, sample_rate, oversample, voices, spread, Detail::default())
    }
    /// `build` with other models of the circuits.
    pub fn build_at(patch: &Patch, sample_rate: f64, oversample: usize, voices: usize, spread: &Spread, detail: Detail) -> Result<Poly, String> {
        Self::build_copies(std::slice::from_ref(patch), 0.0, sample_rate, oversample, voices, spread, detail)
    }
    /// Every voice as often as there are patches, which differ in their settings only. They stand side by side: `width` 0 = all in the middle, 1 = the first one
    /// all left, the last one all right. With a single patch it is the voices that stand apart (`seat`).
    pub fn build_copies(patches: &[Patch], width: f64, sample_rate: f64, oversample: usize, voices: usize, spread: &Spread, detail: Detail) -> Result<Poly, String> {
        let copies = patches.len();
        if !COUNTS.contains(&voices) {
            return Err(format!("{voices} voices are not possible: choose 1, 2, 4 or 8"));
        }
        if !COPIES.contains(&copies) {
            return Err(format!("{copies} copies are not possible: choose 1, 2 or 4"));
        }
        let voices = voices * copies;
        // finding each voice's resting point is most of the work
        let mut built: Vec<_> = std::thread::scope(|s| {
            let all: Vec<_> = (0..voices).map(|v| s.spawn(move || Engine::build_voice(&patches[v % copies], sample_rate, oversample, v, spread, detail))).collect();
            all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("a voice could not be built".into()))).collect::<Result<_, String>>()
        })?;
        let (count, size) = (voices, voices.min(if detail.one_thread && takes_eight() { 2 * TEAM } else { TEAM }));
        let mut teams = Vec::new();
        for t in 0..voices / size {
            let (voices, mut circuits): (Vec<Engine>, Vec<_>) = built.drain(..size).unzip();
            let mut shared = Vec::new();
            for _ in 0..circuits[0].len() {
                let (nodes, lanes): (Vec<usize>, Vec<_>) = circuits.iter_mut().map(|c| c.remove(0)).unzip();
                let n = &voices[0].nodes[nodes[0]];
                shared.push(Shared { node: nodes[0], bank: bank(lanes), x: vec![0.0; size * n.in_buf.len()], y: vec![0.0; size * n.n_out], k: vec![0.0; size * n.knobs.len()], off: vec![0.0; size * n.n_out], fade: 0.0, hold: 0 });
            }
            let banks = voices[0].groups.iter().map(|g| shared.iter().position(|s| g.nodes == [s.node])).collect();
            let tune = (0..size).map(|v| spread.tuning / 1200.0 * spread.draw(t * size + v, "", "tuning")).collect();
            let ear = voices[0].listens().then(|| Up::new(oversample.max(1)));
            let wide = (count > 1).then(|| {
                let side = |i: usize| if copies > 1 { 2.0 * (i % copies) as f64 / (copies - 1) as f64 - 1.0 } else { seat(t * size + i, count) };
                let mut w = Wide {
                    places: (0..size).map(side).collect(), level: if copies > 1 { Level::Copies(copies) } else { Level::Voices },
                    down: Down::new(oversample.max(1)), out: vec![0.0; LONGEST], spread: [width.clamp(0.0, 1.0); 2], gain: vec![[0.0; 2]; size], hears: vec![0.0; size],
                    ear: ear.is_some().then(|| Up::new(oversample.max(1))), heard: vec![0.0; LONGEST],
                };
                w.place();
                w
            });
            let meet = voices[0].nodes.iter().enumerate().filter(|(_, n)| crate::blocks::meets(&n.kind)).map(|(i, _)| i).collect();
            teams.push(Team { meet, nap: Nap::new(), rate: sample_rate, ear, heard: vec![0.0; LONGEST], voices, keys: vec![Key::default(); size / copies], copies, wide, tune, bend: 0.0, apart: copies > 1, banks, shared, down: Down::new(oversample.max(1)), os: oversample.max(1), out: vec![0.0; LONGEST], n: 0 });
        }
        let helpers = (1..teams.len()).map(|_| Helper::new()).collect();
        Ok(Poly { teams, size, rate: (sample_rate, oversample), spread: *spread, copies, helpers })
    }

    /// How many keys can sound at once.
    pub fn voices(&self) -> usize {
        self.teams.len() * self.size / self.copies
    }
    /// Copies of each. The functions for "one voice" count all copies of the first voice, then those of the second...
    pub fn copies(&self) -> usize {
        self.copies
    }
    /// Can left and right differ?
    pub fn wide(&self) -> bool {
        self.teams[0].wide.is_some()
    }
    pub fn key(&mut self, voice: usize) -> &mut Key {
        let keys = self.size / self.copies;
        &mut self.teams[voice / keys].keys[voice % keys]
    }
    pub fn set_bend(&mut self, volts: f64) {
        self.teams.iter_mut().for_each(|t| t.bend = volts);
    }
    pub fn set_tempo(&mut self, bpm: f64) {
        self.engines().for_each(|e| e.set_tempo(bpm));
    }
    pub fn latency(&self) -> u32 {
        self.teams[0].ear.as_ref().map_or(self.teams[0].down.latency(), Up::latency)
    }
    /// What it would be with another oversampling.
    pub fn latency_at(&self, oversample: usize) -> u32 {
        if self.teams[0].ear.is_some() { Up::new(oversample.max(1)).latency() } else { Down::new(oversample.max(1)).latency() }
    }
    pub fn knob_index(&self, block: &str, knob: &str) -> Option<(usize, usize)> {
        self.teams[0].voices[0].knob_index(block, knob)
    }
    pub fn set_knob(&mut self, at: (usize, usize), value: f64) {
        self.turn(|e| e.set_knob(at, value));
    }
    pub fn set_cable(&mut self, index: usize, amount: f64) {
        self.turn(|e| e.set_cable(index, amount));
    }
    /// 0 = all copies (or voices, without copies) in the middle, 1 = from the far left to the far right.
    pub fn set_spread(&mut self, to: f64) {
        self.teams.iter_mut().flat_map(|t| &mut t.wide).for_each(|w| w.spread[0] = to.clamp(0.0, 1.0));
    }
    /// One voice's knob, as when the host moves it for that note only. `now` = no gliding, for a note that is just beginning.
    pub fn set_knob_of(&mut self, voice: usize, at: (usize, usize), value: f64, now: bool) {
        self.turn_one(voice, |e| e.set_knob(at, value), now.then_some(|e: &mut Engine| e.jump_knob(at)));
    }
    pub fn set_cable_of(&mut self, voice: usize, index: usize, amount: f64, now: bool) {
        self.turn_one(voice, |e| e.set_cable(index, amount), now.then_some(|e: &mut Engine| e.jump_cable(index)));
    }
    fn turn_one(&mut self, voice: usize, f: impl Fn(&mut Engine) -> bool, jump: Option<impl Fn(&mut Engine)>) {
        let t = &mut self.teams[voice / self.size];
        let e = &mut t.voices[voice % self.size];
        if f(e) {
            t.nap.stir();
            t.apart = true;
        }
        if let Some(jump) = jump {
            jump(e);
            t.apart = true;
        }
    }
    /// A knob that moves may make a sound, so it wakes everybody.
    fn turn(&mut self, f: impl Fn(&mut Engine) -> bool) {
        for t in &mut self.teams {
            if t.voices.iter_mut().fold(false, |any, e| f(e) | any) {
                t.nap.stir();
            }
        }
    }
    /// How many voices are being computed: none when there is nothing to hear.
    pub fn awake(&self) -> usize {
        self.teams.iter().filter(|t| !t.nap.is_deep()).count() * self.size
    }
    fn engines(&mut self) -> impl Iterator<Item = &mut Engine> {
        self.teams.iter_mut().flat_map(|t| &mut t.voices)
    }
    /// Samples on which a feedback loop or a circuit did not settle.
    pub fn troubles(&self) -> u64 {
        self.teams.iter().map(|t| t.voices.iter().map(|v| v.unsettled + v.block_failures()).sum::<u64>() + t.shared.iter().map(|s| s.bank.failures()).sum::<u64>()).sum()
    }
    pub fn reset(&mut self) {
        for t in &mut self.teams {
            t.reset();
            t.keys.fill(Key::default());
        }
    }

    /// A voice about to start takes over the place in the pattern from another one (sequencer, "carry on").
    pub fn join(&mut self, voice: usize, from: usize) {
        let clock = |e: &Engine| -> Option<Clock> { e.nodes[e.host?].block.clock() };
        for c in 0..self.copies {
            let (voice, from) = (voice * self.copies + c, from * self.copies + c);
            let Some(c) = clock(&self.teams[from / self.size].voices[from % self.size]) else { return };
            let e = &mut self.teams[voice / self.size].voices[voice % self.size];
            if let Some(h) = e.host {
                e.nodes[h].block.join(c);
            }
        }
    }

    /// As `Engine::adopt`. Also false if the number of voices differs, or how they are grouped.
    pub fn adopt(&mut self, old: &mut Poly) -> bool {
        if self.rate != old.rate || (self.voices(), self.copies, self.size) != (old.voices(), old.copies, old.size) {
            return false;
        }
        let same = self.spread == old.spread;
        for (t, o) in self.teams.iter_mut().zip(&mut old.teams) {
            t.adopt(o, same);
        }
        true
    }

    /// What comes in during the next `render`, 1.0 = full scale; as long as that will be. Without it a patch hears silence.
    pub fn hear(&mut self, x: &[f32]) {
        self.hear_both(x, x);
    }
    /// Copies hear the side they stand on, voices without copies the middle, a single voice only the left.
    pub fn hear_both(&mut self, left: &[f32], right: &[f32]) {
        let take = |to: &mut Vec<f64>, x: &[f32]| to.iter_mut().zip(x).for_each(|(a, b)| *a = if b.is_finite() { *b as f64 } else { 0.0 });
        for t in self.teams.iter_mut().filter(|t| t.ear.is_some()) {
            take(&mut t.heard, left);
            t.wide.iter_mut().for_each(|w| take(&mut w.heard, right));
        }
    }

    /// Up to `LONGEST` samples in volts, all voices added up. `look` = (voice, block, what to do with the voltages inside it).
    pub fn render(&mut self, out: &mut [f64], look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>) {
        self.run(out.len(), look);
        out.fill(0.0);
        for t in &self.teams {
            let half = if t.wide.is_some() { 0.5 } else { 1.0 };
            out.iter_mut().zip(&t.out).for_each(|(o, v)| *o += half * v);
            t.wide.iter().for_each(|w| out.iter_mut().zip(&w.out).for_each(|(o, v)| *o += half * v));
        }
    }
    /// The same in stereo.
    pub fn render_both(&mut self, left: &mut [f64], right: &mut [f64], look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>) {
        self.run(left.len(), look);
        left.fill(0.0);
        right.fill(0.0);
        for t in &self.teams {
            left.iter_mut().zip(&t.out).for_each(|(o, v)| *o += v);
            right.iter_mut().zip(t.wide.as_ref().map_or(&t.out, |w| &w.out)).for_each(|(o, v)| *o += v);
        }
    }
    fn run(&mut self, n: usize, look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>) {
        assert!(n <= LONGEST);
        self.teams.iter_mut().for_each(|t| t.n = n);
        let watched = look.as_ref().map_or(0, |l| l.0 / self.size);
        let look = look.map(|(v, b, f)| (v % self.size, b, f));
        let (before, rest) = self.teams.split_at_mut(watched);
        let (mine, after) = rest.split_first_mut().unwrap();
        let free = mine.nap.is_deep(); // then this thread has time for another team, and no helper need be woken for that one
        together(mine, look, &mut before.iter_mut().chain(after), &self.helpers, free);
    }

    /// Stretches the helper thread took over, for tests.
    pub fn helped(&self) -> u64 {
        self.helpers.iter().map(|h| h.job.helped.load(Relaxed)).sum()
    }
}

/// `mine` on this thread, the others on a helper each. Teams that are asleep need nobody.
fn together<'a>(mine: &mut Team, look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>, others: &mut dyn Iterator<Item = &'a mut Team>, helpers: &[Helper], free: bool) {
    let Some(team) = others.next() else { return mine.render(look) };
    match helpers.split_first() {
        Some((h, more)) if !free && !team.nap.is_deep() && team.n >= WORTH_SHARING => h.share(team, || together(mine, look, others, more, free)),
        _ => {
            let free = free && team.nap.is_deep();
            together(mine, look, others, helpers, free);
            team.render(None);
        }
    }
}

const NOTHING: u8 = 0;
const OFFERED: u8 = 1;
const TAKEN: u8 = 2;
const DONE: u8 = 3;

struct Job {
    state: AtomicU8,
    team: AtomicPtr<Team>,
    quit: AtomicBool,
    helped: std::sync::atomic::AtomicU64,
    float: std::sync::atomic::AtomicU32,
}
struct Helper {
    job: Arc<Job>,
    thread: Option<std::thread::JoinHandle<()>>,
    promoted: AtomicBool,
}

impl Helper {
    fn new() -> Helper {
        let job = Arc::new(Job { state: NOTHING.into(), team: AtomicPtr::new(std::ptr::null_mut()), quit: false.into(), helped: 0.into(), float: 0.into() });
        let j = job.clone();
        let thread = std::thread::Builder::new().name("voices".into()).spawn(move || loop {
            std::thread::park();
            if j.quit.load(Acquire) {
                return;
            }
            if j.state.compare_exchange(OFFERED, TAKEN, AcqRel, Relaxed).is_ok() {
                struct Finish<'a>(&'a AtomicU8);
                impl Drop for Finish<'_> {
                    fn drop(&mut self) {
                        self.0.store(DONE, Release);
                    }
                }
                let _done = Finish(&j.state);
                float_mode(Some(j.float.load(Relaxed)));
                // SAFETY: `share` lends the team until the state is DONE, and touches it itself only if the offer was still open
                unsafe { (*j.team.load(Relaxed)).render(None) };
                j.helped.fetch_add(1, Relaxed);
            }
        });
        Helper { job, thread: thread.ok(), promoted: false.into() } // without a thread, `share` does it all
    }

    /// Run `mine` here and `team` on the helper, or here too if the helper has not got to it by then. No locks, no allocation.
    fn share(&self, team: &mut Team, mine: impl FnOnce()) {
        let Some(t) = &self.thread else {
            mine();
            team.render(None);
            return;
        };
        if !self.promoted.swap(true, Relaxed) {
            same_priority(t);
        }
        self.job.float.store(float_mode(None), Relaxed);
        self.job.team.store(team, Relaxed);
        self.job.state.store(OFFERED, Release);
        t.thread().unpark();
        mine();
        if self.job.state.compare_exchange(OFFERED, NOTHING, AcqRel, Acquire).is_ok() {
            team.render(None);
            return;
        }
        while self.job.state.load(Acquire) != DONE {
            std::hint::spin_loop();
        }
        self.job.state.store(NOTHING, Relaxed);
    }
}
impl Drop for Helper {
    fn drop(&mut self) {
        self.job.quit.store(true, Release);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}

/// The helper has to be as urgent as the audio thread that waits for it. If the system does not allow it, it stays ordinary.
#[cfg(target_os = "linux")]
fn same_priority(t: &std::thread::JoinHandle<()>) {
    use std::os::unix::thread::JoinHandleExt;
    unsafe {
        let (mut policy, mut param) = (0, std::mem::zeroed());
        if libc::pthread_getschedparam(libc::pthread_self(), &mut policy, &mut param) == 0 {
            libc::pthread_setschedparam(t.as_pthread_t() as _, policy, &param);
        }
    }
}
/// Windows does not tell how far a host's audio thread is lifted above others, so: as urgent as an ordinary program may ask for. The helper sleeps
/// between blocks.
#[cfg(windows)]
fn same_priority(t: &std::thread::JoinHandle<()>) {
    use std::os::windows::io::{AsRawHandle, RawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadPriority(thread: RawHandle, priority: i32) -> i32;
    }
    const TIME_CRITICAL: i32 = 15;
    unsafe { SetThreadPriority(t.as_raw_handle(), TIME_CRITICAL) };
}
/// On a Mac audio threads are not "high priority" but have a promise: so much work every so many clock ticks. The helper gets the same one; without
/// it the system may put it on a slow core.
#[cfg(target_os = "macos")]
fn same_priority(t: &std::thread::JoinHandle<()>) {
    use std::os::unix::thread::JoinHandleExt;
    extern "C" {
        fn pthread_self() -> *mut std::ffi::c_void;
        fn pthread_mach_thread_np(thread: *mut std::ffi::c_void) -> u32;
        fn thread_policy_get(thread: u32, flavor: u32, info: *mut u32, count: *mut u32, default: *mut i32) -> i32;
        fn thread_policy_set(thread: u32, flavor: u32, info: *const u32, count: u32) -> i32;
    }
    const TIME_CONSTRAINT: u32 = 2; // period, computation, constraint, preemptible
    // SAFETY: both threads are alive, and the four numbers are the whole of this policy
    unsafe {
        let (mut policy, mut count, mut default) = ([0u32; 4], 4u32, 0i32);
        let got = thread_policy_get(pthread_mach_thread_np(pthread_self()), TIME_CONSTRAINT, policy.as_mut_ptr(), &mut count, &mut default);
        if got == 0 && default == 0 {
            thread_policy_set(pthread_mach_thread_np(t.as_pthread_t() as _), TIME_CONSTRAINT, policy.as_ptr(), 4);
        }
    }
}
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn same_priority(_: &std::thread::JoinHandle<()>) {}

/// How the processor treats extremely small numbers is set per thread; hosts choose the fast way for theirs. Reads, or sets and reads.
#[cfg(target_arch = "x86_64")]
#[allow(deprecated)]
fn float_mode(set: Option<u32>) -> u32 {
    use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
    unsafe {
        if let Some(m) = set {
            _mm_setcsr(m);
        }
        _mm_getcsr()
    }
}
#[cfg(target_arch = "aarch64")]
fn float_mode(set: Option<u32>) -> u32 {
    let mut mode: u64;
    // SAFETY: the register holds how this thread rounds and what it does with tiny numbers, nothing else; only its lower half is in use
    unsafe {
        if let Some(m) = set {
            std::arch::asm!("msr fpcr, {}", in(reg) m as u64);
        }
        std::arch::asm!("mrs {}, fpcr", out(reg) mode);
    }
    mode as u32
}
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn float_mode(_: Option<u32>) -> u32 {
    0
}
