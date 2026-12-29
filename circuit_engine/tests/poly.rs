//! Voices of a whole patch.
use circuit_engine::{circuit::Spread, Cable, Engine, Instance, Patch, Poly};

fn board() -> Patch {
    let b = |id: &str, kind: &str, knobs: &[(&str, f64)]| Instance { id: id.into(), kind: kind.into(), knobs: knobs.iter().map(|(k, v)| (k.to_string(), *v)).collect(), ..Default::default() };
    let c = |a: &str, b: &str| Cable { from: a.into(), to: b.into(), amount: 1.0 };
    Patch {
        blocks: vec![b("k", "host", &[]), b("o", "vco", &[]), b("b", "acid_bassline", &[("cutoff", 0.5), ("resonance", 0.7)]), b("out", "out", &[])],
        cables: vec![c("k.pitch", "o.pitch"), c("k.gate", "b.gate"), c("o.saw", "b.saw"), c("b.out", "out.in")],
    }
}
const WIDE: Spread = Spread { resistors: 5.0, capacitors: 10.0, transistors: 20.0, tuning: 10.0, noise: false, drift: 0.0, seed: 3 };
/// `notes` = (voice, from sample, pitch)
fn play(p: &mut Poly, notes: &[(usize, usize, f64)], n: usize, block: usize) -> Vec<f64> {
    let mut v = vec![0.0; n];
    for (i, out) in v.chunks_mut(block).enumerate() {
        for (voice, from, pitch) in notes {
            let k = p.key(*voice);
            (k.pitch, k.gate, k.velocity) = (*pitch, i * block >= *from && i * block < from + 4096, 0.5);
        }
        p.render(out, None);
    }
    v
}
fn off(a: &[f64], b: &[f64]) -> f64 {
    let (e, p) = a.iter().zip(b).fold((0.0, 0.0), |(e, p), (a, b)| (e + (a - b).powi(2), p + b * b));
    (e / p).sqrt()
}

#[test]
fn one_voice_is_the_plain_engine() {
    let mut e = Engine::build(&board(), 48e3, 2).unwrap();
    let want: Vec<f64> = (0..8192).map(|i| { e.set_host(0.0, i < 4096, 0.5); e.process() }).collect();
    let mut p = Poly::build(&board(), 48e3, 2, 1, &Spread::default()).unwrap();
    let got = play(&mut p, &[(0, 0, 0.0)], 8192, 64);
    println!("off by {:.1e}", off(&got, &want));
    assert!(off(&got, &want) < 1e-4);
}

/// Eight voices on two threads = the eight voices one at a time, whatever the block size.
#[test]
fn voices_add_up_and_do_not_hear_each_other() {
    let notes: Vec<_> = (0..8).map(|v| (v, 1024 * (v % 3), v as f64 * 5.0 / 12.0)).collect();
    let run = |notes: &[(usize, usize, f64)], block| {
        let mut p = Poly::build(&board(), 48e3, 2, 8, &WIDE).unwrap();
        let v = play(&mut p, notes, 8192, block);
        assert_eq!(p.troubles(), 0);
        (v, p.helped())
    };
    let ((all, helped), (short, _)) = (run(&notes, 512), run(&notes, 8));
    println!("the helper took {helped} of 16 stretches; block size changes {:.1e}", off(&short, &all));
    assert!(off(&short, &all) < 1e-9);
    let idle = run(&[], 512).0;
    let mut sum = idle.clone();
    std::thread::scope(|s| {
        let alone: Vec<_> = notes.iter().map(|n| s.spawn(|| run(&[*n], 512).0)).collect();
        for a in alone {
            sum.iter_mut().zip(a.join().unwrap()).zip(&idle).for_each(|((s, a), i)| *s += a - i);
        }
    });
    println!("together against one by one: {:.1e}", off(&all, &sum));
    assert!(off(&all, &sum) < 1e-3);
}

#[test]
fn a_spread_makes_voices_differ_and_none_makes_them_equal() {
    let run = |voice, spread: &Spread| play(&mut Poly::build(&board(), 48e3, 2, 4, spread).unwrap(), &[(voice, 0, 0.0)], 4096, 256);
    assert!(off(&run(0, &Spread::default()), &run(3, &Spread::default())) < 1e-6);
    let d = off(&run(0, &WIDE), &run(3, &WIDE));
    println!("two voices with wide spread differ by {:.0} %", 100.0 * d);
    assert!(d > 0.05);
}

