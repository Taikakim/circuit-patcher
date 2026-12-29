//! Builds a patch into a running engine and solves it sample by sample.
//!
//! Blocks outside feedback loops run once, in signal order. Blocks in a loop (a strongly connected group) are solved together:
//! the loop is cut at a few block outputs, and quasi-Newton iterations find the values there that reproduce themselves. No
//! cable carries a hidden one-sample delay, except the one back into a block that hears its stereo copies (`blocks::meets`).
use crate::block::{Block, BlockSpec};
use crate::blocks::{self, stage::Stage};
use crate::circuit::{bank::Alone, Circuit, Spread};
use crate::patch::Patch;

/// Which model of the circuits to run, see `blocks::stage`. `open` = the block somebody looks into: always Normal, because only there every
/// part of the drawing has its voltages.
#[derive(Debug, Clone, Copy, Default)]
pub struct Detail<'a> {
    pub stage: Stage,
    pub open: Option<&'a String>,
    /// Eight voices as one group on one thread instead of two on two: less work in all, but a block takes longer. Needs AVX-512, else it is ignored.
    pub one_thread: bool,
}

/// Run at least this fast internally (4x at 44.1 / 48 kHz). Below it, hot feedback does not always settle.
pub const MIN_RATE: f64 = 176_400.0;
const LOOP_TOL: f64 = 1e-7; // volts
const LOOP_ITERS: usize = 25;
const SMOOTH_S: f64 = 0.005; // knob and cable moves glide over ~5 ms

pub(crate) struct Node {
    pub id: String,
    pub kind: String,
    pub bom: std::collections::BTreeMap<String, String>,
    pub stage: Stage, // the model it runs
    pub block: Box<dyn Block>,
    inputs: Vec<Vec<(usize, usize)>>, // per input port: (output slot, cable index)
    pub in_buf: Vec<f64>,
    pub knobs: Vec<f64>,
    knob_target: Vec<f64>,
    pub out_at: usize,
    pub n_out: usize,
}

/// Stands where a circuit was that is solved elsewhere, together with the other voices'.
struct Elsewhere;
impl Block for Elsewhere {
    fn prepare(&mut self, _: f64) {}
    fn reset(&mut self) {}
    fn eval(&mut self, _: &[f64], _: &[f64], _: &mut [f64]) {}
    fn commit(&mut self) {}
}

pub(crate) struct Group {
    pub nodes: Vec<usize>, // execution order
    cuts: Vec<usize>,  // output slots where a loop is cut; empty = no feedback
    x: Vec<f64>,
    r: Vec<f64>,
    r_new: Vec<f64>,
    dx: Vec<f64>,
    jac: Vec<f64>, // d(residual)/dx, kept from sample to sample
    lu: Vec<f64>,
    fresh: bool,
}

pub struct Engine {
    pub(crate) nodes: Vec<Node>,
    pub(crate) groups: Vec<Group>,
    pub(crate) slots: Vec<f64>,
    cable: Vec<f64>,
    cable_target: Vec<f64>,
    cable_ends: Vec<(String, String)>,
    rate: f64,
    spread: Spread,
    pub(crate) host: Option<usize>, // the "host" block
    ear: Option<usize>, // the "input" block
    bend: f64,
    pub(crate) out: usize,
    smooth: f64,
    os: usize,
    down: Down,
    /// Samples whose loop did not settle within the iteration limit (0 in a healthy patch), and the worst residual in volts.
    pub unsettled: u64,
    pub worst_residual: f64,
}

fn split<'a>(s: &'a str) -> Result<(&'a str, &'a str), String> {
    s.split_once('.').ok_or_else(|| format!("cable end '{s}' is not 'block.port'"))
}

impl Engine {
    /// Allocates; call it off the audio thread. Every error names the offending block or cable.
    pub fn build(patch: &Patch, sample_rate: f64, oversample: usize) -> Result<Self, String> {
        let (mut e, apart) = Self::build_voice(patch, sample_rate, oversample, 0, &Spread::default(), Detail::default())?;
        for (n, c) in apart {
            e.nodes[n].block = Box::new(c);
        }
        Ok(e)
    }

