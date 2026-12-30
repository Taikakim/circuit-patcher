//! Formulas for idealised parts ("0.5*tanh(v/2)"), over node voltages and knobs, evaluated together with their slopes.
use super::bank::{exp_v, tanh_v, V};

pub const MAX_DEPS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Op {
    Num(f64),
    Knob(usize),
    Dep(usize),
    Add,
    Sub,
    Mul,
    Div,
    Neg,
    Pow,
    Fun(Fun),
    Min,
    Max,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Fun {
    Tanh,
    Exp,
    Exp2,
    Omega,
    Ln,
    Sinh,
    Sqrt,
    Abs,
}

#[derive(Debug, Clone)]
pub struct Expr {
    code: Vec<Op>,
    /// The same, shorter, for `eval`.
    fast: Vec<Fast>,
    deep: usize,
    pub deps: Vec<usize>, // node numbers
}

/// `Op`, and what has a constant on one side: that has no slope to carry along.
#[derive(Debug, Clone, Copy)]
enum Fast {
    Op(Op),
    /// value op constant
    Right(Op, f64),
    /// constant op value
    Left(f64, Op),
}

/// Value and slopes for both sides of `a op b`.
#[inline(always)]
fn both(op: Op, a: f64, b: f64) -> (f64, f64, f64) {
    match op {
        Op::Add => (a + b, 1.0, 1.0),
        Op::Sub => (a - b, 1.0, -1.0),
        Op::Mul => (a * b, b, a),
        Op::Div => (a / b, 1.0 / b, -a / (b * b)),
        Op::Min => if a <= b { (a, 1.0, 0.0) } else { (b, 0.0, 1.0) },
        Op::Max => if a >= b { (a, 1.0, 0.0) } else { (b, 0.0, 1.0) },
        _ => { let y = a.powf(b); (y, b * a.powf(b - 1.0), if a > 0.0 { y * a.ln() } else { 0.0 }) }
    }
}
/// Value and slope.
#[inline(always)]
fn one(f: Fun, a: f64) -> (f64, f64) {
    match f {
        Fun::Tanh => { let y = a.tanh(); (y, 1.0 - y * y) }
        Fun::Exp => { let y = a.min(200.0).exp(); (y, y) }
        Fun::Exp2 => { let y = a.min(200.0).exp2(); (y, y * std::f64::consts::LN_2) }
        Fun::Ln => { let x = a.max(1e-300); (x.ln(), 1.0 / x) }
        Fun::Omega => { let y = omega(a); (y, y / (1.0 + y)) }
        Fun::Sinh => { let e = a.clamp(-200.0, 200.0).exp(); (0.5 * (e - 1.0 / e), 0.5 * (e + 1.0 / e)) }
        Fun::Sqrt => { let y = a.max(0.0).sqrt(); (y, 0.5 / y.max(1e-30)) }
        Fun::Abs => (a.abs(), a.signum()),
    }
}
/// Constants worked out once, and joined to what they act on. Gives the same numbers to the last bit.
fn shorten(code: &[Op]) -> (Vec<Fast>, usize) {
    // for each entry of the stack: what makes it
    let mut st: Vec<Vec<Fast>> = vec![];
    let num = |c: &[Fast]| match c { [Fast::Op(Op::Num(x))] => Some(*x), _ => None };
    for op in code {
        match *op {
            Op::Num(_) | Op::Knob(_) | Op::Dep(_) => st.push(vec![Fast::Op(*op)]),
            Op::Neg | Op::Fun(_) => {
                let a = st.last_mut().unwrap();
                match num(a) {
                    Some(x) => *a = vec![Fast::Op(Op::Num(if let Op::Fun(f) = *op { one(f, x).0 } else { -x }))],
                    None => a.push(Fast::Op(*op)),
                }
            }
            _ => {
                let (b, a) = (st.pop().unwrap(), st.pop().unwrap());
                st.push(match (num(&a), num(&b)) {
                    (Some(x), Some(y)) => vec![Fast::Op(Op::Num(both(*op, x, y).0))],
                    (None, Some(y)) => a.into_iter().chain([Fast::Right(*op, y)]).collect(),
                    (Some(x), None) => b.into_iter().chain([Fast::Left(x, *op)]).collect(),
                    (None, None) => a.into_iter().chain(b).chain([Fast::Op(*op)]).collect(),
                });
            }
        }
    }
    let fast = st.pop().unwrap();
    let (mut d, mut deep) = (0usize, 0);
    for f in &fast {
        match f {
            Fast::Op(Op::Num(_) | Op::Knob(_) | Op::Dep(_)) => d += 1,
            Fast::Op(Op::Neg | Op::Fun(_)) | Fast::Right(..) | Fast::Left(..) => {}
            Fast::Op(_) => d -= 1,
        }
        deep = deep.max(d);
    }
    (fast, deep)
}

pub enum Name {
    Node(usize),
    Knob(usize),
}

/// "33n", "4.7k", "1meg", "0.5"
pub fn value(s: &str) -> Option<f64> {
    let s = s.trim().to_ascii_lowercase();
    if let Ok(v) = s.parse::<f64>() {
        return Some(v);
    }
    let units = [("meg", 1e6), ("f", 1e-15), ("p", 1e-12), ("n", 1e-9), ("u", 1e-6), ("m", 1e-3), ("k", 1e3), ("g", 1e9)];
    let (u, k) = units.iter().find(|(u, _)| s.ends_with(u))?;
    s[..s.len() - u.len()].trim().parse::<f64>().ok().map(|v| v * k)
}

/// A resistor's: "1M" is a megohm as on the part, not SPICE's milliohm.
pub fn ohms(s: &str) -> Option<f64> {
    value(&s.trim().strip_suffix('M').map_or(s.into(), |n| format!("{n}meg")))
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    names: &'a dyn Fn(&str) -> Option<Name>,
    out: Expr,
}

impl Parser<'_> {
    fn peek(&mut self) -> u8 {
        while self.s.get(self.i) == Some(&b' ') {
            self.i += 1;
        }
        self.s.get(self.i).copied().unwrap_or(0)
    }
    fn word(&mut self, ok: fn(&u8) -> bool) -> String {
        let a = self.i;
        while self.s.get(self.i).is_some_and(ok) {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[a..self.i]).into()
    }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        if self.peek() != c {
            return Err(format!("expected '{}' at character {}", c as char, self.i + 1));
        }
        self.i += 1;
        Ok(())
    }
    fn sum(&mut self) -> Result<(), String> {
        self.product()?;
        loop {
            let op = match self.peek() {
                b'+' => Op::Add,
                b'-' => Op::Sub,
                _ => return Ok(()),
            };
            self.i += 1;
            self.product()?;
            self.out.code.push(op);
        }
    }
    fn product(&mut self) -> Result<(), String> {
        self.atom()?;
        loop {
            let op = match self.peek() {
                b'*' => Op::Mul,
                b'/' => Op::Div,
                _ => return Ok(()),
            };
            self.i += 1;
            self.atom()?;
            self.out.code.push(op);
        }
    }
    fn atom(&mut self) -> Result<(), String> {
        let c = self.peek();
        if c == b'-' {
            self.i += 1;
            self.atom()?;
            self.out.code.push(Op::Neg);
        } else if c == b'(' {
            self.i += 1;
            self.sum()?;
            self.expect(b')')?;
        } else if c.is_ascii_digit() || c == b'.' {
            let a = self.i;
            let mut w = self.word(|c| c.is_ascii_alphanumeric() || *c == b'.');
            if w.ends_with('e') && matches!(self.s.get(self.i), Some(b'-' | b'+')) {
                self.i += 1;
                self.word(|c| c.is_ascii_digit());
                w = String::from_utf8_lossy(&self.s[a..self.i]).into();
            }
            self.out.code.push(Op::Num(value(&w).ok_or_else(|| format!("'{w}' is not a number"))?));
        } else if c.is_ascii_alphabetic() || c == b'_' || c >= 0x80 { // nets have names in every language
            let w = self.word(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c >= 0x80);
            if self.peek() == b'(' {
                self.i += 1;
                self.sum()?;
                let two = match w.as_str() {
                    "min" => Some(Op::Min),
                    "max" => Some(Op::Max),
                    "pwr" => Some(Op::Pow),
                    _ => None,
                };
                if let Some(op) = two {
                    self.expect(b',')?;
                    self.sum()?;
                    self.out.code.push(op);
                } else {
                    let f = match w.as_str() {
                        "tanh" => Fun::Tanh,
                        "exp" => Fun::Exp,
                        "exp2" => Fun::Exp2,
                        "ln" => Fun::Ln,
                        "omega" => { omega(0.0); Fun::Omega }
                        "sinh" => Fun::Sinh,
                        "sqrt" => Fun::Sqrt,
                        "abs" => Fun::Abs,
                        _ => return Err(format!("unknown function '{w}'")),
                    };
                    self.out.code.push(Op::Fun(f));
                }
                self.expect(b')')?;
            } else {
                match (self.names)(&w).ok_or_else(|| format!("'{w}' is neither a node nor a knob"))? {
                    Name::Knob(k) => self.out.code.push(Op::Knob(k)),
                    Name::Node(n) => {
                        let d = self.out.deps.iter().position(|d| *d == n).unwrap_or_else(|| {
                            self.out.deps.push(n);
                            self.out.deps.len() - 1
                        });
                        self.out.code.push(Op::Dep(d));
                    }
                }
            }
        } else {
            return Err(format!("cannot read '{}' at character {}", c as char, self.i + 1));
        }
        Ok(())
    }
}

