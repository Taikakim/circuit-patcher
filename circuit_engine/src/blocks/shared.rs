//! Shared-current filter: a state variable filter whose cutoff and damping live on one supply of control current. A rectifier listens to
//! the ringing; the louder it is, the more current a transistor pair moves from the two integrators to the damping. The gain at 0 Hz is 1
//! whatever the currents are, so the bass stays. Equations, not parts: first tried in Python (`boomstar_diff/spice/ideas/shared_current.py`
//! in the lab repo), and the test compares the two.
use crate::block::Block;
use std::f64::consts::PI;

const LINEAR: f64 = 3.0; // volts at which an integrator starts to overload
const KNEE: f64 = 1.5; // volts of ringing at which half of the current has moved
const INNER: f64 = 380e3; // inner steps per second, at least

pub struct Shared {
    sr: f64,
    now: Memory,
    next: Memory,
}

/// first stage bp, lp; second stage bp, lp; the rectifier's capacitor
#[derive(Clone, Copy)]
struct Memory {
    y: [f64; 5],
    input: f64,
    /// cutoff in octaves above 1 Hz; none before the first sample
    pitch: Option<f64>,
}

impl Default for Shared {
    fn default() -> Self {
        // a real circuit never stands exactly still: with resonance up, this is what the whistle grows from
        let m = Memory { y: [1e-4, 0.0, 0.0, 0.0, 0.0], input: 0.0, pitch: None };
        Shared { sr: 48e3, now: m, next: m }
    }
}

struct Set {
    damp: f64,
    greed: f64,
    memory: f64,
    loss: f64,
    tilt: f64,
    drive: f64,
    steep: bool,
    rest: f64,
    most: f64,
}

impl Set {
    /// slopes of the state, the high-pass voltage, and the share of the current left for the cutoff
    fn slopes(&self, y: &[f64; 5], input: f64, w: f64) -> ([f64; 5], f64, f64) {
        let sat = |v: f64| LINEAR * (v / LINEAR).tanh();
        let moved = ((1.0 / (1.0 + (3.0 - 3.0 * y[4] / KNEE).exp()) - self.rest) / (1.0 - self.rest)).max(0.0);
        let share = (1.0 - moved * self.loss).max(0.02);
        let (w1, w2) = ((w * share * self.tilt).min(self.most), (w * share / self.tilt).min(self.most));
        let hp = self.drive * input - y[1] - (self.damp + self.greed * moved) * y[0];
        let mut d = [w1 * sat(hp), w2 * sat(y[0]), 0.0, 0.0, 0.0];
        if self.steep {
            d[2] = w2 * sat(y[1] - y[3] - (1.2 + self.greed * moved) * y[2]);
            d[3] = w1 * sat(y[2]);
        }
        let ring = y[0].abs();
        d[4] = (ring - y[4]) / if ring > y[4] { 0.1 * self.memory } else { self.memory };
        (d, hp, share)
    }
}

/// resonance 0..1 -> damping: 1.4 (soft) .. 0 at about 0.81 (starts to whistle) .. -0.4
fn damping(resonance: f64) -> f64 {
    1.4 * (1.0 - resonance).powf(1.5) - 0.4 * resonance.powi(6)
}

impl Block for Shared {
    fn prepare(&mut self, sr: f64) {
        self.sr = sr;
    }
    fn reset(&mut self) {
        *self = Shared { sr: self.sr, ..Default::default() };
    }
    fn eval(&mut self, i: &[f64], k: &[f64], o: &mut [f64]) {
        let steps = (INNER / self.sr).ceil().max(1.0);
        let h = 1.0 / (self.sr * steps);
        let energy = (k[4] + i[2]).clamp(-3.0, 3.0);
        let set = Set {
            damp: damping(k[1].clamp(0.0, 1.0)), greed: k[2], memory: k[3].max(1e-4), loss: (1.0 - energy) * (1.0 - k[6]), tilt: k[5].exp2(),
            drive: k[7], steep: k[8] > 0.5, rest: 1.0 / (1.0 + 3f64.exp()), most: 0.6 / h,
        };
        let pitch = (k[0].log2() + i[1]).clamp(3.0, 14.3);
        let input = i[0].clamp(-100.0, 100.0);
        let (from, p0) = (self.now, self.now.pitch.unwrap_or(pitch));
        let mut y = from.y;
        // the control moves in a straight line over the sample, like the input
        let (w0, w1) = (2.0 * PI * p0.exp2(), 2.0 * PI * pitch.exp2());
        let at = |f: f64| (from.input + f * (input - from.input), w0 + f * (w1 - w0));
        for s in 0..steps as usize {
            let add = |a: f64, d: &[f64; 5]| std::array::from_fn(|j| y[j] + a * h * d[j]);
            let (a, b, c) = (at(s as f64 / steps), at((s as f64 + 0.5) / steps), at((s as f64 + 1.0) / steps));
            let d1 = set.slopes(&y, a.0, a.1).0;
            let d2 = set.slopes(&add(0.5, &d1), b.0, b.1).0;
            let d3 = set.slopes(&add(0.5, &d2), b.0, b.1).0;
            let d4 = set.slopes(&add(1.0, &d3), c.0, c.1).0;
            y = std::array::from_fn(|j| y[j] + h / 6.0 * (d1[j] + 2.0 * d2[j] + 2.0 * d3[j] + d4[j]));
        }
        let (_, hp, share) = set.slopes(&y, input, w1);
        self.next = Memory { y, input, pitch: Some(pitch) };
        (o[0], o[1], o[2], o[3]) = (if set.steep { y[3] } else { y[1] }, y[0], hp, 5.0 * share);
    }
    fn commit(&mut self) {
        self.now = self.next;
    }
}
