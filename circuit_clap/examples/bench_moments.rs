//! cargo run --release --example bench_moments -- <part of a patch's name> ...    CPU share of one voice in situations that differ: a held note over four seconds, the silence
//! after it, notes far apart in pitch, knobs that move, noise and drift, tolerances, the drawing open. 48 kHz, blocks of 256; the median of each second.
use circuit_clap::{doc::{factory, Quality, MACROS}, player::{Player, Rig}};
use std::time::Instant;

fn main() {
    let names: Vec<String> = std::env::args().skip(1).map(|s| s.to_lowercase()).collect();
    for d in names.iter().filter_map(|n| factory().into_iter().find(|d| d.name.to_lowercase().contains(n))) {
        println!("{}", d.name);
        for (what, note, moves) in [("held", 36, false), ("held high", 84, false), ("held low", 21, false), ("knobs move", 36, true), ("noise, drift", 36, false), ("drawing open", 36, false), ("two voices", 36, false), ("four voices", 36, false), ("eight voices", 36, false), ("two copies", 36, false), ("HQ", 36, false), ("Draft", 36, false), ("HQ, drawing open", 36, false)] {
            let mut d = d.clone();
            d.quality = Quality::Normal;
            if what == "noise, drift" { (d.play.spread.noise, d.play.spread.drift) = (true, 3.0) }
            match what { "two voices" => d.play.voices = 2, "four voices" => d.play.voices = 4, "eight voices" => d.play.voices = 8, "two copies" => d.play.copies = 2, "Draft" => d.quality = Quality::Draft, _ => {} }
            if what.starts_with("HQ") { d.quality = Quality::High }
            let open = what.ends_with("drawing open").then(|| "flt".to_string());
            let mut p = Player::new().0;
            p.install(Some(Rig::build_open(&d, 48e3, false, open.as_ref()).unwrap()), 48e3);
            let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
            let seconds: Vec<String> = (0..8).map(|s| {
                if s == 0 { (0..d.play.voices).for_each(|v| p.note_on(note + 4 * v as u8, 0.8)) }
                if s == 4 { (0..d.play.voices).for_each(|v| p.note_off(note + 4 * v as u8)) }
                let mut took: Vec<f64> = (0..187).map(|i| {
                    let mut now = m;
                    if moves { now.iter_mut().take(4).enumerate().for_each(|(k, u)| *u = (*u + 0.3 * ((s * 187 + i) as f32 * 0.05 * (k + 1) as f32).sin()).clamp(0.0, 1.0)) }
                    let t = Instant::now();
                    p.begin_block(&now);
                    p.render(&mut [0.0; 256]);
                    t.elapsed().as_secs_f64() * 48e3 / 256.0 * 100.0
                }).collect();
                took.sort_by(f64::total_cmp);
                format!("{:.0}", took[93])
            }).collect();
            println!("  {what:26} {} %   unsettled {}", seconds.join(" "), p.troubles());
        }
    }
}
