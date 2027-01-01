//! The same circuit several times side by side, one voice per lane, each with its own part values. All lanes share the solver's
//! plan and take their Newton passes together, so the processor's wide instructions work on all voices at once.
//!
//! Only the ordinary case lives here. A lane that does not settle is handed to its own `Circuit`, which cuts the sample into slices;
//! that is also what defines the right answer (`tests/voices.rs` compares the two).
use super::*;
use super::chip::STATE;
mod freeze;
mod life;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(super) mod frozen;
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
#[path = "bank/frozen/none.rs"]
pub(super) mod frozen;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct V<const W: usize>(pub [f64; W]);

// Plain loops over fixed arrays: the compiler turns them into whatever the enclosing `target_feature` allows.
impl<const W: usize> V<W> {
    pub const ZERO: Self = V([0.0; W]);
    #[inline(always)]
    pub fn all(x: f64) -> Self {
        V([x; W])
    }
    #[inline(always)]
    pub fn map(mut self, f: impl Fn(f64) -> f64) -> Self {
        let mut i = 0;
        while i < W {
            self.0[i] = f(self.0[i]);
            i += 1;
        }
        self
    }
    #[inline(always)]
    pub fn with(mut self, o: Self, f: impl Fn(f64, f64) -> f64) -> Self {
        let mut i = 0;
        while i < W {
            self.0[i] = f(self.0[i], o.0[i]);
            i += 1;
        }
        self
    }
    /// `self` where `keep`, else `o`
    #[inline(always)]
    fn or(mut self, keep: &[bool; W], o: Self) -> Self {
        let mut i = 0;
        while i < W {
            self.0[i] = if keep[i] { self.0[i] } else { o.0[i] };
            i += 1;
        }
        self
    }
}
macro_rules! op {
    ($t:ident $f:ident $o:tt) => {
        impl<const W: usize> $t for V<W> {
            type Output = Self;
            #[inline(always)]
            fn $f(self, o: Self) -> Self {
                self.with(o, |a, b| a $o b)
            }
        }
        impl<const W: usize> $t<f64> for V<W> {
            type Output = Self;
            #[inline(always)]
            fn $f(self, o: f64) -> Self {
                self.map(|a| a $o o)
            }
        }
    };
}
op!(Add add +);
op!(Sub sub -);
op!(Mul mul *);
op!(Div div /);
impl<const W: usize> Neg for V<W> {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self {
        self.map(|a| -a)
    }
}
impl<const W: usize> AddAssign for V<W> {
    #[inline(always)]
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl<const W: usize> SubAssign for V<W> {
    #[inline(always)]
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}

struct BjtV<const W: usize> {
    c: usize,
    b: usize,
    e: usize,
    sign: f64,
    knee: V<W>,
    leak: f64, // 1 / (emission coefficient * VT) of the leakage
    j: [usize; 9],
    rows: [usize; 3],
    given: Vec<(usize, usize, usize)>, // (terminal, terminal, node): terminals on nodes whose voltage is given
}
/// The numbers of all transistors of all voices, one long list each, so that the compiler can work out several at once.
struct Flat<L = Row> {
    is: L,
    gain: L,
    sign: L,
    vaf: L, // from here on: one over it
    ikf: L,
    br: L,
    ise: L, // but not this
    leak: L,
    /// ic, ib (both less what the slopes explain), then the slopes gce, gcc, gbe, gbc
    out: [L; 6],
}
impl Flat<Vec<f64>> {
    fn lined(self) -> Flat {
        let Flat { is, gain, sign, vaf, ikf, br, ise, leak, out } = self;
        let [is, gain, sign, vaf, ikf, br, ise, leak] = [is, gain, sign, vaf, ikf, br, ise, leak].map(Row::from);
        Flat { is, gain, sign, vaf, ikf, br, ise, leak, out: out.map(Row::from) }
    }
}
impl Flat {
    /// As `Bjt::currents`. `lim` = all b-e voltages, then all b-c; `exps` = their exponentials, then those of the leaks.
    #[inline(always)]
    fn work_out(&mut self, lim: &[f64], exps: &[f64]) {
        let n = self.is.len();
        let (vbe, vbc) = (&lim[..n], &lim[n..2 * n]);
        let (ef, er, el) = (&exps[..n], &exps[n..2 * n], &exps[2 * n..3 * n]);
        let (is, gain, sign, vaf, ikf, br, ise, leak) = (&self.is[..n], &self.gain[..n], &self.sign[..n], &self.vaf[..n], &self.ikf[..n], &self.br[..n], &self.ise[..n], &self.leak[..n]);
        let [o0, o1, o2, o3, o4, o5] = &mut self.out;
        let (o0, o1, o2, o3, o4, o5) = (&mut o0[..n], &mut o1[..n], &mut o2[..n], &mut o3[..n], &mut o4[..n], &mut o5[..n]);
        for i in 0..n {
            let (fi, fg) = (is[i] * (ef[i] - 1.0) + vbe[i] * GMIN, is[i] * ef[i] * (1.0 / VT) + GMIN);
            let (ri, rg) = (is[i] * (er[i] - 1.0) + vbc[i] * GMIN, is[i] * er[i] * (1.0 / VT) + GMIN);
            let (li, lg) = (ise[i] * (el[i] - 1.0), ise[i] * el[i] * leak[i]);
            let q1 = 1.0 / (1.0 - vbc[i] * vaf[i]);
            let under = 1.0 + 4.0 * fi * ikf[i];
            let root = if under > 1e-12 { under } else { 1e-12 }.sqrt();
            let qb = q1 * (1.0 + root) * 0.5;
            let (qb_be, qb_bc) = (q1 * fg * ikf[i] / root, q1 * qb * vaf[i]);
            let per = 1.0 / qb;
            let it = (fi - ri) * per;
            let (gce, gcc) = ((fg - it * qb_be) * per, (-rg - it * qb_bc) * per - rg * br[i]);
            let (gbe, gbc) = (fg * gain[i] + lg, rg * br[i]);
            o0[i] = (it - ri * br[i] - gce * vbe[i] - gcc * vbc[i]) * sign[i];
            o1[i] = (fi * gain[i] + li + ri * br[i] - gbe * vbe[i] - gbc * vbc[i]) * sign[i];
            (o2[i], o3[i], o4[i], o5[i]) = (gce, gcc, gbe, gbc);
        }
    }
}
struct DiodeV<const W: usize> {
    a: usize,
    b: usize,
    is: V<W>,
    knee: V<W>,
    nvt: f64,
    j: [usize; 4],
    rows: [usize; 2],
    given: [bool; 2],
}
struct OpampV {
    p: usize,
    m: usize,
    x: usize,
    k: Opamp,
    j: [usize; 5],
    row: usize,
    given: [bool; 2],
}
struct NortonV {
    n: [usize; 4],
    j: [usize; NORTON.len()],
    rows: [usize; 4],
    given: [bool; 4],
}
enum Slopes {
    Volts { row: usize, j: Vec<usize> },
    Amps { rows: [usize; 2], j: Vec<(usize, usize)> },
}
struct Source<const W: usize> {
    f: Expr,
    line: Option<LineV<W>>,
    still: bool, // its slopes are in `base`
    given: Vec<bool>, // which of its nodes have a given voltage
    to: Slopes,
}
type LineV<const W: usize> = (V<W>, [V<W>; MAX_DEPS]);

/// Something with a fixed conductance during a sample: resistor, half a pot, capacitor.
struct Link<const W: usize> {
    a: usize,
    b: usize,
    g: V<W>,
}
/// Capacitance between two nodes, and where its current goes.
struct Stray {
    a: usize,
    b: usize,
    c: f64,
    rows: [usize; 2],
}

impl<'a, const W: usize> IntoIterator for &'a List<W> {
    type Item = &'a V<W>;
    type IntoIter = std::slice::Iter<'a, V<W>>;
    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a, const W: usize> IntoIterator for &'a mut List<W> {
    type Item = &'a mut V<W>;
    type IntoIter = std::slice::IterMut<'a, V<W>>;
    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

/// Values of all voices, packed, starting on a cache line: eight voices then fill exactly one line each time.
struct List<const W: usize> {
    room: Vec<Line64>,
    len: usize,
}
#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Line64([f64; 8]);
impl<const W: usize> List<W> {
    fn new(len: usize) -> Self {
        List { room: vec![Line64([0.0; 8]); (len * W).div_ceil(8)], len }
    }
}
impl<const W: usize> std::ops::Deref for List<W> {
    type Target = [V<W>];
    #[inline(always)]
    fn deref(&self) -> &[V<W>] {
        // SAFETY: `room` holds at least len * W numbers, and `V` is a transparent wrapper around [f64; W]
        unsafe { std::slice::from_raw_parts(self.room.as_ptr().cast(), self.len) }
    }
}
impl<const W: usize> std::ops::DerefMut for List<W> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [V<W>] {
        // SAFETY: as in `deref`
        unsafe { std::slice::from_raw_parts_mut(self.room.as_mut_ptr().cast(), self.len) }
    }
}

/// A plain list that starts on a cache line too, so that no group of four numbers lies across two lines.
#[derive(Default)]
struct Row {
    room: Vec<Line64>,
    len: usize,
}
impl From<Vec<f64>> for Row {
    fn from(x: Vec<f64>) -> Self {
        Row { room: x.chunks(8).map(|c| Line64(std::array::from_fn(|i| c.get(i).copied().unwrap_or(0.0)))).collect(), len: x.len() }
    }
}
impl std::ops::Deref for Row {
    type Target = [f64];
    #[inline(always)]
    fn deref(&self) -> &[f64] {
        // SAFETY: `room` holds at least `len` numbers
        unsafe { std::slice::from_raw_parts(self.room.as_ptr().cast(), self.len) }
    }
}
impl std::ops::DerefMut for Row {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [f64] {
        // SAFETY: as in `deref`
        unsafe { std::slice::from_raw_parts_mut(self.room.as_mut_ptr().cast(), self.len) }
    }
}

pub struct Bank<const W: usize> {
    lane: Vec<Circuit>, // for building, for hard samples, and for looking inside
    v: List<W>,       // committed node voltages, the ones before, and the trial
    old: List<W>,
    t: List<W>,
    ic: List<W>, // capacitor currents, committed and trial
    ic_t: List<W>,
    links: Vec<Link<W>>,
    pots: Vec<(usize, usize)>,        // (device number, its first link)
    caps: Vec<(usize, V<W>, [usize; 2])>, // (its link, farads, rows), in the order of `ic`
    stray: Vec<Stray>,                // junction capacitances
    edge: Vec<(usize, usize, usize)>, // (link, row, node): links from an unknown node to one with a given voltage
    edge_stray: Vec<(f64, usize, usize)>,
    core: Vec<(usize, usize, f64)>,   // (unknown, node, most volts per pass) of the unknowns that curved parts touch
    range: Vec<(f64, f64)>,           // where each of those can be at all
    bjts: Vec<BjtV<W>>,
    flat: Flat,
    nortons: Vec<NortonV>,
    diodes: Vec<DiodeV<W>>,
    opamps: Vec<OpampV>,
    flips: Vec<(usize, usize, f64)>, // op-amps which jump up when their in+ gets too low: which, node of in+, voltage
    push: List<W>,                   // what that and their noise add between their inputs in this sample
    hiss: List<W>,                   // the noise alone
    life: Option<Box<life::Life<W>>>, // noise and drift, if wanted
    chips: Vec<([usize; 16], [usize; 16])>, // chips: nodes and rows of their pins
    chip_src: List<W>,                      // currents out of those pins
    extra: List<W>,                         // currents into every row: the parts' noise
    none: usize, // the row of nodes whose voltage is given or held
    held: Vec<usize>, // nodes a formula holds
    sources: Vec<Source<W>>,
    lu: Sparse,
    inv: List<W>,
    knobs: List<W>, // `base` belongs to these
    given: Vec<f64>, // the same as `eval` got them
    turned: bool, // new ones since `conductances`
    own: Vec<f64>, // room for one voice's
    base: List<W>,
    jac: List<W>,
    f0: List<W>, // right-hand side: what stays put during a sample, and all of it
    f: List<W>,
    x: List<W>,
    room: List<W>,
    moved: List<W>,
    lim: List<W>,  // two per transistor, then one per diode
    lim_amp: List<W>, // one per op-amp
    args: List<W>, // three per transistor, then one per diode
    exps: List<W>,
    scratch: Vec<LineV<W>>,
    x_was: Vec<f64>,
    x_now: Vec<f64>,
    k_was: List<W>,
    n_bjt: usize, // transistors, rounded up to whole groups of four: places in `lim`, `args`, `exps` and `flat`
    amps: Row, // for the frozen code: op-amps' numbers side by side, see `frozen::amplifiers`
    amp_in: [List<W>; 2],
    amp_out: [List<W>; 3],
    norton_in: [List<W>; 4],
    norton_out: [List<W>; 4 + NORTON.len()],
    crit: Row, // of every junction in `lim`: where it is held back, and its thermal voltage
    vt: Row,
    new: List<W>, // voltages of the junctions in this pass
    diode_is: Row, // rounded up to whole groups of four; and 1 / n VT
    diode_per: Row,
    di: List<W>,  // diodes: current less what the slope explains, and slope
    dg: List<W>,
    sides: Vec<Vec<freeze::Side>>, // what the numbers in `k` are made of
    k: List<W>,
    frozen: frozen::Codes<W>, // this wiring as code
    per_last: V<W>, // one over the last pivots, see `Turn`
    by_hand: [bool; W], // lanes whose latest trial came from their own `Circuit`
    level: Level,
    handed_over: u64,
    passes: u64,
}

/// Which of the processor's wide instructions to use.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Level {
    Plain,
    /// Also an Apple or other ARM processor with its NEON: every 64-bit one has it, two numbers at a time.
    Avx2,
    Avx512,
}
impl Level {
    pub fn best() -> Level {
        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                if is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512dq") && is_x86_feature_detected!("avx512vl") {
                    return Level::Avx512;
                }
                return Level::Avx2;
            }
        }
        if cfg!(target_arch = "aarch64") { Level::Avx2 } else { Level::Plain }
    }
}

