// Owner: SENDAI (created 2026-12-29). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! Circuits that came in while the program runs: imported from a netlist, or carried by a project. Their kind is made from what is in them,
//! "own/puff/3fa2b1c4d5e6f708": the same circuit is the same kind everywhere, and a changed one is another kind. So nothing ever has to be replaced.
use crate::block::BlockSpec;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, sync::{Arc, RwLock}};

type All = BTreeMap<String, Arc<(BlockSpec, Value)>>;
static ALL: RwLock<All> = RwLock::new(BTreeMap::new());

/// A bigger one could not play anyway.
const PARTS: usize = 600;

pub fn is_own(kind: &str) -> bool {
    kind.starts_with("own/")
}
/// "puff" of "own/puff/3fa2b1c4d5e6f708".
pub fn name(kind: &str) -> Option<&str> {
    kind.strip_prefix("own/")?.rsplit_once('/').map(|n| n.0)
}
fn got(kind: &str) -> Option<Arc<(BlockSpec, Value)>> {
    ALL.read().unwrap_or_else(|e| e.into_inner()).get(kind).cloned()
}
pub(super) fn spec(kind: &str) -> Option<BlockSpec> {
    is_own(kind).then(|| got(kind).map(|o| o.0.clone()))?
}
/// The circuit as it came in, for the file of a project.
pub fn json(kind: &str) -> Option<Value> {
    got(kind).map(|o| o.1.clone())
}
pub fn kinds() -> Vec<String> {
    ALL.read().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect()
}

/// The name a circuit gets if it is called this.
pub fn called(said: &str) -> String {
    let plain: String = said.trim().chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).take(40).collect();
    if plain.trim().is_empty() { "circuit".into() } else { plain.trim().into() }
}

/// The kind a circuit has, and the circuit with that written into it.
fn named(circuit: &Value) -> Result<(String, Value), String> {
    let mut v = circuit.clone();
    let o = v.as_object_mut().ok_or("not a circuit")?;
    let said = o.get("type").and_then(Value::as_str).unwrap_or_default().to_string();
    let plain = called(name(&said).unwrap_or(&said));
    o.insert("type".into(), "".into());
    // FNV-1a over the text, whose keys come sorted
    let hash = v.to_string().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let kind = format!("own/{plain}/{hash:016x}");
    v["type"] = kind.clone().into();
    Ok((kind, v))
}
pub fn kind_of(circuit: &Value) -> Result<String, String> {
    named(circuit).map(|n| n.0)
}

/// Take in a circuit, `circuits/*.json` style. Returns its kind. What is wrong with its parts shows when it is built, like with any other circuit.
pub fn register(circuit: &Value) -> Result<String, String> {
    let (kind, v) = named(circuit)?;
    if got(&kind).is_none() {
        let err = |e: String| format!("{}: {e}", name(&kind).unwrap_or_default());
        let s = <BlockSpec as serde::Deserialize>::deserialize(&v).map_err(|e| err(e.to_string()))?;
        check(&s).map_err(err)?;
        ALL.write().unwrap_or_else(|e| e.into_inner()).insert(kind.clone(), Arc::new((s, v)));
    }
    Ok(kind)
}

