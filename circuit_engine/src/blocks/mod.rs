//! Block registry. Adding a block = one JSON description in `blocks/`, one Rust file here, one line in the table.
mod basic;
pub mod control;
mod growler;
pub mod own;
mod shared;
pub mod stage;

use crate::block::{Block, BlockSpec};
use crate::circuit::{Circuit, Spread};
use stage::Stage;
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
    ("lfo", include_str!("../../blocks/lfo.json"), Fast(|| Box::<basic::Lfo>::default())),
    ("env", include_str!("../../blocks/env.json"), Fast(|| Box::<basic::Env>::default())),
    ("vca", include_str!("../../blocks/vca.json"), Fast(|| Box::new(basic::Vca))),
    ("pingpong", include_str!("../../blocks/pingpong.json"), Fast(|| Box::<basic::PingPong>::default())),
    ("growler", include_str!("../../blocks/growler.json"), Fast(|| Box::<growler::Growler>::default())),
    ("shared_vcf", include_str!("../../blocks/shared_vcf.json"), Fast(|| Box::<shared::Shared>::default())),
    ("acid_filter", include_str!("../../circuits/acid_filter.json"), Parts),
    ("acid_bassline", include_str!("../../circuits/acid_bassline.json"), Parts),
    ("paired_ladder", include_str!("../../circuits/paired_ladder.json"), Parts),
    ("basspp", include_str!("../../circuits/basspp.json"), Parts),
    ("chip_vco", include_str!("../../circuits/chip_vco.json"), Parts),
    ("ladder", include_str!("../../circuits/ladder.json"), Parts),
    ("brass_filter", include_str!("../../circuits/brass_filter.json"), Parts),
    ("vactrol_vcf", include_str!("../../circuits/vactrol_vcf.json"), Parts),
    ("diode_chain", include_str!("../../circuits/diode_chain.json"), Parts),
    ("wavefolder", include_str!("../../circuits/wavefolder.json"), Parts),
    ("monotropa", include_str!("../../circuits/monotropa.json"), Parts),
    ("gritty_multi", include_str!("../../circuits/gritty_multi.json"), Parts),
    ("fuzz4", include_str!("../../circuits/fuzz4.json"), Parts),
    ("opdist", include_str!("../../circuits/opdist.json"), Parts),
    ("west_folder", include_str!("../../circuits/west_folder.json"), Parts),
    ("tubebox", include_str!("../../circuits/tubebox.json"), Parts),
    ("tapeecho", include_str!("../../circuits/tapeecho.json"), Parts),
    ("tapedeck", include_str!("../../circuits/tapedeck.json"), Parts),
    ("tapeloop", include_str!("../../circuits/tapeloop.json"), Parts),
    ("arp2600_vca", include_str!("../../circuits/arp2600_vca.json"), Parts),
    ("arp2600_env", include_str!("../../circuits/arp2600_env.json"), Parts),
    ("vintage_vca", include_str!("../../circuits/vintage_vca.json"), Parts),
    ("sh101_env", include_str!("../../circuits/sh101_env.json"), Parts),
    ("sh101_lfo", include_str!("../../circuits/sh101_lfo.json"), Parts),
    ("sh101_vcf", include_str!("../../circuits/sh101_vcf.json"), Parts),
    ("sh101_vco", include_str!("../../circuits/sh101_vco.json"), Parts),
    ("jp8_vcf", include_str!("../../circuits/jp8_vcf.json"), Parts),
    ("arp2600_vco", include_str!("../../circuits/arp2600_vco.json"), Parts),
    ("tube_vco", include_str!("../../circuits/tube_vco.json"), Parts),
    ("tube_vca", include_str!("../../circuits/tube_vca.json"), Parts),
    ("tube_vcf", include_str!("../../circuits/tube_vcf.json"), Parts),
    ("jp4_vco", include_str!("../../circuits/jp4_vco.json"), Parts),
    ("jp8_vco", include_str!("../../circuits/jp8_vco.json"), Parts),
    ("rackdelay", include_str!("../../circuits/rackdelay.json"), Parts),
    ("echo3005", include_str!("../../circuits/echo3005.json"), Parts),
    ("echo3205", include_str!("../../circuits/echo3205.json"), Parts),
    ("resonators", include_str!("../../circuits/resonators.json"), Parts),
    ("buzzy_filter", include_str!("../../circuits/buzzy_filter.json"), Parts),
    ("lowpass_gate", include_str!("../../circuits/lowpass_gate.json"), Parts),
    ("gritty_twin", include_str!("../../circuits/gritty_twin.json"), Parts),
    ("ringmod", include_str!("../../circuits/ringmod.json"), Parts),
    ("vco555", include_str!("../../circuits/vco555.json"), Parts),
    ("prism", include_str!("../../circuits/prism.json"), Parts),
    ("trisine", include_str!("../../circuits/trisine.json"), Parts),
    ("metalizer", include_str!("../../circuits/metalizer.json"), Parts),
    ("punchy_filter", include_str!("../../circuits/punchy_filter.json"), Parts),
    ("chip_vcf", include_str!("../../circuits/chip_vcf.json"), Parts),
    ("synthex_vcf", include_str!("../../circuits/synthex_vcf.json"), Parts),
    ("precision_adsr", include_str!("../../circuits/precision_adsr.json"), Parts),
    ("filtdist", include_str!("../../circuits/filtdist.json"), Parts),
    ("growler_parts", include_str!("../../circuits/growler_parts.json"), Parts),
    ("growler_euro", include_str!("../../circuits/growler_euro.json"), Parts),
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
    all.iter().find(|s| s.kind == kind).cloned().or_else(|| own::spec(kind))
}

