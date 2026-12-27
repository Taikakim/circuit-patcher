//! cargo run --release --example spectrum -- <circuit> <jack=volts of a saw> <knob> [knob=value ...] [hz=110]    what a knob does to the sound
//! Overtones 1 to 16 at the first output in dB over 1 V, with the knob at its lowest, in the middle and at its highest.
use circuit_engine::{block::Block, blocks, circuit::{bank::bank, Circuit}};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let spec = blocks::spec(&a[1]).expect("no such circuit");
    let set: Vec<(&str, f64)> = a[2..].iter().filter_map(|s| s.split_once('=').map(|(k, v)| (k, v.parse().unwrap()))).collect();
    let (sr, turned) = (192e3, a.iter().skip(2).find(|s| !s.contains('=')).expect("which knob?"));
    let hz = set.iter().find(|s| s.0 == "hz").map_or(110.0, |s| s.1);
    let period = (sr / hz).round();
    for part in [0.0, 0.5, 1.0] {
        let k: Vec<f64> = spec.knobs.iter().map(|k| if &k.id == turned { k.from_unit(part) } else { set.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1) }).collect();
        let mut c = Circuit::build(&spec, &Default::default()).unwrap();
        c.prepare(sr);
        let mut b = bank(vec![c]);
        let (mut y, n) = (vec![0.0; spec.outputs.len()], 20.0 * period);
        let (mut sums, mut all) = ([[0.0; 2]; 16], 0.0);
        for i in 0..(2.0 * n) as usize {
            let t = i as f64 / period;
            let x: Vec<f64> = spec.inputs.iter().map(|p| set.iter().find(|s| s.0 == p.id).map_or(0.0, |s| s.1 * if p.signal == "audio" { 2.0 * t.fract() - 1.0 } else { 1.0 })).collect();
            b.eval(&x, &k, &mut y);
            b.commit();
            if i as f64 >= n {
                all += y[0] * y[0] / n;
                for (h, s) in sums.iter_mut().enumerate() {
                    let w = std::f64::consts::TAU * (h + 1) as f64 * t;
                    s[0] += y[0] * w.cos() * 2.0 / n;
                    s[1] += y[0] * w.sin() * 2.0 / n;
                }
            }
        }
        let db: Vec<String> = sums.iter().map(|s| format!("{:.0}", 20.0 * f64::hypot(s[0], s[1]).max(1e-9).log10())).collect();
        println!("{turned} {part:.1}: {:.3} V rms; {}", all.sqrt(), db.join(" "));
    }
}
