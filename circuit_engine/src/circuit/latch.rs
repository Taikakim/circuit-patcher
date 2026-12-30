// Owner: SENDAI (created 2026-12-30). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! A part that remembers: its node is 0 or 1. Its value is two formulas, "set; reset": it goes to 1 while the first is above 0, else to 0 while the second is,
//! and stays as it is otherwise. A Schmitt trigger is one of these, a 555 too, a flip-flop with a clock is two in a row.
//!
//! When it changes is found inside the sample: the circuit is solved up to that moment, the node changes over, and the rest of the sample is solved from there.
//! So the pitch of an oscillator does not depend on where the samples fall. A jump at an output is put out as a weighted mean over two samples, as in
//! `vco3340`: what jumps comes one sample late, what does not jump comes at once.
use super::{Circuit, Expr};

#[derive(Clone)]
pub(super) struct Latch { pub n: usize, pub set: Expr, pub reset: Expr }

/// Changes in one sample. A loop without anything slow in it would go on for ever.
const MOST: usize = 32;
/// Samples: how exactly the moment is found.
const NEAR: f64 = 1e-5;
/// Samples after a change, with backward Euler, which does not ring: what follows at once, and what follows soon.
const AFTER: [f64; 2] = [0.1, 0.01];

/// Is this a step that follows every change, or a whole sample?
pub(super) fn comes_back(key: (f64, bool), whole: f64) -> bool {
    if key.1 { AFTER.iter().any(|a| key.0 == whole * a) } else { key.0 == whole }
}

pub(crate) fn split(value: &str) -> Result<(&str, &str), String> {
    value.split_once(';').filter(|v| !v.1.contains(';')).ok_or_else(|| "it takes two formulas, \"set; reset\"".to_string())
}

impl Latch {
    /// Above 0: it changes. Goes through 0 without a jump.
    pub fn pull(&self, v: &[f64], knobs: &[f64]) -> f64 {
        let set = self.set.value(v, knobs);
        if v[self.n] < 0.5 { set } else { self.reset.value(v, knobs).min(-set) }
    }
}