#[test]
fn editing_keeps_voices_sounding() {
    let mut p = Poly::build(&board(), 48e3, 2, 4, &WIDE).unwrap();
    let before = play(&mut p, &[(1, 0, 0.0), (2, 0, 0.3)], 2048, 256);
    let steepest = |v: &[f64]| v.windows(2).fold(0.0f64, |m, w| m.max((w[1] - w[0]).abs()));
    for change in 0..3 {
        let (mut patch, mut spread) = (board(), WIDE);
        match change {
            0 => { patch.blocks[2].knobs.insert("cutoff".into(), 0.55); }
            1 => { patch.blocks[2].bom.insert("C18".into(), "22n".into()); }
            _ => spread.seed = 9,
        }
        let mut new = Poly::build(&patch, 48e3, 2, 4, &spread).unwrap();
        assert!(new.adopt(&mut p));
        let last = play(&mut p, &[(1, 0, 0.0)], 256, 256); // the old one has given its state away and may do anything
        drop(last);
        let mut after = vec![0.0; 256];
        new.render(&mut after, None);
        assert!(after.iter().fold(0.0f64, |m, v| m.max(v.abs())) > 0.01, "change {change}: silent");
        assert!(steepest(&after) < 2.0 * steepest(&before), "change {change}: a click");
        assert_eq!(new.troubles(), 0);
        p = new;
    }
}

/// Sequencers set to carry on are one sequencer for all voices: a key pressed later falls in with the running pattern, and after
/// a pause any voice goes on where the last one stopped.
#[test]
fn sequencers_that_carry_on_stay_together() {
    use circuit_engine::blocks::control::{Keys, Setup, Step};
    let pattern = [true, true, false, true, false, true, false].map(|on| Step { on, ..Step::default() }).to_vec();
    let setup = Setup { keys: Keys::Transpose, restart: false, patterns: vec![pattern], ..Setup::default() };
    let mut patch = board();
    patch.blocks[0] = Instance { id: "k".into(), kind: "control".into(), setup: Some(setup), ..Default::default() };
    patch.blocks[3].knobs.insert("level".into(), 1.0);
    patch.cables = vec![Cable { from: "k.gate".into(), to: "out.in".into(), amount: 1.0 }];
    let mut p = Poly::build(&patch, 48e3, 4, 4, &Spread::default()).unwrap();
    let run = |p: &mut Poly, n: usize| { let mut v = vec![0.0; n]; v.chunks_mut(64).for_each(|b| p.render(b, None)); v };
    let on = |p: &mut Poly, v: usize| { let k = p.key(v); (k.gate, k.velocity) = (true, 0.5) };
    p.set_tempo(120.0); // a step = 6000 samples
    on(&mut p, 0);
    let alone = run(&mut p, 6000 * 7 + 2000);
    p.join(1, 0);
    on(&mut p, 1);
    run(&mut p, 5000);
    let both = run(&mut p, 6000 * 14);
    let top = alone.iter().fold(0.0f64, |m, v| m.max(*v));
    let apart = both.iter().filter(|v| (**v - top).abs() < 0.3 * top).count();
    println!("one voice {top:.2} V; samples with only one of two gates up: {apart} of {}", both.len());
    assert!(both.iter().any(|v| *v > 1.8 * top) && apart < 200);
    // all keys up in step 1 (a gate), then another voice: it goes on with step 2 (a rest)
    p.reset();
    on(&mut p, 0);
    run(&mut p, 6000 + 1500);
    p.key(0).gate = false;
    run(&mut p, 9600);
    p.join(2, 0);
    on(&mut p, 2);
    let rest = run(&mut p, 5500);
    let then = run(&mut p, 6000);
    let high = |v: &[f64]| v.iter().any(|v| *v > 0.5 * top);
    assert!(!high(&rest) && high(&then), "went on at the wrong step");
}