/// What the engine needs of a bank, whatever its width.
pub trait Voices: Send {
    /// `inputs` and `outputs` hold one voice after the other, and so do `knobs`, unless they are one set for all voices.
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]);
    fn commit(&mut self);
    fn reset(&mut self);
    fn failures(&self) -> u64;
    /// One voice's node voltages and capacitor currents.
    fn state(&mut self, voice: usize) -> (&[f64], &[f64]);
    /// One voice's voltages with nothing played.
    fn rest(&self, voice: usize) -> &[f64];
    fn take_state(&mut self, from: &mut dyn Voices) -> bool;
    /// Runs on code written for its wiring?
    fn is_frozen(&self) -> bool;
    /// Back to the general solver, for comparing.
    fn thaw(&mut self);
    /// Never above what the processor has.
    fn set_level(&mut self, level: Level);
    /// Samples (counted per voice) that needed the single-voice solver.
    fn handed_over(&self) -> u64;
    /// Newton passes so far, for judging cost.
    fn passes(&self) -> u64;
}

/// `lanes` = the same circuit once per voice, already prepared. 1, 2, 4 or 8 of them.
pub fn bank(lanes: Vec<Circuit>) -> Box<dyn Voices> {
    if !lanes[0].split.is_empty() {
        return Box::new(super::split::Split::new(lanes));
    }
    match lanes.len() {
        1 => Box::new(Bank::<1>::new(lanes, frozen::find::<f64, 1>)),
        2 => Box::new(Bank::<2>::new(lanes, frozen::find::<frozen::F64x2, 2>)),
        4 => Box::new(Bank::<4>::new(lanes, frozen::find::<frozen::F64x4, 4>)),
        8 => Box::new(Bank::<8>::new(lanes, frozen::find::<frozen::F64x8, 8>)),
        n => panic!("no bank of {n} voices"),
    }
}

