//! Runs any circuit given as a parts list with its wiring: every sample, find the node voltages at which the currents into every
//! node add up to zero. Capacitors use the trapezoid rule, transistors and diodes Newton's method with SPICE's junction limiting.
//!
//! Kinds of part (`nodes` in this order; "0" is ground, "vp"/"vn" the +12/-12 V rails, input ports are nodes of the same name):
//!   res [a, b] ohms        cap [a, b] farads        pot [top, wiper, bottom] ohms + knob, optional taper "audio" and end ohms
//!   npn, pnp [c, b, e]     diode [anode, cathode]   opamp [in+, in-, out]        value = model name, see `models`
//!   volts [a] formula: node a is held at this voltage     amps [a, b] formula: this current flows from a to b
//! Left out compared with ngspice's cards: series resistances inside transistors and diodes, and how their capacitance varies.
pub mod expr;
pub mod lu;

use crate::block::{Block, BlockSpec, Part};
use expr::{value, Expr, Name, MAX_DEPS};
use lu::{dense, Sparse};
use std::collections::BTreeMap;

const VT: f64 = 1.380649e-23 * 300.15 / 1.602176634e-19;
const TOL: f64 = 1e-7; // volts moved by the last Newton pass; the error left is about its square
const RAIL: f64 = 12.0;
const GMIN: f64 = 1e-12;
/// Junction capacitance of a diode. This and the transistors' are taken as constant, and always step with backward Euler. They hardly
/// change the sound, but without them a node between switched-off transistors has nothing that says where it is.
const C_DIODE: f64 = 4e-12;
const MOST_PASSES: usize = 50;
const MOST_SLICES: usize = 60; // attempts at a sample that has to be cut up

#[derive(Debug, Clone, Copy)]
struct Bjt {
    is: f64,
    bf: f64,
    br: f64,
    vaf: f64,
    ise: f64,
    ne: f64,
    ikf: f64,
    cje: f64,
    cjc: f64,
}
#[derive(Debug, Clone, Copy)]
struct Opamp {
    gm: f64,
    imax: f64,
    cc: f64,
    a0: f64,
}

pub mod models {
    use super::{Bjt, Opamp};
    pub(super) fn bjt(name: &str) -> Option<Bjt> {
        Some(match name {
            "2N3904" => Bjt { is: 6.734e-15, bf: 416.4, br: 0.7371, vaf: 74.03, ise: 6.734e-15, ne: 1.259, ikf: 66.78e-3, cje: 4.493e-12, cjc: 3.638e-12 },
            _ => return None,
        })
    }
    pub fn names(kind: &str) -> &'static [&'static str] {
        match kind {
            "npn" | "pnp" => &["2N3904"],
            "diode" => &["1N4148"],
            "opamp" => &["TL072", "NE5532", "LM358", "UA741"],
            _ => &[],
        }
    }
    /// (IS, N)
    pub(super) fn diode(name: &str) -> Option<(f64, f64)> {
        Some(match name {
            "1N4148" => (2.52e-9, 1.752),
            _ => return None,
        })
    }
    pub(super) fn opamp(name: &str) -> Option<Opamp> {
        Some(match name {
            "TL072" => Opamp { gm: 1e-3, imax: 0.69e-3, cc: 53e-12, a0: 2e5 },
            "NE5532" => Opamp { gm: 1e-3, imax: 0.48e-3, cc: 16e-12, a0: 1e5 },
            "LM358" => Opamp { gm: 1e-3, imax: 80e-6, cc: 160e-12, a0: 1e5 },
            "UA741" => Opamp { gm: 1e-3, imax: 80e-6, cc: 160e-12, a0: 2e5 },
            _ => return None,
        })
    }
}

/// A formula that is a straight line in the unknown voltages: value at 0 V and slopes, worked out once per sample.
type Line = (f64, [f64; MAX_DEPS]);

enum Dev {
    /// conductance fixed by a value, or one half of a pot
    Res { a: usize, b: usize, g: f64, j: [usize; 4] },
    Pot { a: usize, w: usize, b: usize, r: f64, end: f64, audio: bool, knob: usize, j: [usize; 8] },
    Cap { a: usize, b: usize, c: f64, i: usize, j: [usize; 4] },
    Bjt { c: usize, b: usize, e: usize, m: Bjt, sign: f64, lim: usize, j: [usize; 9] },
    Diode { a: usize, b: usize, is: f64, nvt: f64, lim: usize, j: [usize; 4] },
    /// x = the compensation node inside: tanh input stage into cc, clamp at 10.5 V, 50 ohm output. That node is far faster than a
    /// sample, so it always steps with backward Euler: the trapezoid rule would ring on the clamp.
    Opamp { p: usize, m: usize, o: usize, x: usize, k: Opamp, j: [usize; 5] },
    Volts { node: usize, f: Expr, line: Option<Line>, jn: usize, j: Vec<usize> },
    Amps { a: usize, b: usize, f: Expr, line: Option<Line>, j: Vec<(usize, usize)> },
}

#[derive(Clone)]
struct State {
    v: Vec<f64>,  // every node
    ic: Vec<f64>, // capacitor currents
}

