//! Magnetic tape running past a record head and three playback heads.
//!
//! The oxide is made of particles that turn over at a field of their own (`HC`, with a spread) and feel their neighbours. While a spot of tape leaves the
//! record head, the fast bias field fades and each particle keeps the direction of its last turn. That adds up, exactly, to a curve without
//! memory from the signal's field to what stays on the tape, one per depth, so the bias need not be computed as a signal. Six numbers were fitted
//! to the data sheet of a studio tape (level, treble, sensitivity and distortion over bias, three speeds): most of it within 1.5 dB.
//!
//! The tape is a row of cells of `CELL` micrometres. When one is full, the curve gives the magnetisation of its layers, and a fixed set of weights over the
//! cells around it gives the flux a playback head finds there: deep layers and short waves count less, the gap averages. All of that depends on
//! places on the tape and not on time, so it is done once, and a head only has to look its place up. Its voltage is how fast the flux changes.
//!
//! Left out: print-through, dropouts, the bumps of the lowest notes from the head's shape, and old sound the erase head leaves.
use super::bbd::chance;
use super::chip::{Out, STATE};
use std::sync::OnceLock;

/// Pins: record head, playback heads 1 to 3, ground, then three that a real one does not have: speed in cm/s, unsteadiness in percent and bias
/// in dB over what is right for this tape, as volts.
pub(super) const PINS: usize = 8;
/// Ohms of a head's winding.
pub(super) const INSIDE: f64 = 300.0;

const CELL: f64 = 2.0; // micrometres
const SIDE: usize = 64; // cells to either side that a head hears
const TAPS: usize = 2 * SIDE + 1;
const LAYERS: usize = 5;
const EDGES: [f64; LAYERS + 1] = [0.0, 0.04, 0.12, 0.3, 0.6, 1.0]; // of the oxide's thickness
/// Fitted to the data sheet: only ratios to `HC` count.
const HC: f64 = 39.9; // kA/m
const SPREAD: f64 = 0.093;
const NEIGHBOURS: f64 = 2.16;
const SHAPE: f64 = 2.25;
const NEAR: f64 = 0.2; // micrometres between tape and record head
const BIAS: f64 = 204.0; // kA/m in the record gap
const RECORD_GAP: f64 = 7.0;
const OXIDE: f64 = 15.0;
const FULL: f64 = 2320.0 / 320.0; // flux of the fully magnetised tape, over the reference flux of 320 nWb/m
/// The biases worked out beforehand, dB; between them it is a mix.
const BIASES: [f64; 7] = [-9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0];
const CURVE: usize = 1024;
const HIGHEST: f64 = 250.0; // kA/m, end of the curves

pub(super) struct Kind {
    heads: [f64; 3], // millimetres behind the record head
    near: f64,       // micrometres between tape and playback heads
    gap: f64,        // of the playback heads, micrometres
    amps: f64,       // rms current of the record head for the reference flux at 1 kHz
    volts: f64,      // rms from a playback head for it
    hiss: f64,       // magnetisation of a cell by chance, over the full one
    turn: f64,       // millimetres of tape per turn of the motor
}
pub(super) const NAMES: &[&str] = &["3 heads"];
fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        // spacing of the heads from recordings of an echo machine of 1980, 1 : 2.333 : 3.774; 22 mm by its drawing. Service notes: 1.5 Vpp over 6.8k into the
        // record head and 15 mVpp from a playback head. That this is the reference flux, the hiss and the playback heads' contact are ours
        "3 heads" => Kind { heads: [22.0, 51.33, 83.03], near: 1.0, gap: 3.0, amps: 77e-6, volts: 5.3e-3, hiss: 1.3e-3, turn: 7.8 },
        _ => return None,
    })
}