type Dual = (f64, [f64; MAX_DEPS]);

impl Expr {
    pub fn parse(s: &str, names: &dyn Fn(&str) -> Option<Name>) -> Result<Expr, String> {
        let mut p = Parser { s: s.as_bytes(), i: 0, names, out: Expr { code: vec![], fast: vec![], deep: 0, deps: vec![] } };
        p.sum()?;
        if p.peek() != 0 {
            return Err(format!("unexpected '{}' at character {}", p.peek() as char, p.i + 1));
        }
        if p.out.deps.len() > MAX_DEPS {
            return Err(format!("a formula can use at most {MAX_DEPS} nodes"));
        }
        if p.out.depth() > STACK {
            return Err("formula nested too deeply".into());
        }
        (p.out.fast, p.out.deep) = shorten(&p.out.code);
        Ok(p.out)
    }

    /// Reverse Polish, for `bank::freeze`.
    pub(super) fn code(&self) -> &[Op] {
        &self.code
    }

    fn depth(&self) -> usize {
        let (mut d, mut most) = (0usize, 0);
        for op in &self.code {
            match op {
                Op::Num(_) | Op::Knob(_) | Op::Dep(_) => d += 1,
                Op::Neg | Op::Fun(_) => {}
                _ => d -= 1,
            }
            most = most.max(d);
        }
        most
    }

