//! The AS3340 / CEM3340 oscillator chip: what its datasheet says it does, not its transistors.
//!
//! Its inputs, references and output resistances are ordinary parts (`INSIDE`). Everything else becomes currents out of the pins, worked
//! out once per sample from the voltages of the sample before: nothing for the solver to iterate on. The timing capacitor's triangle is
//! followed exactly from corner to corner, wherever in the sample a corner falls, so the pitch does not depend on the sample rate; the
//! outputs are a weighted mean over two samples (weights rise over the first and fall over the second), which softens their edges just
//! enough for the sample rate.
//!
//! The pulse output drives both ways here; the real one only pulls up, and R21 pulls it down.
//! Left out: input bias currents, temperature, and the load on the triangle output (pin 10) shifting the pitch.
use super::VT;

/// (pin, pin, ohms), pins from 0. The first pair of pins holds steady voltages for the scale resistors.
pub(super) const INSIDE: [(usize, usize, f64); 12] = [
    (0, 2, 1.0), (1, 2, 1.0),       // 1, 2: 3.0 V and 22 VT above the negative supply pin
    (2, 11, 10.0),                  // 3: held 6.5 V below ground by the zener inside
    (3, 11, 100.0),                 // 4: pulse
    (5, 11, 6.3e3),                 // 6: hard sync, rests at -2.5 V
    (6, 11, 10e6),                  // 7: high frequency track, a current
    (7, 11, 100.0), (9, 11, 100.0), // 8, 10: sawtooth, triangle
    (8, 15, 14.4e3), (8, 11, 7.2e3),// 9: upper threshold, a third of the supply
    (12, 11, 10.0), (14, 11, 10.0), // 13, 15: summing points, as good as ground
];
/// Also: the capacitor pin (11) is held at the voltage worked out here, through 1 ohm.
pub(super) const CAP: (usize, usize, f64) = (10, 11, 1.0);

/// Emitter resistance of the exponential pair, and how late the comparator is. The datasheet gives no numbers, only that they matter
/// above 100 uA and 5 kHz; these are a guess, sized so
/// that the trimmer on pin 7 makes up for them about two thirds of the way up.
const BULK: f64 = 1.3;
const LATE: f64 = 120e-9;
const MOST: f64 = 570e-6; // amps into the capacitor
const SYNC: f64 = 0.6; // volts at pin 6 away from rest that count as a pulse (datasheet: use at least 1 V)

/// What is remembered between samples: capacitor voltage, direction, pins 6 and 9 of the sample before, and the
/// three waves' share in the next sample.
pub(super) const STATE: usize = 7;

#[derive(Clone)]
pub(super) struct Vco {
    pub n: [usize; 16],
    pub dev: usize, // its first entry among the devices
    pub c: f64,     // farads on pin 11
    pub src: [f64; 16], // amps into each pin's node
    pub next: [f64; STATE],
}

/// Current into the timing capacitor, from the voltages at the pins.
pub(super) fn current(v: &[f64; 16]) -> f64 {
    let g = v[11];
    let start = ((v[12] - g) / 10.0).max(0.0);
    let base = v[13] - g;
    let mut i = 0.0;
    for _ in 0..4 {
        i = (start * (-(base + BULK * i) / VT).exp()).min(MOST);
    }
    i
}

