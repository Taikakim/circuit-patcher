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
    /// how far apart the copies stand, if there are any, or else the voices
    Spread,
    Idle,
}

/// A ready-to-play patch, built off the audio thread.
pub struct Rig {
    engine: Poly,
    restart: bool, // see `doc::Play`
    macros: Vec<(usize, Slot, Knob, [f32; 4])>, // (macro number, what it turns, range, how far each copy is from there)
    pub oversample: usize,
    /// Samples the sound is held back, so that playing and rendering are equally late even if only one of them needs filters. A latency that changes when
    /// the host starts to render would make it restart the plugin just then, and Bitwig 6 hangs on that.
    wait: usize,
    shape: u64,                       // blocks, their parts and cables, without knob values
}

/// Internal oversampling: at least the engine's minimum rate, half of that, or twice that.
pub fn oversample(sample_rate: f64, quality: Quality) -> usize {
    let sample_rate = if sample_rate > 1.0 { sample_rate } else { 48e3 };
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
        let detail = Detail { stage: stage(quality), open: open.filter(|id| !rendering && doc.patch.blocks.iter().any(|b| b.id == **id && blocks::stage::has(stage(quality), &b.kind))), one_thread: doc.play.one_thread };
        let play = &doc.play;
        // one voice plays the printed values, but its parts live like all others
        let Spread { noise, drift, seed, .. } = play.spread;
        let (voices, copies) = doc.size_when(rendering);
        let spread = if voices * copies > 1 { play.spread } else { Spread { noise, drift, seed, ..Spread::default() } };
        let engine = Poly::build_copies(&(0..copies).map(|c| doc.patch_of(c)).collect::<Vec<_>>(), if copies > 1 { play.width } else { play.fan }, sample_rate, os, voices, &spread, detail)?;
        let most = [false, true].map(|r| oversample(sample_rate, doc.quality_when(r))).into_iter().max().unwrap_or(os);
        let wait = (engine.latency_at(most) - engine.latency()) as usize;
        let mut macros = Vec::new();
        for (i, t) in doc.macros.iter().take(MACROS).enumerate() {
            let Some(t) = t else { continue };
            let gone = || format!("macro {} turns something that is not in the patch", i + 1);
            let (range, _) = doc.lookup(t).ok_or_else(gone)?;
            let slot = match t {
                Target::Knob { block, knob } => Slot::Knob(engine.knob_index(block, knob).ok_or_else(gone)?),
                Target::Spread | Target::Fan => if (*t == Target::Spread) == (copies > 1) { Slot::Spread } else { Slot::Idle },
                Target::Cable { from, to } => Slot::Cable(doc.patch.cables.iter().position(|c| &c.from == from && &c.to == to).ok_or_else(gone)?),
            };
            macros.push((i, slot, range, std::array::from_fn(|c| doc.shift(c, t) as f32)));
        }
        let mut h = DefaultHasher::new();
        doc.patch.blocks.iter().for_each(|b| (&b.id, &b.kind, &b.bom).hash(&mut h));
        doc.patch.cables.iter().for_each(|c| (&c.from, &c.to).hash(&mut h));
        (os, voices, copies, format!("{spread:?}{detail:?}")).hash(&mut h);
        Ok(Rig { engine, restart: play.restart, macros, shape: h.finish(), oversample: os, wait })
    }
}

pub const TAPS: usize = 128; // circuits with more nodes show only the first ones
pub const SCOPE: usize = 512;
const WINDOW: u32 = 1024;

/// A look inside one circuit block while it plays: the window says what to watch, the audio side fills in the readings.
pub struct Probe {
    /// Which copy of the voice to look into.
    pub copy: AtomicUsize,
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
        Probe { copy: 0.into(), block: 0.into(), node: 0.into(), seq: 0.into(), data: std::array::from_fn(|_| 0.into()), scope: std::array::from_fn(|_| 0.into()) }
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
    /// The note it plays, or played last: which of `Player::tones`.
    tone: Option<usize>,
    /// Began since the last sample: what the host sets for it now belongs to its beginning.
    fresh: bool,
}

/// A note as the host knows it, and how far it moves each macro for this note alone: CLAP's modulation per note, which stands in for the modulation of
/// all notes. It lives until its voice has died away or plays something else.
#[derive(Clone, Copy)]
struct Tone {
    used: bool,
    down: bool,
    note: u8,
    channel: u8,
    id: Option<i32>,
    moved: u128, // one bit per macro
    by: [f32; MACROS],
}
const TONES: usize = 24; // as many as keys can be held, and a voice each for others that die away
const NO_TONE: Tone = Tone { used: false, down: false, note: 0, channel: 0, id: None, moved: 0, by: [0.0; MACROS] };
/// A note whose voice is free again: number, channel, key.
pub type Ended = (i32, u8, u8);

