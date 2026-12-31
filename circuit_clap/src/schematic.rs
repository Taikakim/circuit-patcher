//! Looking inside a block that runs from its parts list: its schematic, live voltages and currents, and other part values.
//! The picture is a hand-made drawing file per circuit (drawings/<kind>.json: pages saying where parts, wires and labels go); the test
//! `a_drawing_connects_exactly_what_the_parts_list_connects` keeps it honest. Values come from the circuit and the patch.
use super::*;
use crate::player::Readings;
use circuit_engine::block::{BlockSpec, Part};
use circuit_engine::circuit::{expr, matter::{matter, Change, Matter, CAPACITOR, RESISTOR, TRANSISTOR}, models, turn, Circuit, Taper};
use egui::{pos2, vec2, Align2, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::{atomic::AtomicBool, Arc, Mutex};
#[path = "autodraw.rs"]
mod autodraw;

/// One page of a circuit. Names on it connect to the same name on every page.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub name: String,
    pub size: [f32; 2],
    inspector: [f32; 4],
    pub knobs: BTreeMap<String, [f32; 2]>,
    pub parts: BTreeMap<String, Place>,
    pub wires: Vec<Wire>,
    pub flags: Vec<Flag>,
    pub readings: Vec<Flag>,
    #[serde(default)]
    pub zones: Vec<Zone>,
}
/// A coloured area: what this part of the circuit does, and parts worth changing. The test `what_the_hints_promise_is_true`
/// measures every suggestion and every time.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub name: String,
    color: [u8; 3],
    title: [f32; 2],
    areas: Vec<[f32; 4]>,
    hint: String,
    #[serde(default)]
    pub times: Vec<Time>,
    #[serde(default)]
    pub tries: Vec<Try>,
}
/// Seconds, from part values by their refs; `VR6_low` = the resistance of that pot from its wiper to its third pin.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Time {
    pub label: String,
    pub seconds: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Try {
    pub parts: Vec<String>,
    pub times: f64,
    pub says: String,
}

impl Time {
    pub fn work_out(&self, spec: &BlockSpec, bom: &BTreeMap<String, String>, knobs: &[f64]) -> Option<f64> {
        let list: Vec<(String, f64)> = spec.parts.iter().filter_map(|p| {
            let v = (if matches!(p.kind.as_str(), "res" | "pot") { expr::ohms } else { expr::value })(value_of(p, bom))?;
            let low = p.knob.as_ref().and_then(|k| spec.knobs.iter().position(|o| &o.id == k)).map(|k| v * turn(knobs[k], Taper::of(p.taper.as_deref()).unwrap_or(Taper::Linear)));
            Some([Some((p.id.clone(), v)), low.map(|l| (format!("{}_low", p.id), l))])
        }).flatten().flatten().collect();
        let f = expr::Expr::parse(&self.seconds, &|n| list.iter().position(|l| l.0 == n).map(expr::Name::Node)).ok()?;
        Some(f.eval(&list.iter().map(|l| l.1).collect::<Vec<_>>(), &[]).0)
    }
}
#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct Place {
    at: [f32; 2],
    /// a quarter turn, so the first of two pins points left
    #[serde(default)]
    turn: bool,
    #[serde(default)]
    flip: bool,
    /// upside down
    #[serde(default)]
    up: bool,
    /// draw a formula current as a box; wires end on the box
    #[serde(default)]
    boxed: bool,
}
#[derive(Deserialize)]
pub struct Wire {
    pub node: String,
    pub path: Vec<[f32; 2]>,
}
/// A name on the drawing. Flags with the same node are connected.
#[derive(Deserialize)]
pub struct Flag {
    pub node: String,
    pub at: [f32; 2],
    side: String,
}

const DRAWINGS: [(&str, &str); 52] = [("arp2600_env", include_str!("../drawings/arp2600_env.json")), ("tube_vca", include_str!("../drawings/tube_vca.json")), ("tube_vco", include_str!("../drawings/tube_vco.json")), ("tube_vcf", include_str!("../drawings/tube_vcf.json")), ("jp4_vco", include_str!("../drawings/jp4_vco.json")), ("growler_euro", include_str!("../drawings/growler_euro.json")), ("tubebox", include_str!("../drawings/tubebox.json")), ("synthex_vcf", include_str!("../drawings/synthex_vcf.json")), ("tapedeck", include_str!("../drawings/tapedeck.json")), ("tapeloop", include_str!("../drawings/tapeloop.json")), ("arp2600_vco", include_str!("../drawings/arp2600_vco.json")), ("arp2600_vca", include_str!("../drawings/arp2600_vca.json")), ("vintage_vca", include_str!("../drawings/vintage_vca.json")), ("sh101_env", include_str!("../drawings/sh101_env.json")), ("sh101_lfo", include_str!("../drawings/sh101_lfo.json")), ("sh101_vco", include_str!("../drawings/sh101_vco.json")), ("sh101_vcf", include_str!("../drawings/sh101_vcf.json")), ("jp8_vco", include_str!("../drawings/jp8_vco.json")), ("jp8_vcf", include_str!("../drawings/jp8_vcf.json")), ("tapeecho", include_str!("../drawings/tapeecho.json")), ("rackdelay", include_str!("../drawings/rackdelay.json")), ("echo3005", include_str!("../drawings/echo3005.json")), ("echo3205", include_str!("../drawings/echo3205.json")), ("vco555", include_str!("../drawings/vco555.json")), ("buzzy_filter", include_str!("../drawings/buzzy_filter.json")), ("resonators", include_str!("../drawings/resonators.json")), ("lowpass_gate", include_str!("../drawings/lowpass_gate.json")), ("gritty_twin", include_str!("../drawings/gritty_twin.json")), ("ringmod", include_str!("../drawings/ringmod.json")), ("west_folder", include_str!("../drawings/west_folder.json")), ("prism", include_str!("../drawings/prism.json")), ("trisine", include_str!("../drawings/trisine.json")), ("metalizer", include_str!("../drawings/metalizer.json")), ("punchy_filter", include_str!("../drawings/punchy_filter.json")), ("chip_vcf", include_str!("../drawings/chip_vcf.json")), ("precision_adsr", include_str!("../drawings/precision_adsr.json")), ("fuzz4", include_str!("../drawings/fuzz4.json")), ("opdist", include_str!("../drawings/opdist.json")), ("filtdist", include_str!("../drawings/filtdist.json")), ("basspp", include_str!("../drawings/basspp.json")), ("paired_ladder", include_str!("../drawings/paired_ladder.json")), ("chip_vco", include_str!("../drawings/chip_vco.json")), ("acid_filter", include_str!("../drawings/acid_filter.json")), ("ladder", include_str!("../drawings/ladder.json")), ("diode_chain", include_str!("../drawings/diode_chain.json")), ("wavefolder", include_str!("../drawings/wavefolder.json")), ("monotropa", include_str!("../drawings/monotropa.json")), ("gritty_multi", include_str!("../drawings/gritty_multi.json")), ("growler_parts", include_str!("../drawings/growler_parts.json")), ("acid_bassline", include_str!("../drawings/acid_bassline.json")), ("vactrol_vcf", include_str!("../drawings/vactrol_vcf.json")), ("brass_filter", include_str!("../drawings/brass_filter.json"))];
const BOX: Vec2 = vec2(140.0, 40.0);
/// The oscillator chip: its pins 1 to 16, sorted by what they do and not by where they are on the package, and their names.
const VCO_PINS: [[f32; 2]; 16] = [[-70.0, 30.0], [-70.0, 60.0], [30.0, 90.0], [70.0, 0.0], [70.0, 30.0], [-30.0, -90.0], [70.0, 60.0], [70.0, -30.0], [30.0, -90.0], [70.0, -60.0], [-30.0, 90.0], [0.0, 90.0], [-70.0, -60.0], [-70.0, 0.0], [-70.0, -30.0], [0.0, -90.0]];
const VCO_NAMES: [&str; 16] = ["scale", "scale", "V-", "pulse", "width", "sync", "high", "saw", "soft", "tri", "cap", "gnd", "linear", "gain", "pitch", "V+"];

