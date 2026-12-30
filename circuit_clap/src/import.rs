// Owner: SENDAI (created 2026-12-29). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! Import a circuit: choose a netlist, say which nets are jacks, read what was understood, play it. The reading itself is `circuit_engine::netlist`.
//! The files are shown by the window itself: a file dialog of the system can lock up a host, and looks different in every one.
use super::{ACCENT, WARN};
use crate::{doc::{self, Doc}, help::Tip, player::Rig};
use circuit_engine::{blocks, netlist::{self, stand_ins::{likes, Stand, Unknown}, Ask, Drawn, Import, Signal}};
use egui::{RichText, Ui};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

/// What a net is for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Job { Nothing, In(Signal), Out, Supply(f64) }

struct Net { name: String, shown: String, pins: String, count: usize, connector: bool }

impl Net {
    /// Nobody named it, and it goes to no socket either.
    fn unnamed(&self) -> bool {
        netlist::is_unnamed(&self.shown)
    }
}

struct Open {
    file: PathBuf,
    parts: Vec<Drawn>,
    nets: Vec<Net>,
    jobs: BTreeMap<String, Job>,
    called: BTreeMap<String, String>,
    joins: Vec<(String, String)>,
    name: String,
    /// Chip files that can't be used, and why.
    bad_chips: Vec<(String, String)>,
    unknown: Vec<Unknown>,
    stands: BTreeMap<String, Stand>,
    /// The outcome for these choices.
    seen: Option<(Ask, Result<Import, String>)>,
}

#[derive(Default)]
pub struct State {
    dir: PathBuf,
    typed: String,
    listed: Option<(PathBuf, Result<Vec<(bool, PathBuf)>, String>)>,
    open: Option<Open>,
    join: (String, String),
    unnamed: bool,
    error: String,
}

/// No netlist is that big; a wrong file could be.
const LARGEST: u64 = 30 << 20;

