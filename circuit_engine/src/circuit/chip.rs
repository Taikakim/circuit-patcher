//! Chips that are described by what they do instead of by their parts: a few ordinary resistors at their pins, and currents out of the pins worked
//! out once per sample from the voltages of the sample before, so there is nothing for the solver to iterate on. Outputs with edges are a
//! weighted mean over two samples (weights rise over the first and fall over the second), which softens the edges just enough for the sample rate.
use super::{arp4027, jp4, bbd::Bbd, chance::Chance, flipflops, sawcore::Core, tape::Tape, thyratron, vco3340};

/// Numbers remembered between samples. They are taken back if a sample is worked out again; anything else a chip keeps must come out the same then.
pub(super) const STATE: usize = 7;
/// Current into each pin's node, and what to remember.
pub(super) type Out = ([f64; 16], [f64; STATE]);

#[derive(Clone)]
pub(super) enum What {
    Vco { c: f64 }, // farads on pin 11
    Bbd(Bbd),
    Tape(Box<Tape>),
    Saw(Core),
    Arp(arp4027::Core),
    Jp4(jp4::Core),
    Gas(thyratron::Core),
    FlipFlops,
    Chance(Chance),
}
#[derive(Clone)]
pub(super) struct Chip {
    pub n: [usize; 16], // nodes; pins that do not exist are at ground
    pub dev: usize,     // its first entry among the devices
    pub what: What,
    pub src: [f64; 16],
    pub next: [f64; STATE],
}
impl Chip {
    pub fn new(nodes: &[usize], dev: usize, what: What) -> Chip {
        Chip { n: std::array::from_fn(|i| nodes.get(i).copied().unwrap_or(0)), dev, what, src: [0.0; 16], next: [0.0; STATE] }
    }
    /// Take the voltages and the memory of the last sample; set `src` and `next`. `h` = seconds, 0 = find the resting point: stand still,
    /// and give out mean values. `power` = how far the supplies are up.
    pub fn run(&mut self, v: [f64; 16], s: [f64; STATE], h: f64, power: f64) {
        (self.src, self.next) = match &mut self.what {
            What::Vco { c } => vco3340::run(*c, &v, s, h, power),
            What::Bbd(b) => b.run(&v, s, h, power),
            What::Tape(t) => t.run(&v, s, h, power),
            What::Saw(c) => c.run(&v, s, h, power),
            What::Arp(c) => c.run(&v, s, h, power),
            What::Jp4(c) => c.run(&v, s, h, power),
            What::Gas(c) => c.run(&v, s, h, power),
            What::Chance(c) => c.run(&v, s, h, power),
            What::FlipFlops => flipflops::run(&v, s, h, power),
        };
    }
    /// An oscillator: what charges its capacitor, as a current for a sawtooth of always the same height.
    pub fn charging(&self, v: [f64; 16]) -> Option<f64> {
        match self.what {
            What::Vco { .. } => Some(vco3340::current(&v)),
            What::Saw(_) => Some(Core::current(&v) / (v[2] - v[3])), // up to a threshold that two resistors set
            What::Arp(_) => Some(arp4027::Core::current(&v)),
            What::Jp4(_) => Some(jp4::Core::current(&v) / jp4::SWING), // the loop round it has settled by then
            What::Gas(ref c) => Some(c.speed(&v)),
            _ => None,
        }
    }
    /// The pin that capacitor is on, from 0.
    pub fn capacitor(&self) -> usize {
        if let What::Gas(_) = self.what { 7 } else { 10 }
    }
    /// An oscillator's capacitor, which it works out by itself.
    pub fn farads(&mut self) -> Option<&mut f64> {
        match &mut self.what {
            What::Vco { c } | What::Saw(Core { c, .. }) | What::Arp(arp4027::Core { c, .. }) | What::Jp4(jp4::Core { c, .. }) | What::Gas(thyratron::Core { c, .. }) => Some(c),
            _ => None,
        }
    }
    /// One more, on another pin, that a switch adds: the pin, and where to note its size.
    pub fn more_farads(&mut self) -> Option<(usize, &mut f64)> {
        match &mut self.what {
            What::Arp(c) => Some((self.n[6], &mut c.slow)),
            What::Jp4(c) => Some((self.n[6], &mut c.ramp)),
            What::Gas(c) => Some((self.n[6], &mut c.more)),
            _ => None,
        }
    }
    /// The memory now comes from another chip of this kind. A delay line or a tape does not get what was under way in it: it starts empty.
    pub fn taken_over(&self, s: &mut f64) {
        if let What::Bbd(_) | What::Tape(_) = self.what {
            *s = 0.0;
        }
    }
}
