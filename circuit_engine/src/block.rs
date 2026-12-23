//! The contract every circuit block fulfils, and its description (one JSON file per block, shared with Python and the UI).
use serde::Deserialize;

/// `eval` may be called several times per sample with different inputs while a feedback loop is being solved. It must always
/// start from the last COMMITTED state and must not change that state; `commit` then keeps the latest `eval`.
pub trait Block: Send {
    fn prepare(&mut self, sample_rate: f64);
    fn reset(&mut self);
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]);
    fn commit(&mut self);
    /// Only for the block that plays the host's notes: pitch and bend in volts (1 V/oct), gate, velocity 0..1.
    fn notes(&mut self, _pitch: f64, _bend: f64, _gate: bool, _velocity: f64) {}
    /// How many COMMITTED samples the block's own solver failed on since `prepare`. A model that can fail must count it here.
    fn failures(&self) -> u64 {
        0
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlockSpec {
    #[serde(rename = "type")]
    pub kind: String,
    pub what: String,
    pub inputs: Vec<Port>,
    pub outputs: Vec<Port>,
    #[serde(default)]
    pub knobs: Vec<Knob>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Port {
    pub id: String,
    /// "audio" | "cv" | "gate" | "node" (a point inside the circuit, brought out as a jack)
    pub signal: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Knob {
    pub id: String,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    /// Times and frequencies: equal knob travel = equal ratio. Needs min > 0.
    #[serde(default)]
    pub log: bool,
    /// On/off: 0 or 1.
    #[serde(default)]
    pub switch: bool,
}

impl Knob {
    /// Knob travel 0..1 -> value, and back.
    pub fn from_unit(&self, u: f64) -> f64 {
        let u = if self.switch { (u >= 0.5) as u8 as f64 } else { u.clamp(0.0, 1.0) };
        let v = if self.log { self.min * (self.max / self.min).powf(u) } else { self.min + (self.max - self.min) * u };
        v.clamp(self.min, self.max)
    }
    pub fn to_unit(&self, v: f64) -> f64 {
        let v = v.clamp(self.min, self.max);
        if self.log { (v / self.min).ln() / (self.max / self.min).ln() } else { (v - self.min) / (self.max - self.min) }
    }
}
