// Owner: SENDAI (created 2026-12-30). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! Chips as files: which pin is which, and what sits between them, in the parts and formulas of `circuits/*.json`. So a chip can be added without a new
//! version of the program. Ours are in `chips/`; the plugin adds those of the user's folder. The format is told in `chips/README.md`.
use crate::circuit::{latch::split, models, ohms, value, Expr, Name};
use serde::Deserialize;
use std::{collections::{BTreeMap, BTreeSet}, sync::{Arc, LazyLock, RwLock}};

/// kind, nodes, whether its value names a model
pub(super) const KINDS: [(&str, usize, bool); 12] = [("res", 2, false), ("cap", 2, false), ("volts", 1, false), ("amps", 2, false), ("switch", 2, false), ("latch", 1, false), ("diode", 2, true), ("npn", 3, true), ("pnp", 3, true), ("opamp", 3, true),
    ("ota", 6, true), ("norton", 5, true)];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chip {
    /// What it is.
    pub chip: String,
    /// The names it goes by in drawings: it is taken for this chip if one of them is in its value or its symbol.
    pub called: Vec<String>,
    #[serde(default)]
    pub what: String,
    #[serde(default)]
    pub source: String,
    /// Pin number -> node.
    pub pins: BTreeMap<String, String>,
    /// Nodes that need a fixed voltage from outside.
    #[serde(default)]
    pub supplies: Vec<String>,
    /// What the real one does and this one does not.
    #[serde(default)]
    pub simplified: Vec<String>,
    pub parts: Vec<Inside>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inside {
    #[serde(rename = "ref")]
    pub id: String,
    pub kind: String,
    pub value: String,
    pub nodes: Vec<String>,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub status: String,
}

fn is_word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Inside {
    /// The kind as the rest of the program has it.
    pub(super) fn kind(&self) -> &'static str {
        KINDS.iter().find(|k| k.0 == self.kind).map_or("", |k| k.0)
    }
    pub(super) fn status(&self) -> &'static str {
        ["GENERIC", "ASSUMED", "IDEAL"].into_iter().find(|s| *s == self.status).unwrap_or("OK")
    }
    pub(super) fn is_formula(&self) -> bool {
        ["volts", "amps", "switch", "latch"].contains(&self.kind())
    }
}

impl Chip {
    /// Read a file. What is wrong with it is said here, not when a circuit with it is built.
    pub fn read(text: &str) -> Result<Chip, String> {
        let c: Chip = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        if c.chip.trim().is_empty() || c.called.is_empty() || c.called.iter().any(|n| n.trim().len() < 3) {
            return Err("it needs a name (\"chip\") and the names it goes by (\"called\"), of three letters or more".into());
        }
        if c.pins.is_empty() || c.pins.len() > 100 || c.parts.is_empty() || c.parts.len() > 200 {
            return Err("1 to 100 pins and 1 to 200 parts".into());
        }
        let nodes: BTreeSet<&str> = c.pins.values().map(|n| n.as_str()).chain(c.parts.iter().flat_map(|p| p.nodes.iter().map(|n| n.as_str()))).collect();
        if let Some(n) = nodes.iter().find(|n| !is_word(n)) {
            return Err(format!("'{n}' can't be the name of a node: letters, digits and _, a letter first. Ground is a pin too"));
        }
        if let Some(n) = c.supplies.iter().find(|n| !c.pins.values().any(|p| p == *n)) {
            return Err(format!("supplies: no pin is called '{n}'"));
        }
        let mut seen = BTreeSet::new();
        for p in &c.parts {
            let bad = |why: String| Err(format!("{}: {why}", p.id));
            if !is_word(&p.id) || !seen.insert(&p.id) {
                return bad("every part needs a \"ref\" of its own, of letters and digits".into());
            }
            let Some((kind, count, named)) = KINDS.iter().find(|k| k.0 == p.kind) else {
                return bad(format!("no part of the kind '{}'. There are: {}", p.kind, KINDS.map(|k| k.0).join(", ")));
            };
            if p.nodes.len() != *count {
                return bad(format!("a part of this kind has {count} nodes, not {}", p.nodes.len()));
            }
            if *named && !models::names(kind).contains(&p.value.as_str()) {
                return bad(format!("no model '{}'. There are: {}", p.value, models::names(kind).join(", ")));
            }
            if *kind == "res" && !ohms(&p.value).is_some_and(|v| v > 0.0 && v.is_finite()) || *kind == "cap" && !value(&p.value).is_some_and(|v| v > 0.0 && v.is_finite()) {
                return bad(format!("can't read the value '{}'", p.value));
            }
            if p.is_formula() {
                let (one, two) = if p.kind == "latch" { match split(&p.value) { Ok(v) => (v.0, Some(v.1)), Err(e) => return bad(e) } } else { (&*p.value, None) };
                for f in [Some(one), two].into_iter().flatten() {
                    if let Err(e) = Expr::parse(f, &|s| nodes.iter().position(|n| *n == s).map(Name::Node)) {
                        return bad(e);
                    }
                }
            }
        }
        Ok(c)
    }

