//! Two sources of chance. Each is a voltage behind a resistance.
//!   "noise transistor": a transistor whose base and emitter are fed backwards until they break down, which hisses. ASSUMED: 8 volts, 10 kohm and
//!     how loud (`HISS`); makers picked such transistors by hand and no data sheet promises any of it. The hiss is white up to half the sample rate.
//!   "random voltage": a new voltage, anywhere from 0 to 10 V with the same chance, whenever the clock rises through 2.5 V, held until the next one.
//!     In the machine a processor does this. ASSUMED: evenly spread.
use super::{bbd::mix, chip::{Out, STATE}};

pub(super) const NAMES: &[&str] = &["noise transistor", "random voltage"];
/// output, ground, clock (the noise transistor has none)
pub(super) const PINS: [usize; 2] = [2, 3];
const HISS: f64 = 25e-6; // volts per square root of a hertz
const INSIDE: [f64; 2] = [10e3, 100.0];

#[derive(Clone, Copy)]
pub(super) struct Chance {
    random: bool,
    pub(super) seed: u64,
}
impl Chance {
    pub fn new(name: &str, seed: u64) -> Option<Chance> {
        NAMES.iter().position(|n| *n == name).map(|k| Chance { random: k == 1, seed })
    }
    pub fn pins(&self) -> usize {
        PINS[self.random as usize]
    }
    pub fn ohms(&self) -> f64 {
        INSIDE[self.random as usize]
    }
    /// Evenly spread between 0 and 1, and always the same one for the same `i`.
    fn at(&self, i: f64) -> f64 {
        (mix(self.seed ^ mix((i as u64).wrapping_mul(0x9e3779b97f4a7c15))) >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Memory: how many were drawn, the clock of the sample before.
    pub fn run(&self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let clock = v[2] - v[1];
        let mut n = s[0];
        if h > 0.0 && (!self.random || s[1] < 2.5 && clock >= 2.5) {
            n += 1.0;
        }
        let volts = if self.random {
            10.0 * self.at(n)
        } else if h > 0.0 {
            // an even spread of width 1 is 1/sqrt(12) loud
            8.0 + (self.at(n) - 0.5) * HISS * (12.0 * 0.5 / h).sqrt()
        } else {
            8.0
        };
        let mut src = [0.0; 16];
        src[0] = volts / self.ohms() * power;
        (src, [n, clock, 0.0, 0.0, 0.0, 0.0, 0.0])
    }
}