/// The first to change on the way from `below` to `above`, where at least one is above 0: how far along (0 to 1), and which.
fn first(below: &[f64], above: &[f64]) -> (f64, usize) {
    below.iter().zip(above).enumerate().filter(|(_, (_, b))| **b > 0.0).map(|(i, (a, b))| (if *a < 0.0 { a / (a - b) } else { 0.0 }, i)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

impl Circuit {
    /// Change over what wants to, and what that sets off by itself. False if nothing did.
    pub(super) fn change_over(&mut self, knobs: &[f64], mut also: Option<usize>, left: &mut usize) -> bool {
        let mut any = false;
        while *left > 0 {
            let who: Vec<usize> = self.latches.iter().enumerate().filter(|(i, l)| also == Some(*i) || l.pull(&self.s.v, knobs) > 0.0).map(|(_, l)| l.n).collect();
            also = None;
            if who.is_empty() { break }
            who.into_iter().for_each(|n| self.s.v[n] = if self.s.v[n] < 0.5 { 1.0 } else { 0.0 });
            *left -= 1;
            any = true;
        }
        any
    }

    pub(super) fn pulls(&self, v: &[f64], knobs: &[f64]) -> Vec<f64> {
        self.latches.iter().map(|l| l.pull(v, knobs)).collect()
    }

    pub(super) fn sample_with_latches(&mut self, inputs: &[f64], knobs: &[f64]) {
        let whole = self.h;
        self.hold.v.copy_from_slice(&self.s.v);
        self.hold.ic.copy_from_slice(&self.s.ic);
        let old = self.old_v.clone();
        let (mut x, mut k) = (std::mem::take(&mut self.x_mid), std::mem::take(&mut self.k_mid));
        let (mut done, mut left, mut after, mut step) = (0.0f64, MOST, 0, f64::INFINITY);
        let mut jumped: Option<Vec<f64>> = None; // the outputs just before a change
        self.ok = false;
        // up to a moment of this sample
        let mut go = |c: &mut Self, done: f64, to: f64, euler: bool| {
            x.iter_mut().zip(c.x_was.iter().zip(inputs)).for_each(|(m, (a, b))| *m = a + (b - a) * to);
            k.iter_mut().zip(c.k_was.iter().zip(knobs)).for_each(|(m, (a, b))| *m = a + (b - a) * to);
            // the usual steps to the last bit, wherever in the sample they are
            let part = AFTER.into_iter().find(|a| euler && (to - done - a).abs() < 1e-9).unwrap_or(to - done);
            c.h = whole * part.max(1e-3);
            c.euler = euler;
            c.advance(&x, &k);
        };
        if self.change_over(knobs, None, &mut left) {
            after = 2;
            jumped = Some(self.outputs.iter().map(|n| self.s.v[*n]).collect());
        }
        for _ in 0..8 * MOST {
            let trouble = step < 1.0;
            let mut to = if trouble { done + step } else if after > 0 { done + AFTER[after - 1] } else { 1.0 };
            if to > 1.0 - 1e-3 { to = 1.0 }
            let euler = after > 0 || trouble;
            self.trying = left > 0;
            go(self, done, to, euler);
            self.trying = false;
            if !self.ok {
                step = 0.25 * (to - done);
                if step < 1e-9 { break }
                continue;
            }
            let mut who = None;
            let mut above = self.pulls(&self.t.v, knobs);
            if left > 0 && above.iter().any(|a| *a > 0.0) {
                // between `low`, where nothing wants to change, and `high`, where something does
                let (mut low, mut high, mut below) = (done, to, self.pulls(&self.s.v, knobs));
                let mut at_high = true;
                for _ in 0..12 {
                    let (part, i) = first(&below, &above);
                    who = Some(i);
                    let root = low + (high - low) * part;
                    if at_high && high - root < NEAR { break }
                    let there = (root + 0.2 * NEAR).min(high);
                    go(self, done, there, euler);
                    if !self.ok { break }
                    let p = self.pulls(&self.t.v, knobs);
                    at_high = p.iter().any(|a| *a > 0.0);
                    if at_high { (high, above) = (there, p) } else { (low, below) = (there, p) }
                }
                if !at_high || !self.ok {
                    go(self, done, high, euler);
                    if !self.ok { break }
                }
                to = high;
            }
            // What jumped, as far as it did so at once: rounded over the sample before and the one after. (That is why the outputs come one sample late.
            // Rounded over this one and the next, a jump would be late against the ramp around it, and that offset follows the pitch: a tone, with FM.)
            if let Some(was) = jumped.take() {
                let r = 1.0 - done;
                for ((f, n), w) in self.fix.iter_mut().zip(&self.outputs).zip(was) {
                    let d = self.t.v[*n] - w;
                    f[0] += 0.5 * r * r * d;
                    f[1] -= 0.5 * (1.0 - r) * (1.0 - r) * d;
                }
            }
            if who.is_none() && to == 1.0 {
                done = 1.0;
                break;
            }
            self.s.v.copy_from_slice(&self.t.v);
            self.s.ic.copy_from_slice(&self.t.ic);
            self.old_v.copy_from_slice(&self.t.v); // nothing carries on as before
            done = to;
            step *= 2.0;
            after = after.max(1) - 1;
            if who.is_some() {
                jumped = Some(self.outputs.iter().map(|n| self.s.v[*n]).collect());
                self.change_over(knobs, who, &mut left);
                after = 2;
            }
        }
        self.ok &= done == 1.0;
        if done < 1.0 {
            std::mem::swap(&mut self.t, &mut self.s); // the last moment that worked
        }
        (self.x_mid, self.k_mid) = (x, k);
        self.s.v.copy_from_slice(&self.hold.v);
        self.s.ic.copy_from_slice(&self.hold.ic);
        self.old_v = old;
        self.h = whole;
        self.euler = false;
    }

    /// Where the memory of the outputs' jumps begins: two numbers for each, for this sample and the next.
    pub(super) fn fixes(&self) -> usize {
        self.n_cap + super::chip::STATE * self.chips.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{block::{Block, BlockSpec}, circuit::{bank::bank, Spread}};
    use serde_json::json;

    fn spec(parts: serde_json::Value, ins: &[&str], outs: &[&str], knobs: serde_json::Value) -> BlockSpec {
        let parts: Vec<_> = parts.as_array().unwrap().iter().map(|p| json!({"ref": p[0], "kind": p[1], "value": p[2], "nodes": p[3]})).collect();
        let jack = |n: &&str| json!({"id": n, "signal": "audio"});
        serde_json::from_value(json!({"type": "test", "what": "", "parts": parts, "inputs": ins.iter().map(jack).collect::<Vec<_>>(), "outputs": outs.iter().map(jack).collect::<Vec<_>>(), "knobs": knobs})).unwrap()
    }
    fn play(s: &BlockSpec, rate: f64, seconds: f64, x: impl Fn(f64) -> Vec<f64>) -> Vec<Vec<f64>> {
        let mut c = Circuit::build(s, &Default::default()).unwrap();
        c.prepare(rate);
        let all = (0..(seconds * rate) as usize).map(|n| {
            let mut o = vec![0.0; s.outputs.len()];
            c.eval(&x(n as f64 / rate), &[], &mut o);
            c.commit();
            o
        }).collect();
        assert_eq!(c.failures(), 0);
        all
    }
    /// Seconds between rises through `at`, over many periods.
    fn period(y: &[f64], at: f64, rate: f64) -> f64 {
        let up: Vec<f64> = y.windows(2).enumerate().skip(y.len() / 5).filter(|(_, w)| w[0] < at && w[1] >= at).map(|(n, w)| n as f64 + (at - w[0]) / (w[1] - w[0])).collect();
        (up[up.len() - 1] - up[0]) / (up.len() - 1) as f64 / rate
    }
    fn cents(a: f64, b: f64) -> f64 { 1200.0 * (a / b).log2() }

    /// A Schmitt trigger with a resistor back to its input and a capacitor to ground, from deep notes to where only four samples are left for a period.
    #[test]
    fn a_schmitt_trigger_oscillates_at_the_right_pitch() {
        for rate in [48e3, 96e3] {
            for (farads, ohms) in [(100e-9, 100e3), (10e-9, 100e3), (2.5e-9, 100e3), (1e-9, 100e3)] {
                let s = spec(json!([["q", "latch", "in-5.9; 3.9-in", ["q"]], ["d", "volts", "10*(1-q)", ["y"]], ["r", "res", format!("{ohms}"), ["y", "in"]], ["c", "cap", format!("{farads}"), ["in", "0"]]]), &[], &["in", "y"], json!([]));
                let want = ohms * farads * (((10.0f64 - 3.9) / (10.0 - 5.9)).ln() + (5.9f64 / 3.9).ln());
                let y = play(&s, rate, (300.0 * want).min(2.0), |_| vec![]);
                let y: Vec<f64> = y.iter().map(|v| v[1]).collect();
                let off = cents(want, period(&y, 5.0, rate));
                println!("{rate} Hz, {:.1} Hz: {off:.3} cents", 1.0 / want);
                assert!(off.abs() < if want * rate > 8.0 { 1.0 } else { 5.0 }, "{off} cents at {} Hz", 1.0 / want);
                // no more than two samples between low and high, none beyond
                assert!(y.iter().all(|v| (-1e-3..10.001).contains(v)));
                assert!(want * rate < 8.0 || !y.windows(3).any(|w| w.iter().all(|v| (0.1..9.9).contains(v))));
            }
        }
    }

    /// Harmonics above half the sample rate come back as wrong notes. Bin by bin: how much less of them than with plain edges.
    #[test]
    fn edges_are_softened() {
        let s = spec(json!([["q", "latch", "in-5.9; 3.9-in", ["q"]], ["d", "volts", "10*(1-q)", ["y"]], ["r", "res", "100k", ["y", "in"]], ["c", "cap", "4n", ["in", "0"]]]), &[], &["y"], json!([]));
        let (rate, mut c) = (96e3, Circuit::build(&s, &Default::default()).unwrap());
        c.prepare(rate);
        let y = c.names.iter().position(|n| n == "y").unwrap();
        let mut o = [0.0];
        let all: Vec<[f64; 2]> = (0..70000).map(|_| { c.eval(&[], &[], &mut o); c.commit(); [o[0], c.s.v[y]] }).skip(4464).collect();
        let f = 1.0 / period(&all.iter().map(|v| v[0]).collect::<Vec<_>>(), 5.0, rate);
        let level = |k: usize, hz: f64| {
            let n = all.len() as f64;
            let (re, im) = all.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
                let (w, a) = (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos(), std::f64::consts::TAU * hz / rate * i as f64);
                (re + w * v[k] * a.cos(), im + w * v[k] * a.sin())
            });
            20.0 * (4.0 * re.hypot(im) / n / 10.0).log10()
        };
        let mut less = vec![];
        for k in 1..60 {
            let hz = k as f64 * f;
            let back = (hz - rate * (hz / rate).round()).abs();
            if hz < 20e3 {
                let lost = level(0, hz) - level(1, hz);
                if k % 2 == 1 { println!("harmonic {k}, {hz:.0} Hz: {:.1} dB, {lost:.2} against plain", level(0, hz)); }
                assert!(k % 2 == 0 || (-1.6..0.1).contains(&lost));
            } else if hz > rate / 2.0 && back < 15e3 && k % 2 == 1 {
                less.push(level(1, back) - level(0, back));
                println!("harmonic {k} comes back at {back:.0} Hz: {:.1} dB, {:.1} with plain edges", level(0, back), level(1, back));
            }
        }
        assert!(!less.is_empty() && less.iter().all(|d| *d > 12.0), "{less:?}");
    }

    /// Two latches as a flip-flop that changes at every rise: half the pitch, and once per rise even if the clock is slow.
    #[test]
    fn a_flip_flop_halves_and_does_not_stumble() {
        let s = spec(json!([["m", "latch", "min(0.5-q,2-clk); min(q-0.5,2-clk)", ["m"]], ["q", "latch", "min(clk-2,m-0.5); min(clk-2,0.5-m)", ["q"]],
            ["m2", "latch", "min(0.5-q2,0.5-q); min(q2-0.5,0.5-q)", ["m2"]], ["q2", "latch", "min(q-0.5,m2-0.5); min(q-0.5,0.5-m2)", ["q2"]], ["r", "res", "1k", ["clk", "0"]]]), &["clk"], &["q", "q2"], json!([]));
        for f in [3.0, 440.0, 7001.3] {
            let y = play(&s, 48e3, 1.0, |t| vec![2.0 + 3.0 * (std::f64::consts::TAU * f * t).sin()]);
            for k in 0..2 {
                let rises = y.windows(2).filter(|w| w[0][k] < 0.5 && w[1][k] >= 0.5).count() as f64;
                assert!((rises - f / [2.0, 4.0][k]).abs() <= 1.0, "{f} Hz, output {k}: {rises}");
            }
        }
    }

    /// The bank solves voices together until one changes over; that must not be heard.
    #[test]
    fn several_voices_sound_like_each_alone() {
        let s = spec(json!([["q", "latch", "in-5.9; 3.9-in", ["q"]], ["d", "volts", "10*(1-q)", ["y"]], ["r", "res", "100k", ["y", "in"]], ["c", "cap", "10n", ["in", "0"]], ["rx", "res", "220k", ["cv", "in"]],
            ["r2", "res", "10k", ["y", "z"]], ["d1", "diode", "1N4148", ["z", "0"]]]), &["cv"], &["y", "z"], json!([]));
        let make = |v: usize| { let mut c = Circuit::build_voice(&s, &Default::default(), "a", v, &Spread { resistors: 5.0, capacitors: 5.0, ..Default::default() }).unwrap(); c.split.clear(); c.prepare(48e3); c };
        let mut all = bank((0..4).map(make).collect());
        let mut one: Vec<Circuit> = (0..4).map(make).collect();
        let (mut worst, mut a, mut b, mut top) = (0.0f64, [0.0; 8], [0.0; 2], 0.0f64);
        for n in 0..9600 {
            let x = [0, 1, 2, 3].map(|v| 3.0 * (n as f64 * 0.01 * (1 + v) as f64).sin());
            all.eval(&x, &[], &mut a);
            all.commit();
            for (v, c) in one.iter_mut().enumerate() {
                c.eval(&x[v..=v], &[], &mut b);
                c.commit();
                for k in 0..2 {
                    worst = worst.max((a[2 * v + k] - b[k]).abs());
                    top = top.max(b[k].abs());
                }
            }
        }
        println!("{worst} V apart, {} of 38400 samples by hand", all.handed_over());
        assert!(top > 9.0 && worst < 0.01 && all.failures() == 0 && all.handed_over() < 5000, "{worst}");
    }

    /// Its own output on its input: it can only ever change back and forth, and has to come to an end all the same.
    #[test]
    fn a_loop_without_time_in_it_ends() {
        let s = spec(json!([["q", "latch", "y-5; 5-y", ["q"]], ["d", "volts", "10*(1-q)", ["y"]], ["r", "res", "1k", ["y", "0"]]]), &[], &["y"], json!([]));
        assert!(play(&s, 48e3, 0.01, |_| vec![]).iter().all(|v| v[0].is_finite()));
    }
}