    /// Straight-line in the nodes that `moves` says are unknown? Then one evaluation per sample is enough.
    pub fn is_affine(&self, moves: &dyn Fn(usize) -> bool) -> bool {
        let mut st: Vec<u8> = vec![]; // 0 constant, 1 affine, 2 curved
        for op in &self.code {
            match op {
                Op::Num(_) | Op::Knob(_) => st.push(0),
                Op::Dep(d) => st.push(moves(self.deps[*d]) as u8),
                Op::Neg => {}
                Op::Fun(_) => {
                    let a = st.pop().unwrap();
                    st.push(if a > 0 { 2 } else { 0 });
                }
                _ => {
                    let (b, a) = (st.pop().unwrap(), st.pop().unwrap());
                    st.push(match op {
                        Op::Add | Op::Sub => a.max(b),
                        Op::Mul => if a.min(b) == 0 { a.max(b) } else { 2 },
                        Op::Div => if b == 0 { a } else { 2 },
                        _ => if a.max(b) == 0 { 0 } else { 2 },
                    });
                }
            }
        }
        st[0] < 2
    }

    /// The value alone.
    pub fn value(&self, v: &[f64], knobs: &[f64]) -> f64 {
        let mut st = [0.0; STACK];
        let mut top = 0;
        for f in &self.fast {
            match *f {
                Fast::Op(Op::Num(x)) => { st[top] = x; top += 1; }
                Fast::Op(Op::Knob(k)) => { st[top] = knobs[k]; top += 1; }
                Fast::Op(Op::Dep(d)) => { st[top] = v[self.deps[d]]; top += 1; }
                Fast::Op(Op::Neg) => st[top - 1] = -st[top - 1],
                Fast::Op(Op::Fun(f)) => st[top - 1] = one(f, st[top - 1]).0,
                Fast::Op(op) => { top -= 1; st[top - 1] = both(op, st[top - 1], st[top]).0; }
                Fast::Right(op, y) => st[top - 1] = both(op, st[top - 1], y).0,
                Fast::Left(x, op) => st[top - 1] = both(op, x, st[top - 1]).0,
            }
        }
        st[0]
    }