    /// One voice, with its own part values. Circuits outside feedback loops come separately, as (block number, circuit): they can
    /// be solved together with those of the other voices.
    pub(crate) fn build_voice(patch: &Patch, sample_rate: f64, oversample: usize, voice: usize, spread: &Spread, detail: Detail) -> Result<(Self, Vec<(usize, Circuit)>), String> {
        let mut circuits = Vec::new();
        let os = oversample.max(1);
        let sr = sample_rate * os as f64;
        let mut nodes: Vec<Node> = Vec::new();
        let mut specs: Vec<BlockSpec> = Vec::new();
        let mut n_slots = 0;
        for inst in &patch.blocks {
            if nodes.iter().any(|n| n.id == inst.id) {
                return Err(format!("two blocks are called '{}'", inst.id));
            }
            let spec = blocks::spec(&inst.kind).ok_or_else(|| format!("block '{}': unknown type '{}'", inst.id, inst.kind))?;
            let mut knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
            for (id, v) in &inst.knobs {
                let i = spec.knobs.iter().position(|k| &k.id == id).ok_or_else(|| format!("block '{}' has no knob '{id}'", inst.id))?;
                let k = &spec.knobs[i];
                if !(k.min..=k.max).contains(v) {
                    return Err(format!("{}.{id} = {v} is outside {} .. {}", inst.id, k.min, k.max));
                }
                knobs[i] = *v;
            }
            let err = |e| format!("block '{}': {e}", inst.id);
            let mut stage = Stage::Normal; // which it stays for blocks without a circuit
            let wanted = if detail.open == Some(&inst.id) { stage } else { detail.stage };
            let mut block: Box<dyn Block> = match blocks::circuit_at(wanted, &inst.kind, &inst.bom, &inst.id, voice, spread) {
                Some(c) => {
                    let (mut c, runs) = c.map_err(err)?;
                    stage = runs;
                    c.prepare(sr);
                    circuits.push((nodes.len(), c));
                    Box::new(Elsewhere)
                }
                None => blocks::create(&inst.kind, &inst.bom).map_err(err)?,
            };
            match (&inst.setup, block.setup()) {
                (Some(new), Some(own)) => {
                    new.check().map_err(|e| format!("block '{}': {e}", inst.id))?;
                    own.clone_from(new);
                }
                (Some(_), None) => return Err(format!("block '{}' has no patterns", inst.id)),
                _ => {}
            }
            block.prepare(sr);
            nodes.push(Node {
                id: inst.id.clone(), kind: inst.kind.clone(), bom: inst.bom.clone(), stage, block, inputs: vec![Vec::new(); spec.inputs.len()],
                in_buf: vec![0.0; spec.inputs.len()], knob_target: knobs.clone(), knobs, out_at: n_slots, n_out: spec.outputs.len(),
            });
            n_slots += spec.outputs.len();
            specs.push(spec);
        }
        let find = |id: &str| patch.blocks.iter().position(|b| b.id == id).ok_or_else(|| format!("no block called '{id}'"));
        let mut edges = Vec::new(); // (from node, output slot, to node)
        for (c, cable) in patch.cables.iter().enumerate() {
            let ((a, ap), (b, bp)) = (split(&cable.from)?, split(&cable.to)?);
            let (a, b) = (find(a)?, find(b)?);
            let o = specs[a].outputs.iter().position(|p| p.id == ap).ok_or_else(|| format!("'{}' is not an output", cable.from))?;
            let i = specs[b].inputs.iter().position(|p| p.id == bp).ok_or_else(|| format!("'{}' is not an input", cable.to))?;
            if !cable.amount.is_finite() {
                return Err(format!("cable {} -> {}: amount is not a number", cable.from, cable.to));
            }
            let slot = nodes[a].out_at + o;
            nodes[b].inputs[i].push((slot, c));
            if !(crate::blocks::meets(&nodes[b].kind) && bp == "back") {
                edges.push((a, slot, b));
            }
        }
        let outs: Vec<usize> = nodes.iter().enumerate().filter(|(_, n)| n.kind == "out").map(|(i, _)| i).collect();
        let [out] = outs[..] else { return Err(format!("a patch needs exactly one 'out' block, found {}", outs.len())) };
        let hosts: Vec<usize> = nodes.iter().enumerate().filter(|(_, n)| crate::blocks::plays_notes(&n.kind)).map(|(i, _)| i).collect();
        if hosts.len() > 1 {
            return Err("a patch can have only one block that plays the host's notes".into());
        }
        let ears: Vec<usize> = nodes.iter().enumerate().filter(|(_, n)| n.kind == "input").map(|(i, _)| i).collect();
        if ears.len() > 1 {
            return Err("a patch can have only one 'input' block".into());
        }
        let groups = order(nodes.len(), &edges);
        let looped = |n: usize| groups.iter().any(|g| !g.cuts.is_empty() && g.nodes.contains(&n));
        let (inside, apart): (Vec<_>, Vec<_>) = circuits.into_iter().partition(|c| looped(c.0));
        for (n, c) in inside {
            nodes[n].block = Box::new(Alone::new(c));
        }
        groups.iter().filter(|g| !g.cuts.is_empty()).flat_map(|g| &g.nodes).for_each(|n| nodes[*n].block.in_loop(true));
        let cable: Vec<f64> = patch.cables.iter().map(|c| c.amount).collect();
        Ok((Engine {
            out: nodes[out].out_at, nodes, groups, slots: vec![0.0; n_slots], cable_target: cable.clone(), cable,
            host: hosts.first().copied(), ear: ears.first().copied(), bend: 0.0, smooth: 1.0 - (-1.0 / (SMOOTH_S * sr)).exp(), os, down: Down::new(os), spread: *spread,
            cable_ends: patch.cables.iter().map(|c| (c.from.clone(), c.to.clone())).collect(), rate: sr,
            unsettled: 0, worst_residual: 0.0,
        }, apart))
    }

