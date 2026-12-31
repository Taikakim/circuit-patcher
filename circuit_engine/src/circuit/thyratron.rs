//! A gas-filled tube that makes a sawtooth: the thyratron 2D21 (5727) with the capacitor from its plate to its cathode, charged through a resistor. Nothing flows until
//! the plate reaches the voltage at which the gas lights; then the tube is a short circuit with 8 V across it, and it goes out when the capacitor is empty. (E. Barbour, "Audio
//! Synthesis via Vacuum Tubes", 1998, after F. Trautwein's instrument of 1930.) As in `sawcore`, the edges are followed exactly inside a sample, and the
//! output is a weighted mean over two samples.
//!
//! Known: 8 V across the lit tube (Tung-Sol 1958; Gewartowski and Watson, table 16.2-3), and that it lights at about 70 V with the grids at the cathode (Barbour; the range in General Electric's
//! sheet is 35 to 85 V). ASSUMED: how that voltage falls when both grids go positive (`fires`). The books show curves for one grid at a time, below 0 V, where some 115 V more are needed
//! for each volt; this formula has 145 V for each volt at 0 V. How far it falls was set so that the whole oscillator does what Barbour measured, a little over two octaves for 8 to 10 V at
//! its input. Also ASSUMED: 15 ohms while lit, and out below 33 mA. Left out: that the grids are at the gas's voltage while it is lit, the 35 us until all the gas has calmed down,
//! and that no two of these tubes light at the same voltage.
use super::{chip::{Out, STATE}, sawcore::OUT};

pub(super) const NAME: &str = "2D21";
/// Both grids, plate, supply, cathode, the plate resistor as 1 V per microsiemens (it follows the keyboard, so it is not a fixed part), switch for the second capacitor, second capacitor, capacitor.
pub(super) const PINS: usize = 8;
pub(super) const INSIDE: [(usize, usize, f64); 3] = [(1, 3, OUT), (6, 3, 1.0), (7, 3, 1.0)];
const LIT: f64 = 8.0;
const OHMS: f64 = 15.0;
/// Goes out this far above `LIT`.
const REST: f64 = 0.5;

fn fires(grid: f64) -> f64 {
    12.0 + 58.0 * (-grid / 0.4).min(6.0).exp()
}

#[derive(Clone)]
pub(super) struct Core {
    pub c: f64,
    pub more: f64,
}
impl Core {
    fn farads(&self, v: &[f64; 16]) -> f64 {
        self.c + if v[5] - v[3] > 0.5 { self.more } else { 0.0 }
    }
    /// Rounds per second, times farads.
    pub fn speed(&self, v: &[f64; 16]) -> f64 {
        let (top, end) = (v[2] - v[3], fires(v[0] - v[3]).max(LIT + 2.0 * REST));
        if end >= top - 0.01 { return 1e-15 }
        let ohms = 1e6 / (v[4] - v[3]).max(1e-6);
        1.0 / (ohms * ((top - LIT - REST) / (top - end)).ln() + OHMS * ((end - LIT) / REST).ln())
    }
    /// Memory: plate voltage; 1 while lit; the grid's voltage in the sample before; the output's share in the next sample; what the output was, for the current it had to give.
    pub fn run(&self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let (g, c) = (v[3], self.farads(v));
        let ohms = 1e6 / (v[4] - g).max(1e-6);
        let grid = v[0] - g;
        let (out, next);
        if h > 0.0 {
            // what the parts behind the plate take: seen from the capacitor, a little less supply
            let top = v[2] - g - (s[4] - (v[1] - g)) / OUT * ohms;
            let (slow, quick) = (ohms * c, OHMS * c);
            let (mut p, mut lit, mut t) = (s[0], s[1] > 0.5, 0.0);
            let (mut sum, mut late) = (0.0, 0.0);
            let at = |t: f64| s[2] + (grid - s[2]) * t / h;
            for _ in 0..64 {
                let left = h - t;
                let (aim, tau) = if lit { (LIT, quick) } else { (top, slow) };
                let there = |dt: f64| aim + (p - aim) * (-dt / tau).exp();
                let dt = if lit {
                    (tau * ((p - LIT) / REST).max(1.0).ln()).min(left)
                } else {
                    let over = |dt: f64| there(dt) - fires(at(t + dt)).max(LIT + 2.0 * REST);
                    if over(0.0) >= 0.0 { 0.0 } else if over(left) < 0.0 { left } else {
                        let (mut a, mut b, mut fa, mut fb) = (0.0, left, over(0.0), over(left));
                        for n in 0..40 {
                            if b - a < 1e-7 * h { break }
                            let m = if n % 3 == 2 { 0.5 * (a + b) } else { a + (b - a) * (-fa / (fb - fa)).clamp(1e-3, 1.0 - 1e-3) };
                            let f = over(m);
                            if f >= 0.0 { (b, fb) = (m, f) } else { (a, fa) = (m, f) }
                        }
                        b
                    }
                };
                // the exponential's area, plain and weighted with the time
                let x = dt / tau;
                let (one, two) = if x < 1e-3 { (dt * (1.0 - 0.5 * x + x * x / 6.0), dt * dt * (0.5 - x / 3.0 + 0.125 * x * x)) } else { let e = (-x).exp(); (tau * (1.0 - e), tau * tau * (1.0 - e * (1.0 + x))) };
                sum += aim * dt + (p - aim) * one;
                late += aim * dt * (t + 0.5 * dt) + (p - aim) * (t * one + two);
                p = there(dt);
                t += dt;
                if dt >= left { break }
                lit = !lit;
            }
            let coming = late / (h * h);
            out = sum / h - coming + s[3];
            next = [p, lit as u8 as f64, grid, coming, out * power, 0.0, 0.0];
        } else {
            let mean = 0.5 * (fires(grid).min(v[2] - g) + LIT).max(0.0);
            out = mean;
            next = [mean, 0.0, grid, 0.5 * mean, mean * power, 0.0, 0.0];
        }
        let mut src = [0.0; 16];
        src[1] = out / OUT * power;
        (src[6], src[7]) = (next[0], next[0]);
        (src, next)
    }
}
