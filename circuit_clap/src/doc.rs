//! What the project and preset files store: the patch, what the macro knobs turn, and the quality setting.
use circuit_engine::{
    block::{BlockSpec, Knob},
    blocks, Cable, Instance, Patch,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};

pub const MACROS: usize = 16;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Doc {
    pub name: String,
    pub patch: Patch,
    #[serde(default)]
    pub macros: Vec<Option<Target>>,
    #[serde(default)]
    pub quality: Quality,
    /// Use High while the host renders to a file, whatever `quality` says.
    #[serde(default = "yes")]
    pub render_high: bool,
    /// How files from before 2026-12-24 said Quality::High; `tidy` translates it.
    #[serde(default, skip_serializing)]
    pub(crate) high_quality: bool,
    /// Where each block sits in the drawn view.
    #[serde(default)]
    pub layout: BTreeMap<String, [f32; 2]>,
}

/// The internal sample rate, and with it the CPU load: half, normal, or twice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Draft,
    #[default]
    Normal,
    High,
}

fn yes() -> bool {
    true
}

/// Something a macro knob can turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Knob { block: String, knob: String },
    Cable { from: String, to: String },
}

const FACTORY: [&str; 5] = [
    include_str!("../patches/polivoks_feedback.json"),
    include_str!("../patches/polivoks_acid.json"),
    include_str!("../patches/cross_modulation.json"),
    include_str!("../patches/tb303_filter.json"),
    include_str!("../patches/tb303_board.json"),
];

pub fn factory() -> Vec<Doc> {
    FACTORY.iter().map(|s| Doc::parse(s).expect("factory patch")).collect()
}

impl Default for Doc {
    fn default() -> Self {
        Doc::parse(FACTORY[0]).expect("factory patch")
    }
}

pub const CELL: [f32; 2] = [50.0, 54.0];
pub const HEAD: f32 = 24.0;
pub const JACK: f32 = 18.0;

pub fn columns(knobs: usize) -> usize {
    if knobs <= 3 { knobs.max(1) } else { knobs.div_ceil(2) }
}

/// Size of a block's panel in the drawn view: title, knobs, then jacks (inputs left, outputs right).
pub fn panel_size(s: &BlockSpec) -> [f32; 2] {
    let c = columns(s.knobs.len());
    let rows = s.knobs.len().div_ceil(c);
    [(c as f32 * CELL[0] + 16.0).max(120.0), HEAD + rows as f32 * CELL[1] + s.inputs.len().max(s.outputs.len()) as f32 * JACK + 8.0]
}

/// Cable amounts are knobs too.
pub fn cable_range() -> Knob {
    Knob { id: "amount".into(), min: -1.0, max: 1.0, default: 1.0, log: false, switch: false }
}

impl Doc {
    pub fn parse(s: &str) -> Result<Doc, String> {
        let mut d: Doc = serde_json::from_str(s).map_err(|e| e.to_string())?;
        d.tidy();
        Ok(d)
    }

    pub fn quality_when(&self, rendering: bool) -> Quality {
        if rendering && self.render_high { Quality::High } else { self.quality }
    }

    /// Range and current value of a target, or None if it no longer exists.
    pub fn lookup(&self, t: &Target) -> Option<(Knob, f64)> {
        match t {
            Target::Knob { block, knob } => {
                let b = self.patch.blocks.iter().find(|b| &b.id == block)?;
                let k = blocks::spec(&b.kind)?.knobs.into_iter().find(|k| &k.id == knob)?;
                let v = b.knobs.get(knob).copied().unwrap_or(k.default);
                Some((k, v))
            }
            Target::Cable { from, to } => {
                let c = self.patch.cables.iter().find(|c| &c.from == from && &c.to == to)?;
                Some((cable_range(), c.amount))
            }
        }
    }

