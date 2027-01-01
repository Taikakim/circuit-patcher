//! cargo run --release --example play -- jobs.json    plays patches with notes and moving knobs into files, side by side on several cores.
//! A job: {"out": "x.f32" (mono, volts / 10), "patch": {..}, "stage": "draft|normal|hq", "rate": 48000, "oversample": 4, "seconds": 4.5,
//!   "notes": [[on, off, midi note, velocity]..], "curves": {"flt.cutoff": [values..], "flt.lp>flt.cv": [..]}, "curve_rate": 1000 (values per second)}.
//!   Knobs follow their curves exactly, without the glide of the plugin. "pitch" among the curves, in
//!   volts above 55 Hz, takes the place of the notes' pitch. The sound starts at once: the delay of the last filter is cut off.
use circuit_engine::{blocks::stage::Stage, circuit::Spread, engine::Detail, Patch, Poly};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};

#[derive(Deserialize)]
struct Job {
    out: String,
    patch: Patch,
    stage: String,
    rate: f64,
    oversample: usize,
    seconds: f64,
    notes: Vec<[f64; 4]>,
    #[serde(default)]
    curves: BTreeMap<String, Vec<f64>>,
    #[serde(default = "per_ms")]
    curve_rate: f64,
}
fn per_ms() -> f64 {
    1e3
}
const STEP: usize = 4; // samples between two moves

fn play(j: &Job) -> Result<String, String> {
    let stage = match j.stage.as_str() { "draft" => Stage::Draft, "normal" => Stage::Normal, "hq" => Stage::Hq, s => return Err(format!("no stage {s}")) };
    let mut p = Poly::build_at(&j.patch, j.rate, j.oversample, 1, &Spread::default(), Detail { stage, ..Detail::default() })?;
    enum To { Pitch, Knob((usize, usize)), Cable(usize) }
    let to: Vec<(To, &Vec<f64>)> = j.curves.iter().map(|(name, v)| Ok((if name == "pitch" { To::Pitch } else if let Some((a, b)) = name.split_once('>') {
        To::Cable(j.patch.cables.iter().position(|c| c.from == a && c.to == b).ok_or(format!("no cable {name}"))?)
    } else {
        To::Knob(name.split_once('.').and_then(|(b, k)| p.knob_index(b, k)).ok_or(format!("no knob {name}"))?)
    }, v))).collect::<Result<_, String>>()?;
    let (n, late) = ((j.seconds * j.rate) as usize, p.latency() as usize);
    let mut y = vec![0.0; n + late];
    let (mut on, t0) = (None, std::time::Instant::now());
    for (i, y) in y.chunks_mut(STEP).enumerate() {
        let t = (i * STEP) as f64 / j.rate;
        let now = j.notes.iter().rposition(|n| n[0] <= t + 1e-9 && t < n[1]);
        let k = p.key(0);
        k.gate = now.is_some();
        k.gap = now.is_some() && now != on;
        if let Some(n) = now {
            (k.pitch, k.velocity) = ((j.notes[n][2] - 33.0) / 12.0, j.notes[n][3]);
        }
        on = now;
        for (to, v) in &to {
            let at = t * j.curve_rate;
            let (a, part) = ((at as usize).min(v.len() - 1), at.fract());
            let x = v[a] + (v[(a + 1).min(v.len() - 1)] - v[a]) * part;
            match to {
                To::Pitch => p.key(0).pitch = x,
                To::Knob(at) => p.set_knob_of(0, *at, x, true),
                To::Cable(c) => p.set_cable_of(0, *c, x, true),
            }
        }
        p.render(y, None);
    }
    let bytes: Vec<u8> = y[late..].iter().flat_map(|v| ((v / 10.0) as f32).to_le_bytes()).collect();
    std::fs::write(&j.out, bytes).map_err(|e| e.to_string())?;
    Ok(format!("{}: {:.0} % of one core, {} samples did not settle", j.out, 100.0 * t0.elapsed().as_secs_f64() / j.seconds, p.troubles()))
}

fn main() {
    let jobs: Vec<Job> = serde_json::from_str(&std::fs::read_to_string(std::env::args().nth(1).expect("jobs.json")).unwrap()).unwrap();
    let (next, lines) = (AtomicUsize::new(0), Mutex::new(()));
    std::thread::scope(|s| (0..8).for_each(|_| { s.spawn(|| while let Some(j) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
        let said = play(j).unwrap_or_else(|e| format!("FAILED {}: {e}", j.out));
        let _one = lines.lock();
        println!("{said}");
    }); }));
}