    /// The inner voltages of block number `block`, see `Block::taps`.
    pub fn taps(&self, block: usize) -> &[f64] {
        self.nodes.get(block).map_or(&[], |n| n.block.taps())
    }

    /// Samples on which some block's inner solver failed (0 in a healthy patch).
    pub fn block_failures(&self) -> u64 {
        self.nodes.iter().map(|n| n.block.failures()).sum()
    }

    pub fn set_host(&mut self, pitch_v: f64, gate: bool, velocity: f64) {
        if let Some(h) = self.host {
            self.nodes[h].block.notes(pitch_v, self.bend, gate, velocity);
        }
    }

    /// Does the patch use the audio input?
    pub fn listens(&self) -> bool {
        self.ear.is_some()
    }
    /// See `Block::hear`. `Poly` does the way up from the host's rate.
    pub fn hear(&mut self, x: f64) {
        if let Some(e) = self.ear {
            self.nodes[e].block.hear(x);
        }
    }

    /// See `Block::strike`.
    pub fn strike(&mut self) {
        if let Some(h) = self.host {
            self.nodes[h].block.strike();
        }
    }

    pub fn set_tempo(&mut self, beats_per_minute: f64) {
        if let Some(h) = self.host {
            self.nodes[h].block.tempo(beats_per_minute / 60.0);
        }
    }

    /// Pitch bend in volts, used from the next `set_host` on. It is added after the glide.
    pub fn set_bend(&mut self, volts: f64) {
        self.bend = volts;
    }

    /// Delay of the output filter in host samples (it is not in any feedback loop).
    pub fn latency(&self) -> u32 {
        self.down.latency()
    }

