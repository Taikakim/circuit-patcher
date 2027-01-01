//! Circuits whose wiring is code (`freeze` writes it), and what that code is made of.
use super::*;

mod paired_ladder;
mod paired_ladder_draft;
mod sh101_lfo_draft;
mod basspp;
mod chip_vco;
mod chip_vcf;
mod acid_filter;
mod filtdist;
mod fuzz4;
mod monotropa;
mod opdist;
mod gritty_multi;
mod metalizer;
mod ladder;
mod growler_parts;
mod growler_euro;
mod precision_adsr;
mod punchy_filter;
mod synthex_vcf;
mod tube_vca;
mod tube_vcf;
mod tube_vco;
mod tubebox;
mod acid_bassline;
mod west_folder;
mod prism;
mod vco555;
mod gritty_twin;
mod echo3005;
mod rackdelay;
mod tapeecho;
mod tapedeck;
mod tapeloop;

mod jp8_vcf;
mod sh101_vco;
mod sh101_vcf;
mod sh101_env;
mod arp2600_env;
mod arp2600_vca;
mod arp2600_vca_draft;
mod vintage_vca;
mod jp8_vcf_draft;
mod sh101_vcf_draft;
mod vintage_vca_draft;
mod jp8_vcf_hq;
mod sh101_vcf_hq;
mod vintage_vca_hq;
mod sh101_lfo;
mod arp2600_vco;

mod jp4_vco;
mod jp8_vco;
mod echo3205;
mod resonators;
mod lowpass_gate;
mod buzzy_filter;
mod ringmod;
mod trisine;
mod diode_chain;
mod vactrol_vcf;
mod wavefolder;
mod brass_filter;

pub(super) use lanes::{F64x2, F64x4, F64x8, Lanes};
use crate::circuit::lu::Order;

pub(super) type Pass<const W: usize> = unsafe fn(&mut Bank<W>, &[f64]) -> [bool; W];
/// For AVX2, for AVX-512
pub(super) type Codes<const W: usize> = [Option<Pass<W>>; 2];
/// How many numbers the lists of transistors, diodes and op-amps are worked through at a time.
const fn group(w: usize) -> usize {
    if w == 8 { 8 } else { 4 }
}

macro_rules! table {
    ($($kind:ident)*) => {
        /// The code for a wiring, if there is any: compiled for processors with AVX2, and for those with AVX-512 too, which have twice as many
        /// registers as well. Eight lanes need the latter.
        pub(super) fn find<L: Lanes, const W: usize>(fingerprint: u64) -> Codes<W> {
            assert_eq!(L::W, W);
            match fingerprint {
                $($kind::FINGERPRINT => {
                    /// # Safety
                    /// The processor has AVX2 and FMA, or is an ARM, and `b` belongs to a circuit with this fingerprint.
                    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma"))]
                    unsafe fn narrow<L: Lanes, const W: usize>(b: &mut Bank<W>, inputs: &[f64]) -> [bool; W] {
                        $kind::pass::<L, W>(b, inputs)
                    }
                    /// # Safety
                    /// As `narrow`, and AVX-512 F, DQ and VL.
                    #[cfg(target_arch = "x86_64")]
                    #[target_feature(enable = "avx512f,avx512dq,avx512vl,avx2,fma")]
                    unsafe fn wide<L: Lanes, const W: usize>(b: &mut Bank<W>, inputs: &[f64]) -> [bool; W] {
                        $kind::pass::<L, W>(b, inputs)
                    }
                    #[cfg(target_arch = "x86_64")]
                    let wide = Some(wide::<L, W> as Pass<W>);
                    #[cfg(not(target_arch = "x86_64"))]
                    let wide = None;
                    [if W < 8 { Some(narrow::<L, W>) } else { None }, wide]
                })*
                _ => [None; 2],
            }
        }
        /// The order of elimination that code was written for.
        pub(in crate::circuit) fn order(kind: &str) -> Option<Order> {
            match kind {
                $(stringify!($kind) => Some($kind::ORDER),)*
                _ => None,
            }
        }
    };
}
table!(arp2600_env jp4_vco tube_vca tube_vcf tube_vco tubebox synthex_vcf tapedeck tapeloop arp2600_vca_draft paired_ladder_draft sh101_lfo_draft arp2600_vca arp2600_vco jp8_vcf_draft sh101_vcf_draft vintage_vca_draft jp8_vcf_hq sh101_vcf_hq vintage_vca_hq vintage_vca sh101_env sh101_lfo sh101_vco sh101_vcf jp8_vcf jp8_vco tapeecho rackdelay echo3005 echo3205 vco555 buzzy_filter resonators lowpass_gate gritty_twin ringmod west_folder prism trisine chip_vcf metalizer precision_adsr punchy_filter paired_ladder basspp chip_vco filtdist acid_filter fuzz4 monotropa ladder gritty_multi opdist growler_parts growler_euro diode_chain acid_bassline vactrol_vcf wavefolder brass_filter);

/// A list of `L`s inside a bank.
#[derive(Clone, Copy)]
struct At<L>(*mut f64, std::marker::PhantomData<L>);
impl<L: Lanes> At<L> {
    #[inline(always)]
    unsafe fn at(self, i: usize) -> *mut f64 {
        self.0.add(i * L::W)
    }
}
#[inline(always)]
unsafe fn g<L: Lanes>(list: At<L>, i: usize) -> L {
    L::load(list.at(i))
}
#[inline(always)]
unsafe fn p<L: Lanes>(list: At<L>, i: usize, x: L) {
    x.store(list.at(i))
}