fn label(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Folders first, then what could be a netlist.
fn list(dir: &Path) -> Result<Vec<(bool, PathBuf)>, String> {
    let mut all: Vec<(bool, PathBuf)> = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().map(|e| e.path())
        .filter(|p| !label(p).starts_with('.'))
        .filter_map(|p| if p.is_dir() { Some((false, p)) } else { p.extension().is_some_and(|e| ["net", "cir", "sp", "spice", "ckt"].iter().any(|x| e.eq_ignore_ascii_case(x))).then_some((true, p)) })
        .collect();
    all.sort_by_key(|(file, p)| (*file, label(p).to_lowercase()));
    Ok(all)
}

impl Open {
    fn read(file: &Path) -> Result<Open, String> {
        let told = |e: std::io::Error| format!("{}: {e}", label(file));
        let about = std::fs::metadata(file).map_err(told)?;
        if !about.is_file() || about.len() > LARGEST {
            return Err(format!("{} is not a netlist", label(file)));
        }
        let parts = netlist::read(&String::from_utf8_lossy(&std::fs::read(file).map_err(told)?)).map_err(|e| format!("{}: {e}", label(file)))?;
        let bad_chips = doc::load_chips();
        let mut on: BTreeMap<&str, (Vec<String>, bool)> = BTreeMap::new();
        for p in &parts {
            for n in &p.pins {
                let net = on.entry(&n.net).or_default();
                net.0.push(if n.name == n.number || n.name.is_empty() { format!("{} pin {}", p.id, n.number) } else { format!("{} pin {} ({})", p.id, n.number, n.name) });
                net.1 |= p.is_connector();
            }
        }
        let at = netlist::at_connectors(&parts);
        let sockets = netlist::at_sockets(&parts);
        let shown = |net: &str| at.iter().find(|a| a.0 == net).map_or(net.trim_start_matches('/'), |a| if at.iter().filter(|b| b.1 == a.1).count() > 1 { &a.2 } else { &a.1 }).to_string();
        let mut nets: Vec<Net> = on.into_iter().filter(|n| !n.0.starts_with("unconnected") && netlist::volts(n.0) != Some(0.0))
            .map(|(name, (pins, connector))| Net { name: name.into(), shown: shown(name), count: pins.len(), pins: pins.join(", "), connector: if sockets.is_empty() { connector } else { sockets.contains(name) } }).collect();
        // what has a name and goes to a connector is most likely a jack
        nets.sort_by_key(|n| (n.unnamed(), netlist::volts(&n.name).is_some(), !n.connector));
        let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let unknown = Import::unknown(&parts);
        // chosen before, for the same type in any drawing
        let stands = doc::stand_ins().into_iter().filter(|s| unknown.iter().any(|u| u.called == s.0)).collect();
        let mut o = Open { file: file.into(), parts, nets, jobs: BTreeMap::new(), called: at.into_iter().map(|a| (a.0, a.2)).collect(), joins: vec![], name, bad_chips, unknown, stands, seen: None };
        if !o.as_last_time() {
            o.by_name();
        }
        Ok(o)
    }

    /// Jacks go by their names: IN, OUT_L, CV2, GATE. Only a proposal, it is all on the screen.
    fn by_name(&mut self) {
        let any = self.nets.iter().any(|n| n.connector);
        for n in self.nets.iter().filter(|n| !n.unnamed() && netlist::volts(&n.name).is_none() && (n.connector || !any)) {
            let upper = n.shown.to_uppercase();
            let has = |w: &[&str]| upper.split(|c: char| !c.is_ascii_alphabetic()).any(|x| w.contains(&x));
            let job = if has(&["OUT", "OUTPUT"]) { Job::Out } else if has(&["GATE", "TRIG", "TRIGGER"]) { Job::In(Signal::Gate) } else if has(&["CV", "CTRL", "VOCT", "PITCH"]) { Job::In(Signal::Cv) }
                else if has(&["IN", "INPUT", "AUDIO"]) { Job::In(Signal::Audio) } else { continue };
            self.jobs.insert(n.name.clone(), job);
        }
    }

    /// The jacks of the circuit that was made of a netlist of this name before.
    fn as_last_time(&mut self) -> bool {
        let Some(old) = doc::circuit_file(&self.name).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str::<circuit_engine::BlockSpec>(&t).ok()) else { return false };
        let Ok(i) = Import::new(&self.parts, &Ask { called: self.called.clone(), stands: self.stands.clone(), ..Default::default() }) else { return false };
        for (net, node) in i.names().iter().filter(|n| netlist::volts(n.0).is_none()) {
            let job = old.outputs.iter().any(|o| &o.id == node).then_some(Job::Out)
                .or_else(|| old.inputs.iter().find(|p| &p.id == node).map(|p| Job::In(match p.signal.as_str() { "cv" => Signal::Cv, "gate" => Signal::Gate, _ => Signal::Audio })));
            let held = || old.parts.iter().find(|p| p.kind == "volts" && p.id == format!("V_{node}")).and_then(|p| p.value.strip_prefix("0-").map_or(p.value.parse().ok(), |v| v.parse::<f64>().ok().map(|v| -v)));
            if let Some(job) = job.or_else(|| held().map(Job::Supply)) {
                self.jobs.insert(net.clone(), job);
            }
        }
        !self.jobs.is_empty()
    }

    fn ask(&self) -> Ask {
        let mut a = Ask { joins: self.joins.clone(), called: self.called.clone(), stands: self.stands.clone(), ..Default::default() };
        for n in &self.nets { // in the order of the list
            match self.jobs.get(&n.name) {
                Some(Job::In(s)) => a.inputs.push((n.name.clone(), *s)),
                Some(Job::Out) => a.outputs.push(n.name.clone()),
                Some(Job::Supply(v)) => { a.supplies.insert(n.name.clone(), *v); }
                _ => {}
            }
        }
        a
    }

    /// Worked out again when something was changed.
    fn outcome(&mut self) -> &Result<Import, String> {
        let ask = self.ask();
        if self.seen.as_ref().is_none_or(|s| s.0 != ask) {
            // a net that a plug has joined to another is gone; say so in plain words
            let got = Import::new(&self.parts, &ask).map_err(|e| e.split(" There are:").next().unwrap().to_string());
            self.seen = Some((ask, got));
        }
        &self.seen.as_ref().unwrap().1
    }

    /// What was chosen for unknown parts holds for the next drawing too.
    fn remember(&self) -> std::io::Result<()> {
        let was = doc::stand_ins();
        let mut all = was.clone();
        for u in &self.unknown {
            let chosen = match self.stands.get(&u.called) {
                Some(Stand::Wires(w)) => Some(Stand::Wires(w.iter().filter(|w| !w.0.is_empty() && !w.1.is_empty()).cloned().collect())).filter(|s| *s != Stand::Wires(vec![])),
                other => other.cloned(),
            };
            match chosen { Some(s) => all.insert(u.called.clone(), s), None => all.remove(&u.called) };
        }
        if all == was { Ok(()) } else { doc::save_stand_ins(&all) }
    }

    /// Put it among the user's circuits and into the patch. `renew`: instead of the blocks that were made of it before.
    fn play(&mut self, d: &mut Doc, renew: bool) -> Result<(), String> {
        let (name, what) = (self.name.trim().to_string(), format!("Imported from {}, not checked.", label(&self.file)));
        let v = self.outcome().as_ref().map_err(String::clone)?.json(&name, &what);
        let kind = blocks::own::register(&v)?;
        let mut new = d.clone();
        if renew {
            new.renew_own(&kind);
        } else {
            new.add_block(&kind, None);
        }
        new.prune();
        Rig::build(&new, 48e3, false).map_err(|e| format!("It does not start. {e}"))?;
        doc::save_circuit(&name, &v).and_then(|()| self.remember()).map_err(|e| format!("not saved: {e}"))?;
        *d = new;
        Ok(())
    }
}

