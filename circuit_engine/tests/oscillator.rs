//! The Chip-80 oscillator with its AS3340 against the chip's data sheet and against itself.
use circuit_engine::{block::Block, blocks, circuit::Circuit};

const JACKS: [&str; 8] = ["voct", "cv1", "fm", "pwm_in", "hard_sync", "pos_sync", "neg_sync", "soft_sync"];

/// `secs` of the three waves [saw, triangle, square] after 0.3 s, with `x(jack, seconds)` in the jacks
fn play(sr: f64, secs: f64, knobs: &[(&str, f64)], x: impl Fn(&str, f64) -> f64) -> Vec<[f64; 3]> {
    let s = blocks::spec("chip_vco").unwrap();
    assert_eq!(s.inputs.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), JACKS);
    let k: Vec<f64> = s.knobs.iter().map(|k| knobs.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
    let mut c = Circuit::build(&s, &Default::default()).unwrap();
    c.prepare(sr);
    let skip = (0.3 * sr) as usize; // C12 and C14 need 50 ms to centre the waves; until then the zero crossings drift
    let out = (0..skip + (secs * sr) as usize)
        .map(|i| {
            let mut o = [0.0; 3];
            c.eval(&JACKS.map(|j| x(j, i as f64 / sr)), &k, &mut o);
            c.commit();
            o
        })
        .skip(skip)
        .collect();
    assert_eq!(c.failures(), 0);
    out
}

/// times (in samples) at which a wave comes up through 0 V
fn ups(y: &[[f64; 3]], wave: usize) -> Vec<f64> {
    y.windows(2).enumerate().filter(|(_, w)| w[0][wave] < 0.0 && w[1][wave] >= 0.0).map(|(i, w)| i as f64 - w[0][wave] / (w[1][wave] - w[0][wave])).collect()
}

fn hz(y: &[[f64; 3]], sr: f64) -> f64 {
    let u = ups(y, 1);
    sr * (u.len() - 1) as f64 / (u[u.len() - 1] - u[0])
}

fn note(volts: f64) -> impl Fn(&str, f64) -> f64 {
    move |jack, _| if jack == "voct" { volts } else { 0.0 }
}

#[test]
fn the_trimmed_oscillator_keeps_one_octave_per_volt_at_every_quality() {
    std::thread::scope(|s| {
        for sr in [96e3, 192e3, 384e3] {
            s.spawn(move || {
                for volts in 0..=7 {
                    let want = 55.0 * 2f64.powi(volts);
                    let cents = 1200.0 * (hz(&play(sr, 0.25, &[], note(volts as f64)), sr) / want).log2();
                    assert!(cents.abs() < 0.3, "{want} Hz at {sr}: {cents:+.2} cents");
                }
            });
        }
    });
}

#[test]
fn the_waves_have_the_levels_of_the_data_sheet() {
    let y = play(192e3, 0.1, &[], note(2.0));
    let range = |w: usize| y.iter().fold((f64::MAX, f64::MIN), |r, y| (r.0.min(y[w]), r.1.max(y[w])));
    // sawtooth 0 to 2/3 of the 12 V supply, triangle half of that and doubled by U2D; both centred by their capacitors
    for w in [0, 1] {
        let (lo, hi) = range(w);
        assert!((hi - lo - 8.0).abs() < 0.1 && (hi + lo).abs() < 0.2, "wave {w}: {lo:.2} to {hi:.2} V");
    }
    let (lo, hi) = range(2);
    assert!((hi - lo - 9.8).abs() < 0.2 && (hi + lo).abs() < 0.4, "square: {lo:.2} to {hi:.2} V");
}

