//! The control board's step rules, on its own outputs.
use circuit_engine::{
    block::Block,
    blocks::{self, control::{Keys, Setup, Step}},
};

const SR: f64 = 48000.0;
const STEP: usize = 6000; // a 16th at 120 bpm

fn on(note: i8) -> Step {
    Step { note, on: true, ..Step::default() }
}

struct Board(Box<dyn Block>, Vec<f64>);
impl Board {
    fn new(setup: Setup, knobs: &[(&str, f64)]) -> Board {
        let spec = blocks::spec("control").unwrap();
        let mut b = blocks::create("control", &Default::default()).unwrap();
        setup.check().unwrap();
        *b.setup().unwrap() = setup;
        b.prepare(SR);
        b.tempo(2.0);
        let k = spec.knobs.iter().map(|k| knobs.iter().find(|n| n.0 == k.id).map_or(k.default, |n| n.1)).collect();
        Board(b, k)
    }
    /// [pitch in semitones from C2 (MIDI 36), gate, accent, velocity, lane] per sample
    fn run(&mut self, key: Option<i32>, n: usize) -> Vec<[f64; 5]> {
        self.0.notes(key.map_or(0.0, |k| (k - 33) as f64 / 12.0), 0.0, key.is_some(), 0.5);
        (0..n).map(|_| {
            let mut o = [0.0; 5];
            self.0.eval(&[], &self.1, &mut o);
            self.0.commit();
            o[0] = o[0] * 12.0 - 3.0;
            o
        }).collect()
    }
}
fn sequence(keys: Keys, restart: bool, patterns: Vec<Vec<Step>>) -> Setup {
    Setup { keys, restart, patterns, ..Setup::default() }
}
fn up(v: &[[f64; 5]]) -> usize {
    v.iter().filter(|o| o[1] > 2.5).count()
}
fn near(a: usize, b: usize) -> bool {
    a.abs_diff(b) <= 3
}

#[test]
fn slide_holds_the_step_before_and_glides_into_the_next() {
    let mut slid = on(0);
    slid.slide = true;
    let mut b = Board::new(sequence(Keys::Patterns, true, vec![vec![slid, on(12), Step::default(), on(5)]]), &[("glide", 0.06)]);
    let v = b.run(Some(36), 4 * STEP);
    let s: Vec<_> = v.chunks(STEP).collect();
    assert!(near(up(s[0]), STEP), "the slid step holds its gate: {}", up(s[0]));
    assert!(near(up(s[1]), STEP / 2) && s[1][5][1] > 2.5, "no new gate on the note slid into");
    assert!(s[1][60][0] < 1.0 && (s[1][1440][0] - 6.0).abs() < 0.1 && (s[1][3000][0] - 12.0).abs() < 1e-9, "{}", s[1][1440][0]);
    assert_eq!(up(&s[2][5..]), 0);
    assert!((s[3][5][0] - 5.0).abs() < 1e-9, "no glide without a slide");
}

#[test]
fn ties_accents_and_the_lane_follow_the_steps() {
    let mut a = on(3);
    (a.accent, a.lane) = (true, 0.25);
    let tie = Step { tie: true, lane: 0.75, ..Step::default() };
    let mut b = Board::new(sequence(Keys::Patterns, true, vec![vec![a, tie, on(3), Step { tie: true, ..Step::default() }, Step::default()]]), &[]);
    let v = b.run(Some(36), 5 * STEP);
    assert!(near(up(&v[..2 * STEP]), 3 * STEP / 2));
    assert!(v[STEP + 9][2] == 1.0 && v[2 * STEP + 9][2] == 0.0);
    assert!(v[9][4] == 0.25 && v[STEP + 9][4] == 0.75);
    assert_eq!(up(&v[4 * STEP + 5..]), 0);
}

#[test]
fn touching_notes_still_start_anew() {
    let mut b = Board::new(sequence(Keys::Patterns, true, vec![vec![on(0), on(0)]]), &[("length", 1.0)]);
    let v = b.run(Some(36), 2 * STEP);
    let low = STEP - up(&v[STEP..]);
    assert!(near(low, 96), "2 ms of closed gate, got {low} samples");
}

#[test]
fn keys_pick_patterns_and_restart_or_carry_on() {
    let p = |base: i8| (0..4).map(|i| on(base + i)).collect::<Vec<_>>();
    let setup = |restart| sequence(Keys::Patterns, restart, vec![p(0), p(20)]);
    let mut b = Board::new(setup(true), &[]);
    b.run(Some(36), STEP + STEP / 2);
    assert!((b.run(Some(37), 10)[5][0] - 20.0).abs() < 1e-9, "restart: at once, from step 1");

    let mut b = Board::new(setup(false), &[]);
    b.run(Some(36), STEP + STEP / 2);
    let v = b.run(Some(37), STEP);
    assert!((v[STEP / 4][0] - 1.0).abs() < 1e-9, "carry on: the running step finishes");
    assert!((v[STEP - 9][0] - 22.0).abs() < 1e-9, "then step 3 of the new pattern");
    assert_eq!(up(&b.run(None, 300)[150..]), 0, "no key, no sound");
    assert!((b.run(Some(36), 10)[5][0] - 3.0).abs() < 1e-9, "after a pause: the step after the last one");
    for key in [35, 38] {
        b.run(None, 300);
        assert_eq!(up(&b.run(Some(key), 3 * STEP)), 0, "a key without a pattern is silent");
    }
}

