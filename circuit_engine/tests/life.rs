//! Noise and drift of the parts (`circuit/bank/life.rs`): against formulas anyone can check, and in every circuit.
use circuit_engine::{block::{Block, BlockSpec}, blocks, circuit::{bank::{bank, Voices}, Circuit, Spread}};

const SR: f64 = 192e3;
const NOISY: Spread = Spread { resistors: 0.0, capacitors: 0.0, transistors: 0.0, tuning: 0.0, noise: true, drift: 0.0, seed: 5 };
const KT: f64 = 1.380649e-23 * 300.15;

fn small(parts: &str) -> BlockSpec {
    serde_json::from_str(&format!(r#"{{"type":"t","what":"","inputs":[{{"id":"in","signal":"audio"}}],"outputs":[{{"id":"o","signal":"audio"}}],"knobs":[],"parts":[{parts}]}}"#)).unwrap()
}
fn voices(s: &BlockSpec, spread: &Spread, sr: f64) -> Box<dyn Voices> {
    bank((0..4).map(|v| { let mut c = Circuit::build_voice(s, &Default::default(), "b", v, spread).unwrap(); c.prepare(sr); c }).collect())
}
/// Volts rms around the mean at the first output, over four voices, with nothing at the inputs; and the first voice's samples.
fn hiss(s: &BlockSpec, spread: &Spread, n: usize) -> (f64, Vec<f64>, u64) {
    hiss_at(s, spread, n, 1.0)
}
/// With the knob "hiss" at `loud`, in circuits that have it.
fn hiss_at(s: &BlockSpec, spread: &Spread, n: usize, loud: f64) -> (f64, Vec<f64>, u64) {
    let mut b = voices(s, spread, SR);
    let knobs: Vec<f64> = s.knobs.iter().map(|k| if k.id == "hiss" { loud } else { k.default }).collect();
    let (x, mut y) = (vec![0.0; 4 * s.inputs.len()], vec![0.0; 4 * s.outputs.len()]);
    let mut all = vec![vec![]; 4];
    for i in 0..n + n / 4 {
        b.eval(&x, &knobs, &mut y);
        b.commit();
        if i >= n / 4 {
            all.iter_mut().enumerate().for_each(|(v, a)| a.push(y[v * s.outputs.len()]));
        }
    }
    let power = |a: &Vec<f64>| { let m = a.iter().sum::<f64>() / a.len() as f64; a.iter().map(|x| (x - m).powi(2)).sum::<f64>() / a.len() as f64 };
    ((all.iter().map(power).sum::<f64>() / 4.0).sqrt(), all.swap_remove(0), b.failures())
}
fn near(what: &str, is: f64, want: f64, percent: f64) {
    println!("{what}: {:.2} uV, expected {:.2}", is * 1e6, want * 1e6);
    assert!((is / want - 1.0).abs() < percent / 100.0, "{what}: {is:e} V instead of {want:e}");
}

/// A capacitor holds kT/C whatever the resistor. Two capacitors in a row show that the current is not counted into the wrong one.
#[test]
fn a_resistor_leaves_kt_over_c_in_its_capacitor() {
    let s = small(r#"{"ref":"R1","kind":"res","nodes":["in","o"],"value":"1Meg"},{"ref":"C1","kind":"cap","nodes":["o","0"],"value":"100p"},{"ref":"R2","kind":"res","nodes":["in","d"],"value":"10k"},{"ref":"D1","kind":"diode","nodes":["d","0"],"value":"1N4148"}"#);
    near("1M and 100p", hiss(&s, &NOISY, 200_000).0, (KT / 100e-12).sqrt(), 6.0);
}
#[test]
fn an_amplifier_has_its_own_noise_and_that_of_its_resistors() {
    let s = small(r#"{"ref":"R1","kind":"res","nodes":["in","m"],"value":"10k"},{"ref":"R2","kind":"res","nodes":["m","o"],"value":"100k"},{"ref":"U1","kind":"opamp","nodes":["0","m","o"],"value":"TL072"}"#);
    let of_resistors = 4.0 * KT / (1.0 / 10e3 + 1.0 / 100e3);
    near("TL072, ten times", hiss(&s, &NOISY, 100_000).0, 11.0 * ((18e-9f64.powi(2) + of_resistors) * SR / 2.0).sqrt(), 12.0);
}
/// An OTA that follows its input into a capacitor: 2 kT/C, when its output makes 4 q I.
#[test]
fn an_ota_makes_the_noise_of_its_current() {
    let s = small(r#"{"ref":"U1","kind":"ota","nodes":["in","o","o","c","vp","vn"],"value":"CA3080"},{"ref":"R1","kind":"res","nodes":["vp","c"],"value":"10Meg"},{"ref":"C1","kind":"cap","nodes":["o","0"],"value":"1n"}"#);
    near("CA3080 and 1n", hiss(&s, &NOISY, 300_000).0, (2.0 * KT / 1e-9).sqrt(), 10.0);
}

/// Microvolts at the output by ngspice's noise analysis, 2 Hz to 96 kHz, knobs as they open, a resistor of the right size at each op-amp's in+ standing in
/// for its noise (2026-12-26). It does not know noise of parts made of formulas, which some OTAs are there.
const NGSPICE: &[(&str, f64)] = &[
    ("metalizer", 122221.0), ("gritty_twin", 361.7), ("diode_chain", 548.8), ("ladder", 142.1), ("acid_filter", 50.7), ("paired_ladder", 227.6), ("growler_parts", 113.5),
    ("punchy_filter", 42.6), ("opdist", 24.3), ("filtdist", 246.0), ("fuzz4", 64.6), ("monotropa", 85.9), ("brass_filter", 21.4), ("jp8_vcf", 15.4), ("wavefolder", 1827.0),
    ("lowpass_gate", 7.1), ("gritty_multi", 39.6), ("chip_vcf", 35.7), ("vactrol_vcf", 128.6), ("west_folder", 185.0), ("ringmod", 133.5), ("resonators", 42.4), ("trisine", 123.7),
];

/// Switched off, nothing changes; switched on, every circuit hisses about as loudly as in ngspice and still solves.
#[test]
fn every_circuit_hisses_quietly() {
    let kinds: Vec<&str> = blocks::kinds().filter(|k| Circuit::build(&blocks::spec(k).unwrap(), &Default::default()).is_ok_and(|_| !blocks::spec(k).unwrap().parts.is_empty())).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|t| for _ in 0..6 { t.spawn(|| while let Some(kind) = kinds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let s = blocks::spec(kind).unwrap();
        let (quiet, a, _) = hiss(&s, &Spread { noise: false, ..NOISY }, 9600);
        let (loud, b, failed) = hiss(&s, &NOISY, 9600);
        let apart = (a.iter().zip(&b).map(|(x, y)| (x - y).powi(2)).sum::<f64>() / a.len() as f64).sqrt();
        println!("{kind:16} still {:10.2} uV, with noise {:10.2} uV, apart {:10.2} uV, {failed} failed", quiet * 1e6, loud * 1e6, apart * 1e6);
        assert!(b.iter().all(|x| x.is_finite()), "{kind}");
        assert!(apart > 0.0, "{kind} has no noise at all");
        if let Some((_, want)) = NGSPICE.iter().find(|n| n.0 == *kind) {
            assert!((0.6..1.5).contains(&(loud * 1e6 / want)), "{kind}: {:.2} uV instead of {want}", loud * 1e6);
        }
    }); });
}

/// The tape echo's knob "hiss" turns off tape, chorus chip and every other part: as still as with noise switched off, and the sound passes as before.
#[test]
fn a_tape_echo_can_be_silent() {
    let mut s = blocks::spec("tapeecho").unwrap();
    for k in &mut s.knobs { if k.id == "chorus" { k.default = 1.0 } }
    let run = |noise: bool, loud: f64| hiss_at(&s, &Spread { noise, ..NOISY }, 60_000, loud).0 * 1e6;
    let (off, silent, some, all) = (run(false, 0.0), run(true, 0.0), run(true, 0.3), run(true, 1.0));
    println!("no noise {off:.3} uV, knob at 0 {silent:.3}, at 0.3 {some:.1}, at 1 {all:.1}");
    assert!(silent < 1.05 * off + 0.05 && silent < 0.02 * all && some < 0.5 * all && some > 0.1 * all);
}

/// The two oscillators of a voice drift each its own way, by about as much as asked for.
#[test]
fn oscillators_drift_apart() {
    let s = blocks::spec("jp8_vco").unwrap();
    let mut knobs: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
    let set = |knobs: &mut Vec<f64>, id: &str, x: f64| knobs[s.knobs.iter().position(|k| k.id == id).unwrap()] = x;
    (set(&mut knobs, "wave1", 1.0), set(&mut knobs, "wave2", 1.0), set(&mut knobs, "detune", 0.0), set(&mut knobs, "vibrato", 0.0), set(&mut knobs, "cross", 0.0));
    let sr = 48e3;
    let cents = |drift: f64| -> Vec<[f64; 2]> { // of every voice, against the first second
        let mut b = voices(&s, &Spread { noise: false, drift, ..NOISY }, sr);
        let (x, no) = (vec![2.0; 4].iter().flat_map(|v| s.inputs.iter().map(move |i| if i.id == "voct" { *v } else { 0.0 })).collect::<Vec<f64>>(), s.outputs.len());
        let mut y = vec![0.0; 4 * no];
        let mut last = vec![0.0; 4 * no];
        let mut turns = vec![vec![]; 4 * no];
        for i in 0..(sr * 24.0) as usize {
            b.eval(&x, &knobs, &mut y);
            b.commit();
            for k in 0..4 * no {
                if last[k] < 0.0 && y[k] >= 0.0 && y[k] - last[k] < 2.0 || last[k] >= 0.0 && y[k] < 0.0 && last[k] - y[k] < 2.0 {
                    turns[k].push(i as f64 - y[k] / (y[k] - last[k]));
                }
            }
            last.copy_from_slice(&y);
        }
        (0..4).map(|v| [0, 1].map(|o| {
            let t = &turns[v * no + o];
            let hz = |a: f64| { let q: Vec<&f64> = t.iter().filter(|x| **x >= a * sr && **x < (a + 1.0) * sr).collect(); (q.len() - 1) as f64 / (q[q.len() - 1] - q[0]) };
            1200.0 * (hz(22.0) / hz(1.0)).log2()
        })).collect()
    };
    let (still, warm) = std::thread::scope(|t| { let a = t.spawn(|| cents(0.0)); let b = t.spawn(|| cents(3.0)); (a.join().unwrap(), b.join().unwrap()) });
    println!("still {still:.3?}\ndrift of 3 cents {warm:.3?}");
    assert!(still.iter().flatten().all(|c| c.abs() < 0.02));
    let rms = (warm.iter().flatten().map(|c| c * c).sum::<f64>() / 8.0).sqrt(); // of two moments apart: about 1.2 times one
    assert!((1.2..9.0).contains(&rms), "{rms} cents");
    assert!(warm.iter().any(|[a, b]| (a - b).abs() > 1.0), "both oscillators of a voice go the same way");
}
