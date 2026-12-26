//! The audio side: plays the current engine, swaps in new ones, turns notes into pitch and gate. Never allocates or locks.
use crate::doc::{Quality, Doc, Target, MACROS};
use circuit_engine::{block::Knob, blocks::{self, stage::Stage}, circuit::Spread, engine::{Detail, MIN_RATE}, poly::{Key, LONGEST}, Poly};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{fence, AtomicU32, AtomicUsize, Ordering::*};
use std::sync::Arc;
use triple_buffer::{Input, Output, TripleBuffer};

enum Slot {
    Knob((usize, usize)),
    Cable(usize),
}

/// A ready-to-play patch, built off the audio thread.
pub struct Rig {
    engine: Poly,
    restart: bool, // see `doc::Play`
    macros: Vec<(usize, Slot, Knob)>, // (macro number, what it turns, range)
    pub oversample: usize,
    shape: u64,                       // blocks, their parts and cables, without knob values
}

/// Internal oversampling: at least the engine's minimum rate, half of that, or twice that.
pub fn oversample(sample_rate: f64, quality: Quality) -> usize {
    let mut n = 1;
    while (n as f64) * sample_rate < MIN_RATE * 0.999 {
        n *= 2;
    }
    match quality {
        Quality::Draft => (n / 2).max(1),
        Quality::Normal => n,
        Quality::High => 2 * n,
    }
}

/// Which models of the circuits a quality plays, see `circuit_engine::blocks::stage`.
pub fn stage(quality: Quality) -> Stage {
    match quality {
        Quality::Draft => Stage::Draft,
        Quality::Normal => Stage::Normal,
        Quality::High => Stage::Hq,
    }
}

impl Rig {
    /// `rendering` = the host is writing a file, not playing live.
    pub fn build(doc: &Doc, sample_rate: f64, rendering: bool) -> Result<Rig, String> {
        Self::build_open(doc, sample_rate, rendering, None)
    }

    /// `open` = the block whose drawing is on the screen. While playing it runs its whole parts list, so that the drawing shows real voltages.
    pub fn build_open(doc: &Doc, sample_rate: f64, rendering: bool, open: Option<&String>) -> Result<Rig, String> {
        let quality = doc.quality_when(rendering);
        let os = oversample(sample_rate, quality);
        let detail = Detail { stage: stage(quality), open: open.filter(|id| !rendering && doc.patch.blocks.iter().any(|b| b.id == **id && blocks::stage::has(stage(quality), &b.kind))) };
        let play = &doc.play;
        // one voice plays the printed values, but its parts live like all others
        let Spread { noise, drift, seed, .. } = play.spread;
        let spread = if play.voices > 1 { play.spread } else { Spread { noise, drift, seed, ..Spread::default() } };
        let engine = Poly::build_at(&doc.patch, sample_rate, os, play.voices, &spread, detail)?;
        let mut macros = Vec::new();
        for (i, t) in doc.macros.iter().take(MACROS).enumerate() {
            let Some(t) = t else { continue };
            let gone = || format!("macro {} turns something that is not in the patch", i + 1);
            let (range, _) = doc.lookup(t).ok_or_else(gone)?;
            let slot = match t {
                Target::Knob { block, knob } => Slot::Knob(engine.knob_index(block, knob).ok_or_else(gone)?),
                Target::Cable { from, to } => Slot::Cable(doc.patch.cables.iter().position(|c| &c.from == from && &c.to == to).ok_or_else(gone)?),
            };
            macros.push((i, slot, range));
        }
        let mut h = DefaultHasher::new();
        doc.patch.blocks.iter().for_each(|b| (&b.id, &b.kind, &b.bom).hash(&mut h));
        doc.patch.cables.iter().for_each(|c| (&c.from, &c.to).hash(&mut h));
        (os, play.voices, format!("{spread:?}{detail:?}")).hash(&mut h);
        Ok(Rig { engine, restart: play.restart, macros, shape: h.finish(), oversample: os })
    }
}

pub const TAPS: usize = 128; // circuits with more nodes show only the first ones
pub const SCOPE: usize = 512;
const WINDOW: u32 = 1024;

/// A look inside one circuit block while it plays: the window says what to watch, the audio side fills in the readings.
pub struct Probe {
    pub block: AtomicUsize, // number of the block in the patch + 1; 0 = nothing
    pub node: AtomicUsize,  // whose waveform to record
    seq: AtomicU32,         // odd while being written
    data: [AtomicU32; 4 * TAPS],
    scope: [AtomicU32; SCOPE],
}