struct Places<L> {
    knobs: At<L>,
    v: At<L>, // the trial
    was: At<L>,
    old: At<L>,
    ic: At<L>,
    ic_t: At<L>,
    k: At<L>,
    chip: At<L>,
    extra: At<L>,
    base: At<L>,
    inv: At<L>,
    per_last: At<L>,
    x: At<L>,
    last: At<L>,
    new: At<L>,
    amp: *const OpampV,
    amp_in: [At<L>; 2],
    amp_out: [At<L>; 3],
    norton_in: [At<L>; 4],
    norton_out: [At<L>; 4 + NORTON.len()],
    q0: At<L>,
    q1: At<L>,
    q2: At<L>,
    q3: At<L>,
    q4: At<L>,
    q5: At<L>,
    di: At<L>,
    dg: At<L>,
}
impl<L: Lanes> Places<L> {
    #[inline(always)]
    fn of<const W: usize>(b: &mut Bank<W>) -> Self {
        let at = |x: *mut f64| At(x, std::marker::PhantomData);
        let list = |l: &mut List<W>| at(l.room.as_mut_ptr().cast());
        let [q0, q1, q2, q3, q4, q5] = &mut b.flat.out;
        Places {
            knobs: list(&mut b.knobs), v: list(&mut b.t), was: list(&mut b.v), old: list(&mut b.old), ic: list(&mut b.ic), ic_t: list(&mut b.ic_t), k: list(&mut b.k), chip: list(&mut b.chip_src), extra: list(&mut b.extra), base: list(&mut b.base),
            inv: list(&mut b.inv), per_last: at(b.per_last.0.as_mut_ptr()), x: list(&mut b.x), last: list(&mut b.lim), new: list(&mut b.new), amp: b.opamps.as_ptr(),
            amp_in: b.amp_in.each_mut().map(list), amp_out: b.amp_out.each_mut().map(list), norton_in: b.norton_in.each_mut().map(list), norton_out: b.norton_out.each_mut().map(list),
            q0: at(q0.as_mut_ptr()), q1: at(q1.as_mut_ptr()), q2: at(q2.as_mut_ptr()), q3: at(q3.as_mut_ptr()), q4: at(q4.as_mut_ptr()), q5: at(q5.as_mut_ptr()), di: list(&mut b.di), dg: list(&mut b.dg),
        }
    }
}

/// Never start far up a junction's exponential: coming down again takes one V_T per pass.
#[inline(always)]
fn first_guess<const W: usize>(b: &mut Bank<W>, junctions: usize) {
    let n = junctions * W;
    for (last, crit) in flat(&mut b.lim)[..n].iter_mut().zip(&b.crit[..n]) {
        *last = if *last < *crit { *last } else { *crit };
    }
}

/// From the junction voltages in `new`: hold back those that ran too far, then currents and slopes of all transistors and diodes.
#[inline(always)]
fn junctions<const W: usize>(b: &mut Bank<W>, nb: usize, nd: usize, open: &[bool; W], held: &mut [bool; W]) {
    let n = (2 * nb + nd) * W;
    if n == 0 {
        return;
    }
    let (last, new, crit, vt) = (&mut flat(&mut b.lim)[..n], &flat(&mut b.new)[..n], &b.crit[..n], &b.vt[..n]);
    let mut far = 0u64;
    for i in 0..n {
        far += ((new[i] > crit[i]) & ((new[i] - last[i]).abs() > 2.0 * vt[i])) as u64;
    }
    if far == 0 && *open == [true; W] {
        last.copy_from_slice(new);
    } else {
        for i in (0..n).filter(|i| open[i % W]) {
            held[i % W] |= limit(&mut last[i], new[i], vt[i], crit[i]);
        }
    }
    // SAFETY: see there; a bank of eight only runs this code with AVX-512
    unsafe { if group(W) == 8 { currents::<F64x8, W>(b, nb, nd) } else { currents::<F64x4, W>(b, nb, nd) } }
}
/// # Safety
/// Lists are rounded up to whole groups of eight numbers and `nb` is a multiple of four, so reading and writing in groups stays inside.
#[inline(always)]
unsafe fn currents<G: Lanes, const W: usize>(b: &mut Bank<W>, nb: usize, nd: usize) {
    let c = G::all;
    let last = flat(&mut b.lim).as_ptr();
    let q = &mut b.flat;
    let one = c(1.0);
    // `Flat::work_out`
    for i in (0..nb * W).step_by(G::W) {
        let get = |list: &[f64]| G::load(list.as_ptr().add(i));
        let (vbe, vbc) = (G::load(last.add(i)), G::load(last.add(nb * W + i)));
        let (is, br, ikf, vaf, ise, leak, gain, sign) = (get(&q.is), get(&q.br), get(&q.ikf), get(&q.vaf), get(&q.ise), get(&q.leak), get(&q.gain), get(&q.sign));
        let (ef, er, el) = (is * (vbe * c(1.0 / VT)).exp(), is * (vbc * c(1.0 / VT)).exp(), ise * (vbe * leak).exp());
        let (fi, fg) = ((ef - is).more(vbe, c(GMIN)), c(GMIN).more(ef, c(1.0 / VT)));
        let (ri, rg) = ((er - is).more(vbc, c(GMIN)), c(GMIN).more(er, c(1.0 / VT)));
        let (li, lg) = (el - ise, el * leak);
        let root = one.more(c(4.0) * fi, ikf).most(c(1e-12)).sqrt();
        let early = one.less(vbc, vaf);
        // one division for both 1 / early and 1 / root
        let both = one / (early * root);
        let q1 = both * root;
        let qb = q1 * (one + root) * c(0.5);
        let (qb_be, qb_bc) = (q1 * fg * ikf * (both * early), q1 * qb * vaf);
        let per = one / qb;
        let it = (fi - ri) * per;
        let (gce, gcc) = (fg.less(it, qb_be) * per, (-rg).less(it, qb_bc).times_less(per, rg * br));
        let (gbe, gbc) = (lg.more(fg, gain), rg * br);
        let ic = it.less(ri, br).less(gce, vbe).less(gcc, vbc) * sign;
        let ib = li.more(fi, gain).more(ri, br).less(gbe, vbe).less(gbc, vbc) * sign;
        for (list, x) in q.out.iter_mut().zip([ic, ib, gce, gcc, gbe, gbc]) {
            x.store(list.as_mut_ptr().add(i));
        }
    }
    let (di, dg) = (flat(&mut b.di).as_mut_ptr(), flat(&mut b.dg).as_mut_ptr());
    for i in (0..nd * W).step_by(G::W) {
        let (u, is, per) = (G::load(last.add(2 * nb * W + i)), G::load(b.diode_is.as_ptr().add(i)), G::load(b.diode_per.as_ptr().add(i)));
        let e = is * (u * per).exp();
        let g = c(GMIN).more(e, per);
        (e - is).more(u, c(GMIN)).less(g, u).store(di.add(i));
        g.store(dg.add(i));
    }
}

