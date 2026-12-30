// Owner: SENDAI (created 2026-12-30). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! What to do with a part nobody knows: let it work like one that is known and has the same pins, or put wires in its place. The user chooses; the result says so.
use super::{chips, Drawn, Import, OPAMP};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stand {
    /// One of `likes`, pin for pin.
    Like(String),
    /// Wires between pins, by their numbers. One with an empty end does not count: it is still being chosen.
    Wires(Vec<(String, String)>),
}

/// A part that is not known, with all others of its type.
#[derive(Clone, Debug, PartialEq)]
pub struct Unknown {
    /// See `Drawn::called`.
    pub called: String,
    pub ids: Vec<String>,
    /// Number and name.
    pub pins: Vec<(String, String)>,
}

impl Drawn {
    /// What choices for its type are remembered under.
    pub fn called(&self) -> String {
        [&self.value, &self.symbol, &self.id].into_iter().map(|t| t.trim()).find(|t| !t.is_empty() && *t != "~").unwrap_or("?").to_uppercase()
    }
}

struct Known { name: String, about: String, last_pin: usize }

fn known() -> Vec<Known> {
    let mut all: Vec<Known> = vec![];
    for c in chips::all() {
        if all.iter().all(|k| k.name != c.chip) {
            all.push(Known { name: c.chip.clone(), about: c.what.clone(), last_pin: c.pins.keys().filter_map(|n| n.parse().ok()).max().unwrap_or(0) });
        }
    }
    for (name, about, last_pin) in [("LM13700", "Two transconductance amplifiers with buffers, 16 pins.", 16), ("CA3080", "One transconductance amplifier, 8 pins.", 8)] {
        all.push(Known { name: name.into(), about: about.into(), last_pin });
    }
    for o in OPAMP.iter().filter(|o| o.units > 0) {
        let (about, last_pin) = match o.units { 1 => ("One op-amp, 8 pins.", 8), 2 => ("Two op-amps, 8 pins.", 8), _ => ("Four op-amps, 14 pins.", 14) };
        all.push(Known { name: o.name.into(), about: about.into(), last_pin });
    }
    all
}

/// What a part can be told to work like: name, and what that is.
pub fn likes() -> Vec<(String, String)> {
    known().into_iter().map(|k| (k.name, k.about)).collect()
}

impl Import {
    /// The parts that need a choice, whatever has been chosen.
    pub fn unknown(parts: &[Drawn]) -> Vec<Unknown> {
        let Ok(i) = Import::new(parts, &Default::default()) else { return vec![] };
        let mut all: Vec<Unknown> = vec![];
        for h in i.holes.iter().filter(|h| h.unknown && !h.supply && (!h.fitting() || h.id.starts_with("SW") && h.nodes.len() > 1)) {
            let Some(p) = parts.iter().find(|p| p.id == h.id) else { continue };
            let called = p.called();
            let n = all.iter().position(|u| u.called == called).unwrap_or_else(|| { all.push(Unknown { called, ids: vec![], pins: vec![] }); all.len() - 1 });
            all[n].ids.push(p.id.clone());
            for pin in &p.pins {
                if all[n].pins.iter().all(|q| q.0 != pin.number) {
                    all[n].pins.push((pin.number.clone(), pin.name.clone()));
                }
            }
        }
        for u in &mut all {
            u.pins.sort_by_key(|p| (p.0.parse().unwrap_or(usize::MAX), p.0.clone()));
        }
        all
    }

    pub(super) fn stand_in(&mut self, p: &Drawn) -> Option<()> {
        let done = match self.stands.get(&p.called()).cloned() {
            None if ["78", "L78", "LM78", "79", "L79", "LM79", "LM317", "LM337", "LM40", "TL431", "LM336", "LM385", "REF"].iter().any(|r| p.value.to_uppercase().starts_with(r)) =>
                Err("it makes a steady voltage. Mark the net it feeds as a supply and give its voltage".to_string()),
            None => Err("not a part this tool knows. Choose a stand-in, or teach it with a chip file".to_string()),
            Some(Stand::Like(name)) => self.like(p, &name),
            Some(Stand::Wires(wires)) => self.wires(p, &wires),
        };
        if let Err(why) = done {
            self.hole(p, why)?;
            self.holes.last_mut().unwrap().unknown = true;
        }
        Some(())
    }

