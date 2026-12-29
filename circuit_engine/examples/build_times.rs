//! Milliseconds to build circuits: with printed values, then as one voice with tolerances (an oscillator is trimmed as well), the median of 5 voices.
//!   cargo run --release --example build_times jp8_vco jp8_vcf
use circuit_engine::{block::Block, blocks, circuit::{Circuit, Spread}};
use std::time::Instant;
fn main() {
    let loose = Spread { resistors: 1.0, capacitors: 5.0, transistors: 3.0, tuning: 3.0, noise: true, drift: 2.0, seed: 1 };
    for k in std::env::args().skip(1) {
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now(); let s = blocks::spec(&k).unwrap(); let a = ms(t);
        let t = Instant::now(); let mut c = Circuit::build(&s, &Default::default()).unwrap(); let b = ms(t);
        let t = Instant::now(); c.prepare(192e3); let p = ms(t);
        let mut all: Vec<f64> = (1..6).map(|v| { let t = Instant::now(); Circuit::build_voice(&s, &Default::default(), "x", v, &loose).unwrap(); ms(t) }).collect();
        all.sort_by(f64::total_cmp);
        println!("{k}: spec {a:.1}, build {b:.1}, prepare {p:.1}, a voice {:.1} ms", all[2]);
    }
}
