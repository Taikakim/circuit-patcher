//! Control board: live keys or a step sequencer between the host and the instrument. Knows nothing about any synth; what makes it
//! the acid bassline's is a preset. Step rules (slide, tie, accent) as in `boomstar_diff/mode303.py`, which sources them.
use super::basic::{Glide, GAP_S, NO_GLIDE};
use crate::block::Block;
use serde::{Deserialize, Serialize};

pub const MAX_STEPS: usize = 32;
pub const MAX_PATTERNS: usize = 32;
/// Hosts send touching notes as "off, on" at one instant, which can fall a hair before or after a step begins. Within this
/// time a key counts as never lifted, and a new key as pressed exactly on the step.
const NEAR_S: f64 = 0.003;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keys {
    /// the keys play the instrument
    #[default]
    Live,
    /// each key starts its own pattern, from `first` upwards
    Patterns,
    /// the key is the pitch the pattern (knob `pattern`) is played at
    Transpose,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub keys: Keys,
    /// A new key starts at step 1; otherwise it carries on from the current step.
    pub restart: bool,
    /// Length of a step in beats (quarter notes).
    pub step: f64,
    /// The MIDI note that plays pattern 1.
    pub first: u8,
    pub patterns: Vec<Vec<Step>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Step {
    /// Semitones from the root (or from the key held).
    #[serde(skip_serializing_if = "is_default")]
    pub note: i8,
    #[serde(skip_serializing_if = "is_default")]
    pub on: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub accent: bool,
    /// Hold the gate to the end of the step; the next note glides instead of starting anew.
    #[serde(skip_serializing_if = "is_default")]
    pub slide: bool,
    /// Go on with the note before.
    #[serde(skip_serializing_if = "is_default")]
    pub tie: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub lane: f32,
}
fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

impl Default for Setup {
    fn default() -> Self {
        Setup { keys: Keys::Live, restart: true, step: 0.25, first: 36, patterns: vec![vec![Step::default(); 16]] }
    }
}

impl Setup {
    pub fn check(&self) -> Result<(), String> {
        if !(1..=MAX_PATTERNS).contains(&self.patterns.len()) || self.patterns.iter().any(|p| !(1..=MAX_STEPS).contains(&p.len())) {
            return Err(format!("needs 1 to {MAX_PATTERNS} patterns of 1 to {MAX_STEPS} steps"));
        }
        if !(1.0 / 64.0..=16.0).contains(&self.step) || self.patterns.iter().flatten().any(|s| !(0.0..=1.0).contains(&s.lane)) {
            return Err("step length or a lane value is out of range".into());
        }
        Ok(())
    }
}

#[derive(Default, Clone, Copy)]
struct State {
    key: bool,      // a key was down
    key_pitch: f64, // and which
    lifted: f64,    // seconds since it was let go
    handed: bool,   // this step was slid into
    played: bool,
    running: bool,
    pattern: usize, // may point past the last one: silence
    base: f64,      // volts at step note 0
    step: usize,
    x: f64, // how far into the step, 0..1
    since: f64, // seconds since it began
    sounding: bool,
    slide: bool, // this step hands over to the next
    held: bool,  // the gate stays up to the end of the step
    accent: bool,
    velocity: f64,
    gap: bool, // start this step with the gate down for a moment
    gate: bool,
    glide: Glide,
}

/// The place in a pattern, for handing it to another voice.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    running: bool,
    pattern: usize,
    step: usize,
    x: f64,
    since: f64,
}

#[derive(Default)]
pub struct Control {
    dt: f64,
    beats: f64, // per second
    note: (f64, f64, bool, f64), // pitch, bend, gate, velocity
    now: State,
    trial: State,
    setup: Setup,
    seen: [f64; 3], // pattern, step, running: for the window
}

impl Control {
    fn enter(&self, s: &mut State, step: usize, fresh: bool, glide_time: f64) {
        s.step = step;
        s.since = 0.0;
        s.gap = false;
        let before = !fresh && s.sounding;
        let handed = before && s.slide;
        s.handed = handed;
        let Some(p) = self.setup.patterns.get(s.pattern) else {
            (s.sounding, s.slide, s.held) = (false, false, false);
            return;
        };
        let (me, next) = (p[step.min(p.len() - 1)], p[(step + 1) % p.len()]);
        let tied = me.tie && before;
        s.sounding = tied || (me.on && !me.tie);
        if s.sounding && !tied {
            let v = s.base + me.note as f64 / 12.0;
            s.glide = if handed && glide_time > NO_GLIDE * 1.001 { s.glide.toward(v) } else { Glide::at(v) };
            s.accent = me.accent;
            s.gap = s.gate && !handed;
        }
        s.slide = me.slide;
        s.held = me.slide || next.tie;
    }
}

