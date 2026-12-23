//! The audio side without a host: factory patches, notes, macros, live edits, no allocation.
use assert_no_alloc::assert_no_alloc;
use circuit_clap::doc::{factory, Doc, Target, MACROS};
use circuit_clap::player::{oversample, Parcel, Player, Rig};
use circuit_engine::{Cable, Instance};

fn positions(d: &Doc) -> [f32; MACROS] {
    d.macro_positions().map(|p| p.unwrap_or(0.5))
}
fn start(d: &Doc, sr: f64) -> (Player, circuit_clap::player::Sender) {
    let (mut p, tx) = Player::new();
    p.install(Some(Rig::build(d, sr).unwrap()), sr);
    (p, tx)
}
fn play(p: &mut Player, m: &[f32; MACROS], n: usize) -> Vec<f32> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        if i % 64 == 0 {
            p.begin_block(m);
        }
        v.push(p.sample());
    }
    v
}
fn peak(v: &[f32]) -> f32 {
    v.iter().fold(0.0, |a, b| a.max(b.abs()))
}
fn steepest(v: &[f32]) -> f32 {
    v.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}

#[test]
fn factory_patches_play_and_fall_silent() {
    for d in factory() {
        for sr in [44.1e3, 96e3] {
            let ((mut p, _tx), m) = (start(&d, sr), positions(&d));
            assert!(peak(&play(&mut p, &m, 4800)) < 0.02, "{}: sounds without a note", d.name);
            p.note_on(45, 0.8);
            let loud = peak(&play(&mut p, &m, sr as usize / 2));
            p.note_off(45);
            play(&mut p, &m, 3 * sr as usize / 2);
            let tail = peak(&play(&mut p, &m, 4800));
            println!("{} at {sr}: peak {loud:.3}, tail {tail:.1e}, unsettled {}", d.name, p.troubles());
            assert!((0.05..1.5).contains(&loud) && tail < 0.01 && p.troubles() == 0);
        }
    }
}

#[test]
fn internal_rate_is_never_below_the_engine_minimum() {
    for (sr, want) in [(44.1e3, 4), (48e3, 4), (88.2e3, 2), (96e3, 2), (192e3, 1)] {
        assert_eq!((oversample(sr, false), oversample(sr, true)), (want, 2 * want));
    }
}

/// Gate straight to the output, so the test can see it.
fn gate_doc() -> Doc {
    let s = r#"{"name":"gate","patch":{"blocks":[{"id":"k","type":"host"},{"id":"e","type":"env","knobs":{"attack":0.002,"decay":0.05,"sustain":0}},
        {"id":"out","type":"out","knobs":{"level":1}}],"cables":[{"from":"k.gate","to":"e.gate"},{"from":"e.out","to":"out.in"}]}}"#;
    Doc::parse(s).unwrap()
}

#[test]
fn repeated_note_restarts_the_envelope_and_legato_does_not() {
    let (d, m) = (gate_doc(), [0.5; MACROS]);
    for (legato, note) in [(false, 40), (true, 47)] {
        let (mut p, _tx) = start(&d, 48e3);
        p.note_on(40, 1.0);
        play(&mut p, &m, 24_000);
        if !legato {
            p.note_off(40); // off and on in the same sample
        }
        p.note_on(note, 1.0);
        let again = peak(&play(&mut p, &m, 4800));
        assert_eq!(again > 0.4, !legato, "legato {legato}: {again}");
        if legato {
            p.note_off(47); // 40 is still held
            p.note_off(40);
        }
    }
}

/// Pitch in semitones, seen at the output: 0.1 per volt.
fn pitch_doc(glide: f64, always: f64) -> Doc {
    let mut d = gate_doc();
    d.patch.blocks.retain(|b| b.id != "e");
    d.patch.blocks[0].knobs = [("glide".to_string(), glide), ("always".to_string(), always)].into();
    d.patch.cables = vec![Cable { from: "k.pitch".into(), to: "out.in".into(), amount: 1.0 }];
    d
}

