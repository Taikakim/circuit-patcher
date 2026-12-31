//! Parity with the SPICE-checked Python model, delay-free loops, live re-patching, no allocation while playing.
use circuit_engine::{Cable, Engine, Instance, Patch};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;
thread_local!(static ALLOCS: Cell<u64> = const { Cell::new(0) });
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        System.dealloc(p, l)
    }
}
#[global_allocator]
static A: Counting = Counting;

fn block(id: &str, kind: &str, knobs: &[(&str, f64)]) -> Instance {
    Instance { id: id.into(), kind: kind.into(), knobs: knobs.iter().map(|(k, v)| (k.to_string(), *v)).collect(), bom: Default::default(), ..Default::default() }
}
fn cable(from: &str, to: &str, amount: f64) -> Cable {
    Cable { from: from.into(), to: to.into(), amount }
}
fn demo() -> Patch {
    serde_json::from_str(include_str!("../patches/growler_feedback.json")).unwrap()
}

#[test]
fn growler_equals_the_python_model() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("polivoks_v3_fixture.json")).unwrap();
    for c in cases.as_array().unwrap() {
        let g = |k: &str| c[k].as_f64().unwrap();
        let mut b = circuit_engine::blocks::create("growler", &Default::default()).unwrap();
        b.prepare(g("sr"));
        b.reset();
        let (knobs, want) = ([g("cv"), g("res"), 1.0, g("rail"), g("limiter"), g("wildness")], c["lp"].as_array().unwrap());
        let (mut out, mut worst, mut peak) = ([0.0; 3], 0.0f64, 0.0f64);
        for i in 0..want.len() * 20 {
            let t = i as f64 / g("sr");
            b.eval(&[g("amp") * (2.0 * std::f64::consts::PI * 220.0 * t).sin(), 0.0], &knobs, &mut out);
            b.commit();
            if i % 20 == 0 {
                worst = worst.max((out[2] - want[i / 20].as_f64().unwrap()).abs());
                peak = peak.max(out[2].abs());
            }
        }
        println!("{}: worst {worst:.2e} V of {peak:.2} V", c["name"]);
        assert!(worst < 1e-6 && peak > 0.01, "{}: {worst} V, peak {peak}", c["name"]);
    }
}

#[test]
fn trial_steps_do_not_change_the_state() {
    for kind in circuit_engine::blocks::kinds() {
        let s = circuit_engine::blocks::spec(kind).unwrap();
        let k: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
        let run = |extra: bool| {
            let mut b = circuit_engine::blocks::create(kind, &Default::default()).unwrap();
            b.prepare(96e3);
            b.in_loop(true);
            b.reset();
            let mut o = vec![0.0; s.outputs.len()];
            for n in 0..500 {
                let x = vec![3.0 * (n as f64 * 0.05).sin(); s.inputs.len()];
                if extra {
                    b.eval(&vec![-2.0; s.inputs.len()], &k, &mut o);
                }
                b.eval(&x, &k, &mut o);
                b.commit();
            }
            assert_eq!(b.failures(), 0, "{kind}");
            o
        };
        for (a, b) in run(false).iter().zip(run(true)) {
            assert!((a - b).abs() < 1e-6, "{kind}: {a} vs {b}");
        }
    }
}

#[test]
fn feedback_loop_is_solved_without_a_delay() {
    let mut e = Engine::build(&demo(), 48e3, 4).unwrap();
    e.set_host(0.0, true, 1.0);
    let mut peak = 0.0f64;
    for _ in 0..24_000 {
        let v = e.process();
        assert!(v.is_finite());
        peak = peak.max(v.abs());
    }
    println!("peak {peak:.2} V, unsettled {}, worst residual {:.1e}", e.unsettled, e.worst_residual);
    assert!(peak > 0.2);
    assert_eq!((e.unsettled, e.block_failures()), (0, 0), "worst residual {}", e.worst_residual);
}

#[test]
fn growler_solver_survives_abuse() {
    // full-scale steps on the input and the cutoff CV, every sample, over its whole knob range
    let mut seed = 1u64;
    let mut rnd = |a: f64, b: f64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    for sr in [48e3, 192e3, 1536e3] {
        for lim in [0.0, 1.0] {
            let mut b = circuit_engine::blocks::create("growler", &Default::default()).unwrap();
            b.prepare(sr);
            b.reset();
            let (mut o, mut k) = ([0.0; 3], [0.0, 0.5, 1.0, 10.5, lim, 0.0]);
            for n in 0..20_000 {
                if n % 100 == 0 {
                    k[..3].copy_from_slice(&[rnd(-6.0, 7.0), rnd(0.0, 1.0), rnd(0.0, 4.0)]);
                    k[5] = rnd(0.0, 1.0);
                }
                b.eval(&[rnd(-10.0, 10.0), rnd(-5.0, 5.0)], &k, &mut o);
                b.commit();
                assert!(o.iter().all(|v| v.is_finite() && v.abs() < 20.0));
            }
            println!("abuse {sr} limiter {lim}: {} failures of 20000", b.failures());
            assert_eq!(b.failures(), 0);
        }
    }
}