    /// The nodes of those of its units that have a wire. Units are what hangs together inside other than through the supplies: a gate, one amplifier of four.
    pub(super) fn used(&self, fixed: &dyn Fn(&str) -> bool, wired: &dyn Fn(&str) -> bool) -> BTreeSet<&str> {
        let mut used: BTreeSet<&str> = self.pins.iter().filter(|p| wired(p.0) && !fixed(p.1)).map(|p| p.1.as_str()).collect();
        let sets: Vec<Vec<&str>> = self.parts.iter().map(|i| {
            let words = if i.is_formula() { i.value.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect() } else { vec![] };
            i.nodes.iter().map(|n| n.as_str()).chain(words.into_iter().filter(|w| self.pins.values().chain(self.parts.iter().flat_map(|p| &p.nodes)).any(|n| n == w))).filter(|n| !fixed(n)).collect()
        }).collect();
        loop {
            let n = used.len();
            for s in sets.iter().filter(|s| s.iter().any(|n| used.contains(n))).collect::<Vec<_>>() {
                used.extend(s);
            }
            if used.len() == n { break }
        }
        used.extend(self.pins.values().map(|n| n.as_str()).filter(|n| fixed(n)));
        used
    }

    fn is(&self, text: &str) -> bool {
        self.called.iter().any(|n| has(&text.to_uppercase(), &n.trim().to_uppercase()))
    }
}

/// "AS3320E" has "3320" in it, "33200" has not.
fn has(text: &str, name: &str) -> bool {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    text.match_indices(name).any(|(i, _)| !(digit(name.chars().next()) && digit(text[..i].chars().next_back())) && !(digit(name.chars().next_back()) && digit(text[i + name.len()..].chars().next())))
}

/// A formula with other names in it. `to`: what stands for a node, None: it stays.
pub(super) fn renamed(formula: &str, to: &mut dyn FnMut(&str) -> Option<String>) -> String {
    let (mut out, mut rest) = (String::new(), formula);
    while let Some(c) = rest.chars().next() {
        let word = c.is_alphanumeric() || c == '_' || c == '.';
        let n = if word { rest.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')).unwrap_or(rest.len()) } else { c.len_utf8() };
        let (this, after) = rest.split_at(n);
        let name = word && !c.is_ascii_digit() && c != '.' && !after.trim_start().starts_with('(');
        out += &name.then(|| to(this)).flatten().unwrap_or_else(|| this.into());
        rest = after;
    }
    out
}

static OURS: LazyLock<Vec<Arc<Chip>>> = LazyLock::new(|| [include_str!("../../chips/cem3320.json"), include_str!("../../chips/ssm2164.json"), include_str!("../../chips/cd40106.json"), include_str!("../../chips/cd4013.json"),
    include_str!("../../chips/ne555.json"), include_str!("../../chips/ne556.json"), include_str!("../../chips/ssi2131.json"), include_str!("../../chips/74hc74.json")].iter().map(|t| Arc::new(Chip::read(t).expect("our own chip file"))).collect());
static THEIRS: RwLock<Vec<Arc<Chip>>> = RwLock::new(vec![]);

/// The user's chips, instead of those given before. They go before ours, so a better file can replace one.
pub fn set_own(chips: Vec<Arc<Chip>>) {
    *THEIRS.write().unwrap_or_else(|e| e.into_inner()) = chips;
}

/// All that are known, the user's first.
pub fn all() -> Vec<Arc<Chip>> {
    let theirs = THEIRS.read().unwrap_or_else(|e| e.into_inner());
    theirs.iter().chain(OURS.iter()).cloned().collect()
}

pub(super) fn find(value: &str, symbol: &str) -> Option<Arc<Chip>> {
    let all = all();
    // what is written next to the part says more than the symbol that was at hand
    [value, symbol].into_iter().find_map(|t| all.iter().find(|c| c.is(t)).cloned())
}
