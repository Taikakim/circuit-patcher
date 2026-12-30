//! Sparse linear solver with a fixed order of operations, worked out once per circuit. Circuits touch few nodes per part, so
//! this needs far fewer steps than a full matrix.
#[derive(Clone)]
pub struct Sparse {
    pub(super) ahead: usize,
    pub(super) tail: usize, // first slot of the part that `solve` still has to eliminate
    pub(super) n: usize,
    slot: Vec<usize>, // row * n + col -> place in the value list; `used` = never touched
    pub used: usize,
    pub(super) skip: [usize; 3], // where the lists below continue after `reduce`
    // the plan, flattened for speed: per pivot, how many of each list follow
    pub(super) heads: Vec<[u32; 5]>,      // row, col, slot, number of rows below, number of columns to the right
    pub(super) below: Vec<[u32; 2]>,      // (row, slot in the pivot column)
    pub(super) targets: Vec<u32>,         // for each row below, one target per column to the right
    pub(super) right: Vec<[u32; 2]>,      // (slot, column)
    pub(super) watch: usize, // how many of the last pivots `per_last` looks at
    inv: Vec<f64>,
}

pub const LAST: usize = 3; // see `Turn`

/// The order of elimination a frozen circuit was written with: (row, column), the first `ahead` of them by `reduce`.
#[derive(Clone, Copy)]
pub struct Order {
    pub ahead: usize,
    pub pivots: &'static [[u16; 2]],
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
    /// `moving` = the entries that change from pass to pass. Rows and columns without any are eliminated first: see `reduce`.
    /// `tips` = the row and column to leave for the very last: a node whose state can cease to exist, see `Turn`.
    /// `order` = the one to use, if it works for these values too.
    pub fn plan(n: usize, a: &[f64], pattern: &[bool], moving: &[bool], order: Option<Order>, tips: Option<usize>) -> Result<Sparse, usize> {
        let (mut a, mut fill) = (a.to_vec(), pattern.to_vec());
        let (mut rows, mut cols): (Vec<usize>, Vec<usize>) = ((0..n).collect(), (0..n).collect());
        let told = order.filter(|o| o.pivots.len() == n);
        let (whole, mut order) = (a.clone(), Vec::new());
        let (still_row, still_col): (Vec<bool>, Vec<bool>) = (0..n).map(|i| ((0..n).all(|j| !moving[i * n + j]), (0..n).all(|j| !moving[j * n + i]))).unzip();
        // how many pivots each row and column waits for: of equally cheap ones take the earliest, so that the processor can work on several
        let mut depth = vec![0usize; 2 * n];
        let mut ahead = None; // how many pivots `reduce` does
                while !rows.is_empty() {
            if told.is_some_and(|o| o.ahead == order.len()) && ahead.is_none() {
                ahead = Some(order.len());
            }
            // rows and columns have very different scales (amps, volts): judge a pivot within its row and its column
            let count = |r: usize, c: usize| {
                let nr = cols.iter().filter(|&&j| fill[r * n + j]).count() - 1;
                let nc = rows.iter().filter(|&&i| fill[i * n + c]).count() - 1;
                nr * nc
            };
            let mut best: Option<((usize, usize), f64, usize, usize)> = None;
            if let Some([r, c]) = told.map(|o| o.pivots[order.len()].map(usize::from)) {
                let big = cols.iter().map(|&j| a[r * n + j].abs()).fold(0.0, f64::max);
                if !(a[r * n + c].abs() >= 1e-3 * big && big > 0.0) || ahead.is_none() && !(still_row[r] && still_col[c]) {
                    return Self::plan(n, &whole, pattern, moving, None, tips);
                }
                best = Some(((0, 0), 0.0, r, c));
            }
            let kept = |i: usize| Some(i) == tips && rows.len() > 1;
            for &r in rows.iter().filter(|r| told.is_none() && !kept(**r)) {
                let big = cols.iter().map(|&j| a[r * n + j].abs()).fold(0.0, f64::max);
                for &c in cols.iter().filter(|c| !kept(**c) && (ahead.is_some() || still_row[r] && still_col[**c])) {
                    let x = a[r * n + c].abs();
                    if big == 0.0 || x < 1e-2 * big {
                        continue;
                    }
                    let key = ((count(r, c), depth[r].max(depth[n + c])), -x / big);
                    if best.is_none_or(|b| key.0 < b.0 || (key.0 == b.0 && key.1 < b.1)) {
                        best = Some((key.0, key.1, r, c));
                    }
                }
            }
            // too much fill is not worth it: leave those for the second round
            let Some((_, _, r, c)) = best.filter(|b| ahead.is_some() || b.0.0 <= 12) else {
                if ahead.is_some() {
                    return Err(rows[0]);
                }
                ahead = Some(order.len());
                continue;
            };
            let after = depth[r].max(depth[n + c]) + 1;
            for i in rows.iter().filter(|i| fill[*i * n + c]).copied().chain(cols.iter().filter(|j| fill[r * n + *j]).map(|j| n + j)) {
                depth[i] = depth[i].max(after);
            }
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
        // what is left after `reduce` gets the last places, so that it lies together
        let (mut late_row, mut late_col) = (vec![true; n], vec![true; n]);
        for &(r, c) in &order[..ahead.unwrap_or(n)] {
            (late_row[r], late_col[c]) = (false, false);
        }
        let mut used = 0;
        let mut slot = vec![usize::MAX; n * n];
        let mut tail = 0;
        for late in [false, true] {
            tail = used;
            for i in (0..n * n).filter(|i| fill[*i] && (late_row[i / n] && late_col[i % n]) == late) {
                slot[i] = used;
                used += 1;
            }
        }
        slot.iter_mut().filter(|s| **s == usize::MAX).for_each(|s| *s = used);
        let at = |r: usize, c: usize| slot[r * n + c];
        let pivots: Vec<Pivot> = order.iter().enumerate().map(|(k, &(r, c))| {
            let right: Vec<(usize, usize)> = order[k + 1..].iter().filter(|o| fill[r * n + o.1]).map(|o| (at(r, o.1), o.1)).collect();
            let below = order[k + 1..].iter().filter(|o| fill[o.0 * n + c]).map(|o| {
                (o.0, at(o.0, c), right.iter().map(|&(s, j)| (at(o.0, j), s)).collect())
            }).collect();
            Pivot { row: r, col: c, at: at(r, c), below, right }
        }).collect();
        let u = |x: usize| x as u32;
        let done = &pivots[..ahead.unwrap_or(order.len())];
        let skip = [done.iter().map(|p| p.below.len()).sum(), done.iter().map(|p| p.below.len() * p.right.len()).sum(), done.iter().map(|p| p.right.len()).sum()];
        let heads = pivots.iter().map(|p: &Pivot| [u(p.row), u(p.col), u(p.at), u(p.below.len()), u(p.right.len())]).collect();
        let below = pivots.iter().flat_map(|p| p.below.iter().map(|b| [u(b.0), u(b.1)])).collect();
        let targets = pivots.iter().flat_map(|p| p.below.iter().flat_map(|b| b.2.iter().map(|t| u(t.0)))).collect();
        let right = pivots.iter().flat_map(|p| p.right.iter().map(|r| [u(r.0), u(r.1)])).collect();
        Ok(Sparse { tail, ahead: ahead.unwrap_or(order.len()), n, slot, used, skip, heads, below, targets, right, watch: if tips.is_some() { 1 } else { LAST }, inv: vec![0.0; n] })
    }

    pub fn at(&self, row: usize, col: usize) -> usize {
        self.slot[row * self.n + col]
    }

    /// Multiply-adds per solve, for comparing circuits.
    pub fn cost(&self) -> usize {
        self.heads.iter().enumerate().map(|(k, h)| (if k < self.ahead { h[3] } else { h[3] * (h[4] + 2) } + h[4] + 1) as usize).sum()
    }

    /// Eliminates the unknowns that touch nothing moving, in place. Then add the moving parts and `solve`, as often as needed.
    pub fn reduce(&mut self, w: &mut [f64]) -> bool {
        self.eliminate(w, 0..self.ahead)
    }

    fn eliminate(&mut self, w: &mut [f64], which: std::ops::Range<usize>) -> bool {
        assert!(w.len() == self.used + 1);
        let [b, t, r] = if which.start == 0 { [0; 3] } else { self.skip };
        let (mut below, mut targets, mut right) = (&self.below[b..], &self.targets[t..], &self.right[r..]);
        for (&[_, _, at, nb, nr], inv) in self.heads[which.clone()].iter().zip(&mut self.inv[which]) {
            let p = w[at as usize];
            if !(p.abs() > 1e-18) {
                return false;
            }
            *inv = 1.0 / p;
            let (rs, rest) = right.split_at(nr as usize);
            right = rest;
            let (bs, rest) = below.split_at(nb as usize);
            below = rest;
            for &[_, at] in bs {
                let (ts, rest) = targets.split_at(rs.len());
                targets = rest;
                let f = w[at as usize] * *inv;
                w[at as usize] = f; // kept for the right-hand side
                for (&t, &[s, _]) in ts.iter().zip(rs) {
                    // SAFETY: `plan` only hands out slots up to `used`, and `w` has used + 1 entries
                    unsafe { *w.get_unchecked_mut(t as usize) -= f * *w.get_unchecked(s as usize) };
                }
            }
        }
        true
    }

    /// What `reduce` leaves outside of `w`.
    pub fn reduced(&mut self) -> &mut [f64] {
        &mut self.inv[..self.ahead]
    }

    /// One over the product of the last `watch` pivots of the latest `solve`.
    pub fn per_last(&self) -> f64 {
        self.inv[self.n.saturating_sub(self.watch)..].iter().product()
    }

    /// Solves a x = b for an `a` that went through `reduce`; `a` and `b` are used up. False if a pivot vanished: the caller then
    /// uses `dense`.
    pub fn solve(&mut self, w: &mut [f64], b: &mut [f64], x: &mut [f64]) -> bool {
        assert!(b.len() == self.n && x.len() == self.n);
        if !self.eliminate(w, self.ahead..self.n) {
            return false;
        }
        let mut below = &self.below[..];
        for &[row, _, _, nb, _] in &self.heads {
            let (bs, rest) = below.split_at(nb as usize);
            below = rest;
            let br = b[row as usize];
            for &[r, at] in bs {
                b[r as usize] -= w[at as usize] * br;
            }
        }
        let mut end = self.right.len();
        for (&[row, col, _, _, nr], inv) in self.heads.iter().zip(&self.inv).rev() {
            let rs = &self.right[end - nr as usize..end];
            end -= nr as usize;
            let s: f64 = rs.iter().map(|&[a, j]| w[a as usize] * x[j as usize]).sum();
            x[col as usize] = (b[row as usize] - s) * inv;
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