/// Everything about one bias that does not change: curves per layer, and weights per layer and cell.
#[derive(Clone)]
struct Set {
    curve: Vec<[f32; LAYERS]>,
    weight: Vec<[f32; TAPS]>,
}
/// Share of the particles whose neighbours' field is below `u`: a bell somewhat boxier than the usual one.
struct Below(Vec<f64>);
impl Below {
    const STEP: f64 = 0.01;
    fn new() -> Below {
        let mut sum = vec![0.0];
        let f = |x: f64| (-(x / NEIGHBOURS).powf(SHAPE) / SHAPE).exp();
        for i in 0..2000 {
            let x = i as f64 * Self::STEP;
            sum.push(sum[i] + Self::STEP / 6.0 * (f(x) + 4.0 * f(x + 0.5 * Self::STEP) + f(x + Self::STEP)));
        }
        let all = 2.0 * sum[2000];
        Below(sum.iter().map(|s| s / all).collect())
    }
    fn at(&self, u: f64) -> f64 {
        let x = (u.abs() / Self::STEP).min(1999.0);
        let (i, part) = (x as usize, x.fract());
        0.5 + u.signum() * (self.0[i] + part * (self.0[i + 1] - self.0[i]))
    }
}
/// Middle and weight of `n` equal pieces.
fn pieces(n: usize, from: f64, to: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..n).map(move |i| (from + (to - from) * (i as f64 + 0.5) / n as f64, 1.0 / n as f64))
}
impl Set {
    fn new(kind: &Kind, below: &Below, bias_db: f64) -> Set {
        let b = BIAS * 10f64.powf(bias_db / 20.0);
        // coercivities: a bell over three spreads
        let bell: f64 = pieces(16, -3.0, 3.0).map(|(z, _)| (-0.5 * z * z).exp()).sum();
        let hard: Vec<(f64, f64)> = pieces(16, -3.0, 3.0).map(|(z, _)| (HC * (SPREAD * z).exp(), (-0.5 * z * z).exp() / bell)).collect();
        let kept = |s: f64, c: f64, q: f64| {
            let (hi, lo) = (s * (b + q) - c, c - s * (b - q));
            if lo < hi { 2.0 * below.at(c * q / b) - 1.0 } else { below.at(hi) + below.at(lo) - 1.0 }
        };
        let field = |y: f64| 2.0 / std::f64::consts::PI * (RECORD_GAP / (2.0 * y)).atan(); // over that in the gap
        let mut set = Set { curve: vec![[0.0; LAYERS]; CURVE + 1], weight: vec![[0.0; TAPS]; LAYERS] };
        for l in 0..LAYERS {
            let depths: Vec<(f64, f64)> = pieces(6, OXIDE * EDGES[l], OXIDE * EDGES[l + 1]).collect();
            let share = EDGES[l + 1] - EDGES[l];
            for (i, row) in set.curve.iter_mut().enumerate() {
                let q = HIGHEST * (i as f64 / CURVE as f64).powi(2);
                row[l] = (FULL * share * depths.iter().map(|(y, w)| w * hard.iter().map(|(c, v)| v * kept(field(y + NEAR), *c, q)).sum::<f64>()).sum::<f64>()) as f32;
            }
            // how much a weak signal leaves at each depth, and how far behind the gap: where the bias has faded to the coercivity
            let mut left = vec![];
            for (y, w) in &depths {
                for (c, v) in &hard {
                    let (y, a) = (y + NEAR, RECORD_GAP / 2.0);
                    let t = (std::f64::consts::PI * (c / b).clamp(1e-4, 0.9999)).tan();
                    left.push((y - NEAR + kind.near, (2.0 * a * y / t - y * y + a * a).max(0.0).sqrt(), w * v * kept(field(y), *c, 1.0)));
                }
            }
            let all: f64 = left.iter().map(|x| x.2).sum::<f64>().max(1e-12);
            // waves from endless down to two cells
            const WAVES: usize = 200;
            let top = std::f64::consts::PI / CELL;
            for (k, _) in pieces(WAVES, 0.0, top) {
                let g = 0.5 * k * kind.gap;
                let (mut re, mut im) = (0.0, 0.0);
                for (y, x, w) in &left {
                    let a = w / all * (-k * y).exp() * g.sin() / g;
                    re += a * (k * x).cos();
                    im += a * (k * x).sin();
                }
                for (j, w) in set.weight[l].iter_mut().enumerate() {
                    let x = (j as f64 - SIDE as f64) * CELL;
                    *w += ((re * (k * x).cos() + im * (k * x).sin()) / WAVES as f64) as f32;
                }
            }
            // what lies further away still counts for the lowest notes
            let rest = (1.0 - set.weight[l].iter().sum::<f32>()) / TAPS as f32;
            set.weight[l].iter_mut().for_each(|w| *w += rest);
        }
        set
    }
    fn mix(&mut self, a: &Set, b: &Set, t: f32) {
        let go = |to: &mut f32, a: f32, b: f32| *to = a + t * (b - a);
        for (i, row) in self.curve.iter_mut().enumerate() {
            (0..LAYERS).for_each(|l| go(&mut row[l], a.curve[i][l], b.curve[i][l]));
        }
        for (l, row) in self.weight.iter_mut().enumerate() {
            (0..TAPS).for_each(|j| go(&mut row[j], a.weight[l][j], b.weight[l][j]));
        }
    }
}
fn sets() -> &'static [Set] {
    static SETS: OnceLock<Vec<Set>> = OnceLock::new();
    SETS.get_or_init(|| {
        let (kind, below) = (kind(NAMES[0]).unwrap(), Below::new());
        BIASES.iter().map(|b| Set::new(&kind, &below, *b)).collect()
    })
}