    /// (block index, knob index) for `set_knob`; look it up once, off the audio thread.
    pub fn knob_index(&self, block: &str, knob: &str) -> Option<(usize, usize)> {
        let n = self.nodes.iter().position(|n| n.id == block)?;
        Some((n, blocks::spec(&self.nodes[n].kind)?.knobs.iter().position(|k| k.id == knob)?))
    }

    /// Whether that was a change.
    pub fn set_knob(&mut self, at: (usize, usize), value: f64) -> bool {
        std::mem::replace(&mut self.nodes[at.0].knob_target[at.1], value) != value
    }

    pub fn set_cable(&mut self, index: usize, amount: f64) -> bool {
        std::mem::replace(&mut self.cable_target[index], amount) != amount
    }

    /// Without gliding.
    pub(crate) fn jump_knob(&mut self, at: (usize, usize)) {
        let n = &mut self.nodes[at.0];
        n.knobs[at.1] = n.knob_target[at.1];
    }
    pub(crate) fn jump_cable(&mut self, index: usize) {
        self.cable[index] = self.cable_target[index];
    }
    /// Are all knobs where the other voice's are, or on the last billionth of the way there?
    pub(crate) fn stands_like(&self, other: &Engine) -> bool {
        self.nodes.iter().zip(&other.nodes).all(|(a, b)| a.knob_target == b.knob_target && a.knobs.iter().zip(&b.knobs).all(|(x, y)| (x - y).abs() <= 1e-9 * y.abs().max(1e-3)))
    }

    /// Take over from the engine that was playing: blocks with the same id and type keep their state (filters keep ringing,
    /// oscillators keep their phase), knobs and cables glide from where they were, new cables fade in. Swaps boxes, allocates
    /// nothing. Returns false and does nothing if the two engines run at different rates.
    pub fn adopt(&mut self, old: &mut Engine) -> bool {
        if (self.os, self.rate) != (old.os, old.rate) {
            return false;
        }
        for (i, ends) in self.cable_ends.iter().enumerate() {
            self.cable[i] = old.cable_ends.iter().position(|e| e == ends).map_or(0.0, |j| old.cable[j]);
        }
        self.unsettled += old.unsettled;
        self.worst_residual = self.worst_residual.max(old.worst_residual);
        for n in &mut self.nodes {
            if let Some(o) = old.nodes.iter_mut().find(|o| o.id == n.id && o.kind == n.kind) {
                if n.stage != o.stage {
                    // another circuit inside: it starts from rest
                } else if n.bom == o.bom && (self.spread == old.spread || n.block.taps().is_empty() || crate::blocks::plays_notes(&n.kind)) {
                    std::mem::swap(&mut n.block, &mut o.block);
                    if let (Some(a), Some(b)) = (n.block.setup(), o.block.setup()) {
                        std::mem::swap(a, b); // plays on, but by the new patterns
                    }
                } else {
                    n.block.take_state(o.block.taps(), o.block.cap_currents(), o.block.rest());
                }
                n.knobs.copy_from_slice(&o.knobs);
                self.slots[n.out_at..n.out_at + n.n_out].copy_from_slice(&old.slots[o.out_at..o.out_at + o.n_out]);
            }
        }
        self.down.follow(&old.down);
        true
    }

    pub fn reset(&mut self) {
        self.nodes.iter_mut().for_each(|n| n.block.reset());
        self.groups.iter_mut().for_each(|g| g.fresh = true);
        self.slots.fill(0.0);
        self.down.hist.fill(0.0);
    }

    /// One output sample in volts, at the host rate.
    pub fn process(&mut self) -> f64 {
        for _ in 0..self.os {
            let v = self.step();
            self.down.push(v);
        }
        self.down.out()
    }

    /// One step at the internal (oversampled) rate.
    pub fn step(&mut self) -> f64 {
        self.glide();
        for g in 0..self.groups.len() {
            self.run_group(g);
        }
        self.slots[self.out]
    }

