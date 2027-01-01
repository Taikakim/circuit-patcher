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
//! Short waves have a second enemy: a magnetised cell sits in the field of its own poles, which points backwards and is the stronger the more closely the
//! direction alternates. Beyond about the coercivity the particles cannot stand it and turn over. So loud treble has a ceiling of its own, far below that
//! of the lows, and pushed harder it gets quieter. Two passes over the cells take away what the field is too strong for (`settle`). Checked against the overload
//! curves in the data sheet of a studio tape at three speeds and 1 to 16 kHz: 1 dB rms; without it treble came out up to 12 dB too loud.
//!
//! The coating is not even, and dirt lifts the tape now and then: density and distance change along the tape, by chance (`rough`, `drops`). That is noise that
//! only exists together with sound, and short losses in which the treble goes first.
//!
//! Left out: print-through and old sound the erase head leaves.
use super::bbd::chance;
use super::chip::{Out, STATE};
use std::sync::OnceLock;

/// Pins: record head, playback heads 1 to 3, ground, then five that a real one does not have: speed in cm/s, unsteadiness in percent, bias in dB
/// over what is right for this tape, how many micrometres wear and dirt keep the tape away from the playback heads, and how much of the
/// tape's hiss there is (1 = all), as volts. A machine with "free heads" has six more: which tape is on it (1 = the first of `STOCKS`), how many millimetres
/// each playback head is behind the record head, how uneven the coating is (1 = like a good one), and dropouts per metre.
pub(super) fn pins(name: &str) -> usize {
    if kind(name).is_some_and(|k| k.free) { 16 } else { 10 }
}
/// Ohms of a head's winding.
pub(super) const INSIDE: f64 = 300.0;

const SIDE: usize = 64; // cells to either side that a head hears
const TAPS: usize = 2 * SIDE + 1;
const REACH: usize = 24; // cells to either side whose poles a cell feels
const NEAR_BY: usize = 2 * REACH + 1;
const LAYERS: usize = 5;
const EDGES: [f64; LAYERS + 1] = [0.0, 0.04, 0.12, 0.3, 0.6, 1.0]; // of the oxide's thickness
/// Fitted to the data sheet of the first tape: fields over its coercivity `HC`; other tapes scale with theirs.
const HC: f64 = 39.9; // kA/m
const SPREAD: f64 = 0.093;
const NEIGHBOURS: f64 = 2.16;
const SHAPE: f64 = 2.25;
const NEAR: f64 = 0.2; // micrometres between tape and record head
const DEEPEST: f64 = 0.7356; // bias: that much more than the coercivity over this, at the bottom of the oxide. 204 kA/m in the gap for the first tape
/// Where a particle gives in to the field of the poles, over the coercivity, how softly, and how much is taken away per pass.
const STANDS: f64 = 0.9;
const SOFTLY: f64 = 0.12;
const PASS: f32 = 1.3;
/// The biases worked out beforehand, dB; between them it is a mix.
const BIASES: [f64; 7] = [-9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0];
/// Worn heads worked out beforehand, micrometres further from the tape.
const WORN: [f64; 6] = [0.0, 1.0, 2.0, 4.0, 8.0, 16.0];
/// `rough` and `drops` lift the tape by up to this much more.
const LIFT: f64 = 8.0;
const CURVE: usize = 1024;
const REFERENCE: f64 = 320.0; // nWb/m

/// A tape, and the heads that go with it: a cassette is 5 um thin and runs over finer gaps.
struct Stock {
    hc: f64,         // coercivity, oersted
    flux: f64,       // of the fully magnetised tape, nWb/m
    oxide: f64,      // micrometres
    record_gap: f64, // micrometres
    gap: f64,        // of the playback heads
    near: f64,       // micrometres between tape and playback heads
    cell: f64,       // micrometres
    hiss: f64,       // magnetisation of a cell by chance, over the full one
}
const STOCKS: [Stock; 6] = [
    // studio tape: RTM SM911, all from its data sheet, the hiss too (`hiss_of_the_tapes`); the contact is ours
    Stock { hc: 320.0, flux: 2320.0, oxide: 15.0, record_gap: 7.0, gap: 3.0, near: 1.0, cell: 2.0, hiss: 2.6e-4 },
    // long-play tape: RTM LPR35, likewise
    Stock { hc: 320.0, flux: 1800.0, oxide: 11.0, record_gap: 7.0, gap: 3.0, near: 1.0, cell: 2.0, hiss: 2.5e-4 },
    // an early oxide tape of the fifties: figures assumed, no data sheet at hand
    Stock { hc: 275.0, flux: 1110.0, oxide: 12.0, record_gap: 7.0, gap: 4.0, near: 1.6, cell: 2.0, hiss: 1.4e-3 },
    // cassettes. Type I: coercivity and thickness from the data sheet of RTM's C90; its full flux and the other two are typical figures
    Stock { hc: 370.0, flux: 750.0, oxide: 5.0, record_gap: 3.0, gap: 1.0, near: 0.5, cell: 0.8, hiss: 1.65e-3 },
    Stock { hc: 570.0, flux: 800.0, oxide: 5.0, record_gap: 3.0, gap: 1.0, near: 0.5, cell: 0.8, hiss: 1.7e-3 },
    Stock { hc: 1100.0, flux: 1150.0, oxide: 3.5, record_gap: 3.0, gap: 1.0, near: 0.5, cell: 0.8, hiss: 1.0e-3 },
];
impl Stock {
    fn full(&self) -> f64 {
        self.flux / REFERENCE
    }
    fn hard(&self) -> f64 {
        self.hc / 320.0 // over the first tape
    }
    fn bias(&self) -> f64 {
        DEEPEST * HC * self.hard() * std::f64::consts::FRAC_PI_2 / (self.record_gap / (2.0 * (self.oxide + NEAR))).atan()
    }
    fn highest(&self) -> f64 {
        250.0 * self.hard().max(self.bias() / 204.0) // kA/m, end of the curves
    }
    /// The coercivity over the full magnetisation: the field of the poles is that much of the latter when it equals the former.
    fn stands(&self) -> f64 {
        STANDS * HC * self.hard() / (self.flux * 1e-9 / (self.oxide * 1e-6) / (4e-7 * std::f64::consts::PI) * 1e-3)
    }
}