const LATELY: usize = 1024; // cells whose layers are kept, a power of two

pub(super) struct Tape {
    kind: Kind,
    now: Set,
    bias: f64,                       // of `now`, dB
    kept: Vec<[f32; 2 * LATELY]>, // magnetisation of the last cells per layer, written twice so that any stretch lies in one piece
    flux: Vec<f32>,                  // along the tape
    field: f64,                      // kA/m per ampere in the record head
    seed: u64,
}

impl Tape {
    pub fn new(name: &str, seed: u64) -> Option<Tape> {
        let kind = kind(name)?;
        let now = sets()[3].clone();
        let cells = (kind.heads[2] * 1e3 / CELL) as usize + 4 * LATELY;
        // slope of the curve at the reference flux (peak 1.414)
        let want = std::f64::consts::SQRT_2;
        let i = now.curve.iter().position(|r| r.iter().sum::<f32>() as f64 > want).unwrap_or(CURVE);
        let field = HIGHEST * (i as f64 / CURVE as f64).powi(2) / (want * kind.amps);
        Some(Tape { now, bias: 0.0, kept: vec![[0.0; 2 * LATELY]; LAYERS], flux: vec![0.0; cells.next_power_of_two()], field, seed, kind })
    }
    fn set_bias(&mut self, db: f64) {
        let db = db.clamp(BIASES[0], BIASES[BIASES.len() - 1]);
        if (db - self.bias).abs() < 0.02 {
            return;
        }
        self.bias = db;
        let x = (db - BIASES[0]) / 3.0;
        let i = (x as usize).min(BIASES.len() - 2);
        self.now.mix(&sets()[i], &sets()[i + 1], (x - i as f64) as f32);
    }
    /// Cell `n` has passed the record gap under the mean field `q`.
    fn write(&mut self, n: u64, q: f64) {
        let x = (q.abs() / HIGHEST).min(1.0).sqrt() * CURVE as f64;
        let i = (x as usize).min(CURVE - 1);
        // the table is even in the root of the field
        let (lo, hi) = (i as f64 * i as f64, (i as f64 + 1.0) * (i as f64 + 1.0));
        let part = ((x * x - lo) / (hi - lo)) as f32;
        let (a, b) = (self.now.curve[i], self.now.curve[i + 1]);
        let hiss = (self.kind.hiss * FULL * chance(self.seed, n)[0]) as f32;
        let sign = q.signum() as f32;
        let at = n as usize % LATELY;
        for l in 0..LAYERS {
            let m = sign * (a[l] + part * (b[l] - a[l])) + hiss * (EDGES[l + 1] - EDGES[l]) as f32;
            self.kept[l][at] = m;
            self.kept[l][at + LATELY] = m;
        }
        let from = (n as usize + LATELY - (TAPS - 1)) % LATELY;
        let mut sum = 0.0;
        for l in 0..LAYERS {
            // weight j belongs to the cell j - SIDE before the middle one: newest first
            let near: &[f32; TAPS] = self.kept[l][from..from + TAPS].try_into().unwrap();
            let w = &self.now.weight[l];
            let mut lanes = [0.0f32; 8];
            for k in 0..TAPS / 8 {
                for (i, s) in lanes.iter_mut().enumerate() {
                    *s += near[8 * k + i] * w[TAPS - 1 - 8 * k - i];
                }
            }
            sum += lanes.iter().sum::<f32>() + near[TAPS - 1] * w[0];
        }
        let len = self.flux.len();
        self.flux[n as usize & (len - 1)] = sum;
    }
    /// Flux at a place given in cells, by a cubic through four of them.
    fn flux_at(&self, place: f64) -> f64 {
        if place < 2.0 {
            return 0.0;
        }
        let (i, t) = (place as u64, place.fract());
        let f = |k: u64| self.flux[(i + k - 1) as usize & (self.flux.len() - 1)] as f64;
        let (a, b, c, d) = (f(0), f(1), f(2), f(3));
        b + t * ((c - b) - (1.0 - t) / 6.0 * ((d - 3.0 * c + 3.0 * b - a) * (t + 1.0) + 3.0 * (c - 2.0 * b + a)))
    }
    /// How far the speed is off, in shares of `unst`: once per turn of the motor, and slowly by chance (friction of the loose tape).
    fn off(&self, place: f64) -> f64 {
        let slow = |cells: f64, which: u64| {
            let x = place / cells;
            let (i, t) = (x as u64, x.fract());
            let t = t * t * (3.0 - 2.0 * t);
            let f = |i| chance(self.seed ^ which, i)[0];
            f(i) + t * (f(i + 1) - f(i))
        };
        let mm = place * CELL * 1e-3;
        0.5 * (std::f64::consts::TAU * mm / self.kind.turn).sin() + 0.8 * slow(40e3 / CELL, 0x51) + 0.4 * slow(9e3 / CELL, 0x52)
    }