#[test]
fn the_width_knob_and_its_jack_move_the_pulse() {
    let low = |knob: f64, volts: f64| {
        let y = play(192e3, 0.1, &[("pulse_width", knob)], move |j, _| match j { "voct" => 2.0, "pwm_in" => volts, _ => 0.0 });
        y.iter().filter(|y| y[2] < 0.0).count() as f64 / y.len() as f64
    };
    let w = [low(0.1, 0.0), low(0.4, 0.0), low(0.7, 0.0)];
    assert!(w[0] < 0.25 && (0.4..0.5).contains(&w[1]) && w[2] > 0.65, "{w:?}");
    // 8 V at the mixer is the whole way: 2 V more is a quarter of the period more
    assert!((low(0.4, 2.0) - w[1] - 0.25).abs() < 0.02, "{}", low(0.4, 2.0) - w[1]);
}

#[test]
fn sync_locks_the_pitch_to_the_other_oscillator() {
    let sr = 192e3;
    let master = 110.0;
    let run = |jack: &'static str| play(sr, 0.4, &[], move |j, t| if j == "voct" { 2.6 } else if j == jack && (t * master).fract() < 0.5 { 5.0 } else if j == jack { -5.0 } else { 0.0 });
    // how much the wave differs from itself one period of the master later
    let repeats = |y: &[[f64; 3]]| {
        let lag = 3.0 * sr / master; // three of its periods, or the free oscillator would fit by chance at two
        let (n, f) = (lag as usize, lag.fract());
        let (mut e, mut p) = (0.0, 0.0);
        for i in 0..y.len() - n - 1 {
            e += (y[i][1] - y[i + n][1] * (1.0 - f) - y[i + n + 1][1] * f).powi(2);
            p += y[i][1].powi(2);
        }
        (e / p).sqrt()
    };
    let free = repeats(&run("none"));
    let synced: Vec<f64> = ["hard_sync", "pos_sync", "neg_sync", "soft_sync"].iter().map(|j| repeats(&run(j))).collect();
    println!("free {free:.3}, hard, pos, neg, soft {synced:.3?}");
    assert!(free > 0.3, "{free}");
    assert!(synced.iter().all(|s| *s < free / 3.0), "free {free:.3}, hard, pos, neg, soft {synced:.3?}");
}

#[test]
fn linear_fm_moves_the_pitch_by_the_same_hertz_both_ways() {
    let sr = 192e3;
    let y = play(sr, 0.5, &[], |j, t| match j { "voct" => 2.0, "fm" => 5.0 * (2.0 * std::f64::consts::PI * 8.0 * t).sin(), _ => 0.0 });
    let f: Vec<f64> = ups(&y, 1).windows(2).map(|u| sr / (u[1] - u[0])).collect();
    let (lo, hi) = f.iter().fold((f64::MAX, f64::MIN), |r, f| (r.0.min(*f), r.1.max(*f)));
    // 5 V over 1 M on top of the chip's own 10 uA: half as much again
    assert!((hi - 330.0).abs() < 8.0 && (lo - 110.0).abs() < 8.0, "{lo:.0} to {hi:.0} Hz");
}