#[derive(Clone, PartialEq)]
pub struct Readings {
    pub seq: u32,
    /// Per node over the last window: lowest, highest, mean, and the voltage at its end (all nodes at the same instant).
    pub nodes: Vec<[f32; 4]>,
    /// Every second sample of the watched node, starting where it rises through its mean.
    pub scope: Vec<f32>,
}

impl Default for Probe {
    fn default() -> Self {
        Probe { block: 0.into(), node: 0.into(), seq: 0.into(), data: std::array::from_fn(|_| 0.into()), scope: std::array::from_fn(|_| 0.into()) }
    }
}

impl Probe {
    /// None before the first window is complete, or if the audio side was writing just now.
    pub fn read(&self) -> Option<Readings> {
        let seq = self.seq.load(Acquire);
        let f = |a: &AtomicU32| f32::from_bits(a.load(Relaxed));
        let nodes = self.data.chunks_exact(4).map(|c| std::array::from_fn(|i| f(&c[i]))).collect();
        let scope = self.scope.iter().map(f).collect();
        fence(Acquire);
        (seq != 0 && seq % 2 == 0 && self.seq.load(Relaxed) == seq).then_some(Readings { seq, nodes, scope })
    }
}

/// The audio side of a `Probe`.
struct Meter {
    watching: (usize, usize),
    n: u32,
    lo: [f32; TAPS],
    hi: [f32; TAPS],
    sum: [f64; TAPS],
    trace: [f32; SCOPE],
    at: usize,
    waited: u32,
    mean: f32,
    before: f32,
}

impl Meter {
    fn new() -> Meter {
        Meter { watching: (0, 0), n: 0, lo: [f32::MAX; TAPS], hi: [f32::MIN; TAPS], sum: [0.0; TAPS], trace: [0.0; SCOPE], at: 0, waited: 0, mean: 0.0, before: 0.0 }
    }

    /// `v` = all voltages inside the block that is watched.
    fn sample(&mut self, probe: &Probe, v: &[f64]) {
        let (block, node) = (probe.block.load(Relaxed), probe.node.load(Relaxed));
        let v = &v[..v.len().min(TAPS)];
        if self.watching != (block, node) {
            *self = Meter { watching: (block, node), ..Meter::new() };
        }
        for (i, v) in v.iter().enumerate() {
            self.lo[i] = self.lo[i].min(*v as f32);
            self.hi[i] = self.hi[i].max(*v as f32);
            self.sum[i] += v;
        }
        self.n += 1;
        let now = v.get(node).map_or(0.0, |v| *v as f32);
        if self.at == 0 && !(self.before < self.mean && now >= self.mean) && self.waited < 2 * WINDOW {
            self.waited += 1;
        } else if self.at < 2 * SCOPE {
            if self.at % 2 == 0 {
                self.trace[self.at / 2] = now;
            }
            self.at += 1;
        }
        self.before = now;
        if self.n < WINDOW {
            return;
        }
        let seq = probe.seq.load(Relaxed);
        probe.seq.store(seq.wrapping_add(1), Relaxed);
        fence(Release);
        for (i, v) in v.iter().enumerate() {
            let mean = (self.sum[i] / self.n as f64) as f32;
            for (k, x) in [self.lo[i], self.hi[i], mean, *v as f32].into_iter().enumerate() {
                probe.data[4 * i + k].store(x.to_bits(), Relaxed);
            }
            if i == node {
                self.mean = mean;
            }
        }
        if self.at >= 2 * SCOPE {
            self.trace.iter().zip(&probe.scope).for_each(|(t, s)| s.store(t.to_bits(), Relaxed));
            (self.at, self.waited) = (0, 0);
        }
        probe.seq.store(seq.wrapping_add(2), Release);
        (self.n, self.lo, self.hi, self.sum) = (0, [f32::MAX; TAPS], [f32::MIN; TAPS], [0.0; TAPS]);
    }
}

/// The hand-over buffer's cell. Used-up rigs travel back through it, so they are freed on the sending side.
#[derive(Default)]
pub struct Parcel(pub Option<Box<Rig>>);
impl Clone for Parcel {
    fn clone(&self) -> Self {
        Parcel(None)
    }
}
pub type Sender = Input<Parcel>;

fn volts(note: u8) -> f64 {
    (note as f64 - 33.0) / 12.0
}

const DECLICK_S: f64 = 0.005;

