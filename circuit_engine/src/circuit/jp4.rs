//! The digital heart of the Jupiter-4's oscillator (service notes, module board 181-020): a chain of CMOS inverters (4069) that the transistor Q2 makes run,
//! the 555 that gives out one pulse of always the same length per round, the counter (4024) and the switch (4052) that pick one of its four halvings, the integrator
//! (half a TL082, C8) that this square empties at every fall through Q18 and the JFET Q17, and the comparator that cuts the pulse wave (half a 4558).
//! As in `sawcore`, all edges are followed exactly inside a sample; the outputs are a weighted mean over two samples.
//!
//! The pitch is decided outside: the loop round IC5b speeds Q2 up until the 555's pulses carry as much charge as the exponential converter draws. So the
//! capacitor C3 and the inverters do not matter for it, but the length of the pulse does.
//! The loop gets that charge evenly instead of in pulses: their ripple is the same in every round, so it is not heard, but read once per sample it made high notes unsteady
//! (false tones at -42 dB). The ramp gets the real pulses: there they are the lumps in the sawtooth.
//! ASSUMED: the inverters turn over at half the supply and their inputs are caught 0.7 V outside it, and take no time to refill C3; the 555 pulls up to 14.9 V (R121 helps);
//! Q17 stays open for 9 us (C7 and R23 keep Q18 conducting for 8.3 us, the rest is the gate). Left out: the comparator's slew rate (a 4558 needs
//! some 25 us from end to end, so real edges are softer), the resistance of the CMOS switches.
use super::{chip::{Out, STATE}, sawcore::{OUT, SERIES}};

pub(super) const NAME: &str = "JP-4 VCO";
/// (pin, pin, ohms): the pins are current, ramp, range (0 to 3), ground, current of the ramp, pulse width, ramp's capacitor, pulse wave, the 555's pulse, square, core's capacitor,
/// and how many volts the pulses bring back to the loop, on average, per volt that the first pin lies below its 11.6: the part D1 multiplies the two, so
/// that the solver closes the loop in the same step. (Closed in here it would be a step late, and the resting point would not be found.)
pub(super) const PINS: usize = 12;
pub(super) const INSIDE: [(usize, usize, f64); 9] = [(0, 3, SERIES), (4, 3, OUT), (1, 3, OUT), (6, 3, 1.0), (7, 3, OUT), (8, 3, OUT), (9, 3, OUT), (10, 3, 1.0), (11, 3, OUT)];
/// Volts that C3 loses in a round, from 15.7 to 7.5 V, and the middle, where Q2's collector is held.
pub(super) const SWING: f64 = 8.2;
const MIDDLE: f64 = 11.6;
/// The 555: ln 3 * R13 * C5.
const PULSE: f64 = 1.0986 * 20e3 * 1e-9;
const HIGH: f64 = 14.9;
/// Behind two more inverters and the diode.
const BACK: f64 = 14.4;
const HOLD: f64 = 9e-6;
/// How far the ramp's op-amp can go down, and what the comparator gives out.
const FLOOR: f64 = -13.5;
const COMPARATOR: [f64; 2] = [-13.7, 14.0];

#[derive(Clone)]
pub(super) struct Core {
    pub c: f64,
    pub ramp: f64,
}
impl Core {
    pub fn current(v: &[f64; 16]) -> f64 {
        ((v[3] + MIDDLE - v[0]) / SERIES).max(0.0)
    }
    /// Memory: how much of a round is done; the counter, and behind the point the 555's remaining seconds times 10^4; the ramp in volts (never above 0), or above 0 the
    /// seconds until Q17 lets go of it; the share of ramp, pulse wave, 555 and square in the next sample.
    pub fn run(&self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let g = v[3];
        let (turns, down) = (Core::current(v) / (SWING * self.c), (v[4] - g) / OUT / self.ramp);
        let width = v[5] - g;
        let bit = 3 - (v[2] - g).round().clamp(0.0, 3.0) as u32;
        let (mut sum, mut late) = ([0.0; 4], [0.0; 4]);
        let next;
        if h > 0.0 {
            let (mut p, mut x) = (s[0], s[2]);
            let mut count = s[1].floor();
            let mut pulse = (s[1] - count) * 1e-4;
            let mut t = 0.0;
            for _ in 0..64 {
                let round = if turns > 0.0 { (1.0 - p).max(0.0) / turns } else { f64::INFINITY };
                let left = h - t;
                let dt = round.min(left).min(if pulse > 0.0 { pulse } else { left }).min(if x > 0.0 { x } else { left });
                let mut line = |k: usize, a: f64, b: f64, t: f64, dt: f64| {
                    sum[k] += 0.5 * (a + b) * dt;
                    late[k] += (0.5 * (a + b) * t + (a + 2.0 * b) * dt / 6.0) * dt;
                };
                let high = (count as u32 >> bit) & 1 == 1;
                let (a, b) = if x > 0.0 { (0.0, 0.0) } else { (x, (x - down * dt).clamp(FLOOR, 0.0)) };
                line(0, a, b, t, dt);
                // the comparator is high while the ramp is below the width
                let on = if a.max(b) <= width { (0.0, dt) } else if a.min(b) >= width { (0.0, 0.0) } else {
                    let at = (a - width) / (a - b) * dt;
                    if a > b { (at, dt) } else { (0.0, at) }
                };
                line(1, 1.0, 1.0, t + on.0, on.1 - on.0);
                if pulse > 0.0 {
                    line(2, 1.0, 1.0, t, dt);
                }
                if high {
                    line(3, 1.0, 1.0, t, dt);
                }
                x = if x > 0.0 { if x > dt { x - dt } else { 0.0 } } else { b };
                pulse = if pulse > dt { pulse - dt } else { 0.0 };
                (p, t) = (p + turns * dt, t + dt);
                if dt == round {
                    p = 0.0;
                    count = (count + 1.0) % 16.0;
                    if pulse == 0.0 {
                        pulse = PULSE;
                    }
                    if high && (count as u32 >> bit) & 1 == 0 {
                        x = HOLD;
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
            next = [p, count + pulse * 1e4, x, coming[0], coming[1], coming[2], coming[3]];
        } else {
            let peak = if turns > 0.0 { (-down * f64::from(2 << bit) / turns).clamp(FLOOR, 0.0) } else { 0.0 };
            let share = if peak < 0.0 { (1.0 - width / peak).clamp(0.0, 1.0) } else { (width >= 0.0) as u8 as f64 };
            sum = [0.5 * peak, share, (turns * PULSE).min(1.0), 0.5];
            next = [0.5, 0.0, 0.5 * peak, 0.5 * sum[0], 0.5 * share, 0.5 * sum[2], 0.25];
        }
        let mut src = [0.0; 16];
        src[0] = MIDDLE / SERIES * power;
        src[1] = sum[0] / OUT * power;
        src[7] = (COMPARATOR[0] + (COMPARATOR[1] - COMPARATOR[0]) * sum[1]) / OUT * power;
        (src[8], src[9]) = (sum[2] * HIGH / OUT * power, sum[3] * 15.0 / OUT * power);
        src[11] = PULSE * BACK / (SWING * self.c * SERIES) / OUT * power;
        (src[6], src[10]) = (next[2].min(0.0), 7.5 + SWING * (1.0 - next[0]));
        (src, next)
    }
}
