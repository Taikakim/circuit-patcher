//! cargo run --release --example sweep -- <circuit> [settings]    what a circuit costs all over its knobs: run this first on a new parts list
//! Tries knob settings, many of them corners, with a saw at every audio input, 50 gates a second and slow waves at the others. 1 to 4 passes a sample is normal;
//! above about 10, or with samples in slices, the sound drops out in a host.
use circuit_engine::{block::Block, blocks, circuit::{bank::bank, Circuit}};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let spec = blocks::spec(&a[1]).expect("no such circuit");
    let n: usize = a.get(2).map_or(400, |n| n.parse().unwrap());
    let sr = 96e3; // Draft, where a sample is longest
    let mut rows: Vec<(f64, f64, u64, f64, String)> = std::thread::scope(|s| {
        let spec = &spec;
        let work: Vec<_> = (0..6).map(|w| s.spawn(move || (w..n).step_by(6).map(|i| {
            let mut seed = i as u64 + 1;
            let mut rnd = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
            (0..4).for_each(|_| { rnd(); });
            let k: Vec<f64> = spec.knobs.iter().map(|k| match rnd() { x if x < 0.2 => k.min, x if x < 0.4 => k.max, x if x < 0.5 => k.default, _ => k.from_unit(rnd()) }).collect();
            let hot = if i % 4 == 0 { 2.0 } else { 1.0 };
            let mut c = Circuit::build(spec, &Default::default()).unwrap();
            c.prepare(sr);
            let mut b = bank(vec![c]);
            let (mut y, m, mut top) = (vec![0.0; spec.outputs.len()], 4000, 0.0f64);
            for i in 0..m {
                let t = i as f64 / sr;
                let x: Vec<f64> = spec.inputs.iter().enumerate().map(|(p, port)| if port.signal == "audio" { hot * (10.0 * (t * 130.8 * (1.0 + 0.5 * p as f64)).fract() - 5.0) } else if port.signal == "gate" { if (t * 50.0).fract() < 0.5 { 5.0 } else { 0.0 } } else { 2.5 * (t * 40.0 * (1.0 + p as f64)).sin() }).collect();
                b.eval(&x, &k, &mut y);
                b.commit();
                top = y.iter().fold(top, |t, y| if y.is_finite() { t.max(y.abs()) } else { f64::INFINITY });
            }
            let knobs = spec.knobs.iter().zip(&k).map(|(s, k)| format!("{} {k:.2}", s.id)).collect::<Vec<_>>().join(", ");
            (b.passes() as f64 / m as f64, b.handed_over() as f64 / m as f64 * 100.0, b.failures(), top, format!("{knobs}{}", if hot > 1.0 { ", input 10 V" } else { "" }))
        }).collect::<Vec<_>>())).collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{}: {} settings, median {:.1} passes, {} settings above 10, {} with samples in slices, {} unsolved samples, highest output {:.1} V", a[1], rows.len(), rows[rows.len() / 2].0,
        rows.iter().filter(|r| r.0 > 10.0).count(), rows.iter().filter(|r| r.1 > 0.1).count(), rows.iter().map(|r| r.2).sum::<u64>(), rows.iter().fold(0.0f64, |m, r| m.max(r.3)));
    for r in rows.iter().take(6) {
        println!("  {:5.1} passes, {:4.1} % in slices, {} unsolved, up to {:.1} V: {}", r.0, r.1, r.2, r.3, r.4);
    }
}