/// What a voice is doing. `stamp` = when it last started or was let go.
#[derive(Clone, Copy, Default)]
struct Voice {
    note: Option<u8>,
    stamp: u64,
}

pub struct Player {
    rig: Option<Box<Rig>>,
    inbox: Output<Parcel>,
    sample_rate: f64,
    held: [(u8, f32); 16], // all keys that are down, in the order they were pressed
    n_held: usize,
    voices: [Voice; 8],
    events: u64,
    latest: usize, // the voice that started last: the one the window shows
    bend: f64,
    tempo: f64,
    volts: Vec<f64>,
    last: f64,
    offset: f64, // what is left of the jump after re-patching
    swapped: bool,
    pub probe: Arc<Probe>,
    meter: Meter,
}

impl Player {
    pub fn new() -> (Player, Sender) {
        let (tx, inbox) = TripleBuffer::new(&Parcel(None)).split();
        let p = Player { rig: None, inbox, sample_rate: 48e3, held: [(0, 0.0); 16], n_held: 0, voices: Default::default(), events: 0, latest: 0, bend: 0.0, tempo: 120.0,
                         volts: vec![0.0; LONGEST], last: 0.0, offset: 0.0, swapped: false, probe: Arc::default(), meter: Meter::new() };
        (p, tx)
    }

    /// Not for the audio thread. Whatever was waiting in the inbox was built for the old settings and is dropped.
    pub fn install(&mut self, rig: Option<Rig>, sample_rate: f64) {
        self.inbox.update();
        self.inbox.output_buffer_mut().0 = None;
        self.rig = rig.map(Box::new);
        self.sample_rate = sample_rate;
        self.reset();
    }

    pub fn reset(&mut self) {
        if let Some(r) = &mut self.rig {
            r.engine.reset();
        }
        (self.voices, self.latest) = Default::default();
        (self.n_held, self.bend, self.last, self.offset, self.swapped) = (0, 0.0, 0.0, 0.0, false);
    }

    /// Once per block: take over a new patch if one arrived, and follow the macro knobs. Returns true after a swap.
    pub fn begin_block(&mut self, macros: &[f32; MACROS]) -> bool {
        let mut swapped = false;
        if self.inbox.update() {
            if let Some(mut new) = self.inbox.output_buffer_mut().0.take() {
                let (mut adopted, mut same) = (false, false);
                if let Some(old) = &mut self.rig {
                    adopted = new.engine.adopt(&mut old.engine);
                    same = adopted && new.shape == old.shape;
                }
                self.inbox.output_buffer_mut().0 = self.rig.replace(new);
                self.swapped = !same;
                swapped = true;
                if !adopted {
                    // another number of voices or another rate: the keys that are down start again
                    (self.voices, self.latest) = Default::default();
                    let voices = self.rig.as_ref().map_or(1, |r| r.engine.voices());
                    for i in self.n_held.saturating_sub(voices)..self.n_held {
                        self.start(self.held[i], false);
                    }
                }
            }
        }
        if let Some(r) = &mut self.rig {
            r.engine.set_tempo(self.tempo);
            for (i, slot, range) in &r.macros {
                let v = range.from_unit(macros[*i] as f64);
                match slot {
                    Slot::Knob(at) => r.engine.set_knob(*at, v),
                    Slot::Cable(c) => r.engine.set_cable(*c, v),
                }
            }
        }
        swapped
    }

