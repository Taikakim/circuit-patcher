//! Swapping a block for another of its class: a Minimoog filter for one of an ARP 2600, an envelope for another envelope.
//!
//! The settings are translated by what they do and not by where the knob stands: cutoff in Hz, resonance by the height of its peak, control cables by how
//! many octaves they move the cutoff, envelope times in seconds, volume by loudness. `swap/roles.json` says which jacks and knobs correspond (written by
//! hand), `swap/measured.json` what every knob does (measured on the circuits by `examples/measure_swap.rs`).
use crate::doc::{shown, title, Doc, Target};
use circuit_engine::{blocks, BlockSpec, Cable, Instance};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
struct Roles {
    classes: Vec<Class>,
}
#[derive(Deserialize)]
struct Class {
    name: String,
    kinds: BTreeMap<String, Role>,
}
#[derive(Deserialize)]
struct Role {
    #[serde(default)]
    audio: Vec<String>,
    #[serde(default)]
    cv: Vec<String>,
    amp: Option<String>,
    #[serde(default)]
    amp_too: Vec<String>,
    gate: Option<String>,
    pitch: Option<String>,
    #[serde(default, rename = "mod")]
    more: BTreeMap<String, String>,
    out: BTreeMap<String, String>,
    /// The knob that chooses what comes out.
    mode: Option<String>,
    second: Option<[String; 2]>,
    #[serde(default)]
    knobs: BTreeMap<String, String>,
    #[serde(default)]
    set: BTreeMap<String, f64>,
    volts: f64,
    /// Volts at `amp` for full volume.
    #[serde(default = "five")]
    full: f64,
}
fn five() -> f64 {
    5.0
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Measured {
    cutoff: Vec<f64>,
    peak: Vec<f64>,
    cv: BTreeMap<String, Vec<f64>>,
    level: BTreeMap<String, f64>,
    loud: Vec<f64>,
    gains: Vec<f64>,
    taper: BTreeMap<String, Vec<f64>>,
    tune: Vec<f64>,
    fine: Vec<f64>,
    hz: f64,
    fm: Vec<f64>,
    width: Vec<f64>,
    attack: Vec<f64>,
    decay: Vec<f64>,
    sustain: Vec<f64>,
    release: Vec<f64>,
    time: Vec<f64>,
}
fn classes() -> &'static [Class] {
    static ALL: OnceLock<Roles> = OnceLock::new();
    &ALL.get_or_init(|| serde_json::from_str(include_str!("../swap/roles.json")).expect("swap/roles.json")).classes
}
fn measured(kind: &str) -> &'static Measured {
    static ALL: OnceLock<BTreeMap<String, Measured>> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("../swap/measured.json")).expect("swap/measured.json")).get(kind).expect("measured")
}
/// The class of a block, and what else is in it. None if it cannot be swapped.
pub fn choices(kind: &str) -> Option<(&'static str, Vec<&'static str>)> {
    let c = classes().iter().find(|c| c.kinds.contains_key(kind))?;
    let order = crate::doc::BLOCK_FOLDERS.iter().flat_map(|f| f.1.iter().copied());
    Some((&c.name, order.filter(|k| *k != kind && c.kinds.contains_key(*k)).collect()))
}

/// A table over a knob's travel, read between its points. Times and frequencies go by ratios.
struct Table<'a> {
    y: &'a [f64],
    ratio: bool,
}
impl Table<'_> {
    /// Points that count: 0 in a table of ratios means that it could not be measured there.
    fn points(&self) -> Vec<(f64, f64)> {
        let n = (self.y.len() - 1).max(1) as f64;
        self.y.iter().enumerate().filter(|p| !self.ratio || *p.1 > 0.0).map(|(i, y)| (i as f64 / n, if self.ratio { y.ln() } else { *y })).collect()
    }
    /// Beyond the ends it goes on as steeply as it got there.
    fn at(&self, u: f64) -> f64 {
        let p = self.points();
        if p.len() < 2 {
            return p.first().map_or(0.0, |p| p.1);
        }
        let i = p[1..p.len() - 1].iter().take_while(|q| q.0 <= u).count();
        p[i].1 + (u - p[i].0) / (p[i + 1].0 - p[i].0) * (p[i + 1].1 - p[i].1)
    }
    /// Where on its travel the knob gives `v`, for tables that rise or fall all the way. The nearest end if it never does.
    fn find(&self, v: f64) -> f64 {
        let up = self.at(1.0) >= self.at(0.0);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if (self.at(mid) < v) == up { lo = mid } else { hi = mid }
        }
        0.5 * (lo + hi)
    }
}
const WHISTLES: f64 = 60.0;
/// The peak in dB, made to rise all the way: some filters do nothing at first, and all of them whistle from some point on.
fn peaks(m: &Measured) -> Vec<f64> {
    let on = m.peak.iter().position(|p| *p >= WHISTLES).unwrap_or(m.peak.len());
    let mut top = 0.0f64;
    m.peak.iter().enumerate().map(|(i, p)| {
        top = top.max(p.min(35.0));
        i as f64 * 0.02 + if i < on { top } else { WHISTLES + 20.0 * (i - on) as f64 / (m.peak.len() - on) as f64 }
    }).collect()
}

