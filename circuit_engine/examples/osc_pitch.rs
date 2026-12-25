//! cargo run --release --example osc_pitch -- <circuit> [name=value ...] [REF:value ...] [rate=192000] [from=-1] [wave=0]
//! Pitch of an oscillator made of parts, for every volt at its first input: cents off an octave per volt (0 at 1 V), how even its periods are, levels, load.
use circuit_engine::{block::Block, blocks, circuit::Circuit};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let set: Vec<(&str, f64)> = a.iter().filter_map(|a| a.split_once('=').map(|(k, v)| (k, v.parse().unwrap()))).collect();
    let bom = a.iter().filter_map(|a| a.split_once(':').map(|(k, v)| (k.to_string(), v.to_string()))).collect();
    let spec = blocks::spec(&a[0]).expect("which circuit?");
    let get = |n: &str, d: f64| set.iter().find(|s| s.0 == n).map_or(d, |s| s.1);
    let (sr, k) = (get("rate", 192e3), spec.knobs.iter().map(|k| get(&k.id, k.default)).collect::<Vec<f64>>());
    let (from, wave, outs) = (get("from", -1.0) as i32, get("wave", 0.0) as usize, spec.outputs.len());
    let rows: Vec<_> = std::thread::scope(|s| (from..=from + 9).map(|volts| { let (spec, k, bom) = (&spec, &k, &bom); s.spawn(move || {
        let mut c = Circuit::build(spec, bom).unwrap();
        c.prepare(sr);
        let (mut o, mut x) = (vec![0.0; outs], vec![0.0; spec.inputs.len()]);
        x[0] = volts as f64;
        let n = ((0.05 + (0.7 / 2f64.powi(volts)).max(0.1)) * sr) as usize;
        let (mut lo, mut hi, mut ups, mut was) = (vec![f64::MAX; outs], vec![f64::MIN; outs], vec![], 0.0);
        let begun = std::time::Instant::now();
        for i in 0..n {
            c.eval(&x, k, &mut o);
            c.commit();
            if i as f64 > 0.05 * sr {
                for j in 0..outs { lo[j] = lo[j].min(o[j]); hi[j] = hi[j].max(o[j]); }
                if was < 0.0 && o[wave] >= 0.0 { ups.push(i as f64 - o[wave] / (o[wave] - was)); }
                was = o[wave];
            }
        }
        let load = begun.elapsed().as_secs_f64() * sr / n as f64 * 100.0;
        let p: Vec<f64> = ups.windows(2).map(|w| w[1] - w[0]).collect();
        let m = p.iter().sum::<f64>() / p.len().max(1) as f64;
        let uneven = (p.iter().map(|q| (q - m).powi(2)).sum::<f64>() / p.len().max(1) as f64).sqrt();
        (sr / m, uneven, lo, hi, c.passes as f64 / n as f64, load, c.failures())
    }) }).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let one = rows[(1 - from) as usize].0;
    for (i, (hz, uneven, lo, hi, passes, load, bad)) in rows.iter().enumerate() {
        let volts = from + i as i32;
        let levels: String = spec.outputs.iter().enumerate().map(|(j, o)| format!(" {} {:.2}..{:.2}", o.id, lo[j], hi[j])).collect();
        println!("{volts:3} V: {hz:9.3} Hz {:+7.2} cents, periods {uneven:.4} samples uneven;{levels}; {passes:.2} passes, {load:.0} %, unsolved {bad}", 1200.0 * (hz / one / 2f64.powi(volts - 1)).log2());
    }
}
