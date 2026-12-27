//! Swapping a block for another of its class.
use circuit_clap::{doc::{factory, Doc, Target, MACROS}, player::{Player, Rig}, swap::choices};
use circuit_engine::blocks;

fn sound(d: &Doc) -> Vec<f64> {
    let (mut p, _tx) = Player::new();
    p.install(Some(Rig::build(d, 48e3, false).unwrap()), 48e3);
    let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
    p.note_on(36, 0.8);
    let y = (0..24000).map(|i| { if i % 64 == 0 { p.begin_block(&m); } p.sample() as f64 });
    // Without what lies below the note (65 Hz): control voltages leak into the sound of some circuits, as slow thumps that nobody hears as loudness.
    let mut low = [0.0; 3];
    let a = 1.0 - (-std::f64::consts::TAU * 45.0 / 48e3).exp();
    y.map(|v| low.iter_mut().fold(v, |v, l| { *l += a * (v - *l); v - *l })).collect()
}
fn rms(y: &[f64]) -> f64 {
    (y.iter().map(|v| v * v).sum::<f64>() / y.len() as f64).sqrt()
}
/// How bright, in Hz: the mean frequency, weighted by amplitude slope.
fn bright(y: &[f64]) -> f64 {
    let d: Vec<f64> = y.windows(2).map(|w| w[1] - w[0]).collect();
    rms(&d) / rms(y) * 48e3 / std::f64::consts::TAU
}
/// Everything in it has to exist, and no cable twice.
fn whole(d: &Doc, what: &str) {
    for b in &d.patch.blocks {
        let s = blocks::spec(&b.kind).unwrap();
        for (k, v) in &b.knobs {
            let k = s.knobs.iter().find(|q| &q.id == k).unwrap_or_else(|| panic!("{what}: no knob {k}"));
            assert!(v.is_finite() && (k.from_unit(0.0)..=k.from_unit(1.0)).contains(v), "{what}: {} = {v}", k.id);
        }
    }
    for (i, c) in d.patch.cables.iter().enumerate() {
        let port = |end: &str, out: bool| {
            let (id, jack) = end.split_once('.').unwrap();
            let s = blocks::spec(&d.patch.blocks.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("{what}: {end}")).kind).unwrap();
            assert!(if out { s.outputs } else { s.inputs }.iter().any(|p| p.id == jack), "{what}: no jack {end}");
        };
        port(&c.from, true);
        port(&c.to, false);
        assert!(c.amount.is_finite() && !d.patch.cables[..i].iter().any(|o| (&o.from, &o.to) == (&c.from, &c.to)), "{what}: {c:?}");
    }
    assert!(d.macros.iter().flatten().all(|t| d.lookup(t).is_some()), "{what}: a macro without a knob");
    let on: Vec<&Target> = d.macros.iter().flatten().collect();
    assert!((0..on.len()).all(|i| !on[..i].contains(&on[i])), "{what}: two macros on one knob");
}

#[test]
fn every_block_of_every_factory_patch_can_be_swapped() {
    let mut n = 0;
    for d in factory() {
        for b in d.patch.blocks.clone() {
            for kind in choices(&b.kind).map_or(vec![], |c| c.1) {
                let mut new = d.clone();
                let what = format!("{}: {} for {kind}", d.name, b.id);
                new.swap(&b.id, kind).unwrap_or_else(|e| panic!("{what}: {e}"));
                whole(&new, &what);
                n += 1;
            }
        }
    }
    println!("{n} swaps");
}

/// Swap block `id` of a factory patch for all others of its class; `check` gets the name, loudness and brightness next to the original's.
fn all_of(patch: &str, id: &str, check: impl Fn(&str, f64, f64)) {
    let d = factory().into_iter().find(|d| d.name == patch).unwrap();
    let was = sound(&d);
    let others = choices(&d.patch.blocks.iter().find(|b| b.id == id).unwrap().kind).unwrap().1;
    println!("{patch}, {id}: {:.4}, {:.0} Hz", rms(&was), bright(&was));
    std::thread::scope(|s| {
        let jobs: Vec<_> = others.iter().map(|k| {
            let mut d = d.clone();
            (k, s.spawn(move || { let notes = d.swap(id, k).unwrap(); (sound(&d), notes) }))
        }).collect();
        for (k, j) in jobs {
            let (y, notes) = j.join().unwrap();
            println!("  {k}: {:.4}, {:.0} Hz {notes:?}", rms(&y), bright(&y));
            check(k, 20.0 * (rms(&y) / rms(&was)).log10(), bright(&y) / bright(&was));
        }
    });
}