#[test]
fn two_oscillators_cross_modulating_settle() {
    let p = Patch {
        blocks: vec![block("a", "vco", &[]), block("b", "vco", &[("semi", 7.0)]), block("out", "out", &[])],
        cables: vec![cable("a.tri", "b.pitch", 0.2), cable("b.tri", "a.pitch", 0.2), cable("a.saw", "out.in", 1.0)],
    };
    let mut e = Engine::build(&p, 48e3, 4).unwrap();
    (0..48_000).for_each(|_| assert!(e.process().is_finite()));
    assert_eq!(e.unsettled, 0, "worst residual {}", e.worst_residual);
}

#[test]
fn repatching_while_playing_keeps_the_sound_and_allocates_nothing() {
    let mut old = Engine::build(&demo(), 48e3, 2).unwrap();
    old.set_host(0.0, true, 1.0);
    let (mut last, mut steepest) = (0.0, 0.0f64);
    for i in 0..12_000 {
        let v = old.process();
        if i > 2000 {
            steepest = steepest.max((v - last as f64).abs());
        }
        last = v;
    }
    let mut p = demo();
    p.blocks.push(block("lfo", "vco", &[("f0", 3.0)]));
    p.cables.push(cable("lfo.tri", "flt.cv", 0.1));
    let mut new = Engine::build(&p, 48e3, 2).unwrap(); // off the audio thread
    let before = ALLOCS.with(|a| a.get());
    new.adopt(&mut old);
    new.set_host(0.0, true, 1.0);
    let first = new.process();
    for _ in 0..2000 {
        new.process();
    }
    assert_eq!(ALLOCS.with(|a| a.get()), before, "the audio path allocated");
    assert!((first - last).abs() <= 1.5 * steepest, "jump {} V, normal slope {steepest}", (first - last).abs());
}

#[test]
fn bad_patches_are_refused_with_a_reason() {
    let base = || vec![block("v", "vco", &[]), block("out", "out", &[])];
    let err = |b: Vec<Instance>, c: Vec<Cable>| Engine::build(&Patch { blocks: b, cables: c }, 48e3, 1).err().unwrap_or_default();
    assert!(err(base(), vec![cable("v.sine", "out.in", 1.0)]).contains("v.sine"));
    assert!(err(base(), vec![cable("v.saw", "v.tri", 1.0)]).contains("v.tri"));
    assert!(err(vec![block("v", "vco", &[])], vec![]).contains("out"));
    assert!(err(vec![block("v", "nonsense", &[]), block("out", "out", &[])], vec![]).contains("nonsense"));
    assert!(err(vec![block("v", "vco", &[("f0", 1e6)]), block("out", "out", &[])], vec![]).contains("f0"));
}

#[test]
fn the_lfo_turns_as_fast_as_it_says() {
    let run = |knobs: &[(&str, f64)], out: &str, gate: &dyn Fn(usize) -> bool| -> Vec<f64> {
        let spec = circuit_engine::blocks::spec("lfo").unwrap();
        let mut b = circuit_engine::blocks::create("lfo", &Default::default()).unwrap();
        let k: Vec<f64> = spec.knobs.iter().map(|k| knobs.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
        let (mut o, at) = (vec![0.0; spec.outputs.len()], spec.outputs.iter().position(|p| p.id == out).unwrap());
        b.prepare(1000.0);
        (0..1000).map(|i| { b.eval(&[0.0, if gate(i) { 5.0 } else { 0.0 }], &k, &mut o); b.eval(&[0.0, if gate(i) { 5.0 } else { 0.0 }], &k, &mut o); b.commit(); o[at] }).collect()
    };
    let ups = |y: &[f64]| y.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    let free = |_: usize| false;
    for out in ["tri", "sine", "saw"] {
        let y = run(&[("rate", 4.0)], out, &free);
        assert_eq!(ups(&y), 4, "{out}");
        let (lo, hi) = y.iter().fold((9.0f64, -9.0f64), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!((lo + 5.0).abs() < 0.05 && (hi - 5.0).abs() < 0.05, "{out}: {lo} to {hi}");
    }
    let long = run(&[("rate", 4.0), ("shape", 0.9)], "square", &free).iter().filter(|v| **v > 0.0).count();
    assert!((895..=905).contains(&long), "{long}");
    assert!(run(&[("depth", 0.0)], "tri", &free).iter().all(|v| *v == 0.0));
    let steps = run(&[("rate", 10.0)], "random", &free);
    assert!((9..=10).contains(&steps.windows(2).filter(|w| w[0] != w[1]).count()) && steps.iter().all(|v| v.abs() <= 5.0));
    // a gate starts it anew, once
    let y = run(&[("rate", 1.0)], "saw", &|i| i >= 600);
    assert!((y[599] - 0.99).abs() < 0.02 && (y[600] + 5.0).abs() < 1e-9 && (y[999] + 1.01).abs() < 0.02, "{} {} {}", y[599], y[600], y[999]);
}