/// One voice's circuit as a block of its own, for feedback loops between blocks: there it is solved several times per sample, together with its neighbours.
pub(crate) struct Alone(Bank<1>);
impl Alone {
    pub fn new(c: Circuit) -> Self {
        Alone(Bank::new(vec![c], frozen::find::<f64, 1>))
    }
}
impl crate::block::Block for Alone {
    fn prepare(&mut self, _: f64) {} // the circuit came prepared
    fn reset(&mut self) {
        Voices::reset(&mut self.0)
    }
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]) {
        Voices::eval(&mut self.0, inputs, knobs, outputs)
    }
    fn commit(&mut self) {
        Voices::commit(&mut self.0)
    }
    fn failures(&self) -> u64 {
        Voices::failures(&self.0)
    }
    fn in_loop(&mut self, yes: bool) {
        self.0.lane[0].in_loop(yes)
    }
    fn taps(&self) -> &[f64] {
        flat_ref(&self.0.v)
    }
    fn cap_currents(&self) -> &[f64] {
        flat_ref(&self.0.ic)
    }
    fn rest(&self) -> &[f64] {
        &self.0.lane[0].start.v
    }
    fn take_state(&mut self, v: &[f64], ic: &[f64], rest: &[f64]) -> bool {
        self.0.take_lane(0, v, ic, rest) && {
            self.0.old.copy_from_slice(&self.0.v);
            true
        }
    }
}

/// See `Circuit::freeze`.
pub(super) fn frozen_file(c: Circuit, kind: &str) -> String {
    Bank::<1>::new(vec![c], |_| [None; 2]).frozen_file(kind)
}

impl<const W: usize> Bank<W> {
    fn new(lane: Vec<Circuit>, find: fn(u64) -> frozen::Codes<W>) -> Self {
        // one plan for all: it depends on the wiring, and only roughly on the values
        let first = &lane[0];
        let lu = first.lu.clone().unwrap();
        let gather = |i: usize, get: &dyn Fn(&Dev) -> f64| V(std::array::from_fn(|l| get(&lane[l].devs[i])));
        let mut links = Vec::new();
        // Rows of the equations. The currents into a node held by a formula do not count: its own equation is "voltage = formula".
        let none = first.unknown.len();
        let held: Vec<usize> = first.devs.iter().filter_map(|d| if let Dev::Volts { node, .. } = d { Some(*node) } else { None }).collect();
        let to = |n: usize| if held.contains(&n) { none } else { first.row[n].min(none) };
        let given = |n: usize| first.row[n] == usize::MAX;
        let (mut pots, mut caps, mut stray, mut bjts, mut diodes, mut opamps, mut nortons, mut sources) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        let mut flat = Flat { is: vec![], gain: vec![], sign: vec![], vaf: vec![], ikf: vec![], br: vec![], ise: vec![], leak: vec![], out: Default::default() };
        let n_bjt = first.devs.iter().filter(|d| matches!(d, Dev::Bjt { .. })).count().next_multiple_of(4);
        let empty = |line: &Option<Line>| line.map(|_| (V::ZERO, [V::ZERO; MAX_DEPS]));
        for (i, d) in first.devs.iter().enumerate() {
            match d {
                Dev::Res { a, b, .. } => links.push(Link { a: *a, b: *b, g: gather(i, &|d| if let Dev::Res { g, .. } = d { *g } else { unreachable!() }) }),
                Dev::Pot { a, w, b, .. } => {
                    pots.push((i, links.len()));
                    links.push(Link { a: *a, b: *w, g: V::ZERO });
                    links.push(Link { a: *w, b: *b, g: V::ZERO });
                }
                Dev::Cap { a, b, .. } => {
                    caps.push((links.len(), gather(i, &|d| if let Dev::Cap { c, .. } = d { *c } else { unreachable!() }), [to(*a), to(*b)]));
                    links.push(Link { a: *a, b: *b, g: V::ZERO });
                }
                Dev::Bjt { c, b, e, m, sign, j, .. } => {
                    stray.push(Stray { a: *b, b: *e, c: m.cje, rows: [to(*b), to(*e)] });
                    stray.push(Stray { a: *b, b: *c, c: m.cjc, rows: [to(*b), to(*c)] });
                    if m.cce > 0.0 {
                        stray.push(Stray { a: *c, b: *e, c: m.cce, rows: [to(*c), to(*e)] });
                    }
                    let of = |get: &dyn Fn(&Bjt) -> f64| gather(i, &|d| if let Dev::Bjt { m, .. } = d { get(m) } else { unreachable!() });
                    for (list, get) in [(&mut flat.is, &(|m: &Bjt| m.is) as &dyn Fn(&Bjt) -> f64), (&mut flat.gain, &|m| 1.0 / m.bf), (&mut flat.sign, &|_| *sign), (&mut flat.vaf, &|m| 1.0 / m.vaf),
                                        (&mut flat.ikf, &|m| 1.0 / m.ikf), (&mut flat.br, &|m| 1.0 / m.br), (&mut flat.ise, &|m| m.ise), (&mut flat.leak, &|m| 1.0 / (m.ne * VT))] {
                        list.extend(of(get).0);
                    }
                    bjts.push(BjtV { c: *c, b: *b, e: *e, sign: *sign, knee: of(&|m| m.knee), leak: 1.0 / (m.ne * VT), j: *j,
                                     rows: [to(*c), to(*b), to(*e)], given: (0..9).map(|i| (i / 3, i % 3, [*c, *b, *e][i % 3])).filter(|g| given(g.2)).collect() });
                }
                Dev::Diode { a, b, nvt, c, j, .. } => {
                    stray.push(Stray { a: *a, b: *b, c: *c, rows: [to(*a), to(*b)] });
                    let of = |k: bool| gather(i, &|d| if let Dev::Diode { is, knee, .. } = d { if k { *knee } else { *is } } else { unreachable!() });
                    diodes.push(DiodeV { a: *a, b: *b, nvt: *nvt, j: *j, is: of(false), knee: of(true), rows: [to(*a), to(*b)], given: [given(*a), given(*b)] });
                }
                Dev::Opamp { p, m, x, k, j, .. } => opamps.push(OpampV { p: *p, m: *m, x: *x, k: *k, j: *j, row: to(*x), given: [given(*p), given(*m)] }),
                Dev::Norton { n, j } => nortons.push(NortonV { n: *n, j: *j, rows: n.map(to), given: n.map(given) }),
                Dev::Volts { node, f, line, still, j, .. } => sources.push(Source { f: f.clone(), line: empty(line), still: *still, given: f.deps.iter().map(|n| given(*n)).collect(), to: Slopes::Volts { row: first.row[*node], j: j.clone() } }),
                Dev::Amps { a, b, f, line, still, j } => sources.push(Source { f: f.clone(), line: empty(line), still: *still, given: f.deps.iter().map(|n| given(*n)).collect(), to: Slopes::Amps { rows: [to(*a), to(*b)], j: j.clone() } }),
            }
        }
        // dummies without current, so that the transistors' numbers fill whole registers
        for (list, rest) in [(&mut flat.is, 0.0), (&mut flat.gain, 0.0), (&mut flat.sign, 1.0), (&mut flat.vaf, 0.0), (&mut flat.ikf, 0.0), (&mut flat.br, 0.0), (&mut flat.ise, 0.0), (&mut flat.leak, 0.0)] {
            list.resize(n_bjt * W, rest);
        }
        let both = |a: usize, b: usize| [(a, b), (b, a)].into_iter().filter(|(me, other)| to(*me) != none && given(*other)).map(|(me, other)| (to(me), other));
        let mut edge: Vec<(usize, usize, usize)> = links.iter().enumerate().flat_map(|(i, k)| both(k.a, k.b).map(move |(r, n)| (i, r, n))).collect();
        edge.sort_by_key(|e| e.1);
        let edge_stray = stray.iter().flat_map(|s: &Stray| both(s.a, s.b).map(|(r, n)| (s.c, r, n))).collect();
        let core: Vec<_> = lu.heads[lu.ahead..].iter().map(|h| h[1] as usize).map(|i| (i, first.unknown[i], first.reach[i])).collect();
        let range = core.iter().map(|c| first.range[c.0]).collect();
        let (n, nn, used) = (first.unknown.len(), first.names.len(), lu.used);
        let (n_lim, n_exp) = (2 * n_bjt + diodes.len(), 3 * n_bjt + diodes.len());
        let chips: Vec<_> = first.chips.iter().map(|o| (o.n, o.n.map(|n| first.row[n].min(none)))).collect();
        let n_chip = chips.len();
        let n_ic = first.s.ic.len();
        let (n_in, first_knobs) = (first.inputs.len(), first.defaults.clone());
        let z = List::<W>::new;
        let n_amp = opamps.len();
        let flips = opamps.iter().enumerate().filter(|(_, o): &(usize, &OpampV)| o.p != 0 && o.k.flip.is_finite()).map(|(i, o)| (i, o.p, o.k.flip)).collect();
        flat.out = std::array::from_fn(|_| vec![0.0; flat.is.len()]);
        let pick = |get: &dyn Fn(&BjtV<W>) -> V<W>| bjts.iter().flat_map(|q| get(q).0).chain(std::iter::repeat(1.0)).take(n_bjt * W).collect::<Vec<f64>>();
        let (knees, own): (Vec<f64>, Vec<f64>) = (pick(&|q| q.knee), diodes.iter().flat_map(|d: &DiodeV<W>| d.knee.0).collect());
        let crit = [&knees[..], &knees, &own].concat();
        let vt = (0..2 * n_bjt * W).map(|_| VT).chain(diodes.iter().flat_map(|d| [d.nvt; W])).collect::<Vec<f64>>();
        let n_diode = diodes.len();
        let group = |x: &dyn Fn(&DiodeV<W>, usize) -> f64| (0..(n_diode * W).next_multiple_of(4)).map(|i| diodes.get(i / W).map_or(0.0, |d| x(d, i % W))).collect::<Vec<f64>>();
        let (diode_is, diode_per) = (group(&|d, l| d.is.0[l]), group(&|d, _| 1.0 / d.nvt));
        let mut b = Bank {
            n_bjt, flips, push: z(n_amp), hiss: z(n_amp), life: None, amps: Row::default(), amp_in: std::array::from_fn(|_| z(n_amp)), amp_out: std::array::from_fn(|_| z(n_amp)),
            norton_in: std::array::from_fn(|_| z(nortons.len())), norton_out: std::array::from_fn(|_| z(nortons.len())),
            diode_is: diode_is.into(), diode_per: diode_per.into(), crit: crit.into(), vt: Row::from(vt), new: z(n_lim), di: z(n_diode), dg: z(n_diode), sides: vec![], k: z(0), frozen: [None; 2],
            v: z(nn), old: z(nn), t: z(nn), ic: z(n_ic), ic_t: z(n_ic), chips, chip_src: z(16 * n_chip), extra: z(n + 1), none, held: held.clone(), links, pots, caps, stray, edge, edge_stray, core, range, bjts, flat: flat.lined(), nortons, diodes, opamps, sources, lu, inv: z(n),
            knobs: z(first_knobs.len()), given: Vec::with_capacity(W * first_knobs.len()), turned: false, own: first_knobs.clone(), base: z(used + 1), jac: z(used + 1), f0: z(n + 1), f: z(n + 1), x: z(n), room: z(n), moved: z(n),
            lim: z(n_lim), lim_amp: z(n_amp), args: z(n_exp), exps: z(n_exp), scratch: vec![(V::ZERO, [V::ZERO; MAX_DEPS]); expr::STACK],
            x_was: vec![0.0; W * n_in], x_now: vec![0.0; W * n_in], k_was: z(first_knobs.len()), per_last: V::ZERO, by_hand: [false; W], level: Level::best(), handed_over: 0, passes: 0, lane,
        };
        if b.lane[0].latches.is_empty() { // no code is ever written for those
            let (code, sides) = b.freeze();
            (b.k, b.sides, b.frozen) = (z(sides.len()), sides, find(freeze::fingerprint(&code)));
        }
        // so that a circuit without knobs gets its conductances too
        b.set_knobs(&first_knobs);
        b.conductances();
        b.life = life::Life::new(&b);
        b.reset();
        b
    }