/// Where every voice has each macro, for the window; NaN = like all the others.
pub struct Each([[AtomicU32; 8]; MACROS]);
impl Default for Each {
    fn default() -> Self {
        Each(std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(f32::NAN.to_bits()))))
    }
}
impl Each {
    /// NaN = this voice is where all the others are.
    pub fn write(&self, m: usize, voice: usize, at: f32) {
        self.0[m][voice].store(at.to_bits(), Relaxed);
    }
    pub fn read(&self, m: usize) -> impl Iterator<Item = f64> + '_ {
        self.0[m].iter().map(|v| f32::from_bits(v.load(Relaxed)) as f64).filter(|v| !v.is_nan())
    }
}

pub struct Player {
    rig: Option<Box<Rig>>,
    inbox: Output<Parcel>,
    sample_rate: f64,
    held: [(u8, f32); 16], // all keys that are down, in the order they were pressed
    n_held: usize,
    voices: [Voice; 8],
    tones: [Tone; TONES],
    ended: [Ended; 2 * TONES],
    n_ended: usize,
    /// where the macros stand without and with the modulation for all notes
    base: [f32; MACROS],
    all: [f32; MACROS],
    shown: bool,
    events: u64,
    latest: usize, // the voice that started last: the one the window shows
    bend: f64,
    tempo: f64,
    volts: [Vec<f64>; 2],
    last: [f64; 2],
    held_back: [[f64; 64]; 2], // see `Rig::wait`
    held_at: usize,
    offset: [f64; 2], // what is left of the jump after re-patching
    swapped: bool,
    pub probe: Arc<Probe>,
    meter: Meter,
}

impl Player {
    pub fn new() -> (Player, Sender) {
        let (tx, inbox) = TripleBuffer::new(&Parcel(None)).split();
        let p = Player { rig: None, inbox, sample_rate: 48e3, held: [(0, 0.0); 16], n_held: 0, voices: Default::default(), tones: [NO_TONE; TONES], ended: [(0, 0, 0); 2 * TONES], n_ended: 0, base: [0.0; MACROS], all: [0.0; MACROS], shown: false, events: 0, latest: 0, bend: 0.0, tempo: 120.0,
                         volts: [vec![0.0; LONGEST], vec![0.0; LONGEST]], last: [0.0; 2], held_back: [[0.0; 64]; 2], held_at: 0, offset: [0.0; 2], swapped: false, probe: Arc::default(), meter: Meter::new() };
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
        self.tones.iter_mut().for_each(|t| t.down = false);
        self.tidy_tones();
        (self.n_held, self.bend, self.last, self.offset, self.swapped) = (0, 0.0, [0.0; 2], [0.0; 2], false);
        self.held_back = [[0.0; 64]; 2];
    }

