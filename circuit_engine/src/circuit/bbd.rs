//! Bucket brigade delay chips (MN3005, MN3007, MN3205): what their data sheets measure, not their 4096 transistors.
//!
//! Such a chip hands charges along a chain, two buckets per clock period, so it holds half as many samples as it has stages. When a clock
//! period starts it takes in the voltage at its input, and the value taken in `stages / 2` periods earlier comes out: at output 1 for the
//! first half of the period and at output 2 for the second. The transistor behind the other one is off meanwhile, so that pin is dragged along by the
//! resistors that mix the two. Mixed evenly they make a staircase; unevenly, the clock whistles, because the pull of the load then differs from half to half.
//! Here both pins give the signal, and the one that is off is `idle` volts short of it, which comes to the same without switching anything the solver
//! has to know about (with the usual mixers of 5k to 11k and 100k loads; the pins are half as stiff on the real chip). Periods begin and end anywhere within a sample of ours, so clock, sampling and aliasing are the chip's own and do not depend
//! on the sample rate; the outputs' edges are softened as in `chip.rs`.
//!
//! What comes out now went in long ago, so there is nothing for the solver to iterate on: the chip is two currents, set once per sample.
//!
//! The staircase alone loses 3.9 dB at half the clock frequency. The curves of the MN3005 show 4.9 dB there, so little is left for charge that stays
//! behind in the buckets (`smear`); the 4 to 6 dB of Raffel and Smith (DAFx 2010) are for both together.
//! Left out: charge that leaks away while it waits (matters below 10 kHz, where the data sheets stop), and the load the clock pins are.
use super::chip::{Out, STATE};

/// Resistor from both outputs to the ground pin. From the MN3005's curve of gain against load: 3.4 dB less with 10k than with none.
pub(super) const INSIDE: f64 = 4.8e3;

#[derive(Clone)]
pub(super) struct Kind {
    pub half: usize, // samples it holds
    centre: f64,     // input voltage in the middle of its range, against the ground pin
    span: f64,       // and how far it goes to either side
    gain: f64,       // without a load
    rest: f64,       // output voltage at `centre`, without a load
    idle: f64,       // the output that is off, volts short of the other: `rest` times mixing resistors over load
    bend: f64,       // even harmonics: 2nd = bend * peak / 2
    smear: f64,      // charge left behind over the whole chain, in shares of a sample
    noise: f64,      // volts rms per sample that comes out
}

pub(super) fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        // Panasonic data sheet, p. 25-27, at -15 V. Input and output range from the curve of DC voltages (-6 to -10.4 V and -6.6 to -12.6 V), gain
        // 1.15 dB into 100k, distortion 0.2 % at 0.45 V rms, 0.35 % at 1 V, 0.65 % at 1.5 V, S/N 75 dB weighted
        "MN3005" => Kind { half: 2048, centre: -8.1, span: 2.75, gain: 1.196, rest: -10.05, idle: 1.0, bend: 0.005, smear: 0.06, noise: 0.35e-3 },
        // Panasonic data sheet, p. 19-22, at -15 V: input -4.2 to -11 V and output -6 to -12.2 V, gain -1 dB into 100k, 4.7 dB less at 18 kHz with a
        // 40 kHz clock, 0.4 % at 1 V rms, 5 % at 2.2 V. Noise as in its curve: 0.25 mV weighted at 40 kHz, 0.1 mV at 100 kHz
        "MN3004" => Kind { half: 256, centre: -7.6, span: 3.3, gain: 0.935, rest: -9.55, idle: 0.42, bend: 0.0057, smear: 0.035, noise: 0.25e-3 },
        // Panasonic data sheet, p. 28-31, at -15 V: input -5.3 to -10.2 V and output -5.6 to -11.6 V, gain 0.37 dB into 100k, distortion 0.3 % at 0.7 V rms,
        // 0.5 % at 1.05 V and 3 % at 1.9 V, least at a bias of -8.1 V. Noise as in its curve: 0.44 mV weighted at 40 kHz, 0.2 mV at 100 kHz.
        // `idle` for the 10k + 10k and 56k it works into here
        "MN3007" => Kind { half: 512, centre: -7.9, span: 3.0, gain: 1.094, rest: -9.2, idle: 1.6, bend: 0.0067, smear: 0.035, noise: 0.44e-3 },
        // CoolAudio's data sheet of the V3205, the same chip, at 5 V: gain 1 into 100k, 0.8 % at 0.25 V rms, S/N 60 dB weighted. 2.5 % at 0.36 V is its worst
        // case; as with the MN3005 a typical one is taken to manage 1.7 times that. 3 dB less at 6 kHz with a 40 kHz clock is its worst case too:
        // half of that is taken here. `centre` and `rest` are guesses
        "MN3205" => Kind { half: 2048, centre: 2.5, span: 0.95, gain: 1.048, rest: 2.0, idle: -0.45, bend: 0.045, smear: 0.35, noise: 0.7e-3 },
        _ => return None,
    })
}

/// Pins: input, output 1, output 2, ground, then two that a real one does not have: the clock in kHz and its unsteadiness in percent, as volts.
pub(super) const PINS: usize = 6;