    /// One voice after the other, or one set for all.
    #[inline(never)]
    fn set_knobs(&mut self, knobs: &[f64]) {
        let n = self.knobs.len();
        assert!(knobs.len() == n || knobs.len() == W * n);
        let apart = if knobs.len() == n { 0 } else { n };
        for (k, all) in self.knobs.iter_mut().enumerate() {
            *all = V(std::array::from_fn(|l| knobs[l * apart + k]));
        }
        self.given.clear();
        self.given.extend_from_slice(knobs);
        self.turned = true;
    }

    /// The row of a node's equation, `none` if currents into it do not matter.
    fn to(&self, n: usize) -> usize {
        if self.held.contains(&n) { self.none } else { self.lane[0].row[n].min(self.none) }
    }
    /// Conductances, and the part of the elimination that does not depend on the signal.
    #[inline(always)]
    fn conductances(&mut self) {
        self.turned = false;
        let h = self.lane[0].h;
        for &(dev, link) in &self.pots {
            let Dev::Pot { taper, knob, .. } = &self.lane[0].devs[dev] else { unreachable!() };
            for l in 0..W {
                let x = turn(self.knobs[*knob].0[l], *taper);
                let Dev::Pot { r, end, .. } = &self.lane[l].devs[dev] else { unreachable!() };
                self.links[link].g.0[l] = 1.0 / (end + r * (1.0 - x));
                self.links[link + 1].g.0[l] = 1.0 / (end + r * x);
            }
        }
        for (link, c, _) in &self.caps {
            self.links[*link].g = *c * (2.0 / h);
        }
        self.base.fill(V::ZERO);
        let none = self.lu.used;
        let base = &mut self.base;
        let mut stamp = |j: &[usize], g: V<W>| {
            base[j[0]] += g;
            base[j[1]] -= g;
            base[j[2]] -= g;
            base[j[3]] += g;
        };
        let mut link = 0;
        for d in &self.lane[0].devs {
            match d {
                Dev::Res { j, .. } | Dev::Cap { j, .. } => {
                    stamp(j, self.links[link].g);
                    link += 1;
                }
                Dev::Pot { j, .. } => {
                    stamp(&j[..4], self.links[link].g);
                    stamp(&j[4..], self.links[link + 1].g);
                    link += 2;
                }
                Dev::Bjt { m, j, .. } => {
                    stamp(&[j[4], j[5], j[7], j[8]], V::all(m.cje / h));
                    stamp(&[j[4], j[3], j[1], j[0]], V::all(m.cjc / h));
                    stamp(&[j[0], j[2], j[6], j[8]], V::all(m.cce / h));
                }
                Dev::Diode { c, j, .. } => stamp(j, V::all(*c / h)),
                Dev::Opamp { k, j, .. } => {
                    stamp(&[j[2], none, none, none], V::all(k.cc / h + k.gm / k.a0));
                    stamp(&[j[4], j[3], none, none], V::all(1.0 / 50.0));
                }
                Dev::Norton { .. } | Dev::Volts { .. } | Dev::Amps { .. } => {}
            }
        }
        for d in &self.lane[0].devs {
            if let Dev::Volts { jn, .. } = d {
                self.base[*jn] = V::all(1.0);
            }
        }
        for (i, (n, _)) in self.lane[0].values.iter().enumerate() {
            self.t[*n] = V(std::array::from_fn(|l| self.lane[l].values[i].1));
        }
        for s in self.sources.iter().filter(|s| s.still) {
            let g = &s.f.eval_v(&self.t, &self.knobs, &mut self.scratch).1;
            match &s.to {
                Slopes::Amps { j, .. } => for (j, g) in j.iter().zip(g) {
                    self.base[j.0] += *g;
                    self.base[j.1] -= *g;
                },
                Slopes::Volts { j, .. } => for (j, g) in j.iter().zip(g) {
                    self.base[*j] -= *g;
                },
            }
        }
        self.lu.eliminate_v(&mut self.base, &mut self.inv, true);
        if self.frozen.iter().any(Option::is_some) { // an ARM has the first kind only
            self.amps = frozen::amplifier_numbers::<W>(&self.opamps, h).into();
        }
        for (k, sides) in self.k.iter_mut().zip(&self.sides) {
            *k = sides.iter().fold(V::ZERO, |k, s| match s {
                freeze::Side::Link(l) => k + self.links[*l].g,
                freeze::Side::Stray(c) => k + c / h,
                freeze::Side::Value(i) => V(std::array::from_fn(|l| self.lane[l].values[*i].1)),
            });
        }
    }

