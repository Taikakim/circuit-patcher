use super::*;
use crate::block::Block;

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
        ("2.2mF", true, "2200u"), ("0", false, "0"), (".5", false, ".5"), ("10ohm", false, "10"), ("4n7", true, "4.7n"), ("10N", true, "10n"), ("3N9", true, "3.9n"), ("10UF", true, "10u"), ("100P", true, "100p")] {
        assert_eq!(number(text, cap).as_deref(), Some(is), "{text}");
    }
    for (text, cap) in [("", false), ("?", false), ("10k", true), ("10n", false), ("10N", false), ("DNP", false), ("1.2.3", false), ("4.", false), ("k", false), ("é", false), ("10é", false), ("1megé", false)] {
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
        drawn("U2", "CEM3320", "", &[("1", "", "/in"), ("2", "", "/x"), ("3", "", "GND"), ("6", "", "/x"), ("7", "", "/out"), ("8", "", "/in"), ("9", "", "/x"), ("12", "", "/x"), ("14", "", "+12V"), ("18", "", "é")]), drawn("V1", "é", "V", &[("1", "", "/x"), ("2", "", "GND")]), drawn("D1", "", "D", &[("1", "", "/x"), ("7", "", "/in")]), drawn("Qé", "BCé", "", &[("1", "C", "/x"), ("2", "B", "/in"), ("3", "E", "/in")])]);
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

/// The Digisound filter, drawn with a 3320 as one part, plays like our own parts list of it.
#[test]
fn a_chip_from_a_file_plays_like_the_circuit_made_by_hand() {
    let was: Value = serde_json::from_str(include_str!("../../circuits/chip_vcf.json")).unwrap();
    let net = |n: &str| match n { "0" => "GND".into(), "vp15" => "+15V".into(), "vn15" => "-15V".into(), n => format!("/{n}") };
    let mut parts = vec![res("REE", "1.5k", "-15V", "/vee")];
    for p in was["parts"].as_array().unwrap() {
        let (id, kind) = (p["ref"].as_str().unwrap(), p["kind"].as_str().unwrap());
        let (symbol, pins): (&str, &[&str]) = match kind { _ if id.starts_with("IC_") => continue, "res" => ("R", &["1", "2"]), "cap" => ("C", &["1", "2"]), "pot" => ("R_Potentiometer", &["1", "2", "3"]), "opamp" => ("Opamp", &["3", "2", "6"]), _ => continue };
        let nets: Vec<String> = p["nodes"].as_array().unwrap().iter().map(|n| net(n.as_str().unwrap())).collect();
        let value = p["value"].as_str().unwrap();
        parts.push(drawn(id, if kind == "opamp" { "TL071" } else { value }, symbol, &pins.iter().zip(&nets).map(|(p, n)| (*p, "", n.as_str())).collect::<Vec<_>>()));
    }
    let chip = chips::find("AS3320", "").unwrap();
    let nets: Vec<(&String, String)> = chip.pins.iter().map(|(n, name)| (n, net(match name.as_str() { "gnd" => "0", "vcc" => "vp15", n => n }))).collect();
    parts.push(drawn("IC3", "AS3320", "DIP18", &nets.iter().map(|(n, net)| (n.as_str(), "", net.as_str())).collect::<Vec<_>>()));
    let ids = |k: &str| was[k].as_array().unwrap().iter().map(|i| i["id"].as_str().unwrap()).collect::<Vec<_>>();
    let got = Import::new(&read(&written(&parts)).unwrap(), &ask(&ids("inputs"), &ids("outputs"))).unwrap();
    assert!(got.holes.is_empty() && got.parts.iter().all(|p| p.status != "OPEN") && !said(&got).contains("NOTHING") && said(&got).contains("IC3: AS3320 plays as CEM3320"), "{}", said(&got));

    let ours: crate::BlockSpec = serde_json::from_value(was.clone()).unwrap();
    let mut theirs: crate::BlockSpec = serde_json::from_value(got.json("back", "")).unwrap();
    theirs.kind = "file back".into();
    // the same place for every knob, and the same course of each
    let set = |id: &str| match id { "cutoff" => 0.6, "resonance" => 0.7, "level" | "level2" => 0.5, "cv1_amount" => 0.4, _ => ours.knobs.iter().find(|k| k.id == id).unwrap().default };
    let mut spec = [ours.clone(), theirs];
    for p in was["parts"].as_array().unwrap().iter().filter(|p| p["kind"] == "pot") {
        let id = p["ref"].as_str().unwrap();
        let k = spec[1].knobs.iter_mut().find(|k| k.id == id.to_lowercase()).unwrap();
        k.default = set(p["knob"].as_str().unwrap());
        let mine = ours.parts.iter().find(|q| q.id == id).unwrap().clone();
        let part = spec[1].parts.iter_mut().find(|q| q.id == id).unwrap();
        *part = crate::block::Part { knob: part.knob.clone(), nodes: part.nodes.clone(), ..mine };
    }
    spec[0].knobs.iter_mut().for_each(|k| k.default = set(&k.id));
    let rate = 96e3;
    let mut heard: Vec<Vec<f64>> = vec![];
    for s in &spec {
        let mut c = crate::circuit::Circuit::build(s, &Default::default()).unwrap();
        c.prepare(rate);
        let knobs: Vec<f64> = s.knobs.iter().map(|k| k.default).collect();
        let mut o = [0.0];
        heard.push((0..19200).map(|n| {
            let t = n as f64 / rate;
            let x: Vec<f64> = s.inputs.iter().map(|i| match i.id.as_str() { "in" => 10.0 * (t * 110.0).fract() - 5.0, "cv1" => 2.0 * (t * 220.0 * std::f64::consts::TAU).sin(), _ => 0.0 }).collect();
            c.eval(&x, &knobs, &mut o);
            c.commit();
            o[0]
        }).collect());
        assert_eq!(c.failures(), 0);
    }
    let (most, off) = (heard[0].iter().fold(0.0f64, |m, v| m.max(v.abs())), heard[0].iter().zip(&heard[1]).fold(0.0f64, |m, (a, b)| m.max((a - b).abs())));
    assert!(most > 1.0 && off < 1e-3 * most, "{off} of {most} V");
}

