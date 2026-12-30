// Owner: SENDAI (created 2026-12-29). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! A schematic as a parts list: KiCad's own netlist (File > Export > Netlist) and simple SPICE ones (R C D Q J V X lines).
//!
//! Which nets are jacks is up to the caller. The rest is told in a report: parts replaced by a similar model, parts that are not known ("black boxes", left
//! out), nets left hanging by that and tied to ground through 1 G, and pots, each of which becomes a knob. Nothing is guessed silently. Unfinished drawings
//! are fine. The idea of black boxes and unfinished drawings is from sindr's `import` (S. Dybvik, MIT/Apache-2.0); no code of it is used.
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub mod chips;
pub mod stand_ins;
use chips::Chip;
use stand_ins::Stand;

const NPN: &[(&str, &str)] = &[("2N3904", "2N3904"), ("MMBT3904", "2N3904"), ("2N5088", "2N5088"), ("2N5089", "2N5088"), ("BC847", "BC547C"), ("BCM847", "BC547C"), ("BC547", "BC547C"), ("BC548", "BC547C"),
    ("BC549", "BC547C"), ("BC550", "BC547C"), ("2SC1623", "2SC1623"), ("CA3046", "CA3046")];
const PNP: &[(&str, &str)] = &[("2N3906", "2N3906"), ("MMBT3906", "2N3906"), ("BC857", "BC557C"), ("BCM857", "BC557C"), ("BC556", "BC557C"), ("BC557", "BC557C"), ("BC558", "BC557C"), ("BC559", "BC557C"), ("BC560", "BC557C")];
const DIODE: &[(&str, &str)] = &[("1N4148", "1N4148"), ("1N914", "1N4148"), ("LL4148", "1N4148"), ("1N270", "1N270"), ("BAT85", "BAT85")];