#[derive(Clone)]
pub(super) struct Kind {
    heads: [f64; 3], // millimetres behind the record head
    amps: f64,       // rms current of the record head for the reference flux at 1 kHz
    volts: f64,      // rms from a playback head for it
    turn: f64,       // millimetres of tape per turn of the motor
    bump: [f64; 2],  // the playback heads' pole faces: width in millimetres, and how much of the flux their far edge picks up
    hiss: f64,       // over that of the tape on a full track
    free: bool,      // tape and places of the heads are pins
}
pub(super) const NAMES: &[&str] = &["3 heads", "free heads"];
/// Furthest place of a free head, millimetres.
const FURTHEST: f64 = 200.0;
fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        // spacing of the heads from recordings of an echo machine of 1980, 1 : 2.333 : 3.774; 22 mm by its drawing. Service notes: 1.5 Vpp over 6.8k into the
        // record head and 15 mVpp from a playback head. That this is the reference flux and the playback heads' contact are ours; so is the hiss, 6 dB over
        // a full track's for a track a quarter as wide
        "3 heads" => Kind { heads: [22.0, 51.33, 83.03], amps: 77e-6, volts: 5.3e-3, turn: 7.8, bump: [0.0; 2], hiss: 2.0, free: false },
        // nobody's machine. Pole faces 3 mm wide: half a wave at 63 Hz and 38 cm/s, where real ones have their bump of 1 to 3 dB
        "free heads" => Kind { heads: [FURTHEST; 3], amps: 77e-6, volts: 5.3e-3, turn: 30.0, bump: [3.0, 0.25], hiss: 1.0, free: true },
        _ => return None,
    })
}

/// Everything about one bias that does not change: curves per layer, magnetisation over the full one, and weights per layer and cell.
#[derive(Clone)]
struct Set {
    curve: Vec<[f32; LAYERS]>,
    weight: Vec<[f32; TAPS]>, // for each of `WORN`, all layers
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
    fn new(stock: &Stock, below: &Below, bias_db: f64) -> Set {
        let b = stock.bias() * 10f64.powf(bias_db / 20.0);
        // coercivities: a bell over three spreads
        let bell: f64 = pieces(16, -3.0, 3.0).map(|(z, _)| (-0.5 * z * z).exp()).sum();
        let hard: Vec<(f64, f64)> = pieces(16, -3.0, 3.0).map(|(z, _)| (HC * stock.hard() * (SPREAD * z).exp(), (-0.5 * z * z).exp() / bell)).collect();
        let kept = |s: f64, c: f64, q: f64| {
            let (hi, lo) = (s * (b + q) - c, c - s * (b - q));
            let of = |u: f64| below.at(u / stock.hard());
            if lo < hi { 2.0 * of(c * q / b) - 1.0 } else { of(hi) + of(lo) - 1.0 }
        };
        let field = |y: f64| 2.0 / std::f64::consts::PI * (stock.record_gap / (2.0 * y)).atan(); // over that in the gap
        let mut set = Set { curve: vec![[0.0; LAYERS]; CURVE + 1], weight: vec![[0.0; TAPS]; LAYERS * WORN.len()] };
        for l in 0..LAYERS {
            let depths: Vec<(f64, f64)> = pieces(6, stock.oxide * EDGES[l], stock.oxide * EDGES[l + 1]).collect();
            let share = EDGES[l + 1] - EDGES[l];
            for (i, row) in set.curve.iter_mut().enumerate() {
                let q = stock.highest() * (i as f64 / CURVE as f64).powi(2);
                row[l] = (depths.iter().map(|(y, w)| w * hard.iter().map(|(c, v)| v * kept(field(y + NEAR), *c, q)).sum::<f64>()).sum::<f64>()) as f32;
            }
            // how much a weak signal leaves at each depth, and how far behind the gap: where the bias has faded to the coercivity
            let mut left = vec![];
            for (y, w) in &depths {
                for (c, v) in &hard {
                    let (y, a) = (y + NEAR, stock.record_gap / 2.0);
                    let t = (std::f64::consts::PI * (c / b).clamp(1e-4, 0.9999)).tan();
                    left.push((y - NEAR + stock.near, (2.0 * a * y / t - y * y + a * a).max(0.0).sqrt(), w * v * kept(field(y), *c, 1.0)));
                }
            }
            let all: f64 = left.iter().map(|x| x.2).sum::<f64>().max(1e-12);
            // waves from endless down to two cells
            const WAVES: usize = 200;
            let top = std::f64::consts::PI / stock.cell;
            for (k, _) in pieces(WAVES, 0.0, top) {
                let g = 0.5 * k * stock.gap;
                let (mut re, mut im) = (0.0, 0.0);
                for (y, x, w) in &left {
                    let a = w / all * (-k * y).exp() * g.sin() / g;
                    re += a * (k * x).cos();
                    im += a * (k * x).sin();
                }
                for j in 0..TAPS {
                    let x = (j as f64 - SIDE as f64) * stock.cell;
                    let w = (re * (k * x).cos() + im * (k * x).sin()) / WAVES as f64;
                    WORN.iter().enumerate().for_each(|(i, far)| set.weight[i * LAYERS + l][j] += (w * (-k * far).exp()) as f32);
                }
            }
            // what lies further away still counts for the lowest notes
            for worn in set.weight.iter_mut().skip(l).step_by(LAYERS) {
                let rest = (1.0 - worn.iter().sum::<f32>()) / TAPS as f32;
                worn.iter_mut().for_each(|w| *w = (*w + rest) * (stock.full() * share) as f32);
            }
        }
        set
    }
    /// The first five rows of weights become those for `worn`, the next five those with the tape lifted by `LIFT` more.
    fn mix(&mut self, a: &Set, b: &Set, t: f32, worn: f64) {
        let go = |to: &mut f32, a: f32, b: f32| *to = a + t * (b - a);
        for (i, row) in self.curve.iter_mut().enumerate() {
            (0..LAYERS).for_each(|l| go(&mut row[l], a.curve[i][l], b.curve[i][l]));
        }
        for (first, worn) in [(0, worn), (LAYERS, worn + LIFT)] {
            let i = WORN[1..WORN.len() - 1].iter().filter(|w| **w <= worn).count();
            let (part, i) = (((worn - WORN[i]) / (WORN[i + 1] - WORN[i])) as f32, i * LAYERS);
            let far = |s: &Set, l: usize, j: usize| s.weight[i + l][j] + part * (s.weight[i + LAYERS + l][j] - s.weight[i + l][j]);
            for (l, row) in self.weight[first..].iter_mut().enumerate().take(LAYERS) {
                (0..TAPS).for_each(|j| go(&mut row[TAPS - 1 - j], far(a, l, j), far(b, l, j))); // as the cells lie: oldest first
            }
        }
    }
}
/// All biases of one tape.
fn sets(stock: usize) -> &'static [Set] {
    static SETS: [OnceLock<Vec<Set>>; STOCKS.len()] = [const { OnceLock::new() }; STOCKS.len()];
    SETS[stock].get_or_init(|| {
        let below = Below::new();
        std::thread::scope(|s| {
            let jobs = BIASES.map(|b| (s.spawn({ let below = &below; move || Set::new(&STOCKS[stock], below, b) }),));
            jobs.into_iter().map(|j| j.0.join().unwrap()).collect()
        })
    })
}
/// How much of each cell nearby counts into the average that the poles of a layer make: what is missing from it is the field.
fn poles(stock: &Stock) -> [[f32; NEAR_BY]; LAYERS] {
    std::array::from_fn(|l| {
        let y = stock.oxide * 0.5 * (EDGES[l] + EDGES[l + 1]);
        let x = |j: usize| (j as f64 - REACH as f64) * stock.cell;
        let bell = |j: usize, y: f64| (((x(j) + 0.5 * stock.cell) / y).atan() - ((x(j) - 0.5 * stock.cell) / y).atan()) / std::f64::consts::PI;
        let w: [f64; NEAR_BY] = std::array::from_fn(|j| 0.5 * (bell(j, y) + bell(j, stock.oxide - y)));
        let rest = (1.0 - w.iter().sum::<f64>()) / NEAR_BY as f64;
        w.map(|w| (w + rest) as f32)
    })
}
fn wide() -> bool {
    #[cfg(target_arch = "x86_64")]
    return is_x86_feature_detected!("avx2") && is_x86_feature_detected!("popcnt");
    #[cfg(not(target_arch = "x86_64"))]
    false
}
/// Sum of products, eight at a time and one.
#[inline(always)]
fn dot<const N: usize>(a: &[f32], b: &[f32; N]) -> f32 {
    let a: &[f32; N] = a.try_into().unwrap();
    let mut lanes = [0.0f32; 8];
    for k in 0..N / 8 {
        for (i, s) in lanes.iter_mut().enumerate() {
            *s += a[8 * k + i] * b[8 * k + i];
        }
    }
    lanes.iter().sum::<f32>() + a[N - 1] * b[N - 1]
}