#[test]
fn a_chip_with_loose_ends_still_starts() {
    // two of four stages used, the supply's name says nothing, one pin is not even in the netlist
    let mut pins: Vec<(String, String, String)> = chips::find("CEM3320", "").unwrap().pins.iter().filter(|p| p.0 != "8").map(|(n, _)| (n.clone(), String::new(), format!("unconnected-(U1-Pad{n})"))).collect();
    for (n, net) in [("1", "/a"), ("7", "/b"), ("3", "GND"), ("14", "VCC"), ("5", "/c"), ("12", "GND")] { pins.iter_mut().find(|p| p.0 == n).unwrap().2 = net.into(); }
    let pins: Vec<_> = pins.iter().map(|p| (p.0.as_str(), p.1.as_str(), p.2.as_str())).collect();
    let draw = [res("R1", "100k", "/in", "/a"), res("R2", "100k", "/a", "/b"), res("R3", "1k", "/b", "/out"), drawn("C1", "1n", "C", &[("1", "", "/c"), ("2", "", "GND")]), drawn("U1", "", "CEM3320", &pins)];
    let mut a = ask(&["in"], &["out"]);
    let got = said(&Import::new(&draw, &a).unwrap());
    assert!(got.contains("Mark 'vcc' as supply") && got.contains("pin 8 not in the netlist"), "{got}");
    a.supplies.insert("VCC".into(), 12.0);
    let got = Import::new(&draw, &a).unwrap();
    assert!(!said(&got).contains("as supply"));
    let kind = crate::blocks::own::register(&got.json("loose", "")).unwrap();
    let mut b = crate::blocks::create(&kind, &Default::default()).unwrap();
    b.prepare(48e3);
    let mut o = [0.0];
    (0..2000).for_each(|_| { b.eval(&[0.0], &[], &mut o); b.commit(); });
    // at rest R2 carries the chip's own 48.7 uA and the 6.5 uA that R1 takes to ground, less what the cell's 1 megohm brings: (x - 0.65)/100k = 55.2u - (x - 5.52)/1M
    assert!((o[0] - 6.11).abs() < 0.03, "{}", o[0]);
}

