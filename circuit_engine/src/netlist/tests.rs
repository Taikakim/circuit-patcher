use super::*;

fn drawn(id: &str, value: &str, symbol: &str, pins: &[(&str, &str, &str)]) -> Drawn {
    Drawn { id: id.into(), value: value.into(), symbol: symbol.into(), pins: pins.iter().map(|(n, name, net)| Pin { number: n.to_string(), name: name.to_string(), net: net.to_string() }).collect() }
}
/// The way KiCad writes it.
fn written(parts: &[Drawn]) -> String {
    let mut nets: BTreeMap<&str, String> = BTreeMap::new();
    for p in parts {
        for n in &p.pins {
            *nets.entry(&n.net).or_default() += &format!(r#"(node (ref "{}") (pin "{}") (pinfunction "{}") (pintype "passive"))"#, p.id, n.number, n.name);
        }
    }
    let comps: String = parts.iter().map(|p| format!(r#"(comp (ref "{}") (value "{}") (libsource (lib "Device") (part "{}") (description "a \"part\"")))"#, p.id, p.value, p.symbol)).collect();
    format!(r#"(export (version "E") (components {comps}) (nets {}))"#, nets.iter().enumerate().map(|(i, (n, x))| format!(r#"(net (code "{i}") (name "{n}") {x})"#)).collect::<String>())
}
fn ask(ins: &[&str], outs: &[&str]) -> Ask {
    Ask { inputs: ins.iter().map(|i| (i.to_string(), Signal::Audio)).collect(), outputs: outs.iter().map(|o| o.to_string()).collect(), ..Default::default() }
}
fn res(id: &str, value: &str, a: &str, b: &str) -> Drawn {
    drawn(id, value, "R", &[("1", "", a), ("2", "", b)])
}
fn said(i: &Import) -> String {
    format!("{:?}", i.report())
}

/// One of our own circuits, written by KiCad's rules and read again, is the same circuit.
#[test]
fn there_and_back() {
    let was: Value = serde_json::from_str(include_str!("../../circuits/arp2600_vca.json")).unwrap();
    let mut parts = vec![];
    for p in was["parts"].as_array().unwrap() {
        let (symbol, pins): (&str, &[(&str, &str)]) = match p["kind"].as_str().unwrap() {
            "res" => ("R", &[("1", ""), ("2", "")]), "cap" => ("C", &[("1", ""), ("2", "")]), "pot" => ("R_Potentiometer", &[("1", ""), ("2", ""), ("3", "")]),
            "npn" => ("Q_NPN_CBE", &[("1", "C"), ("2", "B"), ("3", "E")]), "pnp" => ("Q_PNP_CBE", &[("1", "C"), ("2", "B"), ("3", "E")]),
            "opamp" => ("Opamp", &[("3", "+"), ("2", "-"), ("6", "")]), _ => continue,
        };
        let net = |n: &str| match n { "0" => "GND".into(), "vp15" => "+15V".into(), "vn15" => "-15V".into(), n => format!("/{n}") };
        let nets: Vec<String> = p["nodes"].as_array().unwrap().iter().map(|n| net(n.as_str().unwrap())).collect();
        let pins: Vec<(&str, &str, &str)> = pins.iter().zip(&nets).map(|(p, n)| (p.0, p.1, n.as_str())).collect();
        let value = p["value"].as_str().unwrap();
        parts.push(drawn(p["ref"].as_str().unwrap(), if value == "TL074 +-15V" { "TL071" } else { value }, symbol, &pins));
    }
    let ids = |k: &str| was[k].as_array().unwrap().iter().map(|i| i["id"].as_str().unwrap()).collect::<Vec<_>>();
    let got = Import::new(&read(&written(&parts)).unwrap(), &ask(&ids("inputs"), &ids("outputs"))).unwrap();
    assert!(got.holes.is_empty() && parts.len() > 30, "{}", said(&got));
    for p in was["parts"].as_array().unwrap().iter().filter(|p| parts.iter().any(|d| p["ref"] == d.id.as_str())) {
        let q = got.parts.iter().find(|q| p["ref"] == q.id.as_str()).unwrap();
        let mut nodes: Vec<&str> = q.nodes.iter().map(|n| match n.as_str() { "p15v" => "vp15", "m15v" => "vn15", n => n }).collect();
        if p["nodes"] != json!(nodes) && ["res", "cap", "pot"].contains(&q.kind) { nodes.reverse(); }
        assert!(p["kind"] == q.kind && p["nodes"] == json!(nodes), "{p} {} {:?}", q.kind, q.nodes);
        let value = p["value"].as_str().unwrap();
        assert!(q.value == value || number(&q.value, q.kind == "cap") == number(value, q.kind == "cap"), "{p} {}", q.value);
    }
    let kind = crate::blocks::own::register(&got.json("back", "")).unwrap();
    crate::blocks::create(&kind, &Default::default()).unwrap();
}

#[test]
fn an_unfinished_drawing_says_what_is_missing() {
    let draw = [res("R1", "4k7", "/in", "/a"), res("R2", "10k", "/a", "/chip"), drawn("C1", "0.1uF", "C", &[("1", "", "/b"), ("2", "", "/c")]), res("R3", "1M", "/c", "/out"),
        drawn("Q1", "BC337", "Q_NPN_CBE", &[("1", "C", "/out"), ("2", "B", "/a"), ("3", "E", "GND")]), res("R4", "?", "/a", "GND"), drawn("U1", "TL072", "TL072", &[("3", "+", "/a")])];
    let got = Import::new(&read(&written(&draw)).unwrap(), &ask(&["in"], &["out"])).unwrap();
    assert_eq!(got.parts[0].value, "4.7k");
    assert!(got.holes.len() == 1 && got.holes[0].id == "R4");
    let said = said(&got);
    for words in ["can't read the value '?'", "Q1: BC337 plays as 2N3904", "U1a: not wired"] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(got.parts.iter().filter(|p| p.status == "OPEN").map(|p| p.nodes[0].as_str()).collect::<Vec<_>>(), ["b"]);
}

#[test]
fn spice_lines() {
    let text = "a title\nVin in 0 AC 1\nV1 vcc 0 DC 12\nR1 vcc c 10k\nQ1 c b 0 mine\n.model mine NPN(BF=100)\nC1 in b\n+ 100n\nR2 b 0 1meg ; bias\nX1 c 0 thing\n.subckt thing 1 2\nR9 1 2 1k\n.ends\n.end\n";
    let got = Import::new(&read(text).unwrap(), &ask(&["in"], &["c"])).unwrap();
    let parts: Vec<_> = got.parts.iter().map(|p| (p.id.as_str(), p.kind, p.value.as_str())).collect();
    assert_eq!(parts, [("V1", "volts", "12"), ("R1", "res", "10k"), ("Q1", "npn", "2N3904"), ("C1", "cap", "100n"), ("R2", "res", "1M")]);
    assert!(got.holes.len() == 1 && got.holes[0].id == "X1" && said(&got).contains("Vin: left out, the jack takes its place"));
}

#[test]
fn two_boards_joined_by_a_plug() {
    let boards = [res("R1", "1k", "/in", "/a"), res("R2", "2k", "/b", "/out"), drawn("P9", "", "Conn_01x02", &[("1", "", "/a"), ("2", "", "GND")]), drawn("J9", "", "Conn_01x02", &[("1", "", "/b"), ("2", "", "Net-(J9-Pad2)")])];
    let mut a = ask(&["in"], &["out"]);
    assert!(said(&Import::new(&boards, &a).unwrap()).contains("NOTHING REACHES 'out'"));
    a.joins = vec![("P9".into(), "J9".into())];
    let got = Import::new(&boards, &a).unwrap();
    assert!(!said(&got).contains("NOTHING REACHES") && got.parts[0].nodes[1] == got.parts[1].nodes[0]);
    a.outputs = vec!["/b".into()]; // a net that is a jack keeps its name
    assert_eq!(Import::new(&boards, &a).unwrap().outputs, ["b"]);
    a.outputs = vec!["/a".into(), "/b".into(), "out".into()]; // both ends of the plug: one jack
    assert_eq!(Import::new(&boards, &a).unwrap().outputs, ["a", "out"]);
}

#[test]
fn a_supply_whose_name_says_nothing() {
    let draw = [res("R1", "1k", "VCC", "/out"), res("R2", "1k", "/out", "GND")];
    let mut a = ask(&[], &["out"]);
    assert!(Import::new(&draw, &a).unwrap().parts.iter().all(|p| p.kind != "volts"));
    a.supplies.insert("VCC".into(), -9.0);
    let got = Import::new(&draw, &a).unwrap();
    assert_eq!((got.parts[0].kind, got.parts[0].value.as_str()), ("volts", "0-9"));
    a.supplies.insert("VCC".into(), 0.0);
    assert_eq!(Import::new(&draw, &a).unwrap().parts[0].nodes[0], "0");
}

#[test]
fn a_socket_behind_a_resistor_gives_its_name() {
    let draw = [drawn("J_A1", "", "Conn_01x02", &[("1", "Pin_1", "Net-(J_IN_L1-PadT)"), ("2", "Pin_2", "/out")]), drawn("J_IN_L1", "", "AudioJack2", &[("S", "", "GND"), ("T", "", "Net-(J_IN_L1-PadT)")]), res("R1", "1k", "Net-(J_IN_L1-PadT)", "/out"), res("R2", "1k", "/out", "GND"),
        drawn("J2", "", "Conn_01x03", &[("1", "Pin_1", "Net-(J2-Pin_1)"), ("2", "Pin_2", "/out"), ("3", "Pin_3", "unconnected-(J2-Pin_3)")]), res("R3", "1k", "Net-(J2-Pin_1)", "/out")];
    let at = at_connectors(&draw);
    assert_eq!(at.iter().map(|a| (a.1.as_str(), a.2.as_str())).collect::<Vec<_>>(), [("J_IN_L1", "IN_L"), ("J2", "J2_Pin_1")]);
    let mut a = ask(&["Net-(J_IN_L1-PadT)"], &["out"]);
    a.called = at.into_iter().map(|a| (a.0, a.2)).collect();
    assert_eq!(Import::new(&draw, &a).unwrap().inputs[0].0, "in_l");
    // a net inside has that name too: whatever is asked for, each is called the same
    let draw = [&draw[..], &[res("R4", "1k", "/IN_L", "/out"), res("R5", "1k", "/in-l", "GND")]].concat();
    let names = |ins: &[&str]| { let b = Ask { called: a.called.clone(), ..ask(ins, &["out"]) }; Import::new(&draw, &b).unwrap().names().clone() };
    let first = names(&[]);
    assert!(first["Net-(J_IN_L1-PadT)"] == "in_l" && first["/IN_L"] == "in_l_2");
    for ins in [&["/IN_L"][..], &["/in-l", "/IN_L"], &["Net-(J_IN_L1-PadT)"]] {
        assert_eq!(names(ins), first);
    }
}

#[test]
fn values_as_people_write_them() {
    for (text, cap, is) in [("4k7", false, "4.7k"), ("4R7", false, "4.7"), ("10K", false, "10k"), ("1meg", false, "1M"), ("2.2M", false, "2.2M"), ("100nF/50V", true, "100n"), ("0,1µF", true, "0.1u"), ("470 ohm", false, "470"),
        ("2.2mF", true, "2200u"), ("0", false, "0"), (".5", false, ".5"), ("10ohm", false, "10"), ("4n7", true, "4.7n")] {
        assert_eq!(number(text, cap).as_deref(), Some(is), "{text}");
    }
    for (text, cap) in [("", false), ("?", false), ("10k", true), ("10n", false), ("DNP", false), ("1.2.3", false), ("4.", false), ("k", false), ("é", false), ("10é", false), ("1megé", false)] {
        assert_eq!(number(text, cap), None, "{text}");
    }
    for (net, v) in [("+12V", Some(12.0)), ("/-15V", Some(-15.0)), ("3V3", Some(3.3)), ("+3.3V", Some(3.3)), ("GND", Some(0.0)), ("VCC", None), ("OUT", None), ("V", None), ("1V2V3", None), ("+", None)] {
        assert_eq!(volts(net), v, "{net}");
    }
    let pot = |value| { let i = Import::new(&[drawn("RV1", value, "R_Potentiometer", &[("1", "", "GND"), ("2", "", "w"), ("3", "", "in")])], &ask(&["in"], &["w"])).unwrap(); i.parts.first().map(|p| (p.value.clone(), p.audio, p.nodes[0].clone())) };
    assert_eq!(pot("B100k"), Some(("100k".into(), false, "in".into())));
    assert_eq!(pot("A10K"), Some(("10k".into(), true, "in".into())));
    assert_eq!(pot("100kA"), Some(("100k".into(), true, "in".into())));
}

/// A file can hold anything: cut short, garbled, or not a netlist at all.
#[test]
fn no_file_makes_it_panic() {
    let whole = written(&[res("R1", "1k", "/in", "/out"), drawn("U1", "LM13700", "LM13700", &[("1", "", "/in"), ("3", "", "/out")]), drawn("RV1", "A10k", "R_POT", &[("1", "", "/in"), ("2", "", "GND"), ("3", "", "/out")]),
        drawn("V1", "é", "V", &[("1", "", "/x"), ("2", "", "GND")]), drawn("D1", "", "D", &[("1", "", "/x"), ("7", "", "/in")]), drawn("Qé", "BCé", "", &[("1", "C", "/x"), ("2", "B", "/in"), ("3", "E", "/in")])]);
    let spice = "t\nR1 in out 1k\nV1 a\nQ\nX\nX1 a\nJ1 a b c d\n+\n+ + +\nC1 in out é\n.model\n.model a\n;\n,\né a b\n";
    let mut dice = 1u64;
    let mut roll = |n: usize| { dice = dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (dice >> 33) as usize % n };
    let mut played = 0;
    for text in [whole.as_str(), spice] {
        for n in 0..3000 {
            let mut t: Vec<char> = text.chars().collect();
            for _ in 0..roll(4) {
                let (a, b) = (roll(t.len()), roll(t.len()));
                match roll(4) { 0 => t.truncate(a.max(8)), 1 => t.swap(a, b), 2 => { t.remove(a); } _ => t[a] = "()\"\\ \n+0é"[..].chars().nth(roll(9)).unwrap() }
            }
            let t: String = if n == 0 { text.into() } else { t.into_iter().collect() };
            let Ok(parts) = read(&t) else { continue };
            if let Ok(i) = Import::new(&parts, &ask(&["in"], &["out"])) {
                i.report();
                played += crate::blocks::own::register(&i.json("x", "")).is_ok() as usize;
            }
        }
    }
    assert!(played > 500, "{played}");
    assert!(read(&"(".repeat(100_000)).is_err() && read("").is_err() && read("(kicad_sch (version 1))").is_err_and(|e| e.contains("Export")));
}
