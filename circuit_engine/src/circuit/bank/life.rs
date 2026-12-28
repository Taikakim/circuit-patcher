//! What makes parts unsteady: their own noise, and transistors that slowly warm and cool. Both are switched on in `Spread`.
//!
//! Noise: every part is a small current that is new in each sample, white up to half the internal rate. A resistor makes 4kT/R (A2/Hz) between its ends; a
//! transistor 2qI from collector to emitter, a diode 2qI, and an OTA's output about 4qI, from the currents that flow just now. The rest is up to the
//! circuit: where an emitter sits on another transistor most of it runs in a circle and is never heard, as in reality. An op-amp's noise is a
//! voltage between its inputs. Left out: flicker noise (louder below some 100 Hz), base currents, currents given by formulas, CMOS gates.
//! Against ngspice's noise analysis: see `tests/life.rs`.
//!
//! A circuit with a knob "hiss" has all of its parts' noise times that knob.
//!
//! Drift: every transistor has its own small temperature difference that wanders about within `SLOW` seconds. Two that make an exponential
//! converter then disagree by some cents, so oscillators and filters drift, each its own way. Chips worked out as a whole do not take part.
use super::*;

const FOUR_KT: f64 = 4.0 * 1.380649e-23 * 300.15;
const Q: f64 = 1.602176634e-19;
const TICK: usize = 64; // samples between looks at the currents
const SLOW: f64 = 15.0;
/// An OTA's output: the pair and the mirrors that carry its current to the output add up to about twice the noise of the control current.
const MIRRORS: f64 = 2.0;

/// What a source is made of.
#[derive(Clone, Copy)]
enum Of {
    Link(usize),
    Transistor(usize),
    Diode(usize),
    Ota(usize),
}
pub(super) struct Life<const W: usize> {
    noise: bool,
    drift: f64, // rms cents of an exponential converter
    random: [u64; W],
    wait: usize,
    /// Rows a current flows into and out of, and how large: rms of a sample * sqrt 12. Sources with one end only are added up per row.
    pairs: Vec<([usize; 2], V<W>)>,
    singles: Vec<(usize, V<W>)>,
    parts: Vec<(Of, bool, usize)>, // (what, a pair?, which of them)
    amps: Vec<V<W>>, // op-amps: volts
    warm: Vec<f64>, // of each transistor, spread 1
    is: Vec<f64>,   // at rest
}

#[inline(always)]
fn chance<const W: usize>(random: &mut [u64; W]) -> V<W> {
    for r in random.iter_mut() {
        *r ^= *r << 13;
        *r ^= *r >> 7;
        *r ^= *r << 17;
    }
    V(std::array::from_fn(|l| f64::from_bits(random[l] >> 12 | 0x3ff0_0000_0000_0000) - 1.5))
}

