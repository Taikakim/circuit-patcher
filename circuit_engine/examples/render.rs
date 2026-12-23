//! cargo run --release --example render -- patch.json out.f32 [seconds] [oversample]    raw mono f32, 48 kHz, volts / 10
//! Plays a short note pattern and prints how much of one CPU core the patch needs.
use circuit_engine::{Engine, Patch};
use std::{env, fs, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = env::args().collect();
    let patch: Patch = serde_json::from_str(&fs::read_to_string(&a[1])?)?;
    let seconds: f64 = a.get(3).map_or(Ok(4.0), |s| s.parse())?;
    let os: usize = a.get(4).map_or(Ok(4), |s| s.parse())?;
    let mut e = Engine::build(&patch, 48e3, os)?;
    let notes = [0, 0, 12, 0, 7, 0, 10, 12, 0, 3, 0, 12, 5, 0, 10, 7];
    let (n, step) = ((seconds * 48e3) as usize, 6000);
    let mut out = Vec::with_capacity(n * 4);
    let t = Instant::now();
    for i in 0..n {
        e.set_host(notes[i / step % 16] as f64 / 12.0, i % step < step * 6 / 10, 1.0);
        out.extend(((e.process() / 10.0) as f32).to_le_bytes());
    }
    println!("{os}x: {:.0} % of one core; unsettled {} of {}; worst residual {:.1e} V; block failures {}", 100.0 * t.elapsed().as_secs_f64() / seconds, e.unsettled, n * os, e.worst_residual, e.block_failures());
    fs::write(&a[2], out)?;
    Ok(())
}