/// Touching notes from a host: "off" for one sample, then the next key, a hair before, on or after the step boundary.
#[test]
fn a_key_change_on_the_beat_neither_skips_nor_doubles_a_step() {
    let mut last = on(2);
    last.slide = true;
    for restart in [true, false] {
        for early in [40, 2, 1, 0, -1, -2, -40i32] {
            for slid in [true, false] {
                last.slide = slid;
                let a = vec![on(0), last];
                let b2 = vec![on(20), on(22), on(24)];
                let mut b = Board::new(sequence(Keys::Patterns, restart, vec![a, b2]), &[("glide", 0.01)]);
                let mut v = b.run(Some(36), (2 * STEP as i32 - early) as usize);
                v.extend(b.run(None, 1));
                v.extend(b.run(Some(37), 2 * STEP));
                let t = 2 * STEP;
                let what = format!("restart {restart}, early {early}, slid {slid}");
                assert!((v[t + 1500][0] - 20.0).abs() < 1e-6 && (v[t + STEP + 1500][0] - 22.0).abs() < 1e-6, "{what}: {} {}", v[t + 1500][0], v[t + STEP + 1500][0]);
                let low = v[t - 300..t + 300].iter().filter(|o| o[1] < 2.5).count();
                assert!(if slid { low == 0 } else { low > 200 }, "{what}: gate low for {low}");
                assert_eq!((v[t + 200][0] - 20.0).abs() > 1.0, slid, "{what}: glide");
            }
        }
    }
}

#[test]
fn a_key_can_transpose_and_swing_keeps_the_beat() {
    let mut b = Board::new(sequence(Keys::Transpose, true, vec![vec![on(0)], vec![on(7), on(7)]]), &[("pattern", 2.0), ("swing", 0.5)]);
    let v = b.run(Some(48), 4 * STEP);
    assert!((v[5][0] - 19.0).abs() < 1e-9);
    let starts: Vec<usize> = (1..v.len()).filter(|&i| v[i][1] > 2.5 && v[i - 1][1] < 2.5).collect();
    assert!(starts.len() == 3 && near(starts[0], 3 * STEP / 2) && near(starts[1], 2 * STEP) && near(starts[2], 7 * STEP / 2), "{starts:?}");
}

#[test]
fn live_keys_play_through_with_an_accent_threshold() {
    let mut b = Board::new(Setup::default(), &[("accent_at", 0.4)]);
    let v = b.run(Some(40), 10);
    assert!((v[9][0] - 4.0).abs() < 1e-9 && v[9][1] == 5.0 && v[9][2] == 1.0 && v[9][3] == 0.5);
    b.1[3] = 0.6;
    assert_eq!(b.run(Some(40), 2)[1][2], 0.0);
}

/// Hosts draw notes with a velocity of 100: as accents they would keep the bassline's decay knob from doing anything.
#[test]
fn a_note_of_ordinary_strength_is_no_accent() {
    for (velocity, accent) in [(100.0, 0.0), (107.0, 0.0), (108.0, 1.0), (127.0, 1.0)] {
        let mut b = Board::new(Setup::default(), &[]);
        b.0.notes(0.0, 0.0, true, velocity / 127.0);
        let mut o = [0.0; 5];
        b.0.eval(&[], &b.1, &mut o);
        assert_eq!(o[2], accent, "velocity {velocity}");
    }
}

#[test]
fn a_live_note_repeated_without_a_pause_starts_anew() {
    let mut b = Board::new(Setup::default(), &[]);
    assert_eq!(up(&b.run(Some(40), 500)), 500, "the first note starts at once");
    b.run(None, 1);
    assert!(near(500 - up(&b.run(Some(40), 500)), 96));
    assert_eq!(up(&b.run(Some(43), 500)), 500, "legato keeps the gate");
    b.run(None, 200);
    assert_eq!(up(&b.run(Some(40), 500)), 500, "after a pause: no extra delay");
}

#[test]
fn a_strike_dips_the_gate_and_keeps_the_glide() {
    for kind in ["control", "host"] {
        let spec = blocks::spec(kind).unwrap();
        let mut b = blocks::create(kind, &Default::default()).unwrap();
        b.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|k| if k.id == "glide" { 0.05 } else { k.default }).collect();
        let mut run = |pitch: f64, strike: bool, n: usize| -> Vec<[f64; 5]> {
            b.notes(pitch, 0.0, true, 0.5);
            if strike {
                b.strike();
            }
            (0..n).map(|_| { let mut o = [0.0; 5]; b.eval(&[], &k, &mut o); b.commit(); o }).collect()
        };
        run(0.0, false, 1000);
        let v = run(1.0, true, 2400);
        assert!(near(2400 - up(&v), 96) && v[2000][1] > 2.5, "{kind}: {}", up(&v));
        assert!((v[1199][0] - 0.5).abs() < 0.01, "{kind}: the glide runs on, {}", v[1199][0]);
        assert_eq!(up(&run(2.0, false, 500)), 500, "{kind}: legato without a strike");
    }
}
