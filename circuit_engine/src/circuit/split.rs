// Owner: SENDAI (created 2026-12-31). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! A circuit with latches in stages. Every change of a latch takes several solves, but only of what can hear the latch and be heard by it: an oscillator's core.
//! What comes before and behind it is connected one way (an op-amp's inputs, a formula's output) and is solved once a sample. A stage gets the voltages of
//! the ones before it as inputs; jumps in them are rounded by the stage they come from (`latch`), which makes each stage with latches one sample late.
use super::{bank::{bank, Level, Voices}, expr::{Expr, Name}, Circuit, Dev, Spread};
use crate::block::{BlockSpec, Part, Port};
use std::collections::{BTreeMap, BTreeSet};

/// Everything in node numbers of the whole circuit.
#[derive(Clone)]
pub(super) struct Stage {
    c: Circuit,
    ins: Vec<usize>,
    outs: Vec<usize>,
    /// (here, in the whole circuit)
    nodes: Vec<(usize, usize)>,
    caps: Vec<(usize, usize)>,
}
impl Stage {
    pub fn prepare(&mut self, rate: f64) {
        crate::block::Block::prepare(&mut self.c, rate);
    }
}

/// Which stage each node is in. `None`: a voltage given from outside, or one that never changes.
/// `held`: its voltage is a formula's or given; currents into it change nothing.
struct Plan { at: Vec<Option<usize>>, constant: Vec<bool>, held: Vec<bool> }

/// The nodes a part listens to without being heard by them.
fn hears(p: &Part, text: &str, spec: &BlockSpec, node: &dyn Fn(&str) -> Option<usize>) -> Option<Vec<usize>> {
    let find = |s: &str| node(s).map(Name::Node).or_else(|| spec.knobs.iter().position(|k| k.id == s).map(Name::Knob));
    Some(match p.kind.as_str() {
        "volts" | "amps" | "switch" => Expr::parse(text, &find).ok()?.deps,
        "latch" => { let (a, b) = super::latch::split(text).ok()?; [Expr::parse(a, &find).ok()?.deps, Expr::parse(b, &find).ok()?.deps].concat() }
        "opamp" => p.nodes[..2].iter().map(|n| node(n)).collect::<Option<_>>()?,
        _ => vec![],
    })
}
/// The nodes it acts on, in groups that belong together.
fn acts_on(p: &Part, node: &dyn Fn(&str) -> Option<usize>) -> Option<Vec<Vec<usize>>> {
    let all: Vec<usize> = p.nodes.iter().map(|n| node(n)).collect::<Option<_>>()?;
    Some(match p.kind.as_str() {
        "opamp" => vec![vec![all[2]]],
        "amps" => all.into_iter().map(|n| vec![n]).collect(),
        _ => vec![all],
    })
}

fn plan(whole: &Circuit, spec: &BlockSpec, text: &dyn Fn(&Part) -> String) -> Option<Plan> {
    let n = whole.names.len();
    let node = |s: &str| whole.names.iter().position(|m| m == s);
    let given = 3 + spec.inputs.len();
    let mut constant: Vec<bool> = (0..n).map(|i| i < 3).collect();
    let mut held = constant.clone();
    held[..given].fill(true);
    for p in spec.parts.iter().filter(|p| p.kind == "volts") {
        let i = node(&p.nodes[0])?;
        held[i] = true;
        constant[i] = hears(p, &text(p), spec, &node)?.is_empty();
    }
    // to[a] = what hears a
    let mut to = vec![BTreeSet::new(); n];
    let latches: BTreeSet<usize> = whole.latches.iter().map(|l| l.n).collect();
    let mut quick = vec![false; n]; // jumps with a latch
    latches.iter().for_each(|l| quick[*l] = true);
    let free = |i: usize| i >= given && !constant[i];
    for p in &spec.parts {
        let from = hears(p, &text(p), spec, &node)?;
        for group in acts_on(p, &node)? {
            for &b in &group {
                // what a formula holds is not moved by anything else
                if !free(b) || held[b] && p.kind != "volts" { continue }
                quick[b] |= from.iter().any(|a| latches.contains(a));
                for &a in from.iter().chain(&group).filter(|a| **a != b && free(**a)) {
                    to[a].insert(b);
                }
            }
        }
    }
    let reach: Vec<Vec<bool>> = (0..n).map(|a| {
        let (mut seen, mut next) = (vec![false; n], vec![a]);
        while let Some(x) = next.pop() {
            to[x].iter().for_each(|&y| if !std::mem::replace(&mut seen[y], true) { next.push(y) });
        }
        seen
    }).collect();
    let nodes: Vec<usize> = (0..n).filter(|i| free(*i)).collect();
    let together = |a: usize, b: usize| a == b || reach[a][b] && reach[b][a];
    let is_quick: Vec<bool> = (0..n).map(|a| free(a) && nodes.iter().any(|b| quick[*b] && together(a, *b))).collect();
    // even: solved once a sample; odd: with latches. What is heard comes first, so go round until nothing moves.
    let mut at: Vec<Option<usize>> = (0..n).map(|i| free(i).then(|| is_quick[i] as usize)).collect();
    loop {
        let mut moved = false;
        for &a in &nodes {
            for &b in &to[a] {
                let (x, y) = (at[a].unwrap(), at[b].unwrap());
                let want = if together(a, b) { x } else { x + (x % 2 != is_quick[b] as usize) as usize };
                if want > y {
                    at[b] = Some(want);
                    moved = true;
                }
            }
        }
        if !moved { break }
    }
    Some(Plan { at, constant, held })
}