struct OpAmp { name: &'static str, units: usize, at12: &'static str, at15: &'static str, itself: bool }
const fn chip(name: &'static str, units: usize, at12: &'static str, at15: &'static str, itself: bool) -> OpAmp {
    OpAmp { name, units, at12, at15, itself }
}
/// How many op-amps (0: by the number of pins), the model at +-12 V and at +-15 V, and whether that is the chip itself.
const OPAMP: [OpAmp; 11] = [chip("TL071", 1, "TL072", "TL074 +-15V", true), chip("TL072", 2, "TL072", "TL074 +-15V", true), chip("TL074", 4, "TL072", "TL074 +-15V", true), chip("TL08", 0, "TL072", "TL074 +-15V", true),
    chip("NE5532", 2, "NE5532", "NE5532", true), chip("LM358", 2, "LM358", "LM358", true), chip("LM324", 4, "LM358", "LM358", false), chip("4558", 2, "4558 +-15 V", "4558 +-15 V", true),
    chip("1458", 2, "1458 +-15 V", "1458 +-15 V", true), chip("741", 1, "UA741", "UA741", true), chip("LM301", 1, "LM301 30 pF", "LM301 30 pF", true)];
/// +, -, out: the usual pins
fn units(n: usize) -> &'static [[&'static str; 3]] {
    match n {
        1 => &[["3", "2", "6"]],
        2 => &[["3", "2", "1"], ["5", "6", "7"]],
        _ => &[["3", "2", "1"], ["5", "6", "7"], ["10", "9", "8"], ["12", "13", "14"]],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pin { pub number: String, pub name: String, pub net: String }

/// A part as the drawing has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn { pub id: String, pub value: String, pub symbol: String, pub pins: Vec<Pin> }

impl Drawn {
    fn net(&self, pin: &str) -> Option<&str> {
        self.pins.iter().find(|p| p.number == pin).map(|p| p.net.as_str())
    }
    /// Where cables go in and out.
    pub fn is_connector(&self) -> bool {
        let s = self.symbol.to_uppercase();
        ["CONN", "JACK", "AUDIOJACK"].iter().any(|c| s.starts_with(c)) || starts(&self.id, &["J", "CN"])
    }
}

fn starts(text: &str, with: &[&str]) -> bool {
    with.iter().any(|w| text.starts_with(w))
}

/// Read a netlist. Ok: at least one part.
pub fn read(text: &str) -> Result<Vec<Drawn>, String> {
    let text = text.trim_start_matches('\u{feff}');
    let parts = if text.trim_start().starts_with("(export") {
        kicad(text)?
    } else if text.trim_start().starts_with('(') || text.trim_start().starts_with('<') || text.contains('\0') {
        return Err("this is another kind of file. In KiCad's schematic editor: File > Export > Netlist, first tab".into());
    } else {
        spice(text)
    };
    if parts.is_empty() { Err("there are no parts in this file".into()) } else { Ok(parts) }
}

enum Tree { Word(String), List(Vec<Tree>) }
impl Tree {
    fn list(&self) -> &[Tree] {
        if let Tree::List(l) = self { l } else { &[] }
    }
    fn word(&self) -> Option<&str> {
        if let Tree::Word(w) = self { Some(w) } else { None }
    }
    fn subs(&self, name: &'static str) -> impl Iterator<Item = &Tree> {
        self.list().iter().filter(move |t| t.list().first().and_then(Tree::word) == Some(name))
    }
    fn one(&self, name: &'static str) -> &str {
        self.subs(name).find_map(|t| t.list().get(1)?.word()).unwrap_or("")
    }
}

/// s-expressions
fn tree(text: &str) -> Result<Tree, String> {
    let mut stack = vec![vec![]];
    let mut c = text.chars().peekable();
    while let Some(x) = c.next() {
        match x {
            '(' if stack.len() > 60 => return Err("the file is damaged: brackets in brackets without end".into()),
            '(' => stack.push(vec![]),
            ')' => {
                let done = stack.pop().unwrap();
                stack.last_mut().ok_or("the file is damaged: a bracket too many")?.push(Tree::List(done));
            }
            '"' => {
                let mut word = String::new();
                loop {
                    match c.next().ok_or("the file is damaged: it ends inside a text")? {
                        '"' => break,
                        '\\' => word.extend(c.next()),
                        x => word.push(x),
                    }
                }
                stack.last_mut().unwrap().push(Tree::Word(word));
            }
            x if x.is_whitespace() => {}
            x => {
                let mut word = String::from(x);
                while let Some(x) = c.next_if(|x| !x.is_whitespace() && !"()\"".contains(*x)) {
                    word.push(x);
                }
                stack.last_mut().unwrap().push(Tree::Word(word));
            }
        }
    }
    if stack.len() != 1 {
        return Err("the file is damaged: it ends too early".into());
    }
    stack.remove(0).into_iter().next().ok_or_else(|| "the file is empty".into())
}

fn kicad(text: &str) -> Result<Vec<Drawn>, String> {
    let t = tree(text)?;
    let mut names: BTreeMap<(&str, &str), BTreeMap<&str, &str>> = BTreeMap::new(); // what the library calls each pin
    for p in t.subs("libparts").flat_map(|l| l.subs("libpart")) {
        names.insert((p.one("lib"), p.one("part")), p.subs("pins").flat_map(|q| q.subs("pin")).map(|n| (n.one("num"), n.one("name"))).collect());
    }
    let (mut parts, mut at, mut known): (Vec<Drawn>, BTreeMap<&str, usize>, Vec<_>) = Default::default();
    for c in t.subs("components").flat_map(|c| c.subs("comp")) {
        let lib = c.subs("libsource").next().map_or(("", ""), |s| (s.one("lib"), s.one("part")));
        let off = c.subs("property").any(|p| p.one("name") == "exclude_from_sim");
        let id = c.one("ref");
        if at.insert(id, parts.len()).is_some() {
            return Err(format!("two parts are called '{id}': number the parts in the drawing first"));
        }
        parts.push(Drawn { id: id.into(), value: c.one("value").into(), symbol: if off { "excluded" } else { lib.1 }.into(), pins: vec![] });
        known.push(names.get(&lib));
    }
    for n in t.subs("nets").flat_map(|n| n.subs("net")) {
        for x in n.subs("node") {
            let Some(&i) = at.get(x.one("ref")) else { continue };
            let (number, said) = (x.one("pin"), x.one("pinfunction"));
            let name = if said.is_empty() { known[i].and_then(|k| k.get(number)).copied().unwrap_or(number) } else { said };
            let pin = Pin { number: number.into(), name: name.into(), net: n.one("name").into() };
            match parts[i].pins.iter_mut().find(|p| p.number == number) {
                Some(p) => *p = pin,
                None => parts[i].pins.push(pin),
            }
        }
    }
    Ok(parts)
}

fn spice(text: &str) -> Vec<Drawn> {
    // the first line is a title; a line that starts with + goes on from the one before
    let mut lines: Vec<String> = vec![];
    for l in text.lines().skip(1) {
        match (l.trim_start().strip_prefix('+'), lines.last_mut()) {
            (Some(more), Some(last)) => { last.push(' '); last.push_str(more); }
            _ => lines.push(l.into()),
        }
    }
    let words = |l: &str| -> Vec<String> { l.split([';', '$']).next().unwrap().split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).map(String::from).collect() };
    let mut models: BTreeMap<String, String> = BTreeMap::new();
    for w in lines.iter().map(|l| words(l)).filter(|w| w.len() > 2 && w[0].eq_ignore_ascii_case(".model")) {
        models.insert(w[1].to_uppercase(), w[2].chars().take_while(|c| c.is_alphanumeric()).collect::<String>().to_uppercase());
    }
    let (mut out, mut inside) = (vec![], false);
    for w in lines.iter().map(|l| words(l)) {
        let Some(first) = w.first() else { continue };
        // the inside of a subcircuit is not on the board
        if first.eq_ignore_ascii_case(".subckt") { inside = true; }
        if first.eq_ignore_ascii_case(".ends") { inside = false; }
        let Some(k) = first.chars().next().filter(|c| c.is_alphabetic() && !inside).map(|c| c.to_ascii_uppercase()) else { continue };
        let last = w.last().unwrap();
        let mut put = |value: &str, symbol: String, names: &[&str]| {
            out.push(Drawn { id: first.clone(), value: value.into(), symbol, pins: names.iter().zip(&w[1..]).enumerate().map(|(i, (n, net))| Pin { number: (i + 1).to_string(), name: n.to_string(), net: net.clone() }).collect() })
        };
        let count: Vec<String> = (1..w.len()).map(|i| i.to_string()).collect();
        let count: Vec<&str> = count.iter().map(|c| c.as_str()).collect();
        match k {
            'R' | 'C' if w.len() > 3 => put(&w[3], k.into(), &["1", "2"]),
            'D' if w.len() > 3 => put(&w[3], "D".into(), &["A", "K"]),
            'Q' if w.len() > 4 => {
                let known = models.get(&last.to_uppercase());
                put(if known.is_some() { last } else { &w[4] }, format!("Q_{}", known.map_or("?", |m| m)), &["C", "B", "E"]);
            }
            'V' if w.len() > 3 => put(w[3..].iter().find(|x| x.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c))).map_or("0", |x| x), "V".into(), &["+", "-"]),
            'X' => put(last, "subcircuit".into(), &count[..w.len().saturating_sub(2)]),
            _ => put(last, format!("line {k}"), &count[..count.len().min(2)]),
        }
    }
    out
}

