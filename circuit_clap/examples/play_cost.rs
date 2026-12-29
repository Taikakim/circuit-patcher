//! What tolerances cost while playing: percent of real time for a factory patch, eight voices sounding, at several settings of the voices menu.
//!   cargo run --release --example play_cost ["Jupiter-8 voice"]
use circuit_clap::{doc::{factory, Quality, MACROS}, player::{Player, Rig}};
use std::time::Instant;
fn main() {
    let name = std::env::args().nth(1).unwrap_or("Jupiter-8 voice".into());
    let first = factory().into_iter().find(|d| d.name.starts_with(&name)).expect("a factory patch");
    for quality in [Quality::Draft, Quality::Normal] {
        for (what, [r, c, t]) in [("none", [0.0; 3]), ("default", [1.0, 5.0, 3.0]), ("wide", [5.0, 10.0, 20.0]), ("all the way", [10.0, 20.0, 50.0])] {
            let mut d = first.clone();
            (d.quality, d.play.voices, d.play.one_thread) = (quality, 8, true);
            (d.play.spread.resistors, d.play.spread.capacitors, d.play.spread.transistors) = (r, c, t);
            let (mut p, _tx) = Player::new();
            p.install(Some(Rig::build(&d, 48e3, false).unwrap()), 48e3);
            let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
            let mut second = |p: &mut Player, n: usize| { let t = Instant::now(); for i in 0..n { if i % 128 == 0 { p.begin_block(&m); } std::hint::black_box(p.sample()); } 100.0 * t.elapsed().as_secs_f64() / (n as f64 / 48e3) };
            (0..8).for_each(|k| p.note_on(40 + 3 * k, 0.8));
            second(&mut p, 9600);
            let mut all: Vec<f64> = (0..15).map(|_| second(&mut p, 4800)).collect();
            all.sort_by(f64::total_cmp);
            println!("{quality:?}, tolerances {what:12} {:6.1} % of a core", all[7]);
        }
    }
}
