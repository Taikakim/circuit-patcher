//! Writes the Rust code of a circuit's sample step: `Bank::pass` with everything that follows from the wiring worked out beforehand.
//! No lists to walk, no formulas to interpret, nothing for entries that are zero. Part values, knobs and tolerances stay data, so a
//! frozen circuit can still be turned and re-valued; only its wiring is fixed.
//!
//! `cargo run --release --example freeze` writes `frozen/<kind>.rs`. A bank writes the same text for itself when it is built and uses the
//! frozen code whose fingerprint fits, so code of another wiring is never run: the general solver takes over.
use super::*;
use std::fmt::Write;

/// A number known now, or the name of one that the code works out.
#[derive(Clone, PartialEq)]
enum X {
    C(f64),
    N(String),
}
use X::*;

/// A number the code needs, mostly a conductance: the sum of links and stray capacitances (farads per step) that lie side by side.
pub(super) enum Side {
    Link(usize),
    Stray(f64),
    /// a number that belongs to the voice, see `Circuit::values`
    Value(usize),
}

struct Text {
    out: String,
    n: usize,
    /// what was worked out already in this pass, by its text: a tube's current stands in several of its formulas
    known: std::collections::HashMap<String, String>,
}
impl Text {
    fn show(&self, x: &X) -> String {
        match x {
            C(c) => format!("L::all({c:?})"),
            N(n) => n.clone(),
        }
    }
    fn line(&mut self, s: std::fmt::Arguments) {
        self.out.write_fmt(s).unwrap();
        self.out.push('\n');
    }
    fn def(&mut self, s: String) -> X {
        let from_memory = ["g(", "inputs[", "open[", "amp."].iter().any(|m| s.contains(m)); // may have changed since
        if let (false, Some(name)) = (from_memory, self.known.get(&s)) {
            return N(name.clone());
        }
        self.n += 1;
        let name = format!("x{}", self.n);
        self.line(format_args!("let {name} = {s};"));
        if !from_memory {
            self.known.insert(s, name.clone());
        }
        N(name)
    }
    fn get(&mut self, list: &str, i: usize) -> X {
        self.def(format!("g({list}, {i})"))
    }
    fn put(&mut self, list: &str, i: usize, x: &X) {
        let x = self.show(x);
        self.line(format_args!("p({list}, {i}, {x});"));
    }
    /// A list from its first entry on, four at a time: the helpers read it that way, and reading back what was written in smaller pieces
    /// makes the processor wait.
    fn pack(&mut self, list: &str, x: &[X]) {
        for (n, four) in x.chunks(4).enumerate() {
            let all: Vec<String> = (0..4).map(|i| four.get(i).map_or("L::all(0.0)".into(), |x| self.show(x))).collect();
            self.line(format_args!("L::pack({list}.at({}), [{}], {});", 4 * n, all.join(", "), four.len()));
        }
    }
    fn call(&mut self, f: &str, x: &X, fold: fn(f64) -> f64) -> X {
        match x {
            C(c) => C(fold(*c)),
            N(n) => self.def(format!("{n}.{f}()")),
        }
    }
    fn two(&mut self, a: &X, op: &str, b: &X) -> X {
        self.def(format!("{} {op} {}", self.show(a), self.show(b)))
    }
    fn neg(&mut self, x: &X) -> X {
        match x {
            C(c) => C(-c),
            N(n) => self.def(format!("-{n}")),
        }
    }
    fn add(&mut self, a: &X, b: &X) -> X {
        match (a, b) {
            (C(a), C(b)) => C(a + b),
            (C(0.0), x) | (x, C(0.0)) => x.clone(),
            _ => self.two(a, "+", b),
        }
    }
    fn sub(&mut self, a: &X, b: &X) -> X {
        match (a, b) {
            (C(a), C(b)) => C(a - b),
            (x, C(0.0)) => x.clone(),
            (C(0.0), x) => self.neg(x),
            _ => self.two(a, "-", b),
        }
    }
    fn mul(&mut self, a: &X, b: &X) -> X {
        match (a, b) {
            (C(a), C(b)) => C(a * b),
            (C(0.0), _) | (_, C(0.0)) => C(0.0),
            (C(1.0), x) | (x, C(1.0)) => x.clone(),
            (C(-1.0), x) | (x, C(-1.0)) => self.neg(x),
            _ => self.two(a, "*", b),
        }
    }
    fn div(&mut self, a: &X, b: &X) -> X {
        match (a, b) {
            (C(a), C(b)) => C(a / b),
            (C(0.0), _) => C(0.0),
            (_, C(c)) => self.mul(a, &C(1.0 / c)),
            _ => self.two(a, "/", b),
        }
    }
    /// a + b c
    fn more(&mut self, a: &X, b: &X, c: &X) -> X {
        if matches!((a, b, c), (N(_), N(_), N(_))) || matches!((a, b, c), (N(_), C(k), N(_)) | (N(_), N(_), C(k)) if k.abs() != 1.0 && *k != 0.0) {
            return self.def(format!("{}.more({}, {})", self.show(a), self.show(b), self.show(c)));
        }
        let m = self.mul(b, c);
        self.add(a, &m)
    }
    /// a - b c
    fn less(&mut self, a: &X, b: &X, c: &X) -> X {
        if matches!((a, b, c), (N(_), N(_), N(_))) {
            return self.def(format!("{}.less({}, {})", self.show(a), self.show(b), self.show(c)));
        }
        let m = self.mul(b, c);
        self.sub(a, &m)
    }