const SAW_PINS: [[f32; 2]; 12] = [[-70.0, 0.0], [70.0, 0.0], [-70.0, -30.0], [30.0, 90.0], [-70.0, -60.0], [-70.0, 30.0], [-70.0, 60.0], [70.0, 30.0], [70.0, 60.0], [70.0, -30.0], [-30.0, 90.0], [70.0, -60.0]];
const SAW_NAMES: [&str; 11] = ["current", "saw", "top", "gnd", "sync", "width", "half", "pulse", "square", "fold", "cap"];
/// The same place in the ARP 2600, where more of the board is inside.
const ARP_NAMES: [&str; 11] = ["current", "saw", "range", "gnd", "trim", "width", "big cap", "pulse", "refill", "fold", "cap"];
/// And in the Jupiter-4: the core, the counter and the ramp made of its pulses. The last pin is the pulses on their way back to the loop.
const JP4_NAMES: [&str; 12] = ["current", "ramp", "range", "gnd", "ramp in", "width", "ramp cap", "pulse", "555", "square", "cap", "loop"];
/// The gas tube, with the plate resistor the keyboard sets, and its two capacitors.
const GAS_NAMES: [&str; 8] = ["grids", "plate", "supply", "cath.", "key", "switch", "big cap", "cap"];
const FLIP_PINS: [[f32; 2]; 5] = [[-70.0, 0.0], [70.0, -20.0], [70.0, 20.0], [0.0, -50.0], [0.0, 50.0]];
const FLIP_NAMES: [&str; 5] = ["clock", "half", "quarter", "V+", "gnd"];
const CHANCE_PINS: [[f32; 2]; 3] = [[70.0, 0.0], [0.0, 40.0], [-70.0, 0.0]];
/// The last pin of these two is not a real one: how much of the hiss there is. Most delay chips go without.
const BBD_PINS: [[f32; 2]; 7] = [[-70.0, 0.0], [70.0, -20.0], [70.0, 20.0], [0.0, 50.0], [-30.0, 50.0], [30.0, 50.0], [60.0, 50.0]];
const BBD_NAMES: [&str; 7] = ["in", "out 1", "out 2", "gnd", "clock", "shake", "calm"];
const TAPE_PINS: [[f32; 2]; 16] = [[-110.0, 0.0], [110.0, -30.0], [110.0, 0.0], [110.0, 30.0], [0.0, 60.0], [-80.0, 60.0], [-40.0, 60.0], [40.0, 60.0], [80.0, 60.0], [-110.0, 30.0], [-80.0, -60.0], [-50.0, -60.0], [-20.0, -60.0], [10.0, -60.0], [40.0, -60.0], [70.0, -60.0]];
const TAPE_NAMES: [&str; 16] = ["rec", "play 1", "play 2", "play 3", "gnd", "speed", "shake", "bias", "wear", "hiss", "tape", "at 1", "at 2", "at 3", "coat", "drops"];

/// The pages of a circuit; empty if it has no drawing.
pub fn drawings(kind: &str) -> &'static [Drawing] {
    static ALL: std::sync::OnceLock<Vec<(&str, Vec<Drawing>)>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| DRAWINGS.iter().map(|(k, s)| (*k, serde_json::from_str(s).expect("drawing file"))).collect());
    all.iter().find(|d| d.0 == kind).map_or_else(|| drawn(kind), |d| &d.1)
}
/// Can this kind be looked into? Quicker than asking for the drawing, which may have to be made first.
pub fn opens(kind: &str) -> bool {
    blocks::own::is_own(kind) || DRAWINGS.iter().any(|d| d.0 == kind)
}
/// The drawing of an imported circuit, made when it is first looked at. It stays for as long as the program runs: there are never many.
fn drawn(kind: &str) -> &'static [Drawing] {
    static MADE: Mutex<BTreeMap<String, &'static [Drawing]>> = Mutex::new(BTreeMap::new());
    if !blocks::own::is_own(kind) {
        return &[];
    }
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(d) = made.get(kind) {
        return d;
    }
    let Some(spec) = blocks::spec(kind) else { return &[] };
    let d: &'static [Drawing] = Box::leak(Box::new([autodraw::draw(&spec)]));
    made.insert(kind.into(), d);
    d
}

/// Where each node of the part comes out, before turning. Formula parts drawn as a box have none: wires end on the box.
pub fn pins(part: &Part, at: &Place) -> &'static [[f32; 2]] {
    if at.boxed {
        return &[];
    }
    match part.kind.as_str() {
        "npn" | "pnp" => &[[10.0, -20.0], [-20.0, 0.0], [10.0, 20.0]],
        "opamp" => &[[-30.0, -10.0], [-30.0, 10.0], [30.0, 0.0]],
        "norton" => &[[-30.0, 10.0], [-30.0, -10.0], [30.0, 0.0], [0.0, -20.0], [0.0, 20.0]],
        "ota" => &[[-30.0, -10.0], [-30.0, 10.0], [30.0, 0.0], [10.0, 20.0], [-10.0, -20.0], [-10.0, 20.0]],
        "inverter" => &[[-30.0, 0.0], [30.0, 0.0], [0.0, -20.0], [0.0, 20.0]],
        "triode" => &[[0.0, -30.0], [-30.0, 0.0], [0.0, 30.0]],
        "pentode" => &[[0.0, -30.0], [-30.0, 10.0], [30.0, 0.0], [0.0, 30.0]],
        "vco" => &VCO_PINS,
        "bbd" => &BBD_PINS[..part.nodes.len()],
        "sawcore" => &SAW_PINS[..part.nodes.len()],
        "flipflops" => &FLIP_PINS,
        "chance" => &CHANCE_PINS[..part.nodes.len()],
        "tape" => &TAPE_PINS[..part.nodes.len()],
        "pot" => &[[0.0, -20.0], [20.0, 0.0], [0.0, 20.0]],
        "volts" | "latch" => &[],
        _ => &[[0.0, -20.0], [0.0, 20.0]],
    }
}

