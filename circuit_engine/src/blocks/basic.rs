//! The plain modules around the filters. Ideal behaviour, not circuit models (yet).
use crate::block::Block;

/// Its outputs (pitch, gate, velocity) are written by `Engine::set_host`.
pub struct Host;
impl Block for Host {
    fn prepare(&mut self, _: f64) {}
    fn reset(&mut self) {}
    fn eval(&mut self, _: &[f64], _: &[f64], _: &mut [f64]) {}
    fn commit(&mut self) {}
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
