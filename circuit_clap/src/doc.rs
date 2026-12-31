//! What the project and preset files store: the patch, what the macro knobs turn, and the quality setting.
use circuit_engine::circuit::Spread;
use circuit_engine::{
    block::{BlockSpec, Knob},
    blocks::{self, control::Setup},
    netlist::{chips::{self, Chip}, stand_ins::Stand},
    Cable, Instance, Patch,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};

/// Slots the host can automate. More can be added at the end; fewer would break saved projects.
pub const MACROS: usize = 128;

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
    #[serde(default)]
    pub play: Play,
    /// How files from before 2026-12-24 said Quality::High; `tidy` translates it.
    #[serde(default, skip_serializing)]
    pub(crate) high_quality: bool,
    /// Where each block sits in the drawn view.
    #[serde(default)]
    pub layout: BTreeMap<String, [f32; 2]>,
    /// Where the second, third and fourth copy differ from the first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apart: Vec<Apart>,
    /// The imported circuits it plays, so that it also opens where they were never imported. `carry` keeps them up to date.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub circuits: Vec<Carried>,
}

/// A circuit inside a file. Reading it makes it known to the engine.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Carried(#[serde(serialize_with = "inner")] std::sync::Arc<serde_json::Value>);
fn inner<S: serde::Serializer>(v: &std::sync::Arc<serde_json::Value>, s: S) -> Result<S::Ok, S::Error> {
    v.as_ref().serialize(s)
}
impl<'de> Deserialize<'de> for Carried {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        blocks::own::register(&v).map_err(serde::de::Error::custom)?;
        Ok(Carried(v.into()))
    }
}

/// One setting of a copy: so far from the first copy's, in knob travel. When that one is turned or automated, all move along.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    /// 2, 3 or 4, as the window counts them.
    pub copy: usize,
    pub of: Target,
    pub by: f64,
}

fn is_one(n: &usize) -> bool {
    *n == 1
}
fn is_none(v: &f64) -> bool {
    *v == 0.0
}
fn is_full(w: &f64) -> bool {
    *w == 1.0
}

/// How keys become voices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Play {
    /// 1 = mono; 2, 4 or 8.
    pub voices: usize,
    /// 1, 2 or 4 circuits for every voice, side by side in stereo.
    #[serde(skip_serializing_if = "is_one")]
    pub copies: usize,
    /// How far apart they stand: 0 = all in the middle, 1 = from the far left to the far right.
    #[serde(skip_serializing_if = "is_full")]
    pub width: f64,
    /// How far apart the voices stand where there are no copies.
    #[serde(skip_serializing_if = "is_none")]
    pub fan: f64,
    /// Voices and copies while the host writes a file, if not the same.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendering: Option<[usize; 2]>,
    /// See `circuit_engine::engine::Detail`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub one_thread: bool,
    /// Mono: a key pressed while another is down starts the envelopes anew.
    pub restart: bool,
    /// Poly: how much the parts differ from voice to voice. Mono plays the printed values. Noise and drift are for both.
    pub spread: Spread,
}
impl Default for Play {
    fn default() -> Self {
        Play { voices: 1, copies: 1, width: 1.0, fan: 0.0, rendering: None, one_thread: false, restart: false, spread: Spread { resistors: 1.0, capacitors: 5.0, transistors: 3.0, tuning: 3.0, seed: 1, ..Spread::default() } }
    }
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
impl Quality {
    /// What the menu calls it. Files say "high" for the last one.
    pub fn name(self) -> &'static str {
        match self {
            Quality::Draft => "Draft",
            Quality::Normal => "Normal",
            Quality::High => "HQ offline",
        }
    }
}

fn yes() -> bool {
    true
}

/// Something an automation slot ("macro") can turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Knob { block: String, knob: String },
    Cable { from: String, to: String },
    /// How far apart the stereo copies stand.
    Spread,
    /// How far apart the voices stand.
    Fan,
}

