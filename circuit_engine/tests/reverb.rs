//! The reverb written in Faust: what the engine asks of a block, and that it sounds the same at every rate it runs at.
use circuit_engine::block::Block;
use circuit_engine::{blocks, Engine, Patch};

/// The block at `rate`, its knobs at their defaults but for `turned`.
fn reverb(rate: f64, turned: &[(&str, f64)]) -> (Box<dyn Block>, Vec<f64>) {
    let spec = blocks::spec("faust_reverb").unwrap();
    let mut b = blocks::create("faust_reverb", &Default::default()).unwrap();
    b.prepare(rate);
    (b, spec.knobs.iter().map(|k| turned.iter().find(|t| t.0 == k.id).map_or(k.default, |t| t.1)).collect())
}

fn play(b: &mut Box<dyn Block>, k: &[f64], x: f64) -> f64 {
    let mut o = [0.0];
    b.eval(&[x], k, &mut o);
    b.commit();
    o[0]
}

/// vco -> reverb -> out, with a cable of strength `back` around the reverb.
fn patch(back: f64) -> Patch {
    let around = if back == 0.0 { String::new() } else { format!(r#",{{"from":"r.out","to":"r.in","amount":{back}}}"#) };
    serde_json::from_str(&format!(
        r#"{{"blocks":[{{"id":"k","type":"host"}},{{"id":"o","type":"vco"}},{{"id":"r","type":"faust_reverb"}},{{"id":"out","type":"out"}}],
           "cables":[{{"from":"k.pitch","to":"o.pitch"}},{{"from":"o.saw","to":"r.in"}},{{"from":"r.out","to":"out.in"}}{around}]}}"#
    ))
    .unwrap()
}

/// Nobody has told the block that it is in a loop: `Engine::adopt` does not either.
#[test]
fn asking_several_times_is_asking_once() {
    let run = |times: usize| -> Vec<f64> {
        let (mut b, k) = reverb(192e3, &[]);
        let mut o = [0.0];
        (0..20_000)
            .map(|n| {
                for wrong in (0..times).rev() {
                    b.eval(&[(n as f64 * 0.05).sin() + wrong as f64], &k, &mut o);
                }
                b.commit();
                o[0]
            })
            .collect()
    };
    assert_eq!(run(1), run(3));
}

#[test]
fn a_loop_closed_while_playing_settles() {
    let mut old = Engine::build(&patch(0.0), 48e3, 4).unwrap();
    old.set_host(1.0, true, 1.0);
    (0..24_000).for_each(|_| { old.process(); });
    let mut new = Engine::build(&patch(0.2), 48e3, 4).unwrap();
    assert!(new.adopt(&mut old));
    new.set_host(1.0, true, 1.0);
    for _ in 0..24_000 {
        let v = new.process();
        assert!(v.is_finite() && v.abs() < 12.5, "{v} V");
    }
    assert_eq!(new.unsettled, 0, "worst residual {}", new.worst_residual);
}

/// More gain than loss: loud, but no louder than the supply.
#[test]
fn a_runaway_loop_stays_within_the_supply() {
    let mut e = Engine::build(&patch(3.0), 48e3, 4).unwrap();
    e.set_host(1.0, true, 1.0);
    let top = (0..48_000).map(|_| e.process()).fold(0.0f64, |m, v| if v.is_finite() { m.max(v.abs()) } else { f64::INFINITY });
    assert!((5.0..13.0).contains(&top), "{top} V");
    assert_eq!(e.unsettled, 0, "worst residual {}", e.worst_residual);
}

/// Any voltage at the jack and any knob setting, from one sample to the next.
#[test]
fn nothing_breaks_it() {
    let knobs = &blocks::spec("faust_reverb").unwrap().knobs;
    let (mut b, _) = reverb(384e3, &[]);
    let mut seed = 1u64;
    let mut any = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for n in 0..300_000 {
        let volts = if n % 1000 < 10 { 1e3 } else { 15.0 };
        let k: Vec<f64> = knobs.iter().map(|k| if any() < 0.5 { k.min } else { k.max }).collect();
        let v = play(&mut b, &k, volts * (2.0 * any() - 1.0));
        assert!(v.abs() <= 12.0, "{v} V");
    }
}

/// Loudness of a click after the reverb, in bands an octave wide around `centres`, in dB. The same number at every rate.
fn bands(turned: &[(&str, f64)], rate: f64, centres: &[f64]) -> Vec<f64> {
    let (mut b, k) = reverb(rate, turned);
    let y: Vec<f64> = (0..(0.3 * rate) as usize)
        .map(|n| {
            let t = n as f64 / rate / 5e-5; // 50 microseconds long, the same shape at every rate
            play(&mut b, &k, if t < 1.0 { 0.5 - 0.5 * (std::f64::consts::TAU * t).cos() } else { 0.0 })
        })
        .collect();
    let power = |f: f64| -> f64 {
        let w = std::f64::consts::TAU * f / rate;
        let (re, im) = y.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, y)| (re + y * (w * n as f64).cos(), im + y * (w * n as f64).sin()));
        (re * re + im * im) / (rate * rate)
    };
    centres.iter().map(|f| 10.0 * (0..24).map(|i| power(f * (i as f64 / 24.0 - 0.5).exp2())).sum::<f64>().log10()).collect()
}

/// Draft, Normal and HQ at 48 kHz. Faust's libraries stop at 192 kHz unless told otherwise (`faust/make.sh`).
#[test]
fn draft_normal_and_hq_sound_the_same() {
    let centres = [500.0, 2000.0, 8000.0];
    for damp in [0.0, 0.9] {
        let turned = [("mix", 1.0), ("damp", damp)];
        let normal = bands(&turned, 192e3, &centres);
        for rate in [96e3, 384e3] {
            let other = bands(&turned, rate, &centres);
            assert!(normal.iter().zip(&other).all(|(a, b)| (a - b).abs() < 1.0), "damp {damp} at {rate}: {other:.1?} dB instead of {normal:.1?}");
        }
    }
}

/// When the echoes of a click come back, which the loudness above would not tell.
#[test]
fn the_room_has_the_same_size_at_every_rate() {
    let echoes = |rate: f64| -> Vec<f64> {
        let (mut b, k) = reverb(rate, &[("mix", 1.0), ("damp", 0.0)]);
        (0..(0.06 * rate) as usize).filter(|n| play(&mut b, &k, if *n == 0 { 10.0 } else { 0.0 }).abs() > 1e-6).map(|n| 1e3 * n as f64 / rate).collect()
    };
    let normal = echoes(192e3);
    assert!((normal[0] - 25.3).abs() < 0.05, "first echo after {} ms", normal[0]);
    for rate in [96e3, 384e3] {
        for e in echoes(rate) {
            assert!(normal.iter().any(|n| (n - e).abs() < 0.08), "at {rate} an echo after {e} ms, not there at 192 kHz");
        }
    }
}
