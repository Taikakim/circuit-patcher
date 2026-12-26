//! The core of ARP's oscillator module 4027-1 (drawing B-4027, 1973): the transistor pair's current pulls a capacitor down from 12 V to 5 V, a
//! comparator (Z1a, Z1b, Q5) then opens a JFET (Q3) that fills it again within 1.4 millionths of a second. A second JFET (Q4) reads the voltage.
//! Around it, on the 2600's board 2-1: the comparator that cuts the pulse (A15 with CR14) and the two transistors that fold the sawtooth into a
//! triangle (Q1, Q2). As in `sawcore`, all of this is followed exactly from corner to corner instead of being solved.
//!
//! Where the numbers come from: ngspice, with every transistor of the drawing (2N3904, 2N3906, CA3046; for ARP's own JFETs one that closes at -2.5 V,
//! ASSUMED). Against it the pitch is right within 3 cents from 1.4 to 65 kHz, and within 7 cents with the big capacitor of the low range.
//! What a changed part inside would do (Q3 to Q5, Z1, R9, R11 to R16, C2) can therefore not be heard.
use super::{chip::{Out, STATE}, sawcore::{HIGH, OUT, SERIES}};

pub(super) const NAME: &str = "ARP 4027-1";
/// Volts on the capacitor where the filling begins, and where it ends.
const LOW: f64 = 4.85;
const FULL: f64 = 11.957;
/// Filling: towards this voltage, through these ohms (R9 and the JFET).
const TOWARDS: f64 = 15.0;
const FILL: f64 = 1708.0;
/// What the gate of Q3 pushes onto the capacitor when it opens and takes away when it closes, in coulombs: 0.3 and 0.07 V on 680 pF. And the farads of
/// the JFETs and Q2, which add to it.
const PUSH: f64 = 2e-10;
const PULL: f64 = 0.457e-10;
const STRAY: f64 = 7.27e-12;
/// The transistor that draws the current draws 1/80 more for every volt more on the capacitor. Its collector is held here in the middle.
const MIDDLE: f64 = 8.45;
const EARLY: f64 = 80.0;
/// The follower Q4 (less the 0.3 % that R10 takes from the 100 ohm of this pin), and the sawtooth at pin 5 as Z1c to Z1e give it out here: volts at 0 V on the capacitor, volts per volt, and a slight bend. The comparator and the
/// folding pair go by the second one: changing R10, R20, R22 or R24 changes the sawtooth's own output, but not the pulse, triangle and sine.
const FOLLOWER: [f64; 2] = [2.214, 0.9773];
const SAW: [f64; 3] = [16.7436, -1.38959, -0.001204];
/// The comparator A15 has no capacitor, but its own bit of one has to be charged by a difference that grows as slowly as the sawtooth rises: it goes low
/// sqrt(SLOW / slope) seconds late (5 us at 220 Hz). It goes high LATE seconds after the sawtooth has fallen past the pulse width.
const SLOW: f64 = 5.25e-8;
const LATE: f64 = 1.07e-6;
/// The comparator's output, which R6, R7 and C3 pass on to the pitch: that is what keeps high notes in tune.
const RESET: [f64; 2] = [-5.005, 14.82];
/// The folding pair: R113 and R114 mix sawtooth and trimmer at the base of Q1.
const MIX: [f64; 2] = [39.0 / 41.2, 2.2 / 41.2];
/// Volts there without the base current of Q1 (up to 80 uA, 0.16 V), and at the collector of Q2 with R119 to 15 V and R123 to ground: from ngspice, straight lines in between are within 4 mV.
/// Down until Q2 is fully open, then up with the sawtooth. The corner is round because it opens gradually.
const FOLD: [[f64; 2]; 20] = [
    [-0.60, 10.0109], [-0.53, 10.0084], [-0.48, 9.9991], [-0.43, 9.9776], [-0.38, 9.9466], [-0.20, 9.8038], [0.12, 9.5183], [0.78, 8.9029], [1.77, 7.9615],
    [3.05, 6.7324], [4.68, 5.1579], [4.73, 5.1162], [4.76, 5.1087], [4.80, 5.1212], [4.85, 5.1521], [5.02, 5.2906], [5.33, 5.5724], [5.83, 6.0443],
    [7.41, 7.5662], [11.00, 11.0539],
];

/// What feeds that collector, seen as one voltage behind one resistor: the pin gives out a current.
const OPEN: f64 = 15.0 * 30.1 / 45.1;
const SOURCE: f64 = 15e3 * 30.1 / 45.1;