#[derive(Clone)]
pub(super) struct Bbd {
    kind: Kind,
    past: Vec<f32>, // what went in at each clock period, twice as many as it holds: a sample worked out again writes the same places
    pub(super) clock: u64,     // seeds. Chips on one clock share its unsteadiness, not their noise
    pub(super) own: u64,
}

pub(super) fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
/// Two bell-shaped random numbers of spread 1 that belong to a clock period: the same ones however often it is worked out.
#[inline]
pub(super) fn chance(seed: u64, period: u64) -> [f64; 2] {
    let z = mix(seed ^ mix(period.wrapping_mul(0x9e3779b97f4a7c15)));
    // the sum of 16 fair coins, made smooth by 16 more bits: near enough to a bell
    [z, z >> 32].map(|z| {
        let coins = (z & 0xffff).count_ones() as f64 - 8.0;
        let fine = ((z >> 16) & 0xffff) as f64 / 65536.0 - 0.5;
        (coins + fine) / (4.0f64 + 1.0 / 12.0).sqrt()
    })
}

/// How slowly the clock wanders, in periods, and by how much more than from one period to the next.
const WANDER: f64 = 1500.0;

impl Bbd {
    pub fn new(kind: Kind, clock: u64, own: u64) -> Bbd {
        Bbd { past: vec![0.0; 2 * kind.half], kind, clock, own }
    }
    fn take_in(&self, volts: f64) -> f64 {
        let k = &self.kind;
        let u = volts - k.centre;
        let x = u + k.bend * u * u;
        let y = (x / k.span).powi(2);
        let y5 = y * y * y * y * y;
        x / (1.0 + y5).powf(0.1)
    }
    /// What comes out in clock period `n`.
    fn give(&self, n: u64, loud: f64) -> f64 {
        let k = &self.kind;
        let (len, a) = (self.past.len() as u64, k.smear);
        // each of thousands of handovers leaves a little behind: shares as in a Poisson distribution
        let (mut share, mut sum) = ((-a).exp(), 0.0);
        for j in 0..5 {
            let at = (n + len - k.half as u64 - j) % len;
            sum += share * self.past[at as usize] as f64;
            share *= a / (j + 1) as f64;
        }
        k.gain * sum + loud * k.noise * chance(self.own, n)[0]
    }

    /// Memory: periods so far, how much of the running one is over, input voltage of the sample before, wander of the clock, and the outputs' share
    /// in the next sample. `h` = 0: find the resting point.
    pub fn run(&mut self, v: &[f64; 16], s: [f64; STATE], h: f64, power: f64) -> Out {
        let k = &self.kind;
        let ground = v[3];
        let now = v[0] - ground;
        let mut src = [0.0; 16];
        // means of both outputs over the sample
        let mut sum = [0.0; 2];
        let next = if h == 0.0 {
            let y = k.gain * self.take_in(now);
            sum = [y + 0.5 * k.idle + k.rest; 2].map(|x| x * power);
            [0.0, 0.0, now, 0.0, 0.5 * sum[0], 0.5 * sum[1], 0.0]
        } else {
            if s[0] == 0.0 {
                let still = self.take_in(s[2]);
                self.past.fill(still as f32); // nothing has gone through yet
            }
            let hz = 1e3 * v[4].clamp(0.5, 400.0);
            let shake = 0.01 * v[5].clamp(0.0, 20.0);
            let (mut n, mut over, mut wander) = (s[0] as u64, s[1], s[3]);
            let mut late = [0.0; 2];
            let (idle, rest) = (self.kind.idle, self.kind.rest);
            let loud = 1.0 - v[6].clamp(0.0, 1.0);
            let mut out = self.give(n, loud);
            let mut t = 0.0;
            loop {
                let speed = hz / (1.0 + shake * (chance(self.clock, n)[0] + wander)).max(0.2); // periods per second
                let second = over >= 0.5;
                let left = (if second { 1.0 - over } else { 0.5 - over }) / speed;
                let dt = left.min(h - t);
                let on = [out, out + idle];
                for i in 0..2 {
                    let y = (on[i ^ second as usize] + rest) * dt;
                    sum[i] += y;
                    late[i] += y * (t + 0.5 * dt);
                }
                t += dt;
                if left > dt {
                    over += dt * speed;
                    break;
                }
                if second {
                    n += 1;
                    let len = self.past.len() as u64;
                    wander += (chance(self.clock, n)[1] * (2.0f64 / WANDER).sqrt()) - wander / WANDER;
                    self.past[(n % len) as usize] = self.take_in(s[2] + (now - s[2]) * t / h) as f32;
                    (over, out) = (0.0, self.give(n, loud));
                } else {
                    over = 0.5;
                }
                if t >= h {
                    break;
                }
            }
            let coming = late.map(|x| x / (h * h));
            for i in 0..2 {
                sum[i] = sum[i] / h - coming[i] + s[4 + i];
            }
            [n as f64, over, now, wander, coming[0], coming[1], 0.0]
        };
        (src[1], src[2]) = (sum[0] / INSIDE, sum[1] / INSIDE);
        (src, next)
    }
}