/// The stages of a circuit that is at rest, or none if there is nothing to gain (or something it does not know).
pub(super) fn stages(whole: &Circuit, spec: &BlockSpec, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Vec<Stage> {
    if whole.latches.is_empty() || !whole.chips.is_empty() || spec.parts.iter().any(|p| p.trim.is_some()) {
        return vec![];
    }
    match made(whole, spec, bom, id, voice, spread) {
        Ok(s) if s.len() > 1 => s,
        Ok(_) => vec![],
        Err(why) => {
            if cfg!(test) || std::env::var_os("PATCHER_SPLIT").is_some() { eprintln!("{}: not in stages: {why}", spec.kind) }
            vec![]
        }
    }
}

fn made(whole: &Circuit, spec: &BlockSpec, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Result<Vec<Stage>, String> {
    let text = |p: &Part| bom.get(&p.id).unwrap_or(&p.value).clone();
    let node = |s: &str| whole.names.iter().position(|m| m == s);
    let Plan { at, constant, held } = plan(whole, spec, &text).ok_or("a formula or a node is not understood")?;
    let last = at.iter().flatten().max().ok_or("nothing to solve")?;
    let inside = |k: usize| -> Option<(Vec<Part>, BTreeSet<usize>)> {
        let (mut parts, mut ins) = (vec![], BTreeSet::new());
        for p in &spec.parts {
            let groups = acts_on(p, &node)?;
            let mine: Vec<bool> = groups.iter().map(|g| g.iter().any(|n| at[*n] == Some(k) && (!held[*n] || p.kind == "volts"))).collect();
            if !mine.contains(&true) { continue }
            let mut copy = p.clone();
            if p.kind == "amps" {
                // a current into two stages: each takes its own end
                copy.nodes.iter_mut().zip(&mine).filter(|m| !m.1).for_each(|(n, _)| *n = "0".into());
            }
            let heard = hears(p, &text(p), spec, &node)?;
            ins.extend(copy.nodes.iter().filter_map(|n| node(n)).chain(heard).filter(|n| *n > 2 && at[*n] != Some(k)));
            parts.push(copy);
        }
        for p in spec.parts.iter().filter(|p| p.kind == "volts") {
            if node(&p.nodes[0]).is_some_and(|n| constant[n] && ins.remove(&n)) {
                parts.push(p.clone());
            }
        }
        Some((parts, ins))
    };
    let all: Vec<_> = (0..=*last).map(inside).collect::<Option<_>>().ok_or("a node is not understood")?;
    let wanted: BTreeSet<usize> = all.iter().flat_map(|a| a.1.iter().copied()).chain(whole.outputs.iter().copied()).collect();
    let mut stages = vec![];
    for (k, (parts, ins)) in all.into_iter().enumerate().filter(|a| !a.1.0.is_empty()) {
        // never from a stage that comes later
        if ins.iter().any(|i| at[*i].is_some_and(|s| s >= k)) { return Err(format!("stage {k} listens to a later one")) }
        let outs: Vec<usize> = wanted.iter().copied().filter(|n| at[*n] == Some(k)).collect();
        let port = |n: &usize| Port { id: whole.names[*n].clone(), signal: "audio".into() };
        let sub = BlockSpec { inputs: ins.iter().map(port).collect(), outputs: outs.iter().map(port).collect(), parts, kind: format!("{} stage {k}", spec.kind), ..spec.clone() };
        let bom = bom.iter().filter(|b| sub.parts.iter().any(|p| p.id == *b.0)).map(|(a, b)| (a.clone(), b.clone())).collect();
        let mut c = Circuit::unplanned(&sub, &bom, id, voice, spread).map_err(|e| format!("stage {k}: {e}"))?;
        c.luck ^= (k as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15); // or all stages would hiss alike
        let nodes: Vec<(usize, usize)> = c.names.iter().enumerate().map(|(i, n)| Some((i, node(n)?))).collect::<Option<_>>().ok_or("a new node")?;
        nodes.iter().for_each(|(i, n)| c.start.v[*i] = whole.start.v[*n]);
        c.still = ins.iter().map(|n| whole.start.v[*n]).collect();
        c.plan(None).map_err(|e| format!("stage {k}: {e}"))?;
        let place = |c: &Circuit, r: &str| c.devs.iter().zip(&c.refs).find_map(|(d, q)| match d { Dev::Cap { i, .. } if q == r => Some(*i), _ => None });
        let caps = c.refs.iter().filter_map(|r| Some((place(&c, r)?, place(whole, r)?))).collect();
        stages.push(Stage { ins: ins.into_iter().collect(), outs, nodes, caps, c });
    }
    Ok(stages)
}

struct Running { bank: Box<dyn Voices>, x: Vec<f64>, y: Vec<f64>, ins: Vec<usize>, outs: Vec<usize>, nodes: Vec<(usize, usize)>, caps: Vec<(usize, usize)> }
/// The stages of all voices, instead of a `bank` of the whole circuit.
pub(super) struct Split {
    whole: Vec<Circuit>,
    run: Vec<Running>,
    v: Vec<Vec<f64>>, // per voice, every node that some stage puts out or the circuit gets
    seen: (Vec<f64>, Vec<f64>),
}
impl Split {
    pub fn new(mut whole: Vec<Circuit>) -> Self {
        let w = whole.len();
        let mut each: Vec<_> = whole.iter_mut().map(|c| std::mem::take(&mut c.split).into_iter()).collect();
        let mut run = vec![];
        while let Some(all) = each.iter_mut().map(|s| s.next()).collect::<Option<Vec<Stage>>>() {
            let Stage { ins, outs, nodes, caps, .. } = all[0].clone();
            run.push(Running { bank: bank(all.into_iter().map(|s| s.c).collect()), x: vec![0.0; w * ins.len()], y: vec![0.0; w * outs.len()], ins, outs, nodes, caps });
        }
        Split { v: whole.iter().map(|c| c.start.v.clone()).collect(), seen: (whole[0].start.v.clone(), whole[0].start.ic.clone()), whole, run }
    }
}
impl Voices for Split {
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]) {
        let w = self.v.len();
        let n = inputs.len() / w;
        for (l, v) in self.v.iter_mut().enumerate() {
            v[3..3 + n].copy_from_slice(&inputs[l * n..][..n]);
        }
        for s in &mut self.run {
            for (l, v) in self.v.iter().enumerate() {
                s.x[l * s.ins.len()..].iter_mut().zip(&s.ins).for_each(|(x, i)| *x = v[*i]);
            }
            s.bank.eval(&s.x, knobs, &mut s.y);
            for (l, v) in self.v.iter_mut().enumerate() {
                s.outs.iter().zip(&s.y[l * s.outs.len()..]).for_each(|(i, y)| v[*i] = *y);
            }
        }
        let n = outputs.len() / w;
        for (l, v) in self.v.iter().enumerate() {
            outputs[l * n..].iter_mut().zip(&self.whole[l].outputs).for_each(|(o, i)| *o = v[*i]);
        }
    }
    fn commit(&mut self) {
        self.run.iter_mut().for_each(|s| s.bank.commit());
    }
    fn reset(&mut self) {
        self.run.iter_mut().for_each(|s| s.bank.reset());
        self.v.iter_mut().zip(&self.whole).for_each(|(v, c)| v.copy_from_slice(&c.start.v));
    }
    fn failures(&self) -> u64 {
        self.run.iter().map(|s| s.bank.failures()).sum()
    }
    fn state(&mut self, voice: usize) -> (&[f64], &[f64]) {
        let (v, ic) = &mut self.seen;
        v.copy_from_slice(&self.v[voice]);
        ic.fill(0.0);
        for s in &mut self.run {
            let (sv, si) = s.bank.state(voice);
            // an input there is an output, or given, here
            s.nodes.iter().filter(|n| !s.ins.contains(&n.1)).for_each(|(i, n)| v[*n] = sv[*i]);
            s.caps.iter().for_each(|(i, n)| ic[*n] = si[*i]);
        }
        (v, ic)
    }
    fn rest(&self, voice: usize) -> &[f64] {
        &self.whole[voice].start.v
    }
    fn take_state(&mut self, from: &mut dyn Voices) -> bool {
        let mut all: Vec<Given> = self.run.iter().map(|_| Given(vec![])).collect();
        for voice in 0..self.whole.len() {
            let rest = from.rest(voice).to_vec();
            let (v, ic) = from.state(voice);
            if v.len() != self.whole[voice].start.v.len() || rest.len() != v.len() || ic.len() != self.whole[voice].start.ic.len() {
                return false;
            }
            for (s, g) in self.run.iter_mut().zip(&mut all) {
                let size = s.bank.state(voice).1.len();
                let mut i = vec![0.0; size];
                s.caps.iter().for_each(|(a, b)| i[*a] = ic[*b]);
                let pick = |v: &[f64]| s.nodes.iter().map(|n| v[n.1]).collect();
                g.0.push((pick(v), i, pick(&rest)));
            }
            let own = &self.whole[voice].start.v;
            self.v[voice].iter_mut().enumerate().for_each(|(i, a)| *a = own[i] + v[i] - rest[i]);
        }
        self.run.iter_mut().zip(&mut all).fold(true, |ok, (s, g)| s.bank.take_state(g) && ok)
    }
    fn is_frozen(&self) -> bool {
        false
    }
    fn thaw(&mut self) {}
    fn set_level(&mut self, level: Level) {
        self.run.iter_mut().for_each(|s| s.bank.set_level(level));
    }
    fn handed_over(&self) -> u64 {
        self.run.iter().map(|s| s.bank.handed_over()).sum()
    }
    fn passes(&self) -> u64 {
        self.run.iter().map(|s| s.bank.passes()).sum()
    }
}

