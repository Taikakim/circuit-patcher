//! cargo run --release --example freeze    turns the wiring of every circuit into code: src/circuit/bank/frozen/<kind>.rs
use circuit_engine::{blocks, circuit::Circuit};

fn main() {
    for kind in blocks::circuits() {
        let to = format!("{}/src/circuit/bank/frozen/{kind}.rs", env!("CARGO_MANIFEST_DIR"));
        let code = Circuit::freeze(&blocks::spec(kind).unwrap()).unwrap();
        let same = std::fs::read_to_string(&to).is_ok_and(|was| was == code);
        println!("{kind}: {} lines{}", code.lines().count(), if same { ", as before" } else { "" });
        if !same {
            std::fs::write(&to, code).unwrap();
        }
    }
}