const LATELY: usize = 1024; // cells whose layers are kept, a power of two

#[derive(Clone)]
struct Row([[f32; 2 * LATELY]; LAYERS]); // a cell per layer, written twice so that any stretch lies in one piece
impl Row {
    fn put(&mut self, n: u64, l: usize, m: f32) {
        let at = n as usize % LATELY;
        self.0[l][at] = m;
        self.0[l][at + LATELY] = m;
    }
    /// `N` cells from `n` on.
    fn from<const N: usize>(&self, n: u64, l: usize) -> &[f32] {
        let at = n as usize % LATELY;
        &self.0[l][at..at + N]
    }
}
/// Cells that share one look at the coating.
const FEW: u64 = 8;
/// Cells between the record head and the last one whose flux is known.
const BEHIND: usize = SIDE + 2 * REACH;

#[derive(Clone)]
pub(super) struct Tape {
    kind: Kind,
    stock: usize,
    now: Set,
    set: [f64; 2],     // bias in dB and wear of `now`
    kept: Vec<Row>,    // magnetisation of the last cells: as recorded, and after each pass of `settle`
    poles: [[f32; NEAR_BY]; LAYERS],
    loud: u64,         // the last cell that may be too much for itself
    flux: Vec<f32>,    // along the tape
    total: Vec<f64>,   // of the flux up to there, for the pole faces
    field: f64,        // kA/m per ampere in the record head
    patch: (u64, [f64; 2], [f64; 2]), // which few cells, plus one, and the coating at both ends
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
    wide: bool,
    pub(super) seed: u64,
}