/// A state to take over: per voice the voltages, the capacitors' currents and the voltages at rest.
struct Given(Vec<(Vec<f64>, Vec<f64>, Vec<f64>)>);
impl Voices for Given {
    fn state(&mut self, voice: usize) -> (&[f64], &[f64]) {
        (&self.0[voice].0, &self.0[voice].1)
    }
    fn rest(&self, voice: usize) -> &[f64] {
        &self.0[voice].2
    }
    fn eval(&mut self, _: &[f64], _: &[f64], _: &mut [f64]) {}
    fn commit(&mut self) {}
    fn reset(&mut self) {}
    fn failures(&self) -> u64 { 0 }
    fn take_state(&mut self, _: &mut dyn Voices) -> bool { false }
    fn is_frozen(&self) -> bool { false }
    fn thaw(&mut self) {}
    fn set_level(&mut self, _: Level) {}
    fn handed_over(&self) -> u64 { 0 }
    fn passes(&self) -> u64 { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How the stages were cut: the parts in each, for looking.
    pub fn cut(c: &Circuit) -> Vec<Vec<String>> {
        c.split.iter().map(|s| s.c.refs.iter().cloned().chain(s.c.latches.iter().map(|l| s.c.names[l.n].clone())).collect()).collect()
    }

    /// A triangle core with an op-amp filter in front of its pitch and one behind it, and a flip-flop after that: four stages, playing as the whole does.
    #[test]
    fn stages_play_like_the_whole() {
        let p = |r: &str, k: &str, v: &str, n: &[&str]| serde_json::json!({"ref": r, "kind": k, "value": v, "nodes": n});
        let spec: BlockSpec = serde_json::from_value(serde_json::json!({"type": "test_stages", "what": "", "inputs": [{"id": "cv", "signal": "cv"}], "outputs": [{"id": "f", "signal": "audio"}, {"id": "saw", "signal": "audio"}, {"id": "half", "signal": "audio"}],
            "parts": [p("U1", "opamp", "TL072", &["cv", "b", "b"]), p("R1", "res", "100k", &["b", "e"]), p("R2", "res", "100k", &["e", "0"]), p("I1", "amps", "50u*(1+e)*(1-2*on)", &["vp", "t"]), p("C1", "cap", "4.7n", &["t", "0"]), p("L1", "amps", "(max(t-12,0)-max(0-t,0))/100", &["t", "0"]),
                p("Q1", "latch", "t-5; 1-t", &["on"]), p("S", "volts", "t*(1-2*on)+6*on", &["saw"]), p("R3", "res", "10k", &["saw", "m"]), p("R4", "res", "20k", &["m", "f"]), p("C2", "cap", "100p", &["m", "f"]),
                p("U2", "opamp", "TL072", &["0", "m", "f"]), p("M", "latch", "min(0.5-s,0-5-f); min(s-0.5,0-5-f)", &["q"]), p("N", "latch", "min(q-0.5,f+5); min(0.5-q,f+5)", &["s"]), p("H", "volts", "s*5", &["half"])]})).unwrap();
        let make = |v| { let mut c = Circuit::build_voice(&spec, &Default::default(), "a", v, &Spread { resistors: 1.0, capacitors: 5.0, ..Default::default() }).unwrap(); crate::block::Block::prepare(&mut c, 96e3); c };
        assert_eq!(cut(&make(0)).len(), 4, "{:?}", cut(&make(0)));
        let lanes: Vec<_> = (0..4).map(make).collect();
        let mut plain = lanes.clone();
        plain.iter_mut().for_each(|c| c.split.clear());
        let (mut a, mut b) = (bank(lanes), bank(plain));
        let (mut x, mut y) = ([0.0; 12], [0.0; 12]);
        let (mut power, mut count) = ([[[0.0f64; 3]; 4]; 2], [[0; 2]; 4]); // power: a, b, their difference
        let mut was = [[0.0; 2]; 4];
        for n in 0..40000 {
            let cv: Vec<f64> = (0..4).map(|v| 1.0 + v as f64 + 0.5 * (n as f64 * 0.001).sin()).collect();
            a.eval(&cv, &[], &mut x);
            b.eval(&cv, &[], &mut y);
            a.commit();
            b.commit();
            for v in 0..4 {
                if n > 1000 {
                    for o in 0..2 {
                        let (p, q) = (x[3 * v + o], y[3 * v + o]);
                        [p * p, q * q, (p - q) * (p - q)].iter().zip(&mut power[o][v]).for_each(|(a, b)| *b += a);
                    }
                }
                for (k, z) in [&x, &y].into_iter().enumerate() {
                    count[v][k] += (was[v][k] < 2.5 && z[3 * v + 2] >= 2.5) as usize;
                    was[v][k] = z[3 * v + 2];
                }
            }
        }
        let apart = power.map(|o| o.map(|p| 10.0 * (p[2] / p[1]).log10()));
        println!("{apart:?} dB {count:?}");
        // They start a tenth of a sample apart, which is the -29 dB of the saw; the pitch is the same to 0.0004 cents. What follows the saw gets rounded edges.
        assert!(apart[1].iter().all(|d| *d < -26.0) && apart[0].iter().all(|d| *d < -18.0) && count.iter().all(|c| c[0] > 100 && c[0].abs_diff(c[1]) < 2), "{apart:?} {count:?}");
        assert_eq!(a.failures() + b.failures(), 0);
        // the state comes over from the whole, and is told as the whole tells it
        let mut fresh = bank((0..4).map(make).collect());
        assert!(fresh.take_state(&mut *b));
        let (v, w) = (fresh.state(2).0.to_vec(), b.state(2).0.to_vec());
        assert!(v.len() == w.len() && v.iter().zip(&w).all(|(a, b)| (a - b).abs() < 1e-9), "{v:?} {w:?}");
    }
}
