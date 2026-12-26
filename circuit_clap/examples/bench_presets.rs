//! cargo run --release --example bench_presets [part of a name] [block]    what each factory preset costs at 48 kHz in 256-sample blocks, as shares of the time available
//! With `block`, that block keeps its Normal model at every quality, for comparison. Knobs as saved. Mono: short notes over two octaves. 8 voices: chords of eight, two threads. The best of three runs, since the machine is shared.
//! COPIES=1, 2 or 4: so many stereo copies of every voice.
//! MOVE=all: the first macro moves in every block; MOVE=each: for every note differently.
use circuit_clap::{doc::{factory, Quality, MACROS}, player::{Player, Rig}};
use std::time::Instant;

fn main() {
    let real = 256.0 / 48e3;
    println!("average / 99 % of blocks below / slowest block");
    let want = std::env::args().nth(1).unwrap_or_default().to_lowercase();
    let keep = std::env::args().nth(2);
    let moves = std::env::var("MOVE").unwrap_or_default();
    let wave = |i: usize, v: usize| 0.2 * (i as f32 * 0.1 + v as f32).sin();
    for d in factory().into_iter().filter(|d| d.name.to_lowercase().contains(&want)) {
        println!("{} (opens in {:?}, {} voice)", d.name, d.quality, d.play.voices);
        for (quality, voices) in [(Quality::Draft, 1), (Quality::Normal, 1), (Quality::High, 1), (Quality::Draft, 8)] {
            let mut d = d.clone();
            (d.quality, d.play.voices) = (quality, voices);
            d.play.copies = std::env::var("COPIES").ok().and_then(|c| c.parse().ok()).unwrap_or(d.play.copies);
            let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
            let mut best = [f64::MAX; 3];
            for _ in 0..3 {
                let (mut p, _tx) = Player::new();
                p.install(Some(Rig::build_open(&d, 48e3, false, keep.as_ref()).unwrap()), 48e3);
                let mut out = [0.0; 256];
                let mut took = Vec::new();
                for i in 0..280usize {
                    let keys = |i: usize| (0..voices).map(move |v| (33 + (i / 40 * 7) % 25 + v * 4) as u8);
                    match i % 40 {
                        0 => keys(i).enumerate().for_each(|(v, k)| p.note_on_as(k, 0.8, Some((i / 40 * 8 + v) as i32), 0)),
                        25 => keys(i).for_each(|k| p.note_off(k)),
                        _ => {}
                    }
                    let t = Instant::now();
                    let mut now = m;
                    if moves == "all" {
                        now[0] = (m[0] + wave(i, 0)).clamp(0.0, 1.0);
                    }
                    p.begin_block_with(&now, &m);
                    if moves == "each" {
                        (0..voices).for_each(|v| p.move_for_note((i / 40 * 8 + v) as i32, 0, wave(i, v)));
                    }
                    p.render(&mut out);
                    took.push(t.elapsed().as_secs_f64() / real * 100.0);
                }
                let mean = took.iter().sum::<f64>() / took.len() as f64;
                took.sort_by(f64::total_cmp);
                for (b, x) in best.iter_mut().zip([mean, took[took.len() * 99 / 100 - 1], took[took.len() - 1]]) {
                    *b = b.min(x);
                }
            }
            println!("  {quality:?}, {voices}: {:4.0} / {:4.0} / {:4.0} %", best[0], best[1], best[2]);
        }
    }
}