#[test]
fn chip_files_say_what_is_wrong() {
    let text = include_str!("../../chips/README.md");
    let good = text.split("```json").nth(1).unwrap().split("```").next().unwrap();
    let c = Chip::read(good).unwrap();
    for (change, words) in [((r#""1meg""#, r#""1 mug""#), "rin: can't read"), ((r#"["in", "gnd"]"#, r#"["in"]"#), "has 2 nodes"), (("max(in,1)", "max(inn,1)"), "gain: 'inn'"), ((r#""kind": "res""#, r#""kind": "coil""#), "no part of the kind 'coil'"),
        ((r#""supplies": ["vcc"]"#, r#""supplies": ["vdd"]"#), "no pin is called 'vdd'"), ((r#""1": "in""#, r#""1": "0""#), "can't be the name"), ((r#""what""#, r#""whta""#), "whta"), ((r#""ref": "rout""#, r#""ref": "rin""#), "of its own")] {
        assert!(good.contains(change.0), "{change:?}");
        let e = Chip::read(&good.replace(change.0, change.1)).unwrap_err();
        assert!(e.contains(words), "{e}");
    }
    // the user's go first and are found by any of their names, but numbers in numbers are not
    assert!(chips::find("BUF1", "").is_none());
    chips::set_own(vec![std::sync::Arc::new(c)]);
    assert_eq!(chips::find("BUF1A", "").unwrap().chip, "Buffer 1");
    chips::set_own(vec![]);
    for (value, is) in [("CEM3320P", true), ("as3320", true), ("33200", false), ("13320", false), ("332", false)] {
        assert_eq!(chips::find(value, "").is_some(), is, "{value}");
    }
    assert_eq!(chips::renamed("2.5m*max(a, 1meg)-exp (b)/a1+1e-3", &mut |w| (w == "a" || w == "b").then(|| "ä_9".into())), "2.5m*max(ä_9, 1meg)-exp (ä_9)/a1+1e-3");
}

/// What the format promises, the engine builds: one part of every kind, with every model it names.
#[test]
fn every_kind_in_a_chip_file_can_be_built() {
    for (kind, count, named) in chips::KINDS {
        let values: Vec<&str> = if named { crate::circuit::models::names(kind).to_vec() } else if kind == "latch" { vec!["n0; 0-n0"] } else { vec!["1u"] };
        for value in values {
            let nodes: Vec<String> = (0..count).map(|n| format!("n{n}")).collect();
            let mut parts = vec![json!({"ref": "x", "kind": kind, "value": value, "nodes": nodes})];
            parts.extend(nodes.iter().enumerate().map(|(n, node)| json!({"ref": format!("r{n}"), "kind": "res", "value": "10k", "nodes": [node, "gnd"]})));
            let file = json!({"chip": "Test", "called": ["TEST"], "pins": {"1": "n0", "2": "gnd"}, "parts": parts}).to_string();
            let chip = Chip::read(&file).unwrap_or_else(|e| panic!("{kind} {value}: {e}"));
            let draw = [res("R1", "10k", "/in", "/a"), res("R2", "10k", "/a", "/out"), drawn("U1", "x", "", &[("1", "", "/a"), ("2", "", "GND")])];
            let mut i = Import::new(&draw, &ask(&["in"], &["out"])).unwrap();
            i.chip(&draw[2], &chip).unwrap();
            i.tie();
            let made = crate::blocks::own::register(&i.json("kinds", "")).and_then(|k| crate::blocks::create(&k, &Default::default()).map(|_| ()));
            assert!(made.is_ok(), "{kind} {value}: {made:?}");
        }
    }
}

/// The data sheet's typical circuit: 30k in, 30k back over an op-amp.
#[test]
fn a_2164_follows_its_data_sheet() {
    let pins: Vec<(String, &str)> = (1..=16).map(|n| (n.to_string(), match n { 2 => "/i", 3 => "/cv", 4 => "/o", 8 => "GND", 9 => "-15V", 16 => "+15V", _ => "" })).collect();
    let nets: Vec<String> = pins.iter().map(|p| if p.1.is_empty() { format!("unconnected-(U1-Pad{})", p.0) } else { p.1.into() }).collect();
    let chip = drawn("U1", "V2164D", "SSM2164", &pins.iter().zip(&nets).map(|(p, n)| (p.0.as_str(), "", n.as_str())).collect::<Vec<_>>());
    let draw = [res("R1", "30k", "/in", "/i"), res("R2", "10k", "/o", "/out"), drawn("U2", "TL071", "TL071", &[("3", "", "GND"), ("2", "", "/o"), ("6", "", "/out"), ("7", "", "+15V"), ("4", "", "-15V")]), chip];
    let got = Import::new(&draw, &ask(&["in", "cv"], &["out"])).unwrap();
    assert!(!said(&got).contains("LEFT OUT") && !said(&got).contains("NOTHING"), "{}", said(&got));
    let kind = crate::blocks::own::register(&got.json("vca", "")).unwrap();
    let mut b = crate::blocks::create(&kind, &Default::default()).unwrap();
    b.prepare(48e3);
    let mut gain = |x: f64, cv: f64| {
        let mut o = [0.0];
        (0..200).for_each(|_| { b.eval(&[x, cv], &[], &mut o); b.commit(); });
        o[0] / x * 3.0
    };
    // inverted, 33 mV per dB, no more than +20 dB and no less than -100
    for (cv, db) in [(0.0, 0.0), (0.33, -10.0), (1.32, -40.0), (-0.33, 10.0), (-0.66, 20.0), (-2.0, 20.0)] {
        let g = gain(0.5, cv);
        assert!(g < 0.0 && ((-g).log10() * 20.0 - db).abs() < 0.1, "{cv} V: {g}");
    }
    assert!(gain(0.5, 5.0).abs() < 3e-3, "{}", gain(0.5, 5.0)); // the op-amp's own offset is in it
    // at 0.46 mA it has begun to give way
    let bend = gain(13.8, 0.0) / gain(0.5, 0.0);
    assert!((0.95..0.97).contains(&bend), "{bend}");
}

#[test]
fn an_unknown_chip_works_like_another_or_is_bypassed() {
    // a made-up double op-amp: an inverting stage of gain 10, its other half not wired
    let pins = [("1", "", "/out"), ("2", "", "/a"), ("3", "", "GND"), ("4", "", "-15V"), ("5", "", "unconnected-(U1-5)"), ("6", "", "unconnected-(U1-6)"), ("7", "", "unconnected-(U1-7)"), ("8", "", "+15V"), ("9", "", "/a")];
    let draw = [res("R1", "10k", "/in", "/a"), res("R2", "100k", "/a", "/out"), drawn("U1", "Xy99", "Mystery", &pins)];
    let mut a = ask(&["in"], &["out"]);
    let gain = |a: &Ask| {
        let i = Import::new(&draw, a).unwrap();
        let kind = crate::blocks::own::register(&i.json("stand", "Told.")).unwrap();
        let mut b = crate::blocks::create(&kind, &Default::default()).unwrap();
        b.prepare(48e3);
        let mut at = |x: f64| { let mut o = [0.0]; (0..500).for_each(|_| { b.eval(&[x], &[], &mut o); b.commit(); }); o[0] };
        (at(0.1) - at(0.0)) / 0.1
    };
    let u = Import::unknown(&draw);
    assert!(u.len() == 1 && u[0].called == "XY99" && u[0].ids == ["U1"] && u[0].pins.len() == 9, "{u:?}");
    assert!(said(&Import::new(&draw, &a).unwrap()).contains("U1 Xy99: not a part this tool knows"));

    a.stands.insert("XY99".into(), Stand::Like("TL072".into()));
    let i = Import::new(&draw, &a).unwrap();
    let text = said(&i);
    assert!(text.contains("U1: XY99 works like TL072, pin for pin. A TL072 has no pin 9") && !text.contains("LEFT OUT"), "{text}");
    assert!(i.parts.iter().filter(|p| p.kind == "opamp").all(|p| p.status == "GENERIC" && p.role.starts_with("in place of U1")));
    assert!(i.json("x", "Told.")["what"].as_str().unwrap().starts_with("Told. Stand-ins: U1: XY99 works like TL072"));
    assert!((gain(&a) + 10.0).abs() < 0.05, "{}", gain(&a));
    assert_eq!(Import::unknown(&draw), u, "it can still be changed");

    a.stands.insert("XY99".into(), Stand::Wires(vec![("2".into(), "1".into()), ("".into(), "3".into())]));
    assert!(said(&Import::new(&draw, &a).unwrap()).contains("U1: XY99 is bypassed, with a wire from pin 2 to pin 1\""));
    assert!((gain(&a) - 1.0).abs() < 1e-3, "{}", gain(&a));

    // what can't be is told, and leaves nothing behind
    for (stand, words) in [(Stand::Like("SSM2164".into()), "its ground at pin 8, and here it is not"), (Stand::Like("LM13700".into()), "too many"), (Stand::Like("Gone".into()), "not known here"),
        (Stand::Wires(vec![]), "choose the two pins"), (Stand::Wires(vec![("4".into(), "8".into())]), "short out a supply"), (Stand::Wires(vec![("2".into(), "77".into())]), "pin 77 is not in")] {
        a.stands.insert("XY99".into(), stand);
        let i = Import::new(&draw, &a).unwrap();
        assert!(said(&i).contains(words) && said(&i).contains("LEFT OUT") && !i.parts.iter().any(|p| p.id.starts_with("U1")) && i.stood.is_empty(), "{words}: {}", said(&i));
    }
    // the same pins, but a supply where the other one has its output
    let mut turned = draw.clone();
    turned[2].pins[6].net = "+15V".into();
    a.stands.insert("XY99".into(), Stand::Like("TL072".into()));
    let i = Import::new(&turned, &a).unwrap();
    assert!(said(&i).contains("an output at pin 7, and here a supply is on it") && i.parts.iter().all(|p| p.kind != "opamp"), "{}", said(&i));
    // a part that is known does not listen
    a.stands.insert("TL072".into(), Stand::Wires(vec![("1".into(), "2".into())]));
    let known = [draw[0].clone(), draw[1].clone(), Drawn { value: "TL072".into(), ..draw[2].clone() }];
    assert!(Import::unknown(&known).is_empty() && Import::new(&known, &a).unwrap().stood.is_empty());
}

/// Every stand-in on offer can be put in, where the pins are free.
#[test]
fn every_stand_in_on_offer_fits_somewhere() {
    for (name, _) in stand_ins::likes() {
        let ground = chips::all().iter().find(|c| c.chip == name).and_then(|c| c.pins.iter().find(|p| p.1 == "gnd").map(|p| p.0.clone()));
        let nets: Vec<(String, String)> = (1..=40).map(|n| n.to_string()).map(|n| (n.clone(), if Some(&n) == ground.as_ref() { "GND".into() } else { format!("/n{n}") })).collect();
        let pins: Vec<_> = nets.iter().map(|n| (n.0.as_str(), "", n.1.as_str())).collect();
        let draw = [drawn("U1", "Xy99", "", &pins), drawn("J1", "", "Conn", &pins)];
        let mut a = ask(&[], &[]);
        a.stands.insert("XY99".into(), Stand::Like(name.clone()));
        let i = Import::new(&draw, &a).unwrap();
        assert!(i.holes.len() == 1 && i.stood.len() == 1 && !i.parts.is_empty(), "{name}: {}", said(&i));
    }
}

/// Seconds between rises through `at` of the only output, once it runs.
fn period_of(draw: &[Drawn], at: f64) -> f64 {
    let got = Import::new(draw, &ask(&[], &["out"])).unwrap();
    assert!(!said(&got).contains("LEFT OUT") && !said(&got).contains("as supply"), "{}", said(&got));
    let kind = crate::blocks::own::register(&got.json("osc", "")).unwrap();
    let mut b = crate::blocks::create(&kind, &Default::default()).unwrap();
    b.prepare(48e3);
    let mut o = [0.0];
    let y: Vec<f64> = (0..48000).map(|_| { b.eval(&[], &[], &mut o); b.commit(); o[0] }).collect();
    assert_eq!(b.failures(), 0);
    let up: Vec<f64> = y.windows(2).enumerate().skip(9000).filter(|(_, w)| w[0] < at && w[1] >= at).map(|(n, w)| n as f64 + (at - w[0]) / (w[1] - w[0])).collect();
    (up[up.len() - 1] - up[0]) / (up.len() - 1) as f64 / 48e3
}
fn cents(a: f64, b: f64) -> f64 { 1200.0 * (a / b).log2() }

#[test]
fn a_40106_oscillates_and_a_4013_divides_it() {
    let gate: Vec<(String, String)> = (1..=14).map(|n| (n.to_string(), match n { 1 => "/a".into(), 2 => "/b".into(), 7 => "GND".into(), 14 => "+12V".into(), n => format!("unconnected-(U1-Pad{n})") })).collect();
    let gate = drawn("U1", "CD40106BE", "40106", &gate.iter().map(|p| (p.0.as_str(), "", p.1.as_str())).collect::<Vec<_>>());
    let rc = [res("R1", "100k", "/b", "/a"), drawn("C1", "10n", "C", &[("1", "", "/a"), ("2", "", "GND")]), gate];
    // 12 V: up at 7.03, down at 4.63; the gate's own 300 ohm add to the resistor
    let want = 100.3e3 * 10e-9 * (((12.0f64 - 4.63) / (12.0 - 7.03)).ln() + (7.03f64 / 4.63).ln());
    let mut one = rc.to_vec();
    one.push(res("R2", "100k", "/b", "/out"));
    one.push(res("R3", "10meg", "/out", "GND"));
    let p = period_of(&one, 6.0);
    assert!(cents(want, p).abs() < 1.0, "{} Hz, not {}", 1.0 / p, 1.0 / want);
    // one gate drawn and nothing of the others, as KiCad leaves them out: the same, and no more parts than it needs
    let mut few = one.clone();
    few[2].pins.retain(|p| !p.net.starts_with("unconnected"));
    assert_eq!(period_of(&few, 6.0), p);
    let i = Import::new(&few, &ask(&[], &["out"])).unwrap();
    assert!(i.parts.iter().filter(|p| p.id.starts_with("U1")).count() == 3 && !said(&i).contains("not in the netlist"), "{}", said(&i));
    // a pin that goes to a jack only is wired too
    let bare = [drawn("U1", "CD40106", "", &[("1", "", "/in"), ("2", "", "/out"), ("7", "", "GND"), ("14", "", "+12V")])];
    assert!(Import::new(&bare, &ask(&["in"], &["out"])).unwrap().parts.iter().any(|p| p.kind == "latch"));
    // without its supply it is of no use
    few[2].pins.retain(|p| p.number != "14");
    assert!(said(&Import::new(&few, &ask(&[], &["out"])).unwrap()).contains("LEFT OUT"));
    // both halves, D from the other output, clocked one by the other: two octaves down
    let flip: Vec<(String, String)> = (1..=14).map(|n| (n.to_string(), match n { 3 => "/b", 2 | 5 => "/n1", 1 | 11 => "/q1", 12 | 9 => "/n2", 13 => "/out", 14 => "+12V", _ => "GND" }.into())).collect();
    let mut two = rc.to_vec();
    two.push(drawn("U2", "CD4013", "4013", &flip.iter().map(|p| (p.0.as_str(), "", p.1.as_str())).collect::<Vec<_>>()));
    two.push(res("R2", "100k", "/out", "GND"));
    let p = period_of(&two, 6.0);
    assert!(cents(4.0 * want, p).abs() < 1.0, "{} Hz, not {}", 1.0 / p, 0.25 / want);
}

/// The data sheet's oscillator: 0.693 (RA + 2 RB) C.
#[test]
fn a_555_keeps_the_time_of_its_data_sheet() {
    let pins = [("1", "", "GND"), ("2", "", "/c"), ("3", "", "/out"), ("4", "", "+15V"), ("5", "", "unconnected-(U1-CV-Pad5)"), ("6", "", "/c"), ("7", "", "/d"), ("8", "", "+15V")];
    let mut draw = vec![res("RA", "10k", "+15V", "/d"), res("RB", "100k", "/d", "/c"), drawn("C1", "10n", "C", &[("1", "", "/c"), ("2", "", "GND")]), res("R3", "10k", "/out", "GND"), drawn("U1", "NE555P", "NE555P", &pins)];
    // the discharge transistor's 19 ohm leave 28 mV
    let left = 15.0f64 * 19.0 / 10019.0;
    let want = 110e3 * 10e-9 * 2f64.ln() + 100e3 * 10e-9 * ((10.0 - left) / (5.0 - left)).ln();
    let p = period_of(&draw, 7.0);
    assert!(cents(want, p).abs() < 1.0, "{} Hz, not {}", 1.0 / p, 1.0 / want);
    assert!(cents(0.693 * 210e3 * 10e-9, p).abs() < 5.0);
    // the reset pin left open does not stop it
    draw[4].pins[3].net = "unconnected-(U1-R-Pad4)".into();
    assert!(cents(want, period_of(&draw, 7.0)).abs() < 1.0);
}

/// The data sheet's figure 1 with a scale resistor that gives exactly 20 uA per octave, and the pitch input at `cv` volts.
fn an_ssi2131(cv: f64, out: &str, trim: bool) -> Vec<Drawn> {
    let pin = |n: &str| if n == out { "/out".to_string() } else { format!("unconnected-(U1-{n})") };
    let (saw, pulse, tri) = (pin("saw"), pin("pulse"), pin("tri"));
    let pins = [("1", "", saw.as_str()), ("2", "", pulse.as_str()), ("3", "", "/pw"), ("4", "", tri.as_str()), ("5", "", "/hft"), ("6", "", "/e"), ("7", "", "-5V"), ("8", "", "/c"), ("9", "", "GND"), ("10", "", "GND"),
        ("11", "", "unconnected-(U1-SS)"), ("12", "", "/l"), ("13", "", "/s"), ("14", "", "+2.5V"), ("15", "", "/bw"), ("16", "", "+5V")];
    let mut d = vec![drawn("U1", "SSI2131", "SSI2131", &pins), res("R1", "26.5k", "+2.5V", "/s"), res("R2", "500k", "+2.5V", "/l"), drawn("C1", "3.9n", "C", &[("1", "", "/c"), ("2", "", "GND")]),
        res("R3", "100k", "+2.5V", "/pw"), res("R4", "100k", "/pw", "GND"), res("R5", "100k", "/out", "GND"), res("R6", &format!("{}k", 5.0 * 50.0 / cv), "+5V", "/e")];
    if trim {
        d.extend([res("R7", "4.32k", "/hft", "GND"), res("R8", "267k", "/hft", "/e")]);
    }
    d
}

#[test]
fn a_ssi2131_follows_its_data_sheet() {
    // f = Ilin 2^(...) / (2 Vref C)
    let want = |cv: f64| 5e-6 * (1700.0 / 0.026 * (cv / 50e3 * 50e-6 / (2.5 / 26.5e3) - 78e-6)).exp() / (2.0 * 2.5 * 3.9e-9);
    assert!((want(5.0) / want(4.0) - 2.0).abs() < 2e-3);
    for (cv, out) in [(6.0, "tri"), (9.0, "saw"), (10.0, "pulse"), (12.0, "tri")] {
        let off = cents(1.0 / period_of(&an_ssi2131(cv, out, true), 1.25), want(cv));
        assert!(off.abs() < 0.2, "{cv} V {out}: {off} cents");
    }
    // without the trim resistors it goes flat towards the top
    let off = cents(1.0 / period_of(&an_ssi2131(12.0, "tri", false), 1.25), want(12.0));
    assert!((-130.0..-90.0).contains(&off), "{off}");
}

/// The trim turned up far too high has two resting points: it must still start, and stay between its supplies.
#[test]
fn a_ssi2131_starts_with_a_wrong_trim() {
    for cv in [3.0, 8.0, 14.0] {
        let mut d = an_ssi2131(cv, "tri", true);
        d.last_mut().unwrap().value = "50k".into();
        let kind = crate::blocks::own::register(&Import::new(&d, &ask(&[], &["out"])).unwrap().json("osc", "")).unwrap();
        let mut b = crate::blocks::create(&kind, &Default::default()).unwrap();
        b.prepare(48e3);
        let mut o = [0.0];
        for _ in 0..4800 {
            b.eval(&[], &[], &mut o);
            b.commit();
            // (the first sample is the resting point it starts from)
            assert!((-1.0..5.2).contains(&o[0]), "{cv} V: {}", o[0]);
        }
        assert_eq!(b.failures(), 0);
    }
}

#[test]
fn a_74hc74_halves_a_clock_and_regulators_are_not_missed() {
    let pins = [("7", "", "GND"), ("8", "", "/d"), ("9", "", "/q"), ("10", "", "+3.3V"), ("11", "", "/clk"), ("12", "", "/d"), ("13", "", "+3.3V"), ("14", "", "+3.3V")];
    let mut d = an_ssi2131(9.0, "tri", true);
    d[0].pins[3].net = "/clk".into();
    d[0].pins[1].net = "/p".into();
    d.iter_mut().filter(|p| p.id == "R5").for_each(|p| p.pins[0].net = "/p".into());
    let full = d.clone();
    d.extend([drawn("U8", "SN74HCS74", "SN74HCS74", &pins), res("R9", "10k", "/q", "/out"), res("R10", "10k", "/out", "GND"), drawn("U2", "L78L05", "L78L05", &[("1", "", "+5V"), ("2", "", "GND"), ("3", "", "+12V")])]);
    let one = { let mut f = full; f.push(res("R9", "10k", "/clk", "/out")); f.push(res("R10", "1meg", "/out", "GND")); period_of(&f, 1.25) };
    let two = period_of(&d, 1.25) / one;
    assert!((two - 2.0).abs() < 1e-4, "{two}");
    let said = said(&Import::new(&d, &ask(&[], &["out"])).unwrap());
    assert!(said.contains("Not needed") && said.contains("U2") && !said.contains("LEFT OUT"), "{said}");
}

#[test]
fn sockets_are_jacks_and_headers_are_not() {
    let d = [drawn("J1", "WQP-PJ398", "Jack_WQP-PJ398", &[("S", "", "GND"), ("T", "", "CV-1VOCT"), ("TN", "", "CV-BUS")]), drawn("J2", "WQP-PJ398", "Jack_WQP-PJ398", &[("S", "", "GND"), ("T", "", "Net-(J2-PadT)")]),
        res("R3", "1k", "OUT-SAW", "Net-(J2-PadT)"), drawn("J10", "Conn_Front", "Conn_01x02", &[("1", "", "CV-COARSE"), ("2", "", "OUT-SAW")])];
    assert_eq!(at_sockets(&d).into_iter().collect::<Vec<_>>(), ["CV-1VOCT", "Net-(J2-PadT)", "OUT-SAW"]);
    assert!(at_sockets(&d[2..]).is_empty());
}