impl Place {
    pub fn point(&self, p: [f32; 2]) -> Pos2 {
        let [x, y] = if self.turn { [p[1], -p[0]] } else { p };
        pos2(self.at[0] + if self.flip { -x } else { x }, self.at[1] + if self.up { -y } else { y })
    }
    /// Where a click means this part: the symbol and its label.
    fn grip(&self, part: &Part) -> Rect {
        let mut r = self.body(part).expand(2.0);
        match part.kind.as_str() {
            "volts" | "latch" => {}
            _ if self.boxed => {}
            "opamp" | "norton" | "ota" | "inverter" => r.min.y -= 13.0,
            "triode" | "pentode" => r.max.x += 24.0,
            "npn" | "pnp" if self.flip => r.min.x -= 28.0,
            "npn" | "pnp" => r.max.x += 28.0,
            "amps" => r.max.x += 130.0,
            "pot" if self.flip => r.max.x += 34.0,
            "pot" => r.min.x -= 34.0,
            _ if self.turn => r = r.expand2(vec2(0.0, 10.0)),
            _ => r.max.x += 26.0,
        }
        r
    }
    pub fn body(&self, part: &Part) -> Rect {
        let half = match part.kind.as_str() {
            "volts" | "latch" => BOX / 2.0,
            _ if self.boxed => BOX / 2.0,
            "opamp" | "norton" | "ota" | "inverter" => vec2(20.0, 20.0),
            "triode" | "pentode" => vec2(20.0, 20.0),
            "vco" | "sawcore" => vec2(60.0, 80.0),
            "bbd" | "flipflops" => vec2(60.0, 40.0),
            "chance" => vec2(60.0, 30.0),
            "tape" => vec2(100.0, 50.0),
            "amps" => vec2(14.0, 14.0),
            "npn" | "pnp" => vec2(16.0, 16.0),
            _ if self.turn => vec2(14.0, 11.0),
            _ => vec2(11.0, 14.0),
        };
        Rect::from_center_size(self.at.into(), 2.0 * half)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pick {
    Part(String),
    Node(String),
    Zone(usize, usize), // page, number
}

pub struct State {
    pub block: String,
    pub page: usize,
    pub hints: bool,
    knobs: Vec<f64>,
    pub pick: Pick,
    text: String, // value being typed, for the picked part
    typing: bool,
    built: Option<(String, BTreeMap<String, String>, Circuit)>,
    pub seen: Option<Readings>,
    pub current: Vec<f64>, // smoothed, per part of `built`
    pub asked: Option<Asked>,
}

/// "What matters?", being worked out or answered, for the parts and knobs of the moment it was asked.
pub struct Asked {
    bom: BTreeMap<String, String>,
    answer: Arc<Mutex<Option<Result<Matter, String>>>>,
    go_on: Arc<AtomicBool>,
}
impl Asked {
    fn new(spec: &BlockSpec, bom: &BTreeMap<String, String>, knobs: &[f64]) -> Asked {
        let me = Asked { bom: bom.clone(), answer: Default::default(), go_on: Arc::new(AtomicBool::new(true)) };
        let (spec, bom, knobs, answer, go_on) = (spec.clone(), bom.clone(), knobs.to_vec(), me.answer.clone(), me.go_on.clone());
        // two threads: the voices need the rest
        let work = move || { let m = matter(&spec, &bom, &knobs, 2, &|| go_on.load(Relaxed)); *answer.lock().unwrap() = Some(m); };
        if let Err(e) = std::thread::Builder::new().stack_size(8 << 20).spawn(work) {
            *me.answer.lock().unwrap() = Some(Err(e.to_string()));
        }
        me
    }
    pub fn answer(&self) -> Option<Result<Matter, String>> {
        self.answer.lock().unwrap().clone()
    }
}
impl Drop for Asked {
    fn drop(&mut self) {
        self.go_on.store(false, Relaxed);
    }
}
/// For the glow behind a part: 1 for the one that changes the sound most, 0 from 25 dB below it, and 0 for what can't be heard anyway.
fn weight(c: &Change, top: &Change) -> f32 {
    if c.all() < -60.0 { return 0.0 }
    ((c.all() - top.all()) as f32 / 25.0 + 1.0).clamp(0.0, 1.0).powi(2)
}
/// What a change of one part does, in words.
pub fn told(m: &Matter, n: usize, kind: &str) -> String {
    let c = &m.parts[n];
    let off = match kind { "res" | "pot" => RESISTOR, "cap" => CAPACITOR, _ => TRANSISTOR };
    let level = if c.level.abs() < 0.005 { "as loud".into() } else { format!("{:+.2} dB", c.level) };
    let rest = if c.colour < -90.0 { "nothing else changes".into() } else { format!("other changes {:.0} dB below the sound", -c.colour) };
    format!("Number {} of {}. {off} % more: {level}, {rest}", n + 1, m.parts.len())
}

impl State {
    pub fn new(block: String) -> State {
        State { block, page: 0, hints: true, knobs: vec![], pick: Pick::Node("out".into()), text: String::new(), typing: false, built: None, seen: None, current: vec![], asked: None }
    }
}

const WIRE: Color32 = Color32::from_rgb(120, 140, 160);
const INK: Color32 = Color32::from_rgb(205, 208, 214);
const DIM: Color32 = Color32::from_rgb(140, 145, 155);
const GLOW: Color32 = Color32::from_rgb(235, 120, 40);
const LIVE: Color32 = Color32::from_rgb(120, 205, 160);

/// False = go back to the patch.
pub fn show(ui: &mut Ui, d: &mut Doc, st: &mut State, p: &PatcherParams, shared: &Shared, setter: &ParamSetter) -> bool {
    let found = d.patch.blocks.iter().position(|b| b.id == st.block);
    let Some((at, inst)) = found.map(|i| (i, d.patch.blocks[i].clone())) else { return false };
    let Some(spec) = blocks::spec(&inst.kind) else { return false };
    let pages = drawings(&inst.kind);
    let Some(dr) = pages.get(st.page.min(pages.len().saturating_sub(1))) else { return false };
    if st.built.as_ref().is_none_or(|b| b.0 != inst.kind || b.1 != inst.bom) {
        // cannot fail: the same parts are playing
        let Ok(c) = Circuit::build(&spec, &inst.bom) else { return false };
        st.current = vec![0.0; c.currents(&vec![0.0; c.nodes().len()], &vec![0.5; spec.knobs.len()]).len()];
        st.built = Some((inst.kind.clone(), inst.bom.clone(), c));
        st.seen = None;
        if matches!(&st.pick, Pick::Node(n) if !spec.outputs.iter().any(|o| &o.id == n)) {
            st.pick = Pick::Node(spec.outputs[0].id.clone()); // an oscillator has no "out": show its first wave
        }
    }
    let mut stay = true;
    ui.horizontal(|ui| {
        stay = !ui.button("< Patch").clicked();
        ui.label(RichText::new(crate::doc::shown(&inst.id)).strong().color(ACCENT));
        if pages.len() > 1 {
            for (n, page) in pages.iter().enumerate() {
                ui.selectable_value(&mut st.page, n, &page.name);
            }
            ui.add_space(8.0);
            ui.checkbox(&mut st.hints, "Hints").tip("Hints", "Coloured areas in the drawing. Click one to read what it does and what is worth changing.");
        } else {
            ui.label(RichText::new(&spec.what).weak().size(11.0));
        }
        let answer = st.asked.as_ref().map(|a| a.answer());
        let about = "Puts every part a little off its value (resistors 5 %, capacitors 10 %, transistors 20 %) and listens to what changes, with the knobs as they are now. The brighter a part glows, the more it changes the sound. Click one for its numbers, and this button again to put the glow out.";
        if ui.selectable_label(st.asked.is_some(), "What matters?").tip("What matters?", about).clicked() {
            st.asked = if st.asked.is_some() { None } else { Some(Asked::new(&spec, &inst.bom, &st.knobs)) };
        }
        match answer {
            Some(None) => { ui.label(RichText::new("listening...").weak().size(11.0)); }
            Some(Some(Err(e))) => { ui.label(RichText::new(format!("No answer: {e}.")).weak().size(11.0)); }
            _ => {}
        }
        if !inst.bom.is_empty() && ui.button(format!("All original parts ({} changed)", inst.bom.len())).clicked() {
            d.patch.blocks[at].bom.clear();
            st.typing = false;
        }
    });
    listen(ui, d, st, p, shared, at, &spec);
    if st.asked.as_ref().is_some_and(|a| a.bom != d.patch.blocks[at].bom) {
        st.asked = None; // other parts, another answer
    }
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let (area, all) = ui.allocate_exact_size(Vec2::from(dr.size).max(ui.available_size() - vec2(2.0, 2.0)), Sense::click());
        let o = area.min.to_vec2();
        let under = all.hover_pos().and_then(|m| hit(dr, &spec, m - o).or_else(|| {
            let z = dr.zones.iter().position(|z| st.hints && z.areas.iter().any(|a| area_of(a).contains(m - o)))?;
            Some(Pick::Zone(st.page, z))
        }));
        match &under {
            Some(Pick::Part(id)) => if let Some(part) = spec.parts.iter().find(|p| &p.id == id) {
                all.clone().tip(&format!("{id}   {}", value_of(part, &inst.bom)), &format!("{}. Click to see its voltages and to change it.", part.role));
            },
            Some(Pick::Node(n)) => {
                all.clone().tip(&format!("wire {n}"), "Click to see the voltage on it, live.");
            }
            Some(Pick::Zone(page, z)) => {
                let z = &pages[*page].zones[*z];
                all.clone().tip(&z.name, &z.hint);
            }
            None => {}
        }
        if let (true, Some(new)) = (all.clicked(), &under) {
            st.pick = new.clone();
            st.typing = false;
        }
        draw(ui, dr, &spec, &inst.bom, st, under.as_ref(), o);
        for (knob, c) in &dr.knobs {
            let t = Target::Knob { block: inst.id.clone(), knob: knob.clone() };
            canvas::dial(ui, d, &t, Pos2::from(*c) + o, 14.0, Some(knob), p, setter);
        }
        let [x, y, w, h] = dr.inspector;
        let r = Rect::from_min_size(pos2(x, y) + o, vec2(w, h));
        ui.painter().rect(r.expand(6.0), 5.0, Color32::from_rgb(34, 36, 41), Stroke::new(1.0_f32, Color32::from_rgb(82, 86, 96)), egui::StrokeKind::Inside);
        let id = egui::UiBuilder::new().max_rect(r).id_salt(("inspector", format!("{:?}", st.pick)));
        ui.scope_builder(id, |ui| match st.pick.clone() {
            Pick::Part(id) => part_ui(ui, d, st, at, &spec, &id),
            Pick::Node(n) => node_ui(ui, st, &n),
            Pick::Zone(page, z) => zone_ui(ui, d, st, at, &spec, &pages[page].zones[z]),
        });
    });
    ui.ctx().request_repaint();
    stay
}

