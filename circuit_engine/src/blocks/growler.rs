//! Growler filter, the same equations as `boomstar_diff/spice/polivoks_v3.py` (VERSION 3, SPICE-checked). Constants and their
//! sources live there and in `spice/circuits/growler.md`. The 6x6 Newton system is eliminated by hand to 2x2.
//! Not included: op-amp noise.
use crate::block::Block;
use std::f64::consts::PI;

const VTO: f64 = 0.0259;
const R24: f64 = 47e3;
const R16: f64 = 47e3;
const R15: f64 = 1e3;
const R25: f64 = 27e3;
const R1314: f64 = 48e3;
const RCOUP: f64 = 100e3;
const CCOUP: f64 = 1e-6;
const VL: f64 = 0.17;
const C: f64 = 16.5e-12;
const A0: f64 = 4e5;
const R_LIM: f64 = 470.568;
const D_IS: f64 = 2.52e-9;
/// `wildness` 1: 0.0517 V, a bare transistor pair, as in the first model of 2026-12-02. See growler_parts.json, WL.
const WILD: f64 = -1.19;
const LIMIT: f64 = 5.0; // V per Newton pass
const D_NVT: f64 = 1.752 * VTO;

#[derive(Default, Clone, Copy)]
struct State {
    y: [f64; 6], // n3 n4 m3 m4 v3 v4
    f3: f64,
    f4: f64,
    w2: f64,
    vc: f64,
    vc_bp: f64,
}

/// Set-current terms; recomputed only when the cutoff voltage changes.
#[derive(Default, Clone, Copy)]
struct Bias {
    cv: f64,
    is: f64,
    imax: f64,
    iq: f64,
    w2: f64,
}

#[derive(Default)]
pub struct Growler {
    h: f64,
    s: State,
    t: State,
    b: Bias,
    ok: bool,
    failed: u64,
}

fn output_stage(d: f64, iq: f64, imax: f64) -> (f64, f64) {
    let e = (d / VTO).clamp(-50.0, 50.0).exp();
    let (sh, ch) = (0.5 * (e - 1.0 / e), 0.5 * (e + 1.0 / e));
    let u = (2.0 * iq * sh / imax).tanh();
    (imax * u, (1.0 - u * u) * 2.0 * iq * ch / VTO)
}

/// Newton step control for the output pair, which is exponential for |drive| < edge and flat beyond. A step may not jump over
/// an edge: from outside it lands on the near edge first, from inside it moves a few V_T at a time and stops at the edge.
fn limit_drive(now: f64, next: f64, edge: f64) -> f64 {
    if now.abs() > edge * 1.0001 {
        if now > 0.0 { next.max(edge) } else { next.min(-edge) }
    } else if now.abs() > edge * 0.9999 && next * now > 0.0 && next.abs() > edge {
        next // on the edge and moving out: free
    } else {
        next.clamp(now - 3.0 * VTO, now + 3.0 * VTO).clamp(-edge, edge)
    }
}

fn diodes(d: f64, r: f64) -> (f64, f64) {
    let (s, d) = (d.signum(), d.abs());
    let mut i = 0.0f64;
    let slope = |i: f64| D_NVT / (i * i + 4.0 * D_IS * D_IS).sqrt() + r;
    for _ in 0..60 {
        let step = (d - D_NVT * (i / (2.0 * D_IS)).asinh() - r * i) / slope(i);
        i += step;
        if step.abs() < 1e-13 + 1e-10 * i {
            break;
        }
    }
    (s * i, 1.0 / slope(i))
}

fn over(n: f64, rail: f64) -> f64 {
    1e-2 * ((n - rail).max(0.0) + (n + rail).min(0.0))
}

impl Block for Growler {
    fn prepare(&mut self, sr: f64) {
        self.h = 1.0 / sr;
        self.b.cv = f64::NAN;
        self.ok = true;
        self.failed = 0;
    }
    fn reset(&mut self) {
        self.s = State::default();
        self.t = self.s;
    }

