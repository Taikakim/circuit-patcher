//! The audio side: plays the current engine, swaps in new ones, turns notes into pitch and gate. Never allocates or locks.
use crate::doc::{Doc, Target, MACROS};
use circuit_engine::{block::Knob, engine::MIN_RATE, Engine};
use std::hash::{DefaultHasher, Hash, Hasher};
use triple_buffer::{Input, Output, TripleBuffer};

enum Slot {
    Knob((usize, usize)),
    Cable(usize),
}

/// A ready-to-play patch, built off the audio thread.
pub struct Rig {
    engine: Engine,
    macros: Vec<(usize, Slot, Knob)>, // (macro number, what it turns, range)
    shape: u64,                       // blocks and cables without their values
}

/// Internal oversampling: at least the engine's minimum rate, or twice that.
pub fn oversample(sample_rate: f64, high: bool) -> usize {
    let mut n = 1;
    while (n as f64) * sample_rate < MIN_RATE * 0.999 {
        n *= 2;
    }
    if high { 2 * n } else { n }
}

impl Rig {
    pub fn build(doc: &Doc, sample_rate: f64) -> Result<Rig, String> {
        let os = oversample(sample_rate, doc.high_quality);
        let engine = Engine::build(&doc.patch, sample_rate, os)?;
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
        doc.patch.blocks.iter().for_each(|b| (&b.id, &b.kind).hash(&mut h));
        doc.patch.cables.iter().for_each(|c| (&c.from, &c.to).hash(&mut h));
        os.hash(&mut h);
        Ok(Rig { engine, macros, shape: h.finish() })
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

const DECLICK_S: f64 = 0.005;

pub struct Player {
    rig: Option<Box<Rig>>,
    inbox: Output<Parcel>,
    sample_rate: f64,
    held: [(u8, f32); 16],
    n_held: usize,
    pitch: f64,
    velocity: f64,
    bend: f64,
    gap: bool,       // hold the gate low for one sample, so a note repeated without a pause restarts the envelopes
    last: f64,
    offset: f64, // what is left of the jump after re-patching
    swapped: bool,
}

impl Player {
    pub fn new() -> (Player, Sender) {
        let (tx, inbox) = TripleBuffer::new(&Parcel(None)).split();
        let p = Player { rig: None, inbox, sample_rate: 48e3, held: [(0, 0.0); 16], n_held: 0, pitch: 0.0, velocity: 0.0, bend: 0.0,
                         gap: false, last: 0.0, offset: 0.0, swapped: false };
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
        (self.n_held, self.bend, self.gap, self.last, self.offset, self.swapped) = (0, 0.0, false, 0.0, 0.0, false);
    }

    /// Once per block: take over a new patch if one arrived, and follow the macro knobs. Returns true after a swap.
    pub fn begin_block(&mut self, macros: &[f32; MACROS]) -> bool {
        let mut swapped = false;
        if self.inbox.update() {
            if let Some(mut new) = self.inbox.output_buffer_mut().0.take() {
                let mut same = false;
                if let Some(old) = &mut self.rig {
                    same = new.engine.adopt(&mut old.engine) && new.shape == old.shape;
                }
                self.inbox.output_buffer_mut().0 = self.rig.replace(new);
                self.swapped = !same;
                swapped = true;
            }
        }
        if let Some(r) = &mut self.rig {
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

    /// Last note wins; releasing it returns to the one still held.
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        self.release(note);
        if self.n_held == self.held.len() {
            self.held.copy_within(1.., 0);
            self.n_held -= 1;
        }
        self.held[self.n_held] = (note, velocity);
        self.n_held += 1;
        self.follow();
    }

    /// Note numbers that are not held are ignored.
    pub fn note_off(&mut self, note: u8) {
        self.release(note);
        self.follow();
    }

    fn release(&mut self, note: u8) {
        if let Some(i) = self.held[..self.n_held].iter().position(|h| h.0 == note) {
            self.held.copy_within(i + 1..self.n_held, i);
            self.n_held -= 1;
            if self.n_held == 0 {
                self.gap = true;
            }
        }
    }

    fn follow(&mut self) {
        if let Some(&(n, v)) = self.held[..self.n_held].last() {
            (self.pitch, self.velocity) = ((n as f64 - 33.0) / 12.0, v as f64);
        }
    }

    pub fn bend(&mut self, semitones: f64) {
        self.bend = semitones / 12.0;
    }

    /// One sample, 1.0 = 10 V.
    pub fn sample(&mut self) -> f32 {
        let Some(r) = &mut self.rig else { return 0.0 };
        let gate = self.n_held > 0 && !std::mem::take(&mut self.gap);
        r.engine.set_bend(self.bend);
        r.engine.set_host(self.pitch, gate, self.velocity);
        let mut v = r.engine.process() / 10.0;
        if !v.is_finite() {
            r.engine.reset();
            v = 0.0;
        }
        if std::mem::take(&mut self.swapped) {
            self.offset = self.last - v;
        }
        v += self.offset;
        self.offset *= 1.0 - 1.0 / (DECLICK_S * self.sample_rate);
        self.last = v;
        v as f32
    }

    pub fn latency(&self) -> u32 {
        self.rig.as_ref().map_or(0, |r| r.engine.latency())
    }

    /// Samples on which the feedback or a block's solver did not settle.
    pub fn troubles(&self) -> u64 {
        self.rig.as_ref().map_or(0, |r| r.engine.unsettled + r.engine.block_failures())
    }
}