    /// `conductances` for the frozen code.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma"))]
    #[inline(never)]
    unsafe fn knobs_moved(&mut self) {
        self.conductances();
    }

    /// One trial sample for all lanes. True where it settled.
    #[inline(always)]
    fn pass(&mut self, inputs: &[f64]) -> [bool; W] {
        if self.turned {
            self.conductances();
        }
        let c = &self.lane[0];
        let h = c.h;
        for (t, (s, o)) in self.t.iter_mut().zip(self.v.iter().zip(&self.old)) {
            *t = *s * 2.0 - *o; // carry on in the same direction
        }
        let v = &mut self.t;
        (v[0], v[1], v[2]) = (V::ZERO, V::all(RAIL), V::all(-RAIL));
        let n_in = c.inputs.len();
        for (i, n) in c.inputs.iter().enumerate() {
            for l in 0..W {
                v[*n].0[l] = inputs[l * n_in + i];
            }
        }
        for (i, (n, _)) in c.values.iter().enumerate() {
            v[*n] = V(std::array::from_fn(|l| self.lane[l].values[i].1));
        }
        for q in &c.latches {
            v[q.n] = self.v[q.n];
        }
        for (n, f) in &c.fixed {
            let y = f.eval_v(v, &self.knobs, &mut self.scratch).0;
            v[*n] = y;
        }

        // The equations are solved for the voltages themselves: slopes * v = f. Straight parts then add nothing per pass; they
        // are in `base`, and here in the right-hand side with what they remember and what they get from given voltages.
        let f0 = &mut self.f0;
        f0.fill(V::ZERO);
        let was = &self.v;
        for ((link, _, rows), ic) in self.caps.iter().zip(&self.ic) {
            let k = &self.links[*link];
            let i = k.g * (was[k.a] - was[k.b]) + *ic;
            f0[rows[0]] += i;
            f0[rows[1]] -= i;
        }
        for ((_, rows), src) in self.chips.iter().zip(self.chip_src.chunks_exact(16)) {
            rows.iter().zip(src).for_each(|(r, i)| f0[*r] += *i);
        }
        for r in 0..self.none {
            f0[r] += self.extra[r];
        }
        for s in &self.stray {
            let i = (was[s.a] - was[s.b]) * (s.c / h);
            f0[s.rows[0]] += i;
            f0[s.rows[1]] -= i;
        }
        for (link, row, node) in &self.edge {
            f0[*row] += self.links[*link].g * v[*node];
        }
        for (c, row, node) in &self.edge_stray {
            f0[*row] += v[*node] * (c / h);
        }
        for o in &self.opamps {
            f0[o.row] += was[o.x] * (o.k.cc / h);
        }
        for s in &mut self.sources {
            if let Some(line) = &mut s.line {
                *line = *s.f.eval_v(v, &self.knobs, &mut self.scratch);
                for ((d, g), given) in s.f.deps.iter().zip(&line.1).zip(&s.given) {
                    if !given {
                        line.0 -= v[*d] * *g;
                    }
                }
                match &s.to {
                    Slopes::Amps { rows, .. } => {
                        f0[rows[0]] -= line.0;
                        f0[rows[1]] += line.0;
                    }
                    Slopes::Volts { row, .. } => f0[*row] += line.0,
                }
            }
        }
        self.lu.forward_v(&self.base, f0, true);

        let nb = self.n_bjt;
        let least = |a: f64, b: f64| if a < b { a } else { b };
        for (i, p, flip) in &self.flips {
            self.push[*i] = self.v[*p].map(|v| if v < *flip { 60.0 } else { 0.0 }) + self.hiss[*i];
        }
        for ((o, push), last) in self.opamps.iter().zip(&self.push).zip(&mut self.lim_amp) {
            *last = (v[o.p] - v[o.m] + *push) * (o.k.gm / o.k.imax);
        }
        for (i, q) in self.bjts.iter().enumerate() {
            self.lim[i] = ((v[q.b] - v[q.e]) * q.sign).with(q.knee, least);
            self.lim[nb + i] = ((v[q.b] - v[q.c]) * q.sign).with(q.knee, least);
        }
        for (d, l) in self.diodes.iter().zip(&mut self.lim[2 * nb..]) {
            *l = (v[d.a] - v[d.b]).with(d.knee, least);
        }
        for ((moved, room), (_, _, reach)) in self.moved.iter_mut().zip(&mut self.room).zip(&self.core) {
            (*moved, *room) = (V::ZERO, V::all(*reach));
        }

        let tail = self.lu.tail;
        let mut open = self.by_hand.map(|b| !b); // lanes still on their way; the others are not touched any more
        let mut good = [false; W];
        for _ in 0..MOST_PASSES {
            self.passes += 1;
            let v = &self.t;
            let mut held = [false; W];
            {
                let ((be, rest), (a, b)) = (self.lim.split_at_mut(nb), self.args.split_at_mut(nb));
                let (b, c) = b.split_at_mut(nb);
                for ((((q, be), bc), a), (b, c)) in self.bjts.iter().zip(be).zip(&mut rest[..nb]).zip(a).zip(b.iter_mut().zip(c)) {
                    limit_v(be, (v[q.b] - v[q.e]) * q.sign, VT, &q.knee, &open, &mut held);
                    limit_v(bc, (v[q.b] - v[q.c]) * q.sign, VT, &q.knee, &open, &mut held);
                    (*a, *b, *c) = (*be * (1.0 / VT), *bc * (1.0 / VT), *be * q.leak);
                }
            }
            for ((d, l), a) in self.diodes.iter().zip(&mut self.lim[2 * nb..]).zip(&mut self.args[3 * nb..]) {
                limit_v(l, v[d.a] - v[d.b], d.nvt, &d.knee, &open, &mut held);
                *a = *l * (1.0 / d.nvt);
            }
            // as one long list, so that few voices make use of the wide instructions too
            if W < 8 {
                for (e, a) in flat(&mut self.exps).iter_mut().zip(flat(&mut self.args)) {
                    *e = exp_one(*a);
                }
            } else {
                for (e, a) in self.exps.iter_mut().zip(&self.args) {
                    *e = exp_v(*a);
                }
            }
            let (f, jac) = (&mut self.f, &mut self.jac);
            f.copy_from_slice(&self.f0);
            jac[tail..].copy_from_slice(&self.base[tail..]);
            // Curved parts: their slopes, and the current their straight stand-in would carry at 0 V.
            self.flat.work_out(flat(&mut self.lim), flat(&mut self.exps));
            let [ic, ib, gce, gcc, gbe, gbc] = &self.flat.out;
            for (n, q) in self.bjts.iter().enumerate() {
                let at = |list: &[f64]| V::<W>(std::array::from_fn(|l| list[n * W + l]));
                let (ic, ib, gce, gcc, gbe, gbc) = (at(ic), at(ib), at(gce), at(gcc), at(gbe), at(gbc));
                f[q.rows[0]] -= ic;
                f[q.rows[1]] -= ib;
                f[q.rows[2]] += ic + ib;
                let (dc, db) = ([-gcc, gce + gcc, -gce], [-gbc, gbe + gbc, -gbe]);
                for i in 0..3 {
                    jac[q.j[i]] += dc[i];
                    jac[q.j[3 + i]] += db[i];
                    jac[q.j[6 + i]] -= dc[i] + db[i];
                }
                for &(i, j, node) in &q.given {
                    let g = [dc[j], db[j], -(dc[j] + db[j])][i];
                    f[q.rows[i]] -= g * v[node];
                }
            }
            for ((d, l), e) in self.diodes.iter().zip(&self.lim[2 * nb..]).zip(&self.exps[3 * nb..]) {
                let g = d.is * *e * (1.0 / d.nvt) + GMIN;
                let mut i = d.is * (*e - 1.0) + *l * GMIN - g * *l;
                if d.given[0] {
                    i += g * v[d.a];
                }
                if d.given[1] {
                    i -= g * v[d.b];
                }
                f[d.rows[0]] -= i;
                f[d.rows[1]] += i;
                jac[d.j[0]] += g;
                jac[d.j[1]] -= g;
                jac[d.j[2]] -= g;
                jac[d.j[3]] += g;
            }
            for ((o, push), last) in self.opamps.iter().zip(&self.push).zip(&mut self.lim_amp) {
                let k = &o.k;
                let u = (v[o.p] - v[o.m] + *push) * (k.gm / k.imax);
                let (mut at, mut stop) = (*last, V::<W>::ZERO);
                for l in 0..W {
                    (at.0[l], stop.0[l]) = aim(k, h, k.cc / h * self.v[o.x].0[l], last.0[l], if open[l] { u.0[l] } else { last.0[l] });
                }
                *last = at;
                for l in 0..W {
                    held[l] |= at.0[l] != u.0[l];
                }
                let t = tanh_v(at);
                let g = (-(t * t) + 1.0).map(|s| s.max(LEAST_SLOPE)) * k.gm;
                let mut i = t * k.imax + g * ((v[o.p] - v[o.m] + *push) - at * (k.imax / k.gm));
                if !o.given[0] {
                    i -= g * v[o.p];
                }
                if !o.given[1] {
                    i += g * v[o.m];
                }
                // the clamp: 100 ohm from +-`clip` on
                f[o.row] += i + stop.map(|s| if s != 0.0 { 1e-2 * k.stop(s) } else { 0.0 });
                jac[o.j[0]] -= g;
                jac[o.j[1]] += g;
                jac[o.j[2]] += stop.map(|s| 1e-2 * s.abs());
            }
            for q in &self.nortons {
                for l in 0..W {
                    let u = q.n.map(|n| v[n].0[l]);
                    let (mut i, g) = norton(u);
                    for ((r, c), g) in NORTON.iter().zip(g) {
                        if !q.given[*c] {
                            i[*r] -= g * u[*c];
                        }
                    }
                    q.rows.iter().zip(i).for_each(|(r, i)| f[*r].0[l] -= i);
                    q.j.iter().zip(g).for_each(|(j, g)| jac[*j].0[l] += g);
                }
            }
            for s in self.sources.iter().filter(|s| !s.still) {
                let g = match &s.line {
                    Some(l) => &l.1,
                    None => {
                        let l = s.f.eval_v(v, &self.knobs, &mut self.scratch);
                        let mut y = l.0;
                        for ((d, g), given) in s.f.deps.iter().zip(&l.1).zip(&s.given) {
                            if !given {
                                y -= v[*d] * *g;
                            }
                        }
                        match &s.to {
                            Slopes::Amps { rows, .. } => {
                                f[rows[0]] -= y;
                                f[rows[1]] += y;
                            }
                            Slopes::Volts { row, .. } => f[*row] += y,
                        }
                        &l.1
                    }
                };
                match &s.to {
                    Slopes::Amps { j, .. } => for (j, g) in j.iter().zip(g) {
                        jac[j.0] += *g;
                        jac[j.1] -= *g;
                    },
                    Slopes::Volts { j, .. } => for (j, g) in j.iter().zip(g) {
                        jac[*j] -= *g;
                    },
                }
            }
            // solve for the nodes that curved parts touch, then move as `Circuit::advance` does
            self.lu.eliminate_v(jac, &mut self.inv, false);
            self.lu.forward_v(jac, f, false);
            self.lu.back_v(jac, &self.inv, f, &mut self.x, false);
            if !self.careful_step(false, &mut open, &mut good, &held) {
                break;
            }
        }
        self.per_last = self.inv[self.lu.n.saturating_sub(self.lu.watch)..].iter().fold(V::all(1.0), |d, i| d * *i);
        // the other nodes follow from these
        let c = &self.lane[0];
        let v = &mut self.t;
        for (i, n, _) in &self.core {
            self.x[*i] = v[*n];
        }
        self.lu.back_v(&self.base, &self.inv, &self.f0, &mut self.x, true);
        for h in &self.lu.heads[..self.lu.ahead] {
            let i = h[1] as usize;
            v[c.unknown[i]] = self.x[i];
        }
        for (n, f) in &c.late {
            let y = f.eval_v(v, &self.knobs, &mut self.scratch).0;
            v[*n] = y;
        }
        for (((link, _, _), was_i), now_i) in self.caps.iter().zip(&self.ic).zip(&mut self.ic_t) {
            let k = &self.links[*link];
            *now_i = k.g * ((self.t[k.a] - self.t[k.b]) - (self.v[k.a] - self.v[k.b])) - *was_i;
        }
        good
    }