/// Pins: current, follower, range (1 V: the big capacitor is connected), ground, symmetry trimmer, pulse width, big capacitor, pulse, comparator, fold, capacitor.
#[derive(Clone)]
pub(super) struct Core {
    pub c: f64,
    pub slow: f64,
}
fn folded(x: f64) -> f64 {
    let k = FOLD.iter().skip(1).position(|p| x < p[0]).unwrap_or(FOLD.len() - 2);
    let [[a, u], [b, w]] = [FOLD[k], FOLD[k + 1]];
    (OPEN - u - (w - u) * (x - a) / (b - a)) / SOURCE
}
impl Core {
    pub fn current(v: &[f64; 16]) -> f64 {
        ((v[3] + MIDDLE - v[0]) / SERIES).max(0.0)
    }
    /// Memory: the capacitor's voltage; 1 while it is being filled; the share of follower, pulse, comparator and fold in the next sample; seconds until A15 has
    /// gone high.
    pub fn run(&self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let g = v[3];
        let i = Core::current(v);
        let c = STRAY + self.c + self.slow * (v[2] - g).clamp(0.0, 1.0);
        let (width, trim) = (v[5] - g, MIX[1] * (v[4] - g));
        let saw = |x: f64| SAW[0] + x * (SAW[1] + x * SAW[2]);
        let (mut rise, seen) = (s[6], width + (SLOW * -SAW[1] * i / c).sqrt());
        let base = |x: f64| MIX[0] * saw(x) + trim;
        let (mut sum, mut late) = ([0.0; 4], [0.0; 4]);
        let next;
        if h > 0.0 {
            let (mut x, mut filling, mut t) = (s[0], s[1] > 0.5, 0.0);
            for _ in 0..400 {
                // towards where, how fast, and until when. Both are exponential curves, cut into pieces that are nearly straight
                let (to, tau, end, piece) = if filling { (TOWARDS - i * FILL, FILL * c, FULL, 0.2 * FILL * c) } else { (MIDDLE - EARLY, EARLY * c / i.max(1e-15), LOW, 2.0 * c / i.max(1e-15)) };
                let change = if (x - end) * (to - end) >= 0.0 && x != end { 0.0 } else if (to - end) * (end - x) > 0.0 { tau * ((x - to) / (end - to)).ln() } else { f64::INFINITY };
                let dt = change.min(piece).min(h - t);
                let y = if dt == change { end } else { to + (x - to) * (-dt / tau).exp() };
                let mut line = |k: usize, a: f64, b: f64, t: f64, dt: f64| {
                    sum[k] += 0.5 * (a + b) * dt;
                    late[k] += (0.5 * (a + b) * t + (a + 2.0 * b) * dt / 6.0) * dt;
                };
                line(0, x, y, t, dt);
                // when the sawtooth passes the pulse width, and the corners of the fold
                let share = |a: f64, b: f64, at: f64| ((at - a) / (b - a)).clamp(0.0, 1.0);
                let (a, b) = (saw(x), saw(y));
                let level = if filling { width } else { seen };
                if a > level && b <= level {
                    rise = t + share(a, b, level) * dt + LATE;
                }
                let (from, to) = (if a > level { t + share(a, b, level) * dt } else { t }, if b > level { t + share(a, b, level) * dt } else { t + dt });
                if a.min(b) < level && to > from.max(rise) {
                    line(1, 1.0, 1.0, from.max(rise), to - from.max(rise));
                }
                if filling {
                    line(2, 1.0, 1.0, t, dt);
                }
                let (a, b) = (base(x), base(y));
                let (mut from, mut at) = (a, 0.0);
                let mut corner = |c: f64| {
                    if (c - from) * (b - c) > 0.0 {
                        let to = share(a, b, c) * dt;
                        line(3, folded(from), folded(c), t + at, to - at);
                        (from, at) = (c, to);
                    }
                };
                if a < b { FOLD.iter().for_each(|p| corner(p[0])) } else { FOLD.iter().rev().for_each(|p| corner(p[0])) }
                line(3, folded(from), folded(b), t + at, dt - at);
                (x, t) = (y, t + dt);
                if dt == change {
                    x += if filling { -PULL / c } else { PUSH / c };
                    filling = !filling;
                } else if t >= h * (1.0 - 1e-12) {
                    break;
                }
            }
            let coming = late.map(|x| x / (h * h));
            for k in 0..4 {
                sum[k] = sum[k] / h - coming[k] + s[2 + k];
            }
            next = [x, filling as u8 as f64, coming[0], coming[1], coming[2], coming[3], (rise - h).max(0.0)];
        } else {
            let fold = (0..32).map(|k| folded(base(LOW + (FULL - LOW) * (k as f64 + 0.5) / 32.0))).sum::<f64>() / 32.0;
            sum = [MIDDLE, ((width - saw(FULL)) / (saw(LOW) - saw(FULL))).clamp(0.0, 1.0), 0.0, fold];
            next = [MIDDLE, 0.0, 0.5 * sum[0], 0.5 * sum[1], 0.0, 0.5 * sum[3], 0.0];
        }
        let mut src = [0.0; 16];
        src[0] = MIDDLE / SERIES * power;
        src[1] = (FOLLOWER[0] + FOLLOWER[1] * sum[0]) / OUT * power;
        src[7] = sum[1] * HIGH / OUT * power;
        src[8] = (RESET[0] + (RESET[1] - RESET[0]) * sum[2]) / OUT * power;
        (src[9], src[10]) = (-sum[3] * power, next[0]);
        (src, next)
    }
}
