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
/// Longest stretch `render` does in one go.
pub const LONGEST: usize = 1024;
const TEAM: usize = 4;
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
    low: f64,
    high: f64,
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
    fn listen(&mut self, out: &mut [f64], rate: f64) {
        for v in out {
            if !self.asleep {
                if self.done == 0 {
                    (self.low, self.high) = (*v, *v);
                }
                (self.low, self.high) = (self.low.min(*v), self.high.max(*v));
                self.done += 1;
                if self.done as f64 >= WINDOW_S * rate {
                    self.done = 0;
                    self.swings.rotate_left(1);
                    self.swings[WINDOWS - 1] = self.high - self.low;
                    self.quiet += 1;
                    let (least, most) = self.swings.iter().fold((f64::MAX, 0.0f64), |s, v| (s.0.min(*v), s.1.max(*v)));
                    self.asleep = self.quiet >= WINDOWS && (most < SILENT_V || (most < HISS_V && most < STEADY * least));
                }
            }
            let step = if self.asleep { -1.0 / (0.3 * rate) } else { 1.0 / (0.005 * rate) };
            self.level = (self.level + step).clamp(0.0, 1.0);
            *v *= self.level;
        }
    }
}

struct Team {
    nap: Nap,
    rate: f64,
    voices: Vec<Engine>,
    keys: Vec<Key>,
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
    fn step(&mut self) -> f64 {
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
        self.voices.iter().map(|v| v.slots[v.out]).sum()
    }

    /// `n` samples into `out`. `look` gets the voltages inside one block of one voice after every sample.
    fn render(&mut self, mut look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>) {
        let busy = look.is_some() || self.keys.iter().any(|k| k.gate || k.gap || k.strike) || (self.ear.is_some() && self.heard[..self.n].iter().any(|v| v.abs() > HEARD));
        if busy {
            self.nap.stir();
        }
        if self.nap.is_deep() {
            self.heard[..self.n].fill(0.0);
            self.out[..self.n].fill(0.0);
            return;
        }
        if self.apart {
            let (first, others) = self.voices.split_first().unwrap();
            self.apart = !others.iter().all(|v| v.stands_like(first));
        }
        for i in 0..self.n {
            for ((v, k), t) in self.voices.iter_mut().zip(&mut self.keys).zip(&self.tune) {
                v.set_bend(self.bend + t);
                if std::mem::take(&mut k.strike) {
                    v.strike();
                }
                let gap = std::mem::take(&mut k.gap);
                v.set_host(k.pitch, k.gate && !gap, k.velocity);
            }
            if let Some(up) = &mut self.ear {
                up.push(std::mem::take(&mut self.heard[i]));
            }
            for o in 0..self.os {
                if let Some(up) = &self.ear {
                    let x = up.out(o);
                    self.voices.iter_mut().for_each(|v| v.hear(x));
                }
                let v = self.step();
                self.down.push(v);
            }
            self.out[i] = self.down.out();
            if !self.out[i].is_finite() {
                self.reset();
                self.out[i] = 0.0;
            }
            if let Some((voice, block, f)) = &mut look {
                f(self.inside(*voice, *block));
            }
        }
        self.nap.listen(&mut self.out[..self.n], self.rate);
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
    }
}

pub struct Poly {
    teams: Vec<Team>,
    size: usize, // voices per team
    rate: (f64, usize),
    spread: Spread,
    helper: Option<Helper>,
}