/// Tell the audio side what to watch and take in what it measured.
fn listen(ui: &Ui, d: &Doc, st: &mut State, p: &PatcherParams, shared: &Shared, at: usize, spec: &BlockSpec) {
    let Some((.., c)) = &st.built else { return };
    shared.probe.block.store(at + 1, Relaxed);
    if let Pick::Node(n) = &st.pick {
        shared.probe.node.store(c.nodes().iter().position(|o| o == n).unwrap_or(0), Relaxed);
    }
    st.knobs = spec.knobs.iter().map(|k| {
        let t = Target::Knob { block: st.block.clone(), knob: k.id.clone() };
        let on = d.macros.iter().position(|m| m.as_ref() == Some(&t));
        let shift = d.shift(crate::editor::copy_shown(ui, d), &t);
        let v = on.map_or_else(|| d.lookup(&t).map_or(k.default, |l| l.1), |m| k.from_unit(p.macros[m].pos.value() as f64));
        if shift == 0.0 { v } else { k.from_unit((k.to_unit(v) + shift).clamp(0.0, 1.0)) }
    }).collect();
    let Some(new) = shared.probe.read().filter(|r| st.seen.as_ref().is_none_or(|s| s.seq != r.seq)) else { return };
    let v: Vec<f64> = (0..c.nodes().len()).map(|i| new.nodes.get(i).map_or(0.0, |n| n[3] as f64)).collect();
    for (old, (_, i)) in st.current.iter_mut().zip(c.currents(&v, &st.knobs)) {
        *old += 0.1 * (i.filter(|i| i.is_finite()).unwrap_or(0.0) - *old);
    }
    st.seen = Some(new);
}

fn area_of(a: &[f32; 4]) -> Rect {
    Rect::from_min_size(pos2(a[0], a[1]), vec2(a[2], a[3]))
}

fn hit(dr: &Drawing, spec: &BlockSpec, m: Pos2) -> Option<Pick> {
    if let Some(p) = spec.parts.iter().find(|p| dr.parts.get(&p.id).is_some_and(|at| at.grip(p).contains(m))) {
        return Some(Pick::Part(p.id.clone()));
    }
    let far = |w: &Wire| w.path.windows(2).map(|s| {
        let r = Rect::from_two_pos(s[0].into(), s[1].into()); // wires run along the axes
        r.distance_to_pos(m)
    }).fold(f32::MAX, f32::min);
    let near = dr.wires.iter().map(|w| (far(w), &w.node)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < 7.0);
    let flag = dr.flags.iter().map(|f| (Pos2::from(f.at).distance(m), &f.node)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < 12.0);
    near.or(flag).map(|n| Pick::Node(n.1.clone()))
}

fn value_of<'a>(part: &'a Part, bom: &'a BTreeMap<String, String>) -> &'a str {
    bom.get(&part.id).unwrap_or(&part.value)
}

fn reading(st: &State, node: &str) -> Option<[f32; 4]> {
    let i = st.built.as_ref()?.2.nodes().iter().position(|n| n == node)?;
    st.seen.as_ref()?.nodes.get(i).copied()
}

/// "+9 V" for a node of an imported circuit that a plain number supplies.
fn supply_of(spec: &BlockSpec, node: &str) -> Option<String> {
    if !blocks::own::is_own(&spec.kind) { return None }
    let v = &spec.parts.iter().find(|p| p.kind == "volts" && p.nodes.first().is_some_and(|n| n == node))?.value;
    let v: f64 = v.strip_prefix("0-").map_or_else(|| v.parse().ok(), |v| v.parse::<f64>().ok().map(|v| -v))?;
    (v != 0.0).then(|| format!("{v:+} V"))
}