#[test]
fn a_swapped_filter_is_as_loud_and_about_as_bright() {
    all_of("Minimoog filter, part by part", "flt", |k, db, times| assert!(db.abs() < 4.5 && (0.5..1.6).contains(&times), "{k}: {db:.1} dB, {times:.2} times as bright"));
}
#[test]
fn a_swapped_oscillator_is_as_loud_and_about_as_bright() {
    all_of("ARP 2600 voice, part by part", "vco", |k, db, times| assert!(db.abs() < 3.0 && (0.8..1.25).contains(&times), "{k}: {db:.1} dB, {times:.2} times as bright"));
}
#[test]
fn a_swapped_envelope_plays_the_same_times() {
    all_of("ARP 2600 voice, part by part", "env", |k, db, times| assert!(db.abs() < 1.0 && (0.9..1.1).contains(&times), "{k}: {db:.1} dB, {times:.2} times as bright"));
}

/// There and back again: the cutoff is where it was, and so are the cables, the names on macros and the place in the window.
#[test]
fn swapping_back_restores_the_settings() {
    let d = factory().into_iter().find(|d| d.name == "Minimoog filter, part by part").unwrap();
    for kind in choices("ladder").unwrap().1 {
        let mut new = d.clone();
        new.layout.insert("flt".into(), [40.0, 50.0]);
        new.swap("flt", kind).unwrap();
        let inside = matches!(kind, "sh101_vcf" | "jp8_vcf"); // an amplifier goes, and comes back as another block
        new.swap("flt", "ladder").unwrap();
        assert_eq!(new.layout["flt"], [40.0, 50.0]);
        let knob = |d: &Doc, k: &str| d.lookup(&Target::Knob { block: "flt".into(), knob: k.into() }).map(|(k, v)| k.to_unit(v)).unwrap();
        for k in ["cutoff", "resonance"] {
            assert!((knob(&new, k) - knob(&d, k)).abs() < 0.03, "{kind}: {k} {:.3}, was {:.3}", knob(&new, k), knob(&d, k));
        }
        if !inside {
            for c in &d.patch.cables {
                let n = new.patch.cables.iter().find(|n| (&n.from, &n.to) == (&c.from, &c.to));
                assert!(n.is_some() || c.from == "keys.pitch" || c.from == "env.out", "{kind}: {c:?} is gone");
            }
        }
        whole(&new, kind);
    }
}

/// Differences between the copies and the automation move with the knob, also when it has another name on the new block.
#[test]
fn automation_follows_the_knob() {
    let mut d = factory().into_iter().find(|d| d.name == "Minimoog filter, part by part").unwrap();
    let of = |k: &str| Target::Knob { block: "flt".into(), knob: k.into() };
    let m = d.macros.iter().position(|t| t.as_ref() == Some(&of("cutoff"))).expect("cutoff is automated");
    d.swap("flt", "gritty_twin").unwrap();
    assert_eq!(d.macros[m], Some(of("lp_cutoff")));
}

/// A name made by the program follows the kind, a name that was given stays.
#[test]
fn names_follow() {
    let mut d = Doc::parse(r#"{"name":"x","patch":{"blocks":[{"id":"k","type":"host"}],"cables":[]}}"#).unwrap();
    d.add_block("buzzy_filter", None);
    let id = d.patch.blocks[1].id.clone();
    assert_eq!(id, "Wasp filter 1");
    d.swap(&id, "ladder").unwrap();
    assert_eq!(d.patch.blocks[1].id, "Minimoog filter 1");
    assert_eq!(circuit_clap::doc::shown("buzzy_filter1"), "Wasp filter 1");
    assert_eq!(circuit_clap::doc::shown("flt"), "flt");
}
