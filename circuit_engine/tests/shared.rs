//! The shared-current filter: equal to the Python sketch the listening clips came from, and still doing what it was built for.
use std::f64::consts::PI;

const KIND: &str = "shared_vcf";

fn block(sr: f64) -> Box<dyn circuit_engine::block::Block> {
    let mut b = circuit_engine::blocks::create(KIND, &Default::default()).unwrap();
    b.prepare(sr);
    b.reset();
    b
}

#[test]
fn equals_the_python_sketch() {
    let f: serde_json::Value = serde_json::from_str(include_str!("shared_fixture.json")).unwrap();
    let sr = f["sr"].as_f64().unwrap();
    for c in f["cases"].as_array().unwrap() {
        let list = |k: &str| c[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        let (knobs, lp, share, mut b) = (list("knobs"), list("lp"), list("share"), block(sr));
        let (mut o, mut worst, mut peak, mut other) = ([0.0; 4], 0.0f64, 0.0f64, 0.0f64);
        for i in 0..lp.len() * 60 {
            let t = i as f64 / sr;
            let x = 4.0 * (2.0 * PI * 110.0 * t).sin() + 2.0 * (2.0 * PI * 330.0 * t).sin();
            b.eval(&[x, 8.0 * t, 0.0], &knobs, &mut o);
            b.commit();
            if i % 60 == 0 {
                worst = worst.max((o[0] - lp[i / 60]).abs());
                other = other.max((o[3] / 5.0 - share[i / 60]).abs());
                peak = peak.max(o[0].abs());
            }
        }
        println!("{}: worst {worst:.1e} V of {peak:.1} V, share {other:.1e}", c["name"]);
        // the block starts 0.1 mV away from rest, the sketch exactly at rest
        assert!(worst < 1e-2 && peak > 1.0, "{}", c["name"]);
    }
}

/// How badly the low-pass repeats after 1 and after 2 periods of a 60 Hz saw (0 = exactly), and its mean without the saw's own (0).
fn repeats(sr: f64, knobs: &[f64]) -> (f64, f64) {
    let (mut b, mut o, n) = (block(sr), [0.0; 4], (sr / 60.0) as usize);
    let y: Vec<f64> = (0..n * 100).map(|i| {
        let p = (i % n) as f64 / n as f64;
        b.eval(&[5.0 * (2.0 * p - 1.0), 0.0, 0.0], knobs, &mut o);
        b.commit();
        o[0]
    }).collect();
    let y = &y[n * 60..];
    let power = y.iter().map(|v| v * v).sum::<f64>() / y.len() as f64;
    let off = |m: usize| y.iter().zip(&y[m..]).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / (y.len() - m) as f64 / (2.0 * power);
    (off(n), off(2 * n))
}

#[test]
fn growls_an_octave_below_the_note_at_every_quality() {
    for sr in [96e3, 192e3, 384e3] {
        let set = |greed: f64, memory: f64, energy: f64| [400.0, 0.73, greed, memory, energy, 0.0, 0.02, 1.0, 0.0];
        let growl = repeats(sr, &set(1.0, 0.003, 0.0));
        let duck = repeats(sr, &set(3.0, 0.01, 0.0));
        let given_back = repeats(sr, &set(1.0, 0.003, 1.0));
        println!("{sr}: growl {growl:?} duck {duck:?} given back {given_back:?}");
        assert!(growl.0 > 0.1 && growl.1 < 0.1 * growl.0, "growl at {sr}: {growl:?}");
        assert!(duck.0 < 0.002 && given_back.0 < 0.002, "{sr}: {duck:?} {given_back:?}");
    }
}

#[test]
fn every_corner_of_the_knobs_stays_finite() {
    let s = circuit_engine::blocks::spec(KIND).unwrap();
    let mut peak = 0.0f64;
    for corner in 0..1usize << s.knobs.len() {
        let k: Vec<f64> = s.knobs.iter().enumerate().map(|(i, k)| if corner >> i & 1 == 1 { k.max } else { k.min }).collect();
        for sr in [96e3, 384e3] {
            let (mut b, mut o) = (block(sr), [0.0; 4]);
            for i in 0..4000 {
                let x = if i / 300 % 2 == 0 { 40.0 } else { -40.0 };
                b.eval(&[x, 8.0 * (i as f64 * 0.01).sin(), 3.0 * (i as f64 * 0.37).sin()], &k, &mut o);
                b.commit();
                o.iter().for_each(|v| assert!(v.is_finite(), "{k:?}"));
                peak = peak.max(o[0].abs());
            }
        }
    }
    println!("highest low-pass voltage {peak:.0} V");
    assert!(peak < 5000.0); // 40 V in, driven five times, resonance up and magic energy
}

#[test]
fn keeps_the_bass_when_the_resonance_goes_up() {
    let level = |res: f64| {
        let (mut b, mut o) = (block(192e3), [0.0; 4]);
        for _ in 0..96000 {
            b.eval(&[1.0, 0.0, 0.0], &[1000.0, res, 3.0, 0.01, 0.0, 0.0, 0.0, 1.0, 0.0], &mut o);
            b.commit();
        }
        o[0]
    };
    for r in [0.0, 0.4, 0.75] {
        assert!((level(r) - 1.0).abs() < 1e-3, "{r}: {}", level(r));
    }
}
