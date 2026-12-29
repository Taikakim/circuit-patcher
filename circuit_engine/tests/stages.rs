//! Draft and HQ against Normal, bin by bin: differences between models sit in harmonics and sidebands, where a level or a wave hides them.
//! Two notes without common harmonics and moving controls, every bin from 20 Hz to 20 kHz.
use circuit_engine::block::Block;
use circuit_engine::blocks::{self, stage::{self, Stage}};
use circuit_engine::circuit::{bank::{bank, Level}, Circuit, Spread};
use std::collections::BTreeMap;
use std::f64::consts::PI;

const SR: f64 = 192e3;
const N: usize = 1 << 17;
const BIN: f64 = SR / N as f64;
const WIDE: Spread = Spread { resistors: 5.0, capacitors: 10.0, transistors: 20.0, tuning: 0.0, noise: false, drift: 0.0, seed: 7 };

type Set = &'static [(&'static str, f64)];
type Bom<'a> = &'a [(&'a str, &'a str)];

fn bom(b: Bom) -> BTreeMap<String, String> {
    b.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

/// Band-limited sawtooth of +-5 V whose period fits the window.
fn saw(cycles: usize) -> Vec<f64> {
    let table: Vec<f64> = (0..N).map(|i| (2.0 * PI * i as f64 / N as f64).sin()).collect();
    (0..N).map(|i| (1..=(20e3 / BIN) as usize / cycles).map(|k| -table[k * cycles * i % N] / k as f64).sum::<f64>() * 10.0 / PI).collect()
}

fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        for k in 0..half {
            let (s, c) = (-PI * k as f64 / half as f64).sin_cos();
            for a in (k..n).step_by(2 * half) {
                let b = a + half;
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}

/// What the circuit plays, as the strength of every bin from 20 Hz to 20 kHz; and the stage it really ran at.
fn spectrum(stage: Stage, kind: &str, parts: Bom, knobs: Set, voice: usize, spread: &Spread) -> (Vec<f64>, Stage) {
    let spec = blocks::spec(kind).unwrap();
    let (mut c, ran) = blocks::circuit_at(stage, kind, &bom(parts), "b", voice, spread).unwrap().unwrap();
    c.prepare(SR);
    let k: Vec<f64> = spec.knobs.iter().map(|k| knobs.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
    let (a, b) = (saw(89), saw(228)); // 130 and 334 Hz
    let sine = |cycles: usize, i: usize| (2.0 * PI * (cycles * i % N) as f64 / N as f64).sin();
    let mut b = (bank(vec![c]), a, b);
    let n_out = spec.outputs.len();
    let mut out = vec![0.0; n_out];
    let (mut re, mut im) = (vec![0.0; N], vec![0.0; N]);
    for i in 0..5 * N / 2 {
        let at = i % N;
        let x: Vec<f64> = spec.inputs.iter().map(|p| match (kind, p.id.as_str()) {
            ("vintage_vca", "in") => 0.5 * (b.1[at] + b.2[at]),
            ("vintage_vca", "cv") => 1.0,
            ("arp2600_vca", "in") => b.1[at],
            ("arp2600_vca", "in2") => b.2[at],
            ("paired_ladder", "in") => b.1[at],
            ("paired_ladder", "in2") => b.2[at],
            ("paired_ladder", "cv1") => 2.0 * sine(31, at),
            ("paired_ladder", "cv2") => sine(146, at),
            ("arp2600_vca", "lin") => 4.0 + 3.0 * sine(31, at),
            ("arp2600_vca", "exp") => 2.0 + 1.5 * sine(31, at),
            (_, "in1") => b.1[at],
            (_, "in2") => b.2[at],
            (_, "in3" | "in4") => 0.0,
            (_, "fm") => 4.0 * sine(146, at),
            (_, "lfo") => 4.0 * sine(4, at),
            (_, "voct") => 1.0,
            (_, "env") => 2.0 + 1.5 * sine(31, at),
            _ => 3.5,
        }).collect();
        b.0.eval(&x, &k, &mut out);
        b.0.commit();
        if i >= 3 * N / 2 {
            let w = i - 3 * N / 2;
            re[w] = out[0] * (0.5 - 0.5 * (2.0 * PI * w as f64 / N as f64).cos());
        }
    }
    assert_eq!(b.0.failures(), 0, "{kind} {stage:?} {knobs:?}");
    fft(&mut re, &mut im);
    ((20.0 / BIN) as usize..(20e3 / BIN) as usize).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt()).zip_ran(ran)
}
trait ZipRan {
    fn zip_ran(self, ran: Stage) -> (Vec<f64>, Stage);
}
impl<I: Iterator<Item = f64>> ZipRan for I {
    fn zip_ran(self, ran: Stage) -> (Vec<f64>, Stage) {
        (self.collect(), ran)
    }
}

/// In dB: level against `a`, and with that taken out, per range of 20 dB below the strongest bin (to -40, -60, -80), what 95 % of the bins stay within, and the worst.
fn apart(a: &[f64], b: &[f64]) -> (f64, [(f64, f64); 3]) {
    let power = |x: &[f64]| x.iter().map(|x| x * x).sum::<f64>();
    let gain = (power(b) / power(a)).sqrt();
    let top = a.iter().fold(0.0f64, |m, x| m.max(*x));
    let ranges = [(0.0, 40.0), (40.0, 60.0), (60.0, 80.0)].map(|(from, to)| {
        let mut off: Vec<f64> = a.iter().zip(b).map(|(a, b)| (*a, b / gain)).filter(|(a, b)| { let m = -20.0 * (a.max(*b) / top).log10(); m >= from - 1.0 && m < to })
            .map(|(a, b)| (20.0 * (b.max(1e-12) / a.max(1e-12)).log10()).abs()).collect();
        off.sort_by(f64::total_cmp);
        off.last().map_or((0.0, 0.0), |worst| (off[(off.len() - 1) * 95 / 100], *worst))
    });
    (20.0 * gain.log10(), ranges)
}

const JP8: [Set; 5] = [&[], &[("cutoff", 0.4), ("resonance", 0.7)], &[("env_mod", 1.0), ("resonance", 0.5)], &[("hpf", 0.5), ("cutoff", 0.8)], &[("slope", 0.0), ("resonance", 0.6)]];
const SH101: [Set; 5] = [&[("pulse", 0.8)], &[("pulse", 0.8), ("cutoff", 0.4), ("resonance", 0.6)], &[("pulse", 0.8), ("fm_amount", 0.5)], &[("pulse", 0.8), ("mod", 0.6)], &[("saw", 0.3), ("follow", 1.0), ("cutoff", 0.4)]];
const VCA: [Set; 3] = [&[], &[("gain", 1.0)], &[("gain", 0.3), ("cv_amount", 0.3)]];
const ARP: [Set; 4] = [&[("level2", 1.0)], &[("level2", 1.0), ("lin_amount", 0.0), ("exp_amount", 1.0)], &[("level2", 1.0), ("exp_amount", 0.6), ("gain", 0.1)], &[("lin_amount", 0.0), ("gain", 0.7)]];

const PAIRED: [Set; 7] = [&[("cutoff", 0.0), ("resonance", 0.5), ("cv2_amount", 0.3)], &[("cutoff", 0.57), ("resonance", 0.5), ("cv1_amount", 0.5), ("cv2_amount", 0.8)], &[("resonance", 0.6)], &[("resonance", 0.0), ("cutoff", 0.7)], &[("resonance", 0.6), ("cutoff", 0.35)], &[("resonance", 0.7), ("cutoff", 0.6)], &[("level", 0.4), ("level2", 0.4)]];

fn cases() -> Vec<(&'static str, Set)> {
    JP8.iter().map(|s| ("jp8_vcf", *s)).chain(SH101.iter().map(|s| ("sh101_vcf", *s))).chain(VCA.iter().map(|s| ("vintage_vca", *s))).chain(ARP.iter().map(|s| ("arp2600_vca", *s))).chain(PAIRED.iter().map(|s| ("paired_ladder", *s))).collect()
}

/// Limits set before the test was run: 0.3 dB of level; 95 % of the bins within 0.5 dB down to -40, 1 dB down to -60, 1.5 dB down to -80; no bin above -40 off by more than 1.5.
fn close((level, r): (f64, [(f64, f64); 3])) -> bool {
    level.abs() < 0.3 && r[0].0 < 0.5 && r[0].1 < 1.5 && r[1].0 < 1.0 && r[2].0 < 1.5
}

fn everywhere(work: Vec<(String, Box<dyn Fn() -> bool + Send>)>) {
    let at = std::sync::atomic::AtomicUsize::new(0);
    let work: Vec<_> = work.into_iter().map(|(n, w)| (n, std::sync::Mutex::new(w))).collect();
    std::thread::scope(|s| for _ in 0..8 {
        s.spawn(|| while let Some((name, w)) = work.get(at.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            assert!(w.lock().unwrap()(), "{name}");
        });
    });
}

#[test]
fn draft_plays_what_normal_plays_in_every_bin() {
    everywhere(cases().into_iter().map(|(kind, k)| (format!("{kind} {k:?}"), Box::new(move || {
        let ((a, _), (b, ran)) = (spectrum(Stage::Normal, kind, &[], k, 0, &Spread::default()), spectrum(Stage::Draft, kind, &[], k, 0, &Spread::default()));
        let d = apart(&a, &b);
        println!("{kind} {k:?}: {d:.2?}");
        ran == Stage::Draft && close(d)
    }) as _)).collect());
}

/// Other part values and the tolerances of a voice reach the curves of Draft.
#[test]
fn draft_follows_changed_parts_and_tolerances() {
    const PARTS: [(&str, Bom, Set); 5] = [
        ("jp8_vcf", &[("C48", "470p"), ("R135", "150k"), ("R145", "68k"), ("R43", "15k"), ("R181", "100k"), ("R189", "33k"), ("R162", "1k")], JP8[1]),
        ("sh101_vcf", &[("C47", "470p"), ("R129", "3.3k"), ("R131", "8.2k"), ("R192", "47k"), ("R196", "82k"), ("VR8", "20k")], SH101[0]),
        ("vintage_vca", &[("R10", "47k"), ("R2", "1k"), ("R12", "68k"), ("C1", "4.7n")], VCA[0]),
        ("arp2600_vca", &[("R13", "12k"), ("R4", "2.7k"), ("R26", "22k"), ("R189", "47k"), ("R9", "68k"), ("R6", "1Meg")], ARP[2]),
        ("paired_ladder", &[("C3", "390p"), ("C6", "560p"), ("R44", "18k"), ("R12", "12k"), ("R20", "270"), ("R24", "1.5k"), ("R45", "39k"), ("R29", "12k")], PAIRED[2]),
    ];
    let mut work: Vec<(String, Box<dyn Fn() -> bool + Send>)> = vec![];
    for (kind, parts, k) in PARTS {
        for (what, parts, voice, spread) in [("parts", parts, 0, Spread::default()), ("voice", &[][..], 3, WIDE)] {
            work.push((format!("{kind} {what}"), Box::new(move || {
                let a = spectrum(Stage::Normal, kind, parts, k, voice, &spread).0;
                let printed = apart(&spectrum(Stage::Normal, kind, &[], k, 0, &Spread::default()).0, &a);
                let (b, ran) = spectrum(Stage::Draft, kind, parts, k, voice, &spread);
                let d = apart(&a, &b);
                println!("{kind} {what}: {d:.2?}, and printed values would be {printed:.2?}");
                ran == Stage::Draft && close(d) && !close(printed)
            })));
        }
    }
    everywhere(work);
}

/// The ARP amplifier driven into its op-amp's limits. The loud bins agree as they do elsewhere; what clipping leaves more than 60 dB down
/// is less exact (95 % of those bins within 1.4 dB here, 2.5 to 5 with more parts changed or both controls fully up), so this has a limit of its own.
#[test]
fn a_clipping_draft_is_right_where_it_is_loud() {
    let (parts, k): (Bom, Set) = (&[("R26", "82k"), ("R189", "47k")], ARP[2]);
    let run = |stage| spectrum(stage, "arp2600_vca", parts, k, 0, &Spread::default()).0;
    let (level, r) = apart(&run(Stage::Normal), &run(Stage::Draft));
    println!("clipping: {level:.2} {r:.2?}");
    assert!(level.abs() < 0.3 && r[0].0 < 0.5 && r[0].1 < 1.5 && r[1].0 < 1.0 && r[2].0 < 4.0);
}

/// The meter sees one resistor 5 % off, in the resonance or the gain.
#[test]
fn a_wrong_part_is_seen() {
    for (kind, part, k) in [("jp8_vcf", ("R157", "28.4k"), JP8[1]), ("sh101_vcf", ("R192", "34.7k"), SH101[1]), ("vintage_vca", ("R2", "651"), VCA[0]), ("arp2600_vca", ("R13", "18.9k"), ARP[0]), ("paired_ladder", ("R29", "10.5k"), PAIRED[0])] {
        let d = apart(&spectrum(Stage::Normal, kind, &[], k, 0, &Spread::default()).0, &spectrum(Stage::Normal, kind, &[part], k, 0, &Spread::default()).0);
        println!("{kind} {part:?}: {d:.2?}");
        assert!(!close(d), "{kind}: {d:?}");
    }
}

/// The slow oscillator makes no notes: its triangle, square and random voltages follow Normal's in time, and its noise is as loud in every band.
#[test]
fn the_slow_oscillator_of_draft_keeps_time() {
    const RUN: usize = 1 << 17;
    let run = |stage, b: Bom, knobs: Set, voice, spread: &Spread| {
        let spec = blocks::spec("sh101_lfo").unwrap();
        let (mut c, ran) = blocks::circuit_at(stage, "sh101_lfo", &bom(b), "b", voice, spread).unwrap().unwrap();
        c.prepare(96e3);
        assert_eq!(ran, stage);
        let k: Vec<f64> = spec.knobs.iter().map(|k| knobs.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
        let (mut out, mut y) = (vec![vec![0.0; RUN]; 5], [0.0; 5]);
        for i in 0..RUN {
            c.eval(&[0.0], &k, &mut y);
            c.commit();
            (0..5).for_each(|o| out[o][i] = y[o]);
        }
        out
    };
    // how far apart, as a share of how much there is
    let off = |a: &[f64], b: &[f64]| {
        let mean = a.iter().sum::<f64>() / a.len() as f64;
        (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / a.iter().map(|a| (a - mean).powi(2)).sum::<f64>()).sqrt()
    };
    let bands = |x: &[f64]| {
        let (mut re, mut im) = (x.to_vec(), vec![0.0; RUN]);
        fft(&mut re, &mut im);
        [20.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0, 20e3].windows(2).map(|w| {
            let at = |hz: f64| (hz / 96e3 * RUN as f64) as usize;
            10.0 * (at(w[0])..at(w[1])).map(|i| re[i] * re[i] + im[i] * im[i]).sum::<f64>().log10()
        }).collect::<Vec<_>>()
    };
    for (knobs, voice, spread) in [(&[][..], 0, Spread::default()), (&[("rate", 0.8), ("wave", 1.0)], 0, Spread::default()), (&[("wave", 2.0)], 0, Spread::default()), (&[("wave", 3.0)], 0, Spread::default()), (&[], 3, WIDE)] {
        let (a, b) = (run(Stage::Normal, &[], knobs, voice, &spread), run(Stage::Draft, &[], knobs, voice, &spread));
        let d: Vec<f64> = (0..4).map(|o| off(&a[o], &b[o])).collect();
        let noise = |o: usize| bands(&a[o]).iter().zip(bands(&b[o])).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        println!("{knobs:?} voice {voice}: mod, triangle, square, random off by {d:.4?} of themselves; noise by {:.2} dB", noise(4));
        let hiss = knobs.contains(&("wave", 3.0));
        assert!(d[1] < 0.01 && d[2] < 0.15 && d[3] < 0.15 && (hiss || d[0] < 0.15) && noise(4) < 0.5 && (!hiss || noise(0) < 1.0), "{knobs:?}");
    }
    let (a, b) = (run(Stage::Normal, &[], &[], 0, &Spread::default()), run(Stage::Normal, &[("C9", "101n")], &[], 0, &Spread::default()));
    assert!(off(&a[1], &b[1]) > 0.01, "a capacitor 1 % off would not be seen");
}

/// HQ is another model, so it may differ, but not by a mistake: the same cutoff, and the level within half a dB.
#[test]
fn hq_is_the_same_circuit() {
    everywhere(cases().into_iter().filter(|c| stage::has(Stage::Hq, c.0)).map(|(kind, k)| (format!("{kind} {k:?}"), Box::new(move || {
        let ((a, _), (b, ran)) = (spectrum(Stage::Normal, kind, &[], k, 0, &Spread::default()), spectrum(Stage::Hq, kind, &[], k, 0, &Spread::default()));
        let (level, r) = apart(&a, &b);
        println!("{kind} {k:?}: {level:.2} {r:.2?}");
        ran == Stage::Hq && level.abs() < 0.5 && r[0].0 < 1.0 && r[1].0 < 2.5
    }) as _)).collect());
}

#[test]
fn a_part_that_draft_does_not_know_makes_it_normal() {
    let ran = |stage, b: Bom| blocks::circuit_at(stage, "vintage_vca", &bom(b), "", 0, &Spread::default()).unwrap().map(|c| c.1);
    assert_eq!(ran(Stage::Draft, &[]), Ok(Stage::Draft));
    assert_eq!(ran(Stage::Draft, &[("R8", "12k")]), Ok(Stage::Normal));
    assert_eq!(ran(Stage::Draft, &[("R8", "6.8k")]), Ok(Stage::Draft)); // what it was anyway
    assert_eq!(ran(Stage::Hq, &[("R8", "12k"), ("IC2", "CA3080")]), Ok(Stage::Hq));
    // the curves of this one were learned, and hold for parts not too far from the printed ones
    let arp = |b: Bom, spread: &Spread| (0..8).map(|v| blocks::circuit_at(Stage::Draft, "paired_ladder", &bom(b), "", v, spread).unwrap().unwrap().1).collect::<Vec<_>>();
    assert_eq!(arp(&[("R12", "11k"), ("C3", "1n"), ("R16", "1k")], &WIDE), [Stage::Draft; 8]);
    assert_eq!(arp(&[("R12", "22k")], &WIDE), [Stage::Normal; 8]);
    assert_eq!(arp(&[("Q3", "BC557C")], &WIDE), [Stage::Normal; 8]);
    assert!(ran(Stage::Draft, &[("R99", "1k")]).unwrap_err().contains("R99"));
    assert!(ran(Stage::Draft, &[("R2", "much")]).unwrap_err().contains("R2"));
    assert_eq!(blocks::circuit_at(Stage::Draft, "ladder", &bom(&[]), "", 0, &Spread::default()).unwrap().unwrap().1, Stage::Normal);
}

/// The code belongs to the files, voices with other part values use it too, and it agrees with the general solver.
#[test]
fn every_stage_runs_frozen() {
    for (kind, st) in stage::all() {
        let spec = stage::printed(st, kind);
        let file = format!("{}/src/circuit/bank/frozen/{}.rs", env!("CARGO_MANIFEST_DIR"), spec.kind);
        assert!(std::fs::read_to_string(file).unwrap() == Circuit::freeze(&spec).unwrap(), "{} has changed: run `cargo run --release --example freeze`", spec.kind);
        let team = || bank((0..4).map(|v| { let mut c = blocks::circuit_at(st, kind, &BTreeMap::new(), "b", v, &WIDE).unwrap().unwrap().0; c.prepare(SR); c.in_loop(true); c }).collect()); // strictly, or the two may stop at different passes
        let (mut a, mut b) = (team(), team());
        assert_eq!(a.is_frozen(), Level::best() >= Level::Avx2, "{}", spec.kind);
        b.thaw();
        let (ni, no) = (spec.inputs.len(), spec.outputs.len());
        let (mut x, mut y, mut z, mut worst) = (vec![0.0; 4 * ni], vec![0.0; 4 * no], vec![0.0; 4 * no], 0.0f64);
        for i in 0..40_000 {
            let t = i as f64 / SR;
            for (l, x) in x.iter_mut().enumerate() {
                *x = 4.0 * (2.0 * PI * t * (40.0 + 37.0 * l as f64)).sin() * (t * 200.0).min(1.0);
            }
            let k: Vec<f64> = spec.knobs.iter().enumerate().map(|(n, k)| k.from_unit(0.5 + 0.3 * (2.0 * PI * ((i / 500 * 500) as f64 / SR) * (3.0 + n as f64)).sin())).collect();
            a.eval(&x, &k, &mut y);
            a.commit();
            b.eval(&x, &k, &mut z);
            b.commit();
            // it turns round by itself, where the smallest difference moves an edge: compared until then, and in `the_slow_oscillator_of_draft_keeps_time`
            if kind == "sh101_lfo" && a.handed_over() + b.handed_over() > 0 {
                assert!(i > 3000);
                break;
            }
            worst = y.iter().zip(&z).fold(worst, |w, (y, z)| w.max((y - z).abs()));
        }
        println!("{}: {worst:.1e} V, {} failures", spec.kind, a.failures());
        assert!(worst < 3e-3 && a.failures() == 0, "{}: {worst} V", spec.kind);
    }
}