    /// Knobs and cables on their way to where they were set.
    pub(crate) fn glide(&mut self) {
        for (c, t) in self.cable.iter_mut().zip(&self.cable_target) {
            *c += (t - *c) * self.smooth;
        }
        for n in &mut self.nodes {
            for (k, t) in n.knobs.iter_mut().zip(&n.knob_target) {
                *k += (t - *k) * self.smooth;
            }
        }
    }

    pub(crate) fn run_group(&mut self, g: usize) {
        let g = &mut self.groups[g];
        if !g.cuts.is_empty() {
            let res = solve(g, &mut self.nodes, &mut self.slots, &self.cable);
            self.unsettled += (res > LOOP_TOL) as u64;
            self.worst_residual = self.worst_residual.max(res);
        } else {
            run(&g.nodes, &mut self.nodes, &mut self.slots, &self.cable);
        }
        for &n in &g.nodes {
            self.nodes[n].block.commit();
        }
    }

    /// Fill the block's inputs from its cables.
    pub(crate) fn gather(&mut self, node: usize) {
        self.nodes[node].gather(&self.slots, &self.cable);
    }
}

impl Node {
    #[inline]
    fn gather(&mut self, slots: &[f64], cable: &[f64]) {
        for (v, src) in self.in_buf.iter_mut().zip(&self.inputs) {
            *v = src.iter().map(|&(s, c)| slots[s] * cable[c]).sum();
        }
    }
}

/// From the host's rate up to the internal one, with the filter of `Down`.
pub(crate) struct Up {
    fir: Vec<f64>, // the taps of the first inner sample, then of the second...
    hist: Vec<f64>, // twice over, so that the last `n` lie in one piece
    pos: usize,
    n: usize,
}
impl Up {
    pub fn new(os: usize) -> Up {
        let taps = Down::new(os).fir;
        let n = taps.len() / os;
        Up { fir: (0..os).flat_map(|p| { let t = &taps; (0..n).rev().map(move |k| t[p + k * os] * os as f64) }).collect(), hist: vec![0.0; 2 * n], pos: 0, n }
    }
    pub fn follow(&mut self, old: &Up) {
        if self.n == old.n {
            self.hist.copy_from_slice(&old.hist);
            self.pos = old.pos;
        }
    }
    pub fn reset(&mut self) {
        self.hist.fill(0.0);
    }
    /// Up and down again, in host samples: together a whole number.
    pub fn latency(&self) -> u32 {
        self.n as u32 - 1
    }
    pub fn push(&mut self, x: f64) {
        (self.hist[self.pos], self.hist[self.pos + self.n]) = (x, x);
        self.pos = (self.pos + 1) % self.n;
    }
    /// Inner sample `i` after the last `push`
    pub fn out(&self, i: usize) -> f64 {
        self.hist[self.pos..][..self.n].iter().zip(&self.fir[i * self.n..]).map(|(a, b)| a * b).sum()
    }
}

/// From the internal rate down to the host's.
pub(crate) struct Down {
    fir: Vec<f64>,
    pub hist: Vec<f64>,
    pos: usize,
    os: usize,
}
impl Down {
    pub fn new(os: usize) -> Down {
        let taps = if os == 1 { 1 } else { 48 * os };
        Down { fir: lowpass(taps, os), hist: vec![0.0; taps], pos: 0, os }
    }
    pub fn latency(&self) -> u32 {
        ((self.fir.len() - 1) as f64 / 2.0 / self.os as f64).round() as u32
    }
    pub fn follow(&mut self, old: &Down) {
        if self.hist.len() == old.hist.len() {
            self.hist.copy_from_slice(&old.hist);
            self.pos = old.pos;
        }
    }
    pub fn push(&mut self, v: f64) {
        self.hist[self.pos] = v;
        self.pos = (self.pos + 1) % self.hist.len();
    }
    pub fn out(&self) -> f64 {
        let (new, old) = self.hist.split_at(self.pos);
        let k = old.len();
        old.iter().zip(&self.fir[..k]).map(|(a, b)| a * b).sum::<f64>() + new.iter().zip(&self.fir[k..]).map(|(a, b)| a * b).sum::<f64>()
    }
}