pub struct Circuit {
    names: Vec<String>,
    refs: Vec<String>, // part of each device
    devs: Vec<Dev>,
    fixed: Vec<(usize, Expr)>, // nodes that follow inputs and knobs only
    inputs: Vec<usize>,
    outputs: Vec<usize>,
    defaults: Vec<f64>,
    row: Vec<usize>, // node -> unknown, usize::MAX if its voltage is given
    unknown: Vec<usize>,
    h: f64,
    euler: bool,
    lu: Option<Sparse>,
    base: Vec<f64>,
    jac: Vec<f64>,
    full: Vec<f64>,
    f0: Vec<f64>,
    f: Vec<f64>,
    dx: Vec<f64>,
    lim: Vec<f64>,
    reach: Vec<f64>, // most volts each unknown may move per pass
    room: Vec<f64>,  // the same, while a node keeps turning round
    moved: Vec<f64>,
    start: State,
    s: State,
    old_v: Vec<f64>,
    t: State,
    hold: State,
    x_now: Vec<f64>, // inputs and knobs of the trial, and of the committed sample before it
    k_now: Vec<f64>,
    x_was: Vec<f64>,
    k_was: Vec<f64>,
    x_mid: Vec<f64>,
    k_mid: Vec<f64>,
    pub cut: u64, // samples that needed slices since `prepare`
    fresh: bool,
    ok: bool,
    failed: u64,
    pub passes: u64, // Newton passes since `prepare`, for judging cost
}