fn draw(ui: &Ui, dr: &Drawing, spec: &BlockSpec, bom: &BTreeMap<String, String>, st: &State, under: Option<&Pick>, o: Vec2) {
    let paint = ui.painter();
    let ink = |pick: &Pick, base: Color32| if *pick == st.pick { ACCENT } else if Some(pick) == under { Color32::WHITE } else { base };
    let small = FontId::proportional(9.5);
    for (n, z) in dr.zones.iter().enumerate().filter(|_| st.hints) {
        let me = Pick::Zone(st.page, n);
        let [r, g, b] = z.color;
        let glow = if me == st.pick { 0.26 } else if Some(&me) == under { 0.19 } else { 0.12 };
        for a in &z.areas {
            paint.rect_filled(area_of(a).translate(o), 0.0, Color32::from_rgb(r, g, b).gamma_multiply(glow));
        }
        paint.text(Pos2::from(z.title) + o, Align2::LEFT_TOP, &z.name, FontId::proportional(12.0), Color32::from_rgb(r, g, b));
    }
    let mut ends: BTreeMap<(String, i32, i32), usize> = BTreeMap::new();
    for w in &dr.wires {
        let c = ink(&Pick::Node(w.node.clone()), WIRE);
        paint.add(egui::Shape::line(w.path.iter().map(|p| Pos2::from(*p) + o).collect(), Stroke::new(if c == WIRE { 1.5_f32 } else { 2.5 }, c)));
        for (n, p) in w.path.iter().enumerate() {
            *ends.entry((w.node.clone(), p[0] as i32, p[1] as i32)).or_default() += if n == 0 || n + 1 == w.path.len() { 1 } else { 2 };
        }
    }
    // a dot wherever a wire starts on the middle of another, or three meet
    for ((node, x, y), n) in &ends {
        let p = pos2(*x as f32, *y as f32);
        let crossed = dr.wires.iter().filter(|w| &w.node == node).flat_map(|w| w.path.windows(2)).any(|s| {
            let (a, b) = (Pos2::from(s[0]), Pos2::from(s[1]));
            p != a && p != b && Rect::from_two_pos(a, b).expand(0.1).contains(p)
        });
        if *n > 2 || crossed {
            paint.circle_filled(p + o, 3.0, ink(&Pick::Node(node.clone()), WIRE));
        }
    }
    let beside = |side: &str| match side {
        "left" => (vec2(-6.0, 0.0), Align2::RIGHT_CENTER),
        "right" => (vec2(6.0, 0.0), Align2::LEFT_CENTER),
        "up" => (vec2(0.0, -5.0), Align2::CENTER_BOTTOM),
        _ => (vec2(0.0, 5.0), Align2::CENTER_TOP),
    };
    for f in &dr.flags {
        let (p, c) = (Pos2::from(f.at) + o, ink(&Pick::Node(f.node.clone()), WIRE));
        if f.node == "0" {
            for (n, w) in [9.0, 6.0, 3.0].into_iter().enumerate() {
                paint.line_segment([p + vec2(-w, 3.0 * n as f32), p + vec2(w, 3.0 * n as f32)], Stroke::new(1.5_f32, c));
            }
            continue;
        }
        let supply = match f.node.as_str() {
            "vp" => Some("+12 V"),
            "vn" => Some("-12 V"),
            "vp15" => Some("+15 V"),
            "vp13" => Some("+13 V"),
            "vn15" => Some("-15 V"),
            _ => None,
        };
        let supply = supply.map(String::from).or_else(|| supply_of(spec, &f.node));
        if supply.is_some() {
            paint.line_segment([p - vec2(8.0, 0.0), p + vec2(8.0, 0.0)], Stroke::new(2.0_f32, c));
        }
        let (by, align) = beside(&f.side);
        paint.text(p + by, align, supply.as_deref().unwrap_or(&f.node), FontId::proportional(11.0), if c == WIRE { INK } else { c });
    }
    for f in &dr.readings {
        let Some([lo, hi, mean, _]) = reading(st, &f.node) else { continue };
        let (by, align) = beside(&f.side);
        paint.text(Pos2::from(f.at) + o + by, align, format!("{mean:.2} V  ~{}", eng((hi - lo) as f64, "V")), small.clone(), LIVE);
    }
    if let Some(Some(Ok(m))) = st.asked.as_ref().map(|a| a.answer()) {
        for (part, how) in m.parts.iter().filter_map(|c| Some((spec.parts.iter().find(|p| p.id == c.part)?, weight(c, &m.parts[0])))).filter(|p| p.1 > 0.0) {
            if let Some(at) = dr.parts.get(&part.id) {
                paint.rect_filled(at.body(part).expand(7.0).translate(o), 6.0, GLOW.gamma_multiply(0.08 + 0.62 * how));
            }
        }
    }
    for part in &spec.parts {
        let Some(at) = dr.parts.get(&part.id) else { continue };
        let c = ink(&Pick::Part(part.id.clone()), INK);
        symbol(paint, part, at, o, c);
        let (value, changed) = (value_of(part, bom), bom.contains_key(&part.id));
        let value = if part.kind == "switch" && value.len() > 12 { "" } else { value }; // a long formula: seen when it is clicked
        let shown = if changed { ACCENT } else { DIM };
        let mid = Pos2::from(at.at) + o;
        let out = if at.flip { (-1.0, Align2::RIGHT_CENTER) } else { (1.0, Align2::LEFT_CENTER) };
        let text = |by: Vec2, align, s: &str, c| paint.text(mid + by, align, s, small.clone(), c);
        match part.kind.as_str() {
            _ if matches!(part.kind.as_str(), "volts" | "latch") || at.boxed => {
                text(vec2(0.0, -8.0), Align2::CENTER_CENTER, &part.role, c);
                text(vec2(0.0, 8.0), Align2::CENTER_CENTER, if value.len() < 24 { value } else { &part.id }, shown);
            }
            "amps" => {
                text(vec2(20.0, -7.0), Align2::LEFT_CENTER, &format!("{}  {}", part.id, part.role), c);
                text(vec2(20.0, 7.0), Align2::LEFT_CENTER, value, shown);
            }
            "npn" | "pnp" => {
                text(vec2(16.0 * out.0, if changed { -6.0 } else { 0.0 }), out.1, &part.id, c);
                if changed {
                    text(vec2(16.0 * out.0, 6.0), out.1, value, shown);
                }
            }
            "vco" => {
                text(vec2(0.0, -9.0), Align2::CENTER_CENTER, &part.id, c);
                text(vec2(0.0, 5.0), Align2::CENTER_CENTER, value, shown);
                for (i, ([x, y], name)) in VCO_PINS.iter().zip(VCO_NAMES).enumerate() {
                    let side = |s: &str| if *x < 0.0 { format!("{} {s}", i + 1) } else { format!("{s} {}", i + 1) };
                    if y.abs() > 80.0 {
                        text(vec2(*x, y.signum() * 73.0), Align2::CENTER_CENTER, name, c.gamma_multiply(0.6));
                    } else {
                        text(vec2(x.signum() * 57.0, *y), if *x < 0.0 { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }, &side(name), c.gamma_multiply(0.6));
                    }
                }
            }
            "sawcore" => {
                text(vec2(0.0, -70.0), Align2::CENTER_CENTER, &part.id, c);
                text(vec2(0.0, -56.0), Align2::CENTER_CENTER, value, shown);
                for ([x, y], name) in SAW_PINS.iter().zip(if part.value.starts_with("ARP") { &ARP_NAMES[..] } else if part.nodes.len() == 12 { &JP4_NAMES[..] } else if part.nodes.len() == 8 { &GAS_NAMES[..] } else { &SAW_NAMES[..] }) {
                    let (p, a) = if *y > 80.0 { (vec2(*x, 73.0), Align2::CENTER_CENTER) } else if *x < 0.0 { (vec2(-57.0, *y), Align2::LEFT_CENTER) } else { (vec2(57.0, *y), Align2::RIGHT_CENTER) };
                    text(p, a, name, c.gamma_multiply(0.6));
                }
            }
            "chance" => {
                text(vec2(0.0, -8.0), Align2::CENTER_CENTER, &part.id, c);
                text(vec2(0.0, 8.0), Align2::CENTER_CENTER, value, shown);
            }
            "flipflops" => {
                text(vec2(0.0, -8.0), Align2::CENTER_CENTER, &part.id, c);
                text(vec2(0.0, 6.0), Align2::CENTER_CENTER, value, shown);
                for ([x, y], name) in FLIP_PINS.iter().zip(FLIP_NAMES) {
                    let (p, a) = if y.abs() > 40.0 { (vec2(*x, y.signum() * 32.0), Align2::CENTER_CENTER) } else if *x < 0.0 { (vec2(-56.0, *y), Align2::LEFT_CENTER) } else { (vec2(56.0, *y), Align2::RIGHT_CENTER) };
                    text(p, a, name, c.gamma_multiply(0.6));
                }
            }
            "bbd" => {
                text(vec2(-4.0, -29.0), Align2::RIGHT_CENTER, &part.id, c);
                text(vec2(4.0, -29.0), Align2::LEFT_CENTER, value, shown);
                for ([x, y], name) in BBD_PINS.iter().zip(BBD_NAMES).take(part.nodes.len()) {
                    let (p, a) = if y.abs() > 40.0 { (vec2(*x, 32.0), Align2::CENTER_CENTER) } else if *x < 0.0 { (vec2(-56.0, *y), Align2::LEFT_CENTER) } else { (vec2(56.0, 0.6 * *y - 2.0), Align2::RIGHT_CENTER) };
                    text(p, a, name, c.gamma_multiply(0.6));
                }
            }
            "tape" => {
                let y = if part.nodes.len() > 10 { 31.0 } else { -39.0 }; // more pins take the top
                text(vec2(-4.0, y), Align2::RIGHT_CENTER, &part.id, c);
                text(vec2(4.0, y), Align2::LEFT_CENTER, value, shown);
                for ([x, y], name) in TAPE_PINS.iter().zip(TAPE_NAMES).take(part.nodes.len()) {
                    let (p, a) = if y.abs() > 50.0 { (vec2(*x, 42.0 * y.signum()), Align2::CENTER_CENTER) } else if *x < 0.0 { (vec2(-96.0, *y), Align2::LEFT_CENTER) } else { (vec2(96.0, 0.8 * *y), Align2::RIGHT_CENTER) };
                    text(p, a, name, c.gamma_multiply(0.6));
                }
            }
            "ota" => {
                text(vec2(3.0, -27.0), Align2::LEFT_CENTER, &part.id, c);
                text(vec2(9.0 + 6.0 * part.id.len().max(2) as f32, -27.0), Align2::LEFT_CENTER, value, shown);
            }
            "inverter" => {
                text(vec2(14.0, -13.0), Align2::LEFT_CENTER, &part.id, c);
                text(vec2(6.0, 27.0), Align2::LEFT_CENTER, value, shown);
            }
            "triode" | "pentode" => {
                text(vec2(18.0, -23.0), Align2::LEFT_CENTER, &part.id, c);
                text(vec2(18.0, 22.0), Align2::LEFT_CENTER, value, shown);
            }
            "opamp" | "norton" => {
                text(vec2(-2.0, -27.0), Align2::RIGHT_CENTER, &part.id, c);
                text(vec2(2.0, -27.0), Align2::LEFT_CENTER, value, shown);
            }
            "pot" => {
                let left = if at.flip { (vec2(10.0, 0.0), Align2::LEFT_CENTER) } else { (vec2(-10.0, 0.0), Align2::RIGHT_CENTER) };
                text(left.0 + vec2(0.0, -6.0), left.1, &part.id, c);
                text(left.0 + vec2(0.0, 6.0), left.1, value, shown);
            }
            _ if at.turn => {
                text(vec2(0.0, -17.0), Align2::CENTER_CENTER, &part.id, c);
                text(vec2(0.0, 17.0), Align2::CENTER_CENTER, value, shown);
            }
            _ => {
                text(vec2(12.0, -6.0), Align2::LEFT_CENTER, &part.id, c);
                text(vec2(12.0, 6.0), Align2::LEFT_CENTER, value, shown);
            }
        }
    }
}

