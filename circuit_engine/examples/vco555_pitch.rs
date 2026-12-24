//! cargo run --release --example vco555_pitch [name=value ...] [REF:value ...] [rate=192000]    pitch of the VCO-555 per volt, evenness of its periods, levels
use circuit_engine::{block::Block, blocks, circuit::Circuit};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let set: Vec<(&str, f64)> = a.iter().filter_map(|a| a.split_once('=').map(|(k, v)| (k, v.parse().unwrap()))).collect();
    let bom = a.iter().filter_map(|a| a.split_once(':').map(|(k, v)| (k.to_string(), v.to_string()))).collect();
    let spec = blocks::spec("vco555").unwrap();
    let get = |n: &str, d: f64| set.iter().find(|s| s.0 == n).map_or(d, |s| s.1);
    let (sr, k) = (get("rate", 192e3), spec.knobs.iter().map(|k| get(&k.id, k.default)).collect::<Vec<f64>>());
    let rows: Vec<_> = std::thread::scope(|s| (-1..=8).map(|volts| { let (spec, k, bom) = (&spec, &k, &bom); s.spawn(move || {
        let mut c = Circuit::build(spec, bom).unwrap();
        c.prepare(sr);
        let (mut o, x) = ([0.0; 4], [volts as f64, 0.0, 0.0, 0.0, 0.0]);
        let n = ((0.05 + (0.7 / 2f64.powi(volts)).max(0.1)) * sr) as usize;
        let (mut lo, mut hi, mut ups, mut was) = ([f64::MAX; 4], [f64::MIN; 4], vec![], 0.0);
        let begun = std::time::Instant::now();
        for i in 0..n {
            c.eval(&x, k, &mut o);
            c.commit();
            if i as f64 > 0.05 * sr {
                for j in 0..4 { lo[j] = lo[j].min(o[j]); hi[j] = hi[j].max(o[j]); }
                if was < 0.0 && o[1] >= 0.0 { ups.push(i as f64 - o[1] / (o[1] - was)); }
                was = o[1];
            }
        }
        let load = begun.elapsed().as_secs_f64() * sr / n as f64 * 100.0;
        let p: Vec<f64> = ups.windows(2).map(|w| w[1] - w[0]).collect();
        let m = p.iter().sum::<f64>() / p.len().max(1) as f64;
        let uneven = (p.iter().map(|q| (q - m).powi(2)).sum::<f64>() / p.len().max(1) as f64).sqrt();
        (sr / m, uneven, lo, hi, c.passes as f64 / n as f64, c.cut, load, c.failures())
    }) }).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    for (i, (hz, uneven, lo, hi, passes, cut, load, bad)) in rows.iter().enumerate() {
        let off = 1200.0 * (hz / rows[2].0 / 2f64.powi(i as i32 - 2)).log2();
        println!("{:3} V: {hz:9.3} Hz {off:+7.2} cents, periods {uneven:.4} samples uneven; ramp {:.2}..{:.2} tri {:.2}..{:.2} sine {:.2}..{:.2} pulse {:.2}..{:.2}; {passes:.2} passes, {cut} cut, {load:.0} %, unsolved {bad}", i as i32 - 1, lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], lo[3], hi[3]);
    }
}
