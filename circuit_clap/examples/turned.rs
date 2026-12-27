//! cargo run --release --example turned -- <part of a patch's name> <knob> [note]    what a knob on a macro does to a whole patch, turned while it plays
//! For each quality and three positions: loudness, and the overtones 1 to 12 in dB over full scale, early and late in the note.
use circuit_clap::{doc::{factory, Quality, Target, MACROS}, player::{Player, Rig}};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = factory().into_iter().find(|d| d.name.to_lowercase().contains(&a[1].to_lowercase())).expect("no such patch");
    let m = d.macros.iter().position(|t| matches!(t, Some(Target::Knob { knob, .. }) if *knob == a[2])).expect("this knob is on no macro");
    let (note, sr) = (a.get(3).map_or(33, |n| n.parse().unwrap()), 48e3);
    println!("{}: {}", d.name, a[2]);
    for q in [Quality::Draft, Quality::Normal, Quality::High] {
        for at in [0.0, 0.5, 1.0] {
            let mut d = d.clone();
            d.quality = q;
            let (mut p, _tx) = Player::new();
            p.install(Some(Rig::build(&d, sr, false).unwrap()), sr);
            let mut now: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
            now[m] = at;
            p.note_on(note, 0.8);
            let y: Vec<f64> = (0..48000).map(|i| { if i % 64 == 0 { p.begin_block(&now); } p.sample() as f64 }).collect();
            let hz = 440.0 * 2f64.powf((note as f64 - 69.0) / 12.0);
            let show = |from: usize| {
                let n = ((0.2 * hz).round() / hz * sr) as usize;
                let rms = (y[from..from + n].iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt();
                let db: Vec<String> = (1..=12).map(|h| {
                    let (c, s) = (0..n).fold((0.0, 0.0), |(c, s), i| { let w = std::f64::consts::TAU * hz * h as f64 * i as f64 / sr; (c + y[from + i] * w.cos(), s + y[from + i] * w.sin()) });
                    format!("{:.0}", 20.0 * (2.0 * f64::hypot(c, s) / n as f64).max(1e-9).log10())
                }).collect();
                format!("{rms:.4}: {}", db.join(" "))
            };
            println!("{q:?} {at:.1}   early {}   late {}", show(2400), show(30000));
        }
    }
}