fn split(s: &str) -> (&str, Option<&str>) {
    s.split_once(':').map_or((s, None), |(a, b)| (a, Some(b)))
}
fn neat(v: f64) -> f64 {
    (v * 1e4).round() / 1e4
}
struct Side {
    kind: &'static str,
    role: &'static Role,
    m: &'static Measured,
    spec: BlockSpec,
}
impl Side {
    fn new(kind: &str) -> Option<Side> {
        let (kind, role) = classes().iter().find_map(|c| c.kinds.get_key_value(kind))?;
        Some(Side { kind, role, m: measured(kind), spec: blocks::spec(kind)? })
    }
    fn value(&self, b: &Instance, knob: &str) -> f64 {
        b.knobs.get(knob).copied().unwrap_or_else(|| self.spec.knobs.iter().find(|k| k.id == knob).map_or(0.0, |k| k.default))
    }
    fn unit(&self, b: &Instance, knob: &str) -> f64 {
        let v = self.value(b, knob);
        self.spec.knobs.iter().find(|k| k.id == knob).map_or(0.0, |k| k.to_unit(v))
    }
    fn set(&self, b: &mut Instance, knob: &str, u: f64) {
        if let Some(k) = self.spec.knobs.iter().find(|k| k.id == knob) {
            let v = k.from_unit(u.clamp(0.0, 1.0));
            b.knobs.insert(knob.into(), if v.abs() > 1.0 { (v * 1e3).round() / 1e3 } else { (v * 1e5).round() / 1e5 });
        }
    }
    /// Octaves per volt at a control input, with its knob at `u`.
    fn octaves(&self, jack: &str, u: f64) -> f64 {
        self.m.cv.get(jack).map_or(0.0, |y| Table { y, ratio: false }.at(u))
    }
    fn cv(&self, jack: &str) -> Option<&'static str> {
        self.role.cv.iter().map(|c| split(c)).find(|c| c.0 == jack).map(|c| c.1.unwrap_or(""))
    }
    /// What comes out of a jack: by the jack, and where one jack gives several things, by the knob that chooses.
    fn gives(&self, b: &Instance, jack: &str) -> Option<&'static str> {
        let far = |s: &str| {
            let (j, at) = s.split_once('=').map_or((s, None), |(j, at)| (j, at.parse::<f64>().ok()));
            let second = self.role.second.as_ref().filter(|q| q[0] == jack);
            let knob = second.map_or(self.role.mode.as_deref().unwrap_or("mode"), |q| &q[1]);
            (j == jack || second.is_some()).then(|| at.map_or(0.0, |at| (self.value(b, knob) - at).abs()))
        };
        self.role.out.iter().filter_map(|(what, s)| Some((far(s)?, what))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| p.1.as_str())
    }
    /// Volts (rms) that come out, with the resonance where it stands. The whistle of a filter that oscillates is not counted.
    fn level(&self, b: &Instance, what: &str) -> f64 {
        let before = self.m.peak.iter().take_while(|p| **p < WHISTLES).count().saturating_sub(1) as f64 / 16.0;
        self.m.level[what] * if self.m.loud.is_empty() { 1.0 } else { Table { y: &self.m.loud, ratio: true }.at(self.unit(b, &self.role.knobs["resonance"]).min(before)).exp() }
    }
    /// Hz at 0 V.
    fn hz(&self, b: &Instance) -> f64 {
        let tune = &self.role.knobs["tune"];
        let fine = self.role.knobs.get("fine").map_or(0.0, |k| Table { y: &self.m.fine, ratio: false }.at(self.unit(b, k)));
        let own = if self.spec.knobs.iter().any(|k| &k.id == tune && (k.default - self.value(b, tune)).abs() < 1e-9) { self.m.hz } else { Table { y: &self.m.tune, ratio: true }.at(self.unit(b, tune)).exp() };
        own * fine.exp2() * if self.kind == "vco" { self.value(b, "f0") / 55.0 } else { 1.0 }
    }
}
/// Where the new block's knob has to stand to do what the old one's did.
fn translate(what: &str, old: &Side, new: &Side, u: f64) -> f64 {
    let by = |a: &[f64], b: &[f64], ratio| Table { y: b, ratio }.find(Table { y: a, ratio }.at(u));
    match what {
        "cutoff" => by(&old.m.cutoff, &new.m.cutoff, true),
        "resonance" => by(&peaks(old.m), &peaks(new.m), false),
        "width" => by(&old.m.width, &new.m.width, false),
        "attack" => by(&old.m.attack, &new.m.attack, true),
        "decay" => by(&old.m.decay, &new.m.decay, true),
        "release" => by(&old.m.release, &new.m.release, true),
        "time" => by(&old.m.time, &new.m.time, true),
        "sustain" => by(&old.m.sustain, &new.m.sustain, false),
        _ => u,
    }
}