/// All lanes still open: moved by less than `tol`, nothing held back, no nonsense?
#[inline(always)]
fn settled<L: Lanes, const W: usize>(most: L, sum: L, tol: f64, open: &[bool; W], held: &[bool; W]) -> bool {
    let (mut m, mut s) = ([0.0; W], [0.0; W]);
    // SAFETY: L::W = W, see `find`
    unsafe {
        most.store(m.as_mut_ptr());
        sum.store(s.as_mut_ptr());
    }
    (0..W).all(|l| !open[l] | (m[l] < tol) & !held[l] & s[l].is_finite())
}

/// Op-amps side by side, a `group` of each kind at a time: gain, input stage's current, slope, the most its inner node takes,
/// clamp's voltage: mean of both stops, and how much further the upper one lies than that.
const KINDS: usize = 6;
pub(super) fn amplifier_numbers<const W: usize>(amps: &[OpampV], h: f64) -> Vec<f64> {
    let many = group(W);
    let n = (amps.len() * W).next_multiple_of(many);
    let mut x = vec![0.0; KINDS * n];
    for i in 0..n {
        let of = amps.get(i / W).map(|o| &o.k);
        let all = of.map_or([0.0, 0.0, 0.0, f64::INFINITY, 0.0, 0.0], |k| [k.gm / k.imax, k.imax, k.gm, k.top.min(k.low) * (k.cc / h + k.gm / k.a0), 0.5 * (k.top + k.low), 0.5 * (k.top - k.low)]);
        (0..KINDS).for_each(|k| x[(i / many * KINDS + k) * many + i % many] = all[k]);
    }
    x
}
#[inline(always)]
unsafe fn first_amplifiers<const W: usize>(b: &mut Bank<W>, n: usize) {
    if group(W) == 8 { first_amplifiers_by::<F64x8, W>(b, n) } else { first_amplifiers_by::<F64x4, W>(b, n) }
}
/// # Safety
/// As its caller.
#[inline(always)]
unsafe fn first_amplifiers_by<G: Lanes, const W: usize>(b: &mut Bank<W>, n: usize) {
    for (i, p, flip) in &b.flips {
        b.push[*i] = b.v[*p].map(|v| if v < *flip { 60.0 } else { 0.0 }) + b.hiss[*i];
    }
    let (d, last, push) = (flat(&mut b.amp_in[0]).as_ptr(), flat(&mut b.lim_amp).as_mut_ptr(), flat(&mut b.push).as_ptr());
    for i in (0..n * W).step_by(G::W) {
        ((G::load(d.add(i)) + G::load(push.add(i))) * G::load(b.amps.as_ptr().add(i * KINDS))).store(last.add(i));
    }
}
/// Every op-amp's input stage as a straight line. In: input voltage, and what the inner node remembers. Out: current at 0 V input with the
/// clamp's share, slope, slope of the clamp.
/// # Safety
/// Lists are rounded up to whole groups of eight numbers, so reading and writing in fours stays inside.
#[inline(always)]
unsafe fn amplifiers<const W: usize>(b: &mut Bank<W>, n: usize, h: f64, open: &[bool; W], held: &mut [bool; W]) {
    if group(W) == 8 { amplifiers_by::<F64x8, W>(b, n, h, open, held) } else { amplifiers_by::<F64x4, W>(b, n, h, open, held) }
}
/// # Safety
/// As its caller.
#[inline(always)]
unsafe fn amplifiers_by<G: Lanes, const W: usize>(b: &mut Bank<W>, n: usize, h: f64, open: &[bool; W], held: &mut [bool; W]) {
    let c = G::all;
    let [d, keep] = [0, 1].map(|k| flat(&mut b.amp_in[k]).as_ptr());
    let [out, slope, clamp] = [0, 1, 2].map(|k| flat(&mut b.amp_out[k]).as_mut_ptr());
    let last_at = flat(&mut b.lim_amp).as_mut_ptr();
    let push = flat(&mut b.push).as_ptr();
    let may = G::each(|l| open[l % W] as u8 as f64);
    for i in (0..n * W).step_by(G::W) {
        let [gain, imax, gm, most_in, mean, more] = [0, 1, 2, 3, 4, 5].map(|k| G::load(b.amps.as_ptr().add(i * KINDS + G::W * k)));
        let (d, keep, last) = (G::load(d.add(i)) + G::load(push.add(i)), G::load(keep.add(i)), G::load(last_at.add(i)));
        let u = may.pick(d * gain, last);
        // `aim`, where the inner node cannot reach a stop whatever the input does
        let far = not_above(c(2.0), last.abs()).pick(c(0.0), not_above(u.abs(), c(2.0)).pick(c(0.0), c(1.0)));
        let cross = not_above(last.abs(), c(1.0)).pick(c(0.0), not_above(c(0.0), last * u).pick(c(0.0), c(1.0)));
        let mut at = cross.pick(c(0.0), far.pick(u.most(c(-2.0)).least(c(2.0)), u));
        let mut stop = c(0.0);
        let near = not_above(most_in, keep.abs() + imax);
        if near.any() {
            let (mut a, mut s) = ([0.0; 8], [0.0; 8]);
            at.store(a.as_mut_ptr());
            for l in (0..G::W).filter(|l| i + l < n * W) {
                (a[l], s[l]) = aim(&b.opamps[(i + l) / W].k, h, keep.lane(l), last.lane(l), u.lane(l));
            }
            (at, stop) = (G::load(a.as_ptr()), G::load(s.as_ptr()));
        }
        let moved = (at - u).abs();
        if moved.any() {
            (0..G::W).for_each(|l| held[l % W] |= moved.lane(l) > 0.0);
        }
        at.store(last_at.add(i));
        let t = at.tanh();
        let s = c(1.0).less(t, t).most(c(LEAST_SLOPE));
        let g = s * gm;
        ((t * imax).more(g, d).less(s * imax, at) + c(1e-2) * (stop * mean + stop.abs() * more)).store(out.add(i));
        g.store(slope.add(i));
        (stop.abs() * c(1e-2)).store(clamp.add(i));
    }
}