    /// Mono: the last key wins, and letting go of it returns to the one still held. Poly: every key gets a voice; when none is
    /// free, the one that started first is taken.
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        if self.is_mono() {
            self.note_off(note); // the same key twice
        } else {
            self.forget(note);
        }
        if self.n_held == self.held.len() {
            self.held.copy_within(1.., 0);
            self.n_held -= 1;
        }
        self.held[self.n_held] = (note, velocity);
        self.n_held += 1;
        self.start((note, velocity), self.n_held > 1);
    }

    /// Note numbers that are not held are ignored.
    pub fn note_off(&mut self, note: u8) {
        if !self.forget(note) {
            return;
        }
        let Some(r) = &mut self.rig else { return };
        if r.engine.voices() == 1 {
            let k = r.engine.key(0);
            match self.held[..self.n_held].last() {
                Some(&(n, v)) => (k.pitch, k.velocity) = (volts(n), v as f64),
                None => (k.gate, k.gap) = (false, true),
            }
        } else if let Some(i) = self.voices.iter().position(|v| v.note == Some(note)) {
            self.events += 1;
            self.voices[i] = Voice { note: None, stamp: self.events };
            let k = r.engine.key(i);
            (k.gate, k.gap) = (false, true);
        }
    }

    fn is_mono(&self) -> bool {
        self.rig.as_ref().map_or(true, |r| r.engine.voices() == 1)
    }

    fn forget(&mut self, note: u8) -> bool {
        let at = self.held[..self.n_held].iter().position(|h| h.0 == note);
        if let Some(i) = at {
            self.held.copy_within(i + 1..self.n_held, i);
            self.n_held -= 1;
        }
        at.is_some()
    }

    /// Play a key that was just pressed. `legato` = others are down.
    fn start(&mut self, (note, velocity): (u8, f32), legato: bool) {
        let Some(r) = &mut self.rig else { return };
        let n = r.engine.voices();
        let new = Key { pitch: volts(note), gate: true, velocity: velocity as f64, ..Key::default() };
        if n == 1 {
            let k = r.engine.key(0);
            // let go and pressed again within one sample: the gap must be long enough for a circuit to notice
            *k = Key { gap: k.gap, strike: k.gap || (legato && r.restart), ..new };
            return;
        }
        let v = &self.voices[..n];
        let i = v.iter().position(|v| v.note == Some(note)).or_else(|| (0..n).min_by_key(|i| (v[*i].note.is_some(), v[*i].stamp))).unwrap_or(0);
        // a sequencer set to carry on is one for all voices
        let leader = (0..n).filter(|j| v[*j].note.is_some()).max_by_key(|j| v[*j].stamp).unwrap_or(self.latest);
        if v[i].note.is_none() && leader != i {
            r.engine.join(i, leader);
        }
        let k = r.engine.key(i);
        let taken = k.gate || k.gap; // still sounding another note
        *k = Key { gap: taken, strike: taken, ..new };
        self.events += 1;
        self.voices[i] = Voice { note: Some(note), stamp: self.events };
        self.latest = i;
    }

    /// Beats per minute, used from the next block on.
    pub fn tempo(&mut self, bpm: f64) {
        self.tempo = bpm;
    }

    pub fn bend(&mut self, semitones: f64) {
        self.bend = semitones / 12.0;
    }

    /// The next samples, 1.0 = 10 V. Long stretches are cheaper than single samples: eight voices then share two processor cores.
    pub fn render(&mut self, out: &mut [f32]) {
        self.run(out, false);
    }
    /// The same for the effect version: in goes what came in, out comes what goes out.
    pub fn treat(&mut self, sound: &mut [f32]) {
        self.run(sound, true);
    }
    fn run(&mut self, out: &mut [f32], listen: bool) {
        for out in out.chunks_mut(LONGEST) {
            let Some(r) = &mut self.rig else {
                out.fill(0.0);
                continue;
            };
            let volts = &mut self.volts[..out.len()];
            r.engine.set_bend(self.bend);
            if listen {
                r.engine.hear(out);
            }
            let (meter, probe) = (&mut self.meter, &self.probe);
            match probe.block.load(Relaxed) {
                0 => r.engine.render(volts, None),
                b => r.engine.render(volts, Some((self.latest, b - 1, &mut |v| if !v.is_empty() { meter.sample(probe, v) }))),
            }
            for (o, v) in out.iter_mut().zip(volts) {
                let mut v = *v / 10.0;
                if std::mem::take(&mut self.swapped) {
                    self.offset = self.last - v;
                }
                v += self.offset;
                self.offset *= 1.0 - 1.0 / (DECLICK_S * self.sample_rate);
                self.last = v;
                *o = v as f32;
            }
        }
    }

    pub fn sample(&mut self) -> f32 {
        let mut v = [0.0];
        self.render(&mut v);
        v[0]
    }

    pub fn oversampling(&self) -> usize {
        self.rig.as_ref().map_or(0, |r| r.oversample)
    }

    pub fn latency(&self) -> u32 {
        self.rig.as_ref().map_or(0, |r| r.engine.latency())
    }

    /// Voices being computed: none when no key is down, nothing comes in and everything has died away.
    pub fn awake(&self) -> usize {
        self.rig.as_ref().map_or(0, |r| r.engine.awake())
    }

    /// Samples on which the feedback or a block's solver did not settle.
    pub fn troubles(&self) -> u64 {
        self.rig.as_ref().map_or(0, |r| r.engine.troubles())
    }
}
