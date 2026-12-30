//! cargo run --release --example circuit_run -- kind in.f64 out.f64 rate knob=value ... [REF:value ...] [@node] [--plugin]
//! `kind` can also be a file from examples/import_netlist.rs. Runs one circuit block on its own. in.f64: one row per sample with all inputs; out.f64: likewise with all outputs (raw f64).
use circuit_engine::{block::Block, blocks::{self, stage::{self, Stage}}, circuit::Circuit, BlockSpec};
use std::{env, fs, time::Instant};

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = env::args().collect();
    // "kind:draft" and "kind:hq" run the other models
    let (kind, stage) = a[1].split_once(':').map_or((&a[1][..], Stage::Normal), |(k, s)| (k, if s == "draft" { Stage::Draft } else { Stage::Hq }));
    let spec = spec_of(kind)?;
    let mut knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
    let mut bom = std::collections::BTreeMap::new();
    let mut spec = spec;
    let mut plugin = false;
    for s in &a[5..] {
        if s == "--plugin" { plugin = true; continue }
        if let Some(node) = s.strip_prefix('@') {
            spec.outputs = vec![circuit_engine::block::Port { id: node.into(), signal: "audio".into() }]; // look at an inner node instead
            continue;
        }
        if let Some((k, v)) = s.split_once('=') {
            knobs[spec.knobs.iter().position(|o| o.id == k).ok_or("unknown knob")?] = v.parse()?;
        } else if let Some((r, v)) = s.split_once(':') {
            bom.insert(r.to_string(), v.to_string());
        }
    }
    // start at rest with these knobs, as SPICE does
    spec.knobs.iter_mut().zip(&knobs).for_each(|(k, v)| k.default = *v);
    if stage != Stage::Normal {
        (spec, bom) = (stage::spec(stage, &spec, &bom, "", 0, &Default::default()).ok_or("no such model, or a part changed that it does not know")??.0, Default::default());
    }
    let mut c = Circuit::build(&spec, &bom)?;
    c.prepare(a[4].parse()?);
    let x: Vec<f64> = fs::read(&a[2])?.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect();
    let (mut o, mut out) = (vec![0.0; spec.outputs.len()], Vec::new());
    let (rows, t) = (x.len() / spec.inputs.len(), Instant::now());
    if plugin {
        // the way the plugin runs it: several voices at once (here one), and with latches in stages
        let mut b = circuit_engine::circuit::bank::bank(vec![c]);
        for row in x.chunks_exact(spec.inputs.len()) {
            b.eval(row, &knobs, &mut o);
            b.commit();
            o.iter().for_each(|v| out.extend(v.to_le_bytes()));
        }
        println!("{:.2} passes and {:.2} us per sample, {} failures", b.passes() as f64 / rows as f64, t.elapsed().as_secs_f64() * 1e6 / rows as f64, b.failures());
        fs::write(&a[3], out)?;
        return Ok(());
    }
    for row in x.chunks_exact(spec.inputs.len()) {
        c.eval(row, &knobs, &mut o);
        c.commit();
        o.iter().for_each(|v| out.extend(v.to_le_bytes()));
    }
    let (n, cost) = c.size();
    println!("{n} unknown nodes, {cost} multiply-adds per solve, {:.2} passes and {:.2} us per sample, {} failures",
             c.passes as f64 / rows as f64, t.elapsed().as_secs_f64() * 1e6 / rows as f64, c.failures());
    fs::write(&a[3], out)?;
    Ok(())
}