fn run(order: &[usize], nodes: &mut [Node], slots: &mut [f64], cable: &[f64]) {
    for &i in order {
        let n = &mut nodes[i];
        n.gather(slots, cable);
        n.block.eval(&n.in_buf, &n.knobs, &mut slots[n.out_at..n.out_at + n.n_out]);
    }
}

/// r(x) = (what the cut outputs become when x is assumed there) - x
fn residual(g_nodes: &[usize], cuts: &[usize], x: &[f64], r: &mut [f64], nodes: &mut [Node], slots: &mut [f64], cable: &[f64]) -> f64 {
    for (&c, &v) in cuts.iter().zip(x) {
        slots[c] = v;
    }
    run(g_nodes, nodes, slots, cable);
    let mut worst = 0.0f64;
    for ((r, &c), &v) in r.iter_mut().zip(cuts).zip(x) {
        *r = slots[c] - v;
        worst = if r.is_finite() { worst.max(r.abs()) } else { f64::INFINITY };
    }
    worst
}

fn solve(g: &mut Group, nodes: &mut [Node], slots: &mut [f64], cable: &[f64]) -> f64 {
    let n = g.cuts.len();
    for (x, &c) in g.x.iter_mut().zip(&g.cuts) {
        *x = slots[c]; // start from the previous sample
    }
    let mut err = residual(&g.nodes, &g.cuts, &g.x, &mut g.r, nodes, slots, cable);
    let mut rebuilt = false;
    for it in 0..LOOP_ITERS {
        if err <= LOOP_TOL {
            break;
        }
        if g.fresh || (it >= 6 && !rebuilt) {
            for j in 0..n {
                let (keep, step) = (g.x[j], 1e-5);
                g.x[j] += step;
                residual(&g.nodes, &g.cuts, &g.x, &mut g.r_new, nodes, slots, cable);
                g.x[j] = keep;
                for i in 0..n {
                    g.jac[i * n + j] = (g.r_new[i] - g.r[i]) / step;
                }
            }
            rebuilt = true;
            g.fresh = false;
        }
        g.lu.copy_from_slice(&g.jac);
        for (d, r) in g.dx.iter_mut().zip(&g.r) {
            *d = -r;
        }
        if !gauss(&mut g.lu, &mut g.dx, n) {
            g.dx.copy_from_slice(&g.r); // singular: plain substitution step
        }
        let big = g.dx.iter().fold(0.0f64, |m, d| m.max(d.abs()));
        if big > 2.0 {
            g.dx.iter_mut().for_each(|d| *d *= 2.0 / big); // at most 2 V per iteration
        }
        g.x.iter_mut().zip(&g.dx).for_each(|(x, d)| *x += d);
        let before = err;
        err = residual(&g.nodes, &g.cuts, &g.x, &mut g.r_new, nodes, slots, cable);
        for _ in 0..6 {
            if err <= before {
                break;
            }
            g.dx.iter_mut().for_each(|d| *d *= 0.5); // worse than before: take back half the step
            g.x.iter_mut().zip(&g.dx).for_each(|(x, d)| *x -= d);
            err = residual(&g.nodes, &g.cuts, &g.x, &mut g.r_new, nodes, slots, cable);
        }
        // Broyden: correct the slope with what this step showed
        let norm: f64 = g.dx.iter().map(|d| d * d).sum();
        if norm > 1e-24 && err.is_finite() {
            for i in 0..n {
                let pred: f64 = (0..n).map(|j| g.jac[i * n + j] * g.dx[j]).sum();
                let c = (g.r_new[i] - g.r[i] - pred) / norm;
                for j in 0..n {
                    g.jac[i * n + j] += c * g.dx[j];
                }
            }
        }
        g.r.copy_from_slice(&g.r_new);
    }
    if err > LOOP_TOL {
        g.fresh = true;
    }
    err
}