    /// Memory: tape past the record head so far, in cells; current of the sample before; the running cell's sum of field; the heads' flux.
    /// `h` = 0: find the resting point, where a head gives nothing.
    pub fn run(&mut self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let mut src = [0.0; 16];
        let ground = v[4];
        let now = (v[0] - ground) / INSIDE;
        if h == 0.0 {
            return (src, [0.0, now, 0.0, 0.0, 0.0, 0.0, 0.0]);
        }
        if s[0] == 0.0 {
            self.flux.fill(0.0);
            self.kept.iter_mut().for_each(|k| k.fill(0.0));
        }
        self.set_bias(v[7]);
        let speed = v[5].clamp(0.5, 200.0) * (1.0 + 0.01 * v[6].clamp(0.0, 20.0) * self.off(s[0])).max(0.1) * power.max(0.02);
        let cells = speed * 1e4 / CELL * h; // this sample
        let (begin, end) = (s[0], s[0] + cells);
        let (mut at, mut sum) = (begin, s[2]);
        while at < end {
            let edge = at.floor() + 1.0;
            let to = edge.min(end);
            let middle = (0.5 * (at + to) - begin) / cells;
            sum += (to - at) * self.field * (s[1] + (now - s[1]) * middle);
            if to == edge {
                self.write(at as u64, sum);
                sum = 0.0;
            }
            at = to;
        }
        let mut next = [end, now, sum, 0.0, 0.0, 0.0, 0.0];
        let volts = self.kind.volts / (std::f64::consts::TAU * 1e3);
        for i in 0..3 {
            // a finished cell's flux belongs to the place `SIDE` cells before it
            let place = end - 0.5 - self.kind.heads[i] * 1e3 / CELL + SIDE as f64;
            let flux = self.flux_at(place);
            next[3 + i] = flux;
            src[1 + i] = volts * (flux - s[3 + i]) / h / INSIDE;
        }
        (src, next)
    }
}