impl Doc {
    /// Put another kind of block of the same class in the place of block `id`, with its cables, automation and the copies' differences. Knobs on macros must
    /// have been written into the patch before (`bake`). Returns what could not be carried over, as sentences for the user.
    pub fn swap(&mut self, id: &str, kind: &str) -> Result<Vec<String>, String> {
        let at = self.patch.blocks.iter().position(|b| b.id == id).ok_or("no such block")?;
        let was = self.patch.blocks[at].clone();
        let (Some(old), Some(new)) = (Side::new(&was.kind), Side::new(kind)) else { return Err(format!("{} cannot be swapped", title(&was.kind))) };
        if !choices(&was.kind).is_some_and(|c| c.1.contains(&kind)) {
            return Err(format!("{} and {} are not of one class", title(&was.kind), title(kind)));
        }
        let mut notes = Vec::new();
        // a name the user gave stays; "Minimoog filter 1" becomes "ARP 2600 filter 1"
        let named = shown(id) != id || id.strip_prefix(title(&was.kind)).is_some_and(|n| n.trim_start().bytes().all(|c| c.is_ascii_digit()));
        let name = if named { self.free_id(kind) } else { id.to_string() };
        let mut now = Instance { id: name.clone(), kind: kind.into(), knobs: new.role.set.clone(), ..Default::default() };
        // old knob -> new knob, and how a place on the one translates to the other
        let mut knobs: Vec<(String, String, Option<&str>)> = Vec::new();
        for (what, a) in &old.role.knobs {
            let Some(b) = new.role.knobs.get(what) else { continue };
            if what != "tune" && what != "fine" {
                new.set(&mut now, b, translate(what, &old, &new, old.unit(&was, a)));
            }
            knobs.push((a.clone(), b.clone(), Some(what)));
        }
        if old.role.knobs.contains_key("tune") {
            let b = &new.role.knobs["tune"];
            let up = (old.hz(&was) / new.m.hz).log2();
            if kind == "vco" {
                if up.abs() <= 3.0 {
                    now.knobs.insert("semi".into(), (12e4 * up).round() / 1e4);
                } else {
                    now.knobs.insert("f0".into(), neat(55.0 * up.exp2()).clamp(1.0, 2000.0));
                }
            } else if up.abs() > 1e-3 {
                let table = Table { y: &new.m.tune, ratio: true };
                let u = table.find((new.m.hz * up.exp2()).ln());
                if (table.at(u) / std::f64::consts::LN_2 - (new.m.hz * up.exp2()).log2()).abs() > 0.05 {
                    notes.push("The new oscillator does not reach the old pitch.".into());
                }
                new.set(&mut now, b, u);
            }
        }

        // ---- cables that go in
        let (ends_old, ends_new) = (|j: &str| format!("{id}.{j}"), |j: &str| format!("{name}.{j}"));
        let mut cables = std::mem::take(&mut self.patch.cables);
        let mut moved: Vec<(Target, Target)> = Vec::new(); // for macros and copies
        let mut to: Vec<Option<String>> = vec![None; cables.len()]; // None = no place found yet
        let sources = |cables: &[Cable], j: &str| (0..cables.len()).filter(|i| cables[*i].to == ends_old(j)).collect::<Vec<_>>();
        // sound: level knobs of old blocks are worked into the cables, new ones start where they suit
        let used: Vec<&String> = old.role.audio.iter().filter(|a| !sources(&cables, split(a).0).is_empty()).collect();
        for (n, a) in used.iter().enumerate() {
            let (jack, knob) = split(a);
            let mut by = new.role.volts / old.role.volts * knob.map_or(1.0, |k| Table { y: &old.m.taper[k], ratio: false }.at(old.unit(&was, k)).abs());
            if was.kind == "jp8_vcf" {
                let mix = old.value(&was, "mix");
                by *= (2.0 * if jack == "in1" { 1.0 - mix } else { mix }).min(1.0);
            }
            let to_n = n.min(new.role.audio.len() - 1);
            let (to_jack, to_knob) = split(&new.role.audio[to_n]);
            let gain = |s: &Side, i: usize| s.m.gains.get(i).copied().unwrap_or(1.0);
            by *= gain(&old, old.role.audio.iter().position(|x| x == *a).unwrap()) / gain(&new, to_n);
            for i in sources(&cables, jack) {
                cables[i].amount = neat(cables[i].amount * by);
                to[i] = Some(ends_new(to_jack));
            }
            if let (Some(a), Some(b)) = (knob, to_knob) { knobs.push((a.into(), b.into(), None)) }
        }
        if kind == "jp8_vcf" {
            now.knobs.insert("mix".into(), if used.len() > 1 { 0.5 } else { 0.0 });
        }
        // control of the cutoff: each input finds one, pitch goes to pitch, and if there are too few they share the last
        let free = |taken: &[(String, Vec<usize>, String)], j: &str| taken.iter().all(|t| t.0 != j);
        let mut plugs: Vec<(String, Vec<usize>, String)> = Vec::new(); // new jack, cables, old jack
        let others: Vec<&str> = new.role.cv.iter().map(|c| split(c).0).filter(|j| *j != "voct").collect();
        for pass in [true, false] { // those that stay on a jack of the same name choose first
            for c in &old.role.cv {
                let jack = split(c).0;
                let mine = sources(&cables, jack);
                if mine.is_empty() || plugs.iter().any(|p| p.2 == jack) {
                    continue;
                }
                let pitch = jack == "voct" || mine.iter().all(|i| cables[*i].from.ends_with(".pitch"));
                let same = new.cv(jack).is_some() && free(&plugs, jack);
                let target = if pitch && new.cv("voct").is_some() && free(&plugs, "voct") { "voct" } else if same { jack } else if pass { continue } else {
                    others.iter().copied().find(|j| free(&plugs, j)).unwrap_or_else(|| others[others.len() - 1])
                };
                plugs.push((target.into(), mine, jack.into()));
            }
        }
        for target in new.role.cv.iter().map(|c| split(c).0) {
            let here: Vec<_> = plugs.iter().filter(|p| p.0 == target).collect();
            if here.is_empty() {
                continue;
            }
            if here.len() > 1 {
                notes.push(format!("The new filter has fewer control inputs: {} now share \"{target}\".", here.iter().map(|h| format!("\"{}\"", h.2)).collect::<Vec<_>>().join(" and ")));
            }
            // octaves per volt that every cable brings
            let knob_old = |jack: &str| old.cv(jack).filter(|k| !k.is_empty());
            let want: Vec<(usize, f64)> = here.iter().flat_map(|h| { let s = old.octaves(&h.2, knob_old(&h.2).map_or(0.0, |k| old.unit(&was, k))); h.1.iter().map(move |i| (*i, s)) }).map(|(i, s)| (i, s * cables[i].amount)).collect();
            let knob = new.cv(target).filter(|k| !k.is_empty());
            let table = Table { y: &new.m.cv[target], ratio: false };
            let most = |v: &mut dyn Iterator<Item = f64>| v.fold(0.0f64, |a, x| a.max(x.abs()));
            let (deep, amount) = (most(&mut want.iter().map(|w| w.1)), most(&mut want.iter().map(|w| cables[w.0].amount)));
            let mut s = table.at(0.0);
            if let Some(k) = knob {
                // the knob takes up the difference, so that the cable's own amount can stay; if it cannot, the cable does the rest
                let u = if amount > 0.0 { table.find(deep / amount) } else { new.unit(&now, k) };
                new.set(&mut now, k, u);
                s = table.at(u);
            }
            for (i, d) in &want {
                if s.abs() > 1e-2 && deep > 1e-3 { cables[*i].amount = neat(d / s) }
                to[*i] = Some(ends_new(target));
            }
            for h in here {
                match (knob_old(&h.2), knob) {
                    (Some(a), Some(b)) if knobs.iter().all(|k| k.1 != b) => knobs.push((a.into(), b.into(), None)),
                    (Some(a), _) if h.1.len() == 1 => moved.push((Target::Knob { block: id.into(), knob: a.into() }, Target::Cable { from: cables[h.1[0]].from.clone(), to: ends_new(target) })),
                    _ => {}
                }
            }
        }
        // gate, pitch, and inputs by what they do
        let mut plain: Vec<(&str, &str)> = [(&old.role.gate, &new.role.gate), (&old.role.pitch, &new.role.pitch), (&old.role.amp, &new.role.amp)].into_iter().filter_map(|(a, b)| Some((a.as_deref()?, b.as_deref()?))).collect();
        if let Some(b) = &new.role.amp { plain.extend(old.role.amp_too.iter().map(|a| (a.as_str(), b.as_str()))) }
        for (what, a) in &old.role.more {
            let ((a, ka), Some((b, kb))) = (split(a), new.role.more.get(what).map(|b| split(b))) else { continue };
            if a == b && old.role.pitch.as_deref() == Some(a) { continue }
            if old.role.pitch.as_deref() == Some(a) { continue } // it all goes to the new pitch input already
            if what == "fm" {
                let s = |side: &Side, b: &Instance, k: Option<&str>| Table { y: &side.m.fm, ratio: false }.at(k.map_or(0.0, |k| side.unit(b, k)));
                let from = s(&old, &was, ka);
                if let Some(kb) = kb { let u = Table { y: &new.m.fm, ratio: false }.find(from); new.set(&mut now, kb, u) }
                let to = s(&new, &now, kb);
                for i in sources(&cables, a) { if to.abs() > 1e-2 { cables[i].amount = neat(cables[i].amount * from / to) } }
            }
            plain.push((a, b));
            if let (Some(a), Some(b)) = (ka, kb) { knobs.push((a.into(), b.into(), None)) }
        }
        for (a, b) in plain {
            for i in sources(&cables, a) {
                to[i] = Some(ends_new(b));
                if new.role.amp.as_deref() == Some(b) { cables[i].amount = neat(cables[i].amount * new.role.full / old.role.full) }
            }
        }
        // whatever is left: a jack of the same name, or nothing
        for i in 0..cables.len() {
            if to[i].is_some() {
                continue;
            }
            let Some(jack) = cables[i].to.strip_prefix(&format!("{id}.")) else {
                to[i] = Some(cables[i].to.clone()); // not a cable into this block
                continue;
            };
            let known = old.role.audio.iter().chain(&old.role.cv).any(|j| split(j).0 == jack) || Some(jack) == old.role.amp.as_deref();
            to[i] = new.spec.inputs.iter().any(|p| p.id == jack && !known && !new.role.audio.iter().any(|j| split(j).0 == jack)).then(|| ends_new(jack));
            if to[i].is_none() && !(known && Some(jack) == old.role.amp.as_deref()) {
                notes.push(format!("Unplugged: the cable to \"{jack}\", which the new one does not have."));
            }
        }

        // ---- cables that go out
        let mut chosen: Vec<(&str, &str)> = Vec::new(); // what comes out, at which jack
        let from: Vec<Option<(String, f64)>> = cables.iter().map(|c| {
            let jack = c.from.strip_prefix(&format!("{id}."))?;
            let what = old.gives(&was, jack).unwrap_or_else(|| ["lp", "out", "env", "saw", "tri", "bp"].into_iter().find(|w| old.role.out.contains_key(*w)).unwrap());
            let like: &[&str] = match what { "sub" => &["pulse", "saw"], "sine" => &["tri", "saw"], "tri" => &["sine", "saw"], "saw" => &["tri", "pulse"], "pulse" => &["saw", "tri"], _ => &["lp", "out", "env", "bp"] };
            let got = [what].iter().chain(like).find_map(|w| new.role.out.get_key_value(*w)).unwrap();
            if got.0 != what {
                let say = format!("The new one has no output \"{jack}\", so \"{}\" takes its place.", got.1.split('=').next().unwrap());
                if !notes.contains(&say) { notes.push(say) }
            }
            let (mut out, set) = got.1.split_once('=').map_or((got.1.as_str(), None), |(j, v)| (j, v.parse::<f64>().ok()));
            if let Some(v) = set {
                match chosen.iter().find(|x| x.0 == got.0).map(|x| x.1) {
                    Some(jack) => out = jack,
                    None => {
                        let mut knob = new.role.mode.as_deref().unwrap_or("mode");
                        if !chosen.is_empty() {
                            if let Some(q) = new.role.second.as_ref().filter(|_| chosen.len() == 1) { (out, knob) = (&q[0], &q[1]) } else {
                                notes.push("The new one gives only one of these outputs at a time.".into());
                                return Some((ends_new(out), old.level(&was, what) / new.level(&now, got.0)));
                            }
                        }
                        now.knobs.insert(knob.into(), v);
                        chosen.push((got.0, out));
                    }
                }
            }
            Some((ends_new(out), old.level(&was, what) / new.level(&now, got.0)))
        }).collect();
        let mut kept: Vec<Cable> = Vec::new();
        for ((c, to), from) in cables.iter().zip(&to).zip(&from) {
            let Some(to) = to else { continue };
            let mut n = Cable { from: from.as_ref().map_or(c.from.clone(), |f| f.0.clone()), to: to.clone(), amount: c.amount };
            if let Some((_, by)) = from {
                if !(0.97..1.03).contains(by) { n.amount = neat(n.amount * by) }
            }
            moved.push((Target::Cable { from: c.from.clone(), to: c.to.clone() }, Target::Cable { from: n.from.clone(), to: n.to.clone() }));
            match kept.iter_mut().find(|k| k.from == n.from && k.to == n.to) {
                Some(k) => k.amount = neat(k.amount + n.amount),
                None => kept.push(n),
            }
        }

        // ---- filters with an amplifier inside
        let amps: Vec<Cable> = old.role.amp.iter().flat_map(|a| cables.iter().filter(|c| c.to == ends_old(a))).cloned().collect();
        let (is_out, is_in) = (|c: &Cable| c.from.strip_prefix(&name).is_some_and(|r| r.starts_with('.')), |c: &Cable, j: &str| c.to == format!("{name}.{j}"));
        let mut gone = None;
        match (&old.role.amp, &new.role.amp) {
            (Some(_), None) if !amps.is_empty() => {
                let vca = self.free_id("vca");
                let sound: Vec<Cable> = kept.iter().filter(|c| is_out(c)).cloned().collect();
                for c in kept.iter_mut().filter(|c| is_out(c)) {
                    let (before, after) = (Target::Cable { from: c.from.clone(), to: c.to.clone() }, format!("{vca}.out"));
                    c.from = after;
                    moved.iter_mut().filter(|m| m.1 == before).for_each(|m| m.1 = Target::Cable { from: c.from.clone(), to: c.to.clone() });
                }
                if let Some(c) = sound.first() {
                    kept.push(Cable { from: c.from.clone(), to: format!("{vca}.in"), amount: 1.0 });
                }
                for c in amps {
                    moved.push((Target::Cable { from: c.from.clone(), to: c.to }, Target::Cable { from: c.from.clone(), to: format!("{vca}.cv") }));
                    kept.push(Cable { from: c.from, to: format!("{vca}.cv"), amount: c.amount });
                }
                self.patch.blocks.push(Instance { id: vca.clone(), kind: "vca".into(), ..Default::default() });
                notes.push(format!("The old filter had its amplifier inside. \"{vca}\" does its work now."));
            }
            (None, Some(amp)) => {
                // a plain amplifier that only this filter feeds has done what the inner one does
                let next: Vec<&str> = kept.iter().filter(|c| is_out(c)).map(|c| c.to.as_str()).collect();
                let vca = next.first().and_then(|t| t.strip_suffix(".in")).filter(|v| next.len() == 1 && self.patch.blocks.iter().any(|b| b.id == *v && b.kind == "vca")).map(str::to_string)
                    .filter(|v| kept.iter().filter(|c| c.to == format!("{v}.in")).count() == 1 && kept.iter().any(|c| c.to == format!("{v}.cv")));
                if let Some(vca) = vca {
                    let i = kept.iter().position(|c| c.to == format!("{vca}.in")).unwrap();
                    let sound = kept.remove(i);
                    for c in &mut kept {
                        let before = Target::Cable { from: c.from.clone(), to: c.to.clone() };
                        if c.to == format!("{vca}.cv") { c.to = ends_new(amp) } else if c.from == format!("{vca}.out") { (c.from, c.amount) = (sound.from.clone(), neat(c.amount * sound.amount)) } else { continue }
                        let after = Target::Cable { from: c.from.clone(), to: c.to.clone() };
                        moved.retain(|m| m.1 != before);
                        moved.push((before, after));
                    }
                    notes.push(format!("The new filter has its amplifier inside, so \"{}\" is gone.", shown(&vca)));
                    gone = Some(vca);
                } else if let Some(k) = self.patch.blocks.iter().find(|b| blocks::plays_notes(&b.kind)) {
                    kept.push(Cable { from: format!("{}.gate", k.id), to: ends_new(amp), amount: 1.0 });
                    notes.push(format!("The new filter has an amplifier inside. The gate opens it, at \"{amp}\"."));
                } else {
                    notes.push(format!("The new filter has an amplifier inside: nothing sounds until something opens it at \"{amp}\"."));
                }
                debug_assert!(kept.iter().any(|c| is_in(c, amp)) || gone.is_none());
            }
            _ => {}
        }

        // ---- macros and the copies' differences
        for k in old.spec.knobs.iter().filter(|k| new.spec.knobs.iter().any(|n| n.id == k.id)) {
            if knobs.iter().all(|m| m.0 != k.id && m.1 != k.id) { knobs.push((k.id.clone(), k.id.clone(), None)) }
        }
        let follow = |t: &Target| -> Option<Target> {
            if let Target::Knob { block, knob } = t {
                if block != id { return (gone.as_ref() != Some(block)).then(|| t.clone()) }
                if let Some(k) = knobs.iter().find(|k| &k.0 == knob) { return Some(Target::Knob { block: name.clone(), knob: k.1.clone() }) }
            }
            let here = |end: &str| end.split_once('.').is_some_and(|e| e.0 == id || gone.as_deref() == Some(e.0));
            match (moved.iter().find(|m| &m.0 == t), t) {
                (Some(m), _) => Some(m.1.clone()),
                (None, Target::Cable { from, to }) if !here(from) && !here(to) => Some(t.clone()),
                (None, Target::Spread | Target::Fan) => Some(t.clone()),
                _ => None,
            }
        };
        let mut lost = Vec::new();
        for m in 0..self.macros.len() {
            let Some(t) = self.macros[m].clone() else { continue };
            let next = follow(&t).filter(|n| !self.macros[..m].contains(&Some(n.clone())));
            if next.is_none() { if let Target::Knob { knob, .. } = &t { lost.push(format!("\"{knob}\"")) } }
            self.macros[m] = next;
        }
        if !lost.is_empty() {
            notes.push(format!("No longer automated, since the new one has nothing like it: {}.", lost.join(", ")));
        }
        self.apart = std::mem::take(&mut self.apart).into_iter().filter_map(|mut a| {
            if let Target::Knob { block, knob } = &a.of {
                if let Some(what) = knobs.iter().find(|k| block == id && &k.0 == knob).and_then(|k| k.2) {
                    let u = old.unit(&was, knob);
                    a.by = neat(if what == "tune" {
                        let hz = |y: &'static [f64], u| Table { y, ratio: true }.at(u);
                        let (k, t) = (new.unit(&now, &new.role.knobs["tune"]), Table { y: &new.m.tune, ratio: true });
                        t.find(t.at(k) + hz(&old.m.tune, u + a.by) - hz(&old.m.tune, u)) - k
                    } else { translate(what, &old, &new, u + a.by) - translate(what, &old, &new, u) });
                }
            }
            a.of = follow(&a.of)?;
            (a.by != 0.0).then_some(a)
        }).collect();

        self.patch.cables = kept;
        self.patch.blocks[at] = now;
        self.patch.blocks.retain(|b| Some(&b.id) != gone.as_ref());
        if let Some(p) = self.layout.remove(id) {
            self.layout.insert(name, p);
        }
        self.prune();
        Ok(notes)
    }
}
