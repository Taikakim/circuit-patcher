//! Formulas for idealised parts ("0.5*tanh(v/2)"), over node voltages and knobs, evaluated together with their slopes.
pub const MAX_DEPS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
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
enum Fun {
    Tanh,
    Exp,
    Exp2,
    Sinh,
    Sqrt,
    Abs,
}

#[derive(Debug, Clone)]
pub struct Expr {
    code: Vec<Op>,
    pub deps: Vec<usize>, // node numbers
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
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let w = self.word(|c| c.is_ascii_alphanumeric() || *c == b'_');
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
        let mut p = Parser { s: s.as_bytes(), i: 0, names, out: Expr { code: vec![], deps: vec![] } };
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
        Ok(p.out)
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

    /// Value, and slope with respect to each of `deps`.
    pub fn eval(&self, v: &[f64], knobs: &[f64]) -> Dual {
        let n = self.deps.len();
        let mut st = [(0.0, [0.0; MAX_DEPS]); STACK];
        let mut top = 0;
        for op in &self.code {
            match *op {
                Op::Num(x) => {
                    st[top] = (x, [0.0; MAX_DEPS]);
                    top += 1;
                }
                Op::Knob(k) => {
                    st[top] = (knobs[k], [0.0; MAX_DEPS]);
                    top += 1;
                }
                Op::Dep(d) => {
                    st[top] = (v[self.deps[d]], [0.0; MAX_DEPS]);
                    st[top].1[d] = 1.0;
                    top += 1;
                }
                Op::Neg => {
                    let a = &mut st[top - 1];
                    a.0 = -a.0;
                    a.1[..n].iter_mut().for_each(|d| *d = -*d);
                }
                Op::Fun(f) => {
                    let a = &mut st[top - 1];
                    let (y, s) = match f {
                        Fun::Tanh => { let y = a.0.tanh(); (y, 1.0 - y * y) }
                        Fun::Exp => { let y = a.0.min(200.0).exp(); (y, y) }
                        Fun::Exp2 => { let y = a.0.min(200.0).exp2(); (y, y * std::f64::consts::LN_2) }
                        Fun::Sinh => { let e = a.0.clamp(-200.0, 200.0).exp(); (0.5 * (e - 1.0 / e), 0.5 * (e + 1.0 / e)) }
                        Fun::Sqrt => { let y = a.0.max(0.0).sqrt(); (y, 0.5 / y.max(1e-30)) }
                        Fun::Abs => (a.0.abs(), a.0.signum()),
                    };
                    a.0 = y;
                    a.1[..n].iter_mut().for_each(|d| *d *= s);
                }
                _ => {
                    top -= 1;
                    let b = st[top];
                    let a = &mut st[top - 1];
                    let (y, sa, sb) = match *op {
                        Op::Add => (a.0 + b.0, 1.0, 1.0),
                        Op::Sub => (a.0 - b.0, 1.0, -1.0),
                        Op::Mul => (a.0 * b.0, b.0, a.0),
                        Op::Div => (a.0 / b.0, 1.0 / b.0, -a.0 / (b.0 * b.0)),
                        Op::Min => if a.0 <= b.0 { (a.0, 1.0, 0.0) } else { (b.0, 0.0, 1.0) },
                        Op::Max => if a.0 >= b.0 { (a.0, 1.0, 0.0) } else { (b.0, 0.0, 1.0) },
                        _ => { let y = a.0.powf(b.0); (y, b.0 * a.0.powf(b.0 - 1.0), if a.0 > 0.0 { y * a.0.ln() } else { 0.0 }) }
                    };
                    a.0 = y;
                    for i in 0..n {
                        a.1[i] = sa * a.1[i] + sb * b.1[i];
                    }
                }
            }
        }
        st[0]
    }
}
const STACK: usize = 12;
