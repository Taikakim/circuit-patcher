//! Several voices solved side by side against each voice solved on its own: `Circuit` is what the bank has to reproduce.
use circuit_engine::{
    block::Block,
    blocks,
    circuit::{bank::{bank, Level}, Circuit, Spread},
};

const SR: f64 = 192e3;
const WIDE: Spread = Spread { resistors: 5.0, capacitors: 10.0, transistors: 20.0, tuning: 0.0, noise: false, drift: 0.0, seed: 7 };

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
        "saw" | "in" | "in1" => 10.0 * (t * f).fract() - 5.0,
        "gate" | "trig" => if (i / 9000 + voice) % 3 != 0 && i > 500 { 5.0 } else { 0.0 },
        "voct" => voice as f64 * 0.7 + if i / 9000 % 2 == 1 { 1.0 } else { 0.0 },
        "hard_sync" | "pos_sync" | "neg_sync" | "soft_sync" => if (t * f * 0.37).fract() < 0.5 && i / 12_000 % 3 == port.len() % 3 { 5.0 } else { 0.0 },
        "acc" => ((i / 27000 + voice) % 2) as f64,
        "amp" | "env" => 2.5 + 2.5 * (t * 2.0 * (voice + 1) as f64).sin(),
        _ => 0.3 * (t * 3.0 * (voice + 1) as f64).sin(),
    }
}

/// The Bass++ drum's shell oscillates freely and turns round at the nearest sample. By a hair two solvers pick neighbouring ones, and then
/// they are out of step though both are right. Sample by sample only the rest of the drum can be compared; the shell has its own test.
fn quiet_shell(kind: &str, spec: &circuit_engine::block::BlockSpec, knobs: &mut [f64]) {
    if kind == "basspp" {
        knobs[spec.knobs.iter().position(|k| k.id == "shell").unwrap()] = 0.0;
    }
}

