//! cargo run --release --example circuit_run -- kind in.f64 out.f64 rate knob=value ... [REF:value ...]
//! Runs one circuit block on its own. in.f64: one row per sample with all inputs; out.f64: likewise with all outputs (raw f64).
use circuit_engine::{block::Block, blocks, circuit::Circuit};
use std::{env, fs, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = env::args().collect();
    let spec = blocks::spec(&a[1]).ok_or("unknown kind")?;
    let mut knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
    let mut bom = std::collections::BTreeMap::new();
    for s in &a[5..] {
        if let Some((k, v)) = s.split_once('=') {
            knobs[spec.knobs.iter().position(|o| o.id == k).ok_or("unknown knob")?] = v.parse()?;
        } else if let Some((r, v)) = s.split_once(':') {
            bom.insert(r.to_string(), v.to_string());
        }
    }
    let mut c = Circuit::build(&spec, &bom)?;
    c.prepare(a[4].parse()?);
    let x: Vec<f64> = fs::read(&a[2])?.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect();
    let (mut o, mut out) = (vec![0.0; spec.outputs.len()], Vec::new());
    let (rows, t) = (x.len() / spec.inputs.len(), Instant::now());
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