/// False when it is done.
pub fn show(ui: &mut Ui, d: &mut Doc, st: &mut State) -> bool {
    let mut stay = true;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Import a circuit").strong().color(ACCENT));
        if let Some(o) = &st.open {
            ui.label(label(&o.file)).tip("File", &o.file.display().to_string());
            if ui.button("Read again").tip("Read again", "Reads the file once more, after you changed the drawing and exported it again. What you chose for the nets stays.").clicked() {
                let (jobs, joins, name, stands) = (o.jobs.clone(), o.joins.clone(), o.name.clone(), o.stands.clone());
                match Open::read(&o.file) {
                    Ok(mut new) => {
                        new.jobs = jobs.into_iter().filter(|j| new.nets.iter().any(|n| n.name == j.0)).collect();
                        new.joins = joins.into_iter().filter(|(a, b)| [a, b].iter().all(|x| new.parts.iter().any(|p| &&p.id == x))).collect();
                        new.name = name;
                        new.stands = stands.into_iter().filter(|s| new.unknown.iter().any(|u| u.called == s.0)).collect();
                        st.open = Some(new);
                        st.error.clear();
                    }
                    Err(e) => st.error = e,
                }
            }
            if ui.button("Other file").clicked() {
                st.open = None;
                st.error.clear();
            }
        }
        if ui.button("Close").tip("Close", "Back to the patch.").clicked() {
            stay = false;
        }
    });
    match &mut st.open {
        None => files(ui, st),
        Some(o) => {
            // the file stays open for the next time: draw on, export, read again, renew
            stay &= !nets(ui, d, o, &mut st.join, &mut st.unnamed, &mut st.error);
        }
    }
    stay
}

