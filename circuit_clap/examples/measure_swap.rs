//! cargo run --release --example measure_swap [kind ...]    measures every block in swap/roles.json and writes swap/measured.json
//! With names: prints these only and writes nothing. Run it again after changing such a circuit.
//!
//! Tables run over a knob's whole travel in even steps. Filters: the cutoff is where the resonance peaks, a frequency that means the same for filters of any
//! steepness; how high the peak is; how far a control input moves it, in octaves per volt. Oscillators: Hz at 0 V, octaves per volt, pulse width.
//! Envelopes: seconds to 90 % of the top, and to 37 % of the way down. Echoes: seconds to the first repeat. All: loudness of each output.
use circuit_engine::{block::{Block, BlockSpec}, blocks, circuit::{bank::bank, Circuit}};
use serde_json::{json, Map, Value};
use std::f64::consts::TAU;

const SR: f64 = 96e3;
const N: usize = 48_000; // one period of the test signal: 0.5 s

struct Rig { spec: BlockSpec, knobs: Vec<f64> }
impl Rig {
    fn new(kind: &str, role: &Value) -> Rig {
        let spec = blocks::spec(kind).unwrap_or_else(|| panic!("{kind}?"));
        let knobs = spec.knobs.iter().map(|k| role["measure"][&k.id].as_f64().or(role["set"][&k.id].as_f64()).unwrap_or(k.default)).collect();
        Rig { spec, knobs }
    }
    fn knob(&self, id: &str) -> usize { self.spec.knobs.iter().position(|k| k.id == id).unwrap_or_else(|| panic!("{}: no knob {id}", self.spec.kind)) }
    fn jack(&self, id: &str) -> usize { self.spec.inputs.iter().position(|k| k.id == id).unwrap_or_else(|| panic!("{}: no input {id}", self.spec.kind)) }
    fn out(&self, id: &str) -> usize { self.spec.outputs.iter().position(|k| k.id == id).unwrap_or_else(|| panic!("{}: no output {id}", self.spec.kind)) }
    /// With a knob at a part of its travel.
    fn at(&self, id: &str, unit: f64) -> Rig { let mut r = Rig { spec: self.spec.clone(), knobs: self.knobs.clone() }; let i = self.knob(id); r.knobs[i] = self.spec.knobs[i].from_unit(unit); r }
    fn to(&self, id: &str, v: f64) -> Rig { let mut r = Rig { spec: self.spec.clone(), knobs: self.knobs.clone() }; let i = self.knob(id); r.knobs[i] = v; r }
    /// Eight settings at a time, where the block is a circuit: they share the solver's lanes and cost little more than one.
    fn run_all(jobs: &[(&Rig, Box<dyn Fn(&str, f64) -> f64 + '_>)], sr: f64, n: usize, out: usize) -> Vec<Vec<f64>> {
        let spec = &jobs[0].0.spec;
        if Circuit::build(spec, &Default::default()).is_err() || spec.parts.is_empty() {
            return jobs.iter().map(|(r, f)| r.run(sr, n, out, f)).collect();
        }
        jobs.chunks(8).flat_map(|some| {
            let lane = |l: usize| &some[l.min(some.len() - 1)];
            let mut b = bank((0..8).map(|_| { let mut c = Circuit::build(spec, &Default::default()).unwrap(); c.prepare(sr); c }).collect());
            let knobs: Vec<f64> = (0..8).flat_map(|l| lane(l).0.knobs.clone()).collect();
            let (no, mut y) = (spec.outputs.len(), vec![0.0; 8 * spec.outputs.len()]);
            let mut all = vec![Vec::with_capacity(n); some.len()];
            for i in 0..n {
                let t = i as f64 / sr;
                let mut x = Vec::with_capacity(8 * spec.inputs.len());
                for l in 0..8 { x.extend(spec.inputs.iter().map(|p| if l < some.len() { lane(l).1(&p.id, t) } else { 0.0 })) }
                b.eval(&x, &knobs, &mut y);
                b.commit();
                all.iter_mut().enumerate().for_each(|(l, a)| a.push(y[l * no + out]));
            }
            all
        }).collect()
    }
    fn run(&self, sr: f64, n: usize, out: usize, input: &dyn Fn(&str, f64) -> f64) -> Vec<f64> {
        let mut b = blocks::create(&self.spec.kind, &Default::default()).unwrap();
        b.prepare(sr);
        let mut y = vec![0.0; self.spec.outputs.len()];
        (0..n).map(|i| {
            let x: Vec<f64> = self.spec.inputs.iter().map(|p| input(&p.id, i as f64 / sr)).collect();
            b.eval(&x, &self.knobs, &mut y);
            b.commit();
            y[out]
        }).collect()
    }
}
fn split(s: &str) -> (&str, Option<&str>) { s.split_once(':').map_or((s, None), |(a, b)| (a, Some(b))) }
fn rms(y: &[f64]) -> f64 { let m = y.iter().sum::<f64>() / y.len() as f64; (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / y.len() as f64).sqrt() }
fn saw(t: f64) -> f64 { 2.0 * (t * 110.0).fract() - 1.0 }
fn round(v: f64) -> f64 { if v.abs() < 1e-9 || !v.is_finite() { return 0.0 } let p = 10f64.powf(3.0 - v.abs().log10().floor()); (v * p).round() / p }

/// Gain at tones a tenth of an octave apart, from a quiet signal that holds all of them. Played both ways up: half the difference is free of
/// everything that drifts by itself.
fn curves(rigs: &[(Rig, Vec<(usize, f64)>)], audio: usize, out: usize, amp: Option<usize>) -> Vec<Vec<(f64, f64)>> {
    let mut bins: Vec<usize> = (0..103).map(|i| (16.0 * 2f64.powf(0.1 * i as f64) * N as f64 / SR).round() as usize).collect();
    bins.dedup();
    let table: Vec<f64> = (0..N).map(|i| bins.iter().enumerate().map(|(j, b)| (TAU * ((b * i % N) as f64 / N as f64 + 0.618 * (j * j) as f64)).sin()).sum::<f64>() * 0.004).collect();
    let jobs: Vec<(&Rig, Box<dyn Fn(&str, f64) -> f64>)> = rigs.iter().flat_map(|(r, cv)| [1.0, -1.0].map(|sign| (r, Box::new({
        let table = &table;
        move |p: &str, t: f64| {
            let id = |i: usize| r.spec.inputs[i].id.as_str();
            if p == id(audio) { sign * table[(t * SR).round() as usize % N] } else if amp.is_some_and(|a| p == id(a)) { 5.0 } else { cv.iter().find(|c| id(c.0) == p).map_or(0.0, |c| c.1) }
        }
    }) as Box<dyn Fn(&str, f64) -> f64>))).collect();
    let all = Rig::run_all(&jobs, SR, 2 * N, out);
    let wave: Vec<(f64, f64)> = (0..N).map(|i| { let w = TAU * i as f64 / N as f64; (w.cos(), w.sin()) }).collect();
    all.chunks(2).map(|y| bins.iter().map(|b| {
        let (c, s) = (0..N).fold((0.0, 0.0), |(c, s), i| { let (v, w) = (0.5 * (y[0][N + i] - y[1][N + i]), wave[b * i % N]); (c + v * w.0, s + v * w.1) });
        (*b as f64 * SR / N as f64, 2.0 * f64::hypot(c, s) / N as f64 / 0.004)
    }).collect()).collect()
}
/// Frequency and height of the top, in Hz and dB over the lows an octave and more below it.
fn top(c: &[(f64, f64)]) -> (f64, f64) {
    let i = (0..c.len()).max_by(|a, b| c[*a].1.total_cmp(&c[*b].1)).unwrap();
    let low = c[i.saturating_sub(15)].1;
    if i == 0 || i == c.len() - 1 { return (0.0, 0.0) } // the peak is outside what can be measured
    let [a, b, d] = [c[i - 1], c[i], c[i + 1]].map(|p| p.1.max(1e-12).ln());
    let part = 0.5 * (a - d) / (a - 2.0 * b + d);
    (c[i].0 * (c[i + 1].0 / c[i].0).powf(part), 20.0 * (c[i].1 / low).log10())
}

fn filter(kind: &str, role: &Value) -> Value {
    let r = Rig::new(kind, role);
    let k = |w: &str| role["knobs"][w].as_str().unwrap();
    let (cut, res) = (k("cutoff"), k("resonance"));
    let audio = r.jack(split(role["audio"][0].as_str().unwrap()).0);
    let amp = role["amp"].as_str().map(|a| r.jack(a));
    // the low-pass, or what a filter without one has
    let name = if role["out"]["lp"].is_string() { "lp" } else { "bp" };
    let lp = r.out(role["out"][name].as_str().unwrap().split('=').next().unwrap());
    let tops = |rigs: Vec<(Rig, Vec<(usize, f64)>)>| curves(&rigs, audio, lp, amp).iter().map(|c| top(c)).collect::<Vec<_>>();
    let quiet = |r: Rig| (r, vec![]);
    let nearest = |hz: f64, all: &[f64]| (0..all.len()).filter(|i| all[*i] > 0.0).min_by_key(|i| ((all[*i] / hz).ln().abs() * 1e6) as i64).unwrap() as f64 / (all.len() - 1) as f64;
    let rough: Vec<f64> = tops((0..=16).map(|i| quiet(r.at(res, 0.6).at(cut, i as f64 / 16.0))).collect()).iter().map(|t| t.0).collect();
    let mid = nearest(800.0, &rough);
    // does it ring on by itself after a click? A click upside down is subtracted, so that drift does not count
    let settings: Vec<Rig> = (0..=16).map(|i| r.at(cut, mid).at(res, i as f64 / 16.0)).collect();
    let clicks: Vec<(&Rig, Box<dyn Fn(&str, f64) -> f64>)> = settings.iter().flat_map(|r| [1.0, -1.0].map(|sign| (r, Box::new(move |p: &str, t: f64| if t < 1e-3 && p == r.spec.inputs[audio].id { 0.2 * sign } else if amp.is_some_and(|a| p == r.spec.inputs[a].id) { 5.0 } else { 0.0 }) as Box<dyn Fn(&str, f64) -> f64>))).collect();
    let after = Rig::run_all(&clicks, SR, N, lp);
    let mut peaks: Vec<f64> = tops(settings.iter().map(|q| quiet(q.at(cut, mid))).collect()).iter().zip(after.chunks(2)).map(|(t, y)| {
        let y: Vec<f64> = y[0].iter().zip(&y[1]).map(|(a, b)| 0.5 * (a - b)).collect();
        let (early, late) = (rms(&y[N / 4..N / 2]), rms(&y[N * 3 / 4..]));
        if (late > 0.5 * early && late > 1e-4) || t.1 > 35.0 { 60.0 } else { t.1.max(0.0) }
    }).collect();
    if let Some(i) = peaks.iter().position(|p| *p == 60.0) { peaks[i..].fill(60.0) }
    let best = (0..17).filter(|i| peaks[*i] < 20.0).max_by(|a, b| peaks[*a].total_cmp(&peaks[*b])).unwrap_or(0);
    let sharp = r.at(res, best as f64 / 16.0);
    let cutoff: Vec<f64> = tops((0..=32).map(|i| quiet(sharp.at(cut, i as f64 / 32.0))).collect()).iter().map(|t| t.0).collect();
    // 0 = out of reach: where the filter is shut or beyond hearing, the top of the curve is something else
    let mut cutoff = cutoff;
    if std::env::var("RAW").is_ok() { eprintln!("{kind}: rough {rough:.0?}\npeaks {peaks:.1?}, best {best}\ncutoff {cutoff:.0?}"); let c = curves(&[quiet(sharp.at(cut, 0.5))], audio, lp, amp); eprintln!("{}", c[0].iter().step_by(4).map(|p| format!("{:.0}:{:.1}", p.0, 20.0 * p.1.log10())).collect::<Vec<_>>().join(" ")) }
    let end = (0..33).max_by(|a, b| cutoff[*a].total_cmp(&cutoff[*b])).unwrap();
    if cutoff[32] < 0.9 * cutoff[end] { cutoff[end + 1..].fill(0.0) }
    if let Some(i) = (1..=end).rev().find(|i| cutoff[*i] <= cutoff[*i - 1]) { cutoff[..i].fill(0.0) }
    let base = sharp.at(cut, nearest(300.0, &cutoff));
    let mut cv = Map::new();
    for c in role["cv"].as_array().unwrap() {
        let (jack, knob) = split(c.as_str().unwrap());
        let j = r.jack(jack);
        let steps = if knob.is_some() { 8 } else { 0 };
        let volts = [0.0, 1.0, 0.5, 0.25, 0.12];
        let hz: Vec<f64> = tops((0..=steps).flat_map(|i| volts.map(|v| (knob.map_or_else(|| base.at(res, best as f64 / 16.0), |k| base.at(k, i as f64 / 8.0)), vec![(j, v)]))).collect()).iter().map(|t| t.0).collect();
        // from the largest step that stays where it can be measured
        let oct: Vec<f64> = hz.chunks(5).map(|h| (1..5).find(|i| h[0] > 0.0 && h[*i] > 30.0 && h[*i] < 6e3).map_or(0.0, |i| round((h[i] / h[0]).log2() / volts[i]))).collect();
        cv.insert(jack.into(), json!(oct));
    }
    let (open, low) = (nearest(3000.0, &cutoff), nearest(300.0, &cutoff));
    let mut level = Map::new();
    for (role_, o) in role["out"].as_object().unwrap() {
        let (o, mode) = o.as_str().unwrap().split_once('=').map_or((o.as_str().unwrap(), None), |(a, b)| (a, Some(b.parse::<f64>().unwrap())));
        let mut r = r.at(cut, if role_ == "hp" { low } else { open }).at(res, 0.0);
        if let Some(m) = mode { r = r.to("mode", m) }
        let y = r.run(SR, N, r.out(o), &|p, t| if p == r.spec.inputs[audio].id { role["volts"].as_f64().unwrap() * saw(t) } else if amp.is_some_and(|a| p == r.spec.inputs[a].id) { 5.0 } else { 0.0 });
        level.insert(role_.clone(), json!(round(rms(&y[N / 2..]))));
    }
    // how the loudness of a dark sound follows the resonance: most ladders lose their bass, others do not
    let dark: Vec<Rig> = (0..=16).map(|i| r.at(cut, low).at(res, i as f64 / 16.0)).collect();
    let volts = role["volts"].as_f64().unwrap();
    let jobs: Vec<(&Rig, Box<dyn Fn(&str, f64) -> f64>)> = dark.iter().map(|r| (r, Box::new(move |p: &str, t: f64| if p == r.spec.inputs[audio].id { volts * saw(t) } else if amp.is_some_and(|a| p == r.spec.inputs[a].id) { 5.0 } else { 0.0 }) as Box<dyn Fn(&str, f64) -> f64>)).collect();
    let loud: Vec<f64> = Rig::run_all(&jobs, SR, N, lp).iter().map(|y| rms(&y[N / 2..])).collect();
    let lp_dark = loud[0]; // a dark sound says more about how loud a filter is than an open one
    let loud: Vec<f64> = loud.iter().map(|v| round(v / loud[0])).collect();
    let wide = r.at(cut, open).at(res, 0.0);
    let gains = inputs(role, amp.map(|a| r.spec.inputs[a].id.as_str()), |j, f| {
        let mix = if j == "in1" { 0.0 } else { 1.0 };
        if kind == "jp8_vcf" { wide.to("mix", mix).run(SR, N, lp, f) } else { wide.run(SR, N, lp, f) }
    });
    level.insert(name.into(), json!(round(lp_dark)));
    let taper = tapers(&wide, role, amp.map(|a| r.spec.inputs[a].id.as_str()), lp);
    json!({"gains": gains, "taper": taper, "loud": loud, "cutoff": cutoff.iter().map(|v| round(*v)).collect::<Vec<_>>(), "peak": peaks.iter().map(|v| round(*v)).collect::<Vec<_>>(), "cv": cv, "level": level})
}

/// Hz and share of the time above the middle, by crossings of the middle between the extremes.
fn beat(y: &[f64], sr: f64) -> (f64, f64) {
    let (lo, hi) = y.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    let (mid, gap) = (0.5 * (lo + hi), 0.1 * (hi - lo));
    if gap < 1e-3 { return (0.0, 0.5) }
    let (mut ups, mut armed, mut above) = (vec![], false, vec![]);
    for (i, w) in y.windows(2).enumerate() {
        armed |= w[1] < mid - gap;
        if armed && w[0] < mid && w[1] >= mid { ups.push(i as f64 + (mid - w[0]) / (w[1] - w[0])); armed = false; above.push(0.0); }
        if let Some(a) = above.last_mut() { *a += (w[1] > mid) as u8 as f64 }
    }
    if ups.len() < 3 { return (0.0, 0.5) }
    let len = ups[ups.len() - 1] - ups[1];
    let n = ups.len() - 2;
    (n as f64 * sr / len, above[1..=n].iter().sum::<f64>() / len)
}
fn oscillator(kind: &str, role: &Value) -> Value {
    let r = Rig::new(kind, role);
    let sr = 192e3;
    let tune = role["knobs"]["tune"].as_str().unwrap();
    let pitch = role["pitch"].as_str().unwrap();
    let first = r.out(role["out"].get("tri").or(role["out"].get("saw")).and_then(|o| o.as_str()).unwrap().split('=').next().unwrap());
    let hz = |r: &Rig, cv: &[(&str, f64)]| {
        for s in [0.15, 1.2, 5.0] {
            let y = r.run(sr, (s * sr) as usize, first, &|p, _| cv.iter().find(|c| c.0 == p).map_or(0.0, |c| c.1));
            let f = beat(&y[y.len() / 3..], sr).0;
            if f * s > 8.0 { return f }
        }
        0.0
    };
    let table: Vec<f64> = (0..=32).map(|i| round(hz(&r.at(tune, i as f64 / 32.0), &[]) * 1e3) / 1e3).collect();
    let (jack, knob) = split(role["mod"]["fm"].as_str().unwrap());
    let fm: Vec<f64> = (0..=if knob.is_some() { 8 } else { 0 }).map(|i| { let r = knob.map_or_else(|| r.at(tune, r.spec.knobs[r.knob(tune)].to_unit(r.knobs[r.knob(tune)])), |k| r.at(k, i as f64 / 8.0)); let v = 0.5; round((hz(&r, &[(jack, v)]) / hz(&r, &[])).log2() / v) }).collect();
    let own = hz(&r, &[]);
    let mut level = Map::new();
    for (name, o) in role["out"].as_object().unwrap() {
        let (o, mode) = o.as_str().unwrap().split_once('=').map_or((o.as_str().unwrap(), None), |(a, b)| (a, Some(b.parse::<f64>().unwrap())));
        let q = mode.map_or_else(|| r.to(tune, r.knobs[r.knob(tune)]), |m| r.to(role["mode"].as_str().unwrap(), m));
        let y = q.run(sr, (0.3 * sr) as usize, r.out(o), &|_, _| 0.0);
        level.insert(name.clone(), json!(round(rms(&y[y.len() / 3..]))));
    }
    let volt = (hz(&r, &[(pitch, 1.0)]) / own).log2();
    let mut all = json!({"tune": table, "hz": round(own), "volt": round(volt), "fm": fm, "level": level});
    if let Some(f) = role["knobs"]["fine"].as_str() { // octaves
        all["fine"] = json!((0..=8).map(|i| round((hz(&r.at(f, i as f64 / 8.0), &[]) / own).log2())).collect::<Vec<_>>());
    }
    if let Some(w) = role["knobs"]["width"].as_str() {
        let (o, mode) = role["out"]["pulse"].as_str().unwrap().split_once('=').map_or((role["out"]["pulse"].as_str().unwrap(), None), |(a, b)| (a, Some(b.parse::<f64>().unwrap())));
        all["width"] = json!((0..=16).map(|i| { let mut q = r.at(w, i as f64 / 16.0); if let Some(m) = mode { q = q.to(role["mode"].as_str().unwrap(), m) } let y = q.run(sr, (0.25 * sr) as usize, r.out(o), &|_, _| 0.0); round(beat(&y[y.len() / 3..], sr).1) }).collect::<Vec<_>>());
    }
    all
}
fn envelope(kind: &str, role: &Value) -> Value {
    let r = Rig::new(kind, role);
    let k = |w: &str| role["knobs"][w].as_str().unwrap();
    let (out, gate, sr) = (r.out(role["out"]["env"].as_str().unwrap()), role["gate"].as_str().unwrap(), 48e3);
    let run = |r: &Rig, down: f64, long: f64| r.run(sr, (long * sr) as usize, out, &|p, t| if p == gate && t < down { 5.0 } else { 0.0 });
    let quick = r.at(k("attack"), 0.1).at(k("decay"), 0.2).at(k("sustain"), 1.0).at(k("release"), 0.2);
    let height = run(&quick, 9.0, 1.0)[47_000];
    let time = |r: &Rig, down: f64, from: f64, hit: &dyn Fn(f64) -> bool| [0.3, 3.0, 25.0].into_iter().find_map(|s| run(r, down, s + from)[(from * sr) as usize..].iter().position(|v| hit(*v)).map(|i| i as f64 / sr)).unwrap_or(25.0);
    let table = |f: &dyn Fn(f64) -> f64| (0..=16).map(|i| round(f(i as f64 / 16.0))).collect::<Vec<f64>>();
    let attack = table(&|u| time(&quick.at(k("attack"), u), 99.0, 0.0, &|v| v > 0.9 * height));
    let release = table(&|u| time(&quick.at(k("release"), u), 1.0, 1.0, &|v| v < 0.37 * height));
    let decay = table(&|u| { let r = quick.at(k("sustain"), 0.0).at(k("decay"), u).at(k("attack"), 0.0);
        [0.3, 3.0, 25.0].into_iter().find_map(|s| { let y = run(&r, 99.0, s); let top = (0..y.len()).max_by(|a, b| y[*a].total_cmp(&y[*b])).unwrap(); y[top..].iter().position(|v| *v < 0.37 * height).map(|i| i as f64 / sr) }).unwrap_or(25.0) });
    let sustain = table(&|u| run(&quick.at(k("sustain"), u).at(k("decay"), 0.1), 99.0, 1.0)[47_000] / height);
    json!({"attack": attack, "decay": decay, "sustain": sustain, "release": release, "level": {"env": round(height)}})
}
/// How strong a quiet 50 Hz tone comes out, for each audio input next to the first. Below 0: the other way up.
fn inputs(role: &Value, amp: Option<&str>, run: impl Fn(&str, &dyn Fn(&str, f64) -> f64) -> Vec<f64>) -> Vec<f64> {
    let all: Vec<f64> = role["audio"].as_array().unwrap().iter().map(|a| {
        let j = split(a.as_str().unwrap()).0;
        let y = run(j, &|p, t| if p == j { 0.2 * (TAU * 50.0 * t).sin() } else if amp == Some(p) { 5.0 } else { 0.0 });
        (y.len() - N / 2..y.len()).map(|i| y[i] * (TAU * 50.0 * i as f64 / SR).sin()).sum::<f64>()
    }).collect();
    all.iter().map(|v| round(v / all[0])).collect()
}
/// The volume knobs of the audio inputs over their travel, next to where `set` puts them. Sliders are rarely straight.
fn tapers(r: &Rig, role: &Value, amp: Option<&str>, out: usize) -> Map<String, Value> {
    role["audio"].as_array().unwrap().iter().filter_map(|a| {
        let (j, k) = split(a.as_str().unwrap());
        let k = k?;
        let rigs: Vec<Rig> = (0..=8).map(|i| r.at(k, i as f64 / 8.0)).chain([r.to(k, r.knobs[r.knob(k)])]).collect();
        let jobs: Vec<(&Rig, Box<dyn Fn(&str, f64) -> f64>)> = rigs.iter().map(|r| (r, Box::new(move |p: &str, t: f64| if p == j { 0.2 * (TAU * 50.0 * t).sin() } else if amp == Some(p) { 5.0 } else { 0.0 }) as Box<dyn Fn(&str, f64) -> f64>)).collect();
        let all: Vec<f64> = Rig::run_all(&jobs, SR, N, out).iter().map(|y| (N / 2..N).map(|i| y[i] * (TAU * 50.0 * i as f64 / SR).sin()).sum::<f64>()).collect();
        Some((k.to_string(), json!(all[..9].iter().map(|v| round(v / all[9])).collect::<Vec<_>>())))
    }).collect()
}
/// Everything else: loudness with a sound of the right strength, and for echoes the time.
fn plain(kind: &str, role: &Value, class: &str) -> Value {
    let r = Rig::new(kind, role);
    let audio = split(role["audio"][0].as_str().unwrap()).0;
    let (volts, amp) = (role["volts"].as_f64().unwrap(), role["amp"].as_str());
    let out = r.out(role["out"]["out"].as_str().unwrap());
    let fold = class == "Wavefolders";
    let mut all = json!({});
    if class == "Echo" {
        let t = role["knobs"]["time"].as_str().unwrap();
        let times: Vec<f64> = {
            let rigs: Vec<Rig> = (0..=16).map(|i| r.at(t, i as f64 / 16.0)).collect();
            let begin = match kind { "tapeecho" => 8.0, "tapeloop" => 2.5, _ => 0.25 }; // a motor takes its time
            let jobs: Vec<(&Rig, Box<dyn Fn(&str, f64) -> f64>)> = rigs.iter().map(|r| (r, Box::new(move |p: &str, t: f64| if p == audio && (begin..begin + 0.005).contains(&t) { volts * (TAU * 600.0 * t).sin() } else { 0.0 }) as Box<dyn Fn(&str, f64) -> f64>)).collect();
            Rig::run_all(&jobs, 48e3, ((begin + if kind == "tapeloop" { 1.5 } else { 0.6 }) * 48e3) as usize, out).iter().map(|y| { let y = &y[(begin * 48e3) as usize..]; let top = y.iter().fold(0.0f64, |a, v| a.max(v.abs())); round(y.iter().position(|v| v.abs() > 0.4 * top).unwrap() as f64 / 48e3) }).collect()
        };
        all["time"] = json!(times);
    }
    let mut plain = Rig::new(kind, &json!({"set": role["set"]}));
    if fold { plain = plain.at(role["knobs"]["fold"].as_str().unwrap(), 0.3) }
    let y = plain.run(SR, 2 * N, out, &|p, t| if p == audio { volts * if fold { let x = (t * 110.0).fract(); 1.0 - 4.0 * (x - 0.5).abs() } else { saw(t) } } else if amp == Some(p) { role["full"].as_f64().unwrap_or(5.0) } else { 0.0 });
    all["level"] = json!({"out": round(rms(&y[N..]))});
    all["taper"] = json!(tapers(&plain, role, amp, out));
    if class == "Amplifiers" { all["gains"] = json!(inputs(role, amp, |_, f| plain.run(SR, N, out, f))) }
    all
}

fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("swap");
    let roles: Value = serde_json::from_str(&std::fs::read_to_string(here.join("roles.json")).unwrap()).unwrap();
    let work: Vec<(String, String, Value)> = roles["classes"].as_array().unwrap().iter().flat_map(|c| c["kinds"].as_object().unwrap().iter().map(|(k, r)| (c["name"].as_str().unwrap().to_string(), k.clone(), r.clone()))).filter(|w| only.is_empty() || only.contains(&w.1)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut done: Vec<(usize, Value)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..12).map(|_| s.spawn(|| { let mut mine = vec![]; while let Some((i, (class, kind, role))) = { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); work.get(i).map(|w| (i, w)) } {
            let at = std::time::Instant::now();
            let m = match class.as_str() { "Filters" => filter(kind, role), "Oscillators" => oscillator(kind, role), "Envelopes" => envelope(kind, role), c => plain(kind, role, c) };
            eprintln!("{kind}: {:.0} s", at.elapsed().as_secs_f64());
            mine.push((i, m));
        } mine })).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    done.sort_by_key(|d| d.0);
    let lines: Vec<String> = done.iter().map(|(i, m)| format!(" {}: {}", json!(work[*i].1), m)).collect();
    let text = format!("{{\n{}\n}}\n", lines.join(",\n"));
    if only.is_empty() { std::fs::write(here.join("measured.json"), text).unwrap() } else { print!("{text}") }
}
