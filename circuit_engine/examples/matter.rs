//! cargo run --release --example matter -- kind [knob=value ...] [REF:value ...]
//! `kind` can also be a file from tools/import_netlist.py. Which parts matter? See `circuit/matter.rs`.
use circuit_engine::{blocks, circuit::matter::*, BlockSpec};

/// A circuit by name, or an imported one from its file.
fn spec_of(kind: &str) -> Result<BlockSpec, String> {
    if !kind.ends_with(".json") {
        return blocks::spec(kind).ok_or("unknown kind".into());
    }
    let text = std::fs::read_to_string(kind).map_err(|e| format!("{kind}: {e}"))?;
    let mut s: BlockSpec = serde_json::from_str(&text).map_err(|e| format!("{kind}: {e}"))?;
    s.kind = format!("file {}", s.kind); // never mistaken for a built-in one
    Ok(s)
}

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let spec = spec_of(&a[1])?;
    let mut knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
    let mut bom = std::collections::BTreeMap::new();
    for s in &a[2..] {
        match (s.split_once('='), s.split_once(':')) {
            (Some((k, v)), _) => knobs[spec.knobs.iter().position(|o| o.id == k).ok_or("unknown knob")?] = v.parse().map_err(|_| "not a number")?,
            (_, Some((r, v))) => { bom.insert(r.to_string(), v.to_string()); }
            _ => return Err(format!("what is '{s}'?")),
        }
    }
    let t = std::time::Instant::now();
    let m = matter(&spec, &bom, &knobs, 6, &|| true)?;
    println!("{}: {} parts in {:.1} s. Resistors {RESISTOR} %, capacitors {CAPACITOR} %, transistors {TRANSISTOR} % off. A millionth gives {:.0} dB.", a[1], m.parts.len(), t.elapsed().as_secs_f64(), m.floor);
    for c in &m.parts {
        let p = spec.parts.iter().find(|p| p.id == c.part).unwrap();
        println!("{:8} {:8} level {:+7.3} dB   colour {:6.1} dB   {}", c.part, p.value, c.level, c.colour, p.role);
    }
    Ok(())
}