    fn like(&mut self, p: &Drawn, name: &str) -> Result<(), String> {
        let Some(k) = known().into_iter().find(|k| k.name == name) else { return Err(format!("it should work like {name}, but that is not known here")) };
        let before = (self.parts.len(), self.holes.len(), self.notes.len(), self.swaps.len());
        let other = Drawn { value: name.into(), symbol: String::new(), ..p.clone() };
        let fits = match chips::all().into_iter().find(|c| c.chip == name) { Some(c) => self.chip(&other, &c).is_some(), None => self.ic(&other) == Some(true) };
        let mut why = (!fits || self.holes.len() > before.1 || self.parts.len() == before.0).then(|| format!("it can't work like {name}: too many of that one's pins are missing here"));
        // ground or an output somewhere else: these are not the same pins
        let ground = chips::all().into_iter().find(|c| c.chip == name).and_then(|c| c.pins.iter().find(|p| p.1 == "gnd").map(|p| p.0.clone()));
        if let Some(n) = ground.filter(|n| why.is_none() && p.net(n).and_then(|net| self.volts(net)) != Some(0.0)) {
            why = Some(format!("it can't work like {name}: that one has its ground at pin {n}, and here it is not"));
        }
        for pin in &p.pins {
            if why.is_none() && self.volts(&pin.net).is_some() {
                let node = self.node(&pin.net);
                if self.parts[before.0..].iter().any(|q| q.kind == "opamp" && q.nodes[2] == node || q.kind == "volts" && q.nodes[0] == node) {
                    why = Some(format!("it can't work like {name}: that one has an output at pin {}, and here a supply is on it", pin.number));
                }
            }
        }
        if let Some(why) = why {
            self.parts.truncate(before.0);
            self.holes.truncate(before.1);
            self.notes.truncate(before.2);
            self.swaps.truncate(before.3);
            return Err(why);
        }
        let called = p.called();
        for q in self.parts[before.0..].iter_mut().filter(|q| q.status != "OPEN") {
            q.status = "GENERIC";
            q.role = format!("in place of {} ({called}): {}", p.id, q.role);
        }
        let idle: Vec<&str> = p.pins.iter().filter(|n| !n.net.starts_with("unconnected") && n.number.parse().is_ok_and(|n: usize| n > k.last_pin)).map(|n| n.number.as_str()).collect();
        let idle = if idle.is_empty() { String::new() } else { format!(". A {name} has no pin {}: nothing is there", idle.join(", ")) };
        self.stood.push(format!("{}: {called} works like {name}, pin for pin{idle}", p.id));
        Ok(())
    }

    fn wires(&mut self, p: &Drawn, wires: &[(String, String)]) -> Result<(), String> {
        let wires: Vec<_> = wires.iter().filter(|w| !w.0.is_empty() && !w.1.is_empty()).collect();
        if wires.is_empty() {
            return Err("choose the two pins that the wire joins".into());
        }
        let mut ends = vec![];
        for (a, b) in &wires {
            let net = |n: &str| p.net(n).map(String::from).ok_or_else(|| format!("no wire: pin {n} is not in the netlist"));
            let (x, y) = (net(a)?, net(b)?);
            if self.volts(&x).is_some() && self.volts(&y).is_some() && x != y {
                return Err(format!("no wire from pin {a} to pin {b}: it would short out a supply"));
            }
            ends.push([x, y]);
        }
        for (n, [x, y]) in ends.iter().enumerate() {
            let nodes = vec![self.node(x), self.node(y)];
            if nodes[0] != nodes[1] {
                self.add(&format!("{}_wire{}", super::plain(&p.id), n + 1), "res", "0.1", nodes, format!("in place of {} ({}): a wire", p.id, p.called()), "GENERIC");
            }
        }
        let said: Vec<String> = wires.iter().map(|(a, b)| format!("pin {a} to pin {b}")).collect();
        self.stood.push(format!("{}: {} is bypassed, with a wire from {}", p.id, p.called(), said.join(" and from ")));
        Ok(())
    }
}
