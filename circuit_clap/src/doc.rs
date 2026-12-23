//! What the project and preset files store: the patch, what the macro knobs turn, and the quality setting.
use circuit_engine::{block::Knob, blocks, Patch};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

pub const MACROS: usize = 16;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Doc {
    pub name: String,
    pub patch: Patch,
    #[serde(default)]
    pub macros: Vec<Option<Target>>,
    /// Twice the internal sample rate, about twice the CPU.
    #[serde(default)]
    pub high_quality: bool,
}

/// Something a macro knob can turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Knob { block: String, knob: String },
    Cable { from: String, to: String },
}

const FACTORY: [&str; 3] = [
    include_str!("../patches/polivoks_feedback.json"),
    include_str!("../patches/polivoks_acid.json"),
    include_str!("../patches/cross_modulation.json"),
];

pub fn factory() -> Vec<Doc> {
    FACTORY.iter().map(|s| Doc::parse(s).expect("factory patch")).collect()
}

impl Default for Doc {
    fn default() -> Self {
        Doc::parse(FACTORY[0]).expect("factory patch")
    }
}

/// Cable amounts are knobs too.
pub fn cable_range() -> Knob {
    Knob { id: "amount".into(), min: -1.0, max: 1.0, default: 1.0, log: false, switch: false }
}

impl Doc {
    pub fn parse(s: &str) -> Result<Doc, String> {
        let mut d: Doc = serde_json::from_str(s).map_err(|e| e.to_string())?;
        d.macros.resize(MACROS, None);
        Ok(d)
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