/// 4k7, 0.1uF, 100nF/50V, 2.2M, 1meg -> a value the engine reads
fn number(text: &str, cap: bool) -> Option<String> {
    let t = text.trim().replace(['µ', 'μ'], "u").replace(['Ω', 'Ω'], "R").replace(',', ".");
    let t = t.split(['/', ' ']).next().unwrap();
    let digits = |t: &str| t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let mut n = digits(t);
    if t[n..].starts_with('.') {
        let more = digits(&t[n + 1..]);
        if more == 0 { return None; }
        n += 1 + more;
    }
    if n == 0 { return None; }
    let (mut whole, mut t) = (t[..n].to_string(), &t[n..]);
    let mut unit = "";
    if t.get(..3).is_some_and(|m| m.eq_ignore_ascii_case("meg")) {
        (unit, t) = ("M", &t[3..]);
    } else if let Some(c) = t.chars().next().filter(|c| "pnumkMGRrKPNU".contains(*c)) {
        unit = match c { 'R' | 'r' => "", 'K' => "k", 'P' => "p", 'N' => "n", 'U' => "u", _ => &t[..1] };
        t = &t[1..];
    }
    let more = digits(t);
    if more > 0 {
        whole += if whole.contains('.') { "" } else { "." };
        whole += &t[..more];
    }
    if !["", "F", "f", "ohm", "ohms"].contains(&&t[more..]) { return None; }
    let v: f64 = whole.parse().ok()?;
    if v == 0.0 { return Some("0".into()); }
    match (unit, cap) {
        ("G", _) | ("k" | "M", true) | ("p" | "n" | "u", false) => None,
        ("m", true) => Some(format!("{}u", (v * 1e9).round() / 1e6)),
        _ => Some(format!("{whole}{unit}")),
    }
}

/// What a net's name says about its voltage: GND, +12V, -15V, 3V3.
pub fn volts(net: &str) -> Option<f64> {
    let n = net.trim_start_matches('/').to_uppercase();
    if ["0", "GND", "AGND", "DGND", "GNDA", "GNDD", "GNDREF", "EARTH", "VSS"].contains(&n.as_str()) {
        return Some(0.0);
    }
    let (minus, n) = (n.starts_with('-'), n.strip_prefix(['+', '-']).unwrap_or(&n));
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let (a, b) = n.split_once('V')?;
    let v: f64 = match a.split_once('.') {
        Some((x, y)) if b.is_empty() && digits(x) && digits(y) => a,
        None if digits(a) && b.is_empty() => a,
        None if digits(a) && digits(b) => return format!("{a}.{b}").parse().ok().map(|v: f64| if minus { -v } else { v }),
        _ => return None,
    }.parse().ok()?;
    Some(if minus { -v } else { v })
}

/// A net that nobody gave a name.
pub fn is_unnamed(net: &str) -> bool {
    starts(net, &["Net-(", "unconnected"])
}

/// The nets at sockets for a cable, or behind a resistor at one. Empty if the drawing has none: then any connector may be a jack. Headers go to the next
/// board, and a socket's switch contacts (TN, RN, SN) to what plays while nothing is plugged in: neither is a jack.
pub fn at_sockets(parts: &[Drawn]) -> BTreeSet<String> {
    let socket = |p: &Drawn| p.is_connector() && [&p.symbol, &p.value].iter().any(|t| ["JACK", "PJ301", "PJ398", "THONK"].iter().any(|w| t.to_uppercase().contains(w)));
    let live = |n: &&Pin| volts(&n.net).is_none() && !n.net.starts_with("unconnected") && ![&n.name, &n.number].iter().any(|t| ["TN", "RN", "SN"].contains(&t.as_str()));
    let mut nets: BTreeSet<String> = parts.iter().filter(|p| socket(p)).flat_map(|p| p.pins.iter().filter(live).map(|n| n.net.clone())).collect();
    let behind: Vec<String> = parts.iter().filter(|p| p.pins.len() == 2 && p.id.starts_with('R')).flat_map(|p| [(0, 1), (1, 0)].map(|(a, b)| (&p.pins[a].net, &p.pins[b])))
        .filter(|(a, b)| is_unnamed(a) && nets.contains(*a) && !is_unnamed(&b.net) && live(b)).map(|(_, b)| b.net.clone()).collect();
    nets.extend(behind);
    nets
}

/// Nets without a name that end at a connector, called after it: the socket J_IN_L1 behind a resistor gives "IN_L". (net, connector, name)
pub fn at_connectors(parts: &[Drawn]) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = vec![];
    let mut all: Vec<_> = parts.iter().filter(|p| p.is_connector()).map(|p| {
        let live: Vec<&Pin> = p.pins.iter().filter(|n| volts(&n.net).is_none() && !n.net.starts_with("unconnected")).collect();
        let nets: BTreeSet<&str> = live.iter().map(|n| n.net.as_str()).collect();
        (p, live, nets.len())
    }).collect();
    all.sort_by_key(|a| a.2); // a socket says more about a net than a header with many pins that carries it to the next board
    for (p, live, nets) in all {
        let bare = ["J_", "CN_", "X_"].iter().find_map(|x| p.id.strip_prefix(x)).unwrap_or(&p.id);
        // KiCad numbers every part: the 1 in IN_L1 says nothing, the one in J1 does
        let bare = match bare.strip_suffix('1') { Some(t) if t.len() > 1 && t.ends_with(|c: char| c.is_alphabetic()) && bare != p.id => t, _ => bare };
        for n in live.iter().filter(|n| is_unnamed(&n.net)) {
            if out.iter().all(|o| o.0 != n.net) {
                out.push((n.net.clone(), p.id.clone(), if nets > 1 { format!("{bare}_{}", n.name) } else { bare.into() }));
            }
        }
    }
    out
}

/// Everything that is not a letter, a digit or _ becomes one _.
fn plain(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' {
            out.push(c);
        } else if !out.ends_with('\u{0}') {
            out.push('\u{0}');
        }
    }
    out.replace('\u{0}', "_")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Signal { Audio, Cv, Gate }
impl Signal {
    pub fn name(self) -> &'static str {
        match self { Signal::Audio => "audio", Signal::Cv => "cv", Signal::Gate => "gate" }
    }
}

