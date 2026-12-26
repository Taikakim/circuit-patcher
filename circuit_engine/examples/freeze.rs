//! cargo run --release --example freeze    turns the wiring of every circuit into code: src/circuit/bank/frozen/<kind>.rs
use circuit_engine::{blocks, circuit::Circuit};

fn main() {
    let staged = blocks::stage::all().map(|(kind, stage)| blocks::stage::printed(stage, kind));
    for spec in blocks::circuits().map(|k| blocks::spec(k).unwrap()).chain(staged) {
        let kind = &spec.kind;
        let to = format!("{}/src/circuit/bank/frozen/{kind}.rs", env!("CARGO_MANIFEST_DIR"));
        let code = Circuit::freeze(&spec).unwrap_or_else(|e| panic!("{kind}: {e}"));
        let same = std::fs::read_to_string(&to).is_ok_and(|was| was == code);
        println!("{kind}: {} lines{}", code.lines().count(), if same { ", as before" } else { "" });
        if !same {
            std::fs::write(&to, code).unwrap();
        }
    }
}