    /// Always the same value, whatever the nodes and knobs do.
    pub fn constant(&self) -> Option<f64> {
        match self.fast[..] { [Fast::Op(Op::Num(x))] => Some(x), _ => None }
    }

    /// Value, and slope with respect to each of `deps`.
    pub fn eval(&self, v: &[f64], knobs: &[f64]) -> Dual {
        // room for what it needs and no more: clearing it took longer than the sums
        match (self.deps.len(), self.deep) {
            (0..=1, 0..=2) => self.eval_in::<1, 2>(v, knobs),
            (0..=2, 0..=3) => self.eval_in::<2, 3>(v, knobs),
            (0..=4, 0..=4) => self.eval_in::<4, 4>(v, knobs),
            _ => self.eval_in::<MAX_DEPS, STACK>(v, knobs),
        }
    }
    fn eval_in<const N: usize, const S: usize>(&self, v: &[f64], knobs: &[f64]) -> Dual {
        let mut st = [(0.0, [0.0; N]); S];
        let mut top = 0;
        for f in &self.fast {
            let (y, s) = match *f {
                Fast::Op(op @ (Op::Num(_) | Op::Knob(_) | Op::Dep(_))) => {
                    st[top] = (0.0, [0.0; N]);
                    st[top].0 = match op {
                        Op::Num(x) => x,
                        Op::Knob(k) => knobs[k],
                        Op::Dep(d) => { st[top].1[d] = 1.0; v[self.deps[d]] }
                        _ => unreachable!(),
                    };
                    top += 1;
                    continue;
                }
                Fast::Op(Op::Neg) => (-st[top - 1].0, -1.0),
                Fast::Op(Op::Fun(f)) => one(f, st[top - 1].0),
                Fast::Right(op, y) => { let r = both(op, st[top - 1].0, y); (r.0, r.1) }
                Fast::Left(x, op) => { let r = both(op, x, st[top - 1].0); (r.0, r.2) }
                Fast::Op(op) => {
                    top -= 1;
                    let b = st[top];
                    let a = &mut st[top - 1];
                    let (y, sa, sb) = both(op, a.0, b.0);
                    a.0 = y;
                    a.1.iter_mut().zip(b.1).for_each(|(a, b)| *a = sa * *a + sb * b);
                    continue;
                }
            };
            let a = &mut st[top - 1];
            a.0 = y;
            a.1.iter_mut().for_each(|d| *d *= s);
        }
        let mut g = [0.0; MAX_DEPS];
        g[..N].copy_from_slice(&st[0].1);
        (st[0].0, g)
    }