/// All LM3900s' supply sides, see `norton`.
/// # Safety
/// As `amplifiers`.
#[inline(always)]
unsafe fn nortons<const W: usize>(b: &mut Bank<W>, n: usize) {
    if group(W) == 8 { nortons_by::<F64x8, W>(b, n) } else { nortons_by::<F64x4, W>(b, n) }
}
/// # Safety
/// As its caller.
#[inline(always)]
unsafe fn nortons_by<G: Lanes, const W: usize>(b: &mut Bank<W>, n: usize) {
    for i in (0..n * W).step_by(G::W) {
        let (y, g) = norton_lanes([0, 1, 2, 3].map(|k| G::load(flat(&mut b.norton_in[k]).as_ptr().add(i))));
        for (x, to) in y.iter().chain(&g).zip(&mut b.norton_out) {
            x.store(flat(to).as_mut_ptr().add(i));
        }
    }
}

/// `norton` for all lanes
#[inline(always)]
fn norton_lanes<L: Lanes>([x, o, top, ground]: [L; 4]) -> ([L; 4], [L; NORTON.len()]) {
    let one = L::all(1.0);
    let zero = L::all(0.0);
    let tanh = |x: L| {
        let t = x.tanh();
        (t, one.less(t, t))
    };
    let (load, dl) = tanh((top - L::all(0.8) - x) * L::all(1.0 / 0.2));
    let (load, dl) = (L::all(4e-6) * load, L::all(4e-6 / 0.2) * dl);
    let u = (x - o) * L::all(1.0 / 0.05);
    let e = least(u, zero).exp();
    let (y, dy) = (L::all(1.3e-3) * (e + most(u, zero)), L::all(1.3e-3 / 0.05) * not_above(u, zero).pick(e, one));
    let left = most(top - o, zero);
    let (s, ds) = tanh(left * L::all(1.0 / 0.2));
    let ds = not_above(top, o).pick(zero, ds * L::all(1.0 / 0.2));
    let (up, ux, ut) = (y * s, dy * s, y * ds);
    let uo = -ux - ut;
    let (down, dd) = tanh((o - ground) * L::all(1.0 / 0.1));
    let (down, dd) = (L::all(1.3e-3) * down, L::all(1.3e-3 / 0.1) * dd);
    ([-load, down - up, load + up, -down], [dl, -dl, -ux, dd - uo, -ut, -dd, ux - dl, uo, dl + ut, -dd, dd])
}

#[inline(always)]
fn least<L: Lanes>(a: L, b: L) -> L {
    a.least(b)
}
#[inline(always)]
fn most<L: Lanes>(a: L, b: L) -> L {
    a.most(b)
}
/// 1 where a <= b, else 0
#[inline(always)]
fn not_above<L: Lanes>(a: L, b: L) -> L {
    a.not_above(b)
}

mod lanes {
    use super::super::super::exp_one;
    #[cfg(target_arch = "aarch64")]
    use std::arch::aarch64::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;
    use std::ops::{Add, Div, Mul, Neg, Sub};

    #[allow(dead_code)] // some are there for formulas no circuit uses yet
    /// One number per voice, in the processor's registers. Only for code that runs with AVX2 and FMA, and `F64x8` with AVX-512; on an ARM always.
    pub trait Lanes: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> {
        const W: usize;
        fn all(x: f64) -> Self;
        unsafe fn load(p: *const f64) -> Self;
        unsafe fn store(self, p: *mut f64);
        /// self + a b
        fn more(self, a: Self, b: Self) -> Self;
        /// self - a b
        fn less(self, a: Self, b: Self) -> Self;
        /// self a - b
        fn times_less(self, a: Self, b: Self) -> Self;
        fn least(self, o: Self) -> Self;
        fn most(self, o: Self) -> Self;
        fn not_above(self, o: Self) -> Self;
        /// `a` where self > 0, else `b`
        fn pick(self, a: Self, b: Self) -> Self;
        fn abs(self) -> Self;
        fn sqrt(self) -> Self;
        fn exp(self) -> Self;
        /// `expr::omega`, a table: looked up for one voice after the other
        #[inline(always)]
        fn omega(self) -> Self {
            self.one_by_one(self, |x, _| super::super::super::expr::omega(x))
        }
        /// m and e of m 2^e, m from 0.707 to 1.414. For numbers above 1e-300.
        fn halves(self) -> (Self, Self);
        /// As exact as `exp`: 2 atanh((m - 1) / (m + 1)) as a series, cut where it no longer counts.
        #[inline(always)]
        fn ln(self) -> Self {
            let c = Self::all;
            let (m, e) = self.most(c(1e-300)).halves();
            let f = (m - c(1.0)) / (m + c(1.0));
            let s = f * f;
            let mut p = c(2.0 / 21.0);
            for n in [19.0, 17.0, 15.0, 13.0, 11.0, 9.0, 7.0, 5.0, 3.0] {
                p = c(2.0 / n).more(p, s);
            }
            let small = (e * c(1.90821492927058770002e-10)).more(p * s, f).more(f, c(2.0));
            small.more(e, c(6.93147180369123816490e-01))
        }
        /// Four in a row; only the first `n` need to arrive.
        #[inline(always)]
        unsafe fn pack(p: *mut f64, x: [Self; 4], n: usize) {
            (0..n).for_each(|i| x[i].store(p.add(i * Self::W)));
        }