/// What the netlist does not say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    /// Nets that become jacks.
    pub inputs: Vec<(String, Signal)>,
    pub outputs: Vec<String>,
    /// Nets held at a voltage, where the name does not tell it.
    pub supplies: BTreeMap<String, f64>,
    /// What to call nets that have no name of their own, see `at_connectors`.
    pub called: BTreeMap<String, String>,
    /// Two connectors that are plugged into each other.
    pub joins: Vec<(String, String)>,
    /// What stands in for parts that are not known, by `Drawn::called`. A part that is known does not ask.
    pub stands: BTreeMap<String, Stand>,
}

struct Piece { id: String, kind: &'static str, value: String, nodes: Vec<String>, role: String, status: &'static str, knob: Option<String>, audio: bool,
    /// Nodes its formula listens to.
    hears: Vec<String> }
struct Hole { id: String, value: String, why: String, nodes: BTreeSet<String>,
    /// Something may stand in for it.
    unknown: bool,
    /// All its nets are held at a voltage: a regulator, what smooths a supply. Without it nothing changes.
    supply: bool }
impl Hole {
    /// Nothing that makes sound.
    fn fitting(&self) -> bool {
        self.nodes.len() < 2 || starts(&self.id, &["J", "CN", "PWR", "TP", "SW"]) || self.id.strip_prefix(['H', 'P']).is_some_and(|t| t.starts_with(|c: char| c.is_ascii_digit()))
    }
}

pub struct Import {
    parts: Vec<Piece>,
    inputs: Vec<(String, Signal)>,
    outputs: Vec<String>,
    knobs: Vec<(String, String)>,
    holes: Vec<Hole>,
    swaps: Vec<String>,
    notes: Vec<String>,
    names: BTreeMap<String, String>,
    taken: BTreeSet<String>,
    supplies: BTreeMap<String, f64>,
    called: BTreeMap<String, String>,
    highest: f64,
    /// Pins on each net.
    pins: BTreeMap<String, usize>,
    stands: BTreeMap<String, Stand>,
    /// What stands in for what.
    stood: Vec<String>,
}

impl Import {
    pub fn new(parts: &[Drawn], ask: &Ask) -> Result<Import, String> {
        let mut parts = parts.to_vec();
        let mut s = Import { parts: vec![], inputs: vec![], outputs: vec![], knobs: vec![], holes: vec![], swaps: vec![], notes: vec![], names: BTreeMap::new(), taken: ["0", "vp", "vn"].map(String::from).into(),
            supplies: ask.supplies.clone(), called: ask.called.clone(), highest: 12.0, pins: BTreeMap::new(), stands: ask.stands.clone(), stood: vec![] };
        let mut joined: BTreeMap<String, String> = BTreeMap::new(); // a net that is gone -> the one it became
        for (a, b) in &ask.joins { // a plug in its socket: equal pins meet
            let find = |id: &str| parts.iter().find(|p| p.id == id).ok_or_else(|| format!("no part called '{id}'"));
            let other: Vec<String> = find(b)?.pins.iter().map(|p| p.number.clone()).collect();
            let both: Vec<String> = find(a)?.pins.iter().map(|p| p.number.clone()).filter(|p| other.contains(p)).collect();
            for pin in both {
                let net = |id: &str| parts.iter().find(|p| p.id == id).and_then(|p| p.net(&pin)).unwrap().to_string();
                let (mut keep, mut gone) = (net(a), net(b));
                let chosen = |n: &String| ask.inputs.iter().any(|i| &i.0 == n) || ask.outputs.contains(n);
                if s.volts(&keep).is_none() && !chosen(&keep) && (s.volts(&gone).is_some() || chosen(&gone) || is_unnamed(&keep)) {
                    std::mem::swap(&mut keep, &mut gone);
                }
                parts.iter_mut().flat_map(|p| &mut p.pins).filter(|p| p.net == gone).for_each(|p| p.net = keep.clone());
                if gone != keep {
                    joined.values_mut().filter(|n| **n == gone).for_each(|n| *n = keep.clone());
                    joined.insert(gone, keep);
                }
            }
        }
        parts.iter().flat_map(|p| &p.pins).for_each(|p| *s.pins.entry(p.net.clone()).or_default() += 1);
        let nets: BTreeSet<String> = parts.iter().flat_map(|p| &p.pins).map(|p| p.net.clone()).collect();
        // names first, sockets before all others: what a net is called must not depend on what is asked for, or the same circuit would be another one tomorrow
        for n in nets.iter().filter(|n| ask.called.contains_key(*n)).chain(nets.iter().filter(|n| !is_unnamed(n))) {
            s.node(n);
        }
        let net = |name: &String| {
            [name.clone(), format!("/{name}")].into_iter().map(|n| joined.get(&n).cloned().unwrap_or(n)).find(|n| nets.contains(n))
                .ok_or_else(|| format!("no net called '{name}'. There are: {}", nets.iter().filter(|n| !is_unnamed(n)).map(|n| n.as_str()).collect::<Vec<_>>().join(", ")))
        };
        for (name, signal) in &ask.inputs {
            let n = s.node(&net(name)?);
            if s.inputs.iter().all(|i| i.0 != n) { // both ends of a plug may have been chosen
                s.inputs.push((n, *signal));
            }
        }
        for name in &ask.outputs {
            let n = s.node(&net(name)?);
            if !s.outputs.contains(&n) {
                s.outputs.push(n);
            }
        }
        for n in &nets {
            if let Some(v) = s.volts(n).filter(|v| *v != 0.0) {
                s.highest = s.highest.max(v.abs());
                let node = s.node(n);
                s.add(&format!("V_{node}"), "volts", signed(v), vec![node.clone()], format!("supply {}", n.trim_start_matches('/')), "OK");
            }
        }
        for p in &parts {
            if s.part(p).is_none() {
                s.hole(p, "some of its pins are not in the netlist");
            }
        }
        for (i, _) in &s.inputs {
            if i == "0" {
                return Err("ground can't be an input".into());
            }
            if let Some(p) = s.parts.iter().find(|p| p.kind == "opamp" && &p.nodes[2] == i || p.kind == "volts" && &p.nodes[0] == i) {
                return Err(format!("'{i}' can't be an input: {} already sets its voltage. Take the net at the jack.", p.id));
            }
        }
        s.reach();
        s.tie();
        Ok(s)
    }