impl Tape {
    pub fn new(name: &str, seed: u64) -> Option<Tape> {
        let kind = kind(name)?;
        if kind.free {
            // all the tapes at once, or changing them would make the sound wait
            std::thread::scope(|s| (0..STOCKS.len()).for_each(|i| drop(s.spawn(move || sets(i)))));
        }
        let finest = if kind.free { STOCKS.iter().map(|s| s.cell).fold(9.0, f64::min) } else { STOCKS[0].cell };
        let cells = ((kind.heads[2] * 1e3 / finest) as usize + 4 * LATELY).next_power_of_two();
        let total = vec![0.0; if kind.bump[1] > 0.0 { cells } else { 0 }];
        let mut t = Tape { now: sets(0)[3].clone(), stock: 0, set: [0.0; 2], kept: vec![Row([[0.0; 2 * LATELY]; LAYERS]); 3], poles: poles(&STOCKS[0]), loud: 0, flux: vec![0.0; cells], total, field: 0.0, patch: (0, [0.0; 2], [0.0; 2]), wide: wide(), seed, kind };
        t.load(0);
        Some(t)
    }
    /// Another tape: the machine is adjusted to it, so that the same sound gives the same flux.
    fn load(&mut self, stock: usize) {
        (self.stock, self.set) = (stock, [0.0; 2]);
        let (all, of) = (sets(stock), &STOCKS[stock]);
        self.now.mix(&all[3], &all[4], 0.0, 0.0);
        self.poles = poles(of);
        // slope of the curve at a third of the reference flux, whose peak is 1 here. For the first tape: at the reference itself, as in the fit
        let want = if stock == 0 { 1.0 } else { 0.3 };
        let flux = |r: &[f32; LAYERS]| (0..LAYERS).map(|l| r[l] as f64 * (EDGES[l + 1] - EDGES[l])).sum::<f64>() * of.full();
        let i = self.now.curve.iter().position(|r| flux(r) > want).unwrap_or(CURVE);
        self.field = of.highest() * (i as f64 / CURVE as f64).powi(2) / (std::f64::consts::SQRT_2 * self.kind.amps * want);
    }
    fn blank(&mut self) {
        self.flux.fill(0.0);
        self.total.fill(0.0);
        self.kept.iter_mut().flat_map(|k| &mut k.0).for_each(|k| k.fill(0.0));
        self.loud = 0;
        self.patch.0 = 0;
    }
    fn set_to(&mut self, db: f64, worn: f64) {
        let to = [db.clamp(BIASES[0], BIASES[BIASES.len() - 1]), worn.clamp(0.0, 8.0)];
        if to.iter().zip(self.set).all(|(a, b)| (a - b).abs() < 0.02) {
            return;
        }
        self.set = to;
        let x = (to[0] - BIASES[0]) / 3.0;
        let i = (x as usize).min(BIASES.len() - 2);
        let all = sets(self.stock);
        self.now.mix(&all[i], &all[i + 1], (x - i as f64) as f32, to[1]);
    }
    /// Cell `n` has passed the record gap under the mean field `q`.
    fn write(&mut self, n: u64, q: f64, faults: [f64; 3]) {
        #[cfg(target_arch = "x86_64")]
        if self.wide {
            // the same steps, compiled for eight numbers at once; `wide` says the processor can
            #[target_feature(enable = "avx2,popcnt")]
            fn wide(t: &mut Tape, n: u64, q: f64, faults: [f64; 3]) {
                t.write_any(n, q, faults)
            }
            return unsafe { wide(self, n, q, faults) };
        }
        self.write_any(n, q, faults)
    }
    #[inline(always)]
    fn write_any(&mut self, n: u64, q: f64, [hiss, rough, drops]: [f64; 3]) {
        let stock = &STOCKS[self.stock];
        let x = (q.abs() / stock.highest()).min(1.0).sqrt() * CURVE as f64;
        let i = (x as usize).min(CURVE - 1);
        // the table is even in the root of the field
        let (lo, hi) = (i as f64 * i as f64, (i as f64 + 1.0) * (i as f64 + 1.0));
        let part = ((x * x - lo) / (hi - lo)) as f32;
        let (a, b) = (self.now.curve[i], self.now.curve[i + 1]);
        let hiss = if hiss > 0.0 { (hiss * stock.hiss * chance(self.seed, n)[0]) as f32 } else { 0.0 };
        let [dense, lift] = if rough > 0.0 || drops > 0.0 {
            // both change slowly: worked out every few cells, straight between
            let (block, part) = (n / FEW, (n % FEW) as f64 / FEW as f64);
            if self.patch.0 != block + 1 {
                let at = |b: u64| self.coating((b * FEW) as f64 * stock.cell, rough, drops);
                self.patch = (block + 1, at(block), at(block + 1));
            }
            let (_, a, b) = self.patch;
            [a[0] + part * (b[0] - a[0]), a[1] + part * (b[1] - a[1])]
        } else {
            [1.0, 0.0]
        };
        let sign = (q.signum() * dense) as f32;
        let (stands, soft) = (stock.stands() as f32, (SOFTLY * stock.stands()) as f32);
        for l in 0..LAYERS {
            let m = sign * (a[l] + part * (b[l] - a[l])) + hiss;
            let m = if m.abs() < 1e-12 { 0.0 } else { m }; // numbers near the smallest there are take the processor a hundred times as long
            self.kept[0].put(n, l, m);
            // the field is at most twice the largest cell nearby
            if 2.0 * m.abs() > stands - soft {
                self.loud = n;
            }
        }
        // the neighbours to both sides have to be known: each pass lags behind
        let n = n + (4 * LATELY) as u64; // keeps the places below positive
        for pass in 0..2 {
            let at = n - ((pass + 1) * REACH) as u64;
            let busy = self.loud > 0 && n <= self.loud + (4 * LATELY + 4 * REACH) as u64;
            for l in 0..LAYERS {
                let old = self.kept[pass].from::<1>(at, l)[0];
                let mut m = old;
                if busy {
                    let field = old - dot(self.kept[pass].from::<NEAR_BY>(at - REACH as u64, l), &self.poles[l]);
                    let over = field.abs() - stands;
                    let over = if over > soft { over } else if over > -soft { (over + soft) * (over + soft) / (4.0 * soft) } else { 0.0 };
                    m -= PASS * over * field.signum();
                }
                self.kept[pass + 1].put(at, l, m);
            }
        }
        let from = n - (2 * REACH + TAPS - 1) as u64;
        let sum = |first: usize| (0..LAYERS).map(|l| dot(self.kept[2].from::<TAPS>(from, l), &self.now.weight[first + l])).sum::<f32>();
        let mut flux = sum(0);
        if lift > 0.0 {
            flux += lift.min(1.5) as f32 * (sum(LAYERS) - flux);
        }
        let k = n as usize & (self.flux.len() - 1);
        let k = (k + self.flux.len() - 4 * LATELY % self.flux.len()) & (self.flux.len() - 1);
        self.flux[k] = flux;
        if !self.total.is_empty() {
            let before = self.total[(k + self.total.len() - 1) & (self.total.len() - 1)];
            self.total[k] = before + flux as f64;
        }
    }
    /// The coating at a place in micrometres: how dense, and how far the tape is lifted there, in shares of `LIFT`.
    fn coating(&self, um: f64, rough: f64, drops: f64) -> [f64; 2] {
        // fine and coarse patches, 0.2 % each
        let dense = if rough > 0.0 { 1.0 + 2e-3 * rough * (self.slow(um / 40.0, 0x61) + self.slow(um / 400.0, 0x62)) } else { 1.0 };
        let mut lift = if rough > 0.0 { 6e-3 * rough * (1.0 + self.slow(um / 60.0, 0x63)).max(0.0) } else { 0.0 };
        if drops > 0.0 {
            // one place in 4 mm of tape, 0.5 to 2 mm long
            let (i, x) = ((um / 4e3) as u64, um / 4e3 % 1.0);
            let [luck, size] = chance(self.seed ^ 0x64, i);
            // the share of a bell beyond z, near enough
            let z = (2.0 * (250.0 / drops.min(125.0)).ln()).sqrt() - 0.6;
            if luck > z {
                let half = 0.15 + 0.05 * size.clamp(-2.0, 2.0);
                let y = ((x - 0.5).abs() / half).min(1.0);
                lift += (1.2 + 0.4 * size).max(0.3) * (1.0 - y * y).powi(2);
            }
        }
        [dense, lift]
    }
    /// Chance that changes smoothly, once per unit of `x`.
    fn slow(&self, x: f64, which: u64) -> f64 {
        let (i, t) = (x as u64, x.fract());
        let t = t * t * (3.0 - 2.0 * t);
        let f = |i| chance(self.seed ^ which, i)[0];
        let a = f(i);
        a + t * (f(i + 1) - a)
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
    /// Mean flux that the far edge of a head's pole face sees: rounded, so over a stretch of the tape.
    fn edge(&self, place: f64) -> f64 {
        let cell = STOCKS[self.stock].cell;
        let (middle, half) = (place - self.kind.bump[0] * 1e3 / cell, 0.25 * self.kind.bump[0] * 1e3 / cell);
        if middle - half < 2.0 {
            return 0.0;
        }
        let total = |x: f64| {
            let f = |k: u64| self.total[k as usize & (self.total.len() - 1)];
            f(x as u64) + x.fract() * (f(x as u64 + 1) - f(x as u64))
        };
        (total(middle + half) - total(middle - half)) / (2.0 * half)
    }
    /// How far the speed is off, in shares of `unst`: once per turn of the motor, slowly by chance (friction of the loose tape), and fast, where the tape rubs
    /// over the heads like a bow over a string: 3 kHz, a rough edge around every loud high note.
    fn off(&self, place: f64, time: f64) -> f64 {
        let mm = place * STOCKS[self.stock].cell * 1e-3;
        0.5 * (std::f64::consts::TAU * mm / self.kind.turn).sin() + 0.8 * self.slow(mm / 40.0, 0x51) + 0.4 * self.slow(mm / 9.0, 0x52)
            + 0.08 * self.slow(time * 400.0, 0x53) * (std::f64::consts::TAU * 3.1e3 * time).sin()
    }

    /// Memory: tape past the record head so far, in cells; current of the sample before; the running cell's sum of field; the heads' flux; seconds.
    /// `h` = 0: find the resting point, where a head gives nothing.
    pub fn run(&mut self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let mut src = [0.0; 16];
        let ground = v[4];
        let now = (v[0] - ground) / INSIDE;
        if h == 0.0 {
            return (src, [0.0, now, 0.0, 0.0, 0.0, 0.0, 0.0]);
        }
        let stock = if self.kind.free { (v[10].round().max(1.0) as usize - 1).min(STOCKS.len() - 1) } else { 0 };
        let mut s = s;
        if s[0] == 0.0 || stock != self.stock {
            self.blank();
            (s[0], s[2]) = (0.0, 0.0);
            s[3..6].fill(0.0);
        }
        if stock != self.stock {
            self.load(stock);
        }
        let cell = STOCKS[stock].cell;
        let faults = if self.kind.free { [v[9].clamp(0.0, 4.0), v[14].clamp(0.0, 20.0), v[15].clamp(0.0, 100.0)] } else { [self.kind.hiss * v[9].clamp(0.0, 4.0), 1.0, 0.0] };
        self.set_to(v[7], v[8]);
        let speed = v[5].clamp(0.5, 200.0) * (1.0 + 0.01 * v[6].clamp(0.0, 20.0) * if v[6] > 0.0 { self.off(s[0], s[6]) } else { 0.0 }).max(0.1) * power.max(0.02);
        let cells = speed * 1e4 / cell * h; // this sample
        let (begin, end) = (s[0], s[0] + cells);
        let (mut at, mut sum) = (begin, s[2]);
        while at < end {
            let edge = at.floor() + 1.0;
            let to = edge.min(end);
            let middle = (0.5 * (at + to) - begin) / cells;
            sum += (to - at) * self.field * (s[1] + (now - s[1]) * middle);
            if to == edge {
                self.write(at as u64, sum, faults);
                sum = 0.0;
            }
            at = to;
        }
        let mut next = [end, now, sum, 0.0, 0.0, 0.0, s[6] + h];
        let volts = std::f64::consts::SQRT_2 * self.kind.volts / (std::f64::consts::TAU * 1e3);
        for i in 0..3 {
            // a finished cell's flux belongs to the place `BEHIND` cells before it
            let mm = if self.kind.free { v[11 + i].clamp(0.3, FURTHEST) } else { self.kind.heads[i] };
            let place = end - 0.5 - mm * 1e3 / cell + BEHIND as f64;
            let mut flux = self.flux_at(place);
            if !self.total.is_empty() {
                flux -= self.kind.bump[1] * self.edge(place);
            }
            next[3 + i] = flux;
            src[1 + i] = volts * (flux - s[3 + i]) / h / INSIDE;
        }
        (src, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{SQRT_2, TAU};

    /// A sine of `amps` rms through the tape, at `speed` cm/s: what head 1 gives, in volts, once it has arrived.
    fn play(hz: f64, amps: f64, [speed, unsteady, bias]: [f64; 3], sr: f64, seconds: f64) -> Vec<f64> {
        let mut t = Tape::new("3 heads", 1).unwrap();
        let mut v = [0.0; 16];
        (v[5], v[6], v[7]) = (speed, unsteady, bias);
        let mut s = t.run(&v, [0.0; STATE], 0.0, 1.0).1;
        let start = ((2.3 / speed + 0.02) * sr) as usize;
        let n = (seconds * sr) as usize;
        (0..start + n).map(|i| {
            v[0] = SQRT_2 * amps * INSIDE * (TAU * hz * i as f64 / sr).sin();
            let (src, next) = t.run(&v, s, 1.0 / sr, 1.0);
            s = next;
            src[1] * INSIDE
        }).skip(start).collect()
    }
    /// rms of one frequency. The window forgives a length that does not fit.
    fn tone(x: &[f64], hz: f64, sr: f64) -> f64 {
        let (mut re, mut im, mut all, x_len) = (0.0, 0.0, 0.0, x.len() as f64);
        for (i, x) in x.iter().enumerate() {
            let w = 1.0 - (TAU * (i as f64 + 0.5) / x_len).cos();
            let a = TAU * hz * i as f64 / sr;
            (re, im, all) = (re + w * x * a.cos(), im + w * x * a.sin(), all + w);
        }
        SQRT_2 * (re * re + im * im).sqrt() / all
    }
    const REF: f64 = 77e-6;
    fn db(x: f64) -> f64 {
        20.0 * x.log10()
    }

    /// Against the particle model in Python (`tape_fit.py` in the lab repo), which was fitted to a tape's data sheet.
    #[test]
    fn like_the_model_it_was_worked_out_from() {
        let sr = 192e3;
        // speed, bias, then dB over 1 kHz at 500 Hz, 2, 4 and 8 kHz
        for (speed, bias, want) in [
            (11.0, -3.0, [-4.81, 3.68, 5.38, 4.08]),
            (11.0, 0.0, [-4.41, 2.99, 3.76, 1.55]),
            (11.0, 3.0, [-4.09, 2.47, 2.47, -0.89]),
            (20.0, 0.0, [-5.11, 4.26, 6.99, 7.4]),
            (34.0, -3.0, [-5.62, 5.23, 9.7, 12.76]),
            (34.0, 0.0, [-5.48, 4.95, 8.92, 11.19]),
            (34.0, 3.0, [-5.36, 4.73, 8.31, 9.96]),
        ] {
            let l = |hz: f64| db(tone(&play(hz, 0.1 * REF, [speed, 0.0, bias], sr, 0.1), hz, sr));
            let one = l(1e3);
            let got = [500.0, 2e3, 4e3, 8e3].map(|f| l(f) - one);
            println!("{speed} cm/s, bias {bias}: {got:.2?}, 1 kHz {:.2} dB", one + 20.0 - db(5.3e-3));
            assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.8), "{got:?} {want:?}");
        }
        // worn heads: `exp(-2 pi d / wavelength)`
        let worn = |um: f64, hz: f64| {
            let mut t = Tape::new("3 heads", 1).unwrap();
            t.set_to(0.0, um);
            let k = TAU * hz / 2e5; // per micrometre at 20 cm/s
            let mut sum = (0.0, 0.0);
            for l in 0..LAYERS {
                for j in 0..TAPS {
                    let a = k * STOCKS[0].cell * (j as f64 - SIDE as f64);
                    let w = t.now.weight[l][TAPS - 1 - j] as f64 * t.now.curve[40][l] as f64;
                    sum = (sum.0 + w * a.cos(), sum.1 + w * a.sin());
                }
            }
            db(f64::hypot(sum.0, sum.1))
        };
        for (um, hz) in [(2.0, 4e3), (3.0, 8e3), (6.0, 3e3)] {
            let (got, want) = (worn(um, hz) - worn(0.0, hz), -db(std::f64::consts::E) * TAU * hz / 2e5 * um);
            println!("{um} um worn, {hz} Hz: {got:.2} dB, by the formula {want:.2}");
            assert!((got - want).abs() < 0.8);
        }
        // third harmonic in percent of the flux at the reference level and 6 dB over it
        for (bias, want) in [(-3.0, [0.284, 1.416]), (0.0, [0.12, 0.583]), (3.0, [0.075, 0.359])] {
            let got = [1.0, 2.0].map(|level| {
                let x = play(200.0, level * REF, [34.0, 0.0, bias], sr, 0.1);
                100.0 / 3.0 * tone(&x, 600.0, sr) / tone(&x, 200.0, sr)
            });
            println!("bias {bias}: 3rd harmonic {got:.3?} %");
            assert!(got.iter().zip(want).all(|(g, w)| (0.7..1.35).contains(&(g / w))), "{got:?} {want:?}");
        }
    }

    #[test]
    fn heads_hiss_and_steadiness() {
        let sr = 192e3;
        let run = |hz: f64, amps: f64, unsteady: f64, stop: f64, seconds: f64| {
            let mut t = Tape::new("3 heads", 1).unwrap();
            let mut v = [0.0; 16];
            (v[5], v[6], v[9]) = (20.0, unsteady, 1.0);
            let mut s = t.run(&v, [0.0; STATE], 0.0, 1.0).1;
            (0..(seconds * sr) as usize).map(|i| {
                let at = i as f64 / sr;
                v[0] = if at < stop { SQRT_2 * amps * INSIDE * (TAU * hz * at).sin() } else { 0.0 };
                let (src, next) = t.run(&v, s, 1.0 / sr, 1.0);
                s = next;
                [1, 2, 3].map(|p| src[p] * INSIDE)
            }).collect::<Vec<_>>()
        };
        // a short burst arrives at 22, 51.3 and 83 mm
        let x = run(1e3, REF, 0.0, 2e-3, 0.45);
        for (head, mm) in [22.0, 51.33, 83.03].iter().enumerate() {
            let first = x.iter().position(|v| v[head].abs() > 2e-3).unwrap() as f64 / sr;
            println!("head {}: {:.1} ms", head + 1, 1e3 * first);
            assert!((first - mm / 200.0).abs() < 1e-3);
        }
        // hiss up to 20 kHz, by a few narrow bands
        let x: Vec<f64> = run(0.0, 0.0, 0.0, 0.0, 1.11).iter().skip(21120).map(|v| v[0]).collect();
        let band = |hz: f64| (0..20).map(|i| tone(&x, hz + 7.0 * i as f64, sr).powi(2)).sum::<f64>() / 20.0 / 1.5; // per hertz: the window is 1.5 wide
        let power: f64 = (0..20).map(|i| band(500.0 + 1e3 * i as f64) * 1e3).sum();
        println!("hiss {:.1} dB under the reference", db(5.3e-3 / power.sqrt()));
        // how far the time between zeros wanders, in percent
        let wander = |unsteady: f64| {
            let x: Vec<f64> = run(3e3, REF, unsteady, 9.0, 3.0).iter().skip(25000).map(|v| v[0]).collect();
            let zeros: Vec<f64> = x.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f64 - w[0] / (w[1] - w[0])).collect();
            let hz: Vec<f64> = zeros.windows(31).step_by(30).map(|z| 30.0 * sr / (z[30] - z[0]) / 3e3 - 1.0).collect();
            100.0 * (hz.iter().map(|x| x * x).sum::<f64>() / hz.len() as f64).sqrt()
        };
        let (still, off) = (wander(0.0), wander(1.0));
        println!("pitch wanders {still:.3} % rms still, {off:.3} % at 1");
        assert!(still < 0.05 && (0.2..1.2).contains(&off));
    }

