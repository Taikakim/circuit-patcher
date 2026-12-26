use circuit_engine::{block::Block, blocks, circuit::Circuit};
use std::time::Instant;
fn main() {
    for k in std::env::args().skip(1) {
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now(); let s = blocks::spec(&k).unwrap(); let a = ms(t);
        let t = Instant::now(); let mut c = Circuit::build(&s, &Default::default()).unwrap(); let b = ms(t);
        let t = Instant::now(); c.prepare(192e3); let p = ms(t);
        println!("{k}: spec {a:.1}, build {b:.1}, prepare {p:.1} ms");
    }
}