/// The audio input: a wave goes in and comes out of the same patch as it was, only later by the latency; eight voices hear it all.
#[test]
fn what_comes_in_is_heard_by_every_voice() {
    let patch: circuit_engine::patch::Patch = serde_json::from_str(r#"{"blocks":[{"id":"in","type":"input","knobs":{"volts":2.0}},{"id":"out","type":"out","knobs":{"level":1.0}}],"cables":[{"from":"in.out","to":"out.in"}]}"#).unwrap();
    for (os, voices) in [(2, 1), (4, 1), (8, 1), (4, 8)] {
        let mut p = Poly::build(&patch, 48e3, os, voices, &Spread::default()).unwrap();
        let wave = |i: usize| (0.05 * i as f32).sin() + 0.3 * (1.3 * i as f32).sin(); // 382 Hz and 9.9 kHz
        let (mut y, late) = (vec![], p.latency() as usize);
        for b in 0..40 {
            let x: Vec<f32> = (0..100).map(|i| wave(100 * b + i)).collect();
            let mut o = vec![0.0; 100];
            p.hear(&x);
            p.render(&mut o, None);
            y.extend(o);
        }
        let worst = (500..4000).map(|i| (y[i] - 2.0 * voices as f64 * wave(i - late) as f64).abs()).fold(0.0, f64::max) / voices as f64;
        println!("x{os}, {voices} voices: {late} samples late, off by {worst:.1e} V");
        assert!(worst < 0.02, "{worst} V");
        let mut o = [1.0; 1000];
        p.render(&mut o, None); // nobody said what comes in: silence
        assert!(o[200..].iter().all(|v| v.abs() < 1e-9));
    }
}

/// The host may move a knob for one note only: the others stay, and when all are the same again the short way is taken again.
#[test]
fn one_voice_can_have_its_own_settings() {
    let mut patch = board();
    patch.cables[2].amount = 0.6;
    let run = |notes: &[(usize, usize, f64)], set: &dyn Fn(&mut Poly)| {
        let mut p = Poly::build(&patch, 48e3, 2, 8, &Spread::default()).unwrap();
        set(&mut p);
        let v = play(&mut p, notes, 8192, 256);
        assert_eq!(p.troubles(), 0);
        v
    };
    for voice in [1, 6] {
        let notes = [(voice, 0, 0.5)];
        // sound of the note alone: less what eight voices give at rest
        let sound = |set: &dyn Fn(&mut Poly)| { let (a, b) = (run(&notes, set), run(&[], set)); a.iter().zip(&b).map(|(a, b)| a - b).collect::<Vec<f64>>() };
        let plain = sound(&|_| {});
        let all = sound(&|p| { let k = p.knob_index("b", "cutoff").unwrap(); p.set_knob(k, 0.9); p.set_cable(2, 0.2); });
        let own = sound(&|p| { let k = p.knob_index("b", "cutoff").unwrap(); p.set_knob_of(voice, k, 0.9, false); p.set_cable_of(voice, 2, 0.2, false); });
        let other = sound(&|p| { let k = p.knob_index("b", "cutoff").unwrap(); p.set_knob_of(voice - 1, k, 0.9, true); p.set_cable_of(voice - 1, 2, 0.2, true); });
        println!("voice {voice}: like the setting for all {:.1e}, unlike the plain one {:.2}, not touched by its neighbour's {:.1e}", off(&own, &all), off(&own, &plain), off(&other, &plain));
        assert!(off(&own, &all) < 2e-3 && off(&own, &plain) > 0.1 && off(&other, &plain) < 2e-3);
    }
}

/// Copies of a voice stand side by side: all left is the first alone, all right the last, and each plays with its own settings.
#[test]
fn copies_stand_side_by_side() {
    let (one, mut two) = (board(), board());
    two.blocks[2].knobs.insert("cutoff".into(), 0.8);
    let none = Spread::default();
    let run = |p: &mut Poly, block: usize| {
        let (mut l, mut r) = (vec![0.0; 8192], vec![0.0; 8192]);
        for (i, (l, r)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
            let k = p.key(0);
            (k.pitch, k.gate, k.velocity) = (0.5, i * block < 4096, 0.5);
            p.render_both(l, r, None);
        }
        assert_eq!(p.troubles(), 0);
        (l, r)
    };
    let alone = |patch: &Patch| { let (l, r) = run(&mut Poly::build(patch, 48e3, 2, 1, &none).unwrap(), 256); assert_eq!(l, r); l };
    let (a, b) = (alone(&one), alone(&two));
    assert!(off(&b, &a) > 0.1);
    let copies = |patches: &[Patch], width, voices| Poly::build_copies(patches, width, 48e3, 2, voices, &none, Default::default()).unwrap();
    let pair = [one.clone(), two.clone()];
    let mut p = copies(&pair, 1.0, 1);
    assert_eq!((p.voices(), p.copies()), (1, 2));
    let (l, r) = run(&mut p, 256);
    println!("wide: {:.1e} {:.1e}", off(&l, &a), off(&r, &b));
    assert!(off(&l, &a) < 1e-4 && off(&r, &b) < 1e-4);
    // no width: both in the middle, together as loud as one if they are out of step
    let (l, r) = run(&mut copies(&pair, 0.0, 1), 256);
    let mid: Vec<f64> = a.iter().zip(&b).map(|(a, b)| (a + b) / 2f64.sqrt()).collect();
    assert!(off(&l, &mid) < 1e-4 && l == r);
    // eight voices of four copies, on eight threads: the block size changes nothing, and voice 1 is heard as when it is alone
    let four = [one.clone(), two.clone(), one.clone(), two.clone()];
    let mut p = copies(&four, 1.0, 8);
    assert_eq!(p.voices(), 8);
    let (l, r) = run(&mut p, 512);
    println!("helpers took {} stretches", p.helped());
    let (l2, r2) = run(&mut copies(&four, 1.0, 8), 8);
    assert!(off(&l2, &l) < 1e-9 && off(&r2, &r) < 1e-9);
}

/// A burst on both sides. The echoes must come left, right, left...; from both sides at once with nothing crossing; and in the middle, one after the
/// other, without copies.
#[test]
fn echoes_go_from_side_to_side() {
    let patch = |cross: f64, start: f64| {
        let b = |id: &str, kind: &str, knobs: &[(&str, f64)]| Instance { id: id.into(), kind: kind.into(), knobs: knobs.iter().map(|(k, v)| (k.to_string(), *v)).collect(), ..Default::default() };
        let c = |a: &str, b: &str, amount: f64| Cable { from: a.into(), to: b.into(), amount };
        Patch {
            blocks: vec![b("in", "input", &[("volts", 0.3)]), b("pp", "pingpong", &[("repeats", 0.7), ("cross", cross), ("start", start)]), b("e", "echo3205", &[("time", 0.5), ("echo", 0.0), ("mix", 1.0), ("jitter", 0.0)]), b("out", "out", &[])],
            cables: vec![c("in.out", "pp.in", 1.0), c("pp.out", "e.in", 1.0), c("e.out", "pp.back", 1.0), c("e.out", "out.in", 1.0)],
        }
    };
    let none = Spread { resistors: 0.0, capacitors: 0.0, transistors: 0.0, tuning: 0.0, noise: false, drift: 0.0, seed: 1 };
    // loudness of both sides in steps of 10 ms
    let hear = |patches: &[Patch]| {
        let mut p = Poly::build_copies(patches, 1.0, 48e3, 4, 1, &none, Default::default()).unwrap();
        let (mut l, mut r) = ([0.0; 480], [0.0; 480]);
        (0..80).map(|n| {
            let x: Vec<f32> = (0..480).map(|i| if n < 2 { (0.05 * i as f32).sin() * 0.5 } else { 0.0 }).collect();
            p.hear_both(&x, &x);
            p.render_both(&mut l, &mut r, None);
            [&l, &r].map(|c| (c.iter().map(|v| v * v).sum::<f64>() / 480.0).sqrt())
        }).collect::<Vec<_>>()
    };
    let show = |what: &str, v: &[[f64; 2]]| println!("{what}: {}", v.iter().map(|v| format!("{:.0}/{:.0}", v[0] * 1e3, v[1] * 1e3)).collect::<Vec<_>>().join(" "));
    let across = hear(&[patch(1.0, 1.0), patch(1.0, 1.0)]);
    show("across", &across);
    let own = hear(&[patch(0.0, 0.0), patch(0.0, 0.0)]);
    show("own side", &own);
    let one = hear(&[patch(1.0, 1.0)]);
    show("no copies", &one);
    // the first five echoes, 90 ms apart
    for n in 0..5 {
        let at = |v: &[[f64; 2]], c: usize| v[8 + 9 * n..][..4].iter().map(|v| v[c]).fold(0.0, f64::max);
        let near = n % 2;
        assert!(at(&across, near) > 8.0 * at(&across, 1 - near), "echo {n} is not on its side alone");
        assert!((at(&own, 0) / at(&own, 1) - 1.0).abs() < 0.01 && (at(&own, near) / at(&across, near) - 1.0).abs() < 0.05, "echo {n}");
        assert!((at(&one, 0) / at(&own, 0) - 1.0).abs() < 0.05, "echo {n} without copies");
    }
}

/// Eight voices as one group on one thread, or as two on two: the same sound, also when the grouping changes while they play.
#[test]
fn eight_voices_sound_the_same_on_one_thread() {
    use circuit_engine::{engine::Detail, poly::takes_eight};
    let build = |one_thread| Poly::build_at(&board(), 48e3, 2, 8, &WIDE, Detail { one_thread, ..Default::default() }).unwrap();
    let notes: Vec<_> = (0..8).map(|v| (v, 256 * v, v as f64 * 0.4 - 1.0)).collect();
    let (mut two, mut one) = (build(false), build(true));
    let (a, b) = (play(&mut two, &notes, 24_000, 256), play(&mut one, &notes, 24_000, 256));
    println!("{:.1e} apart, helpers took {} and {}", off(&b, &a), two.helped(), one.helped());
    assert!(off(&b, &a) < 1e-4 && two.troubles() + one.troubles() == 0);
    assert!(one.voices() == 8 && one.adopt(&mut two) != takes_eight());
    assert!(!takes_eight() || one.helped() == 0);
}
