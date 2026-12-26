//! cargo run --release --example bench_poly    cost of a whole acid bassline patch per number of voices, in blocks as a host asks for them
use circuit_engine::{circuit::Spread, Cable, Instance, Patch, Poly};
fn main() {
    let b = |id: &str, kind: &str| Instance { id: id.into(), kind: kind.into(), ..Default::default() };
    let c = |a: &str, b: &str| Cable { from: a.into(), to: b.into(), amount: 1.0 };
    let p = Patch { blocks: vec![b("k", "host"), b("o", "vco"), b("b", "acid_bassline"), b("out", "out")],
        cables: vec![c("k.pitch", "o.pitch"), c("k.gate", "b.gate"), c("o.saw", "b.saw"), c("b.out", "out.in")] };
    let spread = Spread { resistors: 1.0, capacitors: 5.0, transistors: 10.0, tuning: 3.0, seed: 1, ..Spread::default() };
    for voices in circuit_engine::poly::COUNTS {
        let t = std::time::Instant::now();
        let mut q = Poly::build(&p, 48e3, 2, voices, &spread).unwrap();
        let built = t.elapsed();
        let (mut o, mut worst, n) = (vec![0.0; 256], 0.0f64, 250);
        let t = std::time::Instant::now();
        for i in 0..n {
            for v in 0..voices {
                let k = q.key(v);
                (k.pitch, k.gate, k.velocity) = (v as f64 * 5.0 / 12.0, (i / 12 + v) % 2 == 0, 0.7);
            }
            let t = std::time::Instant::now();
            q.render(&mut o, None);
            worst = worst.max(t.elapsed().as_secs_f64());
        }
        let real = 256.0 / 48e3;
        println!("{voices} voices: {:3.0} % of the time there is, slowest block {:3.0} %; built in {:.0} ms; helper took {} of {n}; troubles {}", 100.0 * t.elapsed().as_secs_f64() / (n as f64 * real), 100.0 * worst / real, built.as_secs_f64() * 1e3, q.helped(), q.troubles());
    }
}