/// The folders of the preset menu.
pub const FOLDERS: [&str; 8] = ["Patches", "TB-303", "Oscillators", "Filters", "Wavefolders and ring modulators", "Distortion", "Echo", "Drums and envelopes"];
/// The folders of the block menu. Every kind but "out" is in one of them.
pub const BLOCK_FOLDERS: [(&str, &[&str]); 9] = [
    ("Keys and input", &["host", "control", "input"]),
    ("Whole voices", &["acid_bassline", "basspp"]),
    ("Oscillators", &["vco", "arp2600_vco", "sh101_vco", "jp8_vco", "jp4_vco", "tube_vco", "chip_vco", "vco555", "prism", "trisine"]),
    ("LFOs", &["lfo", "sh101_lfo"]),
    ("Filters", &["sh101_vcf", "jp8_vcf", "growler", "growler_parts", "growler_euro", "shared_vcf", "acid_filter", "paired_ladder", "ladder", "brass_filter", "vactrol_vcf", "diode_chain", "gritty_multi", "gritty_twin", "lowpass_gate", "resonators", "buzzy_filter", "punchy_filter", "chip_vcf", "synthex_vcf", "tube_vcf"]),
    ("Wavefolders and ring modulators", &["wavefolder", "west_folder", "ringmod", "metalizer"]),
    ("Distortion", &["tubebox", "tapedeck", "fuzz4", "opdist", "filtdist", "monotropa"]),
    ("Echo", &["tapeecho", "tapeloop", "rackdelay", "echo3005", "echo3205", "pingpong"]),
    ("Envelopes and level", &["env", "sh101_env", "arp2600_env", "precision_adsr", "vca", "arp2600_vca", "vintage_vca", "tube_vca"]),
];
/// What the menus call a block. Files keep the type, so that old patches load; types not listed here are shown as they are.
pub fn title(kind: &str) -> &str {
    if let Some(name) = blocks::own::name(kind) {
        return name;
    }
    TITLES.iter().find(|t| t.0 == kind).map_or(kind, |t| t.1)
}
const TITLES: [(&str, &str); 53] = [
    ("lfo", "LFO"),
    ("pingpong", "ping-pong"),
    ("tube_vco", "Gas tube oscillator"), ("tube_vcf", "One-tube band-pass filter"), ("tube_vca", "Balanced tube amplifier"),
    ("synthex_vcf", "Synthex filter"), ("tubebox", "Tube box"),
    ("tapedeck", "tape machine"), ("tapeloop", "tape echo, free heads"),
    ("acid_bassline", "TB-303 sound board"), ("acid_filter", "TB-303 filter"), ("arp2600_env", "ARP 2600 envelopes"), ("arp2600_vca", "ARP 2600 amplifier"), ("arp2600_vco", "ARP 2600 oscillator"), ("basspp", "Bass++ drum"), ("brass_filter", "Yamaha CS filter"), ("buzzy_filter", "Wasp filter"),
    ("chip_vcf", "Digisound 80 filter"), ("chip_vco", "Digisound 80 oscillator"), ("diode_chain", "Steiner-Parker filter"), ("echo3005", "Deluxe Memory Man"), ("echo3205", "echo with one delay chip"),
    ("filtdist", "RAT"), ("fuzz4", "Big Muff"), ("gritty_multi", "MS-20 filter"), ("gritty_twin", "early MS-20 filters"), ("growler", "Polivoks filter, fast"), ("growler_parts", "Polivoks filter"), ("growler_euro", "Erica Synths Polivoks filter"),
    ("jp8_vcf", "Jupiter-8 filter"), ("jp4_vco", "Jupiter-4 oscillator"), ("jp8_vco", "Jupiter-8 oscillators"), ("ladder", "Minimoog filter"), ("lowpass_gate", "Buchla 292 low-pass gate"), ("opdist", "Distortion+"), ("paired_ladder", "ARP 2600 filter"),
    ("punchy_filter", "Pro-One filter"), ("rackdelay", "Yamaha E1010"), ("resonators", "PS-3100 resonators"), ("sh101_env", "SH-101 envelope"), ("sh101_lfo", "SH-101 LFO"), ("sh101_vcf", "SH-101 filter"),
    ("sh101_vco", "SH-101 oscillator"), ("shared_vcf", "shared-current filter"), ("tapeecho", "RE-501 tape echo"), ("prism", "Prism triangle oscillator"), ("trisine", "triangle and sine oscillator"), ("ringmod", "ring modulator"), ("precision_adsr", "precision envelope"), ("vactrol_vcf", "vactrol filter"), ("vco555", "VCO-555"), ("vintage_vca", "vintage VCA"), ("west_folder", "Buchla 259 folder"),
];
/// How a block is called in the window and in the host. A block added from the menu before 2026-12-27 has an id made of its type, "buzzy_filter1": it is
/// shown as "Wasp filter 1". The id itself must stay, since the tolerances of the parts are drawn from it.
pub fn shown(id: &str) -> String {
    let number = |kind: &str| id.strip_prefix(kind).filter(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
    TITLES.iter().find_map(|(kind, title)| number(kind).map(|n| format!("{title} {n}"))).unwrap_or_else(|| id.into())
}
/// The same for a cable's end, "block.jack".
pub fn shown_end(end: &str) -> String {
    end.split_once('.').map_or(end.into(), |(id, jack)| format!("{}.{jack}", shown(id)))
}
const FACTORY: [(&str, &str); 76] = [
    ("Patches", include_str!("../patches/start.json")), // what a new plugin opens with: no feedback cables, two envelopes
    ("Patches", include_str!("../patches/growler_feedback.json")),
    ("Patches", include_str!("../patches/growler_acid.json")),
    ("Patches", include_str!("../patches/sh101_voice.json")),
    ("Patches", include_str!("../patches/sh101_fm.json")),
    ("Patches", include_str!("../patches/jp8_voice.json")),
    ("Patches", include_str!("../patches/jp8_sync.json")),
    ("Patches", include_str!("../patches/cross_modulation.json")),
    ("Patches", include_str!("../patches/arp2600_voice.json")),
    ("Patches", include_str!("../patches/arp2600_own.json")),
    ("Patches", include_str!("../patches/tube_voice.json")),
    ("Filters", include_str!("../patches/shared_duck.json")),
    ("Filters", include_str!("../patches/shared_growl.json")),
    ("Filters", include_str!("../patches/shared_broken.json")),
    ("Filters", include_str!("../patches/growler_parts.json")),
    ("Filters", include_str!("../patches/growler_euro.json")),
    ("Oscillators", include_str!("../patches/arp2600_vco.json")),
    ("Oscillators", include_str!("../patches/jp4_vco.json")),
    ("Oscillators", include_str!("../patches/tube_vco.json")),
    ("Oscillators", include_str!("../patches/chip_vco.json")),
    ("Oscillators", include_str!("../patches/vco555.json")),
    ("Oscillators", include_str!("../patches/prism.json")),
    ("Oscillators", include_str!("../patches/trisine.json")),
    ("Filters", include_str!("../patches/paired_ladder.json")),
    ("Filters", include_str!("../patches/ladder.json")),
    ("Filters", include_str!("../patches/brass_filter.json")),
    ("Filters", include_str!("../patches/vactrol_vcf.json")),
    ("Filters", include_str!("../patches/diode_chain.json")),
    ("Wavefolders and ring modulators", include_str!("../patches/west_folder.json")),
    ("Wavefolders and ring modulators", include_str!("../patches/wavefolder.json")),
    ("Wavefolders and ring modulators", include_str!("../patches/ringmod.json")),
    ("Distortion", include_str!("../patches/monotropa.json")),
    ("Filters", include_str!("../patches/gritty_multi.json")),
    ("Filters", include_str!("../patches/gritty_twin.json")),
    ("Filters", include_str!("../patches/lowpass_gate.json")),
    ("Filters", include_str!("../patches/resonators.json")),
    ("Filters", include_str!("../patches/buzzy_filter.json")),
    ("Drums and envelopes", include_str!("../patches/basspp.json")),
    ("Filters", include_str!("../patches/punchy_filter.json")),
    ("Filters", include_str!("../patches/chip_vcf.json")),
    ("Filters", include_str!("../patches/synthex_vcf.json")),
    ("Filters", include_str!("../patches/tube_vcf.json")),
    ("Filters", include_str!("../patches/jp8_vcf.json")),
    ("Wavefolders and ring modulators", include_str!("../patches/metalizer.json")),
    ("Drums and envelopes", include_str!("../patches/precision_adsr.json")),
    ("Drums and envelopes", include_str!("../patches/vintage_vca.json")),
    ("Drums and envelopes", include_str!("../patches/arp2600_vca.json")),
    ("Drums and envelopes", include_str!("../patches/tube_vca.json")),
    ("TB-303", include_str!("../patches/acid_filter.json")),
    ("TB-303", include_str!("../patches/acid_board.json")),
    ("TB-303", include_str!("../patches/acid_sequencer.json")),
    ("Distortion", include_str!("../patches/acid_fuzz4.json")),
    ("Distortion", include_str!("../patches/acid_opdist.json")),
    ("Distortion", include_str!("../patches/acid_filtdist.json")),
    ("Distortion", include_str!("../patches/acid_tubebox.json")),
    ("Distortion", include_str!("../patches/effect_tubebox.json")),
    ("Distortion", include_str!("../patches/effect_fuzz4.json")),
    ("Distortion", include_str!("../patches/effect_opdist.json")),
    ("Distortion", include_str!("../patches/effect_filtdist.json")),
    ("Distortion", include_str!("../patches/effect_tapedeck.json")),
    ("Distortion", include_str!("../patches/acid_tapedeck.json")),
    ("Distortion", include_str!("../patches/effect_resonators.json")),
    ("Echo", include_str!("../patches/ladder_echo.json")),
    ("Echo", include_str!("../patches/acid_echo.json")),
    ("Echo", include_str!("../patches/effect_echo3205.json")),
    ("Echo", include_str!("../patches/effect_echo3005.json")),
    ("Echo", include_str!("../patches/effect_rackdelay.json")),
    ("Echo", include_str!("../patches/acid_rackdelay.json")),
    ("Echo", include_str!("../patches/effect_tapeecho.json")),
    ("Echo", include_str!("../patches/effect_twotapes.json")),
    ("Echo", include_str!("../patches/effect_tapepingpong.json")),
    ("Echo", include_str!("../patches/effect_bbdpingpong.json")),
    ("Echo", include_str!("../patches/effect_tapechorus.json")),
    ("Echo", include_str!("../patches/acid_tapeecho.json")),
    ("Echo", include_str!("../patches/effect_tapeloop.json")),
    ("Echo", include_str!("../patches/acid_tapeloop.json")),
];

/// A preset for one block. A patch file can name one for a block ("load"); whatever the file sets itself wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    pub name: String,
    #[serde(deserialize_with = "blocks::kind_from")]
    pub kind: String,
    #[serde(default)]
    pub knobs: BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bom: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<Setup>,
}

