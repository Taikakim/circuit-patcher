// Owner: SENDAI (created 2026-12-23). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md
//! Live circuit engine. A `Patch` (data: blocks + cables) is built into an `Engine` off the audio thread; the audio thread
//! only calls `process` and `adopt`, neither of which allocates.
//!
//! Depth is open-ended because the engine knows nothing about what is inside a block: a `Block` can be a whole filter, one
//! op-amp stage, or later a solver for an arbitrary netlist. All signals are volts, f64.
pub mod block;
pub mod blocks;
pub mod circuit;
pub mod engine;
pub mod netlist;
pub mod patch;
pub mod poly;

pub use block::{Block, BlockSpec};
pub use engine::Engine;
pub use patch::{Cable, Instance, Patch};
pub use poly::Poly;