    /// `eval` for several voices at once. `st` = scratch space of `STACK` entries.
    #[inline(always)]
    pub fn eval_v<'a, const W: usize>(&self, v: &[V<W>], knobs: &[V<W>], st: &'a mut [(V<W>, [V<W>; MAX_DEPS])]) -> &'a (V<W>, [V<W>; MAX_DEPS]) {
        let n = self.deps.len();
        let unit = V::all(1.0);
        let cap = |x: V<W>| x.map(|x| if x < 200.0 { x } else { 200.0 });
        let mut top = 0;
        for f in &self.fast {
            let (op, right, left) = match f { Fast::Op(op) => (op, None, None), Fast::Right(op, y) => (op, Some(*y), None), Fast::Left(x, op) => (op, None, Some(*x)) };
            let fresh = match *op {
                Op::Num(x) => Some(V::all(x)),
                Op::Knob(k) => Some(knobs[k]),
                Op::Dep(d) => Some(v[self.deps[d]]),
                _ => None,
            };
            if let Some(x) = fresh {
                st[top].0 = x;
                st[top].1[..n].fill(V::ZERO);
                if let Op::Dep(d) = *op {
                    st[top].1[d] = unit;
                }
                top += 1;
                continue;
            }
            match *op {
                Op::Neg => {
                    let a = &mut st[top - 1];
                    a.0 = -a.0;
                    a.1[..n].iter_mut().for_each(|d| *d = -*d);
                }
                Op::Fun(f) => {
                    let a = &mut st[top - 1];
                    let (y, s) = match f {
                        Fun::Tanh => { let y = tanh_v(a.0); (y, -(y * y) + 1.0) }
                        Fun::Exp => { let y = exp_v(cap(a.0)); (y, y) }
                        Fun::Exp2 => { let y = exp_v(cap(a.0) * std::f64::consts::LN_2); (y, y * std::f64::consts::LN_2) }
                        Fun::Ln => { let x = a.0.map(|x| x.max(1e-300)); (x.map(f64::ln), unit / x) }
                        Fun::Omega => { let y = a.0.map(omega); (y, y / (y + 1.0)) }
                        Fun::Sinh => { let e = exp_v(a.0.map(|x| x.clamp(-200.0, 200.0))); let i = unit / e; ((e - i) * 0.5, (e + i) * 0.5) }
                        Fun::Sqrt => { let y = a.0.map(|x| if x > 0.0 { x } else { 0.0 }.sqrt()); (y, y.map(|y| 0.5 / if y > 1e-30 { y } else { 1e-30 })) }
                        Fun::Abs => (a.0.map(f64::abs), a.0.map(f64::signum)),
                    };
                    a.0 = y;
                    a.1[..n].iter_mut().for_each(|d| *d = *d * s);
                }
                _ => {
                    let not_above = |a: V<W>, b: V<W>| a.with(b, |a, b| if a <= b { 1.0 } else { 0.0 });
                    let work = |a: V<W>, b: V<W>| match *op {
                        Op::Add => (a + b, unit, unit),
                        Op::Sub => (a - b, unit, -unit),
                        Op::Mul => (a * b, b, a),
                        Op::Div => (a / b, unit / b, -a / (b * b)),
                        Op::Min => { let s = not_above(a, b); (a.with(b, |a, b| if a <= b { a } else { b }), s, unit - s) }
                        Op::Max => { let s = not_above(b, a); (a.with(b, |a, b| if a >= b { a } else { b }), s, unit - s) }
                        _ => { let y = a.with(b, f64::powf); (y, b * a.with(b, |a, b| a.powf(b - 1.0)), y * a.map(|a| if a > 0.0 { a.ln() } else { 0.0 })) }
                    };
                    if let Some(c) = right.or(left) {
                        let a = &mut st[top - 1];
                        let (y, s) = if right.is_some() { let r = work(a.0, V::all(c)); (r.0, r.1) } else { let r = work(V::all(c), a.0); (r.0, r.2) };
                        a.0 = y;
                        a.1[..n].iter_mut().for_each(|d| *d = *d * s);
                        continue;
                    }
                    top -= 1;
                    let (low, high) = st.split_at_mut(top);
                    let (a, b) = (&mut low[top - 1], &high[0]);
                    let (y, sa, sb) = work(a.0, b.0);
                    a.0 = y;
                    for i in 0..n {
                        a.1[i] = sa * a.1[i] + sb * b.1[i];
                    }
                }
            }
        }
        &st[0]
    }
}
pub const STACK: usize = 12;

