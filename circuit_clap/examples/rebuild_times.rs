//! How long the window waits for the engine after each step of a slider in the voices menu: milliseconds, the median of 7 steps.
//!   cargo run --release --example rebuild_times ["Jupiter-8 voice"]
use circuit_clap::{doc::{factory, Doc, Quality}, player::Rig};
use std::time::Instant;
fn main() {
    let name = std::env::args().nth(1).unwrap_or("Jupiter-8 voice".into());
    let first = factory().into_iter().find(|d| d.name.starts_with(&name)).expect("a factory patch");
    let ways: [(&str, fn(&mut Doc, f64)); 6] = [("nothing", |_, _| {}), ("resistors", |d, x| d.play.spread.resistors += x), ("capacitors", |d, x| d.play.spread.capacitors += x),
        ("transistors", |d, x| d.play.spread.transistors += x), ("tuning", |d, x| d.play.spread.tuning += x), ("drift", |d, x| d.play.spread.drift += x)];
    println!("{name:24}{}", ways.map(|w| format!("{:>12}", w.0)).concat());
    for quality in [Quality::Draft, Quality::Normal] {
        for (voices, copies) in [(8, 1), (8, 4)] {
            let mut d = first.clone();
            (d.quality, d.play.voices, d.play.copies) = (quality, voices, copies);
            Rig::build(&d, 48e3, false).unwrap();
            let ms = ways.map(|(_, turn)| {
                let mut all: Vec<f64> = (0..7).map(|_| { turn(&mut d, 0.1); let t = Instant::now(); Rig::build(&d, 48e3, false).unwrap(); 1e3 * t.elapsed().as_secs_f64() }).collect();
                all.sort_by(f64::total_cmp);
                format!("{:12.1}", all[3])
            });
            println!("{:24}{}", format!("{quality:?}, {voices} x {copies}"), ms.concat());
        }
    }
}