#[test]
fn the_drum_shell_sounds_the_same_from_every_solver() {
    let spec = blocks::spec("basspp").unwrap();
    let knobs: Vec<f64> = spec.knobs.iter().map(|k| match k.id.as_str() { "impact" => 0.0, "decay" => 0.6, "pitch" => 0.2, _ => k.default }).collect();
    let run = |play: &mut dyn FnMut(&[f64], &mut [f64])| {
        let y: Vec<f64> = (0..60_000).map(|i| { let mut y = [0.0]; play(&[if i > 5000 { 5.0 } else { 0.0 }, 0.0], &mut y); y[0] }).collect();
        let y = &y[10_000..];
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        (y.windows(2).filter(|w| w[0] < mean && w[1] >= mean).count() as i64, (y.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt())
    };
    let mut c = voice("basspp", 0);
    let (cycles, volts) = run(&mut |x, y| { c.eval(x, &knobs, y); c.commit(); });
    assert!(cycles > 100 && volts > 0.1, "{cycles} {volts}");
    for general in [false, true] {
        let mut b = bank(vec![voice("basspp", 0)]);
        if general {
            b.thaw();
        }
        let (n, v) = run(&mut |x, y| { b.eval(x, &knobs, y); b.commit(); });
        println!("shell: {cycles} cycles, {volts:.4} V; bank, general {general}: {n}, {v:.4} V");
        assert!((n - cycles).abs() <= 1 && (v / volts - 1.0).abs() < 0.01);
    }
}

/// A free oscillator's first turn after switching on may land a tenth of a sample apart, and from then on a square's edge falls into one sample or
/// the next. So the notes are compared, not the samples. Name, which wave is the triangle, and which one a level is taken of.
const FREE: &[(&str, usize, usize)] = &[("prism", 0, 2), ("vco555", 1, 2), ("jp8_vco", 0, 1), ("jp4_vco", 0, 0), ("tube_vco", 0, 0), ("sh101_vco", 0, 1), ("arp2600_vco", 2, 3), ("sh101_lfo", 1, 2)];

#[test]
fn a_free_oscillator_plays_the_same_note_from_every_solver() {
    for &(kind, tri, sine) in FREE {
        let spec = blocks::spec(kind).unwrap();
        let (ni, no) = (spec.inputs.len(), spec.outputs.len());
        let slow = kind == "sh101_lfo"; // no pitch jack, and its first jack stops it: all voices at the original's highest speed instead
        let knobs: Vec<f64> = spec.knobs.iter().map(|k| if slow && k.id == "rate" { k.max } else { k.default }).collect();
        let period = |y: &[f64]| {
            let up: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).map(|i| i as f64 - y[i] / (y[i] - y[i - 1])).collect();
            (up[up.len() - 1] - up[0]) / (up.len() - 1) as f64
        };
        let input = |v: usize| (0..ni).map(move |i| if i == 0 && !slow { v as f64 * 0.7 } else { 0.0 });
        let alone: Vec<(f64, f64)> = std::thread::scope(|s| (0..8).map(|v| { let (knobs, period) = (&knobs, &period); s.spawn(move || {
            let mut c = voice(kind, v);
            let (mut o, x) = (vec![0.0; no], input(v).collect::<Vec<_>>());
            let y: Vec<Vec<f64>> = (0..40_000).map(|_| { c.eval(&x, knobs, &mut o); c.commit(); o.clone() }).skip(5000).collect();
            assert_eq!(c.failures(), 0);
            (period(&y.iter().map(|y| y[tri]).collect::<Vec<_>>()), y.iter().map(|y| y[sine] * y[sine]).sum::<f64>() / y.len() as f64)
        }) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        std::thread::scope(|s| {
            for (n, level, frozen) in [(8, Level::Avx512, false), (4, Level::Avx2, false), (1, Level::Plain, false), (1, Level::Avx512, true), (2, Level::Avx512, true), (4, Level::Avx512, true), (4, Level::Avx2, true), (8, Level::Avx512, true)] {
                let (knobs, period, alone) = (&knobs, &period, &alone);
                s.spawn(move || {
                    let mut all = bank((0..n).map(|v| voice(kind, v)).collect());
                    all.set_level(level);
                    if !frozen {
                        all.thaw();
                    }
                    assert_eq!(all.is_frozen(), frozen && Level::best() >= if n == 8 { Level::Avx512 } else { Level::Avx2 });
                    let x: Vec<f64> = (0..n).flat_map(input).collect();
                    let mut o = vec![0.0; no * n];
                    let y: Vec<Vec<f64>> = (0..40_000).map(|_| { all.eval(&x, knobs, &mut o); all.commit(); o.clone() }).skip(5000).collect();
                    assert_eq!(all.failures(), 0);
                    for v in 0..n {
                        let cents = 1200.0 * (period(&y.iter().map(|y| y[no * v + tri]).collect::<Vec<_>>()) / alone[v].0).log2();
                        let loud = y.iter().map(|y| y[no * v + sine].powi(2)).sum::<f64>() / y.len() as f64 / alone[v].1;
                        println!("{kind} x{n} {level:?} frozen {frozen} voice {v}: {cents:+.3} cents, sine {loud:.4} times as strong");
                        // the slow one's edge snaps to whole samples: up to 0.9 of one per turn between two runs, at any stopping limit (0.3 mV to 0.1 uV) and
                        // before the solver change of 2026-12-28 too. One sample in its 4700 is 0.37 cents, or 0.02 % in speed.
                        let most = if slow { 1200.0 * (1.0 + 1.0 / alone[v].0).log2() } else { 0.2 };
                        assert!(cents.abs() < most && (loud - 1.0).abs() < 0.01, "{kind} voice {v} of {n}: {cents:+.3} cents, {loud}");
                    }
                });
            }
        });
    }
}

#[test]
fn a_bank_equals_its_voices_one_by_one() {
    std::thread::scope(|s| {
        // the general solver, then the same with the wiring as code
        for (kind, n, level, frozen) in [("acid_bassline", 8, Level::Avx512, false), ("acid_bassline", 4, Level::Avx2, false), ("acid_bassline", 2, Level::Plain, false), ("acid_bassline", 1, Level::Avx512, false), ("acid_filter", 8, Level::Avx512, false), ("growler_parts", 8, Level::Avx512, false), ("growler_parts", 4, Level::Plain, false), ("paired_ladder", 8, Level::Avx512, false), ("paired_ladder", 4, Level::Avx2, false), ("paired_ladder", 1, Level::Plain, false), ("chip_vco", 8, Level::Avx512, false), ("chip_vco", 4, Level::Avx2, false), ("chip_vco", 1, Level::Plain, false),
            ("acid_bassline", 1, Level::Avx512, true), ("acid_bassline", 2, Level::Avx512, true), ("acid_bassline", 4, Level::Avx512, true), ("acid_bassline", 4, Level::Avx2, true), ("acid_bassline", 8, Level::Avx512, true), ("acid_filter", 1, Level::Avx512, true), ("acid_filter", 2, Level::Avx512, true), ("acid_filter", 4, Level::Avx512, true), ("acid_filter", 4, Level::Avx2, true), ("acid_filter", 8, Level::Avx512, true), ("growler_parts", 1, Level::Avx512, true), ("growler_parts", 2, Level::Avx512, true), ("growler_parts", 4, Level::Avx512, true), ("growler_parts", 4, Level::Avx2, true), ("growler_parts", 8, Level::Avx512, true), ("paired_ladder", 1, Level::Avx512, true), ("paired_ladder", 2, Level::Avx512, true), ("paired_ladder", 4, Level::Avx512, true), ("paired_ladder", 4, Level::Avx2, true), ("paired_ladder", 8, Level::Avx512, true), ("chip_vco", 1, Level::Avx512, true), ("chip_vco", 2, Level::Avx512, true), ("chip_vco", 4, Level::Avx512, true), ("chip_vco", 4, Level::Avx2, true), ("chip_vco", 8, Level::Avx512, true),
            ("ladder", 8, Level::Avx512, false), ("ladder", 4, Level::Avx2, false), ("ladder", 1, Level::Plain, false), ("ladder", 1, Level::Avx512, true), ("ladder", 2, Level::Avx512, true), ("ladder", 4, Level::Avx512, true), ("ladder", 4, Level::Avx2, true), ("ladder", 8, Level::Avx512, true),
            ("brass_filter", 8, Level::Avx512, false), ("brass_filter", 4, Level::Avx2, false), ("brass_filter", 1, Level::Plain, false), ("brass_filter", 1, Level::Avx512, true), ("brass_filter", 2, Level::Avx512, true), ("brass_filter", 4, Level::Avx512, true), ("brass_filter", 4, Level::Avx2, true), ("brass_filter", 8, Level::Avx512, true),
            ("vactrol_vcf", 8, Level::Avx512, false), ("vactrol_vcf", 4, Level::Avx2, false), ("vactrol_vcf", 1, Level::Plain, false), ("vactrol_vcf", 1, Level::Avx512, true), ("vactrol_vcf", 2, Level::Avx512, true), ("vactrol_vcf", 4, Level::Avx512, true), ("vactrol_vcf", 4, Level::Avx2, true), ("vactrol_vcf", 8, Level::Avx512, true),
            ("tapedeck", 8, Level::Avx512, false), ("tapedeck", 4, Level::Avx2, false), ("tapedeck", 1, Level::Plain, false), ("tapedeck", 1, Level::Avx512, true), ("tapedeck", 2, Level::Avx512, true), ("tapedeck", 4, Level::Avx512, true), ("tapedeck", 4, Level::Avx2, true), ("tapedeck", 8, Level::Avx512, true),
            ("tapeloop", 8, Level::Avx512, false), ("tapeloop", 4, Level::Avx2, false), ("tapeloop", 1, Level::Plain, false), ("tapeloop", 1, Level::Avx512, true), ("tapeloop", 2, Level::Avx512, true), ("tapeloop", 4, Level::Avx512, true), ("tapeloop", 4, Level::Avx2, true), ("tapeloop", 8, Level::Avx512, true),
            ("diode_chain", 8, Level::Avx512, false), ("diode_chain", 4, Level::Avx2, false), ("diode_chain", 1, Level::Plain, false), ("diode_chain", 1, Level::Avx512, true), ("diode_chain", 2, Level::Avx512, true), ("diode_chain", 4, Level::Avx512, true), ("diode_chain", 4, Level::Avx2, true), ("diode_chain", 8, Level::Avx512, true),
            ("wavefolder", 8, Level::Avx512, false), ("west_folder", 8, Level::Avx512, false), ("west_folder", 4, Level::Avx2, false), ("west_folder", 1, Level::Plain, false), ("echo3005", 8, Level::Avx512, false), ("echo3005", 4, Level::Avx2, false), ("echo3005", 1, Level::Plain, false), ("echo3205", 8, Level::Avx512, false), ("echo3205", 4, Level::Avx2, false), ("echo3205", 1, Level::Plain, false), ("rackdelay", 8, Level::Avx512, false), ("rackdelay", 4, Level::Avx2, false), ("rackdelay", 1, Level::Plain, false), ("buzzy_filter", 8, Level::Avx512, false), ("buzzy_filter", 4, Level::Avx2, false), ("buzzy_filter", 1, Level::Plain, false), ("resonators", 8, Level::Avx512, false), ("resonators", 4, Level::Avx2, false), ("resonators", 1, Level::Plain, false), ("lowpass_gate", 8, Level::Avx512, false), ("lowpass_gate", 4, Level::Avx2, false), ("lowpass_gate", 1, Level::Plain, false), ("gritty_twin", 8, Level::Avx512, false), ("gritty_twin", 4, Level::Avx2, false), ("gritty_twin", 1, Level::Plain, false), ("ringmod", 8, Level::Avx512, false), ("ringmod", 4, Level::Avx2, false), ("ringmod", 1, Level::Plain, false), ("wavefolder", 4, Level::Avx2, false), ("wavefolder", 1, Level::Plain, false), ("wavefolder", 1, Level::Avx512, true), ("wavefolder", 2, Level::Avx512, true), ("wavefolder", 4, Level::Avx512, true), ("wavefolder", 4, Level::Avx2, true), ("wavefolder", 8, Level::Avx512, true),
            ("monotropa", 8, Level::Avx512, false), ("monotropa", 4, Level::Avx2, false), ("monotropa", 1, Level::Plain, false), ("monotropa", 1, Level::Avx512, true), ("monotropa", 2, Level::Avx512, true), ("monotropa", 4, Level::Avx512, true), ("monotropa", 4, Level::Avx2, true), ("monotropa", 8, Level::Avx512, true),
            ("gritty_multi", 8, Level::Avx512, false), ("gritty_multi", 4, Level::Avx2, false), ("gritty_multi", 1, Level::Plain, false), ("gritty_multi", 1, Level::Avx512, true), ("gritty_multi", 2, Level::Avx512, true), ("gritty_multi", 4, Level::Avx512, true), ("gritty_multi", 4, Level::Avx2, true), ("gritty_multi", 8, Level::Avx512, true),
            ("basspp", 8, Level::Avx512, false), ("basspp", 4, Level::Avx2, false), ("basspp", 1, Level::Plain, false), ("basspp", 1, Level::Avx512, true), ("basspp", 2, Level::Avx512, true), ("basspp", 4, Level::Avx512, true), ("basspp", 4, Level::Avx2, true), ("basspp", 8, Level::Avx512, true),
            ("trisine", 8, Level::Avx512, false), ("trisine", 4, Level::Avx2, false), ("trisine", 1, Level::Plain, false), ("trisine", 1, Level::Avx512, true), ("trisine", 2, Level::Avx512, true), ("trisine", 4, Level::Avx512, true), ("trisine", 4, Level::Avx2, true), ("trisine", 8, Level::Avx512, true),
            ("metalizer", 8, Level::Avx512, false), ("metalizer", 4, Level::Avx2, false), ("metalizer", 1, Level::Plain, false), ("metalizer", 1, Level::Avx512, true), ("metalizer", 2, Level::Avx512, true), ("metalizer", 4, Level::Avx512, true), ("metalizer", 4, Level::Avx2, true), ("metalizer", 8, Level::Avx512, true),
            ("punchy_filter", 8, Level::Avx512, false), ("punchy_filter", 4, Level::Avx2, false), ("punchy_filter", 1, Level::Plain, false), ("punchy_filter", 1, Level::Avx512, true), ("punchy_filter", 2, Level::Avx512, true), ("punchy_filter", 4, Level::Avx512, true), ("punchy_filter", 4, Level::Avx2, true), ("punchy_filter", 8, Level::Avx512, true),
            ("chip_vcf", 8, Level::Avx512, false), ("chip_vcf", 4, Level::Avx2, false), ("chip_vcf", 1, Level::Plain, false), ("chip_vcf", 1, Level::Avx512, true), ("chip_vcf", 2, Level::Avx512, true), ("chip_vcf", 4, Level::Avx512, true), ("chip_vcf", 4, Level::Avx2, true), ("chip_vcf", 8, Level::Avx512, true),
            ("synthex_vcf", 8, Level::Avx512, false), ("synthex_vcf", 4, Level::Avx2, false), ("synthex_vcf", 1, Level::Plain, false), ("synthex_vcf", 1, Level::Avx512, true), ("synthex_vcf", 2, Level::Avx512, true), ("synthex_vcf", 4, Level::Avx512, true), ("synthex_vcf", 4, Level::Avx2, true), ("synthex_vcf", 8, Level::Avx512, true),
            ("growler_euro", 8, Level::Avx512, false), ("growler_euro", 4, Level::Avx2, false), ("growler_euro", 1, Level::Plain, false), ("growler_euro", 1, Level::Avx512, true), ("growler_euro", 2, Level::Avx512, true), ("growler_euro", 4, Level::Avx512, true), ("growler_euro", 4, Level::Avx2, true), ("growler_euro", 8, Level::Avx512, true),
            ("precision_adsr", 8, Level::Avx512, false), ("precision_adsr", 4, Level::Avx2, false), ("precision_adsr", 1, Level::Plain, false), ("precision_adsr", 1, Level::Avx512, true), ("precision_adsr", 2, Level::Avx512, true), ("precision_adsr", 4, Level::Avx512, true), ("precision_adsr", 4, Level::Avx2, true), ("precision_adsr", 8, Level::Avx512, true),
            ("arp2600_env", 8, Level::Avx512, false), ("arp2600_env", 4, Level::Avx2, false), ("arp2600_env", 1, Level::Plain, false), ("arp2600_env", 1, Level::Avx512, true), ("arp2600_env", 2, Level::Avx512, true), ("arp2600_env", 4, Level::Avx512, true), ("arp2600_env", 4, Level::Avx2, true), ("arp2600_env", 8, Level::Avx512, true),
            ("tube_vca", 8, Level::Avx512, false), ("tube_vca", 4, Level::Avx2, false), ("tube_vca", 1, Level::Plain, false), ("tube_vca", 1, Level::Avx512, true), ("tube_vca", 2, Level::Avx512, true), ("tube_vca", 4, Level::Avx512, true), ("tube_vca", 4, Level::Avx2, true), ("tube_vca", 8, Level::Avx512, true),
            ("tube_vcf", 8, Level::Avx512, false), ("tube_vcf", 4, Level::Avx2, false), ("tube_vcf", 1, Level::Plain, false), ("tube_vcf", 1, Level::Avx512, true), ("tube_vcf", 2, Level::Avx512, true), ("tube_vcf", 4, Level::Avx512, true), ("tube_vcf", 4, Level::Avx2, true), ("tube_vcf", 8, Level::Avx512, true),
            ("tubebox", 8, Level::Avx512, false), ("tubebox", 4, Level::Avx2, false), ("tubebox", 1, Level::Plain, false), ("tubebox", 1, Level::Avx512, true), ("tubebox", 2, Level::Avx512, true), ("tubebox", 4, Level::Avx512, true), ("tubebox", 4, Level::Avx2, true), ("tubebox", 8, Level::Avx512, true),
            ("fuzz4", 8, Level::Avx512, false), ("fuzz4", 4, Level::Avx2, false), ("fuzz4", 1, Level::Plain, false), ("fuzz4", 1, Level::Avx512, true), ("fuzz4", 2, Level::Avx512, true), ("fuzz4", 4, Level::Avx512, true), ("fuzz4", 4, Level::Avx2, true), ("fuzz4", 8, Level::Avx512, true), ("opdist", 8, Level::Avx512, false), ("opdist", 4, Level::Avx2, false), ("opdist", 1, Level::Plain, false), ("opdist", 1, Level::Avx512, true), ("opdist", 2, Level::Avx512, true), ("opdist", 4, Level::Avx512, true), ("opdist", 4, Level::Avx2, true), ("opdist", 8, Level::Avx512, true), ("filtdist", 8, Level::Avx512, false), ("filtdist", 4, Level::Avx2, false), ("filtdist", 1, Level::Plain, false), ("filtdist", 1, Level::Avx512, true), ("filtdist", 2, Level::Avx512, true), ("filtdist", 4, Level::Avx512, true), ("filtdist", 4, Level::Avx2, true), ("filtdist", 8, Level::Avx512, true)] {
            s.spawn(move || {
                let spec = blocks::spec(kind).unwrap();
                let (ni, no) = (spec.inputs.len(), spec.outputs.len());
                let mut single: Vec<Circuit> = (0..n).map(|v| voice(kind, v)).collect();
                let mut all = bank((0..n).map(|v| voice(kind, v)).collect());
                all.set_level(level);
                if !frozen {
                    all.thaw();
                }
                assert_eq!(all.is_frozen(), frozen && Level::best() >= if n == 8 { Level::Avx512 } else { Level::Avx2 }, "{kind} x{n}");
                let mut knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
                quiet_shell(kind, &spec, &mut knobs);
                let (mut x, mut y, mut one) = (vec![0.0; n * ni], vec![0.0; n * no], vec![0.0; no]);
                let (mut worst, mut loud) = (0.0f64, 0.0f64);
                // A saw edge into the wavefolder walks along 16 diodes and takes about as many passes as are allowed. By a hair one side
                // makes it and the other cuts the sample into slices: both right, up to 0.3 V apart, and together again a few samples later.
                let (mut free, mut let_off) = (vec![0; n], 0);
                for i in 0..50_000 {
                    if i > 30_000 && i < 31_000 {
                        knobs[0] += 0.2 * (spec.knobs[0].max - spec.knobs[0].min) / 1000.0; // a knob on the move
                    }
                    for v in 0..n {
                        for (p, port) in spec.inputs.iter().enumerate() {
                            x[v * ni + p] = signal(&port.id, v, i);
                        }
                    }
                    let handed = all.handed_over();
                    all.eval(&x, &knobs, &mut y);
                    all.commit();
                    let handed = all.handed_over() > handed;
                    for (v, c) in single.iter_mut().enumerate() {
                        let before = c.passes;
                        c.eval(&x[v * ni..][..ni], &knobs, &mut one);
                        c.commit();
                        if kind == "wavefolder" && (handed || c.passes - before > 50) {
                            free[v] = 8;
                        }
                        if free[v] > 0 {
                            (free[v], let_off) = (free[v] - 1, let_off + 1);
                            assert!(one.iter().zip(&y[v * no..]).all(|(a, b)| (a - b).abs() < 0.5), "{kind} x{n}: apart after a jump");
                            continue;
                        }
                        // The drum's trigger pulse ends at one sample or the next; the stick is up to 36 mV apart for 4 ms after that.
                        if kind == "basspp" && (1e-3..0.05).contains(&(one[0] - y[v * no]).abs()) {
                            let_off += 1;
                            continue;
                        }
                        for (a, b) in one.iter().zip(&y[v * no..]) {
                            worst = worst.max((a - b).abs());
                            loud = loud.max(a.abs());
                        }
                    }
                }
                println!("{kind} x{n} {level:?} frozen {frozen}: off by {worst:.1e} V of {loud:.1}, handed over {} of {}", all.handed_over(), n * 50_000);
                // Each side cuts the key press into slices its own way, so the attack starts up to one sample apart: 17 mV on the fastest one.
                let near = if kind == "precision_adsr" { 0.017 } else { 1e-3 * loud.max(1.0) };
                assert!(worst < near && loud > 0.1, "{kind} x{n}: {worst} V apart");
                assert!(let_off <= n * 500, "{kind} x{n}: {let_off} samples not compared");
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

/// The paired ladder whistling far above hearing with its output amplifier hitting the stops used to cost 25 passes a sample, many of them
/// in vain, and the host dropped the sound.
#[test]
fn a_loud_high_whistle_stays_solvable() {
    let spec = blocks::spec("paired_ladder").unwrap();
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

/// With the original 3.9k for R18 the diode chain's whistle ran up to 28 kHz at full resonance and cost 40 passes a sample.
#[test]
fn the_diode_chain_whistle_stays_affordable() {
    let spec = blocks::spec("diode_chain").unwrap();
    for cut in [0.35, 0.5, 0.7, 0.85, 1.0] {
        let mut c = Circuit::build(&spec, &Default::default()).unwrap();
        c.prepare(96e3);
        let mut b = bank(vec![c]);
        let k: Vec<f64> = spec.knobs.iter().map(|k| match k.id.as_str() { "cutoff" => cut, "resonance" => 1.0, _ => k.default }).collect();
        let (n, mut y) = (10_000, [0.0]);
        for i in 0..n {
            let t = i as f64 / 96e3;
            let x: Vec<f64> = spec.inputs.iter().map(|p| match p.id.as_str() { "in" => 10.0 * (t * 130.8).fract() - 5.0, "cv1" => 1.5 * (-t / 0.05).exp(), _ => 0.0 }).collect();
            b.eval(&x, &k, &mut y);
            b.commit();
        }
        let passes = b.passes() as f64 / n as f64;
        assert!(passes < 7.0 && b.failures() == 0 && b.handed_over() < 20, "cutoff {cut}: {passes:.1} passes a sample, {} cut up", b.handed_over());
    }
}

#[test]
fn the_frozen_code_belongs_to_the_circuits_as_they_are() {
    for kind in blocks::circuits() {
        let file = format!("{}/src/circuit/bank/frozen/{kind}.rs", env!("CARGO_MANIFEST_DIR"));
        let now = Circuit::freeze(&blocks::spec(kind).unwrap()).unwrap();
        assert!(std::fs::read_to_string(file).unwrap() == now, "{kind} has changed: run `cargo run --release --example freeze`");
    }
}

/// Other part values keep the frozen code, another wiring or formula does not get it.
#[test]
fn values_stay_free_and_wiring_does_not() {
    if Level::best() < Level::Avx2 {
        return;
    }
    let frozen = |spec: &circuit_engine::BlockSpec, bom: &[(&str, &str)]| {
        let bom = bom.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let mut c = Circuit::build(spec, &bom).unwrap();
        c.prepare(SR);
        bank(vec![c]).is_frozen()
    };
    let spec = blocks::spec("acid_bassline").unwrap();
    let first = |kind: &str| spec.parts.iter().find(|p| p.kind == kind).unwrap().id.clone();
    assert!(frozen(&spec, &[(&first("res"), "12k"), (&first("cap"), "47n"), ("C18", "10n")]));
    let mut other = spec.clone();
    let r = other.parts.iter().position(|p| p.kind == "res").unwrap();
    other.parts[r].nodes.swap(0, 1); // the same circuit, but not the same list
    assert!(frozen(&spec, &[]) && frozen(&other, &[]));
    other.parts[r].nodes[0] = "0".into();
    assert!(!frozen(&other, &[]));
}

/// Every knob jumping about, loud input: both ways of solving have to stay together, and neither may fail.
#[test]
fn frozen_and_general_agree_while_every_knob_moves() {
    std::thread::scope(|s| {
        for kind in blocks::circuits() {
            s.spawn(move || {
                let spec = blocks::spec(kind).unwrap();
                let (ni, no) = (spec.inputs.len(), spec.outputs.len());
                // two free oscillators run apart, and each run needs up to 6 % more or fewer passes than the other: only many runs together tell
                let runs = if FREE.iter().any(|f| f.0 == kind) { 10 } else { 1 };
                let mut passes = [0, 0];
                for start in 0..runs {
                let mut two = [false, true].map(|general| {
                    let mut b = bank((0..4).map(|v| voice(kind, v)).collect());
                    if general {
                        b.thaw();
                    }
                    b
                });
                let middle = |k: &circuit_engine::block::Knob| k.from_unit(0.5);
                let mut knobs: Vec<f64> = spec.knobs.iter().map(middle).collect();
                let (mut x, mut y) = (vec![0.0; 4 * ni], [vec![0.0; 4 * no], vec![0.0; 4 * no]]);
                let (mut sum, mut off) = (0.0, 0.0);
                for i in 0..20_000 {
                    // one knob after the other glides to a new place; resonance not to the end, where the smallest difference grows
                    let at = i / 500 + 3 * start;
                    let k = at % spec.knobs.len();
                    let to = spec.knobs[k].from_unit(0.1 + 0.6 * ((at * 7919) % 101) as f64 / 101.0);
                    knobs[k] += 0.02 * (to - knobs[k]);
                    quiet_shell(kind, &spec, &mut knobs);
                    for v in 0..4 {
                        for (p, port) in spec.inputs.iter().enumerate() {
                            x[v * ni + p] = signal(&port.id, v, i + 37 * start);
                        }
                    }
                    for (b, y) in two.iter_mut().zip(&mut y) {
                        b.eval(&x, &knobs, y);
                        b.commit();
                    }
                    for (a, b) in y[0].iter().zip(&y[1]) {
                        (sum, off) = (sum + b * b, off + (a - b) * (a - b));
                    }
                }
                let off = (off / sum).sqrt();
                println!("{kind}: {off:.1e} apart, passes {} and {}", two[0].passes(), two[1].passes());
                // the drum's trigger pulse ends a hair sooner in one of them, and the stick is up to 19 mV apart for a moment; the slow oscillator turns a sample sooner (ten runs: median 5e-4, worst 3e-3)
                assert!(off < if kind == "basspp" { 2e-3 } else if kind == "sh101_lfo" { 5e-3 } else if FREE.iter().any(|f| f.0 == kind) { f64::INFINITY } else { 1e-4 } && sum > 1.0, "{kind}: {off} apart");
                assert!(two.iter().all(|b| b.failures() == 0));
                passes.iter_mut().zip(&two).for_each(|(n, b)| *n += b.passes());
                }
                assert!((passes[0] as f64) < 1.02 * passes[1] as f64, "{kind} needs more passes");
            });
        }
    });
}

/// Every voice may have its own knobs: together they play what each plays with its settings for everybody. While the knobs move, too.
#[test]
fn voices_with_their_own_knobs() {
    std::thread::scope(|s| for kind in ["acid_filter", "jp8_vcf", "sh101_vcf", "arp2600_vca", "paired_ladder", "growler_parts", "vintage_vca", "monotropa"] { s.spawn(move || {
        let spec = blocks::spec(kind).unwrap();
        let (ni, no) = (spec.inputs.len(), spec.outputs.len());
        // voice v, at sample i: every knob somewhere else in the middle of its range, and moving
        let knobs = |v: usize, i: usize| -> Vec<f64> { spec.knobs.iter().enumerate().map(|(n, k)| k.min + (k.max - k.min) * (0.3 + 0.1 * ((v * 7 + n * 3) % 5) as f64 + 0.05 * (i as f64 * 0.003 + v as f64).sin())).collect() };
        let input = |i: usize| -> Vec<f64> { (0..ni).map(|n| if n == 0 { 0.5 * (i as f64 * 0.02).sin() } else if spec.inputs[n].id == "amp" { 5.0 } else { 0.0 }).collect() };
        for (n, level, frozen) in [(4, Level::Avx512, true), (4, Level::Avx2, true), (8, Level::Avx512, true), (4, Level::Avx512, false), (4, Level::Avx2, false), (2, Level::Plain, false)] {
            let build = || { let mut b = bank((0..n).map(|v| voice(kind, v)).collect()); b.set_level(level); if !frozen { b.thaw(); } b };
            let run = |k: &dyn Fn(usize) -> Vec<f64>| {
                let (mut b, mut o) = (build(), vec![0.0; n * no]);
                let y: Vec<Vec<f64>> = (0..3000).map(|i| { b.eval(&input(i).repeat(n), &k(i), &mut o); b.commit(); o.clone() }).collect();
                assert_eq!(b.failures(), 0, "{kind}");
                y
            };
            let own = run(&|i| (0..n).flat_map(|v| knobs(v, i)).collect());
            let mut apart = 0.0f64;
            for v in 0..n {
                let all = run(&|i| knobs(v, i));
                let off = own.iter().zip(&all).flat_map(|(a, b)| (0..no).map(move |o| (a[v * no + o] - b[v * no + o]).abs())).fold(0.0, f64::max);
                assert!(off < 1e-3, "{kind} x{n} {level:?} frozen {frozen} voice {v}: {off:.1e} V");
                apart = apart.max(own.iter().map(|a| (a[v * no] - a[0]).abs()).fold(0.0, f64::max));
            }
            assert!(apart > 1e-2, "{kind}: the settings should be heard");
        }
    }); });
}

/// Found by ear on 2026-12-29: eight voices of the Jupiter-8 up to 307 cents apart, since nobody had turned its trimmers. An oscillator with a pitch jack
/// must say which parts are its trimmers, one pair for each chip, and then all voices play the same note.
#[test]
fn every_voice_is_in_tune_whatever_its_parts() {
    let spread = Spread { resistors: 1.0, capacitors: 5.0, transistors: 10.0, ..Spread::default() };
    let mut jobs = Vec::new();
    for kind in blocks::circuits() {
        let spec = blocks::spec(kind).unwrap();
        let (chips, trims) = (spec.parts.iter().filter(|p| ["vco", "sawcore"].contains(&p.kind.as_str())).count(), spec.parts.iter().filter(|p| p.trim.as_deref().is_some_and(|t| t.starts_with("pitch"))).count());
        if !spec.inputs.iter().any(|p| p.id == "voct") || chips == 0 { continue }
        assert_eq!(chips, trims, "{kind}: an oscillator without a trimmer plays out of tune in every voice but the first");
        for out in 0..chips { jobs.push((spec.clone(), out)); }
    }
    assert!(jobs.len() >= 5);
    let spread = &spread;
    std::thread::scope(|s| for (spec, out) in &jobs { s.spawn(move || {
        let jack = spec.inputs.iter().position(|p| p.id == "voct").unwrap();
        let knobs: Vec<f64> = spec.knobs.iter().map(|k| if k.id == "detune" { 0.0 } else { k.default }).collect();
        let period = |v: usize, spread: &Spread, volts: f64| {
            let mut c = Circuit::build_voice(spec, &Default::default(), "osc", v, spread).unwrap();
            c.prepare(192e3);
            let (mut x, mut o) = (vec![0.0; spec.inputs.len()], vec![0.0; spec.outputs.len()]);
            x[jack] = volts;
            let y: Vec<f64> = (0..24_000).map(|_| { c.eval(&x, &knobs, &mut o); c.commit(); o[*out] }).skip(9000).collect();
            let (lo, hi) = y.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
            let (mut low, mut up) = (false, vec![]);
            for i in 1..y.len() {
                low |= y[i] < lo + 0.3 * (hi - lo);
                let at = lo + 0.6 * (hi - lo);
                if low && y[i] >= at { up.push(i as f64 - (y[i] - at) / (y[i] - y[i - 1])); low = false; }
            }
            (up[up.len() - 1] - up[0]) / (up.len() - 1) as f64
        };
        for volts in [2.0, 5.0] {
            let want = period(0, &Spread::default(), volts);
            for v in 0..8 {
                let cents = 1200.0 * (want / period(v, spread, volts)).log2();
                assert!(cents.abs() < 1.0, "{} {out}, voice {}, {volts} V: {cents:+.1} cents", spec.kind, v + 1);
            }
        }
    }); });
}