fn gauss(a: &mut [f64], b: &mut [f64], n: usize) -> bool {
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs())).unwrap();
        if !(a[p * n + k].abs() > 1e-12) {
            return false;
        }
        if p != k {
            (0..n).for_each(|j| a.swap(k * n + j, p * n + j));
            b.swap(k, p);
        }
        for i in k + 1..n {
            let f = a[i * n + k] / a[k * n + k];
            (k..n).for_each(|j| a[i * n + j] -= f * a[k * n + j]);
            b[i] -= f * b[k];
        }
    }
    for k in (0..n).rev() {
        b[k] = (b[k] - (k + 1..n).map(|j| a[k * n + j] * b[j]).sum::<f64>()) / a[k * n + k];
    }
    true
}

/// Tarjan's strongly connected components, in signal order; each loop's blocks are ordered so that few outputs are cut.
fn order(n: usize, edges: &[(usize, usize, usize)]) -> Vec<Group> {
    let mut reach = vec![false; n * n]; // small graphs: plain transitive closure is clear and fast enough
    edges.iter().for_each(|&(a, _, b)| reach[a * n + b] = true);
    for k in 0..n {
        for i in 0..n {
            if reach[i * n + k] {
                for j in 0..n {
                    reach[i * n + j] |= reach[k * n + j];
                }
            }
        }
    }
    let mut left: Vec<usize> = (0..n).collect();
    let mut groups = Vec::new();
    while let Some(&first) = left.iter().find(|&&i| left.iter().all(|&j| !reach[j * n + i] || reach[i * n + j])) {
        let members: Vec<usize> = left.iter().copied().filter(|&j| j == first || (reach[first * n + j] && reach[j * n + first])).collect();
        left.retain(|i| !members.contains(i));
        let (mut todo, mut seq) = (members.clone(), Vec::new());
        while !todo.is_empty() {
            // next: the block with the fewest inputs still waiting inside this loop
            let waiting = |i: usize| edges.iter().filter(|e| e.2 == i && todo.contains(&e.0)).count();
            let next = *todo.iter().min_by_key(|&&i| waiting(i)).unwrap();
            todo.retain(|&i| i != next);
            seq.push(next);
        }
        let at = |i: usize| seq.iter().position(|&s| s == i);
        let mut cuts: Vec<usize> = edges.iter().filter(|e| matches!((at(e.0), at(e.2)), (Some(a), Some(b)) if a >= b)).map(|e| e.1).collect();
        cuts.sort_unstable();
        cuts.dedup();
        let k = cuts.len();
        groups.push(Group { nodes: seq, cuts, x: vec![0.0; k], r: vec![0.0; k], r_new: vec![0.0; k], dx: vec![0.0; k], jac: vec![0.0; k * k], lu: vec![0.0; k * k], fresh: true });
    }
    groups
}

/// Blackman-windowed sinc, passband to ~0.45 of the host rate, unity at DC.
fn lowpass(taps: usize, os: usize) -> Vec<f64> {
    use std::f64::consts::PI;
    if taps == 1 {
        return vec![1.0];
    }
    let (m, fc) = ((taps - 1) as f64, 0.46 / os as f64);
    let mut h: Vec<f64> = (0..taps).map(|i| {
        let t = i as f64 - m / 2.0;
        let w = 0.42 - 0.5 * (2.0 * PI * i as f64 / m).cos() + 0.08 * (4.0 * PI * i as f64 / m).cos();
        w * if t.abs() < 1e-9 { 2.0 * fc } else { (2.0 * PI * fc * t).sin() / (PI * t) }
    }).collect();
    let s: f64 = h.iter().sum();
    h.iter_mut().for_each(|v| *v /= s);
    h
}
