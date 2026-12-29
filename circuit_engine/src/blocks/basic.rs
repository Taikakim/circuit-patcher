//! The plain modules around the filters. Ideal behaviour, not circuit models (yet).
use crate::block::Block;

/// The host's notes, with portamento. A glide takes the same time whatever the interval. Its shape bends the straight line:
/// -1 exponential (starts slowly, speeds up), 0 linear, +1 logarithmic (fast, then settles). +1 at 0.11 s is the acid bassline's slide
/// (RC, tau 22 ms). Unless `always` is on, only tied notes glide: the gate must have stayed high since the previous note.
#[derive(Default)]
pub struct Host {
    dt: f64,
    note: (f64, f64, bool, f64), // pitch, bend, gate, velocity
    glide: Glide,
    gate: bool,
    played: bool,
    trial: Glide,
    dip: f64, // seconds the gate still stays down
}
#[derive(Default, Clone, Copy)]
pub(super) struct Glide {
    from: f64,
    pub to: f64,
    x: f64, // progress 0..1
    pub v: f64,
}
impl Glide {
    pub fn at(v: f64) -> Glide {
        Glide { from: v, to: v, x: 1.0, v }
    }
    pub fn toward(self, to: f64) -> Glide {
        if to == self.to { self } else { Glide { from: self.v, to, x: 0.0, v: self.v } }
    }
    pub fn advance(&mut self, dx: f64, shape: f64) {
        if self.x < 1.0 {
            self.x = (self.x + dx).min(1.0);
            self.v = self.from + (self.to - self.from) * glide_curve(self.x, shape);
        }
    }
}
pub(super) const NO_GLIDE: f64 = 0.001; // the knob's lowest setting switches it off
/// How long the gate drops between two notes that touch. The acid bassline's trigger circuit needs about 1 ms to notice.
pub const GAP_S: f64 = 0.002;
const BEND: f64 = 5.0; // at +-1 the curve spans five time constants

/// 0..1 -> 0..1 through (e^kx - 1) / (e^k - 1); always hits both ends, never overshoots, and is x itself at k = 0.
pub fn glide_curve(x: f64, shape: f64) -> f64 {
    let k = -BEND * shape;
    if k.abs() < 1e-6 { x } else { (k * x).exp_m1() / k.exp_m1() }
}

impl Block for Host {
    fn prepare(&mut self, sr: f64) {
        self.dt = 1.0 / sr;
    }
    fn reset(&mut self) {
        *self = Host { dt: self.dt, ..Host::default() };
    }
    fn notes(&mut self, pitch: f64, bend: f64, gate: bool, velocity: f64) {
        self.note = (pitch, bend, gate, velocity);
    }
    fn strike(&mut self) {
        self.dip = GAP_S;
    }
    fn eval(&mut self, _: &[f64], k: &[f64], o: &mut [f64]) {
        let (pitch, bend, gate, velocity) = self.note;
        let (time, shape, always) = (k[0], k[1], k[2] > 0.5);
        let mut g = self.glide;
        let struck = gate && !self.gate;
        if pitch != g.to || struck {
            if self.played && time > NO_GLIDE * 1.001 && (always || (gate && self.gate)) {
                g = g.toward(pitch);
            } else {
                g = Glide::at(pitch);
            }
        }
        g.advance(self.dt / time, shape);
        self.trial = g;
        o[0] = g.v + bend;
        o[1] = if gate && self.dip <= 0.0 { 5.0 } else { 0.0 };
        o[2] = velocity;
    }
    fn commit(&mut self) {
        self.glide = self.trial;
        self.dip = (self.dip - self.dt).max(0.0);
        self.gate = self.note.2;
        self.played |= self.gate;
    }
}

/// The plugin's audio input.
#[derive(Default)]
pub struct Input(f64);
impl Block for Input {
    fn prepare(&mut self, _: f64) {}
    fn reset(&mut self) {
        self.0 = 0.0;
    }
    fn eval(&mut self, _: &[f64], k: &[f64], o: &mut [f64]) {
        o[0] = self.0 * k[0];
    }
    fn commit(&mut self) {}
    fn hear(&mut self, x: f64) {
        self.0 = x;
    }
}

pub struct Out;
impl Block for Out {
    fn prepare(&mut self, _: f64) {}
    fn reset(&mut self) {}
    fn eval(&mut self, i: &[f64], k: &[f64], o: &mut [f64]) {
        o[0] = i[0] * k[0];
    }
    fn commit(&mut self) {}
}

#[derive(Default)]
pub struct Vco {
    dt: f64,
    phase: f64,
    trial: f64,
}