const MODULES: [&str; 9] = [
    include_str!("../modules/acid_sequencer.json"),
    include_str!("../modules/acid_live.json"),
    include_str!("../modules/acid_line.json"),
    include_str!("../modules/fuzz4_1969.json"),
    include_str!("../modules/fuzz4_1973.json"),
    include_str!("../modules/fuzz4_1973_lead.json"),
    include_str!("../modules/fuzz4_1991.json"),
    include_str!("../modules/resonators_divider.json"),
    include_str!("../modules/resonators_fast.json"),
];

pub fn factory_modules() -> Vec<Module> {
    MODULES.iter().map(|s| serde_json::from_str(s).expect("factory module")).collect()
}

impl Module {
    pub fn of(b: &Instance, name: &str) -> Module {
        // the default of every knob is written out, so the module sounds the same even if a default changes
        let mut knobs: BTreeMap<_, _> = blocks::spec(&b.kind).map_or(vec![], |s| s.knobs).into_iter().map(|k| (k.id, k.default)).collect();
        knobs.extend(b.knobs.clone());
        Module { name: name.into(), kind: b.kind.clone(), knobs, bom: b.bom.clone(), setup: b.setup.clone() }
    }
    pub fn apply(&self, b: &mut Instance) {
        (b.knobs, b.bom, b.setup, b.preset) = (self.knobs.clone(), self.bom.clone(), self.setup.clone(), Some(self.name.clone()));
    }
}