impl<const W: usize> Life<W> {
    pub(super) fn new(b: &Bank<W>) -> Option<Box<Self>> {
        let c = &b.lane[0];
        if !c.noise && c.drift == 0.0 {
            return None;
        }
        let none = b.extra.len() - 1;
        let is_cap = |k: usize| b.caps.iter().any(|q| q.0 == k);
        let mut all: Vec<(Of, [usize; 2])> = (0..b.links.len()).filter(|k| !is_cap(*k)).map(|k| (Of::Link(k), [b.links[k].a, b.links[k].b].map(|n| b.to(n)))).collect();
        all.extend(b.bjts.iter().enumerate().map(|(i, q)| (Of::Transistor(i), [q.rows[0], q.rows[2]])));
        all.extend(b.diodes.iter().enumerate().map(|(i, d)| (Of::Diode(i), d.rows)));
        all.extend(c.otas.iter().enumerate().map(|(i, o)| (Of::Ota(i), [b.to(o.0), none])));
        let (mut pairs, mut singles, mut parts) = (vec![], Vec::<(usize, V<W>)>::new(), vec![]);
        for (of, [x, y]) in all {
            if x == y {
                continue;
            }
            if x != none && y != none {
                parts.push((of, true, pairs.len()));
                pairs.push(([x, y], V::ZERO));
            } else {
                let row = x.min(y); // the other one is `none`, the last
                let at = singles.iter().position(|s| s.0 == row).unwrap_or_else(|| {
                    singles.push((row, V::ZERO));
                    singles.len() - 1
                });
                parts.push((of, false, at));
            }
        }
        Some(Box::new(Life {
            noise: c.noise, drift: c.drift, random: std::array::from_fn(|l| b.lane[l].luck | 1), wait: 0, pairs, singles, parts,
            amps: vec![V::ZERO; b.opamps.len()], warm: vec![0.0; b.flat.is.len()], is: b.flat.is.to_vec(),
        }))
    }
    /// How strong every source is with the currents that flow now, and where the temperatures went.
    #[inline(never)]
    fn look(&mut self, b: &mut Bank<W>) {
        let h = b.lane[0].h;
        if self.drift > 0.0 {
            if self.warm.iter().all(|w| *w == 0.0) { // not all alike at the start
                self.warm.chunks_mut(W).for_each(|w| w.copy_from_slice(&(chance(&mut self.random) * 12f64.sqrt()).0));
            }
            let step = TICK as f64 * h / SLOW;
            let k = self.drift / 1200.0 * std::f64::consts::LN_2 / 2f64.sqrt();
            for ((warm, is), rest) in self.warm.chunks_mut(W).zip(b.flat.is.chunks_mut(W)).zip(self.is.chunks(W)) {
                let kick = chance(&mut self.random) * (24.0 * step).sqrt();
                for l in 0..W {
                    warm[l] += kick.0[l] - step * warm[l];
                    is[l] = rest[l] * (k * warm[l]).exp();
                }
            }
        }
        if !self.noise {
            return;
        }
        let shot = |is: f64, u: f64, nvt: f64| 2.0 * Q * (is * (u / nvt).min(32.0).exp()).min(0.1);
        self.pairs.iter_mut().for_each(|p| p.1 = V::ZERO);
        self.singles.iter_mut().for_each(|p| p.1 = V::ZERO);
        for (of, pair, at) in &self.parts {
            let power = match *of {
                Of::Link(k) => b.links[k].g * FOUR_KT,
                Of::Transistor(i) => {
                    let q = &b.bjts[i];
                    let (be, bc) = ((b.v[q.b] - b.v[q.e]) * q.sign, (b.v[q.b] - b.v[q.c]) * q.sign);
                    V(std::array::from_fn(|l| shot(b.flat.is[i * W + l], be.0[l], VT) + shot(b.flat.is[i * W + l], bc.0[l], VT)))
                }
                Of::Diode(i) => {
                    let d = &b.diodes[i];
                    (b.v[d.a] - b.v[d.b]).with(d.is, |u, is| shot(is, u, d.nvt))
                }
                Of::Ota(i) => {
                    let (_, control, low, is, nvt) = b.lane[0].otas[i];
                    (b.v[control] - b.v[low]).map(|u| MIRRORS * shot(is, u, nvt))
                }
            };
            if *pair { self.pairs[*at].1 += power } else { self.singles[*at].1 += power }
        }
        // white up to half the sample rate, from a random number that is spread evenly over a width of 1
        let size = |p: f64| (p / (2.0 * h) * 12.0).sqrt();
        self.pairs.iter_mut().for_each(|p| p.1 = p.1.map(size));
        self.singles.iter_mut().for_each(|p| p.1 = p.1.map(size));
        self.amps.iter_mut().zip(&b.opamps).for_each(|(a, o)| *a = V::all(size(o.k.hiss.powi(2))));
    }
    /// After a sample is committed: everything the next one needs.
    pub(super) fn step(&mut self, b: &mut Bank<W>) {
        if self.wait == 0 {
            self.wait = TICK;
            self.look(b);
        }
        self.wait -= 1;
        if self.noise {
            b.extra.fill(V::ZERO);
            for (row, size) in &self.singles {
                b.extra[*row] = chance(&mut self.random) * *size;
            }
            for ([x, y], size) in &self.pairs {
                let i = chance(&mut self.random) * *size;
                b.extra[*x] += i;
                b.extra[*y] -= i;
            }
            for (i, size) in self.amps.iter().enumerate() {
                b.hiss[i] = chance(&mut self.random) * *size;
                b.push[i] = b.hiss[i];
            }
            if let Some(k) = b.lane[0].calm {
                let loud = b.knobs[k].map(|k| k.clamp(0.0, 1.0));
                b.extra.iter_mut().for_each(|e| *e = *e * loud);
                b.hiss.iter_mut().zip(b.push.iter_mut()).for_each(|(h, p)| (*h, *p) = (*h * loud, *h * loud));
            }
        }
    }
}