fn files(ui: &mut Ui, st: &mut State) {
    if st.dir.as_os_str().is_empty() {
        st.dir = doc::home();
        st.typed = st.dir.display().to_string();
    }
    ui.label("Choose a netlist. In KiCad's schematic editor: File > Export > Netlist. Simple SPICE netlists work too. The drawing may be unfinished.");
    let mut go: Option<PathBuf> = None;
    ui.horizontal(|ui| {
        if ui.add_enabled(st.dir.parent().is_some(), egui::Button::new("Up")).tip("Up", "The folder that holds this one.").clicked() {
            go = st.dir.parent().map(Into::into);
        }
        if ui.button("Home").clicked() {
            go = Some(doc::home());
        }
        let line = ui.add(egui::TextEdit::singleline(&mut st.typed).desired_width(ui.available_width() - 10.0));
        if line.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            go = Some(st.typed.trim().trim_matches('"').into());
        }
    });
    if !st.error.is_empty() {
        ui.label(RichText::new(&st.error).color(WARN));
    }
    if st.listed.as_ref().is_none_or(|l| l.0 != st.dir) {
        st.listed = Some((st.dir.clone(), list(&st.dir)));
    }
    ui.separator();
    egui::ScrollArea::vertical().id_salt("files").auto_shrink(false).show(ui, |ui| match &st.listed.as_ref().unwrap().1 {
        Err(e) => { ui.label(RichText::new(e).color(WARN)); }
        Ok(all) => {
            for (file, p) in all {
                let text = if *file { RichText::new(label(p)).color(ACCENT) } else { RichText::new(format!("{}/", label(p))) };
                if ui.selectable_label(false, text).clicked() {
                    go = Some(p.clone());
                }
            }
            if !all.iter().any(|a| a.0) {
                ui.label(RichText::new("No netlist in this folder (.net, .cir, .sp, .spice, .ckt).").weak());
            }
        }
    });
    if let Some(p) = go {
        st.error.clear();
        if p.is_dir() {
            st.typed = p.display().to_string();
            st.dir = p;
            st.listed = None;
        } else {
            match Open::read(&p) {
                Ok(o) => {
                    if let Some(dir) = p.parent().filter(|d| d.is_dir()) {
                        (st.dir, st.typed) = (dir.into(), dir.display().to_string());
                    }
                    (st.open, st.listed) = (Some(o), None);
                }
                Err(e) => st.error = e,
            }
        }
    }
}

/// True when it is in the patch.
fn nets(ui: &mut Ui, d: &mut Doc, o: &mut Open, join: &mut (String, String), unnamed: &mut bool, error: &mut String) -> bool {
    let mut done = false;
    let before = o.ask();
    ui.horizontal(|ui| {
        ui.label("Name");
        ui.add(egui::TextEdit::singleline(&mut o.name).desired_width(160.0)).tip("Name", "What the block is called, and its file among your circuits.");
        let old = d.own_blocks(&o.name);
        let there = doc::circuit_file(&o.name).is_some_and(|f| f.exists());
        let ready = doc::circuit_file(&o.name).is_some() && !before.outputs.is_empty() && o.outcome().is_ok();
        let mut go = None;
        if old > 0 && ui.add_enabled(ready, egui::Button::new(if old == 1 { "Renew it in the patch".into() } else { format!("Renew all {old} in the patch") }))
            .tip("Renew", "The block in the patch becomes the circuit as it is now. Cables, knobs and changed parts stay, where they still exist.").clicked() {
            go = Some(true);
        }
        if ui.add_enabled(ready, egui::Button::new(if old > 0 { "Add another" } else { "Add to the patch" }))
            .tip("Add to the patch", "Puts it into the patch as a new block, without cables, and among your circuits: + block > Your circuits.").clicked() {
            go = Some(false);
        }
        if let Some(renew) = go {
            match o.play(d, renew) {
                Ok(()) => done = true,
                Err(e) => *error = e,
            }
        }
        if there {
            ui.label(RichText::new("replaces your circuit of this name; projects keep the one they have").weak());
        }
    });
    if !error.is_empty() {
        ui.label(RichText::new(&*error).color(WARN));
    }
    ui.separator();
    let (wide, high) = (ui.available_width(), ui.available_height());
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(wide * 0.55, high), |ui| ui.vertical(|ui| {
            ui.label(if o.nets.iter().any(|n| n.connector) { "Which nets are jacks? Those at connectors come first." } else { "Which nets are jacks?" });
            egui::ScrollArea::vertical().id_salt("nets").auto_shrink(false).show(ui, |ui| {
                plugs(ui, o, join);
                let mut jobs = std::mem::take(&mut o.jobs);
                for n in &o.nets {
                    if *unnamed || !n.unnamed() || jobs.contains_key(&n.name) {
                        row(ui, n, &mut jobs);
                    }
                }
                o.jobs = jobs;
                let more = o.nets.iter().filter(|n| n.unnamed()).count();
                if more > 0 {
                    ui.checkbox(unnamed, format!("Also the {more} nets without a name"));
                }
            });
        }));
        ui.separator();
        ui.vertical(|ui| {
            egui::ScrollArea::vertical().id_salt("report").auto_shrink(false).show(ui, |ui| {
                let out = o.ask().outputs.is_empty();
                if !o.bad_chips.is_empty() {
                    ui.label(RichText::new("Chip files that can't be used").strong().color(WARN));
                    for (file, why) in &o.bad_chips {
                        ui.add(egui::Label::new(format!("{file}: {why}")).wrap());
                    }
                    ui.add_space(4.0);
                }
                strangers(ui, o);
                match o.outcome() {
                    Err(e) => { ui.label(RichText::new(e).color(WARN)); }
                    Ok(i) => {
                        if out {
                            ui.label(RichText::new("Choose at least one output.").color(WARN));
                        }
                        for (n, (title, lines)) in i.report().into_iter().enumerate() {
                            let loud = title.starts_with("LEFT OUT") || title.starts_with("NOT READY");
                            ui.label(if loud { RichText::new(title).strong().color(WARN) } else if n == 0 { RichText::new(title).strong() } else { RichText::new(title).strong().color(ACCENT) });
                            for l in lines {
                                ui.add(egui::Label::new(l).wrap());
                            }
                            ui.add_space(4.0);
                        }
                    }
                }
            });
        });
    });
    if o.ask() != before {
        error.clear();
    }
    done
}