/// Replace every "load" in a patch file by what the module preset of that name holds.
fn load_modules(v: &mut serde_json::Value) -> Result<(), String> {
    let blocks = v.pointer_mut("/patch/blocks").and_then(|b| b.as_array_mut()).into_iter().flatten().filter_map(|b| b.as_object_mut());
    for b in blocks {
        let Some(name) = b.remove("load") else { continue };
        let (name, kind) = (name.as_str().unwrap_or_default().to_string(), blocks::now_called(b.get("type").and_then(|k| k.as_str()).unwrap_or_default()).to_string());
        let own = |m: &Module| m.name == name && m.kind == kind;
        let m = factory_modules().into_iter().find(own).or_else(|| user_modules().into_iter().find(own));
        let m = m.ok_or_else(|| format!("needs the module preset '{name}' for a '{kind}' block, which is not here"))?;
        let mut from = serde_json::to_value(&m).map_err(|e| e.to_string())?;
        for key in ["knobs", "bom"] {
            if let (Some(all), Some(own)) = (from.get_mut(key).and_then(|a| a.as_object_mut()), b.get(key).and_then(|o| o.as_object())) {
                all.extend(own.clone());
            }
        }
        for key in ["knobs", "bom", "setup"] {
            if let Some(new) = from.get_mut(key) {
                if key != "setup" || !b.contains_key(key) {
                    b.insert(key.into(), new.take());
                }
            }
        }
        b.insert("preset".into(), name.into());
    }
    Ok(())
}

/// What the effect version opens with.
pub fn first_effect() -> Doc {
    factory().into_iter().find(Doc::is_effect).expect("factory effect")
}

pub fn factory_folder(name: &str) -> impl Iterator<Item = Doc> + '_ {
    FACTORY.iter().filter(move |s| s.0 == name).map(|s| Doc::parse(s.1).expect("factory patch"))
}

pub fn factory() -> Vec<Doc> {
    FACTORY.iter().map(|s| Doc::parse(s.1).expect("factory patch")).collect()
}

impl Doc {
    /// Made for the effect version: it treats what comes in.
    pub fn is_effect(&self) -> bool {
        self.patch.blocks.iter().any(|b| b.kind == "input")
    }
}