fn symbol(paint: &egui::Painter, part: &Part, at: &Place, o: Vec2, c: Color32) {
    let line = |pts: &[[f32; 2]]| {
        paint.add(egui::Shape::line(pts.iter().map(|p| at.point(*p) + o).collect(), Stroke::new(1.5_f32, c)));
    };
    let arrow = |tip: [f32; 2], dir: [f32; 2]| {
        let [a, b] = [[dir[0] - dir[1], dir[1] + dir[0]], [dir[0] + dir[1], dir[1] - dir[0]]].map(|d| [tip[0] - 5.0 * d[0], tip[1] - 5.0 * d[1]]);
        paint.add(egui::Shape::convex_polygon([tip, a, b].iter().map(|p| at.point(*p) + o).collect(), c, Stroke::NONE));
    };
    let mid = Pos2::from(at.at) + o;
    match part.kind.as_str() {
        _ if at.boxed => {
            paint.rect(Rect::from_center_size(mid, BOX), 4.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.0_f32, c), egui::StrokeKind::Inside);
        }
        "switch" => {
            line(&[[0.0, -20.0], [0.0, -9.0]]);
            line(&[[0.0, 20.0], [0.0, 9.0], [9.0, -8.0]]);
            for y in [-9.0, 9.0] {
                paint.circle_filled(at.point([0.0, y]) + o, 2.0, c);
            }
        }
        "res" | "pot" => {
            if part.kind == "pot" {
                line(&[[20.0, 0.0], [12.0, 0.0]]);
                arrow([6.0, 0.0], [-1.0, 0.0]);
            }
            let z = (0..8).map(|n| [if n == 0 || n == 7 { 0.0 } else if n % 2 == 1 { 5.0 } else { -5.0 }, -12.0 + 24.0 * n as f32 / 7.0]);
            line(&[[0.0, -20.0]].into_iter().chain(z).chain([[0.0, 20.0]]).collect::<Vec<_>>());
        }
        "cap" => {
            for s in [-1.0, 1.0] {
                line(&[[0.0, 20.0 * s], [0.0, 3.0 * s]]);
                line(&[[-9.0, 3.0 * s], [9.0, 3.0 * s]]);
            }
        }
        "diode" => {
            line(&[[0.0, -20.0], [0.0, -6.0]]);
            line(&[[-8.0, 6.0], [8.0, 6.0]]);
            line(&[[0.0, 6.0], [0.0, 20.0]]);
            line(&[[-8.0, -6.0], [8.0, -6.0], [0.0, 6.0], [-8.0, -6.0]]);
        }
        "npn" | "pnp" => {
            paint.circle_stroke(mid + vec2(if at.flip { -1.0 } else { 1.0 }, 0.0), 15.0, Stroke::new(1.0_f32, c.gamma_multiply(0.5)));
            line(&[[-20.0, 0.0], [-5.0, 0.0]]);
            line(&[[-5.0, -10.0], [-5.0, 10.0]]);
            line(&[[-5.0, -4.0], [10.0, -13.0], [10.0, -20.0]]);
            line(&[[-5.0, 4.0], [10.0, 13.0], [10.0, 20.0]]);
            let d = [0.857, 0.515];
            if part.kind == "npn" { arrow([9.0, 12.5], d) } else { arrow([-3.0, 5.0], [-d[0], -d[1]]) }
        }
        "opamp" => {
            line(&[[-20.0, -20.0], [-20.0, 20.0], [20.0, 0.0], [-20.0, -20.0]]);
            line(&[[-30.0, -10.0], [-20.0, -10.0]]);
            line(&[[-30.0, 10.0], [-20.0, 10.0]]);
            line(&[[20.0, 0.0], [30.0, 0.0]]);
            line(&[[-17.0, -10.0], [-11.0, -10.0]]);
            line(&[[-14.0, -13.0], [-14.0, -7.0]]);
            line(&[[-17.0, 10.0], [-11.0, 10.0]]);
        }
        "vco" => {
            paint.rect(Rect::from_center_size(mid, vec2(120.0, 160.0)), 3.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.5_f32, c), egui::StrokeKind::Inside);
            for [x, y] in VCO_PINS {
                line(&[[x, y], if y.abs() > 80.0 { [x, y.signum() * 80.0] } else { [x.signum() * 60.0, y] }]);
            }
        }
        "inverter" => {
            line(&[[-20.0, -20.0], [-20.0, 20.0], [14.0, 0.0], [-20.0, -20.0]]);
            paint.circle_stroke(at.point([17.0, 0.0]) + o, 3.0, Stroke::new(1.5_f32, c));
            line(&[[-30.0, 0.0], [-20.0, 0.0]]);
            line(&[[20.0, 0.0], [30.0, 0.0]]);
            line(&[[0.0, -20.0], [0.0, -8.0]]);
            line(&[[0.0, 20.0], [0.0, 8.0]]);
        }
        "triode" | "pentode" => {
            paint.circle_stroke(mid, 20.0, Stroke::new(1.0_f32, c.gamma_multiply(0.6)));
            line(&[[0.0, -30.0], [0.0, -12.0]]);
            line(&[[-10.0, -12.0], [10.0, -12.0]]);
            // the grids, from the cathode up; a pentode's third one belongs to its cathode
            let grids: &[f32] = if part.kind == "triode" { &[0.0] } else { &[6.0, 0.0, -6.0] };
            for y in grids {
                (0..4).for_each(|i| line(&[[-11.0 + 6.0 * i as f32, *y], [-7.0 + 6.0 * i as f32, *y]]));
            }
            if part.kind == "triode" {
                line(&[[-30.0, 0.0], [-14.0, 0.0]]);
            } else {
                line(&[[-30.0, 10.0], [-18.0, 10.0], [-14.0, 6.0]]);
                line(&[[14.0, 0.0], [30.0, 0.0]]);
            }
            line(&[[-9.0, 15.0], [-7.0, 12.0], [7.0, 12.0], [9.0, 15.0]]);
            line(&[[0.0, 12.0], [0.0, 30.0]]);
        }
        "sawcore" => {
            paint.rect(Rect::from_center_size(mid, vec2(120.0, 160.0)), 3.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.5_f32, c), egui::StrokeKind::Inside);
            for [x, y] in SAW_PINS.into_iter().take(part.nodes.len()) {
                line(&[[x, y], if y > 80.0 { [x, 80.0] } else { [x.signum() * 60.0, y] }]);
            }
            line(&[[-12.0, 44.0], [2.0, 26.0], [2.0, 44.0], [16.0, 26.0], [16.0, 44.0]]);
        }
        "chance" => {
            paint.rect(Rect::from_center_size(mid, vec2(120.0, 60.0)), 3.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.5_f32, c), egui::StrokeKind::Inside);
            for [x, y] in &CHANCE_PINS[..part.nodes.len()] {
                line(&[[*x, *y], if *y > 0.0 { [*x, 30.0] } else { [x.signum() * 60.0, *y] }]);
            }
        }
        "flipflops" => {
            paint.rect(Rect::from_center_size(mid, vec2(120.0, 80.0)), 3.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.5_f32, c), egui::StrokeKind::Inside);
            for [x, y] in FLIP_PINS {
                line(&[[x, y], if y.abs() > 40.0 { [x, y.signum() * 40.0] } else { [x.signum() * 60.0, y] }]);
            }
        }
        "bbd" => {
            paint.rect(Rect::from_center_size(mid, vec2(120.0, 80.0)), 3.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.5_f32, c), egui::StrokeKind::Inside);
            for [x, y] in BBD_PINS.into_iter().take(part.nodes.len()) {
                line(&[[x, y], if y.abs() > 40.0 { [x, 40.0] } else { [x.signum() * 60.0, y] }]);
            }
            // buckets in a row, each a little emptier
            for i in 0..5 {
                let (x, level) = (-36.0 + 13.0 * i as f32, -6.0 + 2.5 * i as f32);
                line(&[[x, -9.0], [x + 2.0, 9.0], [x + 7.0, 9.0], [x + 9.0, -9.0]]);
                line(&[[x + 1.0, level], [x + 8.0, level]]);
            }
        }
        "tape" => {
            paint.rect(Rect::from_center_size(mid, vec2(200.0, 100.0)), 3.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.5_f32, c), egui::StrokeKind::Inside);
            for &[x, y] in &TAPE_PINS[..part.nodes.len()] {
                line(&[[x, y], if y.abs() > 50.0 { [x, 50.0 * y.signum()] } else { [x.signum() * 100.0, y] }]);
            }
            // the tape over four heads, the first one stands alone
            line(&[[-70.0, -14.0], [50.0, -14.0]]);
            for x in [-56.0, -20.0, 8.0, 38.0] {
                line(&[[x - 7.0, 6.0], [x - 7.0, -6.0], [x, -13.0], [x + 7.0, -6.0], [x + 7.0, 6.0]]);
            }
            arrow([-66.0, 20.0], [1.0, 0.0]);
        }
        "ota" => {
            line(&[[-20.0, -20.0], [-20.0, 20.0], [20.0, 0.0], [-20.0, -20.0]]);
            line(&[[-30.0, -10.0], [-20.0, -10.0]]);
            line(&[[-30.0, 10.0], [-20.0, 10.0]]);
            line(&[[20.0, 0.0], [30.0, 0.0]]);
            line(&[[-10.0, -20.0], [-10.0, -15.0]]);
            line(&[[-10.0, 20.0], [-10.0, 15.0]]);
            line(&[[10.0, 20.0], [10.0, 5.0]]);
            // the usual mark: two rings at the tip, for an output that is a current
            paint.circle_stroke(at.point([3.0, 0.0]) + o, 4.0, Stroke::new(1.0_f32, c));
            paint.circle_stroke(at.point([8.0, 0.0]) + o, 4.0, Stroke::new(1.0_f32, c));
            line(&[[-17.0, -10.0], [-11.0, -10.0]]);
            line(&[[-14.0, -13.0], [-14.0, -7.0]]);
            line(&[[-17.0, 10.0], [-11.0, 10.0]]);
        }
        "norton" => {
            line(&[[-20.0, -20.0], [-20.0, 20.0], [20.0, 0.0], [-20.0, -20.0]]);
            line(&[[-30.0, -10.0], [-20.0, -10.0]]);
            line(&[[-30.0, 10.0], [-20.0, 10.0]]);
            line(&[[20.0, 0.0], [30.0, 0.0]]);
            line(&[[0.0, -20.0], [0.0, -10.0]]);
            line(&[[0.0, 10.0], [0.0, 20.0]]);
            // the mark of an amplifier for currents: a current source between the inputs
            paint.circle_stroke(at.point([-20.0, 0.0]) + o, 5.0, Stroke::new(1.0_f32, c));
            arrow([-20.0, 4.0], [0.0, 1.0]);
            line(&[[-17.0, -10.0], [-11.0, -10.0]]);
            line(&[[-17.0, 10.0], [-11.0, 10.0]]);
            line(&[[-14.0, 7.0], [-14.0, 13.0]]);
        }
        "amps" => {
            paint.circle_stroke(mid, 14.0, Stroke::new(1.5_f32, c));
            line(&[[0.0, -20.0], [0.0, -14.0]]);
            line(&[[0.0, -8.0], [0.0, 4.0]]);
            line(&[[0.0, 14.0], [0.0, 20.0]]);
            arrow([0.0, 9.0], [0.0, 1.0]);
        }
        _ => {
            let r = Rect::from_center_size(mid, BOX);
            paint.rect(r, 4.0, Color32::from_rgb(40, 42, 50), Stroke::new(1.0_f32, c), egui::StrokeKind::Inside);
        }
    }
}