impl Vco {
    /// Take the voltages and the memory of the last sample; set `src` and `next`. `h` = seconds, 0 = find the resting point: stand still,
    /// and give out the waves' mean values. `power` = how far the supplies are up.
    pub fn run(&mut self, v: [f64; 16], s: [f64; STATE], h: f64, power: f64) {
        let g = v[11];
        let i = current(&v);
        // multiplier: pin 14 gives pin 2's current, less what pin 15 takes in measured against pin 1's current
        let (one, two) = (v[2] + 3.0 * power - v[0], v[2] + 22.0 * VT * power - v[1]);
        let ic = ((v[14] - g) / 10.0).max(0.0);
        let base = if one > 1e-9 { two.max(0.0) * (1.0 - ic / one) } else { 0.0 };
        let top = (v[15] - g) / 3.0;
        let width = v[4] - g; // pulse: high while half the sawtooth is below this
        // triangle, sawtooth, pulse: sums over the sample, plain and weighted with the time
        let (mut sum, mut late) = ([0.0; 3], [0.0; 3]);
        let (mut x, mut up) = (s[0], s[1] > 0.0);
        if h > 0.0 {
            let slope = i / self.c;
            let over = slope * LATE;
            let (sync, was, now) = (v[5] - g + 2.5, s[2], s[3]);
            let limit = v[8] - g;
            let rise = (limit - now) / h; // the threshold moves when something comes in at pin 9
            // when within the sample a sync pulse arrived; which way it goes decides which half of the triangle it cuts short
            let mut pulse = if was < SYNC && sync >= SYNC { Some(((SYNC - was) / (sync - was) * h, true)) }
                else if was > -SYNC && sync <= -SYNC { Some(((-SYNC - was) / (sync - was) * h, false)) } else { None };
            let mut t = 0.0;
            for _ in 0..64 {
                let left = h - t;
                let corner = if up {
                    let gap = now + rise * t + over - x;
                    if gap <= 0.0 { 0.0 } else if slope > rise { gap / (slope - rise) } else { f64::INFINITY }
                } else if x + over <= 0.0 { 0.0 } else if slope > 0.0 { (x + over) / slope } else { f64::INFINITY };
                let cut = pulse.map_or(f64::INFINITY, |p| p.0 - t);
                let dt = corner.min(cut).min(left);
                let to = if up { x + slope * dt } else { x - slope * dt };
                for (k, (a, b)) in [(x, to), if up { (x, to) } else { (2.0 * top - x, 2.0 * top - to) }].into_iter().enumerate() {
                    sum[k] += 0.5 * (a + b) * dt;
                    late[k] += (0.5 * (a + b) * t + (a + 2.0 * b) * dt / 6.0) * dt;
                }
                let (from, end) = if up { (0.5 * x, 0.5 * to) } else { (top - 0.5 * x, top - 0.5 * to) };
                let on = if end <= width { dt } else if from >= width { 0.0 } else { (width - from) / (end - from) * dt };
                sum[2] += on;
                late[2] += on * (t + 0.5 * on);
                (x, t) = (to, t + dt);
                if dt == left {
                    break;
                }
                if cut <= corner {
                    if pulse.take().is_some_and(|p| p.1 == up) {
                        up = !up;
                    }
                } else {
                    up = !up;
                }
            }
            let coming = late.map(|x| x / (h * h));
            for k in 0..3 {
                sum[k] = sum[k] / h - coming[k] + s[4 + k];
            }
            self.next = [x, if up { 1.0 } else { -1.0 }, sync, limit, coming[0], coming[1], coming[2]];
        } else {
            sum = [0.5 * top, top, if top > 0.0 { (width / top).clamp(0.0, 1.0) } else { 0.0 }];
            (x, up) = (0.5 * top, true);
            self.next = [x, up as u8 as f64, v[5] - g + 2.5, v[8] - g, 0.5 * sum[0], 0.5 * sum[1], 0.5 * sum[2]];
        }
        let [tri, saw, high] = sum;
        let full = (v[15] - g - 0.9).max(0.0);
        self.src = [0.0; 16];
        let s = &mut self.src;
        (s[0], s[1], s[2]) = (3.0 * power, 22.0 * VT * power, -(3.0 + 22.0 * VT) * power - 6.5 / 10.0 * power);
        s[3] = high * full / 100.0;
        s[5] = -2.5 / 6.3e3 * power;
        s[6] = 0.25 * i;
        (s[7], s[9]) = (saw / 100.0, tri / 100.0);
        s[10] = x;
        s[13] = base;
    }
}