fn blep(p: f64, d: f64) -> f64 {
    if p < d {
        let t = p / d;
        2.0 * t - t * t - 1.0
    } else if p > 1.0 - d {
        let t = (p - 1.0) / d;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

impl Block for Vco {
    fn prepare(&mut self, sr: f64) {
        self.dt = 1.0 / sr;
    }
    fn reset(&mut self) {
        self.phase = 0.0;
    }
    fn eval(&mut self, i: &[f64], k: &[f64], o: &mut [f64]) {
        let d = (k[0] * (i[0] + k[1] / 12.0).exp2() + k[2] * i[1]).clamp(0.5, 20e3) * self.dt;
        let d = d.min(0.45);
        let p = (self.phase + d).fract();
        self.trial = p;
        o[0] = 5.0 * (2.0 * p - 1.0 - blep(p, d));
        o[1] = 5.0 * (1.0 - 4.0 * (p - 0.5).abs());
        o[2] = 5.0 * (if p < 0.5 { 1.0 } else { -1.0 } + blep(p, d) - blep((p + 0.5).fract(), d));
    }
    fn commit(&mut self) {
        self.phase = self.trial;
    }
}

/// A slow oscillator. Edges are not rounded off: at up to 100 Hz they are heard as steps, which is what they are for.
#[derive(Default)]
pub struct Lfo {
    dt: f64,
    now: Turn,
    trial: Turn,
}
#[derive(Clone, Copy, Default)]
struct Turn {
    begun: bool,
    gate: bool,
    /// Without the knob "phase", which so can be turned while it runs.
    at: f64,
    turns: u32,
}
impl Block for Lfo {
    fn prepare(&mut self, sr: f64) {
        self.dt = 1.0 / sr;
    }
    fn reset(&mut self) {
        self.now = Turn::default();
    }
    fn eval(&mut self, i: &[f64], k: &[f64], o: &mut [f64]) {
        let mut t = self.now;
        let gate = i[1] > 1.0;
        if !t.begun || gate && !t.gate {
            t = Turn { at: 0.0, turns: t.turns.wrapping_add(t.begun as u32), begun: true, gate };
        } else {
            t.at += (k[0] * i[0].clamp(-20.0, 20.0).exp2()).min(1000.0) * self.dt;
            if t.at >= 1.0 {
                (t.at, t.turns) = (t.at.fract(), t.turns.wrapping_add(1));
            }
            t.gate = gate;
        }
        self.trial = t;
        let (p, turn, size) = ((t.at + k[2]).fract(), k[1], 5.0 * k[3]);
        let tri = if p < turn { 2.0 * p / turn - 1.0 } else { 1.0 - 2.0 * (p - turn) / (1.0 - turn) };
        o[0] = size * tri;
        o[1] = size * (std::f64::consts::FRAC_PI_2 * tri).sin();
        o[2] = size * (2.0 * p - 1.0);
        o[3] = if p < turn { size } else { -size };
        // the same numbers after every start, so that a bounce sounds like the take before it
        let mut h = (t.turns as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15);
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
        o[4] = size * (((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 52) as f64 - 1.0);
    }
    fn commit(&mut self) {
        self.now = self.trial;
    }
}

/// ADSR with RC curves, 0..5 V.
#[derive(Default)]
pub struct Env {
    dt: f64,
    v: f64,
    decaying: bool,
    trial: (f64, bool),
}

impl Block for Env {
    fn prepare(&mut self, sr: f64) {
        self.dt = 1.0 / sr;
    }
    fn reset(&mut self) {
        (self.v, self.decaying) = (0.0, false);
    }
    fn eval(&mut self, i: &[f64], k: &[f64], o: &mut [f64]) {
        let gate = i[0] > 1.0;
        let mut dec = gate && self.decaying;
        let (to, t) = if !gate { (0.0, k[3] / 4.6) } else if dec { (k[2], k[1] / 4.6) } else { (1.2, k[0] / 1.79) };
        let mut v = self.v + (to - self.v) * (1.0 - (-self.dt / t).exp());
        if gate && !dec && v >= 1.0 {
            (v, dec) = (1.0, true);
        }
        self.trial = (v, dec);
        o[0] = 5.0 * v;
    }
    fn commit(&mut self) {
        (self.v, self.decaying) = self.trial;
    }
}

/// The kit's VCA (eurorack.py `vca`): out = gain * 4 tanh(in / 4), gain = cv / 5 V.
pub struct Vca;
impl Block for Vca {
    fn prepare(&mut self, _: f64) {}
    fn reset(&mut self) {}
    fn eval(&mut self, i: &[f64], _: &[f64], o: &mut [f64]) {
        o[0] = (i[1] / 5.0).clamp(0.0, 1.0) * 4.0 * (i[0] / 4.0).tanh();
    }
    fn commit(&mut self) {}
}

/// Sends what comes back from an echo to the next stereo copy.
#[derive(Default)]
pub struct PingPong {
    now: [f64; 2],
    said: [f64; 2],
    /// which copy it is, what all hear on average, what the neighbour's echo gives; None = it plays without copies
    told: Option<(usize, f64, f64)>,
}
impl Block for PingPong {
    fn prepare(&mut self, _: f64) {}
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn eval(&mut self, x: &[f64], k: &[f64], y: &mut [f64]) {
        self.now = [x[0], x[1]];
        let (copy, all, neighbour) = self.told.unwrap_or((0, x[0], x[1]));
        let heard = x[0] + k[2] * (if copy == 0 { all } else { 0.0 } - x[0]);
        y[0] = heard + k[0] * (x[1] + k[1] * (neighbour - x[1]));
    }
    fn commit(&mut self) {
        self.said = self.now;
    }
    fn says(&self) -> [f64; 2] {
        self.said
    }
    fn told(&mut self, copy: usize, all: f64, neighbour: f64) {
        self.told = Some((copy, all, neighbour));
    }
}
