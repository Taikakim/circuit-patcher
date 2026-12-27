//! cargo run --release --example bench_worst -- <type of a block>    looks for the situations where a block costs most: at random places of its knobs in its own patch, and
//! in the place of its like in every other factory patch (as they are saved). CPU share at 48 kHz, blocks of 256: the median over one second of a held note, and the slowest block.
use circuit_clap::{doc::{factory, Doc, Target, MACROS}, player::{Player, Rig}, swap::choices};
use circuit_engine::blocks;
use std::time::Instant;

fn cost(d: &Doc) -> (f64, f64, u64) {
    let mut p = Player::new().0;
    p.install(Some(Rig::build(d, 48e3, false).unwrap()), 48e3);
    let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
    p.note_on(40, 0.8);
    let mut took: Vec<f64> = (0..187).map(|_| {
        let t = Instant::now();
        p.begin_block(&m);
        p.render(&mut [0.0; 256]);
        t.elapsed().as_secs_f64() * 48e3 / 256.0 * 100.0
    }).collect();
    took.sort_by(f64::total_cmp);
    (took[93], took[185], p.troubles() as u64)
}
fn main() {
    let kind = std::env::args().nth(1).expect("type of a block");
    let own = factory().into_iter().find(|d| d.patch.blocks.iter().any(|b| b.kind == kind)).expect("a patch with it");
    let id = own.patch.blocks.iter().find(|b| b.kind == kind).unwrap().id.clone();
    let mut seed = 1u64;
    let mut dice = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 40) as f64 / (1u64 << 24) as f64 };
    let mut all: Vec<((f64, f64, u64), String)> = (0..60).map(|_| {
        let mut d = own.clone();
        let mut said = Vec::new();
        for k in blocks::spec(&kind).unwrap().knobs {
            let u = match dice() { x if x < 0.2 => 0.0, x if x > 0.8 => 1.0, _ => dice() };
            d.set(&Target::Knob { block: id.clone(), knob: k.id.clone() }, k.from_unit(u));
            said.push(format!("{} {u:.2}", k.id));
        }
        (cost(&d), said.join(", "))
    }).collect();
    all.sort_by(|a, b| b.0.0.total_cmp(&a.0.0));
    println!("{}, as saved: {:.0?}", own.name, cost(&own));
    for (c, s) in all.iter().take(5).chain(all.last()) { println!("  {:.0} / {:.0} %, unsettled {}: {s}", c.0, c.1, c.2) }
    println!("in other patches, before and after:");
    let mut all: Vec<(f64, String)> = factory().iter().flat_map(|d| d.patch.blocks.iter().filter(|b| choices(&b.kind).is_some_and(|c| c.1.contains(&kind.as_str()))).map(|b| {
        let mut new = d.clone();
        new.swap(&b.id, &kind).unwrap();
        let (was, now) = (cost(d), cost(&new));
        (now.0 / was.0, format!("  {:.0} -> {:.0} / {:.0} %, unsettled {}: {}, {} ({:?})", was.0, now.0, now.1, now.2, d.name, b.kind, d.quality))
    }).collect::<Vec<_>>()).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.iter().take(14).for_each(|a| println!("{}", a.1));
}
