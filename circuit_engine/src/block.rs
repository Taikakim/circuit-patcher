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
    /// The note just set starts the envelopes anew although the key before is still down: the gate dips, the glide goes on.
    fn strike(&mut self) {}
    /// Only for the block that brings in the plugin's audio input: the next inner sample, 1.0 = full scale.
    fn hear(&mut self, _: f64) {}
    /// The host's tempo.
    fn tempo(&mut self, _beats_per_second: f64) {}
    /// Patterns and modes, for the control board only.
    fn setup(&mut self) -> Option<&mut crate::blocks::control::Setup> {
        None
    }
    /// Where a running sequencer is, and starting another voice's sequencer at that place (it sounds from its next step on).
    fn clock(&self) -> Option<crate::blocks::control::Clock> {
        None
    }
    fn join(&mut self, _clock: crate::blocks::control::Clock) {}
    /// The block sits in a feedback loop between blocks: answers must be exact enough for the loop to settle on.
    fn in_loop(&mut self, _yes: bool) {}
    /// Only for blocks that hear their stereo copies: what this one tells the others after every sample, and what it is told then: which copy it is,
    /// the average of what all say first, and what the copy before it says second (the last one, for the first copy).
    fn says(&self) -> [f64; 2] {
        [0.0; 2]
    }
    fn told(&mut self, _copy: usize, _all: f64, _neighbour: f64) {}
    /// Every inner voltage after the last committed sample, for looking inside (order: `Circuit::nodes`). Empty = sealed.
    fn taps(&self) -> &[f64] {
        &[]
    }
    /// The same voltages with nothing played.
    fn rest(&self) -> &[f64] {
        &[]
    }
    /// Take over the state of the same circuit with other part values: as far from this one's rest as that one was from its own.
    /// (With the voltages themselves, the way to the new resting point would be a click.) False if the block cannot.
    fn take_state(&mut self, _voltages: &[f64], _currents: &[f64], _rest: &[f64]) -> bool {
        false
    }
    fn cap_currents(&self) -> &[f64] {
        &[]
    }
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
    /// The bill of materials. If the parts say where they are connected, the circuit solver can run them (`circuit`).
    #[serde(default)]
    pub parts: Vec<Part>,
    /// It has an oscillator made of parts that runs without being played. The solver then watches for its sudden turns and gives it a
    /// nudge when it is switched on.
    #[serde(default)]
    pub runs_alone: bool,
    /// the only node that gets this nudge; left out: all of them. For circuits where something else would amplify it into a thump
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nudge: Option<String>,
    /// seconds such an oscillator needs until its slow parts rest, if more than 1.5
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settles: Option<f64>,
    /// the node that tips over when such an oscillator turns round, if the solver does not find it by itself
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tips: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Part {
    #[serde(rename = "ref")]
    pub id: String,
    pub kind: String,
    /// "33n", "10k", a model name, or a formula, depending on `kind`
    pub value: String,
    #[serde(default)]
    pub nodes: Vec<String>,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub source: String,
    /// "OK", "GENERIC" (a stand-in model), "IDEAL" (a formula instead of the real parts), "OPEN"
    #[serde(default)]
    pub status: String,
    /// Pots: the knob that turns it (two pots on one knob = a dual pot), "audio", "reverse audio" or linear taper, resistance left at the ends.
    #[serde(default)]
    pub knob: Option<String>,
    #[serde(default)]
    pub taper: Option<String>,
    #[serde(default)]
    pub end: Option<f64>,
    /// "pitch" or "scale": the resistor whose value stands for this voice's own trimmer when an oscillator's parts have tolerances.
    /// With "pitch2" and "scale2" for the second oscillator of a circuit that has two chips.
    /// "current" and "charge": the OTA and the capacitor that set such an oscillator's pitch, if no chip does.
    #[serde(default)]
    pub trim: Option<String>,
    /// CA3080 only, for HQ: the transistor at its control pin, if not the usual "mirror"
    #[serde(default)]
    pub mirror: Option<String>,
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
    /// What it does, for the mouse-over text. Knobs of circuits get theirs from the role of their pot.
    #[serde(default)]
    pub about: String,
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