/// Parts nobody knows: what stands in for each.
fn strangers(ui: &mut Ui, o: &mut Open) {
    if o.unknown.is_empty() {
        return;
    }
    ui.label(RichText::new("Parts this tool doesn't know").strong().color(ACCENT));
    for u in &o.unknown {
        let mut stand = o.stands.get(&u.called).cloned();
        let ids = u.ids.join(", ");
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{ids}: {}", u.called));
            let now = match &stand { None => "left out".to_string(), Some(Stand::Like(l)) => format!("works like {l}"), Some(Stand::Wires(_)) => "bypassed".into() };
            egui::ComboBox::from_id_salt(("stand", &u.called)).width(150.0).selected_text(now).show_ui(ui, |ui| {
                ui.selectable_value(&mut stand, None, "left out").tip("left out", "Nothing is in its place.");
                if ui.selectable_label(matches!(stand, Some(Stand::Wires(_))), "bypassed").tip("bypassed", "It is left out, and a wire goes from one of its pins to another, so that the sound gets past it.").clicked() && !matches!(stand, Some(Stand::Wires(_))) {
                    stand = Some(Stand::Wires(vec![Default::default()]));
                }
                if u.pins.len() > 4 {
                    for (name, about) in likes() {
                        ui.selectable_value(&mut stand, Some(Stand::Like(name.clone())), format!("works like {name}")).tip(&name, &format!("{about} Only right if the part has the same pins: the data sheet tells."));
                    }
                }
            }).response.tip("Stand-in", "What takes the place of this part. It is remembered for the next drawing with the same part. A chip file teaches it properly.");
        });
        if let Some(Stand::Wires(wires)) = &mut stand {
            let mut gone = None;
            for (i, (a, b)) in wires.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    for (end, text, pin) in [(0, "wire from", a), (1, "to", b)] {
                        ui.label(text);
                        egui::ComboBox::from_id_salt(("pin", &u.called, i, end)).width(70.0).selected_text(if pin.is_empty() { "pin".into() } else { format!("pin {pin}") }).show_ui(ui, |ui| for (number, name) in &u.pins {
                            ui.selectable_value(pin, number.clone(), if name.is_empty() || name == number { format!("pin {number}") } else { format!("pin {number} {name}") });
                        });
                    }
                    if ui.small_button("x").tip("Remove", "Takes this wire away.").clicked() {
                        gone = Some(i);
                    }
                });
            }
            gone.map(|i| wires.remove(i));
            if ui.small_button("another wire").tip("Another wire", "For chips with more than one channel.").clicked() {
                wires.push(Default::default());
            }
        }
        match stand { Some(s) => o.stands.insert(u.called.clone(), s), None => o.stands.remove(&u.called) };
    }
    ui.add_space(4.0);
}