fn renew_knobs(kind: &str, knobs: &mut BTreeMap<String, f64>) {
    if let Some(dry) = (kind == "tapeecho").then(|| knobs.remove("dry")).flatten() {
        knobs.insert("mix".into(), if dry > 0.5 { 0.5 } else { 1.0 });
    }
    if kind == "punchy_filter" {
        knobs.remove("voct_trim");
    }
}

impl Default for Doc {
    fn default() -> Self {
        Doc::parse(FACTORY[0].1).expect("factory patch")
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
    Knob { id: "amount".into(), min: -1.0, max: 1.0, default: 1.0, log: false, switch: false, about: String::new() }
}

impl Doc {
    pub fn parse(s: &str) -> Result<Doc, String> {
        let mut v: serde_json::Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        load_modules(&mut v)?;
        let mut d: Doc = serde_json::from_value(v).map_err(|e| e.to_string())?;
        d.tidy();
        Ok(d)
    }

    pub fn quality_when(&self, rendering: bool) -> Quality {
        if rendering && self.render_high { Quality::High } else { self.quality }
    }

    /// Do keys play it? An effect without a keys block has nothing to tell its voices apart: more of them would only be louder.
    pub fn has_keys(&self) -> bool {
        !self.is_effect() || self.patch.blocks.iter().any(|b| blocks::plays_notes(&b.kind))
    }
    /// Voices and copies.
    pub fn size_when(&self, rendering: bool) -> (usize, usize) {
        let (voices, copies) = match self.play.rendering {
            Some([voices, copies]) if rendering => (voices, copies),
            _ => (self.play.voices, self.play.copies),
        };
        (if self.has_keys() { voices } else { 1 }, copies)
    }
    /// Do voices without copies play, now or while rendering?
    pub fn fans(&self) -> bool {
        [false, true].iter().any(|r| { let (voices, copies) = self.size_when(*r); voices > 1 && copies == 1 })
    }
    /// How many copies there are to set.
    pub fn copies(&self) -> usize {
        self.play.copies.max(self.play.rendering.map_or(1, |r| r[1]))
    }
    /// How far copy `c` (0 = the first) is from the first one, in knob travel.
    pub fn shift(&self, c: usize, t: &Target) -> f64 {
        self.apart.iter().find(|a| a.copy == c + 1 && &a.of == t).map_or(0.0, |a| a.by)
    }
    pub fn set_shift(&mut self, c: usize, t: &Target, by: f64) {
        self.apart.retain(|a| a.copy != c + 1 || &a.of != t);
        let by = (1e6 * by).round() / 1e6;
        if c > 0 && by != 0.0 {
            self.apart.push(Apart { copy: c + 1, of: t.clone(), by });
        }
    }
    /// What copy `c` plays.
    pub fn patch_of(&self, c: usize) -> Patch {
        let mut d = self.clone();
        for a in self.apart.iter().filter(|a| a.copy == c + 1) {
            if let Some((k, v)) = self.lookup(&a.of) {
                d.set(&a.of, k.from_unit((k.to_unit(v) + a.by).clamp(0.0, 1.0)));
            }
        }
        d.patch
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
            Target::Fan => Some((Knob { id: "fan".into(), min: 0.0, max: 1.0, default: 0.0, log: false, switch: false,
                about: "How far apart the voices stand. 0: mono. 1: from far left to far right. Every new note takes the next voice, on the other side, so chords fan out and arpeggios jump about.".into() }, self.play.fan)),
            Target::Spread => Some((Knob { id: "spread".into(), min: 0.0, max: 1.0, default: 1.0, log: false, switch: false,
                about: "How far apart the stereo copies stand. 0: mono, all in the middle. 1: full separation, the first copy left and the last one right. In an effect each copy also hears that much of its own side only.".into() }, self.play.width)),
        }
    }

    /// Knob travel (0..1) each macro should have to match the values stored in the patch.
    pub fn macro_positions(&self) -> [Option<f32>; MACROS] {
        std::array::from_fn(|i| {
            let (k, v) = self.lookup(self.macros.get(i)?.as_ref()?)?;
            Some(k.to_unit(v) as f32)
        })
    }

    /// What the host shows for slot `m` at position `u`: the thing it turns and the value there.
    pub fn slot_text(&self, m: usize, u: f32) -> Option<String> {
        let k = self.lookup(self.macros.get(m)?.as_ref()?)?.0;
        let v = k.from_unit(u as f64);
        Some(if k.switch { if v > 0.5 { "on" } else { "off" }.into() } else { format!("{v:.4}") })
    }

    /// What the host calls a slot: "flt cutoff", or for a cable "env.out > flt.cv". None if it is free.
    pub fn slot_name(&self, m: usize) -> Option<String> {
        let t = self.macros.get(m)?.as_ref()?;
        self.lookup(t)?;
        Some(match t {
            Target::Knob { block, knob } => format!("{} {knob}", shown(block)),
            Target::Cable { from, to } => format!("{} > {}", shown_end(from), shown_end(to)),
            Target::Spread => "stereo spread".into(),
            Target::Fan => "voice spread".into(),
        })
    }