impl Poly {
    /// Allocates and starts threads; call it off the audio thread.
    pub fn build(patch: &Patch, sample_rate: f64, oversample: usize, voices: usize, spread: &Spread) -> Result<Poly, String> {
        Self::build_at(patch, sample_rate, oversample, voices, spread, Detail::default())
    }
    /// `build` with other models of the circuits.
    pub fn build_at(patch: &Patch, sample_rate: f64, oversample: usize, voices: usize, spread: &Spread, detail: Detail) -> Result<Poly, String> {
        if !COUNTS.contains(&voices) {
            return Err(format!("{voices} voices are not possible: choose 1, 2, 4 or 8"));
        }
        // finding each voice's resting point is most of the work
        let mut built: Vec<_> = std::thread::scope(|s| {
            let all: Vec<_> = (0..voices).map(|v| s.spawn(move || Engine::build_voice(patch, sample_rate, oversample, v, spread, detail))).collect();
            all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("a voice could not be built".into()))).collect::<Result<_, String>>()
        })?;
        let size = voices.min(TEAM);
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
            teams.push(Team { nap: Nap::new(), rate: sample_rate, ear, heard: vec![0.0; LONGEST], voices, keys: vec![Key::default(); size], tune, bend: 0.0, apart: false, banks, shared, down: Down::new(oversample.max(1)), os: oversample.max(1), out: vec![0.0; LONGEST], n: 0 });
        }
        let helper = (teams.len() > 1).then(Helper::new);
        Ok(Poly { teams, size, rate: (sample_rate, oversample), spread: *spread, helper })
    }

    pub fn voices(&self) -> usize {
        self.teams.len() * self.size
    }
    pub fn key(&mut self, voice: usize) -> &mut Key {
        &mut self.teams[voice / self.size].keys[voice % self.size]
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
    pub fn knob_index(&self, block: &str, knob: &str) -> Option<(usize, usize)> {
        self.teams[0].voices[0].knob_index(block, knob)
    }
    pub fn set_knob(&mut self, at: (usize, usize), value: f64) {
        self.turn(|e| e.set_knob(at, value));
    }
    pub fn set_cable(&mut self, index: usize, amount: f64) {
        self.turn(|e| e.set_cable(index, amount));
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
        let Some(c) = clock(&self.teams[from / self.size].voices[from % self.size]) else { return };
        let e = &mut self.teams[voice / self.size].voices[voice % self.size];
        if let Some(h) = e.host {
            e.nodes[h].block.join(c);
        }
    }

    /// As `Engine::adopt`. Also false if the number of voices differs.
    pub fn adopt(&mut self, old: &mut Poly) -> bool {
        if self.rate != old.rate || self.voices() != old.voices() {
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
        for t in self.teams.iter_mut().filter(|t| t.ear.is_some()) {
            t.heard.iter_mut().zip(x).for_each(|(a, b)| *a = if b.is_finite() { *b as f64 } else { 0.0 });
        }
    }

    /// Up to `LONGEST` samples in volts, all voices added up. `look` = (voice, block, what to do with the voltages inside it).
    pub fn render(&mut self, out: &mut [f64], look: Option<(usize, usize, &mut dyn FnMut(&[f64]))>) {
        assert!(out.len() <= LONGEST);
        self.teams.iter_mut().for_each(|t| t.n = out.len());
        let watched = look.as_ref().map_or(0, |l| l.0 / self.size);
        let look = look.map(|(v, b, f)| (v % self.size, b, f));
        match (&mut self.teams[..], &self.helper) {
            ([a, b], _) if a.nap.is_deep() || b.nap.is_deep() => { // not worth waking the helper, unless both have to play
                let (mine, other) = if watched == 0 { (a, b) } else { (b, a) };
                mine.render(look);
                other.render(None);
            }
            ([a, b], helper) => {
                let (mine, other) = if watched == 0 { (a, b) } else { (b, a) };
                match helper {
                    Some(h) if out.len() >= WORTH_SHARING => h.share(other, || mine.render(look)),
                    _ => {
                        mine.render(look);
                        other.render(None);
                    }
                }
            }
            (all, _) => all[0].render(look),
        }
        out.copy_from_slice(&self.teams[0].out[..out.len()]);
        for t in &self.teams[1..] {
            out.iter_mut().zip(&t.out).for_each(|(o, v)| *o += v);
        }
    }

    /// Stretches the helper thread took over, for tests.
    pub fn helped(&self) -> u64 {
        self.helper.as_ref().map_or(0, |h| h.job.helped.load(Relaxed))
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
                float_mode(Some(j.float.load(Relaxed)));
                // SAFETY: `share` lends the team until the state is DONE, and touches it itself only if the offer was still open
                unsafe { (*j.team.load(Relaxed)).render(None) };
                j.helped.fetch_add(1, Relaxed);
                j.state.store(DONE, Release);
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
#[cfg(not(any(target_os = "linux", windows)))]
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
#[cfg(not(target_arch = "x86_64"))]
fn float_mode(_: Option<u32>) -> u32 {
    0
}