/// A block that hears its stereo copies. It gets what they said, and its input "back", one inner sample late, so that an echo around it is no loop to solve.
pub fn meets(kind: &str) -> bool {
    kind == "pingpong"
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
    circuit_at(Stage::Normal, kind, bom, id, voice, spread).map(|c| c.map(|c| c.0))
}
/// `circuit` as the model of this stage, and the stage it really has: Normal where there is no other model.
pub fn circuit_at(stage: Stage, kind: &str, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Option<Result<(Circuit, Stage), String>> {
    let of = if own::is_own(kind) { spec(kind)? } else { TABLE.iter().find(|t| t.0 == kind && matches!(t.2, Parts)).map(|_| spec(kind).unwrap())? };
    if let Some(r) = bom.keys().find(|r| !of.parts.iter().any(|p| p.id == **r)) {
        return Some(Err(format!("no part called '{r}'")));
    }
    Some(match stage::spec(stage, &of, bom, id, voice, spread) {
        Some(own) => own.and_then(|(s, rest)| Circuit::build_voice(&s, &BTreeMap::new(), id, voice, &rest)).map(|c| (c, stage)),
        None => Circuit::build_voice(&of, bom, id, voice, spread).map(|c| (c, Stage::Normal)),
    }.map(|(c, ran)| (if stage == Stage::Draft && !stage::EXACT.contains(&kind) { c.quick() } else { c }, ran)))
}

/// Blocks had other names before version 0.1; projects saved then still say those.
const FORMERLY: [(&str, &str); 15] = [
    ("tb303", "acid_bassline"),
    ("flt303", "acid_filter"),
    ("arp4072", "paired_ladder"),
    ("moogladder", "ladder"),
    ("polivoks_parts", "growler_parts"),
    ("polivoks", "growler"),
    ("ms20", "gritty_multi"),
    ("korg35", "gritty_twin"),
    ("steiner", "diode_chain"),
    ("digisound80", "chip_vco"),
    ("digisound_vcf", "chip_vcf"),
    ("proone", "punchy_filter"),
    ("yamaha_cs", "brass_filter"),
    ("wasp", "buzzy_filter"),
    ("folder259", "west_folder"),
];
pub fn now_called(kind: &str) -> &str {
    FORMERLY.iter().find(|(old, _)| *old == kind).map_or(kind, |(_, new)| new)
}
/// What a block was called before, if it had another name.
pub fn once_called(kind: &str) -> Option<&'static str> {
    FORMERLY.iter().find(|(_, new)| *new == kind).map(|(old, _)| *old)
}
/// For `deserialize_with`: a block's kind, whatever it was called when it was saved.
pub fn kind_from<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    <String as serde::Deserialize>::deserialize(d).map(|k| now_called(&k).to_string())
}