    /// A formula and its slopes with respect to those of its nodes that are not `given`.
    fn formula(&mut self, f: &Expr, given: &[bool], node: &mut dyn FnMut(&mut Text, usize) -> X) -> (X, Vec<X>) {
        use expr::{Fun, Op};
        let n = f.deps.len();
        let mut st: Vec<(X, Vec<X>)> = vec![];
        for op in f.code() {
            match *op {
                Op::Num(x) => st.push((C(x), vec![C(0.0); n])),
                Op::Knob(k) => st.push((N(format!("k{k}")), vec![C(0.0); n])),
                Op::Dep(d) => {
                    let mut s = vec![C(0.0); n];
                    if !given[d] {
                        s[d] = C(1.0);
                    }
                    let v = node(self, f.deps[d]);
                    st.push((v, s));
                }
                Op::Neg => {
                    let (y, s) = st.pop().unwrap();
                    let y = self.neg(&y);
                    let s = s.iter().map(|s| self.neg(s)).collect();
                    st.push((y, s));
                }
                Op::Fun(g) => {
                    let (a, s) = st.pop().unwrap();
                    let bent = s.iter().any(|s| *s != C(0.0));
                    let (y, k) = match g {
                        Fun::Tanh => { let y = self.call("tanh", &a, f64::tanh); let k = if bent { self.less(&C(1.0), &y, &y) } else { C(0.0) }; (y, k) }
                        Fun::Exp => { let a = self.call("cap", &a, |x| x.min(200.0)); let y = self.call("exp", &a, f64::exp); (y.clone(), y) }
                        Fun::Exp2 => {
                            let a = self.call("cap", &a, |x| x.min(200.0));
                            let a = self.mul(&a, &C(std::f64::consts::LN_2));
                            let y = self.call("exp", &a, f64::exp);
                            let k = if bent { self.mul(&y, &C(std::f64::consts::LN_2)) } else { C(0.0) };
                            (y, k)
                        }
                        Fun::Ln => (self.call("ln", &a, |x| x.max(1e-300).ln()), self.div(&C(1.0), &a)),
                        Fun::Omega => {
                            let y = self.call("omega", &a, expr::omega);
                            let k = if bent { let below = self.add(&y, &C(1.0)); self.div(&y, &below) } else { C(0.0) };
                            (y, k)
                        }
                        Fun::Sinh => {
                            let a = self.call("within200", &a, |x| x.clamp(-200.0, 200.0));
                            let e = self.call("exp", &a, f64::exp);
                            let i = self.div(&C(1.0), &e);
                            let (d, s) = (self.sub(&e, &i), self.add(&e, &i));
                            (self.mul(&d, &C(0.5)), self.mul(&s, &C(0.5)))
                        }
                        Fun::Sqrt => {
                            let y = self.call("root", &a, |x| x.max(0.0).sqrt());
                            let least = self.call("tiny", &y, |y| y.max(1e-30));
                            let k = self.div(&C(0.5), &least);
                            (y, k)
                        }
                        Fun::Abs => (self.call("abs", &a, f64::abs), self.call("signum", &a, f64::signum)),
                    };
                    let s = s.iter().map(|s| self.mul(s, &k)).collect();
                    st.push((y, s));
                }
                _ => {
                    let ((b, sb), (a, sa)) = (st.pop().unwrap(), st.pop().unwrap());
                    let bent = |s: &[X]| s.iter().any(|s| *s != C(0.0));
                    let (y, ka, kb) = match *op {
                        Op::Add => (self.add(&a, &b), C(1.0), C(1.0)),
                        Op::Sub => (self.sub(&a, &b), C(1.0), C(-1.0)),
                        Op::Mul => (self.mul(&a, &b), b.clone(), a.clone()),
                        Op::Div => {
                            let y = self.div(&a, &b);
                            let ka = if bent(&sa) { self.div(&C(1.0), &b) } else { C(0.0) };
                            let kb = if bent(&sb) { let q = self.div(&y, &b); self.neg(&q) } else { C(0.0) };
                            (y, ka, kb)
                        }
                        Op::Min | Op::Max => {
                            let (f, fold): (&str, fn(f64, f64) -> f64) = if matches!(*op, Op::Min) { ("least", f64::min) } else { ("most", f64::max) };
                            if let (C(a), C(b)) = (&a, &b) {
                                (C(fold(*a, *b)), C(0.0), C(0.0))
                            } else {
                                let y = self.def(format!("{f}({}, {})", self.show(&a), self.show(&b)));
                                let s = if bent(&sa) || bent(&sb) { self.def(format!("not_above({}, {})", self.show(if f == "least" { &a } else { &b }), self.show(if f == "least" { &b } else { &a }))) } else { C(0.0) };
                                let not = self.sub(&C(1.0), &s);
                                (y, s, not)
                            }
                        }
                        // the slope needs the power below: one of the two is enough, and both are the dearest thing in a tube
                        _ if matches!(b, C(p) if p > 1.0) && bent(&sa) => {
                            let e = self.sub(&b, &C(1.0));
                            let below = if matches!(e, C(1.0)) { self.mul(&a, &C(1.0)) } else { self.def(format!("{}.pow({})", self.show(&a), self.show(&e))) };
                            (self.mul(&below, &a), self.mul(&b, &below), C(0.0))
                        }
                        _ => {
                            let y = self.def(format!("{}.pow({})", self.show(&a), self.show(&b)));
                            let ka = if bent(&sa) { let e = self.sub(&b, &C(1.0)); let p = self.def(format!("{}.pow({})", self.show(&a), self.show(&e))); self.mul(&b, &p) } else { C(0.0) };
                            let kb = if bent(&sb) { let l = self.def(format!("{}.ln_or_0()", self.show(&a))); self.mul(&y, &l) } else { C(0.0) };
                            (y, ka, kb)
                        }
                    };
                    let s = sa.iter().zip(&sb).map(|(sa, sb)| { let l = self.mul(sa, &ka); self.more(&l, sb, &kb) }).collect();
                    st.push((y, s));
                }
            }
        }
        st.pop().unwrap()
    }
}

