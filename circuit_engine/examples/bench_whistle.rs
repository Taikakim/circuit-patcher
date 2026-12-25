//! cargo run --release --example bench_whistle -- [paired_ladder, gritty_multi, ...] [REF:value ...]    what a filter costs where it whistles: the hard corner
use circuit_engine::{block::Block, blocks, circuit::{bank::bank, Circuit}};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let spec = blocks::spec(args.first().map_or("paired_ladder", |a| a)).unwrap();
    let bom: std::collections::BTreeMap<_, _> = args.iter().skip(1).map(|a| a.split_once(':').expect("REF:value")).map(|(a, b)| (a.to_string(), b.to_string())).collect();
    for (sr, cut, res) in [(96e3, 0.5, 0.4), (96e3, 0.5, 1.0), (96e3, 0.7, 1.0), (96e3, 0.9, 0.95), (96e3, 1.0, 1.0), (192e3, 0.7, 1.0), (192e3, 0.9, 1.0), (192e3, 1.0, 0.95)] {
        let mut c = Circuit::build(&spec, &bom).unwrap();
        c.prepare(sr);
        let mut b = bank(vec![c]);
        let k: Vec<f64> = spec.knobs.iter().map(|k| match k.id.as_str() { "cutoff" => cut, "resonance" => res, "level" => 0.7, _ => k.default }).collect();
        let n = (0.1 * sr) as usize / 512 * 512;
        let mut y = vec![0.0; spec.outputs.len()];
        let mut worst = 0.0f64;
        let start = std::time::Instant::now();
        for part in 0..n / 512 {
            let (begun, size) = (std::time::Instant::now(), 512);
            for i in 0..size {
                let t = (part * 512 + i) as f64 / sr;
                let x: Vec<f64> = spec.inputs.iter().map(|p| match p.id.as_str() { "in" | "in1" => 10.0 * (t * 130.8).fract() - 5.0, "voct" => 0.5, "cv1" => 2.5 * (-t / 0.05).exp(), _ => 0.0 }).collect();
                b.eval(&x, &k, &mut y);
                b.commit();
            }
            worst = worst.max(begun.elapsed().as_secs_f64() * sr / size as f64);
        }
        println!("inside rate {sr:6}, cutoff {cut}, resonance {res:4}: {:4.0} % of a core, worst block {:4.0} %; {:.1} passes, {} samples in slices, {} unsolved",
            start.elapsed().as_secs_f64() * sr / n as f64 * 100.0, worst * 100.0, b.passes() as f64 / n as f64, b.handed_over(), b.failures());
    }
}
