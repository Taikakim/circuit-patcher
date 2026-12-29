//! cargo run --release --example voice_cutoff -- [resistors=1] [capacitors=5] [transistors=10] [kind ...]
//! How far apart the voices of a low-pass filter open when parts differ from voice to voice: cents off the printed parts, eight voices, at the point
//! where the response is 18 dB down. Forty quiet sines at once, other knobs as they come, resonance at 0.
use circuit_engine::{block::Block, blocks, circuit::{Circuit, Spread}};
use std::collections::BTreeMap;
const ALL: &[(&str, &str, &str, &str)] = &[ // kind, input, output, resonance
    ("jp8_vcf", "in1", "out", "resonance"), ("sh101_vcf", "in1", "out", "resonance"), ("paired_ladder", "in", "out", "resonance"), ("ladder", "in", "out", "resonance"),
    ("acid_filter", "in", "out", "resonance"), ("growler_parts", "in", "out", "resonance"), ("punchy_filter", "in", "out", "resonance"), ("synthex_vcf", "in", "out", "resonance"),
];
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |n: &str, d: f64| a.iter().find_map(|a| a.strip_prefix(&format!("{n}="))).map_or(d, |v| v.parse().unwrap());
    let spread = Spread { resistors: get("resistors", 1.0), capacitors: get("capacitors", 5.0), transistors: get("transistors", 10.0), ..Spread::default() };
    let asked: Vec<&String> = a.iter().filter(|a| !a.contains('=')).collect();
    let (sr, n) = (96e3, 24_000usize);
    let tones: Vec<f64> = (0..40).map(|i| (40.0 * 2f64.powf(i as f64 * 8.4 / 39.0) / 4.0).round() * 4.0).collect(); // whole turns in n samples
    for (kind, input, output, res) in ALL.iter().filter(|k| asked.is_empty() || asked.iter().any(|a| *a == k.0)) {
        let spec = blocks::spec(kind).unwrap();
        let jack = spec.inputs.iter().position(|p| p.id == *input).unwrap_or(0);
        let out = spec.outputs.iter().position(|p| p.id == *output).unwrap_or(0);
        let k: Vec<f64> = spec.knobs.iter().map(|k| if k.id == *res { k.min } else { k.default }).collect();
        let play = |v: usize, s: &Spread| -> Option<f64> {
            let mut c = Circuit::build_voice(&spec, &BTreeMap::new(), "flt", v, s).unwrap();
            c.prepare(sr);
            let (mut o, mut x) = (vec![0.0; spec.outputs.len()], vec![0.0; spec.inputs.len()]);
            if let Some(amp) = spec.inputs.iter().position(|p| p.id == "amp") { x[amp] = 5.0; }
            let y: Vec<f64> = (0..2 * n).map(|i| {
                x[jack] = tones.iter().enumerate().map(|(t, f)| 0.01 * (std::f64::consts::TAU * (f * i as f64 / sr + 0.618 * (t * t) as f64)).sin()).sum();
                c.eval(&x, &k, &mut o); c.commit(); o[out]
            }).skip(n).collect();
            let db: Vec<f64> = tones.iter().map(|f| {
                let (mut re, mut im) = (0.0, 0.0);
                y.iter().enumerate().for_each(|(i, y)| { let (s, c) = (std::f64::consts::TAU * f * i as f64 / sr).sin_cos(); re += y * c; im += y * s; });
                10.0 * (re * re + im * im).log10()
            }).collect();
            if std::env::var("CURVE").is_ok() { println!("  voice {} failures {}: {}", v + 1, c.failures(), db.iter().step_by(2).map(|d| format!("{d:.0} ")).collect::<String>()); }
            let top = db.iter().copied().fold(f64::MIN, f64::max) - 18.0;
            let i = (1..db.len()).rfind(|i| db[i - 1] >= top && db[*i] < top)?;
            Some(tones[i - 1] * (tones[i] / tones[i - 1]).powf((db[i - 1] - top) / (db[i - 1] - db[i])))
        };
        let Some(plain) = play(0, &Spread::default()) else { println!("{kind}: nothing 18 dB down"); continue };
        let all: Vec<Option<f64>> = std::thread::scope(|s| (0..8).map(|v| { let (play, spread) = (&play, &spread); s.spawn(move || play(v, spread)) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        println!("{kind:15} {plain:7.0} Hz  {}", all.iter().map(|f| f.map_or("       -".into(), |f| format!("{:+8.0}", 1200.0 * (f / plain).log2()))).collect::<String>());
    }
}