    fn volts(&self, net: &str) -> Option<f64> {
        self.supplies.get(net).copied().or_else(|| volts(net))
    }

    /// What a net is called in the parts list.
    fn node(&mut self, net: &str) -> String {
        if self.volts(net) == Some(0.0) {
            return "0".into();
        }
        if let Some(n) = self.names.get(net) {
            return n.clone();
        }
        let t = self.called.get(net).map_or(net, |n| n).trim_start_matches('/').replace('+', "p").replace("Net-(", "");
        let t = plain(&t.strip_prefix('-').map_or(t.clone(), |t| format!("m{t}"))).trim_matches('_').to_lowercase();
        let t = if t.starts_with(char::is_alphabetic) { t } else { format!("n{t}") };
        let n = std::iter::once(t.clone()).chain((2..).map(|k| format!("{t}_{k}"))).find(|n| !self.taken.contains(n)).unwrap();
        self.names.insert(net.into(), n.clone());
        self.taken.insert(n.clone());
        n
    }

    fn add(&mut self, id: &str, kind: &'static str, value: impl Into<String>, nodes: Vec<String>, role: String, status: &'static str) {
        self.parts.push(Piece { id: id.into(), kind, value: value.into(), nodes, role, status, knob: None, audio: false, hears: vec![] });
    }