/// 0.0000123 A -> "12.3 uA"
fn eng(v: f64, unit: &str) -> String {
    let (k, p) = [(1.0, ""), (1e3, "m"), (1e6, "u"), (1e9, "n")].into_iter().find(|(k, _)| v.abs() * k >= 0.9995).unwrap_or((1e12, "p"));
    if v.abs() < 1e-13 { return format!("0 {unit}"); }
    let x = v * k;
    let digits = if x.abs() < 10.0 { 2 } else if x.abs() < 100.0 { 1 } else { 0 };
    format!("{x:.digits$} {p}{unit}")
}

/// "33n" times 2 -> "66n"
fn times(text: &str, k: f64) -> Option<String> {
    let v = circuit_engine::circuit::expr::ohms(text)? * k; // no capacitor is written with a capital M
    let (m, u) = [(1e6, "meg"), (1e3, "k"), (1.0, ""), (1e-3, "m"), (1e-6, "u"), (1e-9, "n"), (1e-12, "p")].into_iter().find(|(m, _)| v >= 0.9999 * m)?;
    let s = format!("{:.4}", v / m);
    Some(format!("{}{u}", s.trim_end_matches('0').trim_end_matches('.')))
}

fn part_ui(ui: &mut Ui, d: &mut Doc, st: &mut State, at: usize, spec: &BlockSpec, id: &str) {
    let Some(part) = spec.parts.iter().find(|p| p.id == id) else { return };
    let bom = &mut d.patch.blocks[at].bom;
    let now = value_of(part, bom).to_string();
    if !st.typing {
        st.text = now.clone();
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(id).strong().color(ACCENT));
        let kind = match part.kind.as_str() {
            "res" => "resistor",
            "cap" => "capacitor",
            "npn" => "NPN transistor",
            "pnp" => "PNP transistor",
            "opamp" => "op-amp",
            "norton" => "op-amp for currents",
            "ota" => "amplifier set by a current (OTA)",
            "inverter" => "CMOS inverter, used as an amplifier",
            "triode" => "tube with one grid (triode)",
            "pentode" => "tube with three grids (pentode)",
            "vco" => "oscillator chip",
            "bbd" => "delay chip (bucket brigade)",
            "sawcore" if part.nodes.len() == 12 => "pulse core, counter and ramp, followed as a whole",
            "sawcore" if part.nodes.len() == 8 => "gas tube (thyratron) with its plate resistor, followed as a whole",
            "sawcore" => "sawtooth core, followed as a whole",
            "chance" => "source of chance",
            "flipflops" => "divider chip: halves the pitch, twice",
            "tape" => "magnetic tape with its heads",
            "pot" => "potentiometer",
            "volts" => "ideal voltage",
            "latch" => "memory, 0 or 1: goes to 1 while the first formula is above 0, to 0 while the second is",
            "amps" => "ideal current",
            k => k,
        };
        ui.label(format!("{kind}: {}", part.role));
    });
    let mut new = None;
    ui.horizontal(|ui| {
        let names = models::names(&part.kind);
        if !names.is_empty() {
            egui::ComboBox::from_id_salt("model").selected_text(&now).show_ui(ui, |ui| {
                for n in names {
                    if ui.selectable_label(now == *n, *n).clicked() {
                        new = Some(n.to_string());
                    }
                }
            });
        } else {
            let number = matches!(part.kind.as_str(), "res" | "cap" | "pot");
            let r = ui.add(egui::TextEdit::singleline(&mut st.text).desired_width(if number { 90.0 } else { 330.0 }));
            if r.changed() {
                st.typing = true;
            }
            if st.typing && r.lost_focus() {
                new = Some(st.text.trim().to_string());
                st.typing = false;
            }
            if number {
                for (label, k) in [("/2", 0.5), ("x2", 2.0)] {
                    if ui.button(label).clicked() {
                        new = times(&now, k);
                    }
                }
            }
        }
        if bom.contains_key(id) && ui.button("Original").tip("Original", &format!("Puts the original value back: {}.", part.value)).clicked() {
            new = Some(part.value.clone());
        }
    });
    if let Some(new) = new {
        if new == part.value {
            bom.remove(id);
        } else {
            bom.insert(id.to_string(), new);
        }
    }
    if let Some((.., c)) = &st.built {
        let i = c.part_refs().iter().position(|r| r == id);
        match i.filter(|_| st.seen.is_some() && !matches!(part.kind.as_str(), "cap" | "volts" | "latch")) {
            Some(i) => ui.label(RichText::new(format!("{} on average", eng(st.current[i], "A"))).color(LIVE)),
            None => ui.label(RichText::new("no current reading for this kind of part").weak().size(10.0)),
        };
    }
    if let Some(Some(Ok(m))) = st.asked.as_ref().map(|a| a.answer()) {
        if let Some(n) = m.parts.iter().position(|c| c.part == id) {
            ui.label(RichText::new(told(&m, n, &part.kind)).color(GLOW).size(11.0));
        }
    }
    let pins: Vec<String> = part.nodes.iter().map(|n| match reading(st, n) {
        Some(v) => format!("{n} {:.3} V", v[2]),
        None => n.clone(),
    }).collect();
    ui.label(RichText::new(pins.join("   ")).color(LIVE).size(11.0));
    let status = match part.status.as_str() {
        "GENERIC" => "Stand-in: a common model, not measured from the original part. ",
        "IDEAL" => "Idealised: a formula instead of the real parts. ",
        "INFERRED" => "Not the printed value: see above. ",
        "TRIMMED" => "Set by adjustment. ",
        "OPEN" => "Not settled yet. ",
        _ => "",
    };
    ui.label(RichText::new(format!("{status}{}", part.source)).weak().size(10.0));
}

