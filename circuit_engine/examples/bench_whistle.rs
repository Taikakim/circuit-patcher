//! cargo run --release --example bench_whistle [folder for the raw output]    what the ARP filter costs where it whistles: the hard corner
use circuit_engine::{block::Block, blocks, circuit::{bank::bank, Circuit}};

fn main() {
    let keep = std::env::args().nth(1);
    let spec = blocks::spec("arp4072").unwrap();
    for (sr, cut, res) in [(96e3, 0.5, 0.4), (96e3, 0.5, 1.0), (96e3, 0.7, 1.0), (96e3, 0.9, 0.95), (96e3, 1.0, 1.0), (192e3, 0.7, 1.0), (192e3, 0.9, 1.0), (192e3, 1.0, 0.95)] {
        let mut c = Circuit::build(&spec, &Default::default()).unwrap();
        c.prepare(sr);
        let mut b = bank(vec![c]);
        let k: Vec<f64> = spec.knobs.iter().map(|k| match k.id.as_str() { "cutoff" => cut, "resonance" => res, "level" => 0.7, _ => k.default }).collect();
        let n = (0.1 * sr) as usize;
        let mut y = vec![0.0; n];
        let mut worst = 0.0f64;
        let start = std::time::Instant::now();
        for (part, y) in y.chunks_mut(512).enumerate() {
            let begun = std::time::Instant::now();
            let size = y.len();
            for (i, y) in y.iter_mut().enumerate() {
                let t = (part * 512 + i) as f64 / sr;
                b.eval(&[10.0 * (t * 130.8).fract() - 5.0, 0.0, 0.5, 2.5 * (-t / 0.05).exp(), 0.0], &k, std::slice::from_mut(y));
                b.commit();
            }
            worst = worst.max(begun.elapsed().as_secs_f64() * sr / size as f64);
        }
        println!("inside rate {sr:6}, cutoff {cut}, resonance {res:4}: {:4.0} % of a core, worst block {:4.0} %; {:.1} passes, {} samples in slices, {} unsolved",
            start.elapsed().as_secs_f64() * sr / n as f64 * 100.0, worst * 100.0, b.passes() as f64 / n as f64, b.handed_over(), b.failures());
        if let Some(d) = &keep {
            std::fs::write(format!("{d}/{sr}_{cut}_{res}.bin"), y.iter().flat_map(|y| y.to_le_bytes()).collect::<Vec<_>>()).unwrap();
        }
    }
}