    /// The model for a type, and "OK" or "GENERIC".
    fn model(&mut self, id: &str, value: &str, table: &[(&str, &'static str)], stand_in: &'static str) -> (&'static str, &'static str) {
        let v = value.to_uppercase();
        let name = table.iter().find(|t| v.starts_with(t.0) || v == t.1).map(|t| t.1);
        if name != Some(value) {
            let said = if value.is_empty() { "no type given" } else { value };
            self.swaps.push(format!("{id}: {said} plays as {}{}", name.unwrap_or(stand_in), if name.is_some() { "" } else { " (no such model: a stand-in)" }));
        }
        (name.unwrap_or(stand_in), if name.is_some() { "OK" } else { "GENERIC" })
    }

    fn hole(&mut self, p: &Drawn, why: impl Into<String>) -> Option<()> {
        let nodes = p.pins.iter().map(|n| self.node(&n.net)).collect();
        let loose = |net: &str| self.pins.get(net).is_none_or(|n| *n < 2) && self.names.get(net).is_none_or(|n| !self.outputs.contains(n) && self.inputs.iter().all(|i| &i.0 != n));
        let supply = p.pins.iter().filter(|n| self.volts(&n.net).is_some()).count() > 1 && p.pins.iter().all(|n| self.volts(&n.net).is_some() || loose(&n.net));
        self.holes.push(Hole { id: p.id.clone(), value: p.value.clone(), why: why.into(), nodes, unknown: false, supply });
        Some(())
    }

    /// None: a pin is missing.
    fn part(&mut self, p: &Drawn) -> Option<()> {
        let (id, value, s, v) = (p.id.as_str(), p.value.as_str(), p.symbol.to_uppercase(), p.value.to_uppercase());
        let prefix: String = id.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_uppercase();
        let is = |all: &[&str]| all.contains(&prefix.as_str());
        let mut by: Vec<(String, String)> = vec![]; // by the pins' names
        for n in &p.pins {
            let node = self.node(&n.net);
            if by.iter().all(|b| b.0 != n.name.to_uppercase()) {
                by.push((n.name.to_uppercase(), node));
            }
        }
        let named = |x: &str| by.iter().find(|b| b.0 == x).map(|b| b.1.clone());
        let nodes: BTreeMap<&str, String> = p.pins.iter().map(|n| (n.number.as_str(), self.node(&n.net))).collect();
        let net = |pin: &str| nodes.get(pin).cloned();
        let sorted: Vec<String> = nodes.values().cloned().collect();
        let role = format!("{value}, from the netlist");
        let two = p.pins.len() == 2;
        if p.symbol == "excluded" {
            return self.hole(p, "the drawing says: not for simulation");
        }
        if s == "V" && two {
            if net("2")? != "0" {
                return self.hole(p, "a voltage source that doesn't stand on ground");
            }
            if self.inputs.iter().any(|i| Some(&i.0) == net("1").as_ref()) {
                self.notes.push(format!("{id}: left out, the jack takes its place"));
                return Some(());
            }
            let Ok(volts) = v.trim().trim_end_matches('V').parse::<f64>() else { return self.hole(p, format!("can't read the voltage '{value}'")) };
            self.add(id, "volts", signed(volts), vec![net("1")?], role, "OK");
            return Some(());
        }
        if two && (s == "R" || s == "C" || starts(&s, &["R_", "C_", "CP"]) || is(&["R", "C"])) {
            let cap = s.starts_with('C') || (!s.starts_with('R') && prefix == "C");
            let Some(n) = number(value, cap) else { return self.hole(p, format!("can't read the value '{value}'")) };
            if cap && n == "0" {
                return self.hole(p, "a capacitor of nothing");
            }
            if sorted[0] != sorted[1] { // 0 ohm is a wire
                self.add(id, if cap { "cap" } else { "res" }, if n == "0" { "0.1".into() } else { n }, sorted, role, "OK");
            }
            return Some(());
        }
        if (starts(&s, &["R_POT", "R_TRIM", "POT"]) || is(&["RV", "VR", "POT", "P", "TR"])) && [3, 6].contains(&p.pins.len()) {
            // the taper's letter stands before or after: B100k, 100kA
            let letter = |c: char| c.is_ascii_uppercase() && c <= 'W';
            let before = value.strip_prefix(letter).filter(|t| t.starts_with(|c: char| c.is_ascii_digit()));
            let after = value.strip_suffix(['A', 'B', 'C']);
            let Some(n) = number(before.unwrap_or(value), false).or_else(|| number(after?, false)).filter(|n| n != "0") else { return self.hole(p, format!("can't read the value '{value}'")) };
            let knob = plain(id).to_lowercase();
            self.knobs.push((knob.clone(), format!("{id}, {value}.")));
            let audio = before.is_some() && value.starts_with('A') || value.ends_with('A');
            let mut order: Vec<&str> = nodes.keys().copied().collect();
            order.sort_by_key(|p| (p.len(), *p));
            for (n_th, three) in order.chunks(3).enumerate() { // the second one: a dual pot, on the same knob
                let mut three: Vec<String> = three.iter().map(|p| nodes[p].clone()).collect();
                if three[0] == "0" {
                    three.swap(0, 2); // up is louder
                }
                let id = if order.len() == 6 { format!("{id}{}", ["a", "b"][n_th]) } else { id.into() };
                self.parts.push(Piece { id, kind: "pot", value: n.clone(), nodes: three, role: role.clone(), status: "OK", knob: Some(knob.clone()), audio, hears: vec![] });
            }
            return Some(());
        }
        let led = s.contains("LED") || is(&["LD", "LED"]);
        if two && (s.starts_with('D') || prefix == "D" || led) {
            // KiCad's diodes: pin 1 is the cathode
            let ends = match (named("A"), named("K")) { (Some(a), Some(k)) => vec![a, k], _ => vec![sorted[1].clone(), sorted[0].clone()] };
            if led {
                self.swaps.push(format!("{id}: {value} plays as a red LED"));
                self.add(id, "diode", "red LED", ends, role, "GENERIC");
            } else {
                let (m, ok) = self.model(id, value, DIODE, "1N4148");
                self.add(id, "diode", m, ends, role, ok);
            }
            return Some(());
        }
        if prefix == "Q" || s.contains("NPN") || s.contains("PNP") {
            let listed = |t: &[(&str, &str)]| t.iter().any(|t| v.starts_with(t.0));
            let bc = v.strip_prefix("BC").and_then(|t| t.get(..3)).is_some_and(|t| { let b = t.as_bytes(); b"38".contains(&b[0]) && b"025".contains(&b[1]) && (b'6'..=b'9').contains(&b[2]) });
            let pnp = s.contains("PNP") || !s.contains("NPN") && (listed(PNP) || bc || starts(&v, &["BC55", "BC32", "2N2907", "2N4403", "2SA", "A1015"]));
            // one, or two in one package
            let sets: Vec<Vec<String>> = [["C", "B", "E"], ["C1", "B1", "E1"], ["C2", "B2", "E2"]].iter().filter_map(|q| q.iter().map(|x| named(x)).collect()).collect();
            if sets.is_empty() {
                return self.hole(p, "its pins are not called C, B and E");
            }
            if !(s.contains("NPN") || s.contains("PNP") || listed(NPN) || listed(PNP)) {
                self.notes.push(format!("{id}: taken for {} by its name", if pnp { "a PNP" } else { "an NPN" }));
            }
            let (m, ok) = if pnp { self.model(id, value, PNP, "2N3906") } else { self.model(id, value, NPN, "2N3904") };
            let many = sets.len() > 1;
            for (n, q) in ["a", "b"].iter().zip(sets) {
                self.add(&format!("{id}{}", if many { n } else { "" }), if pnp { "pnp" } else { "npn" }, m, q, role.clone(), ok);
            }
            return Some(());
        }
        if self.ic(p)? { Some(()) } else { self.stand_in(p) }
    }

    /// A chip that is known? None: a pin is missing.
    fn ic(&mut self, p: &Drawn) -> Option<bool> {
        let (id, value, s, v) = (p.id.as_str(), p.value.as_str(), p.symbol.to_uppercase(), p.value.to_uppercase());
        if let Some(chip) = chips::find(value, &p.symbol) {
            return self.chip(p, &chip).map(|_| true);
        }
        let nodes: BTreeMap<&str, String> = p.pins.iter().map(|n| (n.number.as_str(), self.node(&n.net))).collect();
        let net = |pin: &str| nodes.get(pin).cloned();
        let role = format!("{value}, from the netlist");
        if let Some(hit) = OPAMP.iter().find(|o| v.contains(o.name) || s.contains(o.name)) {
            let n = if hit.units > 0 { hit.units } else { match p.pins.len() { 8 => 2, 14 => 4, _ => 1 } };
            let mut model = if self.highest < 13.5 { hit.at12 } else { hit.at15 };
            if hit.name == "LM301" {
                model = if value.contains("10 pF") { "LM301 10 pF" } else { model };
                self.notes.push(format!("{id}: its capacitor ({}) is part of the model: take the drawn one out", &model[6..]));
            }
            if !hit.itself {
                self.swaps.push(format!("{id}: {value} plays as {model}"));
            }
            for (unit, trio) in ["a", "b", "c", "d"].iter().zip(units(n)) {
                match trio.iter().map(|p| net(p)).collect::<Option<Vec<_>>>() {
                    Some(at) => self.add(&format!("{id}{}", if n > 1 { unit } else { "" }), "opamp", model, at, role.clone(), if hit.itself { "OK" } else { "GENERIC" }),
                    None => self.notes.push(format!("{id}{unit}: not wired, left out")),
                }
            }
            return Some(true);
        }
        let wired = |pin: &str| p.net(pin).is_some_and(|n| !n.starts_with("unconnected"));
        if (value.contains("13700") || value.contains("13600")) && p.pins.len() >= 14 {
            let mut new = vec![];
            for (unit, [plus, minus, out, ctl, i, o]) in [("a", ["3", "4", "5", "1", "7", "8"]), ("b", ["14", "13", "12", "16", "10", "9"])] {
                new.push((format!("{id}{unit}"), "ota", vec![net(plus)?, net(minus)?, net(out)?, net(ctl)?, net("11")?, net("6")?], role.clone()));
                if net(i).is_some() && wired(o) {
                    let mid = format!("{}{unit}_buf", id.to_lowercase());
                    new.push((format!("{id}{unit}_1"), "npn", vec![net("11")?, net(i)?, mid.clone()], format!("{role}: buffer")));
                    new.push((format!("{id}{unit}_2"), "npn", vec![net("11")?, mid, net(o)?], format!("{role}: buffer")));
                }
            }
            new.into_iter().for_each(|(id, kind, nodes, role)| self.add(&id, kind, "LM13700", nodes, role, "OK"));
            if wired("2") || wired("15") {
                self.notes.push(format!("{id}: its linearising diodes are left out"));
            }
            return Some(true);
        }
        if v.contains("CA") && v.contains("3080") {
            let nodes = ["3", "2", "6", "5", "7", "4"].iter().map(|p| net(p)).collect::<Option<Vec<_>>>()?;
            self.add(id, "ota", "CA3080", nodes, role, "OK");
            return Some(true);
        }
        Some(false)
    }

    /// A chip from a file: its inside, between the nets its pins are on.
    fn chip(&mut self, p: &Drawn, chip: &Chip) -> Option<()> {
        let id = plain(&p.id);
        let missing: Vec<&str> = chip.pins.keys().filter(|n| p.net(n).is_none()).map(|n| n.as_str()).collect();
        let fixed = |n: &str| n == "gnd" || chip.supplies.iter().any(|s| s == n);
        // gates that were not drawn are fine, as long as the rest has its supplies
        if missing.len() == chip.pins.len() || missing.len() * 2 > chip.pins.len() && missing.iter().any(|n| fixed(&chip.pins[*n])) {
            return self.hole(p, format!("most pins of a {} are not in the netlist", chip.chip));
        }
        let jack = |net: &str| self.names.get(net).is_some_and(|n| self.inputs.iter().any(|i| &i.0 == n) || self.outputs.contains(n));
        let used = chip.used(&fixed, &|pin| p.net(pin).is_some_and(|n| self.volts(n).is_some() || jack(n) || self.pins.get(n).is_some_and(|n| *n > 1)));
        let missing: Vec<&str> = missing.into_iter().filter(|n| used.contains(chip.pins[*n].as_str())).collect();
        if !missing.is_empty() {
            self.notes.push(format!("{}: pin {} not in the netlist, taken as not wired", p.id, missing.join(", ")));
        }
        let mut at: BTreeMap<&str, String> = BTreeMap::new();
        let mut held: BTreeMap<&str, f64> = BTreeMap::new();
        let mut open = vec![];
        for (number, name) in chip.pins.iter().filter(|p| used.contains(p.1.as_str())) {
            let node = match p.net(number) {
                Some(net) => {
                    self.volts(net).and_then(|v| held.insert(name, v));
                    self.node(net)
                }
                None => self.node(&format!("{id}\0{name}")),
            };
            if self.volts(p.net(number).unwrap_or("")).is_none() && p.net(number).is_none_or(|n| self.pins.get(n).is_none_or(|n| *n < 2))
                && !chip.parts.iter().any(|i| i.kind() == "res" && i.nodes.contains(name)) {
                open.push(node.clone());
            }
            at.insert(name, node);
        }
        let inside: Vec<&chips::Inside> = chip.parts.iter().filter(|i| i.nodes.iter().all(|n| used.contains(n.as_str()))).collect();
        for i in &inside {
            for n in &i.nodes {
                if !at.contains_key(n.as_str()) {
                    let node = self.node(&format!("{id}\0{n}"));
                    at.insert(n, node);
                }
            }
        }
        for n in chip.supplies.iter().filter(|n| !held.contains_key(n.as_str())) {
            self.notes.push(format!("{}: nothing says what voltage its supply has. Mark '{}' as supply", p.id, at[n.as_str()]));
        }
        if held.get("gnd").copied().or(at.get("gnd").is_none().then_some(0.0)) != Some(0.0) {
            self.notes.push(format!("{}: its ground pin is not on ground. The model counts from ground all the same", p.id));
        }
        let from = format!("{}, from the netlist", if p.value.is_empty() { &chip.chip } else { &p.value });
        for i in &inside {
            let mut hears = vec![];
            // a fixed supply goes in as a number: nothing to work out while playing
            let value = if i.is_formula() {
                chips::renamed(&i.value, &mut |w| {
                    if let Some(v) = held.get(w) { return Some(format!("({})", signed(*v))) }
                    let n = at.get(w)?;
                    hears.push(n.clone());
                    Some(n.clone())
                })
            } else { i.value.clone() };
            let nodes = i.nodes.iter().map(|n| at[n.as_str()].clone()).collect();
            self.add(&format!("{id}_{}", i.id), i.kind(), value, nodes, format!("{from}: {}", if i.role.is_empty() { &i.id } else { &i.role }), i.status());
            self.parts.last_mut().unwrap().hears = hears;
        }
        for (k, n) in open.into_iter().enumerate() {
            self.add(&format!("{id}_open{}", k + 1), "res", "1000k", vec![n, "0".into()], format!("{}: a pin without a wire", p.id), "OPEN");
        }
        let (value, name) = (p.value.to_uppercase(), chip.chip.to_uppercase());
        if !value.contains(&name) {
            self.swaps.push(format!("{}: {} plays as {}", p.id, if p.value.is_empty() { &p.symbol } else { &p.value }, chip.chip));
        }
        for t in &chip.simplified {
            self.notes.push(format!("{}: {t}", p.id));
        }
        Some(())
    }

    /// Does the sound get from the jacks to the outputs?
    fn reach(&mut self) {
        let quiet: BTreeSet<&String> = self.parts.iter().filter(|p| p.kind == "volts" && p.hears.is_empty()).map(|p| &p.nodes[0]).collect();
        let quiet = |n: &String| n == "0" || quiet.contains(n);
        let mut got: BTreeSet<&String> = self.inputs.iter().map(|i| &i.0).collect();
        loop {
            let n = got.len();
            for p in &self.parts {
                let ends = || p.nodes.iter().chain(&p.hears).filter(|x| !quiet(x));
                if ends().any(|x| got.contains(x)) {
                    got.extend(ends());
                }
            }
            if got.len() == n { break }
        }
        if !self.inputs.is_empty() {
            for o in self.outputs.iter().filter(|o| !got.contains(o)) {
                self.notes.insert(0, format!("NOTHING REACHES '{o}' from the inputs. Something was left out, or two boards are joined by a plug"));
            }
        }
    }

    /// Ends left hanging by black boxes or an unfinished drawing.
    fn tie(&mut self) {
        let mut hold: BTreeSet<String> = std::iter::once("0".into()).chain(self.inputs.iter().map(|i| i.0.clone())).collect();
        hold.extend(self.parts.iter().filter_map(|p| match p.kind { "volts" | "latch" => Some(p.nodes[0].clone()), "opamp" => Some(p.nodes[2].clone()), _ => None }));
        let mut ties = 0;
        loop {
            let n = hold.len();
            for p in self.parts.iter().filter(|p| !["cap", "volts", "latch", "opamp"].contains(&p.kind)) {
                if p.nodes.iter().any(|x| hold.contains(x)) {
                    hold.extend(p.nodes.iter().cloned());
                }
            }
            if hold.len() > n { continue }
            let Some(loose) = self.parts.iter().flat_map(|p| &p.nodes).chain(&self.outputs).find(|n| !hold.contains(*n)).cloned() else { return };
            ties += 1;
            self.add(&format!("TIE{ties}"), "res", "1000M", vec![loose.clone(), "0".into()], "not in the drawing: nothing else sets this voltage".into(), "OPEN");
            hold.insert(loose);
        }
    }

    /// The nets of the drawing with the names they have in the parts list.
    pub fn names(&self) -> &BTreeMap<String, String> {
        &self.names
    }

    /// `circuits/*.json` style.
    pub fn json(&self, name: &str, what: &str) -> Value {
        let parts: Vec<Value> = self.parts.iter().map(|p| {
            let mut m = Map::new();
            for (k, v) in [("ref", &*p.id), ("kind", p.kind), ("value", &p.value), ("role", &p.role), ("status", p.status)] { m.insert(k.into(), v.into()); }
            m.insert("nodes".into(), p.nodes.clone().into());
            if let Some(k) = &p.knob { m.insert("knob".into(), k.clone().into()); m.insert("end".into(), 10.into()); }
            if p.audio { m.insert("taper".into(), "audio".into()); }
            m.into()
        }).collect();
        let what = if self.stood.is_empty() { what.to_string() } else { format!("{what} Stand-ins: {}.", self.stood.join("; ")) };
        json!({"type": name, "what": what, "parts": parts,
            "inputs": self.inputs.iter().map(|(i, s)| json!({"id": i, "signal": s.name()})).collect::<Vec<_>>(),
            "outputs": self.outputs.iter().map(|o| json!({"id": o, "signal": "audio"})).collect::<Vec<_>>(),
            "knobs": self.knobs.iter().map(|(k, about)| json!({"id": k, "about": about, "min": 0, "max": 1, "default": 0.5})).collect::<Vec<_>>()})
    }

    /// What was understood and what not: (title, lines). The first has the number of parts.
    pub fn report(&self) -> Vec<(String, Vec<String>)> {
        let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
        self.parts.iter().for_each(|p| *kinds.entry(p.kind).or_default() += 1);
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
        let (supply, rest): (Vec<&Hole>, Vec<&Hole>) = self.holes.iter().partition(|h| h.supply && !h.fitting());
        let (fittings, real): (Vec<&Hole>, Vec<&Hole>) = rest.into_iter().partition(|h| h.fitting());
        let names = |h: Vec<&Hole>| if h.is_empty() { vec![] } else { vec![h.iter().map(|h| h.id.as_str()).collect::<Vec<_>>().join(", ")] };
        let all = [
            ("NOT READY", self.notes.iter().filter(|n| n.starts_with("NOTHING")).cloned().collect()),
            ("LEFT OUT, and the sound depends on them", real.iter().map(|h| format!("{} {}: {}. Between {}", h.id, h.value, h.why, h.nodes.iter().cloned().collect::<Vec<_>>().join(", "))).collect()),
            ("Stand-ins you chose: not the real part", self.stood.clone()),
            ("Played by a similar model", self.swaps.clone()),
            ("Tied to ground through 1 G, because nothing else sets their voltage", self.parts.iter().filter(|p| p.id.starts_with("TIE") && p.status == "OPEN").map(|p| p.nodes[0].clone()).collect()),
            ("Good to know", self.notes.iter().filter(|n| !n.starts_with("NOTHING")).cloned().collect()),
            ("Knobs", self.knobs.iter().map(|(k, about)| format!("{k}: {about}")).collect()),
            ("Left out (connectors, switches, holes)", names(fittings)),
            ("Not needed: between supplies only, and those are taken as steady", names(supply)),
        ];
        std::iter::once((format!("{} parts: {}", self.parts.len(), kinds.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ")), vec![]))
            .chain(all.into_iter().filter(|a: &(_, Vec<String>)| !a.1.is_empty()).map(|(t, l)| (t.to_string(), l))).collect()
    }
}

/// The engine's formulas have no sign in front.
fn signed(v: f64) -> String {
    if v < 0.0 { format!("0-{}", -v) } else { v.to_string() }
}

#[cfg(test)]
mod tests;
