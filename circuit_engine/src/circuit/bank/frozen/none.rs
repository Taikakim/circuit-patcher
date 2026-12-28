//! In place of `frozen` on processors its code is not made for: the general solver does everything.
use super::*;
use crate::circuit::lu::Order;

pub(super) type Pass<const W: usize> = unsafe fn(&mut Bank<W>, &[f64]) -> [bool; W];
pub(super) struct F64x2;
pub(super) type Codes<const W: usize> = [Option<Pass<W>>; 2];
pub(super) struct F64x4;
pub(super) struct F64x8;
pub(super) fn find<L, const W: usize>(_: u64) -> Codes<W> {
    [None; 2]
}
pub(in crate::circuit) fn order(_: &str) -> Option<Order> {
    None
}
pub(super) fn amplifier_numbers<const W: usize>(_: &[OpampV], _: f64) -> Vec<f64> {
    vec![]
}