    fn eval(&mut self, inp: &[f64], k: &[f64], out: &mut [f64]) {
        let (res, drive, rail, limiter) = (k[1], k[2], k[3], k[4] > 0.5);
        // input range and slew rate go down together, so the cutoff stays
        let wl = if k[5] == 0.0 { 1.0 } else { (WILD * k[5]).exp() };
        let cv = inp[1] + k[0];
        if cv != self.b.cv {
            let is = 1.0 / (1.0 / (0.5e-6 * cv.clamp(-40.0, 40.0).exp2()) + 1.0 / 220e-6) + 50e-12;
            self.b = Bias { cv, is, imax: 1.0 / (1.0 / (2000.0 * is) + 1.0 / 12e-3), iq: VTO * is / (2.0 * 1e3 * 15e-6),
                            w2: 2.0 * PI * 1.16e6 * (is / 15e-6).powf(0.46) };
        }
        let Bias { is, imax, iq, w2, .. } = self.b;
        let u = 10.5 * (drive * inp[0] / 10.5).tanh();
        let (rt, rb) = (100.0 + 1e5 * res, 100.0 + 1e5 * (1.0 - res));
        let (ga, gw) = (1.0 / R24 + 1.0 / R16 + 1.0 / R15 + 1.0 / R25, 1.0 / rt + 1.0 / R25 + 1.0 / rb);
        let det = ga * gw - 1.0 / (R25 * R25);
        let (ca_u, ca_4, ca_3) = (gw / det / R24, gw / det / R16, 1.0 / R25 / det / rt);
        let (cw_u, cw_4, cw_3) = (1.0 / R25 / det / R24, 1.0 / R25 / det / R16, ga / det / rt);
        let (ca_d, cw_d) = (1.0 / R25 / det, ga / det);
        let leak = is / (A0 * VL);
        let (kc, kw) = (0.5 * self.h / C, 0.5 * self.h * w2);
        let old = self.s;
        let ratio = if old.w2 > 0.0 { old.w2 / w2 } else { 1.0 };
        let (l3, l4) = ((old.y[0] - old.y[2]) * ratio, (old.y[1] - old.y[3]) * ratio);
        let mut y = self.t.y; // the last trial is the best guess
        let (mut f3, mut f4) = (0.0, 0.0);
        let edge = VTO * (3.0 * imax / (2.0 * iq)).asinh(); // drive at which the output stage is 99.5 % saturated
        self.ok = false;
        for pass in 0..100 {
            let [n3, n4, m3, m4, v3, v4] = y;
            let mut a = ca_u * u + ca_3 * v3 + ca_4 * v4;
            let mut w = cw_u * u + cw_3 * v3 + cw_4 * v4;
            let (mut da3, mut da4, mut dw3, mut dw4, mut id, mut gd) = (ca_3, ca_4, cw_3, cw_4, 0.0, 0.0);
            if limiter {
                (id, gd) = diodes(v3 - w, R_LIM + cw_d);
                a += ca_d * id;
                w += cw_d * id;
                da3 += ca_d * gd * (1.0 - cw_3);
                da4 -= ca_d * gd * cw_4;
                dw3 += cw_d * gd * (1.0 - cw_3);
                dw4 -= cw_d * gd * cw_4;
            }
            let (t3, t4) = ((-a / (VL * wl)).tanh(), (v3 / 48.0 / (VL * wl)).tanh());
            f3 = is * wl * t3 - leak * n3 - over(n3, rail);
            f4 = is * wl * t4 - leak * n4 - over(n4, rail);
            let (s3, s4) = (is * (1.0 - t3 * t3) / VL, is * (1.0 - t4 * t4) / VL);
            let (o3, q3) = output_stage(m3 - v3, iq, imax);
            let (o4, q4) = output_stage(m4 - v4, iq, imax);
            let r0 = n3 - old.y[0] - kc * (old.f3 + f3);
            let r1 = n4 - old.y[1] - kc * (old.f4 + f4);
            let r2 = m3 - old.y[2] - kw * (l3 + n3 - m3);
            let r3 = m4 - old.y[3] - kw * (l4 + n4 - m4);
            let r4 = o3 - ((v3 - w) / rt + v3 / R1314 + id);
            let r5 = o4 - ((v4 - a) / R16 + (v4 - old.vc) / RCOUP);
            let a0 = 1.0 + kc * (leak + if n3.abs() > rail { 1e-2 } else { 0.0 });
            let a1 = 1.0 + kc * (leak + if n4.abs() > rail { 1e-2 } else { 0.0 });
            let (j03, j04, j13) = (kc * s3 * da3, kc * s3 * da4, -kc * s4 / 48.0);
            let j43 = -q3 - ((1.0 - dw3) / rt + 1.0 / R1314 + gd * (1.0 - cw_3));
            let j44 = dw4 / rt + gd * cw_4;
            let j53 = da3 / R16;
            let j54 = -q4 - ((1.0 - da4) / R16 + 1.0 / RCOUP);
            let (den, b) = (1.0 / (1.0 + kw), kw / (1.0 + kw));
            let (m00, m01) = (j43 - q3 * b * j03 / a0, j44 - q3 * b * j04 / a0);
            let (m10, m11) = (j53 - q4 * b * j13 / a1, j54);
            let (c0, c1) = (r4 - q3 * (r2 * den + b * r0 / a0), r5 - q4 * (r3 * den + b * r1 / a1));
            let dm = m00 * m11 - m01 * m10;
            let (dv3, dv4) = ((c0 * m11 - m01 * c1) / dm, (m00 * c1 - c0 * m10) / dm);
            let (dn3, dn4) = ((r0 - j03 * dv3 - j04 * dv4) / a0, (r1 - j13 * dv3) / a1);
            let mut d = [dn3, dn4, r2 * den + b * dn3, r3 * den + b * dn4, dv3, dv4];
            d.iter_mut().for_each(|d| *d = d.clamp(-LIMIT, LIMIT));
            for (m, v) in [(2, 4), (3, 5)] {
                let now = y[m] - y[v];
                d[v] = d[m] - (now - limit_drive(now, now - (d[m] - d[v]), edge));
            }
            // When one step can carry an integrator across its whole range, full steps can bounce between the two saturated
            // sides of the input stage for ever; shorter ones settle in between.
            let damp = if pass < 20 { 1.0 } else if pass < 50 { 0.5 } else { 0.2 };
            let mut big = 0.0f64;
            for (y, d) in y.iter_mut().zip(d) {
                *y -= damp * d;
                big = big.max(d.abs());
            }
            if big < 1e-9 {
                self.ok = true;
                break;
            }
        }
        if !y.iter().all(|v| v.is_finite()) {
            self.ok = false;
            y = old.y; // never let one bad sample poison the state
            (f3, f4) = (old.f3, old.f4);
        }
        // At low rates a violent cutoff jump makes the trapezoid rule overshoot on the fast pole; no node can pass the supply.
        y[2..].iter_mut().for_each(|v| *v = v.clamp(-rail - 1.5, rail + 1.5));
        let kv = self.h / (RCOUP * CCOUP);
        let vc = old.vc + (y[5] - old.vc) * kv;
        let vc_bp = old.vc_bp + (y[4] - old.vc_bp) * kv;
        self.t = State { y, f3, f4, w2, vc, vc_bp };
        out[0] = 10.5 * (11.0 * (y[5] - vc) / 10.5).tanh();
        out[1] = 10.5 * (11.0 * (y[4] - vc_bp) / 10.5).tanh();
        out[2] = y[5];
    }

    fn commit(&mut self) {
        self.s = self.t;
        self.failed += !self.ok as u64;
    }
    fn failures(&self) -> u64 {
        self.failed
    }
}