fn at(node: &str) -> bool {
    !node.is_empty() && node.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Circuit {
    /// `bom` replaces part values by reference, e.g. {"C18": "22n"}. Errors name the part.
    pub fn build(spec: &BlockSpec, bom: &BTreeMap<String, String>) -> Result<Circuit, String> {
        let mut names: Vec<String> = ["0", "vp", "vn"].map(String::from).into();
        names.extend(spec.inputs.iter().map(|p| p.id.clone()));
        let given = names.len();
        for r in bom.keys() {
            if !spec.parts.iter().any(|p| &p.id == r) {
                return Err(format!("no part called '{r}'"));
            }
        }
        for (i, p) in spec.parts.iter().enumerate() {
            if spec.parts[..i].iter().any(|q| q.id == p.id) {
                return Err(format!("two parts are called '{}'", p.id));
            }
            for n in &p.nodes {
                if !at(n) {
                    return Err(format!("{}: '{n}' is not a node name", p.id));
                }
                if !names.contains(n) {
                    names.push(n.clone());
                }
            }
        }
        if let Some(k) = spec.knobs.iter().find(|k| names.contains(&k.id)) {
            return Err(format!("'{}' is both a knob and a node", k.id));
        }
        let node = |n: &str, names: &[String]| names.iter().position(|m| m == n).unwrap();
        let name_of = |s: &str, names: &[String]| names.iter().position(|m| m == s).map(Name::Node).or_else(|| spec.knobs.iter().position(|k| k.id == s).map(Name::Knob));
        let val = |p: &Part| bom.get(&p.id).cloned().unwrap_or_else(|| p.value.clone());
        let formula = |p: &Part, names: &[String]| Expr::parse(&val(p), &|s| name_of(s, names)).map_err(|e| format!("{}: {e}", p.id));

        // Formula sources that depend only on given nodes give their node a known voltage.
        let mut known = vec![false; names.len()];
        known[..given].fill(true);
        let mut fixed: Vec<(usize, Expr)> = Vec::new();
        let mut is_fixed = vec![false; spec.parts.len()];
        loop {
            let before = fixed.len();
            for (i, p) in spec.parts.iter().enumerate().filter(|(_, p)| p.kind == "volts") {
                let [n] = &p.nodes[..] else { return Err(format!("{}: volts takes one node", p.id)) };
                let (n, f) = (node(n, &names), formula(p, &names)?);
                if !is_fixed[i] && f.deps.iter().all(|d| known[*d]) {
                    if known[n] {
                        return Err(format!("{}: node '{}' already has a voltage", p.id, names[n]));
                    }
                    known[n] = true;
                    is_fixed[i] = true;
                    fixed.push((n, f));
                }
            }
            if fixed.len() == before {
                break;
            }
        }

        let (mut devs, mut refs, mut n_cap, mut n_lim) = (Vec::new(), Vec::new(), 0, 0);
        for (_, p) in spec.parts.iter().enumerate().filter(|(i, _)| !is_fixed[*i]) {
            let n: Vec<usize> = p.nodes.iter().map(|n| node(n, &names)).collect();
            let text = val(p);
            let want = |k: usize| if n.len() == k { Ok(()) } else { Err(format!("{}: {} takes {k} nodes, not {}", p.id, p.kind, n.len())) };
            let number = || value(&text).filter(|v| *v > 0.0 && v.is_finite()).ok_or_else(|| format!("{}: '{text}' is not a value", p.id));
            let unknown = || format!("{}: no {} model called '{text}'", p.id, p.kind);
            refs.push(p.id.clone());
            devs.push(match p.kind.as_str() {
                "res" => { want(2)?; Dev::Res { a: n[0], b: n[1], g: 1.0 / number()?, j: [0; 4] } }
                "pot" => {
                    want(3)?;
                    let k = p.knob.as_ref().and_then(|k| spec.knobs.iter().position(|s| &s.id == k)).ok_or_else(|| format!("{}: a pot needs a knob", p.id))?;
                    Dev::Pot { a: n[0], w: n[1], b: n[2], r: number()?, end: p.end.unwrap_or(1.0), audio: p.taper.as_deref() == Some("audio"), knob: k, j: [0; 8] }
                }
                "cap" => { want(2)?; n_cap += 1; Dev::Cap { a: n[0], b: n[1], c: number()?, i: n_cap - 1, j: [0; 4] } }
                "npn" | "pnp" => {
                    want(3)?;
                    n_lim += 2;
                    let sign = if p.kind == "npn" { 1.0 } else { -1.0 };
                    Dev::Bjt { c: n[0], b: n[1], e: n[2], m: models::bjt(&text).ok_or_else(unknown)?, sign, lim: n_lim - 2, j: [0; 9] }
                }
                "diode" => {
                    want(2)?;
                    n_lim += 1;
                    let (is, nn) = models::diode(&text).ok_or_else(unknown)?;
                    Dev::Diode { a: n[0], b: n[1], is, nvt: nn * VT, lim: n_lim - 1, j: [0; 4] }
                }
                "opamp" => {
                    want(3)?;
                    names.push(format!("{}.x", p.id));
                    known.push(false);
                    Dev::Opamp { p: n[0], m: n[1], o: n[2], x: names.len() - 1, k: models::opamp(&text).ok_or_else(unknown)?, j: [0; 5] }
                }
                "volts" => Dev::Volts { node: n[0], f: formula(p, &names)?, line: None, jn: 0, j: vec![] },
                "amps" => { want(2)?; Dev::Amps { a: n[0], b: n[1], f: formula(p, &names)?, line: None, j: vec![] } }
                k => return Err(format!("{}: unknown kind of part '{k}'", p.id)),
            });
        }
        let unknown: Vec<usize> = (0..names.len()).filter(|n| !known[*n]).collect();
        let mut row = vec![usize::MAX; names.len()];
        unknown.iter().enumerate().for_each(|(i, n)| row[*n] = i);
        let mut held = vec![false; names.len()];
        for (d, r) in devs.iter_mut().zip(&refs) {
            match d {
                Dev::Volts { node, f, line, .. } => {
                    if known[*node] || std::mem::replace(&mut held[*node], true) {
                        return Err(format!("{r}: node '{}' already has a voltage", names[*node]));
                    }
                    *line = f.is_affine(&|n| !known[n]).then_some((0.0, [0.0; MAX_DEPS]));
                }
                Dev::Amps { f, line, .. } => *line = f.is_affine(&|n| !known[n]).then_some((0.0, [0.0; MAX_DEPS])),
                _ => {}
            }
        }
        let port = |p: &crate::block::Port| names.iter().position(|n| n == &p.id).ok_or_else(|| format!("output '{}' is not a node", p.id));
        let outputs = spec.outputs.iter().map(port).collect::<Result<Vec<_>, _>>()?;
        let (n, nn) = (unknown.len(), names.len());
        let on_junction = |n: usize| devs.iter().any(|d| match d {
            Dev::Bjt { c, b, e, .. } => [*c, *b, *e].contains(&n),
            Dev::Diode { a, b, .. } => [*a, *b].contains(&n),
            _ => false,
        });
        let reach = unknown.iter().map(|n| if held[*n] { f64::INFINITY } else if on_junction(*n) { 2.0 } else { 24.0 }).collect();
        let zero = State { v: vec![0.0; nn], ic: vec![0.0; n_cap] };
        let (xs, ks): (Vec<f64>, Vec<f64>) = (vec![0.0; spec.inputs.len()], spec.knobs.iter().map(|k| k.default).collect());
        let mut c = Circuit {
            names, refs, devs, fixed, inputs: (3..given).collect(), outputs, defaults: spec.knobs.iter().map(|k| k.default).collect(), row, unknown,
            h: 1.0, euler: true, lu: None, base: vec![0.0; n * n + 1], jac: vec![0.0; n * n + 1], full: vec![0.0; n * n], f0: vec![0.0; n + 1], f: vec![0.0; n + 1], dx: vec![0.0; n],
            lim: vec![0.0; n_lim], reach, room: vec![0.0; n], moved: vec![0.0; n], start: zero.clone(), s: zero.clone(), old_v: vec![0.0; nn], t: zero.clone(), hold: zero, x_now: xs.clone(), k_now: ks.clone(), x_was: xs.clone(), k_was: ks.clone(), x_mid: xs, k_mid: ks, cut: 0, fresh: true, ok: true, failed: 0, passes: 0,
        };
        c.slots();
        c.settle()?;
        Ok(c)
    }

    /// Where each device's slopes go: a full matrix until the sparse plan exists.
    fn slots(&mut self) {
        let n = self.unknown.len();
        let (row, lu) = (&self.row, &self.lu);
        let none = lu.as_ref().map_or(n * n, |l| l.used);
        let s = |r: usize, c: usize| match (row[r], row[c]) {
            (usize::MAX, _) | (_, usize::MAX) => none,
            (r, c) => lu.as_ref().map_or(r * n + c, |l| l.at(r, c)),
        };
        let pair = |a, b| [s(a, a), s(a, b), s(b, a), s(b, b)];
        // a held node's own balance is replaced by "voltage = formula": currents into it need no entry
        let held: Vec<usize> = self.devs.iter().filter_map(|d| if let Dev::Volts { node, .. } = d { Some(*node) } else { None }).collect();
        for d in &mut self.devs {
            match d {
                Dev::Res { a, b, j, .. } | Dev::Cap { a, b, j, .. } | Dev::Diode { a, b, j, .. } => *j = pair(*a, *b),
                Dev::Pot { a, w, b, j, .. } => {
                    j[..4].copy_from_slice(&pair(*a, *w));
                    j[4..].copy_from_slice(&pair(*w, *b));
                }
                Dev::Bjt { c, b, e, j, .. } => {
                    let k = [*c, *b, *e];
                    (0..9).for_each(|i| j[i] = s(k[i / 3], k[i % 3]));
                }
                Dev::Opamp { p, m, o, x, j, .. } => *j = [s(*x, *p), s(*x, *m), s(*x, *x), s(*o, *x), s(*o, *o)],
                Dev::Volts { node, f, jn, j, .. } => {
                    *jn = s(*node, *node);
                    *j = f.deps.iter().map(|d| s(*node, *d)).collect();
                }
                Dev::Amps { a, b, f, j, .. } => *j = f.deps.iter().map(|d| (s(*a, *d), s(*b, *d))).collect(),
            }
        }
        if !held.is_empty() {
            let drop = |r: usize, slot: &mut usize| if held.contains(&r) { *slot = none };
            for d in &mut self.devs {
                match d {
                    Dev::Res { a, b, j, .. } | Dev::Cap { a, b, j, .. } | Dev::Diode { a, b, j, .. } => (0..4).for_each(|i| drop([*a, *a, *b, *b][i], &mut j[i])),
                    Dev::Pot { a, w, b, j, .. } => (0..8).for_each(|i| drop([*a, *a, *w, *w, *w, *w, *b, *b][i], &mut j[i])),
                    Dev::Bjt { c, b, e, j, .. } => (0..9).for_each(|i| drop([*c, *b, *e][i / 3], &mut j[i])),
                    Dev::Opamp { o, x, j, .. } => (0..5).for_each(|i| drop([*x, *x, *x, *o, *o][i], &mut j[i])),
                    Dev::Amps { a, b, j, .. } => j.iter_mut().for_each(|j| {
                        drop(*a, &mut j.0);
                        drop(*b, &mut j.1);
                    }),
                    Dev::Volts { .. } => {}
                }
            }
        }
    }

    /// The resting point: let time run with ever longer steps, inputs at zero and knobs at their defaults. Then plan the solver.
    fn settle(&mut self) -> Result<(), String> {
        let (inputs, knobs) = (vec![0.0; self.inputs.len()], self.defaults.clone());
        self.euler = true;
        self.h = 1e-9;
        while self.h < 1e4 {
            self.advance(&inputs, &knobs);
            if !self.ok {
                return Err("the circuit has no stable resting point".into());
            }
            self.commit();
            self.h *= 2.0;
        }
        self.start = self.s.clone();
        self.start.ic.fill(0.0);
        self.euler = false;
        self.h = 1.0 / 192e3;
        self.reset();
        self.advance(&inputs, &knobs);
        let n = self.unknown.len();
        let mut pattern = vec![false; n * n + 1];
        let mut mark = |j: &[usize]| j.iter().for_each(|j| pattern[*j] = true);
        for d in &self.devs {
            match d {
                Dev::Res { j, .. } | Dev::Cap { j, .. } | Dev::Diode { j, .. } => mark(j),
                Dev::Pot { j, .. } => mark(j),
                Dev::Bjt { j, .. } => mark(j),
                Dev::Opamp { j, .. } => mark(j),
                Dev::Volts { jn, j, .. } => {
                    mark(&[*jn]);
                    mark(j);
                }
                Dev::Amps { j, .. } => j.iter().for_each(|j| mark(&[j.0, j.1])),
            }
        }
        let lu = Sparse::plan(n, &self.jac[..n * n], &pattern[..n * n]).map_err(|r| format!("node '{}' is not connected to anything that sets its voltage", self.names[self.unknown[r]]))?;
        self.base = vec![0.0; lu.used + 1];
        self.jac = vec![0.0; lu.used + 1];
        self.lu = Some(lu);
        self.slots();
        self.reset();
        (self.failed, self.passes) = (0, 0);
        Ok(())
    }

    /// Find the trial state one step after the committed one.
    fn advance(&mut self, inputs: &[f64], knobs: &[f64]) {
        if self.fresh {
            for ((t, s), o) in self.t.v.iter_mut().zip(&self.s.v).zip(&self.old_v) {
                *t = if self.euler { *s } else { 2.0 * s - o }; // carry on in the same direction
            }
            self.fresh = false;
        }
        let v = &mut self.t.v;
        (v[0], v[1], v[2]) = (0.0, RAIL, -RAIL);
        for (n, x) in self.inputs.iter().zip(inputs) {
            v[*n] = *x;
        }
        for (n, f) in &self.fixed {
            v[*n] = f.eval(v, knobs).0;
        }
        self.linear(knobs);
        for d in &self.devs {
            match d {
                // never start far up the exponential: coming down again takes one V_T per pass
                Dev::Bjt { c, b, e, sign, lim, m, .. } => {
                    self.lim[*lim] = (sign * (self.t.v[*b] - self.t.v[*e])).min(knee(VT, m.is));
                    self.lim[lim + 1] = (sign * (self.t.v[*b] - self.t.v[*c])).min(knee(VT, m.is));
                }
                Dev::Diode { a, b, lim, is, nvt, .. } => self.lim[*lim] = (self.t.v[*a] - self.t.v[*b]).min(knee(*nvt, *is)),
                _ => {}
            }
        }
        self.ok = false;
        self.moved.fill(0.0);
        self.room.copy_from_slice(&self.reach);
        for _ in 0..MOST_PASSES {
            self.passes += 1;
            let limited = self.curved(knobs);
            let n = self.unknown.len();
            // self.f holds what is left over in each balance
            self.f[..n].iter_mut().for_each(|f| *f = -*f);
            let solved = match &mut self.lu {
                Some(lu) => {
                    let keep = &mut self.full[..n];
                    keep.copy_from_slice(&self.f[..n]);
                    lu.solve(&self.jac, &mut self.f[..n], &mut self.dx) || {
                        // a pivot vanished: do this one the slow way
                        self.f[..n].copy_from_slice(&self.full[..n]);
                        for r in 0..n {
                            for c in 0..n {
                                let s = lu.at(r, c);
                                self.full[r * n + c] = if s < lu.used { self.jac[s] } else { 0.0 };
                            }
                        }
                        dense(n, &mut self.full, &mut self.f[..n], &mut self.dx)
                    }
                }
                None => {
                    self.full.copy_from_slice(&self.jac[..n * n]);
                    dense(n, &mut self.full, &mut self.f[..n], &mut self.dx)
                }
            };
            if !solved {
                break;
            }
            let big = self.dx.iter().fold(0.0f64, |m, d| m.max(d.abs()));
            // A node between switched-off transistors hangs on almost nothing and would be sent billions of volts away: hold
            // such nodes back one by one (never the whole step, or the others freeze). A node that keeps jumping back and
            // forth over the bend of a curve gets half the room each time it turns round.
            for (i, n) in self.unknown.iter().enumerate() {
                let (d, before, room) = (self.dx[i], self.moved[i], &mut self.room[i]);
                if d * before < 0.0 && d.abs() > 0.5 * before.abs() {
                    *room = 0.5 * before.abs();
                } else {
                    *room = (2.0 * *room).min(self.reach[i]);
                }
                self.moved[i] = d.clamp(-*room, *room);
                self.t.v[*n] += self.moved[i];
            }
            if big < TOL && !limited {
                self.ok = true;
                break;
            }
        }
        if !self.ok && !self.t.v.iter().all(|v| v.is_finite()) {
            self.t.v.copy_from_slice(&self.s.v);
        }
        for d in &self.devs {
            let (i, c, now, was) = match d {
                Dev::Cap { a, b, c, i, .. } => (*i, *c, self.t.v[*a] - self.t.v[*b], self.s.v[*a] - self.s.v[*b]),
                _ => continue,
            };
            self.t.ic[i] = if self.euler { c / self.h * (now - was) } else { 2.0 * c / self.h * (now - was) - self.s.ic[i] };
        }
    }

    /// One sample. A jump too big to solve in one go is cut into slices of time, with inputs and knobs sliding across, as SPICE
    /// does; those slices use backward Euler, which cannot ring.
    fn sample(&mut self, inputs: &[f64], knobs: &[f64]) {
        self.advance(inputs, knobs);
        if self.ok {
            return;
        }
        let whole = self.h;
        self.hold.v.copy_from_slice(&self.s.v);
        self.hold.ic.copy_from_slice(&self.s.ic);
        self.euler = true;
        let (mut done, mut slice) = (0.0, 0.25);
        let (mut x, mut k) = (std::mem::take(&mut self.x_mid), std::mem::take(&mut self.k_mid));
        for _ in 0..MOST_SLICES {
            let to = f64::min(done + slice, 1.0);
            let mix = |mid: &mut [f64], a: &[f64], b: &[f64]| mid.iter_mut().zip(a.iter().zip(b)).for_each(|(m, (a, b))| *m = a + (b - a) * to);
            mix(&mut x, &self.x_was, inputs);
            mix(&mut k, &self.k_was, knobs);
            self.h = whole * (to - done);
            self.fresh = true;
            self.advance(&x, &k);
            if self.ok {
                done = to;
                if done == 1.0 {
                    break;
                }
                self.s.v.copy_from_slice(&self.t.v);
                self.s.ic.copy_from_slice(&self.t.ic);
                slice *= 2.0;
            } else {
                slice *= 0.25;
                if slice < 1e-9 {
                    break;
                }
            }
        }
        self.ok = done == 1.0;
        if !self.ok {
            // give up on this one: stay at the last slice that worked rather than at a half-finished guess
            std::mem::swap(&mut self.t, &mut self.s);
        }
        (self.x_mid, self.k_mid) = (x, k);
        self.s.v.copy_from_slice(&self.hold.v);
        self.s.ic.copy_from_slice(&self.hold.ic);
        self.h = whole;
        self.euler = false;
        self.cut += 1;
    }

    /// Everything that stays put while Newton iterates: slopes into `base`, constant currents into `f0`.
    fn linear(&mut self, knobs: &[f64]) {
        let (row, s, h) = (&self.row, &self.s, self.h);
        self.base.fill(0.0);
        self.f0.fill(0.0);
        let last = self.f0.len() - 1;
        let r = |n: usize| row[n].min(last);
        let base = &mut self.base;
        let mut stamp = |j: &[usize], g: f64| {
            base[j[0]] += g;
            base[j[1]] -= g;
            base[j[2]] -= g;
            base[j[3]] += g;
        };
        for d in &mut self.devs {
            match d {
                Dev::Res { g, j, .. } => stamp(j, *g),
                Dev::Pot { r, end, audio, knob, j, .. } => {
                    let x = knobs[*knob].clamp(0.0, 1.0);
                    let x = if *audio { (81f64.powf(x) - 1.0) / 80.0 } else { x }; // 10 % at half way
                    stamp(&j[..4], 1.0 / (*end + *r * (1.0 - x)));
                    stamp(&j[4..], 1.0 / (*end + *r * x));
                }
                Dev::Cap { a, b, c, i, j } => {
                    let g = if self.euler { *c / h } else { 2.0 * *c / h };
                    stamp(j, g);
                    let hist = g * (s.v[*a] - s.v[*b]) + if self.euler { 0.0 } else { s.ic[*i] };
                    self.f0[r(*a)] -= hist;
                    self.f0[r(*b)] += hist;
                }
                Dev::Bjt { m, j, .. } => {
                    stamp(&[j[4], j[5], j[7], j[8]], m.cje / h);
                    stamp(&[j[4], j[3], j[1], j[0]], m.cjc / h);
                }
                Dev::Diode { j, .. } => stamp(j, C_DIODE / h),
                Dev::Opamp { x, k, j, .. } => {
                    let g = k.cc / h;
                    stamp(&[j[2], last_slot(&self.lu, last), last_slot(&self.lu, last), last_slot(&self.lu, last)], g + k.gm / k.a0);
                    self.f0[r(*x)] -= g * s.v[*x];
                    stamp(&[j[4], j[3], last_slot(&self.lu, last), last_slot(&self.lu, last)], 1.0 / 50.0);
                }
                _ => {}
            }
        }
        let v = &self.t.v;
        let work_out = |f: &Expr| {
            let (y, g) = f.eval(v, knobs);
            (y - f.deps.iter().zip(&g).map(|(d, g)| v[*d] * g).sum::<f64>(), g)
        };
        for d in &mut self.devs {
            match d {
                Dev::Volts { f, line, jn, j, .. } => {
                    self.base[*jn] = 1.0;
                    if let Some(l) = line {
                        *l = work_out(f);
                        j.iter().zip(&l.1).for_each(|(j, g)| self.base[*j] -= g);
                    }
                }
                Dev::Amps { f, line: Some(l), j, .. } => {
                    *l = work_out(f);
                    for (j, g) in j.iter().zip(&l.1) {
                        self.base[j.0] += g;
                        self.base[j.1] -= g;
                    }
                }
                _ => {}
            }
        }
    }

    /// Fill `jac` and `f` (the sum of currents leaving each node) at the trial voltages. True if a junction was held back.
    fn curved(&mut self, knobs: &[f64]) -> bool {
        let (v, row) = (&self.t.v, &self.row);
        let last = self.f0.len() - 1;
        let r = |n: usize| row[n].min(last);
        self.jac.copy_from_slice(&self.base);
        self.f.copy_from_slice(&self.f0);
        let (f, jac, h, euler) = (&mut self.f, &mut self.jac, self.h, self.euler);
        let mut limited = false;
        let was = &self.s.v;
        let change = |a: usize, b: usize| (v[a] - v[b]) - (was[a] - was[b]);
        for d in &self.devs {
            match d {
                Dev::Res { a, b, g, .. } => flow(f, r(*a), r(*b), g * (v[*a] - v[*b])),
                Dev::Pot { a, w, b, j, .. } => {
                    // slopes are in `base` already; read the conductances back from the knob
                    let _ = j;
                    let (g1, g2) = pot(d, knobs);
                    flow(f, r(*a), r(*w), g1 * (v[*a] - v[*w]));
                    flow(f, r(*w), r(*b), g2 * (v[*w] - v[*b]));
                }
                Dev::Cap { a, b, c, .. } => flow(f, r(*a), r(*b), if euler { c / h } else { 2.0 * c / h } * (v[*a] - v[*b])),
                Dev::Bjt { c, b, e, m, sign, lim, j } => {
                    let l = &mut self.lim[*lim..lim + 2];
                    let (ube, ubc) = (sign * (v[*b] - v[*e]), sign * (v[*b] - v[*c]));
                    limited |= limit(&mut l[0], ube, VT, m.is) | limit(&mut l[1], ubc, VT, m.is);
                    let (vbe, vbc) = (l[0], l[1]);
                    let (ic, ib, g) = m.currents(vbe, vbc);
                    let [gce, gcc, gbe, gbc] = g; // slopes of ic and ib against vbe and vbc
                    let ic = ic + gce * (ube - vbe) + gcc * (ubc - vbc);
                    let ib = ib + gbe * (ube - vbe) + gbc * (ubc - vbc);
                    f[r(*c)] += sign * ic;
                    f[r(*b)] += sign * ib;
                    f[r(*e)] -= sign * (ic + ib);
                    flow(f, r(*b), r(*e), m.cje / h * change(*b, *e));
                    flow(f, r(*b), r(*c), m.cjc / h * change(*b, *c));
                    let (dc, db) = ([-gcc, gce + gcc, -gce], [-gbc, gbe + gbc, -gbe]);
                    for i in 0..3 {
                        jac[j[i]] += dc[i];
                        jac[j[3 + i]] += db[i];
                        jac[j[6 + i]] -= dc[i] + db[i];
                    }
                }
                Dev::Diode { a, b, is, nvt, lim, j } => {
                    let u = v[*a] - v[*b];
                    let l = &mut self.lim[*lim];
                    limited |= limit(l, u, *nvt, *is);
                    let e = (*l / nvt).exp();
                    let g = is * e / nvt + GMIN;
                    flow(f, r(*a), r(*b), is * (e - 1.0) + GMIN * *l + g * (u - *l) + C_DIODE / h * change(*a, *b));
                    jac[j[0]] += g;
                    jac[j[1]] -= g;
                    jac[j[2]] -= g;
                    jac[j[3]] += g;
                }
                Dev::Opamp { p, m, o, x, k, j, .. } => {
                    let t = (k.gm * (v[*p] - v[*m]) / k.imax).tanh();
                    let g = k.gm * (1.0 - t * t);
                    let over = (v[*x] - 10.5).max(0.0) + (v[*x] + 10.5).min(0.0);
                    f[r(*x)] += (k.cc / h + k.gm / k.a0) * v[*x] - k.imax * t + 1e-2 * over;
                    jac[j[0]] -= g;
                    jac[j[1]] += g;
                    jac[j[2]] += if over != 0.0 { 1e-2 } else { 0.0 };
                    f[r(*o)] += (v[*o] - v[*x]) / 50.0;
                }
                Dev::Amps { a, b, f: e, line: Some(l), .. } => flow(f, r(*a), r(*b), straight(e, l, v)),
                Dev::Amps { a, b, f: e, j, .. } => {
                    let (i, g) = e.eval(v, knobs);
                    flow(f, r(*a), r(*b), i);
                    for (j, g) in j.iter().zip(g) {
                        jac[j.0] += g;
                        jac[j.1] -= g;
                    }
                }
                Dev::Volts { .. } => {}
            }
        }
        for d in &self.devs {
            if let Dev::Volts { node, f: e, line, j, .. } = d {
                if let Some(l) = line {
                    f[r(*node)] = v[*node] - straight(e, l, v);
                    continue;
                }
                let (u, g) = e.eval(v, knobs);
                f[r(*node)] = v[*node] - u;
                for (j, g) in j.iter().zip(g) {
                    jac[*j] -= g;
                }
            }
        }
        limited
    }

    pub fn nodes(&self) -> &[String] {
        &self.names
    }
    /// Steady current through each part at the given node voltages, in amps: from the first node to the second, or into the
    /// collector. None for capacitors and voltage sources.
    pub fn currents(&self, v: &[f64], knobs: &[f64]) -> Vec<(&str, Option<f64>)> {
        let i = |d: &Dev| match d {
            Dev::Res { a, b, g, .. } => Some(g * (v[*a] - v[*b])),
            Dev::Pot { a, w, .. } => Some(pot(d, knobs).0 * (v[*a] - v[*w])),
            Dev::Bjt { c, b, e, m, sign, .. } => Some(m.currents(sign * (v[*b] - v[*e]), sign * (v[*b] - v[*c])).0),
            Dev::Diode { a, b, is, nvt, .. } => Some(is * (((v[*a] - v[*b]) / nvt).exp() - 1.0)),
            Dev::Opamp { o, x, .. } => Some((v[*x] - v[*o]) / 50.0),
            Dev::Amps { f, .. } => Some(f.eval(v, knobs).0),
            Dev::Cap { .. } | Dev::Volts { .. } => None,
        };
        self.refs.iter().map(String::as_str).zip(self.devs.iter().map(i)).collect()
    }
    /// The part behind each entry of `currents`. Sources with a known voltage are not in it.
    pub fn part_refs(&self) -> &[String] {
        &self.refs
    }
    pub fn size(&self) -> (usize, usize) {
        (self.unknown.len(), self.lu.as_ref().map_or(0, |l| l.cost()))
    }
}

fn last_slot(lu: &Option<Sparse>, n: usize) -> usize {
    lu.as_ref().map_or(n * n, |l| l.used)
}

fn straight(f: &Expr, l: &Line, v: &[f64]) -> f64 {
    l.0 + f.deps.iter().zip(&l.1).map(|(d, g)| v[*d] * g).sum::<f64>()
}

fn flow(f: &mut [f64], a: usize, b: usize, i: f64) {
    f[a] += i;
    f[b] -= i;
}

fn pot(d: &Dev, knobs: &[f64]) -> (f64, f64) {
    let Dev::Pot { r, end, audio, knob, .. } = d else { return (0.0, 0.0) };
    let x = knobs[*knob].clamp(0.0, 1.0);
    let x = if *audio { (81f64.powf(x) - 1.0) / 80.0 } else { x };
    (1.0 / (end + r * (1.0 - x)), 1.0 / (end + r * x))
}

/// Where a junction's current starts to run away.
fn knee(vt: f64, is: f64) -> f64 {
    vt * (vt / (std::f64::consts::SQRT_2 * is)).ln()
}

/// SPICE's pnjlim: a junction's current is exponential, so its voltage may only rise by a little per pass. Returns true if held.
fn limit(last: &mut f64, new: f64, vt: f64, is: f64) -> bool {
    let crit = knee(vt, is);
    let mut v = new;
    if new > crit && (new - *last).abs() > 2.0 * vt {
        v = if *last > 0.0 {
            let arg = 1.0 + (new - *last) / vt;
            if arg > 0.0 { *last + vt * arg.ln() } else { crit }
        } else {
            vt * (new / vt).max(1.0).ln()
        };
    }
    *last = v;
    (v - new).abs() > 1e-9
}

impl Bjt {
    /// Gummel-Poon: collector and base current, and their slopes [dic/dvbe, dic/dvbc, dib/dvbe, dib/dvbc].
    fn currents(&self, vbe: f64, vbc: f64) -> (f64, f64, [f64; 4]) {
        let ef = (vbe / VT).exp();
        let er = if vbc == 0.0 { 1.0 } else { (vbc / VT).exp() }; // diode-connected: base tied to collector
        let (fi, fg) = (self.is * (ef - 1.0) + GMIN * vbe, self.is * ef / VT + GMIN);
        let (ri, rg) = (self.is * (er - 1.0) + GMIN * vbc, self.is * er / VT + GMIN);
        let el = (vbe / (self.ne * VT)).exp();
        let (li, lg) = (self.ise * (el - 1.0), self.ise * el / (self.ne * VT));
        let q1 = 1.0 / (1.0 - vbc / self.vaf);
        let q2 = fi / self.ikf;
        let root = (1.0 + 4.0 * q2).max(1e-12).sqrt();
        let qb = q1 * (1.0 + root) / 2.0;
        let (qb_be, qb_bc) = (q1 * fg / (self.ikf * root), q1 * qb / self.vaf);
        let it = (fi - ri) / qb;
        let ic = it - ri / self.br;
        let ib = fi / self.bf + li + ri / self.br;
        (ic, ib, [(fg - it * qb_be) / qb, (-rg - it * qb_bc) / qb - rg / self.br, fg / self.bf + lg, rg / self.br])
    }
}

impl Block for Circuit {
    fn prepare(&mut self, sample_rate: f64) {
        self.h = 1.0 / sample_rate;
        (self.failed, self.passes, self.cut) = (0, 0, 0);
        self.reset();
    }
    fn reset(&mut self) {
        self.s.v.copy_from_slice(&self.start.v);
        self.s.ic.copy_from_slice(&self.start.ic);
        self.t.v.copy_from_slice(&self.start.v);
        self.t.ic.copy_from_slice(&self.start.ic);
        self.old_v.copy_from_slice(&self.start.v);
        self.x_was.fill(0.0);
        self.k_was.copy_from_slice(&self.defaults);
        self.fresh = true;
        self.ok = true;
    }
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]) {
        self.x_now.copy_from_slice(inputs);
        self.k_now.copy_from_slice(knobs);
        self.sample(inputs, knobs);
        for (o, n) in outputs.iter_mut().zip(&self.outputs) {
            *o = self.t.v[*n];
        }
    }
    fn commit(&mut self) {
        self.old_v.copy_from_slice(&self.s.v);
        self.s.v.copy_from_slice(&self.t.v);
        self.s.ic.copy_from_slice(&self.t.ic);
        self.failed += !self.ok as u64;
        self.x_was.copy_from_slice(&self.x_now);
        self.k_was.copy_from_slice(&self.k_now);
        self.fresh = true;
    }
    fn failures(&self) -> u64 {
        self.failed
    }
    fn taps(&self) -> &[f64] {
        &self.s.v
    }
    fn cap_currents(&self) -> &[f64] {
        &self.s.ic
    }
    fn take_state(&mut self, v: &[f64], ic: &[f64]) -> bool {
        if v.len() != self.s.v.len() || ic.len() != self.s.ic.len() {
            return false;
        }
        self.s.v.copy_from_slice(v);
        self.old_v.copy_from_slice(v);
        self.s.ic.copy_from_slice(ic);
        self.fresh = true;
        true
    }
}