    /// A sine through a machine with free heads: pins 5 to 15 as given, head 1 in volts, from `skip` seconds on.
    fn free(hz: f64, amps: f64, pins: [f64; 11], sr: f64, skip: f64, seconds: f64) -> Vec<f64> {
        let mut t = Tape::new("free heads", 1).unwrap();
        let mut v = [0.0; 16];
        v[5..].copy_from_slice(&pins);
        let mut s = t.run(&v, [0.0; STATE], 0.0, 1.0).1;
        (0..((skip + seconds) * sr) as usize).map(|i| {
            v[0] = SQRT_2 * amps * INSIDE * (TAU * hz * i as f64 / sr).sin();
            let (src, next) = t.run(&v, s, 1.0 / sr, 1.0);
            s = next;
            src[1] * INSIDE
        }).skip((skip * sr) as usize).collect()
    }
    /// speed, tape, head 1 in mm, uneven, dropouts; steady, right bias, new heads, no hiss
    fn pins(speed: f64, tape: f64, mm: f64, rough: f64, drops: f64) -> [f64; 11] {
        [speed, 0.0, 0.0, 0.0, 0.0, tape, mm, 100.0, 150.0, rough, drops]
    }
    /// Flux in dB over the reference, from volts.
    fn flux(volts: f64, hz: f64) -> f64 {
        db(volts / 5.3e-3 * 1e3 / hz)
    }

