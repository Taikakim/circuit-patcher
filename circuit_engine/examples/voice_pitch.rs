//! cargo run --release --example voice_pitch -- [resistors=1] [capacitors=5] [transistors=10] [kind ...]
//! How far apart the voices of every oscillator play when parts differ from voice to voice: cents off the printed parts, eight voices, 0 to 5 V.
use circuit_engine::{block::Block, blocks, circuit::{Circuit, Spread}};
use std::collections::BTreeMap;
/// Kind, knobs that make one oscillator audible alone, output.
const ALL: &[(&str, &[(&str, f64)], &str)] = &[
    ("jp8_vco", &[("wave1", 1.0), ("detune", 0.0)], "out1"), ("jp8_vco", &[("wave2", 1.0), ("detune", 0.0)], "out2"), ("jp4_vco", &[], ""), ("tube_vco", &[], ""), ("sh101_vco", &[], ""), ("arp2600_vco", &[], ""),
    ("chip_vco", &[], ""), ("vco555", &[], ""), ("prism", &[], ""), ("trisine", &[], ""), ("acid_bassline", &[], ""),
];
fn hz(c: &mut Circuit, x: &[f64], k: &[f64], out: usize, outs: usize, guess: f64) -> Option<f64> {
    let sr = 192e3;
    c.prepare(sr);
    let mut o = vec![0.0; outs];
    let n = (sr * (0.06 + 12.0 / guess)) as usize;
    let y: Vec<f64> = (0..n).map(|_| { c.eval(x, k, &mut o); c.commit(); o[out] }).skip((0.05 * sr) as usize).collect();
    let (lo, hi) = y.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    let (low, high, mut armed, mut up) = (lo + 0.3 * (hi - lo), lo + 0.6 * (hi - lo), false, vec![]);
    for i in 1..y.len() {
        armed |= y[i] < low;
        if armed && y[i] >= high { up.push(i as f64 - (y[i] - high) / (y[i] - y[i - 1])); armed = false; }
    }
    (up.len() > 2 && hi - lo > 0.05).then(|| sr * (up.len() - 1) as f64 / (up[up.len() - 1] - up[0]))
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |n: &str, d: f64| a.iter().find_map(|a| a.strip_prefix(&format!("{n}="))).map_or(d, |v| v.parse().unwrap());
    let spread = Spread { resistors: get("resistors", 1.0), capacitors: get("capacitors", 5.0), transistors: get("transistors", 10.0), ..Spread::default() };
    let asked: Vec<&String> = a.iter().filter(|a| !a.contains('=')).collect();
    for (kind, set, out) in ALL.iter().filter(|k| asked.is_empty() || asked.iter().any(|a| *a == k.0)) {
        let spec = blocks::spec(kind).unwrap();
        let Some(jack) = spec.inputs.iter().position(|p| p.id == "voct") else { println!("{kind}: no pitch jack"); continue };
        let k: Vec<f64> = spec.knobs.iter().map(|k| set.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
        let (o, outs) = (spec.outputs.iter().position(|p| p.id == *out).unwrap_or(0), spec.outputs.len());
        let play = |v: usize, s: &Spread| -> Vec<Option<f64>> {
            let mut c = Circuit::build_voice(&spec, &BTreeMap::new(), "osc", v, s).unwrap();
            (0..6).map(|volts| { let mut x = vec![0.0; spec.inputs.len()]; x[jack] = volts as f64; hz(&mut c, &x, &k, o, outs, 40.0 * 2f64.powi(volts)) }).collect()
        };
        let plain = play(0, &Spread::default());
        println!("{kind} {out}  printed: {}", plain.iter().map(|h| h.map_or("-".into(), |h| format!("{h:.1}"))).collect::<Vec<_>>().join(" "));
        let all: Vec<Vec<Option<f64>>> = std::thread::scope(|s| (0..8).map(|v| { let (play, spread) = (&play, &spread); s.spawn(move || play(v, spread)) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let mut worst = 0f64;
        for (v, y) in all.iter().enumerate() {
            let c: Vec<String> = y.iter().zip(&plain).map(|(a, b)| match (a, b) { (Some(a), Some(b)) => { let c = 1200.0 * (a / b).log2(); worst = worst.max(c.abs()); format!("{c:+8.1}") } _ => "       -".into() }).collect();
            println!("   voice {} {}", v + 1, c.join(""));
        }
        println!("   worst {worst:.1} cents");
    }
}
