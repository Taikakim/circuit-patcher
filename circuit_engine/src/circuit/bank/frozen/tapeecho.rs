use super::*;
pub const FINGERPRINT: u64 = 0x1;
pub const ORDER: Order = Order { ahead: 0, pivots: &[] };
pub unsafe fn pass<L: Lanes, const W: usize>(_: &mut Bank<W>, _: &[f64], _: &[f64]) -> [bool; W] { [false; W] }