    /// The way back, also for a bare number typed into the host.
    pub fn slot_position(&self, m: usize, text: &str) -> Option<f32> {
        let k = self.lookup(self.macros.get(m)?.as_ref()?)?.0;
        let v = match text.rsplit(": ").next()?.trim() {
            "on" => 1.0,
            "off" => 0.0,
            v => crate::value::parse(v)?,
        };
        Some(k.to_unit(v) as f32)
    }

    /// The knobs of the blocks that `which` picks.
    pub fn knobs(&self, which: impl Fn(&Instance) -> bool) -> Vec<Target> {
        self.patch.blocks.iter().filter(|b| which(b)).flat_map(|b| blocks::spec(&b.kind).map_or(vec![], |s| s.knobs).into_iter().map(|k| Target::Knob { block: b.id.clone(), knob: k.id })).collect()
    }

    /// Give every value among `ts` that has no slot yet a free one; returns them with the value they have now. Slots after the last one in use come first:
    /// one that was given back may still have automation or a modulator in the host, which would now move something else.
    pub fn automate(&mut self, ts: Vec<Target>) -> Vec<(usize, f32)> {
        self.macros.resize(MACROS, None);
        let mut new = Vec::new();
        for t in ts {
            let (Some((k, v)), false) = (self.lookup(&t), self.macros.contains(&Some(t.clone()))) else { continue };
            let after = self.macros.iter().rposition(Option::is_some).map_or(0, |m| m + 1);
            let Some(m) = (after < MACROS).then_some(after).or_else(|| self.macros.iter().position(Option::is_none)) else { break };
            self.macros[m] = Some(t);
            new.push((m, k.to_unit(v) as f32));
        }
        new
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
            Target::Spread => self.play.width = v,
            Target::Fan => self.play.fan = v,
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

    /// "Wasp filter 1", "vco1": the first number that is free.
    pub(crate) fn free_id(&self, kind: &str) -> String {
        let name = title(kind);
        let space = if name == kind { "" } else { " " };
        (1..).map(|n| format!("{name}{space}{n}")).find(|id| self.patch.blocks.iter().all(|b| &b.id != id)).unwrap()
    }

    pub fn add_block(&mut self, kind: &str, at: Option<[f32; 2]>) {
        let id = self.free_id(kind);
        if let Some(at) = at {
            self.layout.insert(id.clone(), at);
        }
        self.patch.blocks.push(Instance { id, kind: kind.into(), knobs: Default::default(), bom: Default::default(), ..Default::default() });
        self.carry();
    }

    /// Take along the imported circuits that are played, and only those.
    fn carry(&mut self) {
        let used: std::collections::BTreeSet<&str> = self.patch.blocks.iter().map(|b| b.kind.as_str()).filter(|k| blocks::own::is_own(k)).collect();
        self.circuits = used.into_iter().filter_map(blocks::own::json).map(|v| Carried(v.into())).collect();
    }

    /// How many blocks are imported circuits of this name.
    pub fn own_blocks(&self, name: &str) -> usize {
        self.patch.blocks.iter().filter(|b| blocks::own::name(&b.kind) == Some(&blocks::own::called(name))).count()
    }
    /// The blocks of that name become this newer version. What it no longer has goes: jacks with their cables, knobs, changed parts. A part whose value is
    /// another one in the new drawing has that, whatever was set in the block.
    pub fn renew_own(&mut self, kind: &str) {
        let (Some(new), name) = (blocks::spec(kind), blocks::own::name(kind)) else { return };
        for b in self.patch.blocks.iter_mut().filter(|b| blocks::own::name(&b.kind) == name) {
            let old = blocks::spec(&b.kind);
            b.kind = kind.into();
            b.knobs.retain(|k, _| new.knobs.iter().any(|n| &n.id == k));
            b.bom.retain(|id, _| {
                let value = |s: &circuit_engine::BlockSpec| s.parts.iter().find(|p| &p.id == id).map(|p| (p.kind.clone(), p.value.clone()));
                let now = value(&new);
                now.is_some() && old.as_ref().and_then(value) == now
            });
            let has = |end: &str, jacks: &[circuit_engine::block::Port]| end.split_once('.').is_none_or(|(id, jack)| id != b.id || jacks.iter().any(|j| j.id == jack));
            self.patch.cables.retain(|c| has(&c.from, &new.outputs) && has(&c.to, &new.inputs));
        }
    }

    /// Kinds that can still be added (one output and at most one source of notes per patch).
    pub fn addable(&self) -> impl Iterator<Item = &'static str> + '_ {
        blocks::kinds().filter(|k| *k != "out" && (!blocks::plays_notes(k) || self.patch.blocks.iter().all(|b| !blocks::plays_notes(&b.kind))))
    }

    /// Fill in what an older or hand-written file leaves out.
    pub fn tidy(&mut self) {
        if std::mem::take(&mut self.high_quality) {
            self.quality = Quality::High;
        }
        self.macros.resize(MACROS, None);
        self.renew();
        self.carry();
        self.place();
    }

    /// Patches from before 2026-12-28: the RE-501 had a switch "dry" where it now has "mix". On is the middle, off the right end. A macro on it is let go,
    /// since its positions mean something else now. The Pro-One filter lost a trimmer with the cutoff section that was not its own.
    fn renew(&mut self) {
        let kinds: BTreeMap<String, String> = self.patch.blocks.iter().map(|b| (b.id.clone(), b.kind.clone())).collect();
        let gone = |t: &Target| matches!(t, Target::Knob { block, knob } if matches!((kinds.get(block).map(|k| k.as_str()), knob.as_str()), (Some("tapeecho"), "dry") | (Some("punchy_filter"), "voct_trim")));
        self.macros.iter_mut().for_each(|m| if m.as_ref().is_some_and(gone) { *m = None });
        self.apart.retain(|a| !gone(&a.of));
        self.patch.blocks.iter_mut().for_each(|b| renew_knobs(&b.kind, &mut b.knobs));
    }
    /// A project of the host keeps the macros' positions beside the patch. Where one stood on that old switch, it has to be written into the patch before `tidy`.
    pub fn keep_old(&mut self, positions: &[f32; MACROS]) {
        for (t, &u) in self.macros.iter().zip(positions) {
            let Some(Target::Knob { block, knob }) = t else { continue };
            self.patch.blocks.iter_mut().filter(|b| knob == "dry" && b.kind == "tapeecho" && &b.id == block).for_each(|b| { b.knobs.insert("dry".into(), u as f64); });
        }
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
            x += wide + 42.0;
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
        let known: Vec<bool> = self.apart.iter().map(|a| self.lookup(&a.of).is_some()).collect();
        let mut known = known.into_iter();
        self.apart.retain(|_| known.next().unwrap());
        self.layout.retain(|id, _| self.patch.blocks.iter().any(|b| &b.id == id));
        self.carry();
        self.place();
    }
}

/// The unit tests have a folder of their own: they must never touch the presets of whoever runs them.
#[cfg(test)]
pub(crate) fn data_dir() -> Option<PathBuf> {
    Some(std::env::temp_dir().join(format!("circuit-patcher-tests-{}", std::process::id())))
}
#[cfg(not(test))]
fn data_dir() -> Option<PathBuf> {
    Some(directories::ProjectDirs::from("online", "aavepyora", "circuit-patcher")?.data_dir().into())
}

/// The size of the window is a matter of the screen, not of the song: one setting for all.
pub fn scale() -> f32 {
    let text = data_dir().and_then(|d| fs::read_to_string(d.join("scale.txt")).ok());
    text.and_then(|t| t.trim().parse().ok()).filter(|s| SCALES.contains(s)).unwrap_or(1.0)
}

pub const SCALES: [f32; 7] = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5];