fn check(s: &BlockSpec) -> Result<(), String> {
    fn twice<'a>(ids: impl Iterator<Item = &'a String>, what: &str) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for i in ids {
            if i.is_empty() || !seen.insert(i) {
                return Err(format!("{what} '{i}' is there twice or has no name"));
            }
        }
        Ok(())
    }
    if s.parts.is_empty() || s.parts.len() > PARTS {
        return Err(format!("{} parts: it takes 1 to {PARTS}", s.parts.len()));
    }
    if s.outputs.is_empty() || s.outputs.len() > 32 || s.inputs.len() > 32 || s.knobs.len() > 64 {
        return Err("it takes 1 to 32 outputs, up to 32 inputs and up to 64 knobs".into());
    }
    twice(s.parts.iter().map(|p| &p.id), "part")?;
    twice(s.inputs.iter().map(|p| &p.id), "input")?;
    twice(s.outputs.iter().map(|p| &p.id), "output")?;
    twice(s.knobs.iter().map(|k| &k.id), "knob")?;
    if let Some(p) = s.inputs.iter().chain(&s.outputs).find(|p| p.id.contains('.')) {
        return Err(format!("a jack can't be called '{}'", p.id)); // cables say "block.jack"
    }
    if let Some(k) = s.knobs.iter().find(|k| !(k.min.is_finite() && k.max.is_finite() && k.min < k.max && (k.min..=k.max).contains(&k.default) && (!k.log || k.min > 0.0))) {
        return Err(format!("the range of knob '{}' makes no sense", k.id));
    }
    if s.settles.is_some_and(|t| !(0.0..=30.0).contains(&t)) {
        return Err("it may take 0 to 30 seconds to settle".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{blocks, Engine, Patch};

    fn vca() -> Value {
        serde_json::from_str(include_str!("../../circuits/arp2600_vca.json")).unwrap()
    }

    #[test]
    fn the_same_circuit_is_the_same_kind() {
        let kind = register(&vca()).unwrap();
        assert!(name(&kind) == Some("arp2600_vca") && blocks::spec(&kind).unwrap().parts.len() == blocks::spec("arp2600_vca").unwrap().parts.len());
        assert_eq!(register(&json(&kind).unwrap()).unwrap(), kind, "carried by a project and back");
        let mut other = vca();
        other["parts"][0]["value"] = "1k".into();
        assert_ne!(register(&other).unwrap(), kind);
    }

    /// The built-in circuit runs on generated code, its twin on the general solver.
    #[test]
    fn it_sounds_like_its_twin() {
        let kind = register(&vca()).unwrap();
        let play = |kind: &str| {
            let text = format!(r#"{{"blocks": [{{"id": "keys", "type": "host"}}, {{"id": "vco", "type": "vco"}}, {{"id": "v", "type": "{kind}"}}, {{"id": "out", "type": "out"}}],
                "cables": [{{"from": "keys.pitch", "to": "vco.pitch"}}, {{"from": "vco.saw", "to": "v.in"}}, {{"from": "keys.gate", "to": "v.lin"}}, {{"from": "v.out", "to": "out.in"}}]}}"#);
            let patch: Patch = serde_json::from_str(&text).unwrap();
            let mut e = Engine::build(&patch, 48e3, 4).unwrap_or_else(|e| panic!("{e}"));
            e.set_host(0.0, true, 1.0);
            (0..4000).map(|_| e.process()).collect::<Vec<f64>>()
        };
        let (a, b) = (play("arp2600_vca"), play(&kind));
        let top = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let off = a.iter().zip(&b).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        assert!(top > 0.01 && off < 2e-3 * top, "{off} of {top}");
    }

    #[test]
    fn what_makes_no_sense_is_refused_and_nothing_panics() {
        assert!(register(&"x".into()).is_err());
        let spoil = |f: &dyn Fn(&mut Value)| { let mut v = vca(); f(&mut v); v };
        for v in [
            spoil(&|v| v["parts"] = Value::Array(vec![])),
            spoil(&|v| v["outputs"] = Value::Array(vec![])),
            spoil(&|v| v["parts"][1]["ref"] = v["parts"][0]["ref"].clone()),
            spoil(&|v| v["knobs"][0]["max"] = (-5.0).into()),
            spoil(&|v| v["inputs"][0]["id"] = "a.b".into()),
        ] {
            assert!(register(&v).is_err());
        }
        // these come in and have to fail, or play, when they are built
        for v in [
            spoil(&|v| v["parts"][0]["kind"] = "warp core".into()),
            spoil(&|v| v["parts"][0]["value"] = "ten".into()),
            spoil(&|v| v["parts"][0]["value"] = "0".into()),
            spoil(&|v| v["parts"][0]["nodes"] = Value::Array(vec![])),
            spoil(&|v| v["parts"].as_array_mut().unwrap().iter_mut().for_each(|p| p["nodes"] = Value::Array(vec!["a".into(); 9]))),
            spoil(&|v| v["parts"].as_array_mut().unwrap().iter_mut().for_each(|p| { p["nodes"].as_array_mut().unwrap().pop(); })),
            spoil(&|v| v["outputs"][0]["id"] = "nowhere".into()),
            spoil(&|v| v["inputs"][0]["id"] = "nowhere".into()),
            spoil(&|v| v["parts"].as_array_mut().unwrap().retain(|p| p["kind"] == "res")),
            spoil(&|v| v["knobs"] = Value::Array(vec![])),
        ] {
            if let Ok(kind) = register(&v) {
                let _ = blocks::create(&kind, &Default::default());
            }
        }
        assert!(blocks::spec("own/nobody/0000000000000000").is_none());
    }
}