        #[inline(always)]
        fn each(f: impl Fn(usize) -> f64) -> Self {
            let mut x = [0.0; 8];
            (0..Self::W).for_each(|l| x[l] = f(l));
            // SAFETY: at most eight lanes
            unsafe { Self::load(x.as_ptr()) }
        }
        #[inline(always)]
        fn one_by_one(self, o: Self, f: impl Fn(f64, f64) -> f64) -> Self {
            let (mut x, mut y) = ([0.0; 8], [0.0; 8]);
            // SAFETY: at most eight lanes
            unsafe {
                self.store(x.as_mut_ptr());
                o.store(y.as_mut_ptr());
            }
            Self::each(|l| f(x[l], y[l]))
        }
        /// 2 self - o
        #[inline(always)]
        fn twice_less(self, o: Self) -> Self {
            self.times_less(Self::all(2.0), o)
        }
        #[inline(always)]
        fn tanh(self) -> Self {
            let e = (self.most(Self::all(-20.0)).least(Self::all(20.0)) * Self::all(2.0)).exp();
            (e - Self::all(1.0)) / (e + Self::all(1.0))
        }
        /// Is any of them above 0?
        #[inline(always)]
        fn any(self) -> bool {
            (0..Self::W).any(|l| self.lane(l) > 0.0)
        }
        #[inline(always)]
        fn lane(self, l: usize) -> f64 {
            let mut x = [0.0; 8];
            // SAFETY: at most eight lanes
            unsafe { self.store(x.as_mut_ptr()) };
            x[l]
        }
        #[inline(always)]
        fn cap(self) -> Self {
            self.least(Self::all(200.0))
        }
        #[inline(always)]
        fn within200(self) -> Self {
            self.most(Self::all(-200.0)).least(Self::all(200.0))
        }
        #[inline(always)]
        fn root(self) -> Self {
            self.most(Self::all(0.0)).sqrt()
        }
        #[inline(always)]
        fn tiny(self) -> Self {
            self.most(Self::all(1e-30))
        }
        #[inline(always)]
        fn signum(self) -> Self {
            self.one_by_one(self, |a, _| a.signum())
        }
        #[inline(always)]
        fn pow(self, o: Self) -> Self {
            if self.not_above(Self::all(0.0)).any() {
                return self.one_by_one(o, f64::powf); // 0, or whole powers of negative numbers
            }
            (self.ln() * o).exp()
        }
        #[inline(always)]
        fn ln_or_0(self) -> Self {
            self.one_by_one(self, |a, _| if a > 0.0 { a.ln() } else { 0.0 })
        }
    }

    /// 1.0 as bits, and what carries into the exponent from sqrt(2) on
    const ONE: u64 = 1023 << 52;
    const TO_HALVES: u64 = ONE - 0x3FE6_A09E_667F_3BCD;

    impl Lanes for f64 {
        const W: usize = 1;
        #[inline(always)]
        fn all(x: f64) -> f64 { x }
        #[inline(always)]
        unsafe fn load(p: *const f64) -> f64 { *p }
        #[inline(always)]
        unsafe fn store(self, p: *mut f64) { *p = self }
        #[inline(always)]
        fn more(self, a: f64, b: f64) -> f64 { a.mul_add(b, self) }
        #[inline(always)]
        fn less(self, a: f64, b: f64) -> f64 { (-a).mul_add(b, self) }
        #[inline(always)]
        fn times_less(self, a: f64, b: f64) -> f64 { self.mul_add(a, -b) }
        #[inline(always)]
        fn least(self, o: f64) -> f64 { if self < o { self } else { o } }
        #[inline(always)]
        fn most(self, o: f64) -> f64 { if self > o { self } else { o } }
        #[inline(always)]
        fn not_above(self, o: f64) -> f64 { if self <= o { 1.0 } else { 0.0 } }
        #[inline(always)]
        fn pick(self, a: f64, b: f64) -> f64 { if self > 0.0 { a } else { b } }
        #[inline(always)]
        fn abs(self) -> f64 { f64::abs(self) }
        #[inline(always)]
        fn sqrt(self) -> f64 { f64::sqrt(self) }
        #[inline(always)]
        fn exp(self) -> f64 { exp_one(self) }
        // for a single number the standard library's tables are faster than the series
        #[inline(always)]
        fn ln(self) -> f64 { self.max(1e-300).ln() }
        #[inline(always)]
        fn pow(self, o: f64) -> f64 { self.powf(o) }
        #[inline(always)]
        fn halves(self) -> (f64, f64) {
            let up = self.to_bits().wrapping_add(TO_HALVES) >> 52;
            (f64::from_bits(self.to_bits().wrapping_add(ONE).wrapping_sub(up << 52)), up as f64 - 1023.0)
        }
        #[cfg(target_arch = "x86_64")]
        #[inline(always)]
        unsafe fn pack(p: *mut f64, [a, b, c, d]: [f64; 4], _: usize) { _mm256_storeu_pd(p, _mm256_setr_pd(a, b, c, d)) }
    }