pub fn save_scale(s: f32) -> std::io::Result<()> {
    let dir = data_dir().ok_or_else(|| std::io::Error::other("no data folder"))?;
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("scale.txt"), s.to_string())
}

pub fn user_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("patches"))
}

fn safe(name: &str) -> Option<String> {
    let safe: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
    (!safe.is_empty()).then_some(safe)
}

/// "Folder/Name" as typed when saving: the folder is empty if none was given.
pub fn split_name(typed: &str) -> (&str, &str) {
    let (folder, name) = typed.split_once('/').unwrap_or(("", typed));
    (folder.trim(), name.trim())
}

/// The file of a patch saved as "Name" or "Folder/Name".
pub fn file_for(typed: &str) -> Option<PathBuf> {
    let (folder, name) = split_name(typed);
    let dir = if folder.is_empty() { user_dir()? } else { user_dir()?.join(safe(folder)?) };
    Some(dir.join(safe(name)? + ".json"))
}

/// Module presets lie in one folder per kind of block.
pub fn module_file(kind: &str, name: &str) -> Option<PathBuf> {
    Some(data_dir()?.join("modules").join(safe(kind)?).join(safe(name)? + ".json"))
}

fn json_files(dir: Option<PathBuf>) -> impl Iterator<Item = PathBuf> {
    dir.and_then(|d| fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json"))
}

/// Every readable module preset of the user, by name.
pub fn user_modules() -> Vec<Module> {
    let mut all: Vec<Module> = blocks::kinds()
        .flat_map(|k| [Some(k), blocks::once_called(k)]).flatten()
        .map(String::from).chain(blocks::own::kinds())
        .flat_map(|k| json_files(data_dir().and_then(|d| Some(d.join("modules").join(safe(&k)?)))))
        .filter_map(|p| serde_json::from_str(&fs::read_to_string(p).ok()?).ok())
        .map(|mut m: Module| { renew_knobs(&m.kind, &mut m.knobs); m })
        .collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// The circuits the user has imported, by kind, and what is wrong with files that can't be used. Files are read again when they change.
pub fn user_circuits() -> (Vec<String>, Vec<(String, String)>) {
    type Read = BTreeMap<PathBuf, (Option<std::time::SystemTime>, Result<String, String>)>;
    static READ: std::sync::Mutex<Read> = std::sync::Mutex::new(BTreeMap::new());
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    let (mut good, mut bad) = (vec![], vec![]);
    let mut files: Vec<PathBuf> = json_files(data_dir().map(|d| d.join("circuits"))).collect();
    files.sort();
    for p in files {
        let when = fs::metadata(&p).and_then(|m| m.modified()).ok();
        if read.get(&p).is_none_or(|r| r.0 != when) {
            let it = fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())).and_then(|v| blocks::own::register(&v));
            read.insert(p.clone(), (when, it));
        }
        match &read[&p].1 {
            Ok(kind) if !good.contains(kind) => good.push(kind.clone()),
            Ok(_) => {}
            Err(e) => bad.push((p.file_name().unwrap_or_default().to_string_lossy().into_owned(), e.clone())),
        }
    }
    (good, bad)
}

