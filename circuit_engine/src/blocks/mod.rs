//! Block registry. Adding a block = one JSON description in `blocks/`, one Rust file here, one line in the table.
mod basic;
mod polivoks;

use crate::block::{Block, BlockSpec};

type Make = fn() -> Box<dyn Block>;

const TABLE: &[(&str, &str, Make)] = &[
    ("host", include_str!("../../blocks/host.json"), || Box::<basic::Host>::default()),
    ("out", include_str!("../../blocks/out.json"), || Box::new(basic::Out)),
    ("vco", include_str!("../../blocks/vco.json"), || Box::<basic::Vco>::default()),
    ("env", include_str!("../../blocks/env.json"), || Box::<basic::Env>::default()),
    ("vca", include_str!("../../blocks/vca.json"), || Box::new(basic::Vca)),
    ("polivoks", include_str!("../../blocks/polivoks.json"), || Box::<polivoks::Polivoks>::default()),
];

pub fn kinds() -> impl Iterator<Item = &'static str> {
    TABLE.iter().map(|t| t.0)
}

pub fn spec(kind: &str) -> Option<BlockSpec> {
    static ALL: std::sync::OnceLock<Vec<BlockSpec>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| TABLE.iter().map(|t| serde_json::from_str(t.1).unwrap_or_else(|e| panic!("blocks/{}.json: {e}", t.0))).collect());
    all.iter().find(|s| s.kind == kind).cloned()
}

pub fn create(kind: &str) -> Option<Box<dyn Block>> {
    TABLE.iter().find(|t| t.0 == kind).map(|t| (t.2)())
}
