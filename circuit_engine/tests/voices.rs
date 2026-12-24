//! Several voices solved side by side against each voice solved on its own: `Circuit` is what the bank has to reproduce.
use circuit_engine::{
    block::Block,
    blocks,
    circuit::{bank::{bank, Level}, Circuit, Spread},
};

const SR: f64 = 192e3;
const WIDE: Spread = Spread { resistors: 5.0, capacitors: 10.0, transistors: 20.0, tuning: 0.0, seed: 7 };

fn voice(kind: &str, v: usize) -> Circuit {
    let mut c = Circuit::build_voice(&blocks::spec(kind).unwrap(), &Default::default(), "b", v, &WIDE).unwrap();
    c.prepare(SR);
    c
}
/// Something to play for every input, different in every voice.
fn signal(port: &str, voice: usize, i: usize) -> f64 {
    let t = i as f64 / SR;
    let f = 65.4 * 2f64.powf(voice as f64 * 5.0 / 12.0);
    match port {
        "saw" | "in" => 10.0 * (t * f).fract() - 5.0,
        "gate" => if (i / 9000 + voice) % 3 != 0 && i > 500 { 5.0 } else { 0.0 },
        "voct" => voice as f64 * 0.7 + if i / 9000 % 2 == 1 { 1.0 } else { 0.0 },
        "hard_sync" | "pos_sync" | "neg_sync" | "soft_sync" => if (t * f * 0.37).fract() < 0.5 && i / 12_000 % 3 == port.len() % 3 { 5.0 } else { 0.0 },
        "acc" => ((i / 27000 + voice) % 2) as f64,
        _ => 0.3 * (t * 3.0 * (voice + 1) as f64).sin(),
    }
}

#[test]
fn a_bank_equals_its_voices_one_by_one() {
    std::thread::scope(|s| {
        for (kind, n, level) in [("tb303", 8, Level::Avx512), ("tb303", 4, Level::Avx2), ("tb303", 2, Level::Plain), ("tb303", 1, Level::Avx512), ("flt303", 8, Level::Avx512), ("polivoks_parts", 8, Level::Avx512), ("polivoks_parts", 4, Level::Plain), ("arp4072", 8, Level::Avx512), ("arp4072", 4, Level::Avx2), ("arp4072", 1, Level::Plain), ("digisound80", 8, Level::Avx512), ("digisound80", 4, Level::Avx2), ("digisound80", 1, Level::Plain)] {
            s.spawn(move || {
                let spec = blocks::spec(kind).unwrap();
                let (ni, no) = (spec.inputs.len(), spec.outputs.len());
                let mut single: Vec<Circuit> = (0..n).map(|v| voice(kind, v)).collect();
                let mut all = bank((0..n).map(|v| voice(kind, v)).collect());
                all.set_level(level);
                let mut knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
                let (mut x, mut y, mut one) = (vec![0.0; n * ni], vec![0.0; n * no], vec![0.0; no]);
                let (mut worst, mut loud) = (0.0f64, 0.0f64);
                for i in 0..50_000 {
                    if i > 30_000 && i < 31_000 {
                        knobs[0] += 0.2 * (spec.knobs[0].max - spec.knobs[0].min) / 1000.0; // a knob on the move
                    }
                    for v in 0..n {
                        for (p, port) in spec.inputs.iter().enumerate() {
                            x[v * ni + p] = signal(&port.id, v, i);
                        }
                    }
                    all.eval(&x, &knobs, &mut y);
                    all.commit();
                    for (v, c) in single.iter_mut().enumerate() {
                        c.eval(&x[v * ni..][..ni], &knobs, &mut one);
                        c.commit();
                        for (a, b) in one.iter().zip(&y[v * no..]) {
                            worst = worst.max((a - b).abs());
                            loud = loud.max(a.abs());
                        }
                    }
                }
                println!("{kind} x{n} {level:?}: off by {worst:.1e} V of {loud:.1}, handed over {} of {}", all.handed_over(), n * 50_000);
                assert!(worst < 1e-3 * loud.max(1.0) && loud > 0.1, "{kind} x{n}: {worst} V apart");
                assert_eq!(all.failures(), 0);
            });
        }
    });
}

#[test]
fn a_spread_moves_parts_within_its_limits_and_stays_the_same() {
    let draws: Vec<f64> = (0..8).flat_map(|v| (0..500).map(move |p| WIDE.draw(v, "b", &format!("R{p}")))).collect();
    let mean = draws.iter().sum::<f64>() / draws.len() as f64;
    let width = (draws.iter().map(|d| d * d).sum::<f64>() / draws.len() as f64).sqrt();
    assert!(draws.iter().all(|d| d.abs() <= 1.0) && mean.abs() < 0.03 && (width - 0.408).abs() < 0.03, "{mean} {width}");
    assert_eq!(WIDE.draw(3, "b", "R1"), WIDE.draw(3, "b", "R1"));
    let other = Spread { seed: 8, ..WIDE };
    assert!(WIDE.draw(3, "b", "R1") != other.draw(3, "b", "R1") && WIDE.draw(3, "b", "R1") != WIDE.draw(4, "b", "R1"));
}

/// The ARP filter whistling far above hearing with its output amplifier hitting the stops used to cost 25 passes a sample, many of them
/// in vain, and the host dropped the sound.
#[test]
fn a_loud_high_whistle_stays_solvable() {
    let spec = blocks::spec("arp4072").unwrap();
    for (cut, res, most) in [(0.7, 1.0, 7.0), (0.9, 0.95, 10.0), (1.0, 1.0, 16.0)] {
        let mut c = Circuit::build(&spec, &Default::default()).unwrap();
        c.prepare(96e3);
        let mut b = bank(vec![c]);
        let k: Vec<f64> = spec.knobs.iter().map(|k| match k.id.as_str() { "cutoff" => cut, "resonance" => res, "level" => 0.7, _ => k.default }).collect();
        let (n, mut y) = (5000, [0.0]);
        for i in 0..n {
            let t = i as f64 / 96e3;
            b.eval(&[10.0 * (t * 130.8).fract() - 5.0, 0.0, 0.5, 2.5 * (-t / 0.05).exp(), 0.0], &k, &mut y);
            b.commit();
        }
        let passes = b.passes() as f64 / n as f64;
        assert_eq!(b.failures(), 0);
        assert!(passes < most, "cutoff {cut}, resonance {res}: {passes:.1} passes a sample");
        assert!(b.handed_over() < n / 30, "cutoff {cut}, resonance {res}: {} samples had to be cut up", b.handed_over());
    }
}
