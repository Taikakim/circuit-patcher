//! The circuit solver: against ngspice, by hand-checkable circuits, under abuse, and what it says about bad circuits.
use circuit_engine::block::{Block, BlockSpec};
use circuit_engine::circuit::Circuit;
use circuit_engine::{blocks, Cable, Engine, Instance, Patch};
use std::f64::consts::PI;

fn spec(knobs: &str, parts: &str) -> BlockSpec {
    serde_json::from_str(&format!(r#"{{"type":"t","what":"","inputs":[{{"id":"in","signal":"audio"}}],"outputs":[{{"id":"o","signal":"audio"}}],"knobs":[{knobs}],"parts":[{parts}]}}"#)).unwrap()
}
fn build(knobs: &str, parts: &str) -> Result<Circuit, String> {
    Circuit::build(&spec(knobs, parts), &Default::default())
}
fn run(c: &mut Circuit, sr: f64, knobs: &[f64], n: usize, f: impl Fn(f64) -> f64) -> Vec<f64> {
    c.prepare(sr);
    let mut o = [0.0];
    (0..n).map(|i| {
        c.eval(&[f(i as f64 / sr)], knobs, &mut o);
        c.commit();
        o[0]
    }).collect()
}

#[test]
fn matches_ngspice() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("circuit_fixture.json")).unwrap();
    for c in cases.as_array().unwrap() {
        let mut s = blocks::spec(c["kind"].as_str().unwrap()).unwrap();
        let knobs: Vec<f64> = s.knobs.iter().map(|k| c["knobs"][&k.id].as_f64().unwrap_or(k.default)).collect();
        s.knobs.iter_mut().zip(&knobs).for_each(|(k, v)| k.default = *v); // SPICE starts at rest with these
        let list = |k: &str| c[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        let (x, want) = (list("in"), list("out"));
        let mut e = Circuit::build(&s, &Default::default()).unwrap();
        e.prepare(c["sr"].as_f64().unwrap());
        let (mut o, mut err, mut all) = ([0.0], 0.0, 0.0);
        let (rows, limit) = (x.len() / want.len(), match s.kind.as_str() { "acid_bassline" => 0.004, "paired_ladder" => 0.005, "fuzz4" | "opdist" | "filtdist" => 0.006, "metalizer" => 0.07, _ => 0.001f64 });
        for (x, w) in x.chunks(rows).zip(&want) {
            let x: Vec<f64> = (0..s.inputs.len()).map(|i| x.get(i).copied().unwrap_or(0.0)).collect();
            e.eval(&x, &knobs, &mut o);
            e.commit();
            err += (o[0] - w).powi(2);
            all += w * w;
        }
        println!("{} {}: {:.4} %", c["kind"], c["knobs"], 100.0 * f64::sqrt(err / all));
        assert!(err / all < limit.powi(2) && e.failures() == 0);
    }
}

/// Audio inputs have a volume or none, as on the original; a jack called cv1 or cv2 always has its amount knob, and it works.
#[test]
fn every_modulation_jack_of_a_filter_has_a_working_amount_knob() {
    for kind in ["paired_ladder", "ladder", "gritty_multi", "diode_chain", "brass_filter"] {
        let s = blocks::spec(kind).unwrap();
        for jack in ["cv1", "cv2"] {
            let at = s.inputs.iter().position(|i| i.id == jack).unwrap();
            let knob = s.knobs.iter().position(|k| k.id == format!("{jack}_amount")).unwrap_or_else(|| panic!("{kind} has no {jack}_amount"));
            let sound = |amount: f64, volts: f64| -> Vec<f64> {
                let mut knobs: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
                knobs[knob] = amount;
                let mut c = Circuit::build(&s, &Default::default()).unwrap();
                c.prepare(192e3);
                let mut x = vec![0.0; s.inputs.len()];
                x[at] = volts;
                (0..4000).map(|n| {
                    let mut o = vec![0.0; s.outputs.len()];
                    x[0] = (2.0 * PI * 1000.0 * n as f64 / 192e3).sin();
                    c.eval(&x, &knobs, &mut o);
                    c.commit();
                    o[0]
                }).collect()
            };
            let apart = |amount: f64| {
                let (a, b) = (sound(amount, 0.0), sound(amount, 2.0));
                (a.iter().zip(&b).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / a.iter().map(|a| a * a).sum::<f64>()).sqrt()
            };
            let (off, on) = (apart(0.0), apart(1.0));
            println!("{kind} {jack}: 2 V change the sound by {off:.4} with the knob down, {on:.4} with it up");
            assert!(on > 0.1 && off < 0.02 * on, "{kind} {jack}: {off} {on}");
        }
    }
}

#[test]
fn a_filter_a_pot_and_a_diode_do_what_the_textbook_says() {
    let mut c = build("", r#"{"ref":"R","kind":"res","value":"10k","nodes":["in","o"]},{"ref":"C","kind":"cap","value":"10n","nodes":["o","0"]}"#).unwrap();
    let fc = 1.0 / (2.0 * PI * 1e4 * 1e-8);
    let y = run(&mut c, 192e3, &[], 19_200, |t| (2.0 * PI * fc * t).sin());
    let peak = y[10_000..].iter().fold(0.0f64, |a, b| a.max(b.abs()));
    assert!((peak - 0.5f64.sqrt()).abs() < 1e-3, "{peak}");
    let knob = r#"{"id":"k","min":0,"max":1,"default":0.5}"#;
    let mut c = build(knob, r#"{"ref":"P","kind":"pot","value":"100k","nodes":["in","o","0"],"knob":"k","end":0.001},{"ref":"RL","kind":"res","value":"1meg","nodes":["o","0"]}"#).unwrap();
    // the load pulls the middle of the pot down: 50k below in parallel with 1M
    let low = 1.0 / (1.0 / 50e3 + 1.0 / 1e6);
    let y = run(&mut c, 48e3, &[0.5], 3, |_| 10.0);
    assert!((y[2] - 10.0 * low / (low + 50e3)).abs() < 1e-5, "{}", y[2]);
    let mut c = build("", r#"{"ref":"R","kind":"res","value":"1k","nodes":["in","o"]},{"ref":"D","kind":"diode","value":"1N4148","nodes":["o","0"]}"#).unwrap();
    let v = run(&mut c, 48e3, &[], 20, |_| 5.0)[19];
    let i = 2.52e-9 * ((v / (1.752 * 0.0258649)).exp() - 1.0);
    assert!((i - (5.0 - v) / 1e3).abs() < 1e-7 && (0.6..0.75).contains(&v), "{v} V, {i} A");
}

#[test]
fn a_pnp_mirrors_an_npn() {
    let amp = |kind: &str, rail: &str| format!(r#"{{"ref":"RB","kind":"res","value":"470k","nodes":["in","b"]}},{{"ref":"Q","kind":"{kind}","value":"2N3904","nodes":["o","b","0"]}},{{"ref":"RC","kind":"res","value":"4.7k","nodes":["{rail}","o"]}}"#);
    let (mut n, mut p) = (build("", &amp("npn", "vp")).unwrap(), build("", &amp("pnp", "vn")).unwrap());
    let (a, b) = (run(&mut n, 48e3, &[], 400, |t| 3.0 + (600.0 * t).sin()), run(&mut p, 48e3, &[], 400, |t| -3.0 - (600.0 * t).sin()));
    assert!(a.iter().zip(&b).all(|(a, b)| (a + b).abs() < 1e-6) && a[100] > 0.1 && a[100] < 11.9, "{}", a[100]);
}

#[test]
fn an_lm3900_weighs_currents() {
    // out settles where the feedback resistor brings in- as much current as in+ gets: twice the resistor, half the current.
    // The mirror inside loses two base currents of 133
    let mut c = build("", r#"{"ref":"VN","kind":"volts","value":"0-15","nodes":["low"]},{"ref":"R1","kind":"res","value":"200k","nodes":["in","p"]},{"ref":"R2","kind":"res","value":"100k","nodes":["o","m"]},
        {"ref":"U","kind":"norton","value":"LM3900","nodes":["p","m","o","0","low"]},{"ref":"C","kind":"cap","value":"10p","nodes":["o","m"]}"#).unwrap();
    for drive in [-10.0, -5.0, 0.0] {
        let y = run(&mut c, 192e3, &[], 4000, |_| drive);
        let (diode, want) = (0.57, |d: f64| -15.0 + 0.57 + 0.5 * (drive + 15.0 - d) / (1.0 + 2.0 / 133.0));
        assert!((y[3999] - want(diode)).abs() < 0.08, "in {drive}: {} V, expected {}", y[3999], want(diode));
    }
    // more than the supply allows: it stops just short of it
    let y = run(&mut c, 192e3, &[], 4000, |_| 40.0);
    assert!((-1.5..0.0).contains(&y[3999]), "{}", y[3999]);
}

#[test]
fn a_ca3080_and_a_cd4069_keep_to_their_data_sheets() {
    let at = |c: &mut Circuit, n: &str| { let i = c.nodes().iter().position(|m| m == n).unwrap(); c.taps()[i] };
    let ota = |ohms: &str, load: &str| build("", &format!(r#"{{"ref":"VP","kind":"volts","value":"15","nodes":["top"]}},{{"ref":"VN","kind":"volts","value":"0-15","nodes":["low"]}},{{"ref":"RC","kind":"res","value":"{ohms}","nodes":["top","ctl"]}},
        {{"ref":"R1","kind":"res","value":"100k","nodes":["in","p"]}},{{"ref":"R2","kind":"res","value":"100","nodes":["p","0"]}},{{"ref":"RL","kind":"res","value":"{load}","nodes":["o","0"]}},
        {{"ref":"U","kind":"ota","value":"CA3080","nodes":["p","0","o","ctl","top","low"]}}"#)).unwrap();
    let y = |c: &mut Circuit, x: f64| run(c, 48e3, &[], 20, |_| x)[19];
    // typical at 500 uA: 9600 uS, 0.71 V on the control pin, 13.5 and -14.4 V without a load
    let mut c = ota("58.58k", "100");
    let gm = (y(&mut c, 1.0) - y(&mut c, -1.0)) / 100.0 / (2.0 * 100.0 / 100.1e3);
    assert!((9.4e-3..9.9e-3).contains(&gm), "{gm}");
    assert!((at(&mut c, "ctl") + 15.0 - 0.71).abs() < 0.005);
    let mut c = ota("58.58k", "10meg");
    let (up, down) = (y(&mut c, 400.0), y(&mut c, -400.0));
    assert!((13.3..13.6).contains(&up) && (-14.5..-14.2).contains(&down), "{up} {down}");
    // figure 27: 0.49 V at 0.1 uA
    let mut c = ota("295meg", "100");
    y(&mut c, 0.0);
    assert!((at(&mut c, "ctl") + 15.0 - 0.49).abs() < 0.015);
    // one inverter on 5 V: 1 mA with 0.4 V left over, either way, and it turns over at half the supply
    let gate = |input: &str, load: &str, to: &str| {
        let mut c = build("", &format!(r#"{{"ref":"VP","kind":"volts","value":"5","nodes":["top"]}},{{"ref":"VI","kind":"volts","value":"{input}","nodes":["g"]}},{{"ref":"VL","kind":"volts","value":"{to}","nodes":["l"]}},{{"ref":"R1","kind":"res","value":"1meg","nodes":["in","0"]}},
            {{"ref":"RL","kind":"res","value":"{load}","nodes":["o","l"]}},{{"ref":"U","kind":"inverter","value":"CD4069 5 V","nodes":["g","o","top","0"]}}"#)).unwrap();
        y(&mut c, 0.0)
    };
    let (low, high, middle) = (gate("5", "4.6k", "5"), gate("0", "4.6k", "0"), gate("2.5", "1meg", "0"));
    assert!((0.33..0.45).contains(&low) && (4.55..4.67).contains(&high) && (2.3..2.6).contains(&middle), "{low} {high} {middle}");
}

#[test]
fn an_lm13700_keeps_to_its_data_sheet() {
    // control current through a resistor, output into 100 ohm; typical values: 9600 uS and 500 uA at 500 uA, 1.23 V on the pin at 10 uA
    let half = |ohms: &str, load: &str| build("", &format!(r#"{{"ref":"VP","kind":"volts","value":"15","nodes":["top"]}},{{"ref":"VN","kind":"volts","value":"0-15","nodes":["low"]}},{{"ref":"RC","kind":"res","value":"{ohms}","nodes":["top","ctl"]}},
        {{"ref":"R1","kind":"res","value":"100k","nodes":["in","p"]}},{{"ref":"R2","kind":"res","value":"100","nodes":["p","0"]}},{{"ref":"RL","kind":"res","value":"{load}","nodes":["o","0"]}},
        {{"ref":"U","kind":"ota","value":"LM13700","nodes":["p","0","o","ctl","top","low"]}}"#)).unwrap();
    let mut c = half("57.14k", "100"); // 28.57 V / 57.14k = 500 uA
    let y = |c: &mut Circuit, x: f64| run(c, 48e3, &[], 20, |_| x)[19];
    let gm = (y(&mut c, 1.0) - y(&mut c, -1.0)) / 100.0 / (2.0 * 100.0 / 100.1e3);
    assert!((9.4e-3..9.9e-3).contains(&gm), "{gm}");
    let most = y(&mut c, 400.0) / 100.0;
    assert!((most - 500e-6).abs() < 5e-6, "{most}");
    // without a load it stops just short of the supplies
    let mut c = half("57.14k", "10meg");
    let (up, down) = (y(&mut c, 400.0), y(&mut c, -400.0));
    assert!((14.0..14.5).contains(&up) && (-14.5..-14.0).contains(&down), "{up} {down}");
    // the control pin
    let i = |c: &mut Circuit| { let v = run(c, 48e3, &[], 20, |_| 0.0); let at = c.nodes().iter().position(|n| n == "ctl").unwrap(); let _ = v; c.taps()[at] + 15.0 };
    let mut c = half("2.877meg", "100");
    assert!((i(&mut c) - 1.23).abs() < 0.01, "{}", i(&mut c));
}

#[test]
fn op_amps_keep_to_their_data_sheets() {
    let follower = |name: &str| build("", &format!(r#"{{"ref":"U1","kind":"opamp","value":"{name}","nodes":["in","o","o"]}},{{"ref":"R1","kind":"res","value":"10k","nodes":["o","0"]}}"#)).unwrap();
    // steepest slope after a jump of 8 V, in V/us
    for (name, want) in [("TL072", 13.0), ("NE5532", 9.0), ("UA741", 0.5), ("LM308 9 V", 0.3), ("UA741 9 V", 0.5)] {
        let sr = 20e6;
        let y = run(&mut follower(name), sr, &[], 1000, |t| if t > 1e-6 { 8.0 } else { 0.0 });
        let got = y.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max) * sr / 1e6;
        assert!((got / want - 1.0).abs() < 0.05, "{name}: {got} V/us");
    }
    // on one 9 V battery: 1 V from either end, also with the inputs volts apart, where the chip amplifies nothing
    for name in ["LM308 9 V", "UA741 9 V"] {
        let y = run(&mut follower(name), 192e3, &[], 3840, |t| 4.5 + 9.0 * (2.0 * PI * 200.0 * t).sin());
        let (top, low) = y[1920..].iter().fold((0.0f64, 9.0f64), |(a, b), v| (a.max(*v), b.min(*v)));
        assert!((top - 8.0).abs() < 0.1 && (low - 1.0).abs() < 0.1, "{name}: {low} to {top} V");
    }
    // TL072 on +-12 V: 1 V less than the upper supply, 2 V less than the lower. in+ is grounded, so nothing flips
    let parts = r#"{"ref":"R1","kind":"res","value":"10k","nodes":["in","m"]},{"ref":"R2","kind":"res","value":"100k","nodes":["m","o"]},{"ref":"U1","kind":"opamp","value":"TL072","nodes":["0","m","o"]}"#;
    let y = run(&mut build("", parts).unwrap(), 192e3, &[], 3840, |t| 5.0 * (2.0 * PI * 200.0 * t).sin());
    let (top, low) = y.iter().fold((0.0f64, 0.0f64), |(a, b), v| (a.max(*v), b.min(*v)));
    assert!((top - 11.0).abs() < 0.1 && (low + 10.0).abs() < 0.1, "{low} to {top} V");
    // with in+ nearer than 0.6 V to the lower supply the output jumps up, and comes back by itself; without a slice of a sample left unsolved
    let tri = |t: f64| -11.9 * (1.0 - (4.0 * (t * 100.0).fract() - 2.0).abs()).max(0.0);
    for (name, flips) in [("TL072", true), ("NE5532", false)] {
        let mut c = follower(name);
        let y = run(&mut c, 192e3, &[], 3840, tri);
        let mut seen = 0;
        for (i, y) in y.iter().enumerate() {
            let x = tri(i as f64 / 192e3);
            if (x + 11.4).abs() > 0.1 && tri((i as f64 - 1.0).max(0.0) / 192e3).max(x) < 0.0 || x > -9.0 {
                let want = if flips && x < -11.4 { 11.0 } else { x.max(if flips { -10.0 } else { -10.5 }) };
                seen += (flips && x < -11.4) as usize;
                assert!((y - want).abs() < 0.2, "{name} at {x} V gives {y}, not {want}");
            }
        }
        assert!(seen > 50 || !flips);
    }
}

/// A slow op-amp in a high-pass, hit by a saw: its output races one way at full speed, and the solver must not guess to and fro.
#[test]
fn a_slow_op_amp_follows_a_saw_cheaply() {
    let mut c = build("", r#"
        {"ref":"C1","kind":"cap","value":"33n","nodes":["in","a"]}, {"ref":"C2","kind":"cap","value":"33n","nodes":["a","b"]},
        {"ref":"R1","kind":"res","value":"68k","nodes":["b","0"]}, {"ref":"R2","kind":"res","value":"150k","nodes":["a","o"]},
        {"ref":"IC1","kind":"opamp","value":"UA741","nodes":["b","o","o"]}"#).unwrap();
    run(&mut c, 96e3, &[], 96_000, |t| 5.0 - 10.0 * (440.0 * t).fract());
    let passes = c.passes as f64 / 96e3;
    println!("{passes:.2} passes per sample, {} cut up", c.cut);
    assert!(passes < 2.5 && c.cut == 0 && c.failures() == 0, "{passes} passes, {} cut up", c.cut);
}

#[test]
fn an_oscillator_starts_although_it_never_rests() {
    // the Bass++ drum's shell runs freely; at pitch 0 it stands still until a hit
    for (pitch, low, high) in [(0.0, 0.0, 0.0), (0.05, 70.0, 80.0), (0.17, 150.0, 1e3), (0.43, 1.2e3, 1.26e3), (0.8, 2.7e3, 2.9e3), (1.0, 5.2e3, 5.7e3)] {
        let mut s = blocks::spec("basspp").unwrap();
        s.knobs.iter_mut().find(|k| k.id == "pitch").unwrap().default = pitch;
        let mut c = Circuit::build(&s, &Default::default()).unwrap();
        c.prepare(192e3);
        let (at, k, mut o) = (c.nodes().iter().position(|n| n == "vco").unwrap(), s.knobs.iter().map(|k| k.default).collect::<Vec<_>>(), [0.0]);
        let v: Vec<f64> = (0..57_600).map(|_| { c.eval(&[0.0, 0.0], &k, &mut o); c.commit(); c.taps()[at] }).collect();
        let hz = v.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f64 / 0.3;
        assert!((low..=high).contains(&hz) && c.failures() == 0, "pitch {pitch}: {hz} Hz");
    }
}

#[test]
fn an_oscillator_turns_between_samples() {
    // every cycle as long as the last one, although no turn falls on a sample, and without much work
    let s = blocks::spec("basspp").unwrap();
    for (pitch, most_off, most_passes) in [(0.05, 0.05, 1.3), (0.3, 0.02, 1.6), (0.6, 0.05, 2.2)] {
        let mut c = Circuit::build(&s, &Default::default()).unwrap();
        c.prepare(192e3);
        let k: Vec<f64> = s.knobs.iter().map(|k| match k.id.as_str() { "pitch" => pitch, "sweep" => 0.0, _ => k.default }).collect();
        let (at, mut o, mut last, mut up) = (c.nodes().iter().position(|n| n == "vco").unwrap(), [0.0], 0.0, vec![]);
        for i in 0..96_000 {
            c.eval(&[0.0, 0.0], &k, &mut o);
            c.commit();
            let v = c.taps()[at];
            if last < 0.0 && v >= 0.0 {
                up.push(i as f64 - v / (v - last));
            }
            last = v;
        }
        let long: Vec<f64> = up.windows(2).skip(up.len() / 5).map(|w| w[1] - w[0]).collect();
        let off = (long.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f64>() / (long.len() - 1) as f64 / 6.0).sqrt();
        let passes = c.passes as f64 / 96e3;
        println!("pitch {pitch}: turns off by {off:.4} samples, {passes:.2} passes per sample");
        assert!(long.len() > 20 && off < most_off && passes < most_passes && c.failures() == 0, "pitch {pitch}: {off} samples, {passes} passes");
    }
}

#[test]
fn a_hit_makes_no_false_turns() {
    // while the pitch races up, no half cycle may be much shorter than the ones around it, wherever in its cycle the hit finds the oscillator
    let s = blocks::spec("basspp").unwrap();
    std::thread::scope(|t| for (n, sr) in (0..12).flat_map(|n| [(n, 96e3), (n, 192e3)]) {
        let s = &s;
        t.spawn(move || for (pitch, shortest) in [(0.05, 0.31e-3), (0.5, 0.21e-3), (0.9, 0.05e-3)] {
            let mut c = Circuit::build(s, &Default::default()).unwrap();
            c.prepare(sr);
            let k: Vec<f64> = s.knobs.iter().map(|k| match k.id.as_str() { "pitch" => pitch, "sweep" => if pitch < 0.1 { 1.0 } else { 0.5 }, "decay" => 0.4, _ => k.default }).collect();
            let at = c.nodes().iter().position(|n| n == "p1").unwrap();
            let hit = (sr * (0.03 + 0.0012 * n as f64)) as usize;
            let (mut o, mut last, mut turned, mut turns) = ([0.0], 0.0, 0, 0);
            for i in 0..hit + (0.08 * sr) as usize {
                c.eval(&[if i >= hit { 5.0 } else { 0.0 }, 0.0], &k, &mut o);
                c.commit();
                let v = c.taps()[at];
                if v * last < 0.0 {
                    let long = (i - turned) as f64 / sr;
                    assert!(long > shortest || i < 2000, "pitch {pitch}, hit {n}, {sr} Hz: a half cycle of {long} s, {} samples after the hit", i as i64 - hit as i64);
                    (turned, turns) = (i, turns + 1);
                }
                last = v;
            }
            assert!(turns > 50 && c.failures() == 0, "{turns}");
        });
    });
}

#[test]
fn a_hit_during_a_turn_keeps_its_height() {
    // the trigger input's capacitor passes the 5 V of a hit on, never more, even if the oscillator turns in the next sample
    let mut s = blocks::spec("basspp").unwrap();
    s.knobs.iter_mut().filter(|k| k.id == "pitch").for_each(|k| k.default = 0.5); // some 25 samples from turn to turn at 48 kHz * 4
    let k: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
    let mut c = Circuit::build(&s, &Default::default()).unwrap();
    c.prepare(192e3);
    let at = c.nodes().iter().position(|n| n == "tp").unwrap();
    let (mut o, mut most, mut hits) = ([0.0], 0.0f64, 0);
    for i in 0..200_000 {
        let on = i > 4000 && i % 997 < 400;
        hits += (on && i % 997 == 0) as usize;
        c.eval(&[if on { 5.0 } else { 0.0 }, 0.0], &k, &mut o);
        c.commit();
        most = most.max(c.taps()[at]);
    }
    println!("{hits} hits, at most {most:.3} V behind the capacitor");
    assert!(hits > 150 && most < 5.02 && c.failures() == 0, "{most} V");
}

/// The 18 finished amplifier stages in the 12AX7's data sheet (Tung-Sol, 1954): plate and load resistor, then for 90, 180 and 300 V the cathode's resistor, the
/// gain at 2 V rms out, and the volts out at 5 % distortion. Its curves were fitted together with these, so this shows that the engine solves what was fitted.
#[test]
fn a_12ax7_does_what_its_table_of_stages_says() {
    let table: [(f64, f64, [(f64, f64, f64); 3]); 6] = [
        (0.10, 0.10, [(1700.0, 31.0, 5.0), (1000.0, 40.0, 15.0), (760.0, 43.0, 30.0)]), (0.10, 0.24, [(2000.0, 38.0, 6.9), (1100.0, 46.0, 20.0), (900.0, 50.0, 40.0)]),
        (0.24, 0.24, [(3500.0, 43.0, 6.5), (2000.0, 54.0, 18.0), (1600.0, 58.0, 37.0)]), (0.24, 0.51, [(3900.0, 49.0, 8.6), (2300.0, 59.0, 24.0), (1800.0, 64.0, 47.0)]),
        (0.51, 0.51, [(7100.0, 50.0, 7.4), (4300.0, 62.0, 19.0), (3100.0, 66.0, 39.0)]), (0.51, 1.0, [(7800.0, 53.0, 9.1), (4800.0, 64.0, 24.0), (3600.0, 69.0, 46.0)]),
    ];
    let (mut gains, mut bends) = (vec![], vec![]);
    for (rp, rl, cols) in table {
        for (volts, (rk, gain, loud)) in [90.0, 180.0, 300.0].into_iter().zip(cols) {
            // volts rms at the load and how much of it is not the 1 kHz put in
            let out = |a: f64| {
                let mut c = build("", &format!(r#"{{"ref":"HT","kind":"volts","value":"{volts}","nodes":["ht"]}},{{"ref":"R1","kind":"res","value":"{rp}Meg","nodes":["ht","p"]}},
                    {{"ref":"V1","kind":"triode","value":"12AX7","nodes":["p","in","k"]}},{{"ref":"R2","kind":"res","value":"{rk}","nodes":["k","0"]}},{{"ref":"C1","kind":"cap","value":"1000u","nodes":["k","0"]}},
                    {{"ref":"C2","kind":"cap","value":"10u","nodes":["p","o"]}},{{"ref":"R3","kind":"res","value":"{rl}Meg","nodes":["o","0"]}}"#)).unwrap();
                let y = run(&mut c, 96e3, &[], 96 * 20, |t| a * (2.0 * std::f64::consts::PI * 1e3 * t).sin());
                assert_eq!(c.failures(), 0);
                let y = &y[96 * 10..];
                let one = harmonic(y, 96e3, 1e3);
                (one / 2f64.sqrt(), (2..12).map(|n| harmonic(y, 96e3, 1e3 * n as f64).powi(2)).sum::<f64>().sqrt() / one)
            };
            let reach = |volts: f64| (0..4).fold(volts * 2f64.sqrt() / gain, |a, _| a * volts / out(a).0);
            let (g, d) = (2.0 * 2f64.sqrt() / reach(2.0), out(reach(loud)).1);
            println!("{rp}/{rl} M at {volts} V: gain {g:.1}, sheet {gain}; {:.1} % distortion at {loud} V rms, sheet 5", 100.0 * d);
            gains.push(g / gain - 1.0);
            bends.push(d);
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    println!("gain {:+.1} % on average; distortion {:.1} %", 100.0 * mean(&gains), 100.0 * mean(&bends));
    assert!(gains.iter().all(|g| g.abs() < 0.13) && mean(&gains).abs() < 0.06);
    assert!(bends.iter().all(|d| (0.02..0.06).contains(d)) && (0.03..0.05).contains(&mean(&bends)));
}

/// Loud and deep, the iron of the tube box's transformer is full and the wave caves in; the same loudness two octaves up passes.
#[test]
fn a_transformer_chokes_on_loud_bass() {
    let s = blocks::spec("tubebox").unwrap();
    let mut knobs: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
    knobs[1] = 0.65;
    let bent = |f: f64| {
        let mut c = Circuit::build(&s, &Default::default()).unwrap();
        let y = run(&mut c, 96e3, &knobs, 48_000, |t| 5.0 * (2.0 * std::f64::consts::PI * f * t).sin());
        let y = &y[24_000..];
        (2..9).map(|n| harmonic(y, 96e3, f * n as f64).powi(2)).sum::<f64>().sqrt() / harmonic(y, 96e3, f)
    };
    let (low, high) = (bent(24.0), bent(96.0));
    println!("bent: {:.1} % at 24 Hz, {:.1} % at 96 Hz", 100.0 * low, 100.0 * high);
    assert!(low > 1.5 * high);
}

#[test]
fn circuits_survive_full_scale_jumps_on_every_control() {
    let mut bad = 0;
    for kind in ["arp2600_env", "tube_vco", "tube_vcf", "tube_vca", "tubebox", "synthex_vcf", "acid_filter", "growler_parts", "growler_euro", "acid_bassline", "paired_ladder", "chip_vco", "ladder", "brass_filter", "vactrol_vcf", "diode_chain", "wavefolder", "monotropa", "gritty_multi", "basspp", "fuzz4", "opdist", "filtdist", "trisine", "ringmod", "gritty_twin", "lowpass_gate", "resonators", "buzzy_filter", "rackdelay", "echo3205", "echo3005", "tapedeck", "tapeloop", "west_folder", "vco555", "prism", "metalizer", "punchy_filter", "chip_vcf", "precision_adsr"] {
        let s = blocks::spec(kind).unwrap();
        for sr in [176.4e3, 384e3] {
            let mut c = Circuit::build(&s, &Default::default()).unwrap();
            c.prepare(sr);
            let mut seed = 1u64;
            let mut rnd = |a: f64, b: f64| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                a + (b - a) * (seed >> 33) as f64 / (1u64 << 31) as f64
            };
            let mut worst = 0.0f64;
            let (mut o, mut k): (_, Vec<f64>) = (vec![0.0; s.outputs.len()], s.knobs.iter().map(|k| k.default).collect());
            for n in 0..10_000 {
                if n % 100 == 0 {
                    k.iter_mut().zip(&s.knobs).for_each(|(v, k)| *v = k.from_unit(rnd(0.0, 1.0)));
                }
                let x: Vec<f64> = s.inputs.iter().map(|p| if p.signal == "audio" { rnd(-10.0, 10.0) } else { rnd(-5.0, 5.0) }).collect();
                c.eval(&x, &k, &mut o);
                c.commit();
                worst = worst.max(o[0].abs());
                assert!(o[0].is_finite());
            }
            println!("{kind} at {sr}: {} of 10000 unsolved, {} cut up, {:.1} passes, peak {worst:.2} V", c.failures(), c.cut, c.passes as f64 / 1e4);
            // a transformer fed from 280 V gives more than op-amps on 15 V
            bad += c.failures() + (worst > if kind == "tubebox" || kind == "tube_vca" { 35.0 } else if ["paired_ladder", "ladder", "diode_chain", "wavefolder", "gritty_multi", "basspp", "fuzz4", "opdist", "filtdist", "trisine", "ringmod", "gritty_twin", "lowpass_gate", "resonators", "buzzy_filter", "rackdelay", "echo3205", "echo3005", "tapedeck", "tapeloop", "west_folder", "vco555", "prism", "metalizer", "punchy_filter", "chip_vcf", "precision_adsr"].contains(&kind) { 14.2 } else { 11.2 } + if kind == "ringmod" { 2.0 } else { 0.0 }) as u64; // its output capacitor's own voltage comes on top
        }
    }
    assert_eq!(bad, 0);
}

#[test]
fn other_parts_change_the_sound_without_a_jump() {
    let patch = |bom: &[(&str, &str)]| Patch {
        blocks: vec![
            Instance { id: "o".into(), kind: "vco".into(), knobs: [("f0".to_string(), 110.0)].into(), bom: Default::default(), ..Default::default() },
            Instance { id: "f".into(), kind: "acid_filter".into(), knobs: Default::default(), bom: bom.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), ..Default::default() },
            Instance { id: "out".into(), kind: "out".into(), knobs: Default::default(), bom: Default::default(), ..Default::default() },
        ],
        cables: [("o.saw", "f.in"), ("f.out", "out.in")].map(|(a, b)| Cable { from: a.into(), to: b.into(), amount: 1.0 }).into(),
    };
    let mut old = Engine::build(&patch(&[]), 48e3, 4).unwrap();
    let a: Vec<f64> = (0..9600).map(|_| old.process()).collect();
    let mut new = Engine::build(&patch(&[("C18", "180n"), ("C26", "330n")]), 48e3, 4).unwrap();
    assert!(new.adopt(&mut old));
    let b: Vec<f64> = (0..9600).map(|_| new.process()).collect();
    let steep = a[4800..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max);
    assert!((b[0] - a[9599]).abs() < 1.5 * steep, "jump {}", b[0] - a[9599]);
    let rms = |v: &[f64]| (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt();
    assert!((rms(&b[4800..]) / rms(&a[4800..]) - 1.0).abs() > 0.05, "the new parts are not in use");
    assert!(!new.taps(1).is_empty() && new.taps(0).is_empty());
    let e = |bom: &[(&str, &str)]| Engine::build(&patch(bom), 48e3, 4).err().unwrap();
    assert!(e(&[("C99", "1n")]).contains("C99") && e(&[("C18", "many")]).contains("C18") && e(&[("Q13", "BC999")]).contains("BC999"));
}

#[test]
fn a_resistor_of_1m_is_a_megohm() {
    use circuit_engine::circuit::{ohms, value};
    assert_eq!(["1M", "2.2 M", "1Meg", "1meg", "47k", "10m"].map(|s| ohms(s).unwrap()), [1e6, 2.2e6, 1e6, 1e6, 47e3, 0.01]);
    assert_eq!(value("1M"), Some(1e-3)); // in formulas as in SPICE
}

#[test]
fn bad_circuits_are_refused_with_a_reason() {
    let why = |k: &str, p: &str| build(k, p).err().unwrap_or_default();
    let r = r#"{"ref":"R","kind":"res","value":"1k","nodes":["in","o"]}"#;
    assert!(why("", r#"{"ref":"C1","kind":"cap","value":"1n","nodes":["in"]}"#).contains("C1: cap takes 2 nodes"));
    assert!(why("", &format!(r#"{r},{r}"#)).contains("two parts"));
    assert!(why("", &format!(r#"{r},{{"ref":"B","kind":"volts","value":"2*nowhere","nodes":["x"]}}"#)).contains("nowhere"));
    assert!(why("", &format!(r#"{r},{{"ref":"B","kind":"volts","value":"2*(in","nodes":["x"]}}"#)).contains("expected ')'"));
    assert!(why("", &format!(r#"{r},{{"ref":"B","kind":"volts","value":"1","nodes":["vp"]}}"#)).contains("vp"));
    assert!(why("", &format!(r#"{r},{{"ref":"P","kind":"pot","value":"1k","nodes":["in","o","0"]}}"#)).contains("needs a knob"));
    assert!(!why("", r#"{"ref":"I","kind":"amps","value":"1m","nodes":["o","0"]}"#).is_empty(), "a node with nothing that sets its voltage");
}

#[test]
fn every_knob_corner_and_swapped_part_has_a_resting_point() {
    for kind in ["arp2600_env", "tube_vco", "tube_vcf", "tube_vca", "tubebox", "synthex_vcf", "acid_filter", "growler_parts", "growler_euro", "acid_bassline", "paired_ladder", "chip_vco", "ladder", "brass_filter", "vactrol_vcf", "diode_chain", "wavefolder", "monotropa", "gritty_multi", "basspp", "fuzz4", "opdist", "filtdist", "trisine", "ringmod", "gritty_twin", "lowpass_gate", "resonators", "buzzy_filter", "rackdelay", "echo3205", "echo3005", "tapedeck", "tapeloop", "west_folder", "vco555", "prism", "metalizer", "punchy_filter", "chip_vcf", "precision_adsr"] {
        let s = blocks::spec(kind).unwrap();
        // an oscillator takes a tenth of a second to start, hence side by side
        std::thread::scope(|threads| for t in 0..8 {
            let s = &s;
            threads.spawn(move || {
                for corner in (t..1 << s.knobs.len().min(6)).step_by(8) {
                    let mut s = s.clone();
                    s.knobs.iter_mut().enumerate().for_each(|(i, k)| k.default = if corner >> i & 1 == 1 { k.max } else { k.min });
                    if let Err(e) = Circuit::build(&s, &Default::default()) { panic!("{kind} corner {corner:b}: {e}") }
                }
                for p in s.parts.iter().filter(|p| p.kind == "res" || p.kind == "cap").skip(t).step_by(8) {
                    for k in [0.1, 10.0] {
                        let v = circuit_engine::circuit::expr::value(&p.value).unwrap() * k;
                        if let Err(e) = Circuit::build(s, &[(p.id.clone(), format!("{v:e}"))].into()) { panic!("{kind} {} = {v:e}: {e}", p.id) }
                    }
                }
            });
        });
    }
}

/// A delay chip in its data sheet's test circuit, 100k at both outputs, mixed evenly.
fn delay_chip(value: &str, supply: f64, bias: f64, khz: f64, shake: f64) -> Circuit {
    build("", &format!(r#"{{"ref": "B", "kind": "volts", "value": "{bias}+in", "nodes": ["i"]}}, {{"ref": "T", "kind": "volts", "value": "{supply}", "nodes": ["g"]}},
        {{"ref": "K", "kind": "volts", "value": "{khz}", "nodes": ["ck"]}}, {{"ref": "J", "kind": "volts", "value": "{shake}", "nodes": ["jit"]}},
        {{"ref": "IC1", "kind": "bbd", "value": "{value}", "nodes": ["i", "o1", "o2", "g", "ck", "jit"]}},
        {{"ref": "R1", "kind": "res", "value": "100k", "nodes": ["o1", "g"]}}, {{"ref": "R2", "kind": "res", "value": "100k", "nodes": ["o2", "g"]}},
        {{"ref": "M", "kind": "volts", "value": "0.5*(o1+o2)-g", "nodes": ["o"]}}"#)).unwrap()
}
/// Strength of the harmonics of `f` in `y` (whole periods of it), as peak volts
fn harmonic(y: &[f64], sr: f64, f: f64) -> f64 {
    let (mut a, mut b) = (0.0, 0.0);
    for (i, y) in y.iter().enumerate() {
        let (s, c) = (std::f64::consts::TAU * f * i as f64 / sr).sin_cos();
        a += y * s;
        b += y * c;
    }
    2.0 * a.hypot(b) / y.len() as f64
}

#[test]
fn delay_chips_keep_to_their_data_sheets() {
    let sr = 768e3; // far above the chip, to see the chip alone
    let tone = |c: &mut Circuit, f: f64, rms: f64| {
        let n = (0.3 * sr) as usize;
        run(c, sr, &[], 2 * n, |t| rms * 2f64.sqrt() * (std::f64::consts::TAU * f * t).sin())[n..].to_vec()
    };
    let gain = |y: &[f64], f: f64, rms: f64| 20.0 * (harmonic(y, sr, f) / (rms * 2f64.sqrt())).log10();
    let thd = |y: &[f64], f: f64| (2..6).map(|k| harmonic(y, sr, k as f64 * f).powi(2)).sum::<f64>().sqrt() / harmonic(y, sr, f);
    // MN3005: gain against frequency at three clocks
    for (khz, f, want) in [(10.0, 100.0, 1.15), (10.0, 1000.0, 0.85), (10.0, 2000.0, 0.0), (10.0, 4500.0, -2.9), (40.0, 1000.0, 1.15), (40.0, 10e3, -0.9), (100.0, 10e3, 0.8), (100.0, 40e3, -2.5)] {
        let y = tone(&mut delay_chip("MN3005", 0.0, -8.1, khz, 0.0), f, 0.775);
        let g = gain(&y, f, 0.775);
        eprintln!("MN3005 {khz} kHz, {f} Hz: {g:.2} dB, curve {want}");
        assert!((g - want).abs() < 0.7);
    }
    for (value, bias, rms, lo, hi) in [("MN3005", -8.1, 0.45, 0.001, 0.003), ("MN3005", -8.1, 1.0, 0.0025, 0.005), ("MN3005", -8.1, 1.5, 0.004, 0.012), ("MN3005", -9.5, 0.775, 0.006, 0.025),
        ("MN3007", -7.9, 0.78, 0.002, 0.007), ("MN3007", -7.9, 1.9, 0.01, 0.045), ("MN3205", 2.5, 0.25, 0.006, 0.01), ("MN3205", 2.5, 0.36, 0.008, 0.025)] {
        let d = thd(&tone(&mut delay_chip(value, 0.0, bias, 40.0, 0.0), 1000.0, rms), 1000.0);
        eprintln!("{value} at {bias} V, {rms} V: {:.2} %", 100.0 * d);
        assert!(d > lo && d < hi);
    }
    // a step arrives after 2048 clock periods, whatever the sample rate
    for (rate, khz) in [(48e3, 10.0), (48e3, 100.0), (192e3, 23.0)] {
        let mut c = delay_chip("MN3005", 0.0, -8.1, khz, 0.0);
        let y = run(&mut c, rate, &[], (0.4 * rate) as usize, |t| if t >= 0.05 { 1.0 } else { 0.0 });
        let half = 0.5 * (y[0] + y[y.len() - 1]);
        let at = y.iter().position(|y| *y > half).unwrap() as f64 / rate - 0.05;
        eprintln!("{khz} kHz: {:.3} ms", 1e3 * at);
        assert!((at - 2.048 / khz).abs() < 1e-3 / khz + 2.0 / rate);
    }
    // silence: S/N at 100 kHz through roughly the ear's bandwidth
    for (value, bias, full, want) in [("MN3005", -8.1, 1.0, 75.0), ("MN3007", -7.9, 1.5, 80.0), ("MN3205", 2.5, 0.36, 60.0)] {
        let y = run(&mut delay_chip(value, 0.0, bias, 100.0, 0.0), sr, &[], 400_000, |_| 0.0);
        let (mean, k) = (y.iter().sum::<f64>() / y.len() as f64, 1.0 - (-std::f64::consts::TAU * 9e3 / sr).exp());
        let (mut low, mut e) = (0.0, 0.0);
        for y in &y {
            low += k * (y - mean - low);
            e += low * low;
        }
        let snr = 20.0 * (full / (e / y.len() as f64).sqrt()).log10();
        eprintln!("{value}: S/N {snr:.1} dB, data sheet {want}");
        assert!((snr - want).abs() < 3.0);
    }
}