    /// Move the nodes that curved parts touch towards the solution in `x`, as `Circuit::advance` does, and see which lanes settled.
    /// False when none is left. `first` = no such step yet in this sample.
    #[inline(always)]
    fn careful_step(&mut self, first: bool, open: &mut [bool; W], good: &mut [bool; W], held: &[bool; W]) -> bool {
        if first {
            for ((moved, room), (_, _, reach)) in self.moved.iter_mut().zip(&mut self.room).zip(&self.core) {
                (*moved, *room) = (V::ZERO, V::all(*reach));
            }
        }
        let may = V::<W>(std::array::from_fn(|l| open[l] as u8 as f64));
        let mut big = V::<W>::ZERO;
        let (v, tol) = (&mut self.t, self.lane[0].tol);
        for (((&(i, n, reach), &(low, high)), moved), room) in self.core.iter().zip(&self.range).zip(&mut self.moved).zip(&mut self.room) {
            let d = self.x[i] - v[n];
            let a = d.map(f64::abs);
            big = big.with(a, |b, a| if a <= b { b } else { a }); // not a number: caught below
            let before = *moved;
            let half = before.map(|b| 0.5 * b.abs());
            let free = reach == f64::INFINITY;
            let turned = (d * before).with(a - half, |s, over| if !free & (s < 0.0) & (over > 0.0) { 1.0 } else { 0.0 });
            let wider = room.map(|r| if 4.0 * r < reach { 4.0 * r } else { reach });
            let rm = V(std::array::from_fn(|l| if turned.0[l] > 0.0 { half.0[l] } else { wider.0[l] }));
            let m = d.with(rm, |d, r| if d > r { r } else { d }).with(rm, |d, r| if d < -r { -r } else { d });
            let to = (v[n] + m).map(|x| if x < low { low } else { x }).map(|x| if x > high { high } else { x });
            let m = (to - v[n]).with(may, |m, o| if o > 0.0 { m } else { 0.0 });
            (*room, *moved) = (rm, m);
            v[n] += m;
        }
        // a voltage that is not a number makes this sum one too
        let sum = self.core.iter().fold(V::<W>::ZERO, |s, c| s + self.x[c.0]);
        for l in 0..W {
            if open[l] {
                let real = sum.0[l].is_finite();
                good[l] = big.0[l] < tol && !held[l] && real;
                open[l] = !good[l] && real;
            }
        }
        *open != [false; W]
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f,avx512dq,avx512vl,avx2,fma")]
    unsafe fn pass_512(&mut self, inputs: &[f64]) -> [bool; W] {
        self.pass(inputs)
    }
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma"))]
    unsafe fn pass_256(&mut self, inputs: &[f64]) -> [bool; W] {
        self.pass(inputs)
    }

    /// See `Block::take_state`; `old` is left to do.
    fn take_lane(&mut self, l: usize, v: &[f64], ic: &[f64], rest: &[f64]) -> bool {
        if v.len() != self.v.len() || rest.len() != v.len() || ic.len() != self.ic.len() {
            return false;
        }
        for (i, a) in self.v.iter_mut().enumerate() {
            a.0[l] = self.lane[l].start.v[i] + (v[i] - rest[i]);
        }
        self.ic.iter_mut().zip(ic).for_each(|(a, b)| a.0[l] = *b);
        let n_cap = self.caps.len();
        self.lane[l].chips.iter().enumerate().for_each(|(k, o)| o.taken_over(&mut self.ic[n_cap + k * STATE].0[l]));
        self.lane[l].turn.forget();
        true
    }

    fn code(&self) -> Option<frozen::Pass<W>> {
        match self.level {
            Level::Plain => None,
            Level::Avx2 => self.frozen[0],
            Level::Avx512 => self.frozen[1],
        }
    }

    /// Give lane `l`'s own circuit the committed state.
    fn hand(&mut self, l: usize) {
        let n_in = self.x_was.len() / W;
        let c = &mut self.lane[l];
        c.s.v.iter_mut().zip(&self.v).for_each(|(a, b)| *a = b.0[l]);
        c.old_v.iter_mut().zip(&self.old).for_each(|(a, b)| *a = b.0[l]);
        c.s.ic.iter_mut().zip(&self.ic).for_each(|(a, b)| *a = b.0[l]);
        c.x_was.copy_from_slice(&self.x_was[l * n_in..][..n_in]);
        c.k_was.iter_mut().zip(&self.k_was).for_each(|(a, b)| *a = b.0[l]);
    }
}

impl<const W: usize> Voices for Bank<W> {
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]) {
        self.x_now.copy_from_slice(inputs);
        if self.given != knobs {
            self.set_knobs(knobs);
        }
        let n_cap = self.caps.len();
        for (k, (nodes, _)) in self.chips.iter().enumerate() {
            for (l, c) in self.lane.iter_mut().enumerate() {
                let (h, o) = (c.h, &mut c.chips[k]);
                o.run(nodes.map(|n| self.v[n].0[l]), std::array::from_fn(|i| self.ic[n_cap + k * STATE + i].0[l]), h, 1.0);
                o.src.iter().enumerate().for_each(|(i, x)| self.chip_src[16 * k + i].0[l] = *x);
            }
        }
        // a voice about to turn round goes straight to its own circuit
        self.lane.iter_mut().for_each(|c| c.turn.fell = false);
        self.by_hand = std::array::from_fn(|l| self.lane[l].turn.is_due());
        let mut good = if self.by_hand == [true; W] { [false; W] } else { match self.level {
            // SAFETY: `code` minds the level, and `new` picked the code by the wiring's fingerprint
            _ if self.code().is_some() => unsafe { self.code().unwrap()(self, inputs) },
            // SAFETY: `Level::best` checked that the processor has these, and `set_level` only goes down from there
            #[cfg(target_arch = "x86_64")]
            Level::Avx512 => unsafe { self.pass_512(inputs) },
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            Level::Avx2 => unsafe { self.pass_256(inputs) },
            _ => self.pass(inputs),
        } };
        for (l, good) in good.iter_mut().enumerate() {
            let turn = &mut self.lane[l].turn;
            turn.now = self.per_last.0[l];
            *good &= !(turn.now * turn.sign < 0.0);
            if let Some(q) = turn.tip {
                *good &= self.t[q].0[l] * self.v[q].0[l] > 0.0; // only its own circuit lets it turn
            }
        }
        let latched = !self.lane[0].latches.is_empty();
        if latched {
            self.lane.iter_mut().for_each(|c| c.fix.fill([0.0; 2]));
            for (l, good) in good.iter_mut().enumerate().filter(|g| *g.1) {
                self.t.iter().zip(&mut self.lane[l].t.v).for_each(|(a, b)| *b = a.0[l]);
                self.own.iter_mut().zip(&self.knobs).for_each(|(a, b)| *a = b.0[l]);
                let c = &self.lane[l];
                *good = !c.latches.iter().any(|q| q.pull(&c.t.v, &self.own) > 0.0); // one that changes does so in its own circuit
            }
        }
        let n_in = inputs.len() / W;
        for l in (0..W).filter(|l| !good[*l]) {
            self.hand(l);
            self.handed_over += 1;
            self.own.iter_mut().zip(&self.knobs).for_each(|(a, b)| *a = b.0[l]);
            let (c, knobs) = (&mut self.lane[l], &self.own[..]);
            let x = &inputs[l * n_in..][..n_in];
            if self.by_hand[l] || latched {
                c.sample(x, knobs);
            } else {
                c.sample_by_hand(x, knobs); // in one go it would fail the same way again
            }
            self.t.iter_mut().zip(&c.t.v).for_each(|(a, b)| a.0[l] = *b);
            self.ic_t.iter_mut().zip(&c.t.ic).for_each(|(a, b)| a.0[l] = *b);
        }
        for (l, c) in self.lane.iter().enumerate() {
            for (k, o) in c.chips.iter().enumerate() {
                o.next.iter().enumerate().for_each(|(i, x)| self.ic_t[n_cap + k * STATE + i].0[l] = *x);
            }
        }
        self.by_hand = good.map(|g| !g);
        let n_out = outputs.len() / W;
        for (i, n) in self.lane[0].outputs.iter().enumerate() {
            for l in 0..W {
                outputs[l * n_out + i] = self.t[*n].0[l];
            }
        }
        if latched {
            let at = self.lane[0].fixes();
            for l in 0..W {
                for i in 0..n_out {
                    let f = self.lane[l].fix[i];
                    let now = self.ic[at + 2 * i + 1].0[l] + f[0];
                    (self.ic_t[at + 2 * i].0[l], self.ic_t[at + 2 * i + 1].0[l]) = (now, f[1]);
                    outputs[l * n_out + i] = self.v[self.lane[l].outputs[i]].0[l] + now;
                }
            }
        }
    }
    fn commit(&mut self) {
        for (l, c) in self.lane.iter_mut().enumerate().filter(|(_, c)| c.turn.sign != 0.0) {
            c.turn.bend.clear();
            c.turn.bend.extend(self.t.iter().zip(self.v.iter().zip(&self.old)).map(|(t, (s, o))| t.0[l] - 2.0 * s.0[l] + o.0[l]));
        }
        std::mem::swap(&mut self.old, &mut self.v);
        std::mem::swap(&mut self.v, &mut self.t); // `t` is written anew by the next `pass`
        std::mem::swap(&mut self.ic, &mut self.ic_t);
        let n_in = self.x_was.len() / W;
        let jump: [bool; W] = std::array::from_fn(|l| self.lane[l].turn.sign != 0.0 && super::jumped(&self.x_was[l * n_in..][..n_in], &self.x_now[l * n_in..][..n_in]));
        let mut most = [0.0f64; W];
        for (now, was) in self.v.iter().zip(&self.old) {
            (0..W).for_each(|l| most[l] = most[l].max((now.0[l] - was.0[l]).abs()));
        }
        let leap: [bool; W] = std::array::from_fn(|l| self.lane[l].turn.sign == 0.0 && most[l] > super::LEAP);
        std::mem::swap(&mut self.x_was, &mut self.x_now);
        self.k_was.copy_from_slice(&self.knobs);
        for l in (0..W).filter(|l| self.by_hand[*l]) {
            self.lane[l].failed += !self.lane[l].ok as u64;
        }
        for (l, c) in self.lane.iter_mut().enumerate() {
            if c.turn.fell || jump[l] || leap[l] {
                self.old.iter_mut().zip(&self.v).for_each(|(o, v)| o.0[l] = v.0[l]); // nothing carries on in the direction of a fall
            }
            c.turn.commit();
            if jump[l] {
                c.turn.start_over();
            }
        }
        self.by_hand = [false; W];
        if let Some(mut life) = self.life.take() {
            life.step(self);
            self.life = Some(life);
        }
    }
    fn reset(&mut self) {
        for (l, c) in self.lane.iter_mut().enumerate() {
            c.reset();
            self.v.iter_mut().zip(&c.start.v).for_each(|(a, b)| a.0[l] = *b);
            self.ic.iter_mut().zip(&c.start.ic).for_each(|(a, b)| a.0[l] = *b);
        }
        self.old.copy_from_slice(&self.v);
        let n_in = self.x_was.len() / W;
        self.lane.iter().enumerate().for_each(|(l, c)| self.x_was[l * n_in..][..n_in].copy_from_slice(&c.still));
        self.k_was.iter_mut().zip(&self.lane[0].defaults).for_each(|(a, b)| *a = V::all(*b));
        self.by_hand = [false; W];
    }
    fn failures(&self) -> u64 {
        self.lane.iter().map(|c| c.failed).sum()
    }
    fn state(&mut self, voice: usize) -> (&[f64], &[f64]) {
        self.hand(voice);
        (&self.lane[voice].s.v, &self.lane[voice].s.ic)
    }
    fn rest(&self, voice: usize) -> &[f64] {
        &self.lane[voice].start.v
    }
    fn take_state(&mut self, from: &mut dyn Voices) -> bool {
        for l in 0..W {
            let was = from.rest(l).to_vec();
            let (v, ic) = from.state(l);
            if !self.take_lane(l, v, ic, &was) {
                return false;
            }
        }
        self.old.copy_from_slice(&self.v);
        true
    }
    fn set_level(&mut self, level: Level) {
        let best = Level::best();
        self.level = if level < best { level } else { best };
    }
    fn is_frozen(&self) -> bool {
        self.code().is_some()
    }
    fn thaw(&mut self) {
        self.frozen = [None; 2];
    }
    fn handed_over(&self) -> u64 {
        self.handed_over
    }
    fn passes(&self) -> u64 {
        self.passes
    }
}