impl Block for Control {
    fn prepare(&mut self, sr: f64) {
        self.dt = 1.0 / sr;
        self.reset();
    }
    fn reset(&mut self) {
        if self.beats == 0.0 {
            self.beats = 2.0;
        }
        (self.now, self.trial, self.note) = Default::default();
    }
    fn notes(&mut self, pitch: f64, bend: f64, gate: bool, velocity: f64) {
        self.note = (pitch, bend, gate, velocity);
    }
    fn strike(&mut self) {
        if self.setup.keys == Keys::Live {
            self.now.since = 0.0;
        }
    }
    fn tempo(&mut self, beats_per_second: f64) {
        self.beats = beats_per_second.clamp(0.05, 50.0);
    }
    fn setup(&mut self) -> Option<&mut Setup> {
        Some(&mut self.setup)
    }
    fn clock(&self) -> Option<Clock> {
        let s = &self.now;
        s.played.then_some(Clock { running: s.running, pattern: s.pattern, step: s.step, x: s.x, since: s.since })
    }
    fn join(&mut self, c: Clock) {
        if self.setup.keys != Keys::Live && !self.setup.restart && !self.now.running {
            // no base yet: the key brings it, with the next step or, if this one has only just begun, at once
            self.now = State { running: c.running, played: true, pattern: c.pattern, step: c.step, x: c.x, since: c.since, base: f64::NAN, glide: self.now.glide, gate: self.now.gate, velocity: self.now.velocity, ..State::default() };
        }
    }
    fn taps(&self) -> &[f64] {
        &self.seen
    }
    fn eval(&mut self, _: &[f64], k: &[f64], o: &mut [f64]) {
        let (pitch, bend, key, velocity) = self.note;
        let (time, shape, always, accent_at) = (k[0], k[1], k[2] > 0.5, k[3]);
        let mut s = self.now;
        let struck = key && (!s.key || pitch != s.key_pitch);
        let mut lane = 0.0;
        if self.setup.keys == Keys::Live {
            s.running = false;
            if struck || pitch != s.glide.to {
                let tied = always || (key && s.key);
                s.glide = if s.played && time > NO_GLIDE * 1.001 && tied { s.glide.toward(pitch) } else { Glide::at(pitch) };
            }
            // a note repeated without a pause: keep the gate down long enough for the circuit to notice
            if !key {
                s.lifted += self.dt;
            } else if !s.key {
                s.since = if s.played { s.lifted } else { GAP_S };
                s.lifted = 0.0;
            } else {
                s.since += self.dt;
            }
            s.gate = key && s.since >= GAP_S;
            s.velocity = velocity;
            s.accent = velocity > accent_at;
        } else {
            let pitch = if key { pitch } else { s.key_pitch };
            let pick = |s: &State| {
                let (n, base) = match self.setup.keys {
                    Keys::Patterns => ((pitch * 12.0).round() as i64 + 33 - self.setup.first as i64, (k[6].round() - 33.0) / 12.0),
                    _ => (k[7].round() as i64 - 1, pitch),
                };
                // keys below the first pattern are silent, like keys above the last
                let n = usize::try_from(n).unwrap_or(usize::MAX);
                let len = |n: usize| self.setup.patterns.get(n).map_or(1, |p| p.len());
                // the end of a pattern leads to step 1, however long the next one is
                let next = if s.step + 1 >= len(s.pattern) { 0 } else { (s.step + 1) % len(n) };
                (n, base, next, s.step % len(n))
            };
            if key {
                (s.lifted, s.velocity) = (0.0, velocity);
            } else {
                s.lifted += self.dt;
                if s.lifted > NEAR_S {
                    (s.running, s.sounding) = (false, false);
                }
            }
            let just_begun = s.played && s.since < NEAR_S;
            if struck && (!s.running || self.setup.restart || just_begun) {
                let (n, base, next, same) = pick(&s);
                let at = match (self.setup.restart, s.running) {
                    (true, _) => 0,
                    _ if just_begun || !s.played => same,
                    _ => next, // carrying on after a pause
                };
                if !(s.running && just_begun && (n, base, at) == (s.pattern, s.base, s.step)) {
                    let fresh = !s.running;
                    let rest = (1.0 - s.x) * self.setup.step / self.beats;
                    // a slide into the new pattern survives if the key came on the beat
                    s.slide = if just_begun { s.handed } else { s.slide && rest < NEAR_S };
                    let x = if s.running && s.base.is_nan() { s.x } else { 0.0 }; // a voice that joined others stays with them
                    (s.pattern, s.base, s.x, s.running) = (n, base, x, true);
                    self.enter(&mut s, at, fresh, time);
                }
            } else if s.running {
                // a key pressed meanwhile counts from the next step on
                let odd = s.step % 2 == 1;
                s.x += self.dt * self.beats / (self.setup.step * if odd { 1.0 - k[5] } else { 1.0 + k[5] });
                s.since += self.dt;
                if s.x >= 1.0 {
                    s.x = (s.x - 1.0).min(0.999);
                    let (n, base, next, _) = pick(&s);
                    (s.pattern, s.base) = (n, base);
                    self.enter(&mut s, next, false, time);
                }
            }
            s.gate = s.running && s.sounding && (s.held || s.x < k[4]) && !(s.gap && s.since < GAP_S);
            lane = self.setup.patterns.get(s.pattern).and_then(|p| p.get(s.step)).map_or(0.0, |p| p.lane as f64);
        }
        s.glide.advance(self.dt / time, shape);
        s.key = key;
        s.key_pitch = if key { pitch } else { s.key_pitch };
        s.played |= key;
        self.trial = s;
        o[0] = s.glide.v + bend;
        o[1] = if s.gate { 5.0 } else { 0.0 };
        o[2] = (s.accent && (s.sounding || self.setup.keys == Keys::Live)) as u8 as f64;
        o[3] = s.velocity;
        o[4] = lane;
    }
    fn commit(&mut self) {
        self.now = self.trial;
        self.seen = [self.now.pattern as f64, self.now.step as f64, self.now.running as u8 as f64];
    }
}