    /// The overload curves of the data sheet (RTM SM911, page 4): the record amplifier is adjusted for a straight line at low level, then turned up.
    #[test]
    fn loud_treble_has_its_own_ceiling() {
        let rows: [(f64, f64, f64, &[(f64, f64)]); 9] = [
            (76.2, 17.5, 1e3, &[(12.0, 11.8), (16.0, 15.2)]),
            (76.2, 17.5, 1e4, &[(10.0, 9.5), (14.0, 11.9), (18.0, 12.5)]),
            (76.2, 17.5, 1.6e4, &[(8.0, 7.6), (12.0, 10.0), (18.0, 10.9)]),
            (38.1, 50.0, 1e3, &[(12.0, 11.7), (16.0, 15.0)]),
            (38.1, 50.0, 1e4, &[(8.0, 7.6), (12.0, 10.9), (18.0, 12.5)]),
            (38.1, 50.0, 1.6e4, &[(8.0, 7.2), (12.0, 9.9), (18.0, 10.3)]),
            (19.05, 50.0, 1e3, &[(12.0, 11.6), (16.0, 14.0)]),
            (19.05, 50.0, 1e4, &[(0.0, -0.3), (4.0, 2.6), (8.0, 3.9), (16.0, 2.5)]),
            (19.05, 50.0, 1.25e4, &[(0.0, -0.5), (4.0, 1.6), (8.0, 1.9), (12.0, 0.5)]),
        ];
        let off: Vec<f64> = std::thread::scope(|s| {
            let jobs: Vec<_> = rows.iter().map(|(speed, us, hz, points)| s.spawn(move || {
                let sr = 384e3;
                let less = -10.0 * (1.0 + (TAU * hz * us * 1e-6).powi(2)).log10(); // the flux a player expects at this frequency
                let get = |amps: f64| flux(tone(&free(*hz, amps, pins(*speed, 1.0, 1.0, 0.0, 0.0), sr, 0.3 / speed + 0.01, 0.03), *hz, sr), *hz);
                let quiet = get(0.03 * REF) - db(0.03);
                let got: Vec<f64> = points.iter().map(|p| get(REF * 10f64.powf((p.0 + less - quiet) / 20.0)) - less).collect();
                println!("{speed} cm/s, {hz} Hz: {points:?}: {got:.1?}");
                got.iter().zip(*points).map(|(g, p)| g - p.1).collect::<Vec<_>>()
            })).collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        let rms = (off.iter().map(|x| x * x).sum::<f64>() / off.len() as f64).sqrt();
        println!("{rms:.2} dB rms off");
        assert!(rms < 1.2 && off.iter().all(|x| x.abs() < 2.8));
    }

    /// The tapes differ the way their figures say, and a free head hears the sound later the further it is.
    #[test]
    fn tapes_and_places() {
        let sr = 192e3;
        let of: Vec<[f64; 6]> = std::thread::scope(|s| {
            let jobs: Vec<_> = (1..=6).map(|k| s.spawn(move || {
                let get = |hz: f64, level: f64, speed: f64| flux(tone(&free(hz, level * REF, pins(speed, k as f64, 1.0, 0.0, 0.0), sr, 0.3 / speed + 0.02, 0.05), hz, sr), hz);
                let most = |hz: f64, speed: f64| [2.0, 4.0, 8.0, 16.0, 32.0].map(|l| get(hz, l, speed)).into_iter().fold(-99.0, f64::max);
                [get(400.0, 0.1, 19.0) + 20.0, get(400.0, 4.0, 19.0), most(1e4, 19.0), most(1e4, 4.76), get(1e4, 0.05, 19.0) - get(400.0, 0.05, 19.0), get(1e4, 0.05, 4.76) - get(400.0, 0.05, 4.76)]
            })).collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        println!("tape: 400 Hz quiet, at +12 dB, loudest 10 kHz at 19 and 4.76 cm/s, quiet 10 kHz over 400 Hz at both");
        of.iter().enumerate().for_each(|(i, r)| println!("{}: {r:.1?}", i + 1));
        assert!(of.iter().all(|r| r[0].abs() < 2.0));
        assert!(of[2][1] < of[1][1] && of[1][1] < of[0][1] && of[3][3] < of[5][3] && of[2][2] < of[1][2]);
        for mm in [0.3, 10.0, 60.0] {
            let x = free(1e3, REF, pins(20.0, 1.0, mm, 0.0, 0.0), sr, 0.0, mm / 200.0 + 0.01);
            let first = x.iter().position(|v| v.abs() > 1e-3).unwrap() as f64 / sr;
            println!("{mm} mm: {:.2} ms", 1e3 * first);
            assert!((first - mm / 200.0).abs() < 1e-3);
        }
        // the bump: half a wave as wide as the pole faces, then a whole one, both against 1 kHz
        let low = |hz: f64| flux(tone(&free(hz, 0.3 * REF, pins(38.1, 1.0, 20.0, 0.0, 0.0), 96e3, 0.2, 0.5), hz, 96e3), hz);
        let [one, bump, dip] = [1e3, 63.5, 127.0].map(low);
        println!("bump {:.2} dB, dip {:.2}", bump - one, dip - one);
        assert!((0.8..3.0).contains(&(bump - one)) && (-3.0..-0.3).contains(&(dip - one)));
    }

    /// An uneven coating makes noise only around a sound; dropouts are short and take the treble first.
    #[test]
    fn uneven_tape() {
        let sr = 96e3;
        let near = |rough: f64, amps: f64| {
            let x = free(3e3, amps, pins(19.0, 1.0, 1.0, rough, 0.0), sr, 0.1, 2.0);
            let side: f64 = (0..60).map(|i| tone(&x, 3e3 + 40.0 + 13.0 * i as f64, sr).powi(2)).sum::<f64>() / 60.0 / (1.5 / 2.0);
            (side * 1600.0).sqrt() // both sides, 40 to 820 Hz away
        };
        let one = 5.3e-3 * 3.0;
        let [none, good, bad, silent] = [(0.0, REF), (1.0, REF), (10.0, REF), (10.0, 0.0)].map(|(r, a)| db((near(r, a) / one).max(1e-9)));
        println!("noise beside a tone at reference level: {none:.1} dB, {good:.1} with a good tape, {bad:.1} with a bad one, {silent:.1} without the tone");
        assert!(none < -75.0 && (-62.0..-46.0).contains(&good) && (bad - good - 20.0).abs() < 3.0 && silent < -100.0);
        let dips = |hz: f64| {
            let x = free(hz, 0.3 * REF, pins(19.0, 1.0, 1.0, 0.0, 10.0), sr, 0.1, 6.0);
            let n = (4.0 * sr / hz) as usize;
            let loud: Vec<f64> = x.chunks(n).map(|c| (c.iter().map(|v| v * v).sum::<f64>() / c.len() as f64).sqrt()).collect();
            let usual = { let mut l = loud.clone(); l.sort_by(f64::total_cmp); l[l.len() / 2] };
            (loud.iter().map(|l| db(l / usual)).fold(0.0, f64::min), loud.windows(2).filter(|w| w[0] >= 0.9 * usual && w[1] < 0.9 * usual).count())
        };
        let (treble, bass) = (dips(8e3), dips(500.0));
        println!("10 dropouts per metre asked, 1.14 m of tape: 8 kHz falls {treble:?} dB and times, 500 Hz {bass:?}");
        assert!(treble.0 < -8.0 && bass.0 > 0.4 * treble.0 && (4..=20).contains(&treble.1));
    }

    /// Hiss of the tapes, A-weighted and through the usual playback curve, against the reference: the figures of the data sheets, or for the ones without, of their kind.
    #[test]
    fn hiss_of_the_tapes() {
        let sr = 96e3;
        let off: Vec<f64> = std::thread::scope(|s| {
            let jobs: Vec<_> = [(1.0, 38.1, 50.0, -60.5), (2.0, 19.05, 50.0, -63.5), (3.0, 19.05, 50.0, -54.0), (4.0, 4.76, 120.0, -52.0), (5.0, 4.76, 70.0, -54.5), (6.0, 4.76, 70.0, -54.0)].into_iter().map(|(k, speed, us, want)| s.spawn(move || {
                let mut p = pins(speed, k, 1.0, 0.0, 0.0);
                p[4] = 1.0;
                let x = free(0.0, 0.0, p, sr, 0.1, 1.0);
                let power: f64 = (0..90).map(|i| {
                    let f = 100.0 + 220.0 * i as f64;
                    let band = (0..4).map(|j| tone(&x, f + 7.0 * j as f64, sr).powi(2)).sum::<f64>() / 4.0 / 1.5 * 220.0;
                    let f2 = f * f;
                    let a = 1.2589 * 12194f64.powi(2) * f2 * f2 / ((f2 + 20.6f64.powi(2)) * (f2 + 12194f64.powi(2)) * ((f2 + 107.7f64.powi(2)) * (f2 + 737.9f64.powi(2))).sqrt());
                    band * (a / f * 1e3).powi(2) * (1.0 + (TAU * f * us * 1e-6).powi(2))
                }).sum();
                let got = db(power.sqrt() / 5.3e-3);
                println!("tape {k} at {speed} cm/s: {got:.1} dB(A), wanted {want}");
                got - want
            })).collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        assert!(off.iter().all(|x| x.abs() < 1.5));
    }

    /// For the record amplifiers of `tapedeck` and `tapeloop`: what a quiet sound loses, dB over 400 Hz.
    #[test]
    #[ignore = "measures"]
    fn losses() {
        std::thread::scope(|s| for k in 1..=6 { for i in 0..5 { s.spawn(move || {
            let speed = 4.7625 * 2f64.powi(i);
            let get = |hz: f64| flux(tone(&free(hz, 0.05 * REF, pins(speed, k as f64, 1.0, 0.0, 0.0), 192e3, 0.3 / speed + 0.02, 0.05), hz, 192e3), hz);
            let one = get(400.0);
            println!("LOSS {k} {i} {:?}", [1e3, 2e3, 4e3, 6e3, 8e3, 1e4, 1.25e4, 1.6e4].map(|hz| (10.0 * (get(hz) - one)).round() / 10.0));
        }); } });
    }

    #[test]
    #[ignore = "measures"]
    fn cost() {
        for (k, speed) in [(1.0, 19.0), (1.0, 76.0), (4.0, 4.76), (4.0, 19.0), (4.0, 76.0)] {
            for level in [0.01, 5.0] {
                let mut t = Tape::new("free heads", 1).unwrap();
                let mut v = [0.0; 16];
                v[5..].copy_from_slice(&pins(speed, k, 1.0, 1.0, 1.0));
                let mut s = t.run(&v, [0.0; STATE], 0.0, 1.0).1;
                let begin = std::time::Instant::now();
                for i in 0..192000 {
                    v[0] = SQRT_2 * level * REF * INSIDE * (TAU * 1e3 * i as f64 / 192e3).sin();
                    s = t.run(&v, s, 1.0 / 192e3, 1.0).1;
                }
                println!("tape {k} at {speed} cm/s, level {level}: {:.2} % of a core", 100.0 * begin.elapsed().as_secs_f64());
            }
        }
        for k in 0..STOCKS.len() {
            let begin = std::time::Instant::now();
            Set::new(&STOCKS[k], &Below::new(), 1.0);
            println!("one set {:.0} ms", 1e3 * begin.elapsed().as_secs_f64());
        }
    }
}
