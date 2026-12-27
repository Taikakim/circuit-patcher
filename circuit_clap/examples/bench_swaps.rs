//! cargo run --release --example bench_swaps [kind]    every factory patch with a block of the same class: what it costs as saved, and with `kind` (buzzy_filter) in the place of that block.
//! 48 kHz, 256-sample blocks, one voice, at the patch's own quality and at Normal; average share of the time available. OPEN=1: with that block's page open in the window. TOP=6 for more than the six dearest.
use circuit_clap::{doc::{factory, Doc, Quality, MACROS}, player::{Player, Rig}, swap};
use std::time::Instant;

fn cost(d: &Doc, open: Option<&String>) -> f64 {
    let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
    (0..2).map(|_| {
        let (mut p, _tx) = Player::new();
        p.install(Some(Rig::build_open(d, 48e3, false, open).unwrap()), 48e3);
        let mut out = [0.2; 256];
        let mut all = 0.0;
        for i in 0..200usize {
            let key = (33 + (i / 40 * 7) % 25) as u8;
            if i % 40 == 0 { p.note_on(key, 0.8) }
            if i % 40 == 25 { p.note_off(key) }
            if d.is_effect() { out.iter_mut().enumerate().for_each(|(n, x)| *x = 0.3 * (((i * 256 + n) as f32 * 110.0 / 48e3).fract() - 0.5)) }
            let t = Instant::now();
            p.begin_block(&m);
            if d.is_effect() { p.treat(&mut out) } else { p.render(&mut out) }
            all += t.elapsed().as_secs_f64();
        }
        100.0 * all / (200.0 * 256.0 / 48e3)
    }).fold(f64::MAX, f64::min)
}

fn main() {
    let kind = std::env::args().nth(1).unwrap_or("buzzy_filter".into());
    let mut rows = vec![];
    for d in factory() {
        for b in &d.patch.blocks {
            let Some((_, all)) = swap::choices(&b.kind) else { continue };
            if !all.contains(&kind.as_str()) || b.kind == kind { continue }
            for q in if d.quality == Quality::Normal { vec![Quality::Normal] } else { vec![d.quality, Quality::Normal] } {
                let mut old = d.clone();
                (old.quality, old.play.voices) = (q, 1);
                let mut new = old.clone();
                new.swap(&b.id, &kind).unwrap();
                let open = std::env::var("OPEN").is_ok().then_some(&b.id);
                rows.push((cost(&new, open), cost(&old, open), format!("{} / {} was {} ({q:?})", d.name, b.id, b.kind)));
            }
        }
    }
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    let top = std::env::var("TOP").ok().and_then(|t| t.parse().ok()).unwrap_or(6);
    println!("{} swaps; with {kind} / as saved", rows.len());
    rows.iter().take(top).for_each(|r| println!("{:4.0} / {:4.0} %  {}", r.0, r.1, r.2));
}
