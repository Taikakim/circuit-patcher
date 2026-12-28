// Written by `cargo run --release --example freeze`: do not edit. The circuit `vintage_vca_draft` with its wiring as code.
#![allow(unused_variables, unused_parens, unused_mut)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use super::*;

pub const FINGERPRINT: u64 = 0xc66df54fe1da04ce;
pub const ORDER: Order = Order { ahead: 2, pivots: &[[0, 0], [1, 1]] };

/// # Safety
/// The processor has AVX2 and FMA, and `b` belongs to a circuit with this fingerprint.
#[inline(always)] // into `find`, once per kind of processor
pub unsafe fn pass<L: Lanes, const W: usize>(b: &mut Bank<W>, inputs: &[f64]) -> [bool; W] {
if b.turned {
    b.knobs_moved();
}
let (h, tol) = (b.lane[0].h, b.lane[0].tol);
debug_assert!(inputs.len() == W * b.lane[0].inputs.len() && b.k.len() == 18);
let Places { knobs, v, was, old, ic, ic_t, k, chip, extra, base, inv, per_last, x, last, new, amp, amp_in, amp_out, norton_in, norton_out, q0, q1, q2, q3, q4, q5, di, dg } = Places::<L>::of(b);
let k0 = g(knobs, 0);
let k1 = g(knobs, 1);
p(v, 0, L::all(0.0));
p(v, 1, L::all(12.0));
p(v, 2, L::all(-12.0));
let x1 = L::each(|l| inputs[l * 3 + 0]);
p(v, 3, x1);
let x2 = L::each(|l| inputs[l * 3 + 1]);
p(v, 4, x2);
let x3 = L::each(|l| inputs[l * 3 + 2]);
p(v, 5, x3);
let x4 = g(k, 0);
p(v, 6, x4);
let x5 = g(k, 1);
p(v, 7, x5);
let x6 = g(k, 2);
p(v, 8, x6);
let x7 = g(k, 3);
p(v, 9, x7);
let x8 = g(k, 4);
p(v, 10, x8);
let x9 = g(k, 5);
p(v, 11, x9);
let x10 = g(k, 6);
p(v, 12, x10);
let x11 = g(k, 7);
p(v, 17, x11);
let x12 = g(k, 8);
p(v, 18, x12);
let x13 = g(k, 9);
p(v, 19, x13);
let x14 = g(k, 10);
p(v, 20, x14);
let x15 = g(k, 11);
p(v, 21, x15);
let x16 = x4 * k0;
let x17 = x6 * k0;
let x18 = x5 * k0;
let x19 = L::all(1.0) - x18;
let x20 = x17 * x19;
let x21 = L::all(1.0) + x20;
let x22 = x16 / x21;
p(v, 13, x22);
let x23 = x2 * x7;
let x24 = x22 + x23;
let x25 = x3 * k1;
let x26 = x9 * k1;
let x27 = L::all(1.0) - k1;
let x28 = x26 * x27;
let x29 = x8 + x28;
let x30 = x25 / x29;
let x31 = x24 + x30;
let x32 = most(x31, L::all(0.0));
let x33 = x10 * x32;
p(v, 14, x33);
let x34 = g(ic, 0);
let x35 = -x34;
let x36 = g(ic, 1);
let x37 = g(was, 15);
let x38 = -x37;
let x39 = g(k, 12);
let x40 = x35.more(x39, x38);
let x41 = -x40;
let x42 = g(was, 3);
let x43 = g(was, 16);
let x44 = x42 - x43;
let x45 = g(k, 13);
let x46 = x36.more(x45, x44);
let x47 = -x46;
let x48 = g(extra, 0);
let x49 = x41 + x48;
let x50 = g(extra, 1);
let x51 = x47 + x50;
let x52 = g(k, 14);
let x53 = x49.more(x52, x33);
let x54 = g(k, 15);
let x55 = x51.more(x54, x1);
first_guess::<W>(b, 0);
let mut open = b.by_hand.map(|b| !b);
let mut good = [false; W];
for turn in 0..MOST_PASSES {
b.passes += 1;
let mut held = [false; W];
let may = L::each(|l| open[l] as u8 as f64);
junctions::<W>(b, 0, 0, &open, &mut held);
p(per_last, 0, L::all(1.0));
if settled::<L, W>(L::all(0.0), L::all(0.0), tol, &open, &held) {
for l in 0..W { good[l] |= open[l]; }
break;
}
if !b.careful_step(turn == 0, &mut open, &mut good, &held) { break; }
}
let x56 = g(inv, 1);
let x57 = x55 * x56;
let x58 = g(inv, 0);
let x59 = x53 * x58;
p(v, 15, x59);
p(v, 16, x57);
let x60 = x14 * x59;
let x61 = x57 * x11;
let x62 = x13 * x59;
let x63 = x61 + x62;
let x64 = x12 * x59;
let x65 = L::all(1.0) + x64;
let x66 = x63 / x65;
let x67 = x66.tanh();
let x68 = x60 * x67;
let x69 = most(x68, L::all(-10.0));
let x70 = least(x69, L::all(11.0));
let x71 = x15 * x70;
p(v, 22, x71);
let x72 = g(k, 16);
let x73 = x59 - x37;
p(ic_t, 0, x73.times_less(x72, x34));
let x74 = x1 - x57;
let x75 = x42 - x43;
let x76 = g(k, 17);
let x77 = x74 - x75;
p(ic_t, 1, x77.times_less(x76, x36));
good
}
