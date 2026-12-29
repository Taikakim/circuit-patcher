//! Three models of a circuit. Normal is its parts list. Draft (`circuits/draft/<kind>.json`) has whole stages as curves, so there is far less to
//! solve; HQ has every amplifier chip replaced by the transistors inside it. Only circuits compared bin by bin with Normal have them
//! (`tests/stages.rs`), all others run Normal at every stage.
//!
//! A Draft file has a circuit's parts list with ports and knobs left out, and three things more: kind "value" is a node that holds a number,
//! worked out when the circuit loads from the original's part values by their names (`R12`, and `TR5_is`, `TR5_bf`, `TR5_vaf`, `TR5_cjc` of a transistor), so other
//! values and each voice's tolerances reach the curves (within the limits the file may give, beyond them Normal plays); values of `res` are such formulas too; and a part without a value is the original's own.
use crate::block::{BlockSpec, Part};
use crate::circuit::{models, Expr, Name, Spread};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Stage {
    Draft,
    #[default]
    Normal,
    Hq,
}

const DRAFT: [(&str, &str); 6] = [
    ("arp2600_vca", include_str!("../../circuits/draft/arp2600_vca.json")),
    ("jp8_vcf", include_str!("../../circuits/draft/jp8_vcf.json")),
    ("paired_ladder", include_str!("../../circuits/draft/paired_ladder.json")),
    ("sh101_lfo", include_str!("../../circuits/draft/sh101_lfo.json")),
    ("sh101_vcf", include_str!("../../circuits/draft/sh101_vcf.json")),
    ("vintage_vca", include_str!("../../circuits/draft/vintage_vca.json")),
];
/// Solved as exactly in Draft as in Normal: what they do builds up over many samples, and so does a small error. They hardly take a second pass anyway.
pub(super) const EXACT: [&str; 3] = ["basspp", "prism", "vco555"];
const HQ: [&str; 3] = ["jp8_vcf", "sh101_vcf", "vintage_vca"];

#[derive(serde::Deserialize)]
struct Draft {
    parts: Vec<Part>,
    /// Part values (named as in the formulas) for which its curves were made. A printed value outside of it: Normal.
    #[serde(default)]
    within: BTreeMap<String, [f64; 2]>,
}

/// Every circuit that has a model of its own at a stage.
pub fn all() -> impl Iterator<Item = (&'static str, Stage)> {
    DRAFT.iter().map(|d| (d.0, Stage::Draft)).chain(HQ.iter().map(|k| (*k, Stage::Hq)))
}

/// Whether this circuit has another model for this stage.
pub fn has(stage: Stage, kind: &str) -> bool {
    all().any(|a| a == (kind, stage))
}

/// The parts list at a stage with the printed part values.
pub fn printed(stage: Stage, kind: &str) -> BlockSpec {
    spec(stage, &super::spec(kind).unwrap(), &BTreeMap::new(), "", 0, &Spread::default()).expect("a stage of its own").unwrap().0
}

