//! cargo run --release --example bench_own -- circuit.json out knob=value ... [REF:value ...]    what an imported circuit costs in the plugin's way of running it: voices x notes, 48 kHz.
//! The circuit needs an input for the pitch as its first; `out` is the output to listen to.
use circuit_engine::{circuit::Spread, Cable, Instance, Patch, Poly};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let kind = circuit_engine::blocks::own::register(&j).unwrap();
    let mut it = Instance { id: "c".into(), kind, ..Default::default() };
    for s in &a[2..] {
        if let Some((k, v)) = s.split_once('=') { it.knobs.insert(k.into(), v.parse().unwrap()); } else if let Some((r, v)) = s.split_once(':') { it.bom.insert(r.into(), v.into()); }
    }
    let b = |id: &str| Instance { id: id.into(), kind: id.into(), ..Default::default() };
    let c = |a: String, b: String| Cable { from: a, to: b, amount: 1.0 };
    let p = Patch { blocks: vec![b("host"), it, b("out")], cables: vec![c("host.pitch".into(), format!("c.{}", j["inputs"][0]["id"].as_str().unwrap())), c(format!("c.{}", a[1]), "out.in".into())] };
    for voices in [1, 4, 8] {
        for volts in [0.0, 2.0, 4.0, 6.0, 7.0] {
            let mut q = Poly::build(&p, 48e3, 1, voices, &Spread::default()).unwrap();
            let mut o = vec![0.0; 256];
            (0..voices).for_each(|v| { let k = q.key(v); (k.pitch, k.gate, k.velocity) = (volts + v as f64 / 24.0, true, 0.7); });
            (0..20).for_each(|_| q.render(&mut o, None));
            let (n, t) = (60, std::time::Instant::now());
            (0..n).for_each(|_| q.render(&mut o, None));
            print!("{voices} voices at {volts} V: {:.0} %   ", 100.0 * t.elapsed().as_secs_f64() / (n as f64 * 256.0 / 48e3));
        }
        println!();
    }
}