impl<const W: usize> Bank<W> {
    /// The code, and what goes into the list `k` it reads.
    pub(super) fn freeze(&self) -> (String, Vec<Vec<Side>>) {
        let c = &self.lane[0];
        let (lu, none) = (&self.lu, c.unknown.len());
        let held: Vec<usize> = c.devs.iter().filter_map(|d| if let Dev::Volts { node, .. } = d { Some(*node) } else { None }).collect();
        let to = |n: usize| if held.contains(&n) { none } else { c.row[n].min(none) };
        let mut t = Text { out: String::new(), n: 0, known: Default::default() };
        let mut sides: Vec<Vec<Side>> = vec![];
        (0..c.defaults.len()).for_each(|k| t.line(format_args!("let k{k} = g(knobs, {k});")));

        // voltages that are given: the same in every pass
        let mut fix: Vec<Option<X>> = vec![None; c.names.len()];
        for (n, x) in [C(0.0), C(RAIL), C(-RAIL)].into_iter().enumerate() {
            t.put("v", n, &x);
            fix[n] = Some(x);
        }
        for (i, n) in c.inputs.iter().enumerate() {
            let x = t.def(format!("L::each(|l| inputs[l * {} + {i}])", c.inputs.len()));
            t.put("v", *n, &x);
            fix[*n] = Some(x);
        }
        for (i, (n, _)) in c.values.iter().enumerate() {
            sides.push(vec![Side::Value(i)]);
            let x = t.get("k", sides.len() - 1);
            t.put("v", *n, &x);
            fix[*n] = Some(x);
        }
        for (n, f) in &c.fixed {
            let (y, _) = t.formula(f, &vec![true; f.deps.len()], &mut |_, d| fix[d].clone().unwrap());
            t.put("v", *n, &y);
            fix[*n] = Some(y);
        }

        // the last sample's voltages, read once
        let mut was: Vec<Option<X>> = vec![None; c.names.len()];
        let mut before = |t: &mut Text, n: usize| if n == 0 { C(0.0) } else { was[n].get_or_insert_with(|| t.get("was", n)).clone() };
        // carry on in the same direction
        let mut start: Vec<Option<X>> = fix.clone();
        for (_, n, _) in &self.core {
            let (s, o) = (before(&mut t, *n), t.get("old", *n));
            let x = t.def(format!("{}.twice_less({})", t.show(&s), t.show(&o)));
            t.put("v", *n, &x);
            start[*n] = Some(x);
        }

        // what stays put during the sample
        let mut f0 = vec![C(0.0); none + 1];
        let mut pairs: Vec<((usize, usize), usize, X)> = vec![]; // nodes, place in `k`, remembered currents
        let mut find = |sides: &mut Vec<Vec<Side>>, a: usize, b: usize, s: Side| {
            let key = (a.min(b), a.max(b));
            let at = pairs.iter().position(|p| p.0 == key).unwrap_or_else(|| { sides.push(vec![]); pairs.push((key, sides.len() - 1, C(0.0))); pairs.len() - 1 });
            sides[pairs[at].1].push(s);
            at
        };
        let mut memory = vec![];
        for (i, (link, _, _)) in self.caps.iter().enumerate() {
            let k = &self.links[*link];
            if k.a != k.b {
                memory.push((find(&mut sides, k.a, k.b, Side::Link(*link)), i, k.a > k.b));
            }
        }
        for s in self.stray.iter().filter(|s| s.a != s.b && (to(s.a) != none || to(s.b) != none)) {
            find(&mut sides, s.a, s.b, Side::Stray(s.c));
        }
        let mut ics = vec![C(0.0); self.caps.len()];
        for (p, i, turned) in memory {
            ics[i] = t.get("ic", i);
            pairs[p].2 = if turned { t.sub(&pairs[p].2.clone(), &ics[i]) } else { t.add(&pairs[p].2.clone(), &ics[i]) };
        }
        for ((a, b), k, ic) in &pairs {
            let (va, vb) = (before(&mut t, *a), before(&mut t, *b));
            let (d, k) = (t.sub(&va, &vb), t.get("k", *k));
            let i = t.more(ic, &k, &d);
            into(&mut t, &mut f0, to(*a), &i, false);
            into(&mut t, &mut f0, to(*b), &i, true);
        }
        for (n, (_, rows)) in self.chips.iter().enumerate() {
            for (i, r) in rows.iter().enumerate().filter(|(_, r)| **r != none) {
                let src = t.get("chip", 16 * n + i);
                into(&mut t, &mut f0, *r, &src, false);
            }
        }
        // the parts' noise: into every node with a balance of currents, not the inner nodes of op-amps
        for r in (0..none).filter(|r| self.to(self.lane[0].unknown[*r]) != none && !self.opamps.iter().any(|o| o.row == *r)) {
            let i = t.get("extra", r);
            into(&mut t, &mut f0, r, &i, false);
        }
        let mut edges: Vec<((usize, usize), Vec<Side>)> = vec![];
        let all = self.edge.iter().map(|(l, r, n)| (*r, *n, Side::Link(*l))).chain(self.edge_stray.iter().map(|(c, r, n)| (*r, *n, Side::Stray(*c))));
        for (r, n, s) in all.filter(|(_, n, _)| *n != 0) {
            match edges.iter_mut().find(|e| e.0 == (r, n)) {
                Some(e) => e.1.push(s),
                None => edges.push(((r, n), vec![s])),
            }
        }
        for ((r, n), s) in edges {
            sides.push(s);
            let k = t.get("k", sides.len() - 1);
            f0[r] = t.more(&f0[r].clone(), &k, &fix[n].clone().unwrap());
        }
        let mut keeps = vec![];
        for (i, o) in self.opamps.iter().enumerate() {
            let x = before(&mut t, o.x);
            let keep = t.def(format!("{} * L::all((*amp.add({i})).k.cc / h)", t.show(&x)));
            into(&mut t, &mut f0, o.row, &keep, false);
            keeps.push(keep);
        }
        t.pack("amp_in[1]", &keeps);
        let mut lines = vec![];
        for s in &self.sources {
            if s.line.is_none() {
                lines.push(None);
                continue;
            }
            let (mut y, g) = t.formula(&s.f, &s.given, &mut |_, d| start[d].clone().unwrap_or(C(0.0))); // a node the passes leave out only comes in straight: any voltage does
            for (d, g) in s.f.deps.iter().zip(&g) {
                y = t.less(&y, &start[*d].clone().unwrap_or(C(0.0)), g);
            }
            source(&mut t, &s.to, &y, &mut f0);
            lines.push(Some(g));
        }
        forward(&mut t, lu, true, &mut |t, s| t.get("base", s), &mut f0);
        let inputs = |t: &mut Text, v: &[Option<X>]| {
            let d: Vec<X> = self.opamps.iter().map(|o| t.sub(v[o.p].as_ref().unwrap(), v[o.m].as_ref().unwrap())).collect();
            t.pack("amp_in[0]", &d);
        };
        let n_amp = self.opamps.len();
        if n_amp > 0 {
            inputs(&mut t, &start);
            t.line(format_args!("first_amplifiers::<W>(b, {n_amp});"));
        }
        let nb = self.n_bjt;
        let junctions = |t: &mut Text, list: &str, v: &[Option<X>]| {
            let at = |n: usize| v[n].clone().unwrap();
            let mut u = vec![C(0.0); 2 * nb];
            for (i, q) in self.bjts.iter().enumerate() {
                for (i, other) in [(i, q.e), (nb + i, q.c)] {
                    u[i] = if q.sign > 0.0 { t.sub(&at(q.b), &at(other)) } else { t.sub(&at(other), &at(q.b)) };
                }
            }
            for d in &self.diodes {
                let x = t.sub(&at(d.a), &at(d.b));
                u.push(x);
            }
            t.pack(list, &u);
        };
        junctions(&mut t, "last", &start);
        let nj = 2 * nb + self.diodes.len();
        t.line(format_args!("first_guess::<W>(b, {nj});"));

        // the passes
        t.line(format_args!("let mut open = b.by_hand.map(|b| !b);\nlet mut good = [false; W];\nfor turn in 0..MOST_PASSES {{\nb.passes += 1;\nlet mut held = [false; W];\nlet may = L::each(|l| open[l] as u8 as f64);"));
        let mut now = fix.clone();
        for (_, n, _) in &self.core {
            now[*n] = Some(t.get("v", *n));
        }
        let at = |n: usize| now[n].clone().unwrap();
        junctions(&mut t, "new", &now);
        t.line(format_args!("junctions::<W>(b, {nb}, {}, &open, &mut held);", self.diodes.len()));
        let mut f = f0.clone();
        let mut j: Vec<Option<X>> = vec![None; lu.used + 1];
        // the matrix entry `s` with `x` added
        let bump = |t: &mut Text, j: &mut Vec<Option<X>>, s: usize, x: &X, minus: bool| {
            if s != lu.used {
                let was = j[s].take().unwrap_or_else(|| t.get("base", s));
                j[s] = Some(if minus { t.sub(&was, x) } else { t.add(&was, x) });
            }
        };
        for (n, q) in self.bjts.iter().enumerate() {
            let [ic, ib, gce, gcc, gbe, gbc] = std::array::from_fn(|i| t.get(&format!("q{i}"), n));
            into(&mut t, &mut f, q.rows[0], &ic, true);
            into(&mut t, &mut f, q.rows[1], &ib, true);
            let ie = t.add(&ic, &ib);
            into(&mut t, &mut f, q.rows[2], &ie, false);
            let (gc, gb) = (t.add(&gce, &gcc), t.add(&gbe, &gbc));
            // slopes, and whether they count negative
            let dc = [(gcc, true), (gc, false), (gce, true)];
            let db = [(gbc, true), (gb, false), (gbe, true)];
            for i in 0..3 {
                bump(&mut t, &mut j, q.j[i], &dc[i].0, dc[i].1);
                bump(&mut t, &mut j, q.j[3 + i], &db[i].0, db[i].1);
                let both = t.add(&dc[i].0, &db[i].0);
                bump(&mut t, &mut j, q.j[6 + i], &both, !dc[i].1);
                for row in 0..3 {
                    let node = [q.c, q.b, q.e][i];
                    if q.rows[row] != none && c.row[node] == usize::MAX {
                        let (g, minus) = [(&dc[i].0, dc[i].1), (&db[i].0, db[i].1), (&both, !dc[i].1)][row];
                        let r = f[q.rows[row]].clone();
                        f[q.rows[row]] = if minus { t.more(&r, g, &at(node)) } else { t.less(&r, g, &at(node)) };
                    }
                }
            }
        }
        for (n, d) in self.diodes.iter().enumerate() {
            let (i, g) = (t.get("di", n), t.get("dg", n));
            let mut i = i;
            if d.given[0] {
                i = t.more(&i, &g, &at(d.a));
            }
            if d.given[1] {
                i = t.less(&i, &g, &at(d.b));
            }
            into(&mut t, &mut f, d.rows[0], &i, true);
            into(&mut t, &mut f, d.rows[1], &i, false);
            (0..4).for_each(|k| bump(&mut t, &mut j, d.j[k], &g, k == 1 || k == 2));
        }
        if n_amp > 0 {
            inputs(&mut t, &now);
            t.line(format_args!("amplifiers::<W>(b, {n_amp}, h, &open, &mut held);"));
        }
        for (n, o) in self.opamps.iter().enumerate() {
            let [mut i, g, clamp] = [0, 1, 2].map(|k| t.get(&format!("amp_out[{k}]"), n));
            if !o.given[0] {
                i = t.less(&i, &g, &at(o.p));
            }
            if !o.given[1] {
                i = t.more(&i, &g, &at(o.m));
            }
            into(&mut t, &mut f, o.row, &i, false);
            bump(&mut t, &mut j, o.j[0], &g, true);
            bump(&mut t, &mut j, o.j[1], &g, false);
            bump(&mut t, &mut j, o.j[2], &clamp, false);
        }
        if !self.nortons.is_empty() {
            for k in 0..4 {
                let u: Vec<X> = self.nortons.iter().map(|q| at(q.n[k])).collect();
                t.pack(&format!("norton_in[{k}]"), &u);
            }
            t.line(format_args!("nortons::<W>(b, {});", self.nortons.len()));
        }
        for (n, q) in self.nortons.iter().enumerate() {
            let mut i: Vec<X> = (0..4).map(|k| t.get(&format!("norton_out[{k}]"), n)).collect();
            for (k, (r, col)) in NORTON.iter().enumerate() {
                let g = t.get(&format!("norton_out[{}]", 4 + k), n);
                if !q.given[*col] && q.rows[*r] != none {
                    i[*r] = t.less(&i[*r].clone(), &g, &at(q.n[*col]));
                }
                bump(&mut t, &mut j, q.j[k], &g, false);
            }
            for (r, i) in q.rows.iter().zip(&i) {
                into(&mut t, &mut f, *r, i, true);
            }
        }
        for (s, line) in self.sources.iter().zip(&lines).filter(|(s, _)| !s.still) {
            let g = match line {
                Some(g) => g.clone(),
                None => {
                    let (mut y, g) = t.formula(&s.f, &s.given, &mut |_, d| at(d));
                    for (d, g) in s.f.deps.iter().zip(&g) {
                        y = t.less(&y, &at(*d), g);
                    }
                    source(&mut t, &s.to, &y, &mut f);
                    g
                }
            };
            match &s.to {
                Slopes::Amps { j: js, .. } => for (js, g) in js.iter().zip(&g).filter(|(_, g)| **g != C(0.0)) {
                    bump(&mut t, &mut j, js.0, g, false);
                    bump(&mut t, &mut j, js.1, g, true);
                },
                Slopes::Volts { j: js, .. } => for (js, g) in js.iter().zip(&g).filter(|(_, g)| **g != C(0.0)) {
                    bump(&mut t, &mut j, *js, g, true);
                },
            }
        }

        // elimination and back
        let [mut nb_, mut nt, mut nr_] = lu.skip;
        let mut inv = vec![];
        for &[_, _, slot, nb, nr] in &lu.heads[lu.ahead..] {
            let p = entry(&mut t, &mut j, slot as usize);
            let one = t.div(&C(1.0), &p);
            let right: Vec<u32> = lu.right[nr_..][..nr as usize].iter().map(|r| r[0]).collect();
            for &[_, slot] in &lu.below[nb_..][..nb as usize] {
                let below = entry(&mut t, &mut j, slot as usize);
                let k = t.mul(&below, &one);
                for (&target, &s) in lu.targets[nt..].iter().zip(&right) {
                    let (now, s) = (entry(&mut t, &mut j, target as usize), entry(&mut t, &mut j, s as usize));
                    let x = t.less(&now, &k, &s);
                    j[target as usize] = Some(x);
                }
                j[slot as usize] = Some(k);
                nt += nr as usize;
            }
            inv.push(one);
            (nb_, nr_) = (nb_ + nb as usize, nr_ + nr as usize);
        }
        let mut last = C(1.0);
        for i in inv.iter().rev().take(lu.watch) {
            last = t.mul(&last, i);
        }
        t.put("per_last", 0, &last);
        forward(&mut t, lu, false, &mut |t, s| entry(t, &mut j, s), &mut f);
        let mut x: Vec<Option<X>> = vec![None; none];
        back(&mut t, lu, false, &mut |t, s| entry(t, &mut j, s), &mut |_, p| inv[p - lu.ahead].clone(), &f, &mut x);

        // settled? then done, and else one careful step
        let mut most: Vec<X> = vec![];
        let mut sum: Vec<X> = vec![];
        for (k, (i, n, _)) in self.core.iter().enumerate() {
            let d = t.sub(x[*i].as_ref().unwrap(), &at(*n));
            let d = t.call("abs", &d, f64::abs);
            if k < 4 {
                (most.push(d.clone()), sum.push(d));
            } else {
                most[k % 4] = t.def(format!("most({}, {})", t.show(&most[k % 4]), t.show(&d)));
                sum[k % 4] = t.add(&sum[k % 4].clone(), &d);
            }
        }
        if most.is_empty() {
            (most.push(C(0.0)), sum.push(C(0.0))); // straight parts only: one pass is exact
        }
        while most.len() > 1 {
            let (a, b) = (most.pop().unwrap(), sum.pop().unwrap());
            let last = most.len() - 1;
            most[last] = t.def(format!("most({}, {})", t.show(&most[last]), t.show(&a)));
            sum[last] = t.add(&sum[last].clone(), &b);
        }
        t.line(format_args!("if settled::<L, W>({}, {}, tol, &open, &held) {{", t.show(&most[0]), t.show(&sum[0])));
        for ((i, n, _), (low, high)) in self.core.iter().zip(&self.range) {
            let mut x = t.show(x[*i].as_ref().unwrap());
            if low.is_finite() || high.is_finite() {
                x = format!("least(most({x}, L::all({low:?})), L::all({high:?}))");
            }
            t.line(format_args!("p(v, {n}, may.pick({x}, {}));", t.show(&at(*n))));
        }
        t.line(format_args!("for l in 0..W {{ good[l] |= open[l]; }}\nbreak;\n}}"));
        for (i, _, _) in &self.core {
            let y = x[*i].clone().unwrap();
            t.put("x", *i, &y);
        }
        t.line(format_args!("if !b.careful_step(turn == 0, &mut open, &mut good, &held) {{ break; }}\n}}"));
        t.known.clear(); // names from inside the loop end with it

        // the other nodes follow from these
        let mut end = fix;
        for (i, n, _) in &self.core {
            let v = t.get("v", *n);
            (x[*i], end[*n]) = (Some(v.clone()), Some(v));
        }
        back(&mut t, lu, true, &mut |t, s| t.get("base", s), &mut |t, p| t.get("inv", p), &f0, &mut x);
        for h in &lu.heads[..lu.ahead] {
            let n = c.unknown[h[1] as usize];
            end[n] = x[h[1] as usize].clone();
            t.put("v", n, end[n].as_ref().unwrap());
        }
        for (n, f) in &c.late {
            let (y, _) = t.formula(f, &vec![true; f.deps.len()], &mut |_, d| end[d].clone().unwrap());
            t.put("v", *n, &y);
            end[*n] = Some(y);
        }
        for (i, (link, _, _)) in self.caps.iter().enumerate() {
            let k = &self.links[*link];
            let [ta, tb] = [k.a, k.b].map(|n| end[n].clone().unwrap());
            let (va, vb) = (before(&mut t, k.a), before(&mut t, k.b));
            let (now, was) = (t.sub(&ta, &tb), t.sub(&va, &vb));
            sides.push(vec![Side::Link(*link)]);
            let g = t.get("k", sides.len() - 1);
            let d = t.sub(&now, &was);
            if ics[i] == C(0.0) {
                ics[i] = t.get("ic", i);
            }
            t.line(format_args!("p(ic_t, {i}, {}.times_less({}, {}));", t.show(&d), t.show(&g), t.show(&ics[i])));
        }
        t.line(format_args!("good"));
        (t.out, sides)
    }