fn zone_ui(ui: &mut Ui, d: &mut Doc, st: &State, at: usize, spec: &BlockSpec, z: &Zone) {
    let bom = &mut d.patch.blocks[at].bom;
    ui.spacing_mut().item_spacing.y = 3.0;
    let [r, g, b] = z.color;
    ui.horizontal(|ui| {
        ui.label(RichText::new(&z.name).strong().color(Color32::from_rgb(r, g, b)));
        let times: Vec<String> = z.times.iter().filter_map(|t| Some(format!("{} {}", t.label, eng(t.work_out(spec, bom, &st.knobs)?, "s")))).collect();
        ui.label(RichText::new(times.join("    ")).color(LIVE).size(11.0));
    });
    ui.label(RichText::new(&z.hint).size(11.0).color(INK));
    for t in &z.tries {
        let new: Vec<(&String, String)> = t.parts.iter().filter_map(|id| Some((id, times(&spec.parts.iter().find(|p| &p.id == id)?.value, t.times)?))).collect();
        let on = new.iter().all(|(id, v)| bom.get(*id) == Some(v));
        let by = if t.times < 1.0 { format!("/{}", (10.0 / t.times).round() / 10.0) } else { format!("x{}", t.times) };
        let r = ui.selectable_label(on, RichText::new(format!("{} {by}:  {}", t.parts.join(", "), t.says)).size(11.0));
        if r.tip("Worth trying", if on { "Click to put the original parts back." } else { "Click to try it. Another click puts the original parts back." }).clicked() {
            for (id, v) in new {
                if on { bom.remove(id); } else { bom.insert(id.clone(), v); }
            }
        }
    }
}

fn node_ui(ui: &mut Ui, st: &State, node: &str) {
    let r = reading(st, node);
    ui.horizontal(|ui| {
        ui.label(RichText::new(node).strong().color(ACCENT));
        match r {
            Some([lo, hi, mean, _]) => ui.label(RichText::new(format!("mean {mean:.3} V,  {lo:.3} to {hi:.3} V")).color(LIVE)),
            None => ui.label(RichText::new("no reading: is the plugin playing?").weak()),
        };
    });
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
    let paint = ui.painter();
    paint.rect_filled(rect, 3.0, Color32::from_gray(18));
    let Some(s) = st.seen.as_ref() else { return };
    let (lo, hi) = s.scope.iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
    let (mid, half) = ((lo + hi) / 2.0, ((hi - lo) / 2.0).max(1e-4) * 1.15);
    let points = s.scope.iter().enumerate().map(|(i, v)| pos2(rect.left() + rect.width() * i as f32 / (s.scope.len() - 1) as f32, rect.center().y - (v - mid) / half * rect.height() / 2.0));
    paint.add(egui::Shape::line(points.collect(), Stroke::new(1.5_f32, LIVE)));
    paint.text(rect.left_top() + vec2(4.0, 3.0), Align2::LEFT_TOP, format!("{:.3} V", mid + half), FontId::proportional(9.0), DIM);
    paint.text(rect.left_bottom() + vec2(4.0, -3.0), Align2::LEFT_BOTTOM, format!("{:.3} V", mid - half), FontId::proportional(9.0), DIM);
}