/// The parts list of this circuit at this stage, for one voice, and the tolerances still to be drawn. None: run Normal. That is also the answer
/// when a part was changed that the Draft does not know.
pub fn spec(stage: Stage, of: &BlockSpec, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Option<Result<(BlockSpec, Spread), String>> {
    match stage {
        Stage::Normal => None,
        Stage::Hq => HQ.contains(&of.kind.as_str()).then(|| Ok((hq(of, bom), *spread))),
        Stage::Draft => {
            static ALL: std::sync::OnceLock<Vec<(&str, Draft)>> = std::sync::OnceLock::new();
            let all = ALL.get_or_init(|| DRAFT.iter().map(|d| (d.0, serde_json::from_str::<Draft>(d.1).unwrap_or_else(|e| panic!("draft/{}.json: {e}", d.0)))).collect());
            let one = &all.iter().find(|d| d.0 == of.kind)?.1;
            draft(of, one, bom, id, voice, spread).transpose()
        }
    }
}

fn draft(of: &BlockSpec, Draft { parts, within }: &Draft, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Result<Option<(BlockSpec, Spread)>, String> {
    let off = |percent: f64, what: String| 1.0 + percent / 100.0 * spread.draw(voice, id, &what);
    let mut known: Vec<(String, f64, usize)> = vec![]; // name, number, which part it is of
    for (i, p) in of.parts.iter().enumerate() {
        let text = bom.get(&p.id).unwrap_or(&p.value);
        let read = if p.kind == "cap" { crate::circuit::value } else { crate::circuit::ohms };
        let number = || read(text).filter(|v| *v > 0.0 && v.is_finite()).ok_or_else(|| format!("{}: '{text}' is not a value", p.id));
        match p.kind.as_str() {
            "res" | "pot" => known.push((p.id.clone(), number()? * off(spread.resistors, p.id.clone()), i)),
            "cap" => known.push((p.id.clone(), number()? * off(spread.capacitors, p.id.clone()), i)),
            "npn" | "pnp" => {
                let [is, bf, vaf, cjc] = models::main_values(text).ok_or_else(|| format!("{}: no {} model called '{text}'", p.id, p.kind))?;
                known.push((format!("{}_is", p.id), is * off(spread.transistors, p.id.clone()), i));
                known.push((format!("{}_bf", p.id), bf * off(2.0 * spread.transistors, format!("{} gain", p.id)), i));
                known.push((format!("{}_vaf", p.id), vaf, i));
                known.push((format!("{}_cjc", p.id), cjc, i));
            }
            _ => {}
        }
    }
    // as printed, before tolerances: all voices must run the same model
    let printed = |name: &str| {
        let (id, which) = name.split_once('_').unwrap_or((name, ""));
        let p = of.parts.iter().find(|p| p.id == id)?;
        let text = bom.get(id).unwrap_or(&p.value);
        match which { "" => crate::circuit::ohms(text), "is" => Some(models::main_values(text)?[0]), "bf" => Some(models::main_values(text)?[1]), "vaf" => Some(models::main_values(text)?[2]), _ => None }
    };
    if within.iter().any(|(name, [low, high])| !printed(name).is_some_and(|v| (*low..=*high).contains(&v))) {
        return Ok(None);
    }
    let numbers: Vec<f64> = known.iter().map(|k| k.1).collect();
    let used = std::cell::RefCell::new(of.parts.iter().map(|p| within.keys().any(|k| k.split('_').next() == Some(&p.id))).collect::<Vec<bool>>());
    let mut made = vec![];
    for p in parts {
        let mut p = p.clone();
        if p.value.is_empty() {
            let i = of.parts.iter().position(|o| o.id == p.id).ok_or_else(|| format!("draft of {}: no part {}", of.kind, p.id))?;
            used.borrow_mut()[i] = true;
            p.value = match known.iter().find(|k| k.0 == p.id) {
                Some(k) => format!("{:e}", k.1),
                None => bom.get(&p.id).unwrap_or(&of.parts[i].value).clone(),
            };
        } else if matches!(p.kind.as_str(), "value" | "res") {
            let find = |s: &str| {
                let at = known.iter().position(|k| k.0 == s)?;
                used.borrow_mut()[known[at].2] = true;
                Some(Name::Knob(at))
            };
            let x = Expr::parse(&p.value, &find).map_err(|e| format!("draft of {}, {}: {e}", of.kind, p.id))?.eval(&[], &numbers).0;
            if !x.is_finite() {
                return Ok(None);
            }
            p.value = format!("{x:e}");
        }
        made.push(p);
    }
    let used = used.into_inner();
    if of.parts.iter().zip(&used).any(|(p, used)| !used && bom.get(&p.id).is_some_and(|v| *v != p.value)) {
        return Ok(None);
    }
    let rest = Spread { resistors: 0.0, capacitors: 0.0, ..*spread }; // drawn already; diodes that are still parts draw their own
    Ok(Some((BlockSpec { kind: format!("{}_draft", of.kind), parts: made, ..of.clone() }, rest)))
}

/// One half of an LM13700 (figure 16 of its data sheet), or a CA3080, whose control current runs through one junction and a plain mirror.
const MIRROR: [&str; 2] = ["npn ctl a low, npn t ctl a, npn a a low", "npn ctl ctl low, npn t ctl low"];
const REST: &str = "npn c4 inn t, npn c5 inp t, pnp m4 m4 top, pnp c4 m4 top, pnp d7 c4 m4, npn m5 m5 low, npn d7 m5 low, npn out d7 m5, pnp m6 m6 top, pnp c5 m6 top, pnp out c5 m6";

fn hq(of: &BlockSpec, bom: &BTreeMap<String, String>) -> BlockSpec {
    let mut parts = vec![];
    for p in &of.parts {
        let mut p = Part { value: bom.get(&p.id).unwrap_or(&p.value).clone(), ..p.clone() };
        if p.kind != "ota" || !models::names("ota").contains(&p.value.as_str()) {
            parts.push(p);
            continue;
        }
        let plain = p.value == "CA3080";
        let pins = std::mem::take(&mut p.nodes);
        for (i, t) in MIRROR[plain as usize].split(", ").chain(REST.split(", ")).enumerate() {
            let [kind, nodes @ ..] = &t.split(' ').collect::<Vec<_>>()[..] else { unreachable!() };
            let node = |n: &&str| ["inp", "inn", "out", "ctl", "top", "low"].iter().position(|q| q == n).map_or_else(|| format!("{}_{n}", p.id), |at| pins[at].clone());
            let model = if plain && i == 0 { p.mirror.clone().unwrap_or("mirror".into()) } else { if *kind == "npn" { "N" } else { "P" }.into() };
            parts.push(Part { id: format!("{}_Q{}", p.id, i + 1), kind: kind.to_string(), value: format!("{} {model}", p.value), nodes: nodes.iter().map(node).collect(), ..p.clone() });
        }
    }
    BlockSpec { kind: format!("{}_hq", of.kind), parts, ..of.clone() }
}
