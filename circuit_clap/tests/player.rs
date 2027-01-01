//! The audio side without a host: factory patches, notes, macros, live edits, no allocation.
use nice_assert_no_alloc::assert_no_alloc;
use circuit_clap::doc::{Quality, factory, Doc, Target, MACROS};
use circuit_clap::player::{oversample, Parcel, Player, Rig};
use circuit_engine::{Cable, Instance};

fn positions(d: &Doc) -> [f32; MACROS] {
    d.macro_positions().map(|p| p.unwrap_or(0.5))
}
fn start(d: &Doc, sr: f64) -> (Player, circuit_clap::player::Sender) {
    let (mut p, tx) = Player::new();
    p.install(Some(Rig::build(d, sr, false).unwrap()), sr);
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
    for d in factory().into_iter().filter(|d| !d.is_effect()) {
        for sr in [44.1e3, 96e3] {
            let ((mut p, _tx), m) = (start(&d, sr), positions(&d));
            assert!(peak(&play(&mut p, &m, 4800)) < 0.02, "{}: sounds without a note", d.name);
            p.note_on(36, 0.8);
            let loud = peak(&play(&mut p, &m, sr as usize / 2));
            p.note_off(36);
            play(&mut p, &m, 3 * sr as usize / 2);
            let tail = peak(&play(&mut p, &m, 4800));
            println!("{} at {sr}: peak {loud:.3}, tail {tail:.1e}, unsettled {}", d.name, p.troubles());
            assert!((0.04..1.5).contains(&loud) && tail < 0.01 && p.troubles() == 0); // the Jupiter-8 voice peaks at 0.050
        }
    }
}

/// The decay knob must work on a note as hosts draw them (velocity 100), and an accent must still take the shortest decay.
#[test]
fn the_basslines_decay_works_at_an_ordinary_velocity() {
    let d = factory().into_iter().find(|d| d.name == "TB-303, the whole sound board").unwrap();
    let late = |velocity: f32, decay: f32| {
        let ((mut p, _tx), mut m) = (start(&d, 48e3), positions(&d));
        m[3] = decay;
        play(&mut p, &m, 9600);
        p.note_on(36, velocity / 127.0);
        play(&mut p, &m, 12000);
        let v = play(&mut p, &m, 9600); // from a quarter of a second on: how bright it still is
        let power = |x: &mut dyn Iterator<Item = f32>| x.map(|a| a * a).sum::<f32>().sqrt();
        power(&mut v.windows(2).map(|w| w[1] - w[0])) / power(&mut v.iter().copied())
    };
    let [short, long, hit_short, hit_long] = [(100.0, 0.0), (100.0, 1.0), (127.0, 0.0), (127.0, 1.0)].map(|(v, k)| late(v, k));
    println!("velocity 100: {short:.4} {long:.4}; 127: {hit_short:.4} {hit_long:.4}");
    assert!(long > 1.3 * short && (hit_long / hit_short - 1.0).abs() < 0.05);
}

#[test]
fn internal_rate_is_never_below_the_engine_minimum() {
    for (sr, want) in [(44.1e3, 4), (48e3, 4), (88.2e3, 2), (96e3, 2), (192e3, 1)] {
        assert_eq!([Quality::Draft, Quality::Normal, Quality::High].map(|q| oversample(sr, q)), [(want / 2).max(1), want, 2 * want]);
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

/// Pitch at the output: 0.1 per volt.
fn pitch_doc(glide: f64, shape: f64, always: f64) -> Doc {
    let mut d = gate_doc();
    d.patch.blocks.retain(|b| b.id != "e");
    d.patch.blocks[0].knobs = [("glide", glide), ("shape", shape), ("always", always)].map(|(k, v)| (k.to_string(), v)).into();
    d.patch.cables = vec![Cable { from: "k.pitch".into(), to: "out.in".into(), amount: 1.0 }];
    d.prune();
    d
}
fn semitones(v: f32) -> f64 {
    v as f64 * 120.0 - 12.0 // relative to note 45
}

#[test]
fn portamento_glides_tied_notes_in_the_chosen_shape() {
    let m = [0.5; MACROS];
    let rc = |t: f64| 12.0 * (1.0 - (-t / 0.022).exp()); // the acid bassline's
    // (glide, shape, always, tied) -> semitones of 12 covered after 1/4, 1/2 and all of the glide time
    let cases: [(f64, f64, f64, bool, [f64; 3]); 7] = [
        (0.11, 0.0, 0.0, true, [3.0, 6.0, 12.0]),
        (0.11, 1.0, 0.0, true, [rc(0.0275), rc(0.055), 12.0]),
        (0.11, -1.0, 0.0, true, [12.0 - rc(0.0825), 12.0 - rc(0.055), 12.0]), // the same curve backwards
        (0.4, 0.0, 0.0, true, [3.0, 6.0, 12.0]),
        (0.11, 0.0, 0.0, false, [12.0; 3]),
        (0.11, 0.0, 1.0, false, [3.0, 6.0, 12.0]),
        (0.001, 1.0, 1.0, true, [12.0; 3]),
    ];
    for (glide, shape, always, tied, want) in cases {
        let (mut p, _tx) = start(&pitch_doc(glide, shape, always), 48e3);
        p.note_on(45, 1.0);
        let first = play(&mut p, &m, 4800);
        assert!(semitones(first[60]).abs() < 0.05, "the very first note must not glide");
        if !tied {
            p.note_off(45);
            play(&mut p, &m, 480);
        }
        p.note_on(57, 1.0);
        let v = play(&mut p, &m, 24_000);
        let got = [0.25, 0.5, 1.0].map(|x| semitones(v[(x * glide.max(0.01) * 48e3) as usize + 24])); // 24 = output filter delay
        println!("glide {glide} shape {shape} always {always} tied {tied}: {got:.2?}");
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 0.1, "{got:?} instead of {want:?}");
        }
        assert!(v[60..].windows(2).all(|w| w[1] >= w[0] - 1e-4), "must never turn back or overshoot");
        p.bend(2.0);
        assert!((semitones(*play(&mut p, &m, 100).last().unwrap()) - 14.0).abs() < 0.05, "bend must not glide");
    }
}

#[test]
fn a_new_note_in_the_middle_of_a_glide_starts_from_where_the_pitch_is() {
    let (m, (mut p, _tx)) = ([0.5; MACROS], start(&pitch_doc(0.1, 0.0, 0.0), 48e3));
    p.note_on(45, 1.0);
    play(&mut p, &m, 4800);
    p.note_on(57, 1.0);
    let a = play(&mut p, &m, 2400);
    p.note_on(45, 1.0);
    let b = play(&mut p, &m, 9600);
    let all: Vec<f32> = a.into_iter().chain(b).collect();
    assert!(steepest(&all) * 120.0 < 0.01, "the pitch jumped by {} st", steepest(&all) * 120.0);
    assert!(semitones(*all.last().unwrap()).abs() < 0.05);
}