    /// Knob travel (0..1) each macro should have to match the values stored in the patch.
    pub fn macro_positions(&self) -> [Option<f32>; MACROS] {
        std::array::from_fn(|i| {
            let (k, v) = self.lookup(self.macros.get(i)?.as_ref()?)?;
            Some(k.to_unit(v) as f32)
        })
    }

    /// Write the macros' current positions into the patch, so a saved file sounds like what is playing.
    pub fn bake(&mut self, positions: &[f32; MACROS]) {
        for (t, &u) in self.macros.clone().iter().zip(positions) {
            let Some((t, (k, _))) = t.as_ref().and_then(|t| Some((t, self.lookup(t)?))) else { continue };
            let v = k.from_unit(u as f64);
            self.set(t, v);
        }
    }

    pub fn set(&mut self, t: &Target, v: f64) {
        match t {
            Target::Knob { block, knob } => {
                self.patch.blocks.iter_mut().filter(|b| &b.id == block).for_each(|b| {
                    b.knobs.insert(knob.clone(), v);
                });
            }
            Target::Cable { from, to } => {
                self.patch.cables.iter_mut().filter(|c| &c.from == from && &c.to == to).for_each(|c| c.amount = v);
            }
        }
    }

    fn signal(&self, end: &str, output: bool) -> Option<String> {
        let (id, port) = end.split_once('.')?;
        let s = blocks::spec(&self.patch.blocks.iter().find(|b| b.id == id)?.kind)?;
        Some(if output { s.outputs } else { s.inputs }.into_iter().find(|p| p.id == port)?.signal)
    }

    /// Plug in a cable, unless it is there already. Audio into a control input starts low: 5 V would be 5 octaves.
    pub fn connect(&mut self, from: &str, to: &str) {
        if self.patch.cables.iter().any(|c| c.from == from && c.to == to) {
            return;
        }
        let loud = |s: Option<String>| s.is_some_and(|s| s == "audio" || s == "node");
        let amount = if loud(self.signal(from, true)) && !loud(self.signal(to, false)) { 0.2 } else { 1.0 };
        self.patch.cables.push(Cable { from: from.into(), to: to.into(), amount });
    }

    /// Move a cable's far end to another input; its amount and macro go along.
    pub fn replug(&mut self, cable: usize, to: &str) {
        let c = self.patch.cables[cable].clone();
        if self.patch.cables.iter().any(|o| o.from == c.from && o.to == to) {
            return;
        }
        let (old, new) = (Target::Cable { from: c.from.clone(), to: c.to }, Target::Cable { from: c.from, to: to.into() });
        self.macros.iter_mut().flatten().filter(|m| **m == old).for_each(|m| *m = new.clone());
        self.patch.cables[cable].to = to.into();
    }

    pub fn add_block(&mut self, kind: &str, at: Option<[f32; 2]>) {
        let id = (1..).map(|n| format!("{kind}{n}")).find(|id| self.patch.blocks.iter().all(|b| &b.id != id)).unwrap();
        if let Some(at) = at {
            self.layout.insert(id.clone(), at);
        }
        self.patch.blocks.push(Instance { id, kind: kind.into(), knobs: Default::default(), bom: Default::default() });
    }

    /// Kinds that can still be added (one output and at most one source of notes per patch).
    pub fn addable(&self) -> impl Iterator<Item = &'static str> + '_ {
        blocks::kinds().filter(|k| *k != "out" && (*k != "host" || self.patch.blocks.iter().all(|b| b.kind != "host")))
    }

    /// Fill in what an older or hand-written file leaves out.
    pub fn tidy(&mut self) {
        if std::mem::take(&mut self.high_quality) {
            self.quality = Quality::High;
        }
        self.macros.resize(MACROS, None);
        self.place();
    }