/// The y with y + ln y = x: the current of a junction that is fed through a resistor (in units of V_T / R). From a table, because it is
/// needed for stand-ins of whole stages; better than 1e-6 of the value from 1 on, 1e-6 in all below.
pub(super) fn omega(x: f64) -> f64 {
    const FINE: f64 = 8.0; // cells per unit from -16 to 64, then one cell for every 4 units up to 1088
    static CELLS: std::sync::OnceLock<Vec<[f64; 4]>> = std::sync::OnceLock::new();
    let cells = CELLS.get_or_init(|| {
        let at = |x: f64| {
            let mut y = if x > 1.0 { x - x.ln() } else { x.min(0.0).exp() };
            (0..60).for_each(|_| y *= (1.0 + x - y.ln()) / (1.0 + y));
            y
        };
        (0..896).map(|i| {
            let (from, h) = if i < 640 { (i as f64 / FINE - 16.0, 1.0 / FINE) } else { (64.0 + 4.0 * (i - 640) as f64, 4.0) };
            let (a, b) = (at(from), at(from + h));
            let (p, q) = (h * a / (1.0 + a), h * b / (1.0 + b));
            [a, p, 3.0 * (b - a) - 2.0 * p - q, 2.0 * (a - b) + p + q]
        }).collect()
    });
    let x = x.clamp(-16.0, 1087.9);
    let at = if x < 64.0 { (x + 16.0) * FINE } else { 640.0 + (x - 64.0) * 0.25 };
    let c = &cells[(at as usize).min(895)];
    let t = at - at.floor();
    ((c[3] * t + c[2]) * t + c[1]) * t + c[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::bank::V;

    /// The short form against the formula as it was written, value and slopes, and the value alone and for several voices.
    #[test]
    fn the_short_form_gives_the_same() {
        let names = |n: &str| match n { "a" => Some(Name::Node(0)), "b" => Some(Name::Node(1)), "c" => Some(Name::Node(2)), "k" => Some(Name::Knob(0)), _ => None };
        for text in ["(5+0)/2", "a", "-a*3", "2-a", "3/(a+4)", "min(a,2)-max(1,b)", "min(max(-a,0)/500k*exp(min(b,12)),2.5m)*(1-2*c)", "tanh((a-b)/2)*k+(1+2*3)", "pwr(a+4,2)+pwr(2,b)", "exp2(a)*sqrt(c+9)/abs(b-0.1)+sinh(a)-ln(c+5)",
            "a-(b-(c-(a-(b-(c-(a*b))))))"] {
            let e = Expr::parse(text, &names).unwrap();
            let long = Expr { fast: e.code.iter().map(|o| Fast::Op(*o)).collect(), deep: STACK, ..e.clone() };
            for v in [[0.3, -1.2, 2.0], [-3.0, 0.7, -1.0], [2.0, 1.0, 0.0]] {
                let (x, y) = (e.eval(&v, &[0.4]), long.eval(&v, &[0.4]));
                assert!(x.0 == y.0 && x.1 == y.1, "{text}: {x:?} {y:?}");
                assert_eq!(e.value(&v, &[0.4]), x.0, "{text}");
                let mut st = vec![(V::<2>::all(0.0), [V::<2>::all(0.0); MAX_DEPS]); STACK];
                let r = e.eval_v(&v.map(V::all), &[V::all(0.4)], &mut st);
                assert!((r.0.0[1] - x.0).abs() <= 1e-9 * x.0.abs().max(1.0), "{text}");
                e.deps.iter().enumerate().for_each(|(i, _)| assert!((r.1[i].0[0] - x.1[i]).abs() <= 1e-9 * x.1[i].abs().max(1.0), "{text}"));
            }
        }
        assert_eq!(Expr::parse("max(2-2.5,min(3,0.5-1))", &names).unwrap().constant(), Some(-0.5));
    }
}