/// Turning a macro must sound like a patch with that value stored in it. (Calm patch: a self-oscillating one never repeats.)
#[test]
fn macros_turn_knobs_and_cables() {
    let d = factory().remove(2);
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
    let d = Doc::parse(&serde_json::to_string(&factory()[2]).unwrap()).unwrap();
    let ((mut p, mut tx), m) = (start(&d, 48e3), positions(&d));
    p.note_on(40, 1.0);
    let normal = steepest(&play(&mut p, &m, 12_000));
    let mut e = d.clone();
    e.patch.blocks.push(Instance { id: "lfo".into(), kind: "vco".into(), knobs: [("f0".to_string(), 5.0)].into(), bom: Default::default(), ..Default::default() });
    e.patch.cables.push(Cable { from: "lfo.tri".into(), to: "flt.cv".into(), amount: 0.1 });
    let mut gone = e.clone();
    gone.patch.blocks.retain(|b| b.id != "flt");
    gone.prune();
    assert_eq!(gone.macros.iter().flatten().count(), d.macros.iter().flatten().count() - 5);
    let mut hq = d.clone();
    hq.quality = Quality::High;
    let mut v = vec![0.0f32; 4096];
    for (what, doc) in [("add an LFO", &e), ("remove the filter", &gone), ("undo", &d), ("quality", &hq)] {
        p.note_on(40, 1.0);
        tx.write(Parcel(Some(Box::new(Rig::build(doc, 48e3, false).unwrap()))));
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
    // a file from before the drawn view, without positions
    let mut old: serde_json::Value = serde_json::to_value(Doc::default()).unwrap();
    old.as_object_mut().unwrap().remove("layout");
    assert_eq!(Doc::parse(&old.to_string()).unwrap(), Doc::default());
    assert!(Doc::parse("{}").is_err());
    let mut d = Doc::default();
    d.macros[15] = Some(Target::Knob { block: "nope".into(), knob: "x".into() });
    assert!(Rig::build(&d, 48e3, false).err().unwrap().contains("macro 16"));
}

#[test]
fn looking_inside_while_parts_change_allocates_nothing() {
    let mut doc = factory().into_iter().find(|d| d.name.starts_with("TB-303")).unwrap();
    let at = doc.patch.blocks.iter().position(|b| b.kind == "acid_filter").unwrap();
    let (mut p, mut tx) = Player::new();
    p.install(Some(Rig::build(&doc, 48e3, false).unwrap()), 48e3);
    p.probe.block.store(at + 1, std::sync::atomic::Ordering::Relaxed);
    p.probe.node.store(5, std::sync::atomic::Ordering::Relaxed);
    let m = doc.macro_positions().map(|m| m.unwrap_or(0.5));
    p.note_on(40, 0.9);
    let (mut last, mut steepest, mut jump) = (0.0f32, 0.0f32, 0.0f32);
    for (n, c) in ["18n", "47n", "4.7n", "18n"].iter().enumerate() {
        doc.patch.blocks[at].bom.insert("C18".into(), c.to_string());
        tx.write(Parcel(Some(Box::new(Rig::build(&doc, 48e3, false).unwrap()))));
        assert_no_alloc(|| {
            for block in 0..100 {
                p.begin_block(&m);
                for i in 0..64 {
                    let v = p.sample();
                    if (block, i) == (0, 0) && n > 0 { jump = jump.max((v - last).abs()) } else { steepest = steepest.max((v - last).abs()) }
                    last = v;
                }
            }
        });
    }
    assert!(jump <= 1.2 * steepest, "a click of {jump} against {steepest}");
    let r = p.probe.read().unwrap();
    assert!(r.nodes[1] == [12.0; 4] && r.nodes[6][1] > r.nodes[6][0]);
    assert_eq!(p.troubles(), 0);
}

/// Draft must stay solvable and close; it is what the acid bassline board plays in.
#[test]
fn draft_plays_every_factory_patch_and_rendering_switches_to_high() {
    std::thread::scope(|s| for d in factory() {
        s.spawn(move || {
            let run = |q: Quality| {
                let mut d = d.clone();
                d.quality = q;
                let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
                p.note_on(36, 0.9);
                let v = play(&mut p, &m, 24_000);
                (v, p.troubles(), p.oversampling())
            };
            let ((high, ..), (draft, bad, os), (normal, ..)) = (run(Quality::High), run(Quality::Draft), run(Quality::Normal));
            let off = |v: &[f32]| (v.iter().zip(&high).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / high.iter().map(|b| b * b).sum::<f32>()).sqrt();
            println!("{}: draft {:.2} % and normal {:.2} % from high, unsettled {bad}", d.name, 100.0 * off(&draft), 100.0 * off(&normal));
            assert!(os == 2 && bad == 0, "{}: {bad} unsettled", d.name);
        });
    });
    let mut d = factory().into_iter().rfind(|d| !d.is_effect()).unwrap();
    assert!(d.quality == Quality::Draft && d.render_high);
    assert_eq!([false, true].map(|r| Rig::build(&d, 48e3, r).unwrap().oversample), [2, 8]);
    d.render_high = false;
    assert_eq!(Rig::build(&d, 48e3, true).unwrap().oversample, 2);
    // files from before the choice existed
    let mut old: serde_json::Value = serde_json::to_value(Doc::default()).unwrap();
    let o = old.as_object_mut().unwrap();
    (o.remove("quality"), o.remove("render_high"), o.insert("high_quality".into(), true.into()));
    assert_eq!(Doc::parse(&old.to_string()).unwrap().quality, Quality::High);
}

#[test]
fn a_master_preset_loads_its_modules() {
    let src = |own: &str| format!(r#"{{"name":"m","patch":{{"blocks":[{{"id":"b","type":"acid_bassline","load":"Acid line"{own}}},{{"id":"o","type":"out"}}],"cables":[]}}}}"#);
    let knobs = |s: &str| Doc::parse(s).unwrap().patch.blocks[0].knobs.clone();
    let plain = knobs(&src(""));
    let own = knobs(&src(r#","knobs":{"cutoff":0.1}"#));
    assert!(plain["resonance"] == 0.8 && own["resonance"] == 0.8 && plain["cutoff"] != 0.1 && own["cutoff"] == 0.1);
    let e = Doc::parse(&src("").replace("Acid line", "nothing")).unwrap_err();
    assert!(e.contains("nothing"), "{e}");
    // what is saved is complete: loading it needs no module presets
    for d in factory() {
        let s = serde_json::to_string(&d).unwrap();
        assert!(!s.contains("\"load\""));
        assert_eq!(serde_json::from_str::<Doc>(&s).unwrap(), d);
    }
}

/// Accents, slides and rests of the first pattern, heard on the control board's own gate, at the host's tempo.
#[test]
fn the_sequencer_keeps_the_hosts_tempo() {
    let mut d = factory().into_iter().find(|d| d.name.contains("sequencer")).unwrap();
    d.patch.blocks.retain(|b| b.kind == "control" || b.kind == "out");
    d.patch.cables = vec![Cable { from: "keys.gate".into(), to: "out.in".into(), amount: 1.0 }];
    d.macros.clear();
    for (bpm, step) in [(120.0, 6000), (150.0, 4800)] {
        let (mut p, _tx) = start(&d, 48e3);
        p.tempo(bpm);
        play(&mut p, &[0.5; MACROS], 64);
        p.note_on(36, 0.8);
        let v = play(&mut p, &[0.5; MACROS], 17 * step);
        let starts: Vec<usize> = (1..v.len()).filter(|&i| v[i] > 0.1 && v[i - 1] <= 0.1).map(|i| i / (step / 10)).collect();
        println!("{bpm}: {starts:?}");
        assert!(starts.iter().all(|t| t % 10 == 0), "off the grid: {starts:?}");
        let patt = &d.patch.blocks[0].setup.as_ref().unwrap().patterns[0];
        let want: Vec<usize> = (0..17).map(|i| i % 16).enumerate().filter(|&(n, i)| patt[i].on && (n == 0 || !(patt[(i + 15) % 16].on && patt[(i + 15) % 16].slide))).map(|(n, _)| 10 * n).collect();
        assert_eq!(starts, want);
    }
}

#[test]
fn legato_restarts_the_envelopes_only_if_asked() {
    for restart in [false, true] {
        let mut d = gate_doc();
        d.play.restart = restart;
        let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
        p.note_on(36, 0.8);
        let first = peak(&play(&mut p, &m, 4800));
        play(&mut p, &m, 24000);
        p.note_on(43, 0.8);
        let second = peak(&play(&mut p, &m, 4800));
        play(&mut p, &m, 24000);
        p.note_off(43); // back to the key still down: never a new start
        let back = peak(&play(&mut p, &m, 4800));
        assert!(if restart { second > 0.8 * first } else { second < 0.05 * first }, "restart {restart}: {first} then {second}");
        assert!(back < 0.05 * first, "restart {restart}: {back} on return");
    }
}

fn poly(name: &str, voices: usize) -> Doc {
    let mut d = factory().into_iter().find(|d| d.name == name).unwrap_or_else(|| panic!("{name}?"));
    d.play.voices = voices;
    d.quality = Quality::Draft;
    d
}

/// As the host does it: whole blocks.
fn blocks(p: &mut Player, m: &[f32; MACROS], n: usize) -> Vec<f32> {
    let mut v = vec![0.0; n * 256];
    for b in v.chunks_mut(256) {
        p.begin_block(m);
        p.render(b);
    }
    v
}

#[test]
fn chords_play_every_factory_patch_and_fall_silent() {
    std::thread::scope(|s| {
        for name in factory().into_iter().filter(|d| !d.is_effect()).map(|d| d.name) {
            s.spawn(move || {
                let peaks: Vec<f32> = [1, 4, 8].into_iter().map(|n| {
                    let mut d = poly(&name, n);
                    if name == "Polivoks feedback" {
                        d.quality = Quality::Normal; // as saved: this one is chaotic, and in draft a sample or two may stay unsettled, whatever the envelopes
                    }
                    let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
                    [36, 43, 48, 52, 55, 60, 64, 67][..n].iter().for_each(|k| p.note_on(*k, 0.8));
                    let loud = peak(&blocks(&mut p, &m, 60));
                    (36..68).for_each(|k| p.note_off(k));
                    blocks(&mut p, &m, 280);
                    let tail = peak(&blocks(&mut p, &m, 10));
                    assert!(tail < 0.03 && p.troubles() == 0, "{name} with {n}: tail {tail}, troubles {}", p.troubles());
                    loud
                }).collect();
                println!("{name}: peak with 1, 4 and 8 keys {peaks:.2?}");
                // with patterns on keys, only the lowest keys here have one
                // The drum's voices fall together differently with the last digit of a rounding (another processor, or the thermal voltage 1e-14 higher):
                // eight keys 0.64 to 0.96, one key 0.11 to 0.13.
                let most = if name.starts_with("Bass++") { 12.0 } else { 8.5 };
                assert!(peaks[2] < most * peaks[0] && (peaks[1] > 1.5 * peaks[0] || name.contains("sequencer") || name.starts_with("TB-303 acid")));
            });
        }
    });
}

#[test]
fn keys_beyond_the_last_voice_take_the_oldest_and_nothing_allocates() {
    let mut d = gate_doc(); // no sustain: only new notes are heard
    d.play.voices = 2;
    let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
    let mut out = vec![0.0; 256];
    assert_no_alloc(|| {
        for (i, key) in [36, 40, 43, 47, 36].into_iter().enumerate() {
            p.note_on(key, 0.8);
            let mut top = 0.0f32;
            for _ in 0..80 {
                p.begin_block(&m);
                p.render(&mut out);
                top = top.max(peak(&out));
            }
            assert!(top > 0.1, "key {i} was not played: {top}");
        }
        [36, 40, 43, 47].into_iter().for_each(|k| p.note_off(k));
        p.begin_block(&m);
        p.render(&mut out);
    });
}

#[test]
fn eight_voices_on_two_threads_allocate_nothing() {
    let d = poly("TB-303, the whole sound board", 8);
    let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
    let mut out = vec![0.0; 256];
    assert_no_alloc(|| {
        for i in 0..100u8 {
            p.note_on(30 + i % 40, 0.7);
            p.begin_block(&m);
            p.render(&mut out);
            p.note_off(24 + i % 40);
        }
    });
    assert_eq!(p.troubles(), 0);
}

#[test]
fn the_number_of_voices_changes_under_held_keys() {
    let ((mut p, mut tx), m) = (start(&poly("TB-303, the whole sound board", 1), 48e3), positions(&poly("TB-303, the whole sound board", 1)));
    p.note_on(36, 0.8);
    p.note_on(43, 0.8);
    let before = blocks(&mut p, &m, 40);
    for n in [4, 8, 2, 1] {
        tx.write(Parcel(Some(Box::new(Rig::build(&poly("TB-303, the whole sound board", n), 48e3, false).unwrap()))));
        let v = blocks(&mut p, &m, 40);
        assert!(peak(&v[4096..]) > 0.3 * peak(&before[4096..]), "{n} voices: the held keys fell silent");
        assert!((v[0] - before[before.len() - 1]).abs() < 3.0 * steepest(&before).max(0.2), "{n}: a jump");
    }
    p.note_off(36);
    p.note_off(43);
    blocks(&mut p, &m, 280);
    assert!(peak(&blocks(&mut p, &m, 10)) < 0.01);
}

/// What the effect version does with the sound that comes in: silence stays silence, a wave comes out treated, and the same patch in the
/// instrument, which has no input, is silent.
#[test]
fn effects_treat_what_comes_in() {
    for mut d in factory().into_iter().filter(|d| d.is_effect()) {
        // hold the resonators still: their LFO would change the loudness between two measurements
        if let Some(b) = d.patch.blocks.iter_mut().find(|b| b.kind == "resonators") { b.knobs.insert("lfo_depth".into(), 0.0); }
        for sr in [44.1e3, 96e3] {
            let ((mut p, _tx), m) = (start(&d, sr), positions(&d));
            let mut run = |volume: f32, listen: bool| {
                let mut v: Vec<f32> = (0..sr as usize).map(|i| volume * (2.0 * std::f32::consts::PI * 110.0 * i as f32 / sr as f32).sin()).collect();
                for b in v.chunks_mut(256) {
                    p.begin_block(&m);
                    if listen { p.treat(b) } else { p.render(b) }
                }
                peak(&v[v.len() / 2..])
            };
            let (quiet, deaf, soft, loud) = (run(0.0, true), run(0.5, false), run(0.01, true), run(0.5, true)); // the loud one last: echoes go on
            println!("{} at {sr}: {quiet:.1e}, {soft:.3}, {loud:.3}, not listening {deaf:.1e}, {} late, {} unsettled", d.name, p.latency(), p.troubles());
            let hiss = if d.name.contains("echo") || d.name.contains("delay") { 3e-3 } else { 1e-6 }; // delay chips are never quite silent
            assert!(quiet < hiss && deaf < hiss.max(1e-3 * loud) && loud > 0.08 && loud < 1.0 && p.troubles() == 0);
            // 50 times louder in: a distortion squashes that, the resonators, the echoes, the tape and the tube box as it opens keep it in proportion
            let grows = loud / soft;
            assert!(if d.name.contains("resonators") || d.name.contains("tape machine") || d.name.contains("tube box") || d.name.contains("echo") || d.name.contains("delay") { (35.0..60.0).contains(&grows) } else { soft > 0.01 && (1.0..25.0).contains(&grows) }, "{grows}");
            assert_eq!(p.latency(), if [false, true].iter().any(|r| oversample(sr, d.quality_when(*r)) > 1) { 47 } else { 0 }); // the filters of the oversampling
        }
    }
}

/// Nothing to hear, nothing computed: after three seconds of silence the voices stop, a key or a sound wakes them, and an echo that is still to come is not cut off.
#[test]
fn silence_sends_it_to_sleep_and_a_key_wakes_it() {
    let d = poly("Minimoog filter, part by part", 8);
    let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
    let secs = |s: f64| (s * 48e3 / 256.0) as usize;
    blocks(&mut p, &m, secs(4.0));
    assert_eq!(p.awake(), 0, "nobody played yet");
    p.note_on(40, 0.9);
    let first = blocks(&mut p, &m, secs(0.3));
    assert!(peak(&first) > 0.02 && p.awake() == 4, "one key needs one team of four, not {}", p.awake());
    // the same note from a player that never slept: nothing of its beginning may be missing
    let (mut q, _tq) = start(&d, 48e3);
    q.note_on(40, 0.9);
    let fresh = blocks(&mut q, &m, secs(0.3));
    let loud = |v: &[f32]| (v.iter().map(|v| v * v).sum::<f32>() / v.len() as f32).sqrt();
    assert!((loud(&first[..4800]) / loud(&fresh[..4800]) - 1.0).abs() < 0.1, "{} against {}", loud(&first[..4800]), loud(&fresh[..4800]));
    blocks(&mut p, &m, secs(5.0));
    assert_eq!(p.awake(), 4, "a key that is down keeps it awake");
    p.note_off(40);
    let mut tail = blocks(&mut p, &m, secs(12.0));
    assert_eq!(p.awake(), 0, "still busy: {}", peak(&tail.split_off(secs(11.0) * 256)));
}

#[test]
fn every_effect_falls_asleep_without_input_and_echoes_are_not_cut_off() {
    let all: Vec<_> = factory().into_iter().filter(|d| d.is_effect()).collect();
    std::thread::scope(|s| for d in all { s.spawn(move || {
        let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
        let mut hear = |x: &dyn Fn(usize) -> f32, seconds: f64| -> (Vec<f32>, usize) {
            let mut v: Vec<f32> = (0..(seconds * 48e3) as usize).map(x).collect();
            for b in v.chunks_mut(256) { p.begin_block(&m); p.treat(b); }
            (v, p.awake())
        };
        let hum = |i: usize| if i < 4800 { 0.4 * (i as f32 * 0.05).sin() } else { 0.0 };
        let (v, _) = hear(&hum, 2.9);
        // whatever is louder than -50 dB comes less than three seconds before the end of the sound
        let (rest, awake) = hear(&|_| 0.0, 27.0);
        let last = [&v[..], &rest].concat().iter().rposition(|v| v.abs() > 6e-3).unwrap_or(0) as f64 / 48e3;
        println!("{}: last heard after {last:.2} s, {awake} awake, end {:.1e}", d.name, peak(&rest[rest.len() - 4800..]));
        assert!(awake == 0 && peak(&rest[rest.len() - 4800..]) == 0.0, "{}: still busy, last heard after {last} s", d.name);
        let (v, awake) = hear(&hum, 0.2);
        assert!(awake > 0 && peak(&v) > 0.05, "{}: did not wake up", d.name);
    }); });
}

#[test]
fn every_instrument_falls_asleep_after_its_last_note() {
    let all: Vec<_> = factory().into_iter().filter(|d| !d.is_effect()).collect();
    std::thread::scope(|s| for part in all.chunks(all.len().div_ceil(8)) { s.spawn(move || for d in part {
        let ((mut p, _tx), m) = (start(&poly(&d.name, d.play.voices), 48e3), positions(d));
        p.note_on(36, 0.9);
        blocks(&mut p, &m, 60);
        p.note_off(36);
        let until = (0..60).find(|_| { blocks(&mut p, &m, 94); p.awake() == 0 }); // half a second at a time
        let left = blocks(&mut p, &m, 94);
        println!("{}: asleep after {:?} s, left {:.1e}", d.name, until.map(|n| n as f64 / 2.0 + 0.5), peak(&left));
        assert!(until.is_some(), "{}: awake for ever", d.name);
    }); });
}

fn staged() -> Vec<(Doc, String)> {
    let kinds: Vec<&str> = circuit_engine::blocks::stage::all().map(|s| s.0).collect();
    factory().into_iter().filter_map(|d| { let b = d.patch.blocks.iter().find(|b| kinds.contains(&b.kind.as_str()))?.id.clone(); Some((d, b)) }).collect()
}

/// Every patch whose circuits have more models, in all of them: about as loud as Normal, nothing unsettled, also with four voices.
#[test]
fn stages_play_alike() {
    assert!(staged().len() >= 5);
    let all = staged();
    std::thread::scope(|s| for (d, _) in all.iter().filter(|d| !d.0.is_effect()) {
        s.spawn(move || {
            for voices in [1, 4] {
                let loud: Vec<f32> = [Quality::Normal, Quality::Draft, Quality::High].iter().map(|q| {
                    let mut d = d.clone();
                    (d.quality, d.play.voices) = (*q, voices);
                    let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
                    p.note_on(45, 0.8);
                    p.note_on(52, 0.8);
                    let v = play(&mut p, &m, 24_000);
                    assert!(v.iter().all(|v| v.is_finite()) && peak(&v) < 3.0, "{} {q:?}", d.name);
                    (v[4800..].iter().map(|v| v * v).sum::<f32>() / (v.len() - 4800) as f32).sqrt()
                }).collect();
                println!("{} x{voices}: draft {:+.2} dB, hq {:+.2} dB", d.name, 20.0 * (loud[1] / loud[0]).log10(), 20.0 * (loud[2] / loud[0]).log10());
                assert!(loud[1..].iter().all(|l| (20.0 * (l / loud[0]).log10()).abs() < 1.0), "{} x{voices}: {loud:?}", d.name);
            }
        });
    });
}

/// Opening a drawing while a note sounds changes that block's model: no click, no dropout, and only then does the meter read voltages.
#[test]
fn a_drawing_opened_in_draft_shows_voltages() {
    use std::sync::atomic::Ordering::Relaxed;
    std::thread::scope(|s| for (mut d, id) in staged().into_iter().filter(|d| !d.0.is_effect()) { s.spawn(move ||
        for q in [Quality::Draft, Quality::High] {
            d.quality = q;
            // a circuit without a model for HQ plays its Normal there, which is the one that is drawn
            let hq = circuit_engine::blocks::stage::has(circuit_engine::blocks::stage::Stage::Hq, &d.patch.blocks.iter().find(|b| b.id == id).unwrap().kind);
            let drawn = q == Quality::High && !hq;
            let ((mut p, mut tx), m) = (start(&d, 48e3), positions(&d));
            p.note_on(45, 0.8);
            let probe = p.probe.clone();
            probe.block.store(d.patch.blocks.iter().position(|b| b.id == id).unwrap() + 1, Relaxed);
            let before = play(&mut p, &m, 14_400);
            assert!(probe.read().is_some() == drawn, "{} {q:?}: read another circuit's nodes", d.name);
            for open in [Some(&id), None] {
                tx.write(Parcel(Some(Box::new(Rig::build_open(&d, 48e3, false, open).unwrap()))));
                let after = play(&mut p, &m, 14_400);
                let (a, b) = (peak(&before), peak(&after));
                println!("{} {q:?} {open:?}: peak {a:.3} then {b:.3}, steepest {:.3} then {:.3}", d.name, steepest(&before), steepest(&after));
                assert!(b < 2.0 * a + 0.05 && b > 0.05 * a, "{} {q:?}: {a} then {b}", d.name);
                assert!(steepest(&after) < 1.7 * steepest(&before) + 0.02, "{} {q:?}: a click", d.name);
                assert_eq!(probe.read().is_some(), true, "{}", d.name);
            }
            // a render does not care what is open
            d.render_high = true;
            let r = Rig::build_open(&d, 48e3, true, Some(&id)).unwrap();
            p.install(Some(r), 48e3);
            p.note_on(45, 0.8);
            let seq = probe.read().unwrap().seq;
            play(&mut p, &m, 9600);
            assert_eq!(probe.read().unwrap().seq == seq, hq, "{} {q:?}", d.name);
        }
    ); });
}

/// The host moves a macro for one note (CLAP's modulation per note): that note sounds as if the macro stood there for all, the others do not change.
#[test]
fn a_macro_can_move_for_one_note_only() {
    let mut d = factory().into_iter().find(|d| d.name == "TB-303 filter, part by part").unwrap();
    d.play.voices = 4;
    (d.play.spread.noise, d.play.spread.drift, d.play.spread.resistors, d.play.spread.capacitors, d.play.spread.transistors, d.play.spread.tuning) = (false, 0.0, 0.0, 0.0, 0.0, 0.0);
    let m = d.macros.iter().position(|t| matches!(t, Some(Target::Knob { knob, .. }) if knob == "cutoff")).unwrap();
    let base = { let mut b = positions(&d); b[m] = 0.3; b };
    let with = |x: f32| { let mut b = base; b[m] = x; b };
    // notes with their numbers; which of them the host moves, and how far; where the macro stands for all
    let sound = |notes: &[(u8, i32)], moves: &[(i32, f32)], all: f32, stand: f32| -> Vec<f32> {
        let (mut p, _tx) = start(&d, 48e3);
        let mut y = vec![];
        for block in 0..60 {
            p.begin_block_with(&with(all), &with(stand));
            if block == 1 {
                notes.iter().for_each(|(n, id)| p.note_on_as(*n, 0.5, Some(*id), 0));
                moves.iter().for_each(|(id, by)| p.move_for_note(*id, m, *by));
            }
            let mut o = vec![0.0; 256];
            p.render(&mut o);
            y.extend(o);
        }
        y
    };
    let far = |a: &[f32], b: &[f32]| { let (e, p) = a.iter().zip(b).fold((0.0, 0.0), |(e, p), (a, b)| (e + (a - b).powi(2), p + b * b)); (e / p).sqrt() };
    let one = [(40, 7)];
    let own = sound(&one, &[(7, 0.4)], 0.3, 0.3);
    assert!(far(&own, &sound(&one, &[], 0.7, 0.7)) < 0.05, "{}", far(&own, &sound(&one, &[], 0.7, 0.7)));
    assert!(far(&own, &sound(&one, &[], 0.3, 0.3)) > 0.2);
    // it stands in for the modulation of all notes, and does not add to it
    assert!(far(&sound(&one, &[(7, 0.4)], 0.1, 0.3), &own) < 0.05);
    // a number nobody plays
    assert_eq!(far(&sound(&one, &[(8, 0.4)], 0.3, 0.3), &sound(&one, &[], 0.3, 0.3)), 0.0);
    // two notes, one moved: the sum of the two alone
    let (a, b) = (sound(&one, &[(7, 0.4)], 0.3, 0.3), sound(&[(47, 9)], &[], 0.3, 0.3));
    let (rest, both) = (sound(&[], &[], 0.3, 0.3), sound(&[(40, 7), (47, 9)], &[(7, 0.4)], 0.3, 0.3));
    let sum: Vec<f32> = a.iter().zip(&b).zip(&rest).map(|((a, b), r)| a + b - r).collect();
    println!("two notes, one moved: {:.1e} from the two alone", far(&both, &sum));
    assert!(far(&both, &sum) < 0.05);
}

/// The host hears which notes are over: at once when a voice is taken, and when all has died away; never while a note can still be heard.
#[test]
fn the_host_hears_which_notes_have_ended() {
    let mut d = factory().into_iter().find(|d| d.name == "TB-303 filter, part by part").unwrap();
    for voices in [1, 2] {
        d.play.voices = voices;
        let (mut p, _tx) = start(&d, 48e3);
        let m = positions(&d);
        let ids = |p: &mut Player| { let (e, n) = p.take_ended(); e[..n].iter().map(|e| e.0).collect::<Vec<_>>() };
        let play = |p: &mut Player, s: f64| (0..(s * 48e3 / 512.0) as usize).for_each(|_| { p.begin_block(&m); p.render(&mut [0.0; 512]) });
        play(&mut p, 0.05);
        for (n, id) in [(40, 1), (43, 2), (47, 3)] {
            p.note_on_as(n, 0.5, Some(id), 0);
            play(&mut p, 0.05);
        }
        // all three keys are down: mono goes back to the others later, with two voices the first one lost its voice but is held
        assert!(ids(&mut p).is_empty());
        p.note_off(47);
        play(&mut p, 0.05);
        assert_eq!(ids(&mut p), if voices == 1 { vec![3] } else { vec![] }, "{voices} voices");
        p.note_off(43);
        p.note_off(40);
        play(&mut p, 12.0);
        assert_eq!(p.awake(), 0);
        let mut rest = ids(&mut p);
        rest.sort();
        assert_eq!(rest, if voices == 1 { vec![1, 2] } else { vec![1, 2, 3] });
    }
}

/// Copies in stereo: the first copy plays left, the second right, each as if it were alone with its settings; macros and modulation per note reach both.
#[test]
fn copies_play_left_and_right() {
    let far = |a: &[f32], b: &[f32]| { let (e, p) = a.iter().zip(b).fold((0.0, 0.0), |(e, p), (a, b)| (e + (a - b).powi(2), p + b * b)); (e / p).sqrt() };
    for (name, knob) in [("TB-303 filter, part by part", "cutoff"), ("RE-501 tape echo", "rate")] {
        let Some(mut d) = factory().into_iter().find(|d| d.name.contains(name) && (knob != "rate" || d.is_effect())) else { panic!("{name}") };
        let effect = d.is_effect();
        d.play.spread = circuit_engine::circuit::Spread { noise: false, drift: 0.0, resistors: 0.0, capacitors: 0.0, transistors: 0.0, tuning: 0.0, ..d.play.spread };
        for b in &mut d.patch.blocks {
            for (k, v) in [("hiss", 0.0), ("wow", 0.0), ("jitter", 0.0)] {
                if b.knobs.contains_key(k) { b.knobs.insert(k.into(), v); }
            }
        }
        let (m, t) = d.macros.iter().enumerate().find_map(|(m, t)| match t { Some(Target::Knob { knob: k, .. }) if k == knob => Some((m, t.clone().unwrap())), _ => None }).unwrap_or_else(|| panic!("{name}: {:?}", d.macros.iter().flatten().collect::<Vec<_>>()));
        let base = { let mut b = positions(&d); b[m] = 0.3; b };
        let run = |d: &Doc, at: f32, by: f32| {
            let (mut p, _tx) = start(d, 48e3);
            let (mut l, mut r) = (vec![], vec![]);
            let mut now = base;
            now[m] = at;
            for block in 0..70usize {
                p.begin_block(&now);
                if block == 10 { p.note_on_as(40, 0.5, Some(5), 0); }
                if block == 10 && by != 0.0 { p.move_for_note(5, m, by); }
                let tone = |c: usize| -> Vec<f32> { (0..256).map(|i| if block < 10 { 0.0 } else { 0.1 * ((block * 256 + i) as f32 * 0.03 * (1 + c) as f32).sin() }).collect() };
                let (mut a, mut b) = (tone(0), tone(1));
                if effect { p.treat_both(&mut a, &mut b) } else { p.render_both(&mut a, &mut b) }
                l.extend(a);
                r.extend(b);
            }
            (l, r)
        };
        let mut two = d.clone();
        two.play.copies = 2;
        two.set_shift(1, &t, 0.25);
        let (l, r) = run(&two, 0.3, 0.0);
        let left = run(&d, 0.3, 0.0).0;
        println!("{name}: left {:.1e}, right against left {:.2}", far(&l, &left), far(&r, &l));
        assert!(far(&l, &left) < 0.02 && far(&r, &l) > 0.05);
        if !effect {
            assert!(far(&r, &run(&d, 0.55, 0.0).0) < 0.05, "{}", far(&r, &run(&d, 0.55, 0.0).0));
            let (l, r) = run(&two, 0.3, 0.2);
            // the second one alone, set to where it stands before it starts, as the copy is
            let mut second = d.clone();
            second.patch = two.patch_of(1);
            let (left, right) = (far(&l, &run(&d, 0.3, 0.2).0), far(&r, &run(&second, 0.55, 0.2).0));
            println!("one note moved: left {left:.1e}, right {right:.1e}; without the same start {:.1e}", far(&r, &run(&d, 0.55, 0.2).0));
            assert!(left < 1e-3 && right < 1e-3);
        }
        // other numbers while a file is written
        two.play.rendering = Some([if effect { 1 } else { 8 }, 4]);
        assert_eq!((two.size_when(false), two.size_when(true)), ((1, 2), (if effect { 1 } else { 8 }, 4)));
        Rig::build(&two, 48e3, true).unwrap();
    }
}

/// How far apart the copies stand is a knob like any other: it can be automated, glides, and at 0 both sides are the same.
#[test]
fn the_spread_of_the_copies_sweeps() {
    let mut d = factory().into_iter().find(|d| d.name.contains("two RE-501")).unwrap();
    d.automate(vec![Target::Spread]);
    let m = d.macros.iter().position(|m| m.as_ref() == Some(&Target::Spread)).unwrap();
    let (mut p, _tx) = start(&d, 48e3);
    let mut at = positions(&d);
    assert_eq!(at[m], 1.0);
    let mut phase = 0;
    // a tone on the left only: how loud it comes out left and right, and the largest step between two samples
    let mut run = |spread: f32| {
        at[m] = spread;
        let (mut e, mut step, mut last) = ([0.0f32; 2], 0.0f32, None::<f32>);
        for block in 0..24 {
            p.begin_block(&at);
            let mut l: Vec<f32> = (0..256).map(|i| 0.1 * ((phase + i) as f32 * 0.03).sin()).collect();
            let mut r = vec![0.0; 256];
            phase += 256;
            p.treat_both(&mut l, &mut r);
            for (l, r) in l.iter().zip(&r) {
                step = step.max((l - last.unwrap_or(*l)).abs());
                last = Some(*l);
                if block > 15 { e[0] += l * l; e[1] += r * r; }
            }
        }
        (e.map(|e| (e / 2048.0).sqrt()), step)
    };
    run(1.0);
    let ([l, r], smooth) = run(1.0);
    let ([ml, mr], step) = run(0.0);
    let ([hl, hr], _) = run(0.5);
    println!("full {l} {r}, middle {ml} {mr}, half {hl} {hr}, steps {smooth} {step}");
    assert!(l > 0.01 && r < 0.02 * l, "fully apart, each side hears only itself");
    assert!((ml - mr).abs() < 1e-4 * ml && ml > 0.3 * l, "mono");
    assert!(hr > 0.1 * hl && hr < 0.9 * hl);
    assert!(step < 1.5 * smooth, "it jumps");
}

/// The RE-501's switch "dry" became the knob "mix": its middle is the old sound with the switch on, its end the old sound with it off.
#[test]
fn an_old_tape_echo_keeps_its_sound() {
    let dry = Target::Knob { block: "echo".into(), knob: "dry".into() };
    let new = factory().into_iter().find(|d| d.name == "Effect: RE-501 tape echo").unwrap();
    for (stored, macro_at, want) in [(Some(0.0), None, Some(1.0)), (Some(1.0), None, Some(0.5)), (None, None, None), (Some(1.0), Some(0.0), Some(1.0)), (None, Some(1.0), Some(0.5))] {
        let mut d = new.clone();
        let knobs = &mut d.patch.blocks.iter_mut().find(|b| b.id == "echo").unwrap().knobs;
        knobs.remove("mix");
        if let Some(v) = stored { knobs.insert("dry".into(), v); }
        let mut at = [0.5; MACROS];
        if let Some(u) = macro_at { (d.macros[0], at[0]) = (Some(dry.clone()), u); }
        d.keep_old(&at);
        d.tidy();
        assert_eq!(d.patch.blocks.iter().find(|b| b.id == "echo").unwrap().knobs.get("mix").copied(), want);
        assert!(!d.macros.contains(&Some(dry.clone())));
        Rig::build(&d, 48e3, false).unwrap();
    }
}

/// No keys, no voices: eight of them would all hear the same input and only be louder.
#[test]
fn an_effect_without_keys_has_one_voice() {
    let mut d = factory().into_iter().find(|d| d.name == "Effect: RE-501 tape echo").unwrap();
    d.play.voices = 8;
    d.play.rendering = Some([8, 2]);
    assert_eq!((d.size_when(false), d.size_when(true)), ((1, 1), (1, 2)));
    let mut d = Doc::default();
    d.play.voices = 8;
    assert_eq!(d.size_when(false), (8, 1));
}

/// What the hint of "intensity" promises. The howl is as loud as in the circuit; the plugin's output has a ceiling for it.
#[test]
fn the_tape_echo_howls_where_its_hint_says() {
    let level = |mode: f64, intensity: f64| {
        let mut d = factory().into_iter().find(|d| d.name == "Effect: RE-501 tape echo").unwrap();
        d.quality = Quality::Draft;
        for (k, v) in [("mode", mode), ("intensity", intensity)] { d.set(&Target::Knob { block: "echo".into(), knob: k.into() }, v); }
        let mut at = positions(&d);
        for (m, t) in d.macros.iter().enumerate() { if let Some((k, v)) = t.as_ref().and_then(|t| d.lookup(t)) { at[m] = k.to_unit(v) as f32; } }
        let (mut p, _tx) = start(&d, 48e3);
        let mut e = 0.0;
        for block in 0..20 * 188 {
            p.begin_block(&at);
            let mut b: Vec<f32> = (0..256).map(|i| if block < 90 { 0.1 * ((block * 256 + i) as f32 * 0.1).sin() } else { 0.0 }).collect();
            p.treat(&mut b);
            if block >= 18 * 188 { e += b.iter().map(|x| x * x).sum::<f32>(); }
        }
        10.0 * (e / (2.0 * 48e3) + 1e-20).log10()
    };
    let run = |all: &[(f64, f64)]| -> Vec<f32> { std::thread::scope(|s| { let t: Vec<_> = all.iter().map(|&(m, i)| s.spawn(move || level(m, i))).collect(); t.into_iter().map(|t| t.join().unwrap()).collect() }) };
    let all = run(&[(6.0, 0.65), (6.0, 0.75), (1.0, 0.8), (1.0, 1.0)]);
    println!("{all:?} dB");
    assert!(all[0] < -60.0 && all[1] > -20.0 && all[2] < -55.0 && all[3] > -10.0);
}

#[test]
fn the_output_has_a_soft_ceiling() {
    use circuit_clap::ceiling;
    assert!([0.0, 0.3, -0.99, 1.0].iter().all(|x| ceiling(*x) == *x), "nothing happens to a sound that fits");
    let all: Vec<f32> = (0..4000).map(|i| ceiling(i as f32 * 0.01)).collect();
    assert!(all.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.0101) && *all.last().unwrap() <= 2.0);
    assert_eq!(ceiling(-5.0), -ceiling(5.0));
}

/// Voices without copies can stand apart too. Off, nothing changes; on, one note after the other changes sides, and the knob glides.
#[test]
fn voices_fan_out() {
    let mut d = Doc::default();
    d.play.voices = 8;
    assert!(!serde_json::to_string(&d).unwrap().contains("fan"), "older versions still open a patch that does not use it");
    d.play.spread = circuit_engine::circuit::Spread { resistors: 0.0, capacitors: 0.0, transistors: 0.0, tuning: 0.0, noise: false, drift: 0.0, ..d.play.spread };
    d.automate(vec![Target::Fan]);
    let m = d.macros.iter().position(|m| m.as_ref() == Some(&Target::Fan)).unwrap();
    let run = |fan: f32, both: bool| {
        let (mut p, _tx) = start(&d, 48e3);
        let mut at = positions(&d);
        at[m] = fan;
        let mut sides = vec![];
        let mut all = vec![];
        for note in 0..8u8 {
            let mut e = [0.0f32; 2];
            for block in 0..60 {
                p.begin_block(&at);
                if block == 0 { p.note_on(48 + note, 0.8); }
                if block == 30 { p.note_off(48 + note); }
                let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
                if both { p.render_both(&mut l, &mut r) } else { p.render(&mut l); r.copy_from_slice(&l) }
                if (10..30).contains(&block) { for (l, r) in l.iter().zip(&r) { e[0] += l * l; e[1] += r * r; } }
                all.extend(l);
            }
            sides.push((e[1].sqrt() - e[0].sqrt()) / e[0].max(e[1]).sqrt());
        }
        (sides, all)
    };
    let ((none, plain), (_, mono), (full, _)) = (run(0.0, true), run(0.0, false), run(1.0, true));
    println!("off {none:?}\nfull {full:?}");
    assert!(none.iter().all(|s| *s == 0.0) && plain == mono);
    assert!(full.windows(2).all(|w| w[0] * w[1] < 0.0), "neighbours on opposite sides");
    assert!(full.iter().any(|s| *s < -0.9) && full.iter().any(|s| *s > 0.9));
    // an effect hears the middle of its input as before
    let mut fx = factory().into_iter().find(|d| d.is_effect()).unwrap();
    fx.play.voices = 8;
    assert!(!fx.fans());
    // swept while a chord sounds: no steps
    let (mut p, _tx) = start(&d, 48e3);
    let mut at = positions(&d);
    let step = |p: &mut Player, at: &[f32; MACROS]| {
        let (mut most, mut last) = (0.0f32, None::<f32>);
        for _ in 0..20 {
            p.begin_block(at);
            let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
            p.render_both(&mut l, &mut r);
            for r in r { most = most.max((r - last.unwrap_or(r)).abs()); last = Some(r); }
        }
        most
    };
    at[m] = 0.0;
    [48, 55, 60].iter().for_each(|n| p.note_on(*n, 0.8));
    step(&mut p, &at);
    let smooth = step(&mut p, &at);
    at[m] = 1.0;
    let swept = step(&mut p, &at);
    println!("steps {smooth} {swept}");
    assert!(swept < 1.3 * smooth);
}

/// Rendering must not change how late the plugin is: the host would restart it, and Bitwig 6 hangs when that is asked while it starts to render. And it has to be as
/// late as it says: a click through a patch that does nothing comes out on that sample.
#[test]
fn as_late_as_it_says_and_the_same_while_rendering() {
    let mut d = factory().into_iter().find(|d| d.name.contains("Distortion+") && d.is_effect()).unwrap();
    d.patch.blocks.retain(|b| b.id != "pedal");
    d.patch.cables = vec![serde_json::from_str(r#"{"from":"in.out","to":"out.in"}"#).unwrap()];
    d.macros.iter_mut().for_each(|m| *m = None);
    for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] {
        for quality in [Quality::Draft, Quality::Normal, Quality::High] {
            for render_high in [false, true] {
                (d.quality, d.render_high) = (quality, render_high);
                let late = [false, true].map(|rendering| {
                    let (mut p, _tx) = Player::new();
                    p.install(Some(Rig::build(&d, sr, rendering).unwrap()), sr);
                    let mut v = vec![0.0f32; 512];
                    v[100] = 0.1;
                    for b in v.chunks_mut(37) {
                        p.begin_block(&positions(&d));
                        p.treat(b);
                    }
                    let at = (0..512).max_by(|a, b| v[*a].abs().total_cmp(&v[*b].abs())).unwrap() - 100;
                    assert_eq!(at as u32, p.latency(), "{sr} {render_high} {rendering}");
                    p.latency()
                });
                assert_eq!(late[0], late[1], "{sr} {render_high}");
            }
        }
    }
}

/// Eight keys at once on the Jupiter-8 and SH-101 presets, one voice each, first oscillator alone: every one of them on its note. Until 2026-12-29 the
/// Jupiter-8's voices were up to three semitones off.
#[test]
fn eight_voices_of_a_preset_are_in_tune() {
    for (name, alone) in [("Jupiter-8 voice", ("flt", "mix", [0.0, 1.0])), ("SH-101 voice", ("flt", "resonance", [0.0, 0.0]))] {
        let mut d = factory().into_iter().find(|d| d.name.starts_with(name)).unwrap();
        d.play.voices = 8;
        for (block, knob, v) in [("osc", "detune", 0.0), ("amp", "sustain", 1.0), ("osc", "vibrato", 0.0)] {
            let t = Target::Knob { block: block.into(), knob: knob.into() };
            if d.lookup(&t).is_some() { d.set(&t, v); } // the SH-101 has one oscillator and nothing to detune
        }
        let mut worst = [0f64; 2];
        for (side, worst) in worst.iter_mut().enumerate() {
            d.set(&Target::Knob { block: alone.0.into(), knob: alone.1.into() }, alone.2[side]);
            let ((mut p, _tx), m) = (start(&d, 48e3), positions(&d));
            (57..65).for_each(|k| p.note_on(k, 0.8));
            let y = play(&mut p, &m, 72_000)[24_000..].to_vec();
            let loud = |f: f64| {
                let (mut re, mut im) = (0.0, 0.0);
                for (i, y) in y.iter().enumerate() {
                    let (s, c) = (std::f64::consts::TAU * f * i as f64 / 48e3).sin_cos();
                    let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / 48_000.0).cos();
                    re += w * *y as f64 * c;
                    im += w * *y as f64 * s;
                }
                re * re + im * im
            };
            for k in 57..65 {
                let want = 440.0 * 2f64.powf((k as f64 - 69.0) / 12.0);
                let cents = (-24..=24).map(|c| 2.0 * c as f64).max_by(|a, b| loud(want * (a / 1200.0).exp2()).total_cmp(&loud(want * (b / 1200.0).exp2()))).unwrap();
                *worst = worst.max(cents.abs());
            }
        }
        println!("{name}: worst {worst:?} cents");
        assert!(worst.iter().all(|w| *w <= 12.0), "{name}: {worst:?} cents");
    }
}
