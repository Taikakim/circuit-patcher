//! A patch as plain data: what the UI edits, presets store and the compile step reads.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub blocks: Vec<Instance>,
    #[serde(default)]
    pub cables: Vec<Cable>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instance {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub knobs: BTreeMap<String, f64>,
    /// Parts changed from the block's own list, by reference: {"C18": "22n"}. Only for blocks run by the circuit solver.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bom: BTreeMap<String, String>,
}

/// Ends are "instance.port". Several cables into one input add up; `amount` is the attenuverter on the cable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cable {
    pub from: String,
    pub to: String,
    #[serde(default = "one")]
    pub amount: f64,
}

fn one() -> f64 {
    1.0
}
