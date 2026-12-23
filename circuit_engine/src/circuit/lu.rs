//! Sparse linear solver with a fixed order of operations, worked out once per circuit. Circuits touch few nodes per part, so
//! this needs far fewer steps than a full matrix.
pub struct Sparse {
    n: usize,
    slot: Vec<usize>, // row * n + col -> place in the value list; `used` = never touched
    pub used: usize,
    pivots: Vec<Pivot>,
    work: Vec<f64>,
    inv: Vec<f64>,
}

struct Pivot {
    row: usize,
    col: usize,
    at: usize,
    below: Vec<(usize, usize, Vec<(usize, usize)>)>, // (row, its value in the pivot column, [(target, source)])
    right: Vec<(usize, usize)>,                      // (value, column) still unknown when back-substituting
}

impl Sparse {
    /// `a` = the matrix at a typical working point (row-major), `pattern` = which entries can ever be non-zero.
    pub fn plan(n: usize, a: &[f64], pattern: &[bool]) -> Result<Sparse, usize> {
        let (mut a, mut fill) = (a.to_vec(), pattern.to_vec());
        let (mut rows, mut cols): (Vec<usize>, Vec<usize>) = ((0..n).collect(), (0..n).collect());
        let mut order = Vec::new();
        while !rows.is_empty() {
            // rows and columns have very different scales (amps, volts): judge a pivot within its row and its column
            let count = |r: usize, c: usize| {
                let nr = cols.iter().filter(|&&j| fill[r * n + j]).count() - 1;
                let nc = rows.iter().filter(|&&i| fill[i * n + c]).count() - 1;
                nr * nc
            };
            let mut best: Option<(usize, f64, usize, usize)> = None;
            for &r in &rows {
                let big = cols.iter().map(|&j| a[r * n + j].abs()).fold(0.0, f64::max);
                for &c in &cols {
                    let x = a[r * n + c].abs();
                    if big == 0.0 || x < 1e-2 * big {
                        continue;
                    }
                    let key = (count(r, c), -x / big);
                    if best.is_none_or(|b| key.0 < b.0 || (key.0 == b.0 && key.1 < b.1)) {
                        best = Some((key.0, key.1, r, c));
                    }
                }
            }
            let Some((_, _, r, c)) = best else { return Err(rows[0]) };
            rows.retain(|x| *x != r);
            cols.retain(|x| *x != c);
            for &i in &rows {
                if fill[i * n + c] {
                    let f = a[i * n + c] / a[r * n + c];
                    for &j in &cols {
                        if fill[r * n + j] {
                            fill[i * n + j] = true;
                            a[i * n + j] -= f * a[r * n + j];
                        }
                    }
                }
            }
            order.push((r, c));
        }
        let mut used = 0;
        let mut slot: Vec<usize> = fill.iter().map(|f| if *f { used += 1; used - 1 } else { usize::MAX }).collect();
        slot.iter_mut().filter(|s| **s == usize::MAX).for_each(|s| *s = used);
        let at = |r: usize, c: usize| slot[r * n + c];
        let pivots = order.iter().enumerate().map(|(k, &(r, c))| {
            let right: Vec<(usize, usize)> = order[k + 1..].iter().filter(|o| fill[r * n + o.1]).map(|o| (at(r, o.1), o.1)).collect();
            let below = order[k + 1..].iter().filter(|o| fill[o.0 * n + c]).map(|o| {
                (o.0, at(o.0, c), right.iter().map(|&(s, j)| (at(o.0, j), s)).collect())
            }).collect();
            Pivot { row: r, col: c, at: at(r, c), below, right }
        }).collect();
        Ok(Sparse { n, slot, used, pivots, work: vec![0.0; used + 1], inv: vec![0.0; n] })
    }

    pub fn at(&self, row: usize, col: usize) -> usize {
        self.slot[row * self.n + col]
    }

    /// Multiply-adds per solve, for comparing circuits.
    pub fn cost(&self) -> usize {
        self.pivots.iter().map(|p| p.below.iter().map(|b| b.2.len() + 2).sum::<usize>() + p.right.len() + 1).sum()
    }

    /// Solves a x = b; b is used up. False if a pivot vanished: the caller then uses `dense`.
    pub fn solve(&mut self, a: &[f64], b: &mut [f64], x: &mut [f64]) -> bool {
        let w = &mut self.work;
        w.copy_from_slice(a);
        for (p, inv) in self.pivots.iter().zip(&mut self.inv) {
            if !(w[p.at].abs() > 1e-18) {
                return false;
            }
            *inv = 1.0 / w[p.at];
            for (row, at, sub) in &p.below {
                let f = w[*at] * *inv;
                if f != 0.0 {
                    for &(to, from) in sub {
                        w[to] -= f * w[from];
                    }
                    b[*row] -= f * b[p.row];
                }
            }
        }
        for (p, inv) in self.pivots.iter().zip(&self.inv).rev() {
            let s: f64 = p.right.iter().map(|&(a, j)| w[a] * x[j]).sum();
            x[p.col] = (b[p.row] - s) * inv;
        }
        x.iter().all(|x| x.is_finite())
    }
}

/// Full matrix with row scaling and pivoting: slow, but only fails if there is no answer. a and b are used up.
pub fn dense(n: usize, a: &mut [f64], b: &mut [f64], x: &mut [f64]) -> bool {
    for i in 0..n {
        let s = a[i * n..(i + 1) * n].iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if !(s > 0.0) {
            return false;
        }
        a[i * n..(i + 1) * n].iter_mut().for_each(|v| *v /= s);
        b[i] /= s;
    }
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs())).unwrap();
        if !(a[p * n + k].abs() > 1e-20) {
            return false;
        }
        if p != k {
            (k..n).for_each(|j| a.swap(k * n + j, p * n + j));
            b.swap(k, p);
        }
        for i in k + 1..n {
            let f = a[i * n + k] / a[k * n + k];
            if f != 0.0 {
                (k..n).for_each(|j| a[i * n + j] -= f * a[k * n + j]);
                b[i] -= f * b[k];
            }
        }
    }
    for k in (0..n).rev() {
        x[k] = (b[k] - (k + 1..n).map(|j| a[k * n + j] * x[j]).sum::<f64>()) / a[k * n + k];
    }
    x.iter().all(|x| x.is_finite())
}