#[test]
fn starting_over_gives_the_same_sound() {
    let s = blocks::spec("chip_vco").unwrap();
    let k: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
    let mut c = Circuit::build(&s, &Default::default()).unwrap();
    let mut run = || {
        c.prepare(192e3);
        (0..20_000).map(|_| { let mut o = [0.0; 3]; c.eval(&[2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &k, &mut o); c.commit(); o }).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

/// Oscillators made of parts that run freely: name, which wave is the triangle, the capacitor that sets the pitch.
const FREE: &[(&str, usize, &str)] = &[("prism", 0, "C1"), ("vco555", 1, "C4")];

#[test]
fn every_voice_is_tuned_like_a_real_unit() {
    use circuit_engine::circuit::Spread;
    std::thread::scope(|t| for &(kind, tri, part) in [("chip_vco", 1, "C7"), ("arp2600_vco", 2, "C1")].iter().chain(FREE) { t.spawn(move || {
        let s = blocks::spec(kind).unwrap();
        let k: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
        let spread = Spread { resistors: 1.0, capacitors: 5.0, transistors: 10.0, tuning: 3.0, seed: 1, ..Spread::default() };
        // with a part of one's own in it too: the voices have to agree with each other, also where that puts them out of tune
        for bom in [vec![], vec![(part.to_string(), "1.5n".to_string())]] {
            let bom: std::collections::BTreeMap<_, _> = bom.into_iter().collect();
            let begun = std::time::Instant::now();
            let mut voices: Vec<Circuit> = (0..8).map(|v| Circuit::build_voice(&s, &bom, "osc", v, &spread).unwrap()).collect();
            println!("8 voices of {kind} built in {:.0} ms", begun.elapsed().as_secs_f64() * 1e3);
            let mut plain = Circuit::build(&s, &bom).unwrap();
            let sr = 96e3;
            let pitch = |c: &mut Circuit, volts: f64| {
                c.prepare(sr);
                let mut x = vec![0.0; s.inputs.len()];
                x[0] = volts;
                let y: Vec<[f64; 3]> = (0..(0.5 * sr) as usize).map(|_| { let mut o = vec![0.0; s.outputs.len()]; c.eval(&x, &k, &mut o); c.commit(); [0.0, o[tri], 0.0] }).skip((0.3 * sr) as usize).collect();
                1200.0 * hz(&y, sr).log2()
            };
            for volts in [1.0, 4.0, 6.0] {
                let want = pitch(&mut plain, volts);
                let off: Vec<f64> = voices.iter_mut().map(|c| pitch(c, volts) - want).collect();
                println!("{kind} {volts} V: {off:+.1?} cents");
                assert!(off.iter().all(|o| o.abs() < 2.0), "{kind} {volts} V: {off:+.1?} cents");
            }
        }
    }); });
}

/// A comparator or timer has two states and falls from one into the other; a solver that misses the fall stands still for ever.
#[test]
fn a_free_oscillator_never_stops() {
    use circuit_engine::circuit::Spread;
    std::thread::scope(|t| for &(kind, tri, _) in FREE { for j in 0..8u32 {
        t.spawn(move || {
            let s = blocks::spec(kind).unwrap();
            let mut seed = j as u64 * 7919 + 13;
            let mut rnd = |a: f64, b: f64| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); a + (b - a) * (seed >> 33) as f64 / (1u64 << 31) as f64 };
            for unit in 0..12 {
                let mut c = Circuit::build_voice(&s, &Default::default(), "b", unit, &Spread { resistors: 1.0 + (j % 2) as f64 * 4.0, capacitors: 5.0, transistors: 10.0, tuning: 3.0, seed: j, ..Spread::default() }).unwrap();
                let sr = [96e3, 192e3, 384e3][unit % 3];
                c.prepare(sr);
                // the first knob is the pitch
                let k: Vec<f64> = s.knobs.iter().enumerate().map(|(i, k)| if i > 0 && rnd(0.0, 1.0) < 0.3 { rnd(0.0, 1.0) } else { k.default }).collect();
                let jacks: Vec<(f64, f64)> = s.inputs.iter().map(|_| ([0.0, 5.0][(rnd(0.0, 1.0) < 0.4) as usize], rnd(0.5, 2000.0))).collect();
                let volts = rnd(-1.0, 7.0);
                let (mut o, mut turns, mut was, mut up) = (vec![0.0; s.outputs.len()], 0, 0.0, false);
                for i in 0..(0.1 * sr) as usize {
                    let t = i as f64 / sr;
                    let x: Vec<f64> = s.inputs.iter().zip(&jacks).map(|(p, (a, f))| match p.id.as_str() { "voct" => volts, "sync" => if (t * f).fract() < 0.5 { *a } else { 0.0 }, _ => a * (6.28 * f * t).sin() }).collect();
                    c.eval(&x, &k, &mut o);
                    c.commit();
                    // not where it crosses zero: fast sync keeps it near the bottom
                    if (o[tri] - was).abs() > 1e-6 && (o[tri] > was) != up {
                        (turns, up) = (turns + 1, !up);
                    }
                    was = o[tri];
                }
                assert!(c.failures() == 0 && turns >= 3, "{kind}: {turns} turns, {} unsolved: seed {j} unit {unit} at {sr}, {volts} V, {jacks:?}, {k:?}", c.failures());
            }
        });
    } });
}

/// The triangle turns where R1 and R2 say, not at the nearest sample. High up it is flat, since the comparator needs 1.4 us to turn.
#[test]
fn the_prism_keeps_its_pitch_and_height_at_every_quality() {
    let s = blocks::spec("prism").unwrap();
    let k: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
    let run = |sr: f64, volts: f64| {
        let mut c = Circuit::build(&s, &Default::default()).unwrap();
        c.prepare(sr);
        let y: Vec<[f64; 3]> = (0..(0.4 * sr) as usize).map(|_| { let mut o = [0.0; 3]; c.eval(&[volts, 0.0], &k, &mut o); c.commit(); [0.0, o[0], o[1]] }).skip((0.1 * sr) as usize).collect();
        assert_eq!(c.failures(), 0);
        let u = ups(&y, 1);
        let uneven = u.windows(2).map(|w| ((w[1] - w[0]) * hz(&y, sr) / sr - 1.0).abs()).fold(0.0, f64::max);
        (hz(&y, sr), y.iter().fold((9.0f64, -9.0f64), |r, y| (r.0.min(y[1]), r.1.max(y[1]))), uneven)
    };
    std::thread::scope(|t| for sr in [96e3, 192e3, 384e3] { let run = &run; t.spawn(move || {
        for (volts, flat) in [(0.0, 0.2), (1.0, 0.1), (2.0, 0.4), (3.0, 1.8), (5.0, 13.8), (7.0, 65.3)] {
            let (f, (lo, hi), uneven) = run(sr, volts);
            let cents = 1200.0 * (f / 55.0 / 2f64.powf(volts)).log2();
            assert!((cents + flat).abs() < 0.4 && uneven < 1e-3, "{volts} V at {sr}: {cents:+.2} cents, uneven {uneven:.1e}");
            assert!(volts > 3.0 || (lo + 4.99).abs() < 0.03 && (hi - 4.54).abs() < 0.03, "{lo:.3} to {hi:.3} V");
        }
    }); });
}

/// Sync resets the timer, which then has to fall all the way to 4 V before it rises again. The end of the reset looks like the end of a state.
#[test]
fn the_555_rises_only_from_the_bottom() {
    let s = blocks::spec("vco555").unwrap();
    let k: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
    let rises: usize = std::thread::scope(|t| (0..18usize).map(|j| { let (s, k) = (&s, &k); t.spawn(move || {
        let sr = [96e3, 192e3, 384e3][j % 3];
        let mut c = Circuit::build(s, &Default::default()).unwrap();
        c.prepare(sr);
        let mut rises = 0;
        for run in 0..12 {
            c.reset();
            let (volts, sync) = (0.4 * (j / 3) as f64 + 0.1 * run as f64 + 0.03, 71.3 * 1.37f64.powi(run));
            let (mut o, mut was, mut step) = ([0.0; 4], 0.0, 0.0);
            for i in 0..(0.05 * sr) as usize {
                c.eval(&[volts, 0.0, 0.0, if (i as f64 / sr * sync).fract() < 0.5 { 5.0 } else { 0.0 }, 0.0], k, &mut o);
                c.commit();
                let d = o[1] - was;
                if i > 200 && step < -1e-4 && d > 1e-4 {
                    rises += 1; // the bottom is at -4 V, and at most a sample's way off
                    assert!(was < -3.85 || o[1] - d.max(-step) < -3.9, "{volts:.2} V, sync {sync:.0} Hz at {sr}: rises from {was:.3} V");
                }
                (was, step) = (o[1], d);
            }
        }
        assert_eq!(c.failures(), 0);
        rises
    }) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).sum());
    assert!(rises > 3000, "{rises}");
}