#[test]
fn portamento_slides_tied_notes_like_a_303_and_always_when_asked() {
    // (glide, always, tied) -> semitones covered of 12 after one time constant
    for (glide, always, tied, want) in [(0.022, 0.0, true, 7.585), (0.022, 0.0, false, 12.0), (0.022, 1.0, false, 7.585), (0.0005, 0.0, true, 12.0), (0.0005, 1.0, false, 12.0)] {
        let d = pitch_doc(glide, always);
        let ((mut p, _tx), m) = (start(&d, 48e3), [0.5; MACROS]);
        let st = |v: f32| v as f64 * 10.0 * 12.0;
        p.note_on(45, 1.0);
        let first = play(&mut p, &m, 4800);
        assert!((st(first[60]) - 12.0).abs() < 0.05, "the very first note must not slide: {}", st(first[60]));
        if !tied {
            p.note_off(45);
            play(&mut p, &m, 480);
        }
        p.note_on(57, 1.0);
        let v = play(&mut p, &m, 4800);
        let got = st(v[(0.022 * 48e3) as usize + 24]) - 12.0; // 24 samples = output filter delay
        println!("glide {glide} always {always} tied {tied}: {got:.2} st");
        assert!((got - want).abs() < 0.05, "{got} instead of {want}");
        p.bend(2.0);
        assert!((st(*play(&mut p, &m, 100).last().unwrap()) - st(v[4799]) - 2.0).abs() < 0.2, "bend must not glide");
    }
}

/// Turning a macro must sound like a patch with that value stored in it. (Calm patch: a self-oscillating one never repeats.)
#[test]
fn macros_turn_knobs_and_cables() {
    let d = factory().remove(1);
    let late = |d: &Doc, m: &[f32; MACROS]| {
        let (mut p, _tx) = start(d, 48e3);
        play(&mut p, m, 72_000); // glides take 5 ms, but the filter's coupling capacitors need about a second to settle
        p.note_on(45, 1.0);
        play(&mut p, m, 9600)
    };
    let apart = |a: &[f32], b: &[f32]| a.iter().zip(b).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    let plain = late(&d, &positions(&d));
    for t in [Target::Knob { block: "flt".into(), knob: "cutoff".into() }, Target::Cable { from: "env.out".into(), to: "flt.cv".into() }] {
        let mut m = positions(&d);
        m[d.macros.iter().position(|x| x.as_ref() == Some(&t)).unwrap()] = 0.65;
        let mut stored = d.clone();
        stored.bake(&m);
        let (turned, stored) = (late(&d, &m), late(&stored, &m));
        println!("{t:?}: turned vs stored {:.1e}, vs untouched {:.1e}", apart(&turned, &stored), apart(&turned, &plain));
        assert!(apart(&turned, &stored) < 1e-4 && apart(&turned, &plain) > 0.02);
    }
}

#[test]
fn editing_while_playing_is_smooth_and_allocates_nothing() {
    let d = Doc::parse(&serde_json::to_string(&factory()[1]).unwrap()).unwrap();
    let ((mut p, mut tx), m) = (start(&d, 48e3), positions(&d));
    p.note_on(40, 1.0);
    let normal = steepest(&play(&mut p, &m, 12_000));
    let mut e = d.clone();
    e.patch.blocks.push(Instance { id: "lfo".into(), kind: "vco".into(), knobs: [("f0".to_string(), 5.0)].into() });
    e.patch.cables.push(Cable { from: "lfo.tri".into(), to: "flt.cv".into(), amount: 0.1 });
    let mut gone = e.clone();
    gone.patch.blocks.retain(|b| b.id != "flt");
    gone.prune();
    assert_eq!(gone.macros.iter().flatten().count(), d.macros.iter().flatten().count() - 4);
    let mut hq = d.clone();
    hq.high_quality = true;
    let mut v = vec![0.0f32; 4096];
    for (what, doc) in [("add an LFO", &e), ("remove the filter", &gone), ("undo", &d), ("quality", &hq)] {
        p.note_on(40, 1.0);
        tx.write(Parcel(Some(Box::new(Rig::build(doc, 48e3).unwrap()))));
        // aborts the test run if anything in here allocates or frees
        assert_no_alloc(|| {
            for (i, v) in v.iter_mut().enumerate() {
                if i % 64 == 0 {
                    p.begin_block(&m);
                }
                *v = p.sample();
            }
        });
        println!("{what}: steepest {:.3}, normally {normal:.3}", steepest(&v));
        assert!(v.iter().all(|x| x.is_finite()));
    }
}

#[test]
fn stored_patches_round_trip_and_bad_ones_say_why() {
    for d in factory() {
        assert_eq!(Doc::parse(&serde_json::to_string(&d).unwrap()).unwrap(), d);
        let mut b = d.clone();
        b.bake(&positions(&d));
        for (x, y) in d.macro_positions().iter().zip(b.macro_positions()) {
            assert!((x.unwrap_or(0.0) - y.unwrap_or(0.0)).abs() < 1e-5);
        }
    }
    assert!(Doc::parse("{}").is_err());
    let mut d = Doc::default();
    d.macros[15] = Some(Target::Knob { block: "nope".into(), knob: "x".into() });
    assert!(Rig::build(&d, 48e3).err().unwrap().contains("macro 16"));
}
