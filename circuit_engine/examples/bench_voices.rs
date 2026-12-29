//! cargo run --release --example bench_voices [kind] [voices]    cost of 1, 2, 4 and 8 voices of a circuit, per wide-instruction set
//! LIFE=1: parts make noise and drift. SAME_NOTES=1: all voices play the same. SPREAD=0: all voices have the printed part values. DRAFT=1: the Draft model.
use circuit_engine::{block::Block, blocks::{self, stage::Stage}, circuit::{bank::{bank, Level}, Spread}};
use std::time::Instant;

fn main() {
    let kind = std::env::args().nth(1).unwrap_or("acid_bassline".into());
    let spec = blocks::spec(&kind).unwrap();
    let set = |name: &str, or: f64| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (k, apart) = (set("SPREAD", 1.0), 1.0 - set("SAME_NOTES", 0.0));
    let spread = Spread { resistors: 2.0 * k, capacitors: 5.0 * k, transistors: 10.0 * k, noise: set("LIFE", 0.0) > 0.0, drift: 3.0 * set("LIFE", 0.0), ..Spread::default() };
    let sr = 96e3;
    let stage = if set("DRAFT", 0.0) > 0.0 { Stage::Draft } else { Stage::Normal };
    let t = Instant::now();
    let build = |v| { let mut c = blocks::circuit_at(stage, &kind, &Default::default(), "b", v, &spread).unwrap().unwrap().0; c.prepare(sr); c };
    let knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
    let mut one = build(0);
    println!("{kind}: building one voice {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    let x = |v: usize, i: usize| -> Vec<f64> {
        let f = 65.4 * 2f64.powf(apart * v as f64 * 5.0 / 12.0) / sr;
        spec.inputs.iter().map(|p| match p.id.as_str() { "saw" | "in" => 10.0 * (i as f64 * f).fract() - 5.0, "gate" => if i / 6000 % 2 == 0 { 5.0 } else { 0.0 }, _ => 0.0 }).collect()
    };
    let n = 24_000;
    let least = |f: &mut dyn FnMut() -> f64| (0..5).map(|_| f()).fold(f64::MAX, f64::min); // the machine is shared: the best of five
    let mut y = vec![0.0; 8 * spec.outputs.len()];
    let input: Vec<Vec<f64>> = (0..n).map(|i| (0..8).flat_map(|v| x(v, i)).collect()).collect();
    let ni = spec.inputs.len();
    let show = |name: &str, us: f64| println!("{name:>16}: {us:6.2} us per sample, {:4.0} % of a core in Draft at 48 kHz", us * sr / 1e4);
    let us = least(&mut || { let t = Instant::now(); for x in &input { one.eval(&x[..ni], &knobs, &mut y); one.commit(); } t.elapsed().as_secs_f64() / n as f64 * 1e6 });
    show("single", us);
    for w in std::env::args().nth(2).map_or(vec![1, 2, 4, 8], |w| vec![w.parse().unwrap()]) {
        for (level, frozen) in [(Level::Plain, false), (Level::Avx2, false), (Level::Avx512, false), (Level::Avx2, true), (Level::Avx512, true)] {
            let mut b = bank((0..w).map(build).collect());
            b.set_level(level);
            if !frozen {
                b.thaw();
            } else if !b.is_frozen() {
                continue;
            }
            let (before, passes) = (b.handed_over(), b.passes());
            let us = least(&mut || { let t = Instant::now(); for x in &input { b.eval(&x[..w * ni], &knobs, &mut y); b.commit(); } t.elapsed().as_secs_f64() / n as f64 * 1e6 });
            show(&if frozen { format!("{w} {level:?} frozen") } else { format!("{w} {level:?}") }, us);
            println!("{:>18}{} samples handed over, {:.2} passes", "", b.handed_over() - before, (b.passes() - passes) as f64 / 1.2e5);
        }
    }
}