/// Two boards, one plugged into the other.
fn plugs(ui: &mut Ui, o: &mut Open, (a, b): &mut (String, String)) {
    let all: Vec<String> = o.parts.iter().filter(|p| p.is_connector() || p.symbol.to_uppercase().contains("CONN")).filter(|p| p.pins.len() > 1).map(|p| p.id.clone()).collect();
    if all.len() < 2 {
        return;
    }
    egui::CollapsingHeader::new("Boards joined by plugs").default_open(!o.joins.is_empty()).show(ui, |ui| {
        let mut gone = None;
        for (i, (a, b)) in o.joins.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("{a} is plugged into {b}"));
                if ui.small_button("take apart").clicked() {
                    gone = Some(i);
                }
            });
        }
        gone.map(|i| o.joins.remove(i));
        ui.horizontal(|ui| {
            for (salt, x) in [("plug", &mut *a), ("socket", &mut *b)] {
                if !all.contains(x) {
                    x.clear();
                }
                egui::ComboBox::from_id_salt(salt).width(80.0).selected_text(if x.is_empty() { salt.to_string() } else { x.clone() }).show_ui(ui, |ui| for p in &all {
                    ui.selectable_value(x, p.clone(), p);
                });
            }
            let ready = !a.is_empty() && !b.is_empty() && a != b && !o.joins.iter().any(|j| (&j.0, &j.1) == (&*a, &*b) || (&j.0, &j.1) == (&*b, &*a));
            if ui.add_enabled(ready, egui::Button::new("plug together")).tip("Plug together", "Joins the pins of the same number of two connectors, as if one board was plugged into the other.").clicked() {
                o.joins.push((std::mem::take(a), std::mem::take(b)));
            }
        });
    });
}

fn row(ui: &mut Ui, n: &Net, jobs: &mut BTreeMap<String, Job>) {
    let said = netlist::volts(&n.name);
    let mut job = jobs.get(&n.name).copied().unwrap_or(said.map_or(Job::Nothing, Job::Supply));
    let was = job;
    ui.horizontal(|ui| {
        let name = n.shown.as_str();
        let short: String = if name.chars().count() > 20 { name.chars().take(19).chain(['…']).collect() } else { name.into() };
        let text = RichText::new(short);
        let text = if job == Job::Nothing { text } else { text.strong().color(ACCENT) };
        ui.allocate_ui_with_layout(egui::vec2(130.0, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(130.0);
            ui.add(egui::Label::new(text).sense(egui::Sense::hover()))
        }).inner.tip(name, &format!("{} on it: {}", if n.count == 1 { "1 pin is".into() } else { format!("{} pins are", n.count) }, n.pins.chars().take(400).collect::<String>()));
        for (new, text, about) in [(Job::In(Signal::Audio), "audio in", "Sound comes in here."), (Job::In(Signal::Cv), "cv in", "A control voltage comes in here: an envelope, a pitch, a slow oscillator."), (Job::In(Signal::Gate), "gate in", "On while a key is held."), (Job::Out, "out", "What is heard, or goes on to other blocks.")] {
            if ui.selectable_label(job == new, text).tip(text, about).clicked() {
                job = if job == new { said.map_or(Job::Nothing, Job::Supply) } else { new };
            }
        }
        let on = matches!(job, Job::Supply(_));
        if ui.selectable_label(on, "supply").tip("supply", "The power supply holds this net at a fixed voltage. Names like +12V are understood by themselves, VCC is not.").clicked() {
            job = if on && said.is_none() { Job::Nothing } else { Job::Supply(said.unwrap_or(9.0)) };
        }
        if let Job::Supply(v) = &mut job {
            ui.add(egui::DragValue::new(v).range(-400.0..=400.0).speed(0.1).max_decimals(2).suffix(" V"));
        }
    });
    if job != was {
        if Some(job) == Some(said.map_or(Job::Nothing, Job::Supply)) { jobs.remove(&n.name); } else { jobs.insert(n.name.clone(), job); }
    }
}
