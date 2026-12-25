//! Block registry. Adding a block = one JSON description in `blocks/`, one Rust file here, one line in the table.
mod basic;
pub mod control;
mod polivoks;
mod shared;

use crate::block::{Block, BlockSpec};
use crate::circuit::{Circuit, Spread};
use std::collections::BTreeMap;

enum Make {
    /// equations written by hand
    Fast(fn() -> Box<dyn Block>),
    /// the parts list itself, run by the circuit solver
    Parts,
}
use Make::*;

const TABLE: &[(&str, &str, Make)] = &[
    ("host", include_str!("../../blocks/host.json"), Fast(|| Box::<basic::Host>::default())),
    ("control", include_str!("../../blocks/control.json"), Fast(|| Box::<control::Control>::default())),
    ("input", include_str!("../../blocks/input.json"), Fast(|| Box::<basic::Input>::default())),
    ("out", include_str!("../../blocks/out.json"), Fast(|| Box::new(basic::Out))),
    ("vco", include_str!("../../blocks/vco.json"), Fast(|| Box::<basic::Vco>::default())),
    ("env", include_str!("../../blocks/env.json"), Fast(|| Box::<basic::Env>::default())),
    ("vca", include_str!("../../blocks/vca.json"), Fast(|| Box::new(basic::Vca))),
    ("polivoks", include_str!("../../blocks/polivoks.json"), Fast(|| Box::<polivoks::Polivoks>::default())),
    ("shared_vcf", include_str!("../../blocks/shared_vcf.json"), Fast(|| Box::<shared::Shared>::default())),
    ("flt303", include_str!("../../circuits/flt303.json"), Parts),
    ("tb303", include_str!("../../circuits/tb303.json"), Parts),
    ("arp4072", include_str!("../../circuits/arp4072.json"), Parts),
    ("basspp", include_str!("../../circuits/basspp.json"), Parts),
    ("digisound80", include_str!("../../circuits/digisound80.json"), Parts),
    ("moogladder", include_str!("../../circuits/moogladder.json"), Parts),
    ("yamaha_cs", include_str!("../../circuits/yamaha_cs.json"), Parts),
    ("vactrol_vcf", include_str!("../../circuits/vactrol_vcf.json"), Parts),
    ("steiner", include_str!("../../circuits/steiner.json"), Parts),
    ("wavefolder", include_str!("../../circuits/wavefolder.json"), Parts),
    ("monotropa", include_str!("../../circuits/monotropa.json"), Parts),
    ("ms20", include_str!("../../circuits/ms20.json"), Parts),
    ("fuzz4", include_str!("../../circuits/fuzz4.json"), Parts),
    ("opdist", include_str!("../../circuits/opdist.json"), Parts),
    ("folder259", include_str!("../../circuits/folder259.json"), Parts),
    ("rackdelay", include_str!("../../circuits/rackdelay.json"), Parts),
    ("echo3005", include_str!("../../circuits/echo3005.json"), Parts),
    ("echo3205", include_str!("../../circuits/echo3205.json"), Parts),
    ("resonators", include_str!("../../circuits/resonators.json"), Parts),
    ("wasp", include_str!("../../circuits/wasp.json"), Parts),
    ("lowpass_gate", include_str!("../../circuits/lowpass_gate.json"), Parts),
    ("korg35", include_str!("../../circuits/korg35.json"), Parts),
    ("ringmod", include_str!("../../circuits/ringmod.json"), Parts),
    ("vco555", include_str!("../../circuits/vco555.json"), Parts),
    ("prism", include_str!("../../circuits/prism.json"), Parts),
    ("trisine", include_str!("../../circuits/trisine.json"), Parts),
    ("metalizer", include_str!("../../circuits/metalizer.json"), Parts),
    ("proone", include_str!("../../circuits/proone.json"), Parts),
    ("digisound_vcf", include_str!("../../circuits/digisound_vcf.json"), Parts),
    ("precision_adsr", include_str!("../../circuits/precision_adsr.json"), Parts),
    ("filtdist", include_str!("../../circuits/filtdist.json"), Parts),
    ("polivoks_parts", include_str!("../../circuits/polivoks_parts.json"), Parts),
];

pub fn kinds() -> impl Iterator<Item = &'static str> {
    TABLE.iter().map(|t| t.0)
}

/// The kinds that run on their parts list.
pub fn circuits() -> impl Iterator<Item = &'static str> {
    TABLE.iter().filter(|t| matches!(t.2, Parts)).map(|t| t.0)
}

pub fn spec(kind: &str) -> Option<BlockSpec> {
    static ALL: std::sync::OnceLock<Vec<BlockSpec>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| TABLE.iter().map(|t| serde_json::from_str(t.1).unwrap_or_else(|e| panic!("blocks/{}.json: {e}", t.0))).collect());
    all.iter().find(|s| s.kind == kind).cloned()
}

/// The kinds that hear the host's notes; a patch has at most one such block.
pub fn plays_notes(kind: &str) -> bool {
    kind == "host" || kind == "control"
}

/// `bom` = part values changed from the block's own list.
pub fn create(kind: &str, bom: &BTreeMap<String, String>) -> Result<Box<dyn Block>, String> {
    if let Some(c) = circuit(kind, bom, "", 0, &Spread::default()) {
        return Ok(Box::new(c?));
    }
    let t = TABLE.iter().find(|t| t.0 == kind).ok_or_else(|| format!("unknown type '{kind}'"))?;
    match &t.2 {
        Fast(_) if !bom.is_empty() => Err("its parts cannot be changed: it runs on hand-written equations".into()),
        Fast(f) => Ok(f()),
        Parts => unreachable!(),
    }
}

/// For kinds that run on their parts list: the circuit as it is in one voice of the block called `id`.
pub fn circuit(kind: &str, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Option<Result<Circuit, String>> {
    TABLE.iter().find(|t| t.0 == kind && matches!(t.2, Parts)).map(|_| Circuit::build_voice(&spec(kind).unwrap(), bom, id, voice, spread))
}
