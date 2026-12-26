//! cargo run --release --example idle_noise -- <circuit> <seconds> [knob=value ...]    how loud a circuit is with nothing at its inputs
//! Volts rms at the first output, up to 20 kHz: with the noise of its parts and without.
use circuit_engine::{block::Block, blocks, circuit::{bank::bank, Circuit, Spread}};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let spec = blocks::spec(&a[1]).expect("no such circuit");
    let sr = 96e3;
    let n = (a[2].parse::<f64>().unwrap() * sr) as usize;
    let mut k: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
    for s in &a[3..] {
        let (id, v) = s.split_once('=').unwrap();
        k[spec.knobs.iter().position(|k| k.id == id).unwrap_or_else(|| panic!("no knob {id}"))] = v.parse().unwrap();
    }
    for noise in [true, false] {
        let mut c = Circuit::build_voice(&spec, &Default::default(), "b", 0, &Spread { noise, ..Default::default() }).unwrap();
        c.prepare(sr);
        let mut b = bank(vec![c]);
        let (x, mut y) = (vec![0.0; spec.inputs.len()], vec![0.0; spec.outputs.len()]);
        let turn = 1.0 - (-std::f64::consts::TAU * 20e3 / sr).exp();
        let (mut low, mut slow, mut sum) = (0.0, 0.0, 0.0);
        for i in 0..2 * n {
            b.eval(&x, &k, &mut y);
            b.commit();
            low += turn * (y[0] - low);
            slow += 1e-3 * (low - slow); // what is below 15 Hz does not count
            if i >= n { sum += (low - slow).powi(2); }
        }
        let v = (sum / n as f64).sqrt();
        println!("parts {}: {:.2} uV, {:.1} dBV", if noise { "noisy" } else { "quiet" }, 1e6 * v, 20.0 * v.max(1e-12).log10());
    }
}