#[inline(always)]
fn flat<const W: usize>(v: &mut [V<W>]) -> &mut [f64] {
    // SAFETY: `V` is a transparent wrapper around [f64; W]
    unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast(), v.len() * W) }
}

fn flat_ref(v: &[V<1>]) -> &[f64] {
    // SAFETY: as above
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), v.len()) }
}

/// `limit` for all lanes; lanes no longer `open` keep their value.
#[inline(always)]
fn limit_v<const W: usize>(last: &mut V<W>, new: V<W>, vt: f64, crit: &V<W>, open: &[bool; W], held: &mut [bool; W]) {
    let mut far = 0u64;
    for l in 0..W {
        far += (open[l] & (new.0[l] > crit.0[l]) & ((new.0[l] - last.0[l]).abs() > 2.0 * vt)) as u64;
    }
    if far == 0 {
        *last = new.or(open, *last);
    } else {
        limit_far(last, &new, vt, crit, open, held);
    }
}
#[cold]
#[inline(never)]
fn limit_far<const W: usize>(last: &mut V<W>, new: &V<W>, vt: f64, crit: &V<W>, open: &[bool; W], held: &mut [bool; W]) {
    for l in (0..W).filter(|l| open[*l]) {
        held[l] |= limit(&mut last.0[l], new.0[l], vt, crit.0[l]);
    }
}