    /// Give every block without a position one: signal flow left to right, or below the rest if others are placed already.
    pub fn place(&mut self) {
        let size = |b: &Instance| blocks::spec(&b.kind).map_or([120.0, 60.0], |s| panel_size(&s));
        let all = &self.patch.blocks;
        let bottom = all.iter().filter_map(|b| Some(self.layout.get(&b.id)?[1] + size(b)[1])).fold(None, |m: Option<f32>, v| Some(m.map_or(v, |m| m.max(v))));
        if let Some(mut y) = bottom {
            for b in all.iter().filter(|b| !self.layout.contains_key(&b.id)).cloned().collect::<Vec<_>>() {
                self.layout.insert(b.id.clone(), [20.0, y + 30.0]);
                y += 30.0 + size(&b)[1];
            }
            return;
        }
        let at = |end: &str| all.iter().position(|b| Some(b.id.as_str()) == end.split_once('.').map(|e| e.0));
        let edges: Vec<(usize, usize)> = self.patch.cables.iter().filter_map(|c| Some((at(&c.from)?, at(&c.to)?))).collect();
        let n = all.len();
        let mut reach = vec![false; n * n];
        edges.iter().for_each(|&(a, b)| reach[a * n + b] = true);
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    reach[i * n + j] |= reach[i * n + k] && reach[k * n + j];
                }
            }
        }
        let looped = |a: usize, b: usize| reach[a * n + b] && reach[b * n + a]; // these share a column
        let mut column = vec![0usize; n];
        for _ in 0..n {
            for &(a, b) in &edges {
                let c = if looped(a, b) { column[a] } else { column[a] + 1 };
                column[b] = column[b].max(c);
            }
        }
        let mut x = 20.0;
        for c in 0..=column.iter().copied().max().unwrap_or(0) {
            let (mut y, mut wide) = (20.0, 0.0f32);
            for (b, _) in all.iter().zip(&column).filter(|(_, k)| **k == c) {
                self.layout.insert(b.id.clone(), [x, y]);
                y += size(b)[1] + 40.0;
                wide = wide.max(size(b)[0]);
            }
            x += wide + 50.0;
        }
    }

    /// Drop cables to blocks that are gone, and macros whose target is gone.
    pub fn prune(&mut self) {
        let ids: Vec<&str> = self.patch.blocks.iter().map(|b| b.id.as_str()).collect();
        let alive = |end: &str| end.split_once('.').is_some_and(|(b, _)| ids.contains(&b));
        self.patch.cables.retain(|c| alive(&c.from) && alive(&c.to));
        for i in 0..self.macros.len() {
            if self.macros[i].as_ref().is_some_and(|t| self.lookup(t).is_none()) {
                self.macros[i] = None;
            }
        }
        self.layout.retain(|id, _| self.patch.blocks.iter().any(|b| &b.id == id));
        self.place();
    }
}

pub fn user_dir() -> Option<PathBuf> {
    Some(directories::ProjectDirs::from("online", "aavepyora", "circuit-patcher")?.data_dir().join("patches"))
}

pub fn file_for(name: &str) -> Option<PathBuf> {
    let safe: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
    if safe.is_empty() { None } else { Some(user_dir()?.join(safe + ".json")) }
}

/// Every readable patch in the user's folder, by name; unreadable files come back as (file name, reason).
pub fn user_patches() -> (Vec<Doc>, Vec<(String, String)>) {
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    let files = user_dir().and_then(|d| fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path());
    for p in files.filter(|p| p.extension().is_some_and(|e| e == "json")) {
        match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| Doc::parse(&s)) {
            Ok(d) => good.push(d),
            Err(e) => bad.push((p.file_name().unwrap_or_default().to_string_lossy().into(), e)),
        }
    }
    good.sort_by(|a, b| a.name.cmp(&b.name));
    (good, bad)
}

pub fn save(doc: &Doc) -> io::Result<()> {
    let p = file_for(&doc.name).ok_or_else(|| io::Error::other("the patch needs a name"))?;
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(doc)?)?;
    fs::rename(tmp, p)
}
