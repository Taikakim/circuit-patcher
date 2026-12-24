//! cargo run --release --example vco_pitch [name=value ...] [rate=96000]    pitch of the Digisound-80 against 1 V per octave, in cents, and its levels
use circuit_engine::{block::Block, blocks, circuit::Circuit};
fn main() {
    let set: Vec<(String, f64)> = std::env::args().skip(1).filter_map(|a| a.split_once('=').map(|(k, v)| (k.to_string(), v.parse().unwrap()))).collect();
    let spec = blocks::spec("digisound80").unwrap();
    let sr = set.iter().find(|s| s.0 == "rate").map_or(192e3, |s| s.1);
    let k: Vec<f64> = spec.knobs.iter().map(|k| set.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
    let mut c = Circuit::build(&spec, &Default::default()).unwrap();
    for volts in -1..=8 {
        c.prepare(sr);
        let (mut o, mut x) = ([0.0; 3], [0.0; 8]);
        x[0] = volts as f64;
        let want = 55.0 * 2f64.powi(volts);
        let (skip, n) = ((0.05 * sr) as usize, (0.05 * sr + (sr * 40.0 / want).max(0.1 * sr)) as usize);
        let (mut lo, mut hi, mut ups, mut was) = ([f64::MAX; 3], [f64::MIN; 3], vec![], 0.0);
        let begun = std::time::Instant::now();
        for i in 0..n {
            c.eval(&x, &k, &mut o);
            c.commit();
            if i > skip {
                for j in 0..3 { lo[j] = lo[j].min(o[j]); hi[j] = hi[j].max(o[j]); }
                let v = o[1];
                if was < 0.0 && v >= 0.0 { ups.push(i as f64 - v / (v - was)); }
                was = v;
            }
        }
        let load = begun.elapsed().as_secs_f64() * sr / n as f64 * 100.0;
        let hz = sr * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]);
        println!("{volts:3} V: {hz:9.3} Hz, {:+7.2} cents; saw {:.2}..{:.2} tri {:.2}..{:.2} square {:.2}..{:.2}; {:.2} passes, {load:.0} % of a core, unsolved {}", 1200.0 * (hz / want).log2(), lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], c.passes as f64 / n as f64, c.failures());
    }
}