/// Reads the user's chip files for the import, and returns what is wrong with those that can't be used.
pub fn load_chips() -> Vec<(String, String)> {
    let (mut good, mut bad) = (vec![], vec![]);
    let mut files: Vec<PathBuf> = json_files(chip_dir()).collect();
    files.sort();
    for p in files {
        match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Chip::read(&t)) {
            Ok(c) => good.push(c.into()),
            Err(e) => bad.push((p.file_name().unwrap_or_default().to_string_lossy().into_owned(), e)),
        }
    }
    chips::set_own(good);
    bad
}
/// What the user has let stand in for parts that are not known, by `Drawn::called`.
pub fn stand_ins() -> BTreeMap<String, Stand> {
    stand_in_file().and_then(|f| fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
pub fn save_stand_ins(all: &BTreeMap<String, Stand>) -> io::Result<()> {
    write(stand_in_file(), all)
}
fn stand_in_file() -> Option<PathBuf> {
    Some(data_dir()?.join("stand-ins.json"))
}

/// Where chip files of the user lie, see circuit_engine/chips/README.md.
pub fn chip_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("chips"))
}

/// The file of an imported circuit. None: it needs a name.
pub fn circuit_file(name: &str) -> Option<PathBuf> {
    Some(data_dir()?.join("circuits").join(safe(name)? + ".json"))
}
pub fn save_circuit(name: &str, v: &serde_json::Value) -> io::Result<()> {
    write(circuit_file(name), v)
}

/// Where a search for files starts.
pub fn home() -> PathBuf {
    directories::UserDirs::new().map(|u| u.home_dir().into()).filter(|h: &PathBuf| h.is_dir()).unwrap_or_else(|| "/".into())
}

pub fn save_module(m: &Module) -> io::Result<()> {
    write(module_file(&m.kind, &m.name), m)
}

fn write(file: Option<PathBuf>, what: &impl Serialize) -> io::Result<()> {
    let p = file.ok_or_else(|| io::Error::other("it needs a name"))?;
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(what)?)?;
    fs::rename(tmp, p)
}

/// Every readable patch of the user as (folder, patch), sorted; the folder is empty for patches that lie in none. Unreadable
/// files come back as (file name, reason).
pub fn user_patches() -> (Vec<(String, Doc)>, Vec<(String, String)>) {
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let inside = user_dir().and_then(|d| fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir());
    for (folder, dir) in inside.map(|p| (name(&p), Some(p))).chain([(String::new(), user_dir())]) {
        for p in json_files(dir) {
            match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| Doc::parse(&s)) {
                Ok(d) => good.push((folder.clone(), d)),
                Err(e) => bad.push((name(&p), e)),
            }
        }
    }
    good.sort_by(|a, b| (&a.0, &a.1.name).cmp(&(&b.0, &b.1.name)));
    (good, bad)
}

/// `folder` may be empty.
pub fn save(folder: &str, doc: &Doc) -> io::Result<()> {
    write(file_for(&format!("{folder}/{}", doc.name)), doc)
}
