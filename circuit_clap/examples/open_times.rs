//! cargo run --release --example open_times [part of a name]    how long the window waits when a patch is opened: building all its circuits
use circuit_clap::{doc::factory, player::Rig};
use std::time::Instant;
fn main() {
    let t = Instant::now();
    let all = factory();
    println!("reading the factory list {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    if std::env::var("AHEAD").is_ok() {
        let a = circuit_clap::Ahead::default();
        let t = Instant::now();
        a.start();
        a.wait();
        println!("built ahead {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    }
    let want = std::env::args().nth(1).unwrap_or_default().to_lowercase();
    for d in all.into_iter().filter(|d| d.name.to_lowercase().contains(&want)) {
        let mut took = vec![];
        for voices in [d.play.voices, 1] {
            let mut d = d.clone();
            d.play.voices = voices;
            let t = Instant::now();
            let _ = Rig::build_open(&d, 48e3, false, None).unwrap();
            took.push(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("{:7.0} ms  ({} voices; with one {:.0} ms)  {}", took[0], d.play.voices, took[1], d.name);
    }
}