    macro_rules! wide {
        ($name:ident $reg:ident $w:literal $set:ident $load:ident $store:ident $add:ident $sub:ident $mul:ident $div:ident $xor:ident $andnot:ident $max:ident $min:ident $sqrt:ident
         $fmadd:ident $fnmadd:ident $fmsub:ident $le:expr, $gt:expr, $blend:ident $and:ident $to_int:ident $from_int:ident $int_add:ident $int_set:ident $shift:ident $back:ident $int_sub:ident $any:ident) => {
            #[derive(Clone, Copy)]
            pub struct $name($reg);
            // SAFETY of all of these: `Lanes` is only used where AVX2 and FMA are there, and `F64x8` where AVX-512 is
            impl Add for $name { type Output = Self; #[inline(always)] fn add(self, o: Self) -> Self { unsafe { $name($add(self.0, o.0)) } } }
            impl Sub for $name { type Output = Self; #[inline(always)] fn sub(self, o: Self) -> Self { unsafe { $name($sub(self.0, o.0)) } } }
            impl Mul for $name { type Output = Self; #[inline(always)] fn mul(self, o: Self) -> Self { unsafe { $name($mul(self.0, o.0)) } } }
            impl Div for $name { type Output = Self; #[inline(always)] fn div(self, o: Self) -> Self { unsafe { $name($div(self.0, o.0)) } } }
            impl Neg for $name { type Output = Self; #[inline(always)] fn neg(self) -> Self { unsafe { $name($xor(self.0, $set(-0.0))) } } }
            impl Lanes for $name {
                const W: usize = $w;
                #[inline(always)]
                fn all(x: f64) -> Self { unsafe { $name($set(x)) } }
                #[inline(always)]
                unsafe fn load(p: *const f64) -> Self { $name($load(p)) }
                #[inline(always)]
                unsafe fn store(self, p: *mut f64) { $store(p, self.0) }
                #[inline(always)]
                fn more(self, a: Self, b: Self) -> Self { unsafe { $name($fmadd(a.0, b.0, self.0)) } }
                #[inline(always)]
                fn less(self, a: Self, b: Self) -> Self { unsafe { $name($fnmadd(a.0, b.0, self.0)) } }
                #[inline(always)]
                fn times_less(self, a: Self, b: Self) -> Self { unsafe { $name($fmsub(self.0, a.0, b.0)) } }
                #[inline(always)]
                fn least(self, o: Self) -> Self { unsafe { $name($min(self.0, o.0)) } }
                #[inline(always)]
                fn most(self, o: Self) -> Self { unsafe { $name($max(self.0, o.0)) } }
                #[inline(always)]
                fn not_above(self, o: Self) -> Self { unsafe { $name($and($le(self.0, o.0), $set(1.0))) } }
                #[inline(always)]
                fn pick(self, a: Self, b: Self) -> Self { unsafe { $name($blend(b.0, a.0, $gt(self.0, $set(0.0)))) } }
                #[inline(always)]
                fn abs(self) -> Self { unsafe { $name($andnot($set(-0.0), self.0)) } }
                #[inline(always)]
                fn sqrt(self) -> Self { unsafe { $name($sqrt(self.0)) } }
                #[inline(always)]
                fn any(self) -> bool { unsafe { $any(self.0) } }
                #[inline(always)]
                fn halves(self) -> (Self, Self) {
                    const BIG: f64 = 4503599627370496.0; // 2^52: a whole number in its last bits is read as that number
                    unsafe {
                        let x = $to_int(self.0);
                        let up = $back::<52>($int_add(x, $int_set(TO_HALVES as i64)));
                        let m = $int_sub($int_add(x, $int_set(ONE as i64)), $shift::<52>(up));
                        ($name($from_int(m)), $name($from_int($int_add(up, $int_set(BIG.to_bits() as i64)))) - Self::all(BIG + 1023.0))
                    }
                }
                /// As `exp_one`.
                #[inline(always)]
                fn exp(self) -> Self {
                    const ROUND: f64 = 6755399441055744.0;
                    let c = Self::all;
                    let x = self.least(c(700.0)).most(c(-700.0));
                    let t = c(ROUND).more(x, c(std::f64::consts::LOG2_E));
                    let k = t - c(ROUND);
                    let r = x.less(k, c(6.93147180369123816490e-01)).less(k, c(1.90821492927058770002e-10));
                    let mut p = c(1.0 / 39916800.0);
                    for f in [1.0 / 3628800.0, 1.0 / 362880.0, 1.0 / 40320.0, 1.0 / 5040.0, 1.0 / 720.0, 1.0 / 120.0, 1.0 / 24.0, 1.0 / 6.0, 0.5, 1.0, 1.0] {
                        p = c(f).more(p, r);
                    }
                    unsafe { p * $name($from_int($shift::<52>($int_add($to_int(t.0), $int_set(1023))))) }
                }
            }
        };
    }
    #[cfg(target_arch = "x86_64")]
    pub use x86::*;
    #[cfg(target_arch = "x86_64")]
    mod x86 {
        use super::*;
        #[inline(always)]
        unsafe fn above_0(x: __m256d) -> bool { _mm256_movemask_pd(_mm256_cmp_pd::<_CMP_GT_OQ>(x, _mm256_setzero_pd())) != 0 }
        #[inline(always)]
        unsafe fn above_0x2(x: __m128d) -> bool { _mm_movemask_pd(_mm_cmpgt_pd(x, _mm_setzero_pd())) != 0 }
        #[inline(always)]
        unsafe fn above_0x8(x: __m512d) -> bool { _mm512_cmp_pd_mask::<_CMP_GT_OQ>(x, _mm512_setzero_pd()) != 0 }
        // AVX-512 compares into a mask, not into a number
        #[inline(always)]
        unsafe fn blend8(b: __m512d, a: __m512d, m: __mmask8) -> __m512d { _mm512_mask_blend_pd(m, b, a) }
        #[inline(always)]
        unsafe fn and8(m: __mmask8, x: __m512d) -> __m512d { _mm512_maskz_mov_pd(m, x) }
        wide!(F64x4 __m256d 4 _mm256_set1_pd _mm256_loadu_pd _mm256_storeu_pd _mm256_add_pd _mm256_sub_pd _mm256_mul_pd _mm256_div_pd _mm256_xor_pd _mm256_andnot_pd _mm256_max_pd _mm256_min_pd _mm256_sqrt_pd
              _mm256_fmadd_pd _mm256_fnmadd_pd _mm256_fmsub_pd _mm256_cmp_pd::<_CMP_LE_OQ>, _mm256_cmp_pd::<_CMP_GT_OQ>, _mm256_blendv_pd _mm256_and_pd _mm256_castpd_si256 _mm256_castsi256_pd _mm256_add_epi64 _mm256_set1_epi64x _mm256_slli_epi64 _mm256_srli_epi64 _mm256_sub_epi64 above_0);
        wide!(F64x2 __m128d 2 _mm_set1_pd _mm_loadu_pd _mm_storeu_pd _mm_add_pd _mm_sub_pd _mm_mul_pd _mm_div_pd _mm_xor_pd _mm_andnot_pd _mm_max_pd _mm_min_pd _mm_sqrt_pd
              _mm_fmadd_pd _mm_fnmadd_pd _mm_fmsub_pd _mm_cmple_pd, _mm_cmpgt_pd, _mm_blendv_pd _mm_and_pd _mm_castpd_si128 _mm_castsi128_pd _mm_add_epi64 _mm_set1_epi64x _mm_slli_epi64 _mm_srli_epi64 _mm_sub_epi64 above_0x2);
        wide!(F64x8 __m512d 8 _mm512_set1_pd _mm512_loadu_pd _mm512_storeu_pd _mm512_add_pd _mm512_sub_pd _mm512_mul_pd _mm512_div_pd _mm512_xor_pd _mm512_andnot_pd _mm512_max_pd _mm512_min_pd _mm512_sqrt_pd
              _mm512_fmadd_pd _mm512_fnmadd_pd _mm512_fmsub_pd _mm512_cmp_pd_mask::<_CMP_LE_OQ>, _mm512_cmp_pd_mask::<_CMP_GT_OQ>, blend8 and8 _mm512_castpd_si512 _mm512_castsi512_pd _mm512_add_epi64 _mm512_set1_epi64 _mm512_slli_epi64 _mm512_srli_epi64 _mm512_sub_epi64 above_0x8);
    }

    #[cfg(target_arch = "aarch64")]
    pub use neon::*;
    #[cfg(target_arch = "aarch64")]
    mod neon {
        use super::*;
        // By the names and the order of arguments that `wide` expects, and with the same answers where a number is none (NaN).
        #[inline(always)]
        unsafe fn flip(x: float64x2_t, _: float64x2_t) -> float64x2_t { vnegq_f64(x) }
        #[inline(always)]
        unsafe fn unsigned(_: float64x2_t, x: float64x2_t) -> float64x2_t { vabsq_f64(x) }
        #[inline(always)]
        unsafe fn max(a: float64x2_t, b: float64x2_t) -> float64x2_t { vbslq_f64(vcgtq_f64(a, b), a, b) }
        #[inline(always)]
        unsafe fn min(a: float64x2_t, b: float64x2_t) -> float64x2_t { vbslq_f64(vcltq_f64(a, b), a, b) }
        #[inline(always)]
        unsafe fn mul_add(a: float64x2_t, b: float64x2_t, c: float64x2_t) -> float64x2_t { vfmaq_f64(c, a, b) }
        #[inline(always)]
        unsafe fn take_mul(a: float64x2_t, b: float64x2_t, c: float64x2_t) -> float64x2_t { vfmsq_f64(c, a, b) }
        #[inline(always)]
        unsafe fn mul_sub(a: float64x2_t, b: float64x2_t, c: float64x2_t) -> float64x2_t { vfmaq_f64(vnegq_f64(c), a, b) }
        #[inline(always)]
        unsafe fn blend(b: float64x2_t, a: float64x2_t, m: uint64x2_t) -> float64x2_t { vbslq_f64(m, a, b) }
        #[inline(always)]
        unsafe fn and(m: uint64x2_t, x: float64x2_t) -> float64x2_t { vreinterpretq_f64_u64(vandq_u64(m, vreinterpretq_u64_f64(x))) }
        #[inline(always)]
        unsafe fn back<const N: i32>(x: int64x2_t) -> int64x2_t { vreinterpretq_s64_u64(vshrq_n_u64::<N>(vreinterpretq_u64_s64(x))) }
        #[inline(always)]
        unsafe fn above_0(x: float64x2_t) -> bool {
            let m = vcgtzq_f64(x);
            vgetq_lane_u64::<0>(m) | vgetq_lane_u64::<1>(m) != 0
        }
        wide!(F64x2 float64x2_t 2 vdupq_n_f64 vld1q_f64 vst1q_f64 vaddq_f64 vsubq_f64 vmulq_f64 vdivq_f64 flip unsigned max min vsqrtq_f64
              mul_add take_mul mul_sub vcleq_f64, vcgtq_f64, blend and vreinterpretq_s64_f64 vreinterpretq_f64_s64 vaddq_s64 vdupq_n_s64 vshlq_n_s64 back vsubq_s64 above_0);

        /// Twice as many: two registers.
        #[derive(Clone, Copy)]
        pub struct Pair<L>(L, L);
        pub type F64x4 = Pair<F64x2>;
        pub type F64x8 = Pair<F64x4>;
        impl<L: Lanes> Add for Pair<L> { type Output = Self; #[inline(always)] fn add(self, o: Self) -> Self { Pair(self.0 + o.0, self.1 + o.1) } }
        impl<L: Lanes> Sub for Pair<L> { type Output = Self; #[inline(always)] fn sub(self, o: Self) -> Self { Pair(self.0 - o.0, self.1 - o.1) } }
        impl<L: Lanes> Mul for Pair<L> { type Output = Self; #[inline(always)] fn mul(self, o: Self) -> Self { Pair(self.0 * o.0, self.1 * o.1) } }
        impl<L: Lanes> Div for Pair<L> { type Output = Self; #[inline(always)] fn div(self, o: Self) -> Self { Pair(self.0 / o.0, self.1 / o.1) } }
        impl<L: Lanes> Neg for Pair<L> { type Output = Self; #[inline(always)] fn neg(self) -> Self { Pair(-self.0, -self.1) } }
        impl<L: Lanes> Lanes for Pair<L> {
            const W: usize = 2 * L::W;
            #[inline(always)]
            fn all(x: f64) -> Self { Pair(L::all(x), L::all(x)) }
            #[inline(always)]
            unsafe fn load(p: *const f64) -> Self { Pair(L::load(p), L::load(p.add(L::W))) }
            #[inline(always)]
            unsafe fn store(self, p: *mut f64) { self.0.store(p); self.1.store(p.add(L::W)) }
            #[inline(always)]
            fn more(self, a: Self, b: Self) -> Self { Pair(self.0.more(a.0, b.0), self.1.more(a.1, b.1)) }
            #[inline(always)]
            fn less(self, a: Self, b: Self) -> Self { Pair(self.0.less(a.0, b.0), self.1.less(a.1, b.1)) }
            #[inline(always)]
            fn times_less(self, a: Self, b: Self) -> Self { Pair(self.0.times_less(a.0, b.0), self.1.times_less(a.1, b.1)) }
            #[inline(always)]
            fn least(self, o: Self) -> Self { Pair(self.0.least(o.0), self.1.least(o.1)) }
            #[inline(always)]
            fn most(self, o: Self) -> Self { Pair(self.0.most(o.0), self.1.most(o.1)) }
            #[inline(always)]
            fn not_above(self, o: Self) -> Self { Pair(self.0.not_above(o.0), self.1.not_above(o.1)) }
            #[inline(always)]
            fn pick(self, a: Self, b: Self) -> Self { Pair(self.0.pick(a.0, b.0), self.1.pick(a.1, b.1)) }
            #[inline(always)]
            fn abs(self) -> Self { Pair(self.0.abs(), self.1.abs()) }
            #[inline(always)]
            fn sqrt(self) -> Self { Pair(self.0.sqrt(), self.1.sqrt()) }
            #[inline(always)]
            fn exp(self) -> Self { Pair(self.0.exp(), self.1.exp()) }
            #[inline(always)]
            fn any(self) -> bool { self.0.any() || self.1.any() }
            #[inline(always)]
            fn halves(self) -> (Self, Self) {
                let ((a, c), (b, d)) = (self.0.halves(), self.1.halves());
                (Pair(a, b), Pair(c, d))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::lanes::{F64x2, F64x4, F64x8, Lanes};

    /// Farthest from the standard logarithm (absolute, or relative above 1) and power (relative).
    #[inline(always)]
    fn off<L: Lanes>() -> [f64; 2] {
        let mut worst = [0.0f64; 2];
        for i in 0..200_000 {
            let x = |l: usize| {
                let u = ((i * 8 + l) as f64 * 0.6180339887498949).fract();
                match i % 4 { 0 => 1.0 + (u - 0.5) * 1e-3, 1 => 0.5 + 2.0 * u, 2 => 10f64.powf(600.0 * u - 299.0), _ => 1.0 + (-40.0 * u).exp() }
            };
            let p = |l: usize| [1.5, 0.5, 1.630687, 0.3451953, 6.0][(i + l) % 5];
            let (ln, pow) = (L::each(x).ln(), L::each(|l| x(l).clamp(1e-40, 1e40)).pow(L::each(p)));
            for l in 0..L::W {
                let (a, b) = (x(l).ln(), x(l).clamp(1e-40, 1e40).powf(p(l)));
                worst[0] = worst[0].max((ln.lane(l) - a).abs() / a.abs().max(1.0));
                worst[1] = worst[1].max((pow.lane(l) / b - 1.0).abs());
            }
        }
        assert_eq!(L::all(0.0).pow(L::all(0.5)).lane(0), 0.0);
        assert_eq!(L::all(-3.0).pow(L::all(2.0)).lane(0), 9.0);
        worst
    }
    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma"))]
    unsafe fn narrow() -> [[f64; 2]; 3] { [off::<f64>(), off::<F64x2>(), off::<F64x4>()] }
    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma,avx512f,avx512dq,avx512vl"))]
    unsafe fn wide() -> [f64; 2] { off::<F64x8>() }

    #[test]
    fn logarithm_and_power_agree_with_the_standard_ones() {
        use super::Level;
        let mut all = vec![];
        // SAFETY: only what this processor has
        unsafe {
            if Level::best() >= Level::Avx2 { all.extend(narrow()) }
            if Level::best() >= Level::Avx512 { all.push(wide()) }
        }
        println!("{all:?}");
        assert!(all.iter().all(|w| w[0] < 1e-15 && w[1] < 1e-12), "{all:?}");
    }
}
