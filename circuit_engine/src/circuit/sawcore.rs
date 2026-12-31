//! A sawtooth oscillator's core as in the Jupiter-8 (service notes, module board): integrator, comparator and the transistor that empties the
//! capacitor, with the two comparators that cut pulses out of the sawtooth and the pair of transistors that folds it into a triangle.
//! All of these make edges of a few millionths of a second. So they are followed exactly from corner to corner, wherever in the sample a corner
//! falls, instead of being solved; the outputs are a weighted mean over two samples, as in `vco3340`.
//!
//! What it does like the real one: at the upper threshold the comparator (TL080) needs `LATE` until the transistor opens, and the sawtooth goes on
//! rising; then `HOLD` until it closes again. So high notes come out flat, and the trimmer "linearity" is there to make up for it. The resistor in series with the capacitor lifts the sawtooth by a few millivolts, as there.
//! ASSUMED, both times: the slew rate (13 V per microsecond) explains about one microsecond, the rest is the comparator coming out of saturation. The sum
//! was chosen where the trimmer can still undo it: its range fits about 1.8 to 6 microseconds. A real one would have to be measured. Left out: the 0.1 microseconds the capacitor takes to empty, and how
//! the transistors of the fold round off its corner (some 50 mV).
use super::chip::{Out, STATE};

/// in (the current that charges, drawn out of this pin), sawtooth, upper threshold, ground, sync, pulse width, threshold of the square, pulse, square,
/// fold, capacitor
pub(super) const PINS: usize = 11;
pub(super) const NAMES: &[&str] = &["JP-8 VCO-1", "JP-8 VCO-2", super::arp4027::NAME, super::jp4::NAME, super::thyratron::NAME];
/// (pin, pin, ohms), pins from 0. The first is R17, seen from the pair that draws the current: behind it lies the integrator's input, as good as ground.
pub(super) const INSIDE: [(usize, usize, f64); 5] = [(0, 3, SERIES), (1, 3, OUT), (7, 3, OUT), (8, 3, OUT), (10, 3, 1.0)];
pub(super) const SERIES: f64 = 270.0;
pub(super) const OUT: f64 = 100.0;
const LATE: f64 = 1.8e-6;
const HOLD: f64 = 1.3e-6;
pub(super) const HIGH: f64 = 12.9; // a comparator's output less the diode behind it
const SYNC: f64 = 0.5 * HIGH;

#[derive(Clone)]
pub(super) struct Core {
    pub c: f64, // farads on the last pin
    /// The folding pair takes a current out of its pin: sawtooth / `emitter`, until the pin's voltage has come down to the sawtooth. From there on it
    /// holds the pin there: (`open` - sawtooth) / `source`, where these two say what feeds the pin.
    emitter: f64,
    open: f64,
    source: f64,
}
impl Core {
    pub fn new(name: &str) -> Option<Core> {
        // 15 V through 15k against 30k; and through 15k against 39k, with 120k to the sine shaper
        let (open, source) = match name { "JP-8 VCO-1" => (10.0, 10e3), "JP-8 VCO-2" => (9.93, 9.93e3), _ => return None };
        Some(Core { c: 0.0, emitter: 10e3, open, source })
    }
    pub fn current(v: &[f64; 16]) -> f64 {
        ((v[3] - v[0]) / SERIES).max(0.0)
    }
    fn folded(&self, x: f64) -> f64 {
        f64::min(x / self.emitter, (self.open - x) / self.source)
    }
    /// Memory: capacitor voltage; what the comparator is doing (above 0: seconds until it empties the capacitor, below 0: until it lets go, 0: waiting);
    /// sync input of the sample before; the share of sawtooth, pulse, square and fold in the next sample.
    pub fn run(&self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let g = v[3];
        let i = Core::current(v);
        let (top, limits, now) = (v[2] - g, [v[5] - g, v[6] - g], v[4] - g);
        let lift = i * SERIES;
        let corner = self.open * self.emitter / (self.source + self.emitter);
        // sawtooth, pulse, square, fold: sums over the sample, plain and weighted with the time
        let (mut sum, mut late) = ([0.0; 4], [0.0; 4]);
        let next;
        if h > 0.0 {
            let slope = i / self.c;
            let (mut x, mut wait) = (s[0], s[1]);
            let mut sync = if s[2] < SYNC && now >= SYNC { (SYNC - s[2]) / (now - s[2]) * h } else { f64::INFINITY };
            let mut t = 0.0;
            for _ in 0..64 {
                let left = h - t;
                let change = if wait != 0.0 { wait.abs() } else if x + lift >= top { 0.0 } else if slope > 0.0 { (top - lift - x) / slope } else { f64::INFINITY };
                let dt = change.min(sync - t).min(left);
                let to = if wait < 0.0 { x } else { x + slope * dt };
                let (a, b) = (x + lift, to + lift);
                let mut line = |k: usize, a: f64, b: f64, t: f64, dt: f64| {
                    sum[k] += 0.5 * (a + b) * dt;
                    late[k] += (0.5 * (a + b) * t + (a + 2.0 * b) * dt / 6.0) * dt;
                };
                line(0, a, b, t, dt);
                for (k, limit) in limits.into_iter().enumerate() {
                    let on = if b <= limit { dt } else if a >= limit { 0.0 } else { (limit - a) / (b - a) * dt };
                    line(1 + k, 1.0, 1.0, t, on);
                }
                let part = if a < corner && b > corner { (corner - a) / (b - a) * dt } else { dt };
                if part < dt {
                    line(3, self.folded(a), self.folded(corner), t, part);
                    line(3, self.folded(corner), self.folded(b), t + part, dt - part);
                } else {
                    line(3, self.folded(a), self.folded(b), t, dt);
                }
                (x, t) = (to, t + dt);
                if dt == change {
                    (x, wait) = if wait > 0.0 { (0.0, -HOLD) } else if wait < 0.0 { (x, 0.0) } else { (x, LATE) };
                } else if wait != 0.0 {
                    wait -= dt.copysign(wait);
                }
                if t >= sync {
                    // the threshold is pulled away for a moment; the comparator does what it does at the end of any sawtooth
                    sync = f64::INFINITY;
                    if wait == 0.0 {
                        wait = LATE;
                    }
                }
                if dt == left {
                    break;
                }
            }
            let coming = late.map(|x| x / (h * h));
            for k in 0..4 {
                sum[k] = sum[k] / h - coming[k] + s[3 + k];
            }
            next = [x, wait, now, coming[0], coming[1], coming[2], coming[3]];
        } else {
            let share = |w: f64| if top > 0.0 { (w / top).clamp(0.0, 1.0) } else { 0.0 };
            let up = share(corner);
            sum = [0.5 * top, share(limits[0]), share(limits[1]), 0.5 * self.folded(corner) * up + 0.5 * (self.folded(corner) + self.folded(top)) * (1.0 - up)];
            next = [0.5 * top, 0.0, now, 0.5 * sum[0], 0.5 * sum[1], 0.5 * sum[2], 0.5 * sum[3]];
        }
        let mut src = [0.0; 16];
        (src[1], src[7], src[8]) = (sum[0] / OUT, sum[1] * HIGH / OUT * power, sum[2] * HIGH / OUT * power);
        (src[9], src[10]) = (-sum[3] * power, next[0]);
        (src, next)
    }
}
