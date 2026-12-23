//! The contract every circuit block fulfils, and its description (one JSON file per block, shared with Python and the UI).
use serde::Deserialize;

/// `eval` may be called several times per sample with different inputs while a feedback loop is being solved. It must always
/// start from the last COMMITTED state and must not change that state; `commit` then keeps the latest `eval`.
pub trait Block: Send {
    fn prepare(&mut self, sample_rate: f64);
    fn reset(&mut self);
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]);
    fn commit(&mut self);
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
}