    /// Once per block: take over a new patch if one arrived, and follow the macro knobs. Returns true after a swap.
    pub fn begin_block(&mut self, macros: &[f32; MACROS]) -> bool {
        self.begin_block_with(macros, macros)
    }
    /// `base` = without what the host's modulators add.
    pub fn begin_block_with(&mut self, macros: &[f32; MACROS], base: &[f32; MACROS]) -> bool {
        (self.all, self.base) = (*macros, *base);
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
            if r.engine.awake() == 0 {
                self.voices.iter_mut().filter(|v| v.note.is_none()).for_each(|v| v.tone = None); // died away
            }
        }
        self.tidy_tones();
        if let Some(r) = &mut self.rig {
            r.macros.iter().filter(|m| matches!(m.1, Slot::Spread)).for_each(|m| r.engine.set_spread(macros[m.0] as f64));
        }
        if (0..self.voices.len()).any(|v| self.moved(v) != 0) {
            (0..self.voices()).for_each(|v| self.aim(v, u128::MAX, 0));
        } else if let Some(r) = &mut self.rig {
            let copies = r.engine.copies();
            for (i, slot, range, by) in &r.macros {
                if by[..copies] == [0.0; 4][..copies] {
                    let v = range.from_unit(macros[*i] as f64);
                    match slot {
                        Slot::Knob(at) => r.engine.set_knob(*at, v),
                        Slot::Cable(c) => r.engine.set_cable(*c, v),
                        Slot::Spread | Slot::Idle => {} // done above, for all voices at once
                    }
                    continue;
                }
                for i_voice in 0..r.engine.voices() * copies {
                    let v = range.from_unit((macros[*i] + by[i_voice % copies]).clamp(0.0, 1.0) as f64);
                    match slot {
                        Slot::Knob(at) => r.engine.set_knob_of(i_voice, *at, v, false),
                        Slot::Cable(c) => r.engine.set_cable_of(i_voice, *c, v, false),
                        Slot::Spread | Slot::Idle => {}
                    }
                }
            }
        }
        swapped
    }

    pub fn voices(&self) -> usize {
        self.rig.as_ref().map_or(1, |r| r.engine.voices())
    }
    /// The macros the host moves for this voice's note alone.
    fn moved(&self, voice: usize) -> u128 {
        self.voices[voice].tone.map_or(0, |t| self.tones[t].moved)
    }
    fn position(&self, voice: usize, m: usize) -> f32 {
        match self.voices[voice].tone.map(|t| &self.tones[t]) {
            Some(t) if t.moved >> m & 1 == 1 => (self.base[m] + t.by[m]).clamp(0.0, 1.0),
            _ => self.all[m],
        }
    }
    /// Sets the macros `which` of one voice; those in `now` do not glide there.
    fn aim(&mut self, voice: usize, which: u128, now: u128) {
        let Some(mut rig) = self.rig.take() else { return };
        let copies = rig.engine.copies();
        for (m, slot, range, by) in rig.macros.iter().filter(|m| which >> m.0 & 1 == 1) {
            let now = now >> m & 1 == 1;
            for (c, by) in by[..copies].iter().enumerate() {
                let (i, v) = (voice * copies + c, range.from_unit((self.position(voice, *m) + by).clamp(0.0, 1.0) as f64));
                match slot {
                    Slot::Knob(at) => rig.engine.set_knob_of(i, *at, v, now),
                    Slot::Cable(cable) => rig.engine.set_cable_of(i, *cable, v, now),
                    Slot::Spread | Slot::Idle => {}
                }
            }
        }
        self.rig = Some(rig);
    }
    /// The voice goes over to the note on `key`, or keeps the one it had.
    fn give(&mut self, voice: usize, key: u8, fresh: bool) {
        let before = self.moved(voice);
        self.voices[voice].tone = self.tones.iter().position(|t| t.used && t.down && t.note == key);
        self.voices[voice].fresh = fresh;
        let either = before | self.moved(voice);
        if either != 0 {
            self.aim(voice, either, if fresh { either } else { 0 });
        }
        self.tidy_tones();
    }
    /// Notes that are neither held nor in any voice are over.
    fn tidy_tones(&mut self) {
        for i in 0..TONES {
            let t = self.tones[i];
            if t.used && !t.down && self.voices.iter().all(|v| v.tone != Some(i)) {
                self.tones[i] = NO_TONE;
                if let (Some(id), true) = (t.id, self.n_ended < self.ended.len()) {
                    self.ended[self.n_ended] = (id, t.channel, t.note);
                    self.n_ended += 1;
                }
            }
        }
    }
    /// Notes that ended since this was last asked.
    pub fn take_ended(&mut self) -> ([Ended; 2 * TONES], usize) {
        (self.ended, std::mem::take(&mut self.n_ended))
    }
    /// The host moves macro `m` for one note, by this much from where it stands.
    pub fn move_for_note(&mut self, id: i32, m: usize, by: f32) {
        let Some(t) = self.tones.iter().position(|t| t.used && t.id == Some(id)).filter(|_| m < MACROS && by.is_finite()) else { return };
        self.tones[t].moved |= 1 << m;
        self.tones[t].by[m] = by;
        for v in 0..self.voices() {
            if self.voices[v].tone == Some(t) {
                self.aim(v, 1 << m, if self.voices[v].fresh { 1 << m } else { 0 });
            }
        }
    }
    /// For the window, once per block.
    pub fn show(&mut self, each: &Each) {
        let any = (0..self.voices.len()).any(|v| self.moved(v) != 0);
        if any || self.shown {
            for m in 0..MACROS {
                for v in 0..self.voices.len() {
                    each.write(m, v, if self.moved(v) >> m & 1 == 1 { self.position(v, m) } else { f32::NAN });
                }
            }
        }
        self.shown = any;
    }

    /// Mono: the last key wins, and letting go of it returns to the one still held. Poly: every key gets a voice; when none is
    /// free, the one that started first is taken.
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        self.note_on_as(note, velocity, None, 0);
    }
    /// `id` = the host's number for this note.
    pub fn note_on_as(&mut self, note: u8, velocity: f32, id: Option<i32>, channel: u8) {
        if self.is_mono() {
            self.note_off(note); // the same key twice
        } else {
            self.forget(note);
        }
        if self.n_held == self.held.len() {
            self.lift(self.held[0].0);
            self.held.copy_within(1.., 0);
            self.n_held -= 1;
        }
        self.tidy_tones();
        if let Some(t) = self.tones.iter_mut().find(|t| !t.used) {
            *t = Tone { used: true, down: true, note, channel, id, ..NO_TONE };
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
                Some(&(n, v)) => {
                    (k.pitch, k.velocity) = (volts(n), v as f64);
                    self.give(0, n, false);
                }
                None => (k.gate, k.gap) = (false, true),
            }
        } else if let Some(i) = self.voices.iter().position(|v| v.note == Some(note)) {
            self.events += 1;
            self.voices[i] = Voice { note: None, stamp: self.events, ..self.voices[i] };
            let k = r.engine.key(i);
            (k.gate, k.gap) = (false, true);
        }
    }

    fn is_mono(&self) -> bool {
        self.rig.as_ref().map_or(true, |r| r.engine.voices() == 1)
    }

    /// The key is up; its note goes on until the voice is done with it.
    fn lift(&mut self, note: u8) {
        self.tones.iter_mut().filter(|t| t.note == note).for_each(|t| t.down = false);
    }
    fn forget(&mut self, note: u8) -> bool {
        self.lift(note);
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
            return self.give(0, note, !legato);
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
        self.voices[i] = Voice { note: Some(note), stamp: self.events, ..self.voices[i] };
        self.latest = i;
        self.give(i, note, true);
    }

    /// Beats per minute, used from the next block on.
    pub fn tempo(&mut self, bpm: f64) {
        self.tempo = bpm;
    }

    pub fn bend(&mut self, semitones: f64) {
        self.bend = semitones / 12.0;
    }

    /// The next samples, 1.0 = 10 V. Long stretches are cheaper than single samples: eight voices then share two processor cores.
    /// Is there more to hear in stereo than in mono?
    pub fn wide(&self) -> bool {
        self.rig.as_ref().is_some_and(|r| r.engine.wide())
    }
    pub fn render(&mut self, out: &mut [f32]) {
        self.run(out, None, false);
    }
    pub fn treat(&mut self, sound: &mut [f32]) {
        self.run(sound, None, true);
    }
    pub fn render_both(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.run(left, Some(right), false);
    }
    pub fn treat_both(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.run(left, Some(right), true);
    }
    fn run(&mut self, left: &mut [f32], mut right: Option<&mut [f32]>, listen: bool) {
        self.voices.iter_mut().for_each(|v| v.fresh = false);
        for (part, left) in left.chunks_mut(LONGEST).enumerate() {
            let mut right = right.as_mut().map(|r| &mut r[part * LONGEST..][..left.len()]);
            let Some(r) = &mut self.rig else {
                left.fill(0.0);
                right.iter_mut().for_each(|r| r.fill(0.0));
                continue;
            };
            let [a, b] = &mut self.volts;
            let (a, b) = (&mut a[..left.len()], &mut b[..left.len()]);
            r.engine.set_bend(self.bend);
            if listen {
                r.engine.hear_both(left, right.as_deref().unwrap_or(left));
            }
            let (meter, probe) = (&mut self.meter, &self.probe);
            let mut inside = |v: &[f64]| if !v.is_empty() { meter.sample(probe, v) };
            let copies = r.engine.copies();
            let look = match probe.block.load(Relaxed) {
                0 => None,
                b => Some((self.latest * copies + probe.copy.load(Relaxed).min(copies - 1), b - 1, &mut inside as &mut dyn FnMut(&[f64]))),
            };
            match right {
                Some(_) => r.engine.render_both(a, b, look),
                None => r.engine.render(a, look),
            }
            let fresh = std::mem::take(&mut self.swapped);
            let (wait, n) = (r.wait, a.len());
            for (c, (out, volts)) in [(Some(left), a), (right, b)].into_iter().enumerate() {
                for (i, (o, v)) in out.into_iter().flatten().zip(volts).enumerate() {
                    let mut v = *v / 10.0;
                    if wait > 0 {
                        let ring = &mut self.held_back[c];
                        ring[(self.held_at + i) % 64] = v;
                        v = ring[(self.held_at + i + 64 - wait) % 64];
                    }
                    if fresh && i == 0 {
                        self.offset[c] = self.last[c] - v;
                    }
                    v += self.offset[c];
                    self.offset[c] *= 1.0 - 1.0 / (DECLICK_S * self.sample_rate);
                    self.last[c] = v;
                    *o = v as f32;
                }
            }
            self.held_at = (self.held_at + n) % 64;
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
        self.rig.as_ref().map_or(0, |r| r.engine.latency() + r.wait as u32)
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