    /// The file for `frozen/`. `kind` = the circuit's name.
    pub(super) fn frozen_file(&self, kind: &str) -> String {
        let (code, sides) = self.freeze();
        let mut order = String::new();
        self.lu.heads.iter().for_each(|h| write!(order, "[{}, {}], ", h[0], h[1]).unwrap());
        format!("// Written by `cargo run --release --example freeze`: do not edit. The circuit `{kind}` with its wiring as code.
#![allow(unused_variables, unused_parens, unused_mut)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use super::*;

pub const FINGERPRINT: u64 = {:#018x};
pub const ORDER: Order = Order {{ ahead: {}, pivots: &[{}] }};

/// # Safety
/// The processor has AVX2 and FMA, and `b` belongs to a circuit with this fingerprint.
#[inline(always)] // into `find`, once per kind of processor
pub unsafe fn pass<L: Lanes, const W: usize>(b: &mut Bank<W>, inputs: &[f64]) -> [bool; W] {{
{HEAD}{code}}}
", fingerprint(&code), self.lu.ahead, order.trim_end_matches(", "))
            .replace("SIDES", &sides.len().to_string())
    }
}

/// Where the code finds its numbers. The lists are as long as the wiring says, and the fingerprint says that this is the wiring.
const HEAD: &str = "if b.turned {
    b.knobs_moved();
}
let (h, tol) = (b.lane[0].h, b.lane[0].tol);
debug_assert!(inputs.len() == W * b.lane[0].inputs.len() && b.k.len() == SIDES);
let Places { knobs, v, was, old, ic, ic_t, k, chip, extra, base, inv, per_last, x, last, new, amp, amp_in, amp_out, norton_in, norton_out, q0, q1, q2, q3, q4, q5, di, dg } = Places::<L>::of(b);
";

pub(super) fn fingerprint(code: &str) -> u64 {
    code.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// Adds a current to a row's right-hand side; the last row stands for nodes that need no balance.
fn into(t: &mut Text, f: &mut [X], row: usize, x: &X, minus: bool) {
    if row != f.len() - 1 {
        f[row] = if minus { t.sub(&f[row].clone(), x) } else { t.add(&f[row].clone(), x) };
    }
}
/// A matrix entry as it is now; `base` until something was added.
fn entry(t: &mut Text, j: &mut [Option<X>], s: usize) -> X {
    j[s].get_or_insert_with(|| t.get("base", s)).clone()
}

fn source(t: &mut Text, to: &Slopes, y: &X, f: &mut [X]) {
    match to {
        Slopes::Amps { rows, .. } => {
            into(t, f, rows[0], y, true);
            into(t, f, rows[1], y, false);
        }
        Slopes::Volts { row, .. } => into(t, f, *row, y, false),
    }
}

/// `Sparse::forward_v`
fn forward(t: &mut Text, lu: &Sparse, ahead: bool, w: &mut dyn FnMut(&mut Text, usize) -> X, b: &mut [X]) {
    let (heads, mut at) = if ahead { (&lu.heads[..lu.ahead], 0) } else { (&lu.heads[lu.ahead..], lu.skip[0]) };
    for &[row, _, _, nb, _] in heads {
        let br = b[row as usize].clone();
        for &[r, s] in &lu.below[at..][..nb as usize] {
            if br != C(0.0) {
                let k = w(t, s as usize);
                b[r as usize] = t.less(&b[r as usize].clone(), &k, &br);
            }
        }
        at += nb as usize;
    }
}

/// `Sparse::back_v`
fn back(t: &mut Text, lu: &Sparse, ahead: bool, w: &mut dyn FnMut(&mut Text, usize) -> X, inv: &mut dyn FnMut(&mut Text, usize) -> X, b: &[X], x: &mut [Option<X>]) {
    let (which, mut end) = if ahead { (0..lu.ahead, lu.skip[2]) } else { (lu.ahead..lu.n, lu.right.len()) };
    for p in which.rev() {
        let [row, col, _, _, nr] = lu.heads[p];
        let rs = &lu.right[end - nr as usize..end];
        end -= nr as usize;
        let mut s = b[row as usize].clone();
        for &[a, j] in rs {
            let k = w(t, a as usize);
            s = t.less(&s, &k, x[j as usize].as_ref().unwrap());
        }
        let i = inv(t, p);
        x[col as usize] = Some(t.mul(&s, &i));
    }
}