#[inline(always)]
pub(super) fn exp_v<const W: usize>(x: V<W>) -> V<W> {
    x.map(|x| exp_one(x))
}
#[inline(always)]
pub(super) fn tanh_v<const W: usize>(x: V<W>) -> V<W> {
    let e = exp_v(x.map(|x| 2.0 * if x > 20.0 { 20.0 } else if x < -20.0 { -20.0 } else { x }));
    e.map(|e| (e - 1.0) / (e + 1.0))
}

impl Sparse {
    /// `eliminate` for all lanes. A pivot that vanishes in a lane makes that lane's answer "not a number", which `pass` notices.
    #[inline(always)]
    fn eliminate_v<const W: usize>(&self, w: &mut [V<W>], inv: &mut [V<W>], ahead: bool) {
        assert!(w.len() == self.used + 1);
        let which = if ahead { 0..self.ahead } else { self.ahead..self.n };
        let [b, t, r] = if ahead { [0; 3] } else { self.skip };
        let (mut below, mut targets, mut right) = (&self.below[b..], &self.targets[t..], &self.right[r..]);
        for (&[_, _, at, nb, nr], inv) in self.heads[which.clone()].iter().zip(&mut inv[which]) {
            *inv = w[at as usize].map(|p| if p.abs() > 1e-18 { 1.0 / p } else { f64::NAN });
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
                    unsafe {
                        let s = *w.get_unchecked(s as usize);
                        *w.get_unchecked_mut(t as usize) -= f * s;
                    }
                }
            }
        }
    }

    /// The right-hand side's way through the elimination: for the unknowns `reduce` takes, or for the rest.
    #[inline(always)]
    fn forward_v<const W: usize>(&self, w: &[V<W>], b: &mut [V<W>], ahead: bool) {
        let (heads, mut below) = if ahead { (&self.heads[..self.ahead], &self.below[..]) } else { (&self.heads[self.ahead..], &self.below[self.skip[0]..]) };
        for &[row, _, _, nb, _] in heads {
            let (bs, rest) = below.split_at(nb as usize);
            below = rest;
            let br = b[row as usize];
            for &[r, at] in bs {
                b[r as usize] -= w[at as usize] * br;
            }
        }
    }

    /// Back again, giving the unknowns. The part `ahead` needs the others in `x`.
    #[inline(always)]
    fn back_v<const W: usize>(&self, w: &[V<W>], inv: &[V<W>], b: &[V<W>], x: &mut [V<W>], ahead: bool) {
        let (which, mut end) = if ahead { (0..self.ahead, self.skip[2]) } else { (self.ahead..self.n, self.right.len()) };
        for (&[row, col, _, _, nr], inv) in self.heads[which.clone()].iter().zip(&inv[which]).rev() {
            let rs = &self.right[end - nr as usize..end];
            end -= nr as usize;
            let mut s = b[row as usize];
            for &[a, j] in rs {
                s -= w[a as usize] * x[j as usize];
            }
            x[col as usize] = s * *inv;
        }
    }
}
