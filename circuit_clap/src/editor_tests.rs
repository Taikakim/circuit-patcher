//! Drives the real window code without a display: finds buttons by their text, clicks them, and can paint what it shows.
//! PATCHER_SHOT=/some/dir cargo test --lib   writes the screens there as .ppm
use super::*;
use crate::player::Player;
use nice_plug::context::gui::GuiContextInner;
use nice_plug::prelude::{Param, ParamPtr, PluginApi, PluginState};
use std::sync::atomic::{AtomicBool, AtomicU32};

#[derive(Default)]
struct Host(Mutex<Vec<(ParamPtr, f32)>>, AtomicBool, AtomicU32, Mutex<Vec<String>>); // what was sent; whether it takes effect; gestures begun x 1000 + ended; other calls
impl GuiContextInner for Host {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    fn request_restart(&self) {}
    fn names_changed(&self) {
        self.3.lock().unwrap().push("names".into());
    }
    fn ask_host_menu(&self, _: ParamPtr) {
        self.3.lock().unwrap().push("ask".into());
    }
    fn host_menu(&self, _: ParamPtr) -> Option<Vec<HostMenuItem>> {
        let entry = |label: &str, action| HostMenuItem::Entry { label: label.into(), enabled: true, checked: None, action };
        Some(vec![HostMenuItem::Title("Host".into()), entry("Show automation", 7), HostMenuItem::Begin { label: "Map to".into(), enabled: true }, entry("Knob 1", 8), HostMenuItem::End, entry("Learn", 9)])
    }
    fn choose_host_menu(&self, _: ParamPtr, action: u32) {
        self.3.lock().unwrap().push(format!("choose {action}"));
    }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {
        self.2.fetch_add(1000, Relaxed);
    }
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        self.0.lock().unwrap().push((p, v));
        if self.1.load(Relaxed) {
            unsafe { p._internal_set_normalized_value(v) };
        }
    }
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {
        self.2.fetch_add(1, Relaxed);
    }
    fn get_state(&self) -> PluginState {
        unimplemented!()
    }
    fn set_state(&self, _: PluginState) {}
}

struct Screen {
    held: egui::Modifiers,
    ctx: egui::Context,
    view: View,
    p: PatcherParams,
    shared: Shared,
    host: Host,
    player: Player,
    time: f64,
    texture: (usize, usize, Vec<Color32>),
    out: egui::FullOutput,
}

const SIZE: (usize, usize) = (1000, 660 + help::HEIGHT as usize);

impl Screen {
    fn list() -> Screen {
        let mut w = Screen::new();
        w.view.as_list = true;
        (0..3).for_each(|_| w.step(vec![]));
        w
    }
    fn new() -> Screen {
        let (player, tx) = Player::new();
        let shared = Shared { sample_rate: 48e3f32.to_bits().into(), troubles: 0.into(), load: 0.43f32.to_bits().into(), awake: 1.into(), rendering: false.into(), rendered: 0.into(), error: Mutex::default(), tx: Mutex::new(tx), probe: player.probe.clone(), open: Mutex::default(), ahead: Default::default(), loose: Default::default() };
        let mut w = Screen { ctx: egui::Context::default(), view: View::default(), p: PatcherParams::starting_with(doc::factory().into_iter().find(|d| d.name == "Polivoks feedback").unwrap()), shared, host: Host::default(), player,
                             time: 0.0, texture: (0, 0, vec![]), out: Default::default(), held: Default::default() };
        look(&w.ctx);
        (0..3).for_each(|_| w.step(vec![]));
        w
    }
    fn step(&mut self, events: Vec<egui::Event>) {
        self.time += 0.05;
        let events = std::iter::once(egui::Event::ModifiersChanged(self.held)).chain(events).collect();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE.0 as f32, SIZE.1 as f32))), // in points: the window grows with the zoom
                                     time: Some(self.time), events, ..Default::default() };
        let setter = ParamSetter::new(&self.host);
        let (view, p, shared) = (&mut self.view, &self.p, &self.shared);
        self.out = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| frame(ui, view, p, shared, &setter));
        });
        for d in self.out.textures_delta.set.iter().flat_map(|(_, all)| all) {
            let (at, [w, h]) = (d.pos.unwrap_or([0, 0]), d.image.size());
            let egui::ImageData::Color(c) = &d.image;
            let px: Vec<Color32> = c.pixels.clone();
            if d.pos.is_none() {
                self.texture = (w, h, px);
            } else {
                (0..h).for_each(|y| (0..w).for_each(|x| self.texture.2[(at[1] + y) * self.texture.0 + at[0] + x] = px[y * w + x]));
            }
        }
    }
    /// Where a value stands, on a macro or not.
    fn at(&self, t: &Target) -> f64 {
        let mut d = self.doc();
        d.bake(&self.p.bases());
        d.lookup(t).unwrap().1
    }
    /// As a project from before 2026-12-29: only what the patch itself names is on a macro.
    fn sparse(mut self) -> Screen {
        let own = doc::factory().into_iter().find(|d| d.name == self.doc().name).unwrap().macros;
        let n = own.iter().flatten().count();
        self.p.doc.lock().unwrap().macros.iter_mut().skip(n).for_each(|m| *m = None);
        self.step(vec![]);
        self
    }
    fn find(&self, text: &str) -> Vec<egui::Pos2> {
        fn walk(s: &egui::Shape, clip: egui::Rect, text: &str, hits: &mut Vec<egui::Pos2>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, text, hits)),
                egui::Shape::Text(t) if t.galley.text() == text => {
                    let c = t.visual_bounding_rect().center();
                    if clip.contains(c) {
                        hits.push(c);
                    }
                }
                _ => {}
            }
        }
        let mut hits = vec![];
        self.out.shapes.iter().for_each(|s| walk(&s.shape, s.clip_rect, text, &mut hits));
        hits
    }
    fn texts(&self) -> Vec<String> {
        fn walk(s: &egui::Shape, all: &mut Vec<String>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, all)),
                egui::Shape::Text(t) => all.push(t.galley.text().into()),
                _ => {}
            }
        }
        let mut all = vec![];
        self.out.shapes.iter().for_each(|s| walk(&s.shape, &mut all));
        all
    }
    fn click(&mut self, text: &str, nth: usize) {
        let hits = self.find(text);
        let at = *hits.get(nth).unwrap_or_else(|| panic!("'{text}' number {nth} is not on screen ({} found)", hits.len()));
        self.press(at, at, egui::PointerButton::Primary);
    }
    fn press(&mut self, a: egui::Pos2, b: egui::Pos2, button: egui::PointerButton) {
        let ev = |pos, pressed| egui::Event::PointerButton { pos, button, pressed, modifiers: Default::default() };
        self.step(vec![egui::Event::PointerMoved(a)]);
        self.step(vec![ev(a, true)]);
        if a != b {
            for i in 1..=5 {
                self.step(vec![egui::Event::PointerMoved(a + (b - a) * (i as f32 / 5.0))]);
            }
            self.shot("5_dragging");
        }
        self.step(vec![ev(b, false)]);
        self.time += 1.0; // not a double click with whatever comes next
        (0..3).for_each(|_| self.step(vec![]));
    }
    fn drag(&mut self, a: egui::Pos2, b: egui::Pos2) {
        self.press(a, b, egui::PointerButton::Primary);
    }
    fn jack(&self, end: &str) -> egui::Pos2 {
        self.view.canvas.jacks.iter().find(|j| j.end == end).unwrap_or_else(|| panic!("no jack {end}")).at
    }
    fn amount(&self, from: &str, to: &str) -> Option<f64> {
        self.doc().patch.cables.iter().find(|c| c.from == from && c.to == to).map(|c| c.amount)
    }
    fn doc(&self) -> Doc {
        self.p.doc.lock().unwrap().clone()
    }
    fn scroll(&mut self, y: f32) {
        let pos = egui::pos2(400.0, 400.0);
        self.step(vec![egui::Event::PointerMoved(pos), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, y), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() }]);
        (0..20).for_each(|_| self.step(vec![]));
    }
    fn shot(&self, name: &str) {
        let Ok(dir) = std::env::var("PATCHER_SHOT") else { return };
        let mut img = vec![[0f32; 3]; SIZE.0 * SIZE.1];
        let (tw, th, tex) = &self.texture;
        for prim in self.ctx.tessellate(self.out.shapes.clone(), 1.0) {
            let egui::epaint::Primitive::Mesh(m) = prim.primitive else { continue };
            for t in m.indices.chunks(3) {
                let v = [0, 1, 2].map(|i| m.vertices[t[i] as usize]);
                let edge = |a: egui::Pos2, b: egui::Pos2, p: egui::Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                let area = edge(v[0].pos, v[1].pos, v[2].pos);
                let bound = egui::Rect::from_points(&v.map(|v| v.pos)).intersect(prim.clip_rect);
                if area == 0.0 || !bound.is_positive() {
                    continue;
                }
                for y in bound.top() as usize..(bound.bottom().ceil() as usize).min(SIZE.1) {
                    for x in bound.left() as usize..(bound.right().ceil() as usize).min(SIZE.0) {
                        let q = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                        let w = [edge(v[1].pos, v[2].pos, q) / area, edge(v[2].pos, v[0].pos, q) / area, edge(v[0].pos, v[1].pos, q) / area];
                        if w.iter().any(|w| *w < 0.0) || !prim.clip_rect.contains(q) {
                            continue;
                        }
                        let mix = |f: &dyn Fn(usize) -> f32| (0..3).map(|i| w[i] * f(i)).sum::<f32>();
                        let (u, s) = (mix(&|i| v[i].uv.x) * *tw as f32, mix(&|i| v[i].uv.y) * *th as f32);
                        let t = tex[(s as usize).min(th - 1) * tw + (u as usize).min(tw - 1)].to_array();
                        let c: [f32; 4] = std::array::from_fn(|k| mix(&|i| v[i].color.to_array()[k] as f32) * t[k] as f32 / 255.0);
                        let p = &mut img[y * SIZE.0 + x];
                        (0..3).for_each(|k| p[k] = c[k] + p[k] * (1.0 - c[3] / 255.0));
                    }
                }
            }
        }
        let mut f = format!("P6 {} {} 255\n", SIZE.0, SIZE.1).into_bytes();
        f.extend(img.iter().flatten().map(|v| v.clamp(0.0, 255.0) as u8));
        std::fs::write(format!("{dir}/{name}.ppm"), f).unwrap();
    }
}

#[test]
fn every_block_and_cable_is_on_screen() {
    let mut w = Screen::list();
    w.shot("1_top");
    for b in w.doc().patch.blocks {
        assert!(!w.find(&b.id).is_empty(), "{} missing", b.id);
    }
    w.scroll(-3000.0);
    w.shot("2_cables");
    for c in w.doc().patch.cables {
        assert_eq!(w.find(&format!("{}  >  {}", c.from, c.to)).len(), 1, "{} > {}", c.from, c.to);
    }
}

#[test]
fn clicking_edits_the_patch_and_reaches_the_audio_side() {
    let mut w = Screen::list();
    let m = [0.5; MACROS];
    assert!(!w.player.begin_block(&m));
    w.click("+ block", 0);
    w.shot("3_menu");
    w.click("Oscillators", 0);
    w.click("vco", 2); // after the existing block's name and type
    assert_eq!(w.doc().patch.blocks.last().unwrap().id, "vco1");
    assert!(w.player.begin_block(&m), "the new patch did not arrive");
    let before = w.doc();
    w.click("remove", 0); // the first removable block
    let after = w.doc();
    assert_eq!(after.patch.blocks.len(), before.patch.blocks.len() - 1);
    assert!(after.patch.cables.len() < before.patch.cables.len(), "cables to a removed block must go too");
    assert!(w.player.begin_block(&m) && w.shared.error.lock().unwrap().is_empty());
}

#[test]
fn an_untouched_window_changes_nothing() {
    let mut w = Screen::list();
    for d in doc::factory() {
        *w.p.doc.lock().unwrap() = d.clone();
        (0..50).for_each(|_| w.step(vec![]));
        assert_eq!(w.doc(), d);
    }
    w.view.as_list = false;
    for d in doc::factory() {
        *w.p.doc.lock().unwrap() = d.clone();
        (0..50).for_each(|_| w.step(vec![]));
        assert_eq!(w.doc(), d);
    }
    assert_eq!(w.host.0.lock().unwrap().len(), 0, "sent parameter changes on its own");
    assert!(!w.player.begin_block(&[0.5; MACROS]));
}

#[test]
fn knobs_and_jacks_say_what_they_belong_to() {
    let s = circuit_engine::blocks::spec("ladder").unwrap();
    let jack = |id: &str| super::canvas::about_input(&s, s.inputs.iter().find(|i| i.id == id).unwrap());
    let knob = |id: &str| s.knobs.iter().find(|k| k.id == id).unwrap().about.clone();
    assert!(knob("level2").contains("\"in2\"") && jack("in2").contains("\"level2\""), "{} / {}", knob("level2"), jack("in2"));
    assert!(knob("cv2_amount").contains("\"cv2\"") && jack("cv2").contains("\"cv2_amount\""));
    assert!(!jack("voct").contains("amount:") && !knob("cutoff").contains("the jack \""));
}

#[test]
fn a_macro_can_be_moved_off_and_onto_a_knob() {
    let mut w = Screen::list().sparse();
    let on = |d: &Doc, k: &str| d.macros.iter().position(|m| matches!(m, Some(Target::Knob { knob, .. }) if knob == k));
    assert_eq!(on(&w.doc(), "cutoff"), Some(0));
    w.click("M1", 0);
    w.click("Stop automating", 0);
    assert_eq!(on(&w.doc(), "cutoff"), None);
    w.click("-", 0); // the first knob without a macro: the keys' glide
    w.click("Choose macro", 0);
    w.click("Macro 1", 0);
    assert_eq!(on(&w.doc(), "glide"), Some(0));
    let sent = w.host.0.lock().unwrap();
    assert_eq!(sent.len(), 1, "the macro must jump to where the knob was");
}

#[test]
fn factory_patches_open_from_the_menu() {
    let mut w = Screen::list();
    w.click("Polivoks feedback  v", 0);
    w.click("Patches", 0);
    w.click("Cross modulation", 0);
    let mut want = doc::factory().into_iter().find(|d| d.name == "Cross modulation").unwrap();
    want.automate(want.knobs(|_| true));
    assert_eq!(w.doc(), want);
    assert!(w.player.begin_block(&[0.5; MACROS]));
    w.shot("4_cross");
}

/// The lists keep growing: every folder has to open and show all it holds, and nothing may lie outside the folders.
#[test]
fn every_preset_and_every_block_is_in_a_folder_that_fits() {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE.0 as f32, SIZE.1 as f32));
    let seen = |w: &Screen, text: &str| w.find(text).iter().any(|p| screen.contains(*p));
    assert_eq!(doc::FOLDERS.iter().map(|f| doc::factory_folder(f).count()).sum::<usize>(), doc::factory().len(), "a preset is in no folder");
    let mut boxed: Vec<_> = doc::BLOCK_FOLDERS.iter().flat_map(|f| f.1).copied().collect();
    let mut all: Vec<_> = blocks::kinds().filter(|k| *k != "out").collect();
    boxed.sort();
    all.sort();
    assert_eq!(boxed, all, "every kind of block belongs in one folder");

    let own = doc::factory().remove(1);
    let mine = |folder: &str, name: String| (folder.to_string(), Doc { name, ..own.clone() });
    let user: Vec<_> = (0..30).map(|n| mine("", format!("Mine {n}"))).chain([mine("Filters", "My squelch".into())]).collect();
    for (n, folder) in doc::FOLDERS.iter().enumerate() {
        let mut w = Screen::new();
        w.view.user = user.clone();
        let name = w.doc().name;
        w.click(&format!("{name}  v"), 0);
        w.click(folder, 0);
        w.shot(&format!("40_presets{n}"));
        for d in doc::factory_folder(folder) {
            assert!(seen(&w, &d.name), "{} is not on screen", d.name);
        }
    }
    let mut w = Screen::new();
    w.view.user = user;
    let name = w.doc().name;
    w.click(&format!("{name}  v"), 0);
    w.click("In no folder", 0);
    w.shot("40_presets_own");
    assert!(seen(&w, "Mine 0"));
    w.click("Filters", 1); // the user's own, below the factory's
    w.click("My squelch", 0);
    assert_eq!(w.doc().name, "My squelch");

    for (n, (folder, _)) in doc::BLOCK_FOLDERS.iter().enumerate() {
        let mut w = Screen::new();
        let can: Vec<_> = w.doc().addable().filter(|k| doc::BLOCK_FOLDERS[n].1.contains(k)).collect();
        w.click("+ block", 0);
        w.click(folder, 0);
        w.shot(&format!("41_blocks{n}"));
        for kind in can {
            assert!(seen(&w, doc::title(kind)), "{kind} is not on screen");
        }
    }
}

/// A preset may change parts: they have to exist, differ from the block's own and give a circuit that still runs on its frozen code.
#[test]
fn every_module_preset_fits_its_block() {
    for m in doc::factory_modules() {
        let spec = blocks::spec(&m.kind).unwrap();
        assert!(m.knobs.keys().all(|k| spec.knobs.iter().any(|s| &s.id == k)), "{}: unknown knob", m.name);
        for (part, value) in &m.bom {
            let own = spec.parts.iter().find(|p| &p.id == part).unwrap_or_else(|| panic!("{}: no part {part}", m.name));
            assert_ne!(&own.value, value, "{}: {part} is no change", m.name);
        }
        if !spec.parts.is_empty() {
            let c = circuit_engine::circuit::Circuit::build(&spec, &m.bom).unwrap_or_else(|e| panic!("{}: {e}", m.name));
            assert!(circuit_engine::circuit::bank::bank(vec![c]).is_frozen(), "{}", m.name);
        }
    }
}

/// Switching the pedal's version while a line plays: the other blocks and the cables stay.
#[test]
fn a_block_changes_its_version_from_its_menu() {
    let mut w = Screen::new();
    let line = doc::factory().into_iter().find(|d| d.name.starts_with("TB-303 acid into the Big")).unwrap();
    *w.p.doc.lock().unwrap() = line.clone();
    (0..3).for_each(|_| w.step(vec![]));
    let title = w.find("pedal")[0];
    let v = *w.find("v").iter().filter(|p| (p.y - title.y).abs() < 6.0 && p.x > title.x).min_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
    w.press(v, v, egui::PointerButton::Primary);
    w.shot("43_versions");
    w.click("1991", 0);
    let (now, pedal) = (w.doc(), |d: &Doc| d.patch.blocks.iter().find(|b| b.id == "pedal").unwrap().clone());
    assert_eq!((pedal(&now).preset.as_deref(), pedal(&now).bom.get("R18").map(String::as_str)), (Some("1991"), Some("22k")));
    assert_eq!(now.patch.cables, line.patch.cables);
}

/// The Minimoog filter for the Wasp's, from the block's menu. Undo brings the old one back
#[test]
fn a_block_is_swapped_for_another_of_its_class() {
    let mut w = Screen::new();
    let line = doc::factory().into_iter().find(|d| d.name == "Minimoog filter, part by part").unwrap();
    *w.p.doc.lock().unwrap() = line.clone();
    (0..3).for_each(|_| w.step(vec![]));
    let title = w.find("flt")[0];
    let v = *w.find("v").iter().filter(|p| (p.y - title.y).abs() < 6.0 && p.x > title.x).min_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
    let kind = |w: &Screen| w.doc().patch.blocks.iter().find(|b| b.id == "flt").unwrap().kind.clone();
    w.press(v, v, egui::PointerButton::Primary);
    w.click("Swap for", 0);
    w.shot("44_swap");
    w.click("Wasp filter", 0);
    w.shot("45_swapped");
    assert_eq!(kind(&w), "buzzy_filter");
    assert!(w.texts().iter().any(|t| t.contains("now share")), "{:?}", w.texts());
    w.click("Undo", 0);
    assert_eq!(kind(&w), "ladder");
    assert_eq!(w.doc().macros, line.macros);
    assert!(!w.texts().iter().any(|t| t.contains("now share")));
}

// ---- the drawn view

const EMPTY: egui::Pos2 = egui::pos2(960.0, 620.0);

#[test]
fn the_drawn_view_shows_every_block_jack_and_cable() {
    for (n, d) in doc::factory().into_iter().enumerate() {
        let mut w = Screen::new();
        *w.p.doc.lock().unwrap() = d.clone();
        (0..3).for_each(|_| w.step(vec![]));
        w.shot(&format!("6_patch{n}"));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE.0 as f32, SIZE.1 as f32));
        assert!(w.view.canvas.jacks.iter().all(|j| screen.contains(j.at)), "{}: a block is off screen", d.name);
        assert_eq!(w.view.canvas.beads.len(), d.patch.cables.len());
        for (i, a) in w.view.canvas.beads.iter().enumerate() {
            assert!(w.view.canvas.beads[..i].iter().all(|b| a.1.distance(b.1) > 14.0), "{}: cable knobs on top of each other", d.name);
            assert!(w.view.canvas.jacks.iter().all(|j| a.1.distance(j.at) > 16.0), "{}: the knob of {:?} covers a jack", d.name, a.0);
        }
    }
}

#[test]
fn cables_are_plugged_moved_and_pulled_with_the_mouse() {
    let mut w = Screen::new();
    let n = w.doc().patch.cables.len();
    w.drag(w.jack("vco.tri"), w.jack("flt.cv")); // audio into a control input starts low
    assert_eq!(w.amount("vco.tri", "flt.cv"), Some(0.2));
    assert!(w.player.begin_block(&[0.5; MACROS]), "the new cable did not reach the audio side");
    w.drag(w.jack("vco.lin_fm"), w.jack("env.out")); // the other way round works too
    assert_eq!(w.amount("env.out", "vco.lin_fm"), Some(1.0));
    w.drag(w.jack("vco.lin_fm"), w.jack("vca.in")); // move its plug to another input
    assert_eq!((w.amount("env.out", "vco.lin_fm"), w.amount("env.out", "vca.in")), (None, Some(1.0)));
    w.drag(w.jack("vca.in"), EMPTY); // pull it out: the last one plugged in there
    assert_eq!(w.amount("env.out", "vca.in"), None);
    assert!(w.amount("flt.lp", "vca.in").is_some());
    let len = |w: &Screen| w.doc().patch.cables.len();
    assert_eq!(len(&w), n + 1);
    // the host loads another patch in the middle of a drag
    let (a, b) = (w.jack("vca.cv"), EMPTY);
    let ev = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    w.step(vec![egui::Event::PointerMoved(a)]);
    w.step(vec![ev(a, true)]);
    w.step(vec![egui::Event::PointerMoved(b)]);
    let kept = w.doc();
    w.p.doc.lock().unwrap().patch.cables.clear();
    w.step(vec![ev(b, false)]);
    *w.p.doc.lock().unwrap() = kept;
    (0..3).for_each(|_| w.step(vec![]));
    w.drag(w.jack("vco.saw"), EMPTY); // to nowhere
    w.drag(w.jack("vco.saw"), w.jack("flt.lp")); // output to output
    w.drag(w.jack("vco.saw"), w.jack("flt.in")); // already there
    assert_eq!(len(&w), n + 1);
}

#[test]
fn moving_a_block_stays_out_of_the_audio_and_can_be_undone() {
    let mut w = Screen::new();
    let (before, at) = (w.doc(), w.find("flt")[0]);
    w.drag(at, at + egui::vec2(60.0, 200.0));
    let moved = w.doc().layout["flt"];
    assert!((moved[1] - before.layout["flt"][1] - 200.0).abs() < 45.0, "{moved:?}");
    assert!(!w.player.begin_block(&[0.5; MACROS]), "moving a panel rebuilt the engine");
    w.click("Undo", 0);
    assert_eq!(w.doc().layout, before.layout, "one drag must be one undo step");
}

#[test]
fn knobs_turn_and_go_on_macros_and_undo_brings_a_block_back() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    let rail = |w: &Screen| w.at(&Target::Knob { block: "flt".into(), knob: "rail".into() });
    let knob = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    w.drag(knob, knob - egui::vec2(0.0, 40.0));
    assert!(rail(&w) > 10.9, "{}", rail(&w));
    w.press(knob, knob, egui::PointerButton::Secondary);
    w.shot("7_macro_menu");
    w.click("Choose macro", 0);
    w.click("Macro 99", 0);
    assert!(matches!(&w.doc().macros[98], Some(Target::Knob { knob, .. }) if knob == "rail"));
    let before = w.doc();
    let title = w.find("flt")[0];
    w.press(title, title, egui::PointerButton::Secondary);
    w.click("Remove flt", 0);
    assert!(w.doc().patch.blocks.iter().all(|b| b.id != "flt"));
    w.click("Undo", 0);
    let back = w.doc();
    assert_eq!((back.patch.blocks.len(), back.patch.cables.len(), &back.macros), (before.patch.blocks.len(), before.patch.cables.len(), &before.macros));
    let (cable, bead) = w.view.canvas.beads.iter().find(|b| matches!(&b.0, Target::Cable { from, .. } if from == "vco.saw")).unwrap().clone();
    w.drag(bead, bead + egui::vec2(0.0, 40.0));
    assert!(w.at(&cable) < 0.9 && w.doc().macros.contains(&Some(cable)));
}

#[test]
fn blocks_are_added_where_you_click() {
    let mut w = Screen::new();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE.0 as f32, SIZE.1 as f32));
    for (n, (folder, kinds)) in doc::BLOCK_FOLDERS.iter().enumerate().skip(1) { // also in the corner, where there is no room beside the menu
        w.press(EMPTY, EMPTY, egui::PointerButton::Secondary);
        w.click(folder, 0);
        w.shot(&format!("42_corner{n}"));
        assert!(kinds.iter().all(|k| w.find(doc::title(k)).iter().any(|p| screen.contains(*p))), "{folder} does not fit");
        w.press(egui::pos2(560.0, 560.0), egui::pos2(560.0, 560.0), egui::PointerButton::Primary); // closes it
    }
    let mut w = Screen::new();
    w.press(EMPTY - egui::vec2(200.0, 120.0), EMPTY - egui::vec2(200.0, 120.0), egui::PointerButton::Secondary);
    w.click("Envelopes and level", 0);
    w.click("env", 2); // after the title of the first envelope and the kind of the second
    let at = w.doc().layout["env1"];
    assert!((at[0] - 750.0).abs() < 30.0 && at[1] > 350.0, "{at:?}");
}

/// Wires, pins and names on the drawing, joined where they touch, must give the same connections as the parts list. A name
/// joins everything carrying it, on every page.
#[test]
fn a_drawing_connects_exactly_what_the_parts_list_connects() {
    for kind in ["arp2600_env", "tube_vco", "tube_vcf", "tube_vca", "jp4_vco", "growler_euro", "tubebox", "synthex_vcf", "arp2600_vco", "arp2600_vca", "vintage_vca", "sh101_env", "sh101_lfo", "sh101_vco", "sh101_vcf", "jp8_vco", "jp8_vcf", "acid_filter", "acid_bassline", "paired_ladder", "growler_parts", "chip_vco", "ladder", "brass_filter", "vactrol_vcf", "diode_chain", "wavefolder", "monotropa", "gritty_multi", "gritty_twin", "lowpass_gate", "resonators", "buzzy_filter", "tapeecho", "tapedeck", "tapeloop", "rackdelay", "echo3205", "echo3005", "basspp", "fuzz4", "opdist", "filtdist", "trisine", "ringmod", "west_folder", "vco555", "prism", "metalizer", "punchy_filter", "chip_vcf", "precision_adsr"] {
        honest(&blocks::spec(kind).unwrap(), schematic::drawings(kind));
    }
}

/// Every built-in circuit, as if it had been imported without a drawing.
#[test]
fn a_drawing_made_by_the_program_is_honest_too() {
    for kind in blocks::circuits() {
        let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("../circuit_engine/circuits/{kind}.json")).unwrap()).unwrap();
        v["type"] = kind.into();
        let own = blocks::own::register(&v).unwrap();
        let t = std::time::Instant::now();
        let d = schematic::drawings(&own);
        let took = t.elapsed();
        let spec = blocks::spec(&own).unwrap();
        println!("{kind}: {} parts, {:.0} ms, {} wires, {} names", spec.parts.len(), took.as_secs_f64() * 1e3, d[0].wires.len(), d[0].flags.len());
        honest(&spec, d);
        assert!(std::ptr::eq(d, schematic::drawings(&own)), "drawn once");
    }
}

fn honest(spec: &circuit_engine::BlockSpec, pages: &[schematic::Drawing]) {
    let mut drawn: Vec<&String> = pages.iter().flat_map(|d| d.parts.keys()).collect();
    drawn.sort();
    let mut listed: Vec<&String> = spec.parts.iter().map(|p| &p.id).collect();
    listed.sort();
    assert_eq!(drawn, listed, "every part once");
    for k in &spec.knobs {
        assert!(pages.iter().any(|d| d.knobs.contains_key(&k.id)), "no knob {}", k.id);
    }
    assert!(pages.iter().flat_map(|d| d.knobs.keys()).all(|k| spec.knobs.iter().any(|o| &o.id == k)));
    // all wires, then all names, of all pages are the things that get joined
    let total: usize = pages.iter().map(|d| d.wires.len() + d.flags.len()).sum();
    let mut group: Vec<usize> = (0..total).collect();
    let mut join = |a: usize, b: usize| { let (x, y) = (group[a], group[b]); group.iter_mut().filter(|g| **g == x).for_each(|g| *g = y) };
    let mut used = std::collections::BTreeMap::<String, Vec<usize>>::new();
    let mut named = std::collections::BTreeMap::<&str, usize>::new();
    let mut first = 0; // number of this page's first wire
    for d in pages {
        let on = |p: egui::Pos2, w: &schematic::Wire| w.path.windows(2).any(|s| {
            assert!(s[0][0] == s[1][0] || s[0][1] == s[1][1], "slanted wire {s:?}");
            egui::Rect::from_two_pos(s[0].into(), s[1].into()).expand(0.5).contains(p)
        });
        // two wires touch where an end of one lies on the other; crossings do not connect
        let ends = |w: &schematic::Wire| [w.path[0].into(), (*w.path.last().unwrap()).into()];
        let n = d.wires.len();
        for a in 0..n {
            for b in 0..n {
                if a != b && ends(&d.wires[a]).iter().any(|p| on(*p, &d.wires[b])) {
                    assert_eq!(d.wires[a].node, d.wires[b].node, "{}: wires touch at {:?}", d.name, d.wires[a].path);
                    join(first + a, first + b);
                }
            }
        }
        for (i, f) in d.flags.iter().enumerate() {
            let me = first + n + i;
            for w in (0..n).filter(|w| on(f.at.into(), &d.wires[*w])) {
                assert_eq!(d.wires[w].node, f.node, "{}: a name on another wire at {:?}", d.name, f.at);
                join(me, first + w);
            }
            join(me, *named.entry(&f.node).or_insert(me));
        }
        for p in &spec.parts {
            let Some(place) = d.parts.get(&p.id) else { continue };
            let body = place.body(p);
            let pins = schematic::pins(p, place);
            for (pin, node) in pins.iter().zip(&p.nodes) {
                let at = place.point(*pin);
                let mut hit: Vec<usize> = (0..n).filter(|w| on(at, &d.wires[*w])).collect();
                assert!(hit.iter().all(|w| &d.wires[*w].node == node), "{} pin {node} sits on another wire", p.id);
                for (i, f) in d.flags.iter().enumerate().filter(|(_, f)| egui::Pos2::from(f.at).distance(at) < 0.5) {
                    assert_eq!(&f.node, node, "{} pin {node} carries another name", p.id);
                    hit.push(n + i);
                }
                assert!(!hit.is_empty(), "{} pin {node} at {at:?} is not connected", p.id);
                used.entry(node.clone()).or_default().extend(hit.iter().map(|h| first + h));
            }
            if matches!(p.kind.as_str(), "volts" | "amps" | "latch") { // formula parts: every node in the formula, and only those, arrives at the body
                let edge = |w: &schematic::Wire| ends(w).iter().any(|e| body.expand(0.5).contains(*e) && !body.shrink(0.5).contains(*e));
                let touch: std::collections::BTreeSet<&str> = d.wires.iter().filter(|w| edge(w)).map(|w| w.node.as_str()).collect();
                let words: std::collections::BTreeSet<&str> = p.value.split(|c: char| !c.is_alphanumeric() && c != '_').collect();
                let own = |n: &str| p.nodes.iter().any(|o| o == n);
                let nodes: std::collections::BTreeSet<&str> = spec.parts.iter().flat_map(|q| &q.nodes).chain(spec.inputs.iter().map(|i| &i.id)).map(|s| s.as_str())
                    .filter(|n| *n != "0" && if pins.is_empty() { words.contains(n) || own(n) } else { words.contains(n) && !own(n) }).collect();
                assert_eq!(touch, nodes, "{}", p.id);
                for (w, wire) in d.wires.iter().enumerate().filter(|(_, w)| edge(w)) {
                    used.entry(wire.node.clone()).or_default().push(first + w);
                }
            }
        }
        first += n + d.flags.len();
        let known: Vec<&String> = spec.parts.iter().flat_map(|p| &p.nodes).chain(spec.inputs.iter().map(|i| &i.id)).collect();
        assert!(d.wires.iter().map(|w| &w.node).chain(d.flags.iter().chain(&d.readings).map(|f| &f.node)).all(|n| known.contains(&n)));
    }
    for (node, things) in used {
        assert!(things.windows(2).all(|w| group[w[0]] == group[w[1]]), "'{node}' is drawn in pieces that do not meet");
    }
}

fn inside() -> Screen {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.starts_with("TB-303")).unwrap();
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.click("open", 0);
    w
}

impl Screen {
    fn play(&mut self, samples: usize) -> f32 {
        self.player.begin_block(&self.p.positions());
        // effects hear a 110 Hz saw
        let mut x: Vec<f32> = (0..samples).map(|i| (i as f32 * 110.0 / 48e3).fract() - 0.5).collect();
        self.player.treat(&mut x);
        let sum: f32 = x.iter().map(|v| v.powi(2)).sum();
        (0..3).for_each(|_| self.step(vec![]));
        (sum / samples as f32).sqrt()
    }
    fn look(&self) -> &schematic::State {
        self.view.inside.as_ref().expect("not looking inside")
    }
}

#[test]
fn looking_inside_shows_the_live_circuit() {
    let mut w = inside();
    w.player.note_on(45, 0.8);
    for _ in 0..24 {
        w.play(1100);
    }
    w.shot("6_inside");
    for r in ["Q13", "Q22A", "C18", "C26", "XFB", "+12 V", "resonance"] {
        assert!(!w.find(r).is_empty(), "{r} is not on screen");
    }
    let s = w.look().seen.clone().expect("no readings");
    let spread = s.scope.iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
    assert!(spread.1 - spread.0 > 0.2, "the waveform is flat: {spread:?}");
    w.click("Q13", 0);
    assert_eq!(w.look().pick, schematic::Pick::Part("Q13".into()));
    for _ in 0..40 {
        w.play(1100);
    }
    w.shot("7_part");
    // the ladder shares the cutoff current: what flows down through both sides is what the current source draws
    let refs = ["Q13", "Q15", "IT"].map(|r| {
        let c = circuit_engine::circuit::Circuit::build(&blocks::spec("acid_filter").unwrap(), &Default::default()).unwrap();
        c.part_refs().iter().position(|p| p == r).unwrap()
    });
    let [a, b, t] = refs.map(|i| w.look().current[i]);
    assert!(t > 1e-6 && ((a + b) / t - 1.0).abs() < 0.1, "{a} + {b} against {t}");
    w.click("< Patch", 0);
    assert!(w.view.inside.is_none() && !w.find("open").is_empty());
}

#[test]
fn it_says_which_parts_matter() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.patch.blocks.iter().any(|b| b.kind == "paired_ladder")).unwrap();
    w.p.doc.lock().unwrap().macros.fill(None); // the host of these tests leaves the macros where they were: resonance would be up, and it would whistle
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    let circuits = w.doc().patch.blocks.iter().filter(|b| !schematic::drawings(&b.kind).is_empty()).map(|b| b.kind.clone()).collect::<Vec<_>>();
    for n in 0..circuits.len() {
        w.click("open", n);
        if w.look().block == w.doc().patch.blocks.iter().find(|b| b.kind == "paired_ladder").unwrap().id { break }
        w.click("< Patch", 0);
    }
    w.player.note_on(45, 0.8);
    w.play(1100);
    w.click("What matters?", 0);
    let mut waited = 0;
    let m = loop {
        w.play(1100);
        if let Some(a) = w.look().asked.as_ref().unwrap().answer() { break a.unwrap() }
        std::thread::sleep(std::time::Duration::from_millis(50));
        waited += 1;
        assert!(waited < 1200, "no answer after a minute");
    };
    assert!(m.parts.len() > 60 && m.parts[0].all() > -40.0, "{:?}", m.parts[0]);
    // the first resistor of the list that is in view
    let n = m.parts.iter().position(|c| c.part.starts_with('R') && w.find(&c.part).len() == 1).unwrap() + 1;
    w.click(&m.parts[n - 1].part, 0);
    w.play(1100);
    w.shot("9_matter");
    let told = schematic::told(&m, n - 1, "res");
    assert_eq!(w.find(&told).len(), 1, "not shown: {told}");
    // another value: the answer no longer holds
    w.click("x2", 0);
    w.play(1100);
    assert!(w.look().asked.is_none());
}

/// A netlist from the file to the sound with nothing but the mouse and a typed path: choose, say what is what, play, draw on and renew.
#[test]
fn a_netlist_is_imported_in_the_window() {
    let dir = doc::data_dir().unwrap().join("drawings");
    std::fs::create_dir_all(dir.join("older ones")).unwrap();
    // an amplifier with a volume pot; "HOT" is a supply whose name says nothing
    let board = |feedback: &str| format!("a board\nC1 IN a 1u\nR1 a 0 100k\nR8 HOT a 100k\nXx p q r s nonsense\nR2 b 0 10k\nR3 OUT b {feedback}\nQ1 HOT a e BC547C\nR4 e 0 10k\nR5 e b 10k\nR6 OUT 0 100k\nR7 SPARE OUT 1k\n");
    let file = dir.join("my amp.cir");
    std::fs::write(&file, board("22k")).unwrap();
    std::fs::write(dir.join("photo.jpg"), "no").unwrap();
    std::fs::write(dir.join("board.net"), "(kicad_sch nothing").unwrap();

    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::first_effect();
    (0..3).for_each(|_| w.step(vec![]));
    let blocks_before = w.doc().patch.blocks.len();
    w.click("+ block", 0);
    w.click("Import a circuit...", 0);
    let typed = |w: &mut Screen, old: &str, new: &str, enter: bool| {
        w.click(old, 0);
        let key = |key, modifiers| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
        w.held = egui::Modifiers::COMMAND;
        w.step(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
        w.held = Default::default();
        w.step(vec![egui::Event::Text(new.into())]);
        if enter {
            w.step(vec![key(egui::Key::Enter, Default::default())]);
        }
        (0..3).for_each(|_| w.step(vec![]));
    };
    typed(&mut w, &doc::home().display().to_string(), &dir.display().to_string(), true);
    assert!(w.find("older ones/").len() == 1 && w.find("photo.jpg").is_empty(), "{:?}", w.texts());
    w.shot("10_files");
    w.click("board.net", 0);
    assert!(w.texts().iter().any(|t| t.contains("File > Export > Netlist, first tab")));
    w.click("my amp.cir", 0);
    let on = |w: &Screen, what: &str| w.texts().iter().any(|t| t.contains(what));
    // IN and OUT by their names
    assert!(on(&w, "LEFT OUT, and the sound depends on them") && on(&w, "Xx nonsense") && !on(&w, "Choose at least one output"), "{:?}", w.texts());
    // the button of this text in the line of that net
    let press = |w: &mut Screen, net: &str, what: &str| {
        let y = w.find(net)[0].y;
        let at = *w.find(what).iter().find(|p| (p.y - y).abs() < 4.0).unwrap_or_else(|| panic!("no '{what}' beside {net}"));
        w.press(at, at, egui::PointerButton::Primary);
    };
    press(&mut w, "OUT", "out");
    assert!(on(&w, "Choose at least one output"));
    w.click("Add to the patch", 0);
    assert_eq!(w.doc().patch.blocks.len(), blocks_before, "it can't be added without an output");
    press(&mut w, "OUT", "out");
    press(&mut w, "HOT", "supply");
    press(&mut w, "SPARE", "cv in");
    assert!(w.find("9.0").len() == 1, "{:?}", w.texts());
    w.shot("11_nets");
    w.click("Add to the patch", 0);
    let b = w.doc().patch.blocks.last().unwrap().clone();
    let spec = blocks::spec(&b.kind).unwrap();
    assert!(b.id == "my amp 1" && w.doc().circuits.len() == 1 && spec.inputs.len() == 2 && spec.outputs.len() == 1 && w.jack("my amp 1.in") != w.jack("my amp 1.out"), "{b:?}");
    assert!(doc::circuit_file("my amp").unwrap().exists() && doc::user_circuits().0.contains(&b.kind));

    // it plays
    let gain = |w: &Screen| {
        let kind = w.doc().patch.blocks.last().unwrap().kind.clone();
        let mut c = blocks::create(&kind, &Default::default()).unwrap();
        let ins = blocks::spec(&kind).unwrap().inputs.len();
        c.prepare(96e3);
        let (mut y, mut loud) = ([0.0], 0.0f64);
        for i in 0..96_000 {
            c.eval(&[0.1 * (i as f64 * 0.05).sin(), 0.0][..ins], &[], &mut y);
            c.commit();
            if i > 90_000 { loud = loud.max(y[0].abs()); }
        }
        loud
    };
    let was = gain(&w);
    assert!(was > 1e-3, "{was}");
    {
        let mut d = w.p.doc.lock().unwrap();
        let ear = format!("{}.out", d.patch.blocks.iter().find(|b| b.kind == "input").unwrap().id);
        d.connect(&ear, "my amp 1.in");
        d.connect(&ear, "my amp 1.spare");
        let b = d.patch.blocks.last_mut().unwrap();
        b.bom.insert("R4".into(), "12k".into());
        b.bom.insert("R3".into(), "15k".into());
        b.bom.insert("R7".into(), "2k".into());
    }
    // the drawing goes on: another value, and one jack less
    std::fs::write(&file, board("2.2k").replace("R7 SPARE OUT 1k\n", "")).unwrap();
    w.click("+ block", 0);
    w.click("Import a circuit...", 0); // where it was left
    w.click("Read again", 0);
    assert!(w.find("SPARE").is_empty() && on(&w, "Renew it in the patch"));
    w.click("Renew it in the patch", 0);
    let new = w.doc().patch.blocks.last().unwrap().clone();
    assert!(new.id == b.id && new.kind != b.kind && w.doc().patch.blocks.len() == blocks_before + 1 && w.doc().circuits.len() == 1);
    assert_eq!(new.bom.into_iter().collect::<Vec<_>>(), [("R4".to_string(), "12k".to_string())], "what was changed stays where the drawing did not change it");
    assert!(w.doc().patch.cables.iter().any(|c| c.to == "my amp 1.in") && !w.doc().patch.cables.iter().any(|c| c.to.ends_with("spare")));
    assert!((gain(&w) - was).abs() > 0.02 * was);
    Rig::build(&w.doc(), 48e3, false).unwrap();
    // one step back is the old one
    w.click("Undo", 0);
    assert_eq!(w.doc().patch.blocks.last().unwrap().kind, b.kind);
    // opened anew, it knows the jacks from last time, also the supply
    w.click("+ block", 0);
    w.click("Import a circuit...", 0);
    w.click("Other file", 0);
    w.click("my amp.cir", 0);
    assert!(w.find("9.0").len() == 1, "{:?}", w.texts());
    // a chip nobody knows, until there is a file for it
    assert!(on(&w, "Xx nonsense: not a part this tool knows"));
    let chips = doc::chip_dir().unwrap();
    std::fs::create_dir_all(&chips).unwrap();
    std::fs::write(chips.join("nonsense.json"), r#"{"chip": "Nonsense", "called": ["NONSENSE"], "pins": {"1": "a", "2": "b", "3": "gnd", "4": "c"}, "parts": [{"ref": "r", "kind": "res", "value": "1k", "nodes": ["a", "b"]}, {"ref": "g", "kind": "amps", "value": "a/1k", "nodes": ["c", "gnd"]}]}"#).unwrap();
    std::fs::write(chips.join("broken.json"), "{").unwrap();
    w.click("Read again", 0);
    assert!(!on(&w, "Xx nonsense") && !on(&w, "LEFT OUT, and the sound") && on(&w, "Chip files that can't be used") && on(&w, "broken.json: "), "{:?}", w.texts());
    std::fs::remove_dir_all(&chips).unwrap();
    // or something stands in for it
    std::fs::write(&file, board("22k").replace("Xx p q r s nonsense", "XU OUT b 0 p HOT spare q r nonsense2")).unwrap();
    w.click("Read again", 0);
    assert!(on(&w, "Parts this tool doesn't know") && on(&w, "XU: NONSENSE2"), "{:?}", w.texts());
    w.click("left out", 0);
    w.shot("13_stand_ins");
    w.click("bypassed", 0);
    assert!(on(&w, "choose the two pins"), "{:?}", w.texts());
    for n in ["pin 1", "pin 2"] {
        w.click("pin", 0); // the first that is still open
        w.click(n, w.find(n).len() - 1);
    }
    assert!(on(&w, "XU: NONSENSE2 is bypassed, with a wire from pin 1 to pin 2"), "{:?}", w.texts());
    w.shot("14_bypassed");
    assert!(doc::stand_ins().is_empty());
    let ready = if on(&w, "Renew it in the patch") { "Renew it in the patch" } else { "Add to the patch" };
    w.click(ready, 0);
    assert_eq!(doc::stand_ins().len(), 1, "{:?}", w.texts());
    assert!(blocks::spec(&w.doc().patch.blocks.last().unwrap().kind).unwrap().parts.iter().any(|p| p.id == "XU_wire1"));
    // remembered for another drawing, and can be another one
    w.click("+ block", 0);
    w.click("Import a circuit...", 0);
    w.click("Other file", 0);
    w.click("my amp.cir", 0);
    assert!(on(&w, "is bypassed, with a wire from pin 1 to pin 2"), "{:?}", w.texts());
    w.click("bypassed", 0);
    w.click("left out", 0);
    assert!(on(&w, "XU nonsense2: not a part this tool knows"), "{:?}", w.texts());
    std::fs::remove_file(doc::data_dir().unwrap().join("stand-ins.json")).unwrap();
    // PATCHER_NET=<netlist>: a picture of what the window makes of it
    if let Ok(net) = std::env::var("PATCHER_NET") {
        w.click("Other file", 0);
        let (dir, name) = net.rsplit_once('/').unwrap();
        let shown = w.texts().iter().find(|t| t.ends_with("drawings")).unwrap().clone();
        typed(&mut w, &shown, dir, true);
        w.click(name, 0);
        w.shot("12_nets");
    }
    w.click("Close", 0);
    assert!(w.find("Import a circuit").is_empty());
    std::fs::remove_file(doc::circuit_file("my amp").unwrap()).unwrap();
}

/// A circuit from a file, as examples/import_netlist.rs leaves it. PATCHER_OWN=<file.json> takes another one, for its picture.
#[test]
fn an_imported_circuit_can_be_played_opened_and_carried_along() {
    let file = std::env::var("PATCHER_OWN").unwrap_or("../circuit_engine/circuits/arp2600_vca.json".into());
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["type"] = "my board".into();
    let dir = doc::data_dir().unwrap().join("circuits");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("board.json"), v.to_string()).unwrap();
    std::fs::write(dir.join("broken.json"), "{ not a circuit").unwrap();

    let mut w = Screen::new();
    let mut d = doc::first_effect();
    let (ear, out) = (d.patch.blocks.iter().find(|b| b.kind == "input").unwrap().id.clone(), d.patch.blocks.iter().find(|b| b.kind == "out").unwrap().id.clone());
    d.patch.blocks.retain(|b| b.kind == "input" || b.kind == "out");
    d.macros.fill(None);
    d.prune();
    *w.p.doc.lock().unwrap() = d;
    (0..3).for_each(|_| w.step(vec![]));
    w.click("+ block", 0);
    (0..3).for_each(|_| w.step(vec![]));
    assert_eq!(w.find("Your circuits").len(), 1);
    w.click("Your circuits", 0);
    (0..3).for_each(|_| w.step(vec![]));
    assert_eq!(w.find("broken.json can't be used").len(), 1);
    w.click("my board", 0);
    (0..3).for_each(|_| w.step(vec![]));
    let b = w.doc().patch.blocks.last().unwrap().clone();
    assert!(b.id == "my board 1" && blocks::own::name(&b.kind) == Some("my board"), "{b:?}");
    assert_eq!(w.doc().circuits.len(), 1, "the project takes it along");

    let s = blocks::spec(&b.kind).unwrap();
    {
        let mut d = w.p.doc.lock().unwrap();
        d.connect(&format!("{ear}.out"), &format!("{}.{}", b.id, s.inputs[0].id));
        if s.knobs.iter().any(|k| k.id == "gain") { d.patch.blocks.last_mut().unwrap().knobs.insert("gain".into(), 0.5); }
        d.connect(&format!("{}.{}", b.id, s.outputs[0].id), &format!("{out}.in"));
    }
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    let loud = (0..20).map(|_| w.play(1100)).fold(0.0f32, f32::max);
    assert!(loud > 1e-4, "silent: {loud}");
    w.click("open", 0);
    w.play(1100);
    assert_eq!(w.look().block, b.id);
    w.shot("9_imported");
    for (n, part) in s.parts.iter().map(|p| &p.id).filter(|p| p.starts_with('R')).take(40).enumerate() {
        if n % 8 == 0 && w.find(part).len() == 1 {
            w.click(part, 0);
            w.play(1100);
            assert_eq!(w.look().pick, schematic::Pick::Part(part.clone()));
        }
    }

    // the file of the project, on a computer that never saw this circuit: another value makes it unknown here
    let text = serde_json::to_string(&w.doc()).unwrap();
    assert!(!text.contains("broken"));
    let mut far: serde_json::Value = serde_json::from_str(&text).unwrap();
    let value = far["circuits"][0]["parts"][0]["value"].as_str().unwrap().to_string();
    far["circuits"][0]["parts"][0]["role"] = "seen nowhere before".into();
    let kind = { let mut c = far["circuits"][0].clone(); c["type"] = "my board".into(); c };
    assert!(!value.is_empty() && blocks::own::kinds().iter().all(|k| blocks::own::json(k).unwrap()["parts"][0]["role"] != "seen nowhere before"));
    let new = blocks::own::kind_of(&kind).unwrap();
    far["patch"]["blocks"].as_array_mut().unwrap().iter_mut().filter(|o| o["type"] == b.kind.as_str()).for_each(|o| o["type"] = new.clone().into());
    let back = Doc::parse(&far.to_string()).unwrap();
    assert!(blocks::spec(&new).is_some() && back.circuits.len() == 1 && Rig::build(&back, 48e3, false).is_ok());
    // removed from the patch, it is no longer carried
    let mut d = back;
    d.patch.blocks.retain(|o| o.kind != new);
    d.prune();
    assert!(d.circuits.is_empty() && !serde_json::to_string(&d).unwrap().contains("circuits"));
    std::fs::remove_file(dir.join("board.json")).unwrap();
    std::fs::remove_file(dir.join("broken.json")).unwrap();
}

#[test]
fn part_values_can_be_changed_while_it_plays() {
    let mut w = inside();
    w.player.note_on(45, 0.8);
    let before = w.play(20_000);
    w.click("C18", 0);
    (0..5).for_each(|_| w.click("x2", 0));
    assert_eq!(w.doc().patch.blocks.iter().find(|b| b.kind == "acid_filter").unwrap().bom["C18"], "576n");
    w.play(4000);
    assert!(!w.find("576n").is_empty());
    let after = w.play(20_000);
    assert!((after / before - 1.0).abs() > 0.02, "same loudness: {before} {after}");
    // typing: nonsense is refused with a reason and changes nothing
    let kept = w.doc();
    let field = |w: &mut Screen, text: &str| {
        let at = *w.find("576n").iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
        w.press(at, at, egui::PointerButton::Primary);
        let all = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
        w.step(vec![egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: all }]);
        w.step(vec![egui::Event::Text(text.into())]);
        w.step(vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        (0..3).for_each(|_| w.step(vec![]));
    };
    field(&mut w, "many");
    assert_eq!(w.doc(), kept);
    assert!(w.shared.error.lock().unwrap().contains("C18"), "{}", w.shared.error.lock().unwrap());
    field(&mut w, "33n");
    assert_eq!(w.doc().patch.blocks.iter().find(|b| b.kind == "acid_filter").unwrap().bom["C18"], "33n");
    w.click("Undo", 0);
    assert_eq!(w.doc().patch.blocks.iter().find(|b| b.kind == "acid_filter").unwrap().bom["C18"], "576n");
    w.click("Original", 0);
    assert!(w.doc().patch.blocks.iter().all(|b| b.bom.is_empty()));
}

#[test]
fn the_whole_board_opens_page_by_page() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.contains("whole")).unwrap();
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.click("open", 1);
    w.player.note_on(33, 1.0);
    for (n, (page, part)) in [("Waveform and filter", "Q13"), ("Cutoff and resonance", "VR4a"), ("Envelopes", "VR6"), ("Accent and volume", "D24")].iter().enumerate() {
        w.click(page, 0);
        (0..6).for_each(|_| { w.play(1100); });
        w.shot(&format!("8_board_{n}"));
        w.click(part, 0);
        assert_eq!(w.look().pick, schematic::Pick::Part(part.to_string()));
        assert_eq!(w.look().page, n);
    }
    // the last nodes of the list are measured too: the sound comes out
    w.look();
    let s = w.look().seen.clone().expect("no readings");
    let c = circuit_engine::circuit::Circuit::build(&blocks::spec("acid_bassline").unwrap(), &Default::default()).unwrap();
    let out = s.nodes[c.nodes().iter().position(|n| n == "out").unwrap()];
    assert!(out[1] - out[0] > 0.01, "{out:?}");
}

/// What one note does to the board: (envelope to 10 % s, attack s, release s, start and resting cutoff current, volume current,
/// time for it to halve, kick length, output rms, share of the output above 800 Hz, resonance peak against the fundamental)
struct Effect { decay: f64, attack: f64, release: f64, start: f64, rest: f64, volume: f64, half: f64, kick: f64, rms: f64, bass: f64, highs: f64, ring: f64, square: f64, wide: f64 }

fn effect(change: &[(&str, f64)], accent: f64, long: bool, set: &[(&str, f64)]) -> Effect {
    let mut spec = blocks::spec("acid_bassline").unwrap();
    let bom = change.iter().map(|(r, k)| (r.to_string(), format!("{:e}", k * circuit_engine::circuit::expr::value(&spec.parts.iter().find(|p| p.id == *r).unwrap().value).unwrap()))).collect();
    for (k, v) in [("cutoff", 0.45), ("resonance", 0.6), ("env_mod", 0.5), ("decay", 0.4), ("accent", 0.7)].iter().chain(set) {
        spec.knobs.iter_mut().find(|o| o.id == *k).unwrap().default = *v;
    }
    let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
    use circuit_engine::block::Block;
    let sr = 96e3;
    c.prepare(sr);
    c.reset();
    let at = |n: &str| c.nodes().iter().position(|o| o == n).unwrap();
    let [env, trig, e12, c11, abc, abc2, out, e19, sq] = ["env", "trig", "e12", "c11", "abc", "abc2", "out", "e19", "sq"].map(at);
    let knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
    let (on, off, end) = if long { (0.02, 9.0, 2.2) } else { (0.02, 0.5, 0.62) };
    let mut rec: [Vec<f64>; 7] = Default::default(); // env, kick, cutoff current, volume current, out, filter out, square
    let mut o = [0.0];
    for n in 0..(end * sr) as usize {
        let t = n as f64 / sr;
        c.eval(&[10.0 * (t * 65.4).fract() - 5.0, if t > on && t < off { 5.0 } else { 0.0 }, accent], &knobs, &mut o);
        c.commit();
        let v = c.taps();
        for (r, x) in rec.iter_mut().zip([v[env], v[trig], (v[e12] - v[c11]) / 2200.0, (v[abc] - v[abc2]) / 100.0, v[out], v[e19], v[sq]]) { r.push(x) }
    }
    let i = |t: f64| (t * sr) as usize;
    let top = |v: &[f64]| v.iter().enumerate().fold((0, f64::MIN), |m, (n, x)| if *x > m.1 { (n, *x) } else { m });
    let below = |v: &[f64], from: usize, x: f64| v[from..].iter().position(|y| *y < x).map_or(f64::NAN, |n| n as f64 / sr);
    let part = |v: &[f64], f: f64| { // strength at one frequency over 20 whole periods
        let s = &v[i(0.15)..i(0.15) + (20.0 * sr / 65.4) as usize];
        let (a, b) = s.iter().enumerate().fold((0.0, 0.0), |m, (n, x)| { let p = std::f64::consts::TAU * f * n as f64 / sr; (m.0 + x * p.cos(), m.1 + x * p.sin()) });
        (a * a + b * b).sqrt()
    };
    let [e, k, cut, vol, y, z, s] = &rec;
    let (ei, ev) = top(e);
    let (vi, vv) = top(&vol[..i(0.15)]);
    let steady = &y[i(0.1)..i(0.4)];
    let harmonics = |v: &[f64], from: usize, to: usize| (from..to).map(|h| part(v, 65.4 * h as f64).powi(2)).sum::<f64>().sqrt();
    let (lo, hi) = s[i(0.3)..i(0.45)].iter().fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x), m.1.max(*x)));
    Effect {
        decay: below(e, ei, 0.1 * ev), attack: vol.iter().position(|x| *x > 0.9 * vv).unwrap() as f64 / sr - on, release: below(vol, i(off.min(end - 0.01)), 0.1 * vol[i(off.min(end - 0.01)) - 5]),
        start: top(&cut[i(0.02)..i(0.05)]).1, rest: top(&cut[i(0.48)..i(0.49)]).1, volume: vv, half: below(vol, vi, 0.5 * vv), kick: k.iter().filter(|x| **x > 1.0).count() as f64 / sr,
        rms: (steady.iter().map(|x| x * x).sum::<f64>() / steady.len() as f64).sqrt(), bass: part(y, 65.4), highs: harmonics(y, 13, 40) / harmonics(y, 1, 40),
        ring: harmonics(z, 3, 12) / part(z, 65.4), square: hi - lo, wide: s[i(0.3)..i(0.45)].iter().filter(|x| **x > (lo + hi) / 2.0).count() as f64 / (0.15 * sr),
    }
}

/// Every suggestion and every time on the drawing, measured on the circuit.
#[test]
fn what_the_hints_promise_is_true() {
    type Look = fn(&Effect) -> f64;
    // parts, factor, accent, long note, other knobs; then what must change by how much
    type Claim = (&'static str, f64, f64, bool, &'static [(&'static str, f64)], &'static [(&'static str, Look, f64, f64)]);
    let claims: [Claim; 20] = [
        ("C11", 0.1, 0.0, false, &[], &[("wide", |e| e.wide, 1.2, 1.6), ("level", |e| e.square, 0.4, 0.8)]),
        ("R45", 0.5, 0.0, false, &[], &[("wide", |e| e.wide, 1.15, 1.5), ("level", |e| e.square, 1.1, 1.5)]),
        ("R62", 0.5, 0.0, false, &[], &[("rms", |e| e.rms, 1.6, 2.0)]),
        ("C18 C19 C24 C26", 2.0, 0.0, false, &[], &[("highs", |e| e.highs, 0.0, 0.5)]),
        ("C18", 2.0, 0.0, false, &[], &[("highs", |e| e.highs, 0.4, 0.85)]),
        ("R110", 0.5, 0.0, false, &[("resonance", 1.0)], &[("rms", |e| e.rms, 0.5, 0.95), ("ring", |e| e.ring, 0.0, 0.85)]),
        ("R97", 0.5, 0.0, false, &[("resonance", 1.0)], &[("ring", |e| e.ring, 1.15, 9.0)]),
        ("R97", 2.0, 0.0, false, &[("resonance", 1.0)], &[("ring", |e| e.ring, 0.0, 0.85), ("rms", |e| e.rms, 1.1, 2.5)]),
        ("TM3", 0.5, 0.0, false, &[], &[("start", |e| e.start, 1.65, 1.85), ("rest", |e| e.rest, 1.65, 1.85)]),
        ("R71", 2.0, 0.0, false, &[], &[("start", |e| e.start, 1.3, 1.9), ("rest", |e| e.rest, 0.6, 0.95)]),
        ("C72", 2.0, 0.0, false, &[], &[("attack", |e| e.attack, 1.7, 2.3), ("release", |e| e.release, 1.3, 2.2)]),
        ("C54", 2.0, 0.0, false, &[], &[("kick", |e| e.kick, 1.8, 2.2)]),
        ("C62", 2.0, 0.0, true, &[], &[("decay", |e| e.decay, 1.9, 2.1)]),
        ("R138", 2.0, 1.0, false, &[], &[("accented decay", |e| e.decay, 1.7, 2.1)]),
        ("R63", 0.5, 0.0, false, &[], &[("start", |e| e.start, 1.4, 1.7), ("rest", |e| e.rest, 0.6, 0.95)]),
        ("C42", 2.0, 0.0, true, &[], &[("half", |e| e.half, 1.85, 2.15)]),
        ("R131", 0.5, 0.0, false, &[], &[("rms", |e| e.rms, 1.8, 2.1)]),
        ("R72", 0.5, 1.0, false, &[], &[("accent start", |e| e.start, 1.1, 1.5)]),
        ("R119", 0.5, 1.0, false, &[], &[("accent volume", |e| e.volume, 1.15, 1.5)]),
        ("C22", 4.7, 0.0, false, &[], &[("bass", |e| e.bass, 1.2, 2.0), ("rms", |e| e.rms, 1.15, 2.0)]),
    ];
    let more: [Claim; 1] = [("R121", 0.5, 0.0, false, &[], &[("rms", |e| e.rms, 1.15, 1.6), ("highs", |e| e.highs, 1.05, 1.5)])];
    let zones = || schematic::drawings("acid_bassline").iter().flat_map(|p| &p.zones);
    let offered: Vec<(String, f64)> = zones().flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    let checked: Vec<(String, f64)> = claims.iter().chain(&more).map(|c| (c.0.to_string(), c.1)).collect();
    assert!(offered.iter().all(|o| checked.contains(o)) && offered.len() == checked.len(), "offered {offered:?}, checked {checked:?}");
    let all: Vec<&Claim> = claims.iter().chain(&more).collect();
    let wrong: Vec<String> = std::thread::scope(|s| all.chunks(4).map(|some| s.spawn(move || some.iter().flat_map(|(parts, k, acc, long, set, looks)| {
        let change: Vec<(&str, f64)> = parts.split(' ').map(|p| (p, *k)).collect();
        let (a, b) = (effect(&[], *acc, *long, set), effect(&change, *acc, *long, set));
        looks.iter().filter_map(|(what, f, lo, hi)| {
            let r = f(&b) / f(&a);
            println!("{parts} x{k}: {what} x{r:.2}");
            (!(lo..=hi).contains(&&r)).then(|| format!("{parts} x{k}: {what} x{r:.2}, expected {lo} to {hi}"))
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
    assert!(wrong.is_empty(), "{wrong:#?}");
    // the times
    let spec = blocks::spec("acid_bassline").unwrap();
    let time = |label: &str, decay: f64| {
        let knobs: Vec<f64> = spec.knobs.iter().map(|k| if k.id == "decay" { decay } else { k.default }).collect();
        zones().flat_map(|z| &z.times).find(|t| t.label.starts_with(label)).unwrap().work_out(&spec, &Default::default(), &knobs).unwrap()
    };
    let near = |what: &str, said: f64, real: f64| { println!("{what}: says {said:.3} s, is {real:.3} s"); assert!((said / real - 1.0).abs() < 0.15, "{what}: says {said}, is {real}") };
    let (plain, slow, hit) = (effect(&[], 0.0, true, &[]), effect(&[], 0.0, true, &[("decay", 0.8)]), effect(&[], 1.0, false, &[]));
    near("decay at 0.4", time("to 10", 0.4), plain.decay);
    near("decay at 0.8", time("to 10", 0.8), slow.decay);
    near("accented decay", time("accented", 0.4), hit.decay);
    near("held note", time("held", 0.4), plain.half);
    assert_eq!(zones().map(|z| z.times.len()).sum::<usize>(), 3);
    let (flat, deep) = (effect(&[], 0.0, false, &[("env_mod", 0.0)]), effect(&[], 0.0, false, &[("env_mod", 1.0)]));
    assert!(deep.rest < 0.95 * flat.rest && deep.start > flat.start, "R61 lowers the resting cutoff: {} {}", deep.rest, flat.rest);
}

/// The same for the ARP filter's drawing: (pitch, volts) of its whistle, and its gain.
#[test]
fn what_the_arp_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    let spec = blocks::spec("paired_ladder").unwrap();
    let run = |parts: &str, k: f64, knobs: &[(&str, f64)], cv: f64, seconds: f64, input: &dyn Fn(f64) -> f64| {
        let bom = parts.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * k))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0];
        (0..(seconds * SR) as usize).map(|i| { c.eval(&[input(i as f64 / SR), 0.0, 0.0, cv, 0.0], &k, &mut o); c.commit(); o[0] }).collect::<Vec<f64>>()
    };
    const SR: f64 = 192e3;
    let whistle = |parts: &str, k: f64, cv: f64| {
        let y = run(parts, k, &[("resonance", 1.0)], cv, 0.12, &|t| if t < 1e-3 { 1.0 } else { 0.0 });
        let y = &y[y.len() / 2..];
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).collect();
        let hz = if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) as f64 } else { 0.0 };
        (hz, y.iter().fold(0.0f64, |m, v| m.max(v.abs())))
    };
    let bass = |parts: &str, k: f64, resonance: f64| {
        let y = run(parts, k, &[("resonance", resonance)], 0.0, 0.1, &|t| 0.5 * (2.0 * std::f64::consts::PI * 100.0 * t).sin());
        y[y.len() / 2..].iter().fold(0.0f64, |m, v| m.max(v.abs())) / 0.5
    };
    let (plain, up) = (whistle("", 1.0, 0.0), whistle("", 1.0, 1.0));
    let measured = [
        ("C3 C4 C5 C6", 2.0, whistle("C3 C4 C5 C6", 2.0, 0.0).0 / plain.0, 0.49, 0.53),
        ("C3", 2.0, whistle("C3", 2.0, 0.0).1, 0.0, 0.05),
        ("R44", 2.0, whistle("R44", 2.0, 0.0).1, 0.0, 0.05),
        ("R41", 0.56, bass("R41", 0.56, 0.4) / bass("", 1.0, 0.4), 0.54, 0.58),
        ("R43", 4.7, (bass("R43", 4.7, 0.8) / bass("R43", 4.7, 0.0)) / (bass("", 1.0, 0.8) / bass("", 1.0, 0.0)), 0.2, 0.7),
        ("R31", 2.0, (whistle("R31", 2.0, 1.0).0 / whistle("R31", 2.0, 0.0).0).log2() / (up.0 / plain.0).log2(), 0.45, 0.55),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("paired_ladder").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("whistle {plain:?}, with 1 V into CV 1 {up:?}; {measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!((0.8..1.2).contains(&(up.0 / plain.0).log2()), "one volt is about an octave");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The ARP 2600's amplifier: loudness and third harmonic of a wave of 5 V, with its three ways of opening it.
#[test]
fn what_the_arp2600_vca_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 96e3;
    let spec = blocks::spec("arp2600_vca").unwrap();
    // frequency, volts at the jacks lin and exp, knobs, a part and how many times its value
    let run = |hz: f64, lin: f64, exp: f64, knobs: &[(&str, f64)], (name, factor): (&str, f64)| {
        let bom = spec.parts.iter().filter(|p| p.id == name).map(|p| (p.id.clone(), format!("{:e}", expr::value(&p.value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let (mut o, mut sums) = ([0.0], [0.0; 4]);
        for i in 0..(0.3 * SR) as usize {
            let w = std::f64::consts::TAU * hz * i as f64 / SR;
            c.eval(&[5.0 * w.sin(), 0.0, lin, exp], &k, &mut o);
            c.commit();
            if i as f64 >= 0.2 * SR {
                [w.sin(), w.cos(), (3.0 * w).sin(), (3.0 * w).cos()].iter().zip(&mut sums).for_each(|(s, x)| *x += s * o[0] / (0.05 * SR));
            }
        }
        (sums[0].hypot(sums[1]), sums[2].hypot(sums[3]) / sums[0].hypot(sums[1]))
    };
    let (none, open) = (("", 1.0), [("exp_amount", 1.0)]);
    let (full, half, shut, knob) = (run(200.0, 10.0, 0.0, &[], none), run(200.0, 5.0, 0.0, &[], none), run(200.0, 0.0, 0.0, &[], none), run(200.0, 0.0, 0.0, &[("gain", 1.0)], none));
    let (exp4, exp10, exp06) = (run(200.0, 0.0, 4.0, &open, none), run(200.0, 0.0, 10.0, &open, none), run(200.0, 0.0, 10.0, &[("exp_amount", 0.6)], none));
    println!("full {full:?} half {half:?} shut {shut:?} knob {knob:?} exp 4 V {exp4:?} 10 V {exp10:?}, slider at 0.6 {exp06:?}");
    assert!((4.7..5.4).contains(&full.0) && full.1 < 0.005 && (0.47..0.53).contains(&(half.0 / full.0)) && shut.0 < 2e-3 && (0.95..1.05).contains(&(knob.0 / full.0)));
    assert!((3.5..5.5).contains(&exp4.0) && (3.5..7.5).contains(&exp06.0) && exp10.0 > 10.0);
    let measured = [
        ("R13", 2.0, run(200.0, 10.0, 0.0, &[], ("R13", 2.0)).0 / full.0, 0.45, 0.55),
        ("R4", 0.5, run(200.0, 0.0, 4.0, &open, ("R4", 0.5)).0 / exp4.0, 0.3, 0.5),
        ("R189", 0.2, run(200.0, 10.0, 0.0, &[], ("R189", 0.2)).1 / full.1, 10.0, 100.0),
        ("C5", 10.0, run(3000.0, 10.0, 0.0, &[], ("C5", 10.0)).0 / full.0, 0.6, 0.75),
    ];
    println!("{measured:?}");
    let offered: Vec<(String, f64)> = schematic::drawings("arp2600_vca").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    assert!(offered.iter().all(|o| measured.iter().any(|m| (m.0, m.1) == (o.0.as_str(), o.1))) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The vintage VCA: loudness and third harmonic of a 200 Hz wave, with the envelope at 5 V.
#[test]
fn what_the_vintage_vca_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 96e3;
    let spec = blocks::spec("vintage_vca").unwrap();
    let run = |volts: f64, env: f64, gain: f64, (name, factor): (&str, f64)| {
        let bom = spec.parts.iter().filter(|p| p.id == name).map(|p| (p.id.clone(), format!("{:e}", expr::value(&p.value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let (mut o, mut sums) = ([0.0], [0.0; 4]);
        for i in 0..(0.5 * SR) as usize {
            let w = std::f64::consts::TAU * 200.0 * i as f64 / SR;
            c.eval(&[volts * w.sin(), env, 0.0], &[gain, 1.0], &mut o);
            c.commit();
            if i as f64 >= 0.4 * SR {
                [w.sin(), w.cos(), (3.0 * w).sin(), (3.0 * w).cos()].iter().zip(&mut sums).for_each(|(s, x)| *x += s * o[0] / (0.05 * SR));
            }
        }
        (sums[0].hypot(sums[1]), sums[2].hypot(sums[3]) / sums[0].hypot(sums[1]))
    };
    let none = ("", 1.0);
    let (usual, half, soft, shut, knob) = (run(5.0, 5.0, 0.0, none), run(5.0, 2.5, 0.0, none), run(0.5, 5.0, 0.0, none), run(5.0, 0.0, 0.0, none), run(5.0, 0.0, 1.0, none));
    println!("usual {usual:?} half {half:?} soft {soft:?} shut {shut:?} knob {knob:?}");
    assert!((4.5..5.0).contains(&usual.0) && (0.48..0.54).contains(&(half.0 / usual.0)) && shut.0 < 1e-3 && (0.85..1.0).contains(&(knob.0 / usual.0)));
    assert!((0.015..0.03).contains(&usual.1) && soft.1 < 0.001, "not rounded as promised");
    let (less, more) = (run(5.0, 5.0, 0.0, ("R10", 0.5)), run(5.0, 5.0, 0.0, ("R1", 0.3)));
    let measured = [("R10", 0.5, less.0 / usual.0, 0.45, 0.56), ("R1", 0.3, more.1 / usual.1, 4.0, 9.0)];
    assert!(more.0 > 1.8 * usual.0);
    let offered: Vec<(String, f64)> = schematic::drawings("vintage_vca").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| (m.0, m.1) == (o.0.as_str(), o.1))) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The SH-101's envelope, and its slow oscillator with the noise.
#[test]
fn what_the_sh101_modulators_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 96e3;
    let run = |kind: &str, seconds: f64, jacks: &dyn Fn(f64) -> [f64; 2], knobs: &[(&str, f64)], (names, factor): (&str, f64)| -> Vec<Vec<f64>> {
        let spec = blocks::spec(kind).unwrap();
        let bom = names.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = vec![0.0; spec.outputs.len()];
        (0..(seconds * SR) as usize).map(|i| { c.eval(&jacks(i as f64 / SR)[..spec.inputs.len()], &k, &mut o); c.commit(); o.clone() }).collect()
    };
    let none = ("", 1.0);
    // a key held from 10 ms to 2.01 s, again (for the memory) from 2.3 s on: height of the top, when it is reached, time to a tenth above
    // the sustain level, level held, time to a tenth after the key goes up, height of the second top
    let note = |knobs: &[(&str, f64)], p| {
        let y: Vec<f64> = run("sh101_env", 2.8, &|t| [if (0.01..2.01).contains(&t) || t > 2.3 { 5.0 } else { 0.0 }, 0.0], knobs, p).iter().map(|o| o[0]).collect();
        let at = |t: f64| (t * SR) as usize;
        let held = &y[at(0.01)..at(2.01)];
        let (when, top) = held.iter().enumerate().fold((0, 0.0), |m, (i, v)| if *v > m.1 { (i, *v) } else { m });
        let level = held[held.len() - 1];
        let fall = held[when..].iter().position(|v| *v <= level + 0.1 * (top - level)).unwrap();
        let end = y[at(2.01)..].iter().position(|v| *v < 0.1 * level).unwrap_or(0);
        (top, when as f64 / SR, fall as f64 / SR, level, end as f64 / SR, y[at(2.3)..].iter().copied().fold(0.0, f64::max))
    };
    let within = |x: f64, want: f64| (x / want - 1.0).abs() < 0.25;
    let set = |a, d, s, r| [("attack", a), ("decay", d), ("sustain", s), ("release", r)];
    let quick = note(&set(0.0, 0.0, 0.5, 0.0), none);
    let usual = note(&set(0.05, 0.4, 0.5, 0.1), none);
    let slow = note(&set(0.2, 0.2, 1.0, 0.1), none);
    println!("envelope: {quick:?} {usual:?} {slow:?}");
    assert!(within(quick.1, 1e-3) && within(quick.2, 2e-3) && within(quick.4, 3e-3));
    assert!(within(usual.1, 13e-3) && within(usual.2, 0.6) && within(usual.4, 0.08) && within(usual.3, 2.5));
    assert!(within(slow.1, 0.07) && slow.3 > 4.8);
    assert!([quick, usual, slow].iter().all(|n| (4.9..5.1).contains(&n.0) && (4.9..5.1).contains(&n.5)), "a top missed");
    // jumps of "mod", turns a second, and the noise: loudness and how much of it is above some 5 kHz
    let turns = |knobs: &[(&str, f64)], seconds: f64, p| {
        let y: Vec<f64> = run("sh101_lfo", seconds, &|_| [0.0; 2], knobs, p).iter().map(|o| o[1]).collect();
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).collect();
        assert!(ups.len() > 1, "{knobs:?} {p:?}: {:?}", y.iter().step_by(y.len() / 12).collect::<Vec<_>>());
        SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) as f64
    };
    let speeds = [turns(&[], 2.0, none), turns(&[("rate", 1.0)], 0.5, none), turns(&[("rate", 1.0), ("speed", 2.0)], 0.1, none), turns(&[("rate", 0.6), ("speed", 1.0)], 2.0, none)];
    println!("turns a second: {speeds:?}");
    assert!(within(speeds[0], 5.4) && within(speeds[1], 37.0) && within(speeds[2], 1000.0) && within(speeds[3], 5.4 / 2.25));
    let held = run("sh101_lfo", 1.0, &|t| [if t > 0.5 { 5.0 } else { 0.0 }, 0.0], &[], none);
    assert!(held[(0.8 * SR) as usize..].iter().all(|o| o[1] < -4.0), "not held at the bottom");
    let steps = run("sh101_lfo", 1.0, &|_| [0.0; 2], &[("rate", 1.0), ("wave", 2.0)], none);
    let level: Vec<f64> = steps[1000..].iter().step_by(480).map(|o| o[3]).collect(); // looked at every 5 ms, five times a turn
    let jumps = level.windows(2).filter(|w| (w[1] - w[0]).abs() > 0.02).count();
    assert!((30..=38).contains(&jumps) && steps.iter().all(|o| o[3].abs() <= 5.1), "{jumps} random steps");
    let hiss = |p| {
        let y: Vec<f64> = run("sh101_lfo", 1.0, &|_| [0.0; 2], &[], p)[4800..].iter().map(|o| o[4]).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let rms = (y.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt();
        (rms, (y.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f64>() / y.len() as f64).sqrt() / rms)
    };
    let start = run("sh101_lfo", 0.3, &|_| [0.0; 2], &[], none);
    let most = start.iter().map(|o| o[4].abs()).fold(0.0, f64::max);
    assert!(start[960][1] != start[1920][1] && (start[960][1] - start[1920][1]).abs() > 0.02 && most < 12.0, "no turning at the start, or a thump: {most} V");
    let (rush, twice) = (hiss(none), note(&set(0.05, 0.4, 0.5, 0.1), ("C59", 2.0)));
    println!("noise {rush:?}; C59 twice: {twice:?}");
    assert!((0.8..3.5).contains(&rush.0), "noise {rush:?}");
    assert!(within(twice.1, 2.0 * usual.1) && within(twice.2, 2.0 * usual.2));
    let measured = [
        ("sh101_env", "C59", 2.0, twice.4 / usual.4, 1.8, 2.2),
        ("sh101_env", "R158", 2.0, note(&set(0.05, 0.4, 0.0, 0.1), ("R158", 2.0)).0 / usual.0, 0.62, 0.72),
        ("sh101_lfo", "C9", 2.0, turns(&[], 2.0, ("C9", 2.0)) / speeds[0], 0.48, 0.52),
        ("sh101_lfo", "C31", 0.2, hiss(("C31", 0.2)).1 / rush.1, 1.3, 9.0),
        ("sh101_lfo", "R88", 2.0, hiss(("R88", 2.0)).0 / rush.0, 0.4, 0.65),
    ];
    let offered: Vec<(&str, String, f64)> = ["sh101_env", "sh101_lfo"].iter().flat_map(|k| schematic::drawings(k).iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (*k, t.parts.join(" "), t.times))).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| (m.0, m.1, m.2) == (o.0, &o.1, o.2))) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.4..=m.5).contains(&m.3)), "{measured:?}");
}

/// The ARP 2600's oscillator.
#[test]
fn what_the_arp2600_oscillators_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 192e3;
    // of output `wave` (sawtooth, pulse, triangle, sine): pitch, lowest, highest, and how much of the time it is in the upper half
    let run = |wave: usize, jacks: [f64; 5], knobs: &[(&str, f64)], (names, factor): (&str, f64)| {
        let spec = blocks::spec("arp2600_vco").unwrap();
        let bom = names.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0; 4];
        let y: Vec<f64> = (0..(0.15 * SR) as usize).map(|_| { c.eval(&jacks, &k, &mut o); c.commit(); o[wave] }).skip((0.05 * SR) as usize).collect();
        assert_eq!(c.failures(), 0);
        let (low, high) = (y.iter().copied().fold(f64::MAX, f64::min), y.iter().copied().fold(f64::MIN, f64::max));
        let middle = 0.5 * (low + high);
        let ups: Vec<(usize, f64)> = (1..y.len()).filter(|i| y[i - 1] < middle && y[*i] >= middle).map(|i| (i, i as f64 - (y[i] - middle) / (y[i] - y[i - 1]))).collect();
        let (first, last) = (ups[0], ups[ups.len() - 1]);
        (SR * (ups.len() as f64 - 1.0) / (last.1 - first.1), low, high, y[first.0..last.0].iter().filter(|v| **v > middle).count() as f64 / (last.0 - first.0) as f64)
    };
    let none = ("", 1.0);
    let note = |volts: f64, p| run(0, [volts, 0.0, 0.0, 0.0, 0.0], &[], p).0;
    let semis = |a: f64, b: f64| 12.0 * (a / b).log2();
    for v in 0..7 {
        let off = 100.0 * semis(note(v as f64, none), 55.0 * (v as f64).exp2());
        assert!(off.abs() < 2.0, "{v} V: {off:+.2} cents");
    }
    let plain = note(2.0, none);
    let moves = |jack: usize, knobs: &[(&str, f64)], p| { let mut j = [2.0, 0.0, 0.0, 0.0, 0.0]; j[jack] = 1.0; semis(run(0, j, knobs, p).0, note(2.0, p)) };
    let jacks = [1, 2, 3].map(|j| moves(j, &[], none));
    let turned = |knobs: &[(&str, f64)]| semis(run(0, [2.0, 0.0, 0.0, 0.0, 0.0], knobs, none).0, plain);
    let fine = [turned(&[("fine", 0.0)]), turned(&[("fine", 1.0)])];
    let freq = turned(&[("freq", 1.0)]) - turned(&[("freq", 0.0)]);
    let width = |w: f64, volts: f64, p| run(1, [2.0, 0.0, 0.0, 0.0, volts], &[("width", w)], p).3;
    let widths = [0.0, 0.35, 0.48, 1.0].map(|w| width(w, 0.0, none));
    let by_jack = width(0.35, 1.0, none) - widths[1];
    println!("one volt at the jacks {jacks:?} semitones, fine {fine:?}, freq {freq}, widths {widths:?}, one volt more {by_jack}");
    let ends = |wave, p| { let s = run(wave, [2.0, 0.0, 0.0, 0.0, 0.0], &[], p); (s.1, s.2) };
    println!("saw {:?} pulse {:?} triangle {:?} sine {:?}", ends(0, none), ends(1, none), ends(2, none), ends(3, none));
    let size = |wave, p| { let e = ends(wave, p); e.1 - e.0 };
    let track = |p| semis(note(3.0, p), note(1.0, p)) / 24.0;
    let tri = ends(2, ("R126", 0.5));
    println!("smaller R126 {tri:?}");
    let measured = [
        ("R72", 2.0, track(("R72", 2.0)), 0.48, 0.52),
        ("R74", 0.5, moves(1, &[], ("R74", 0.5)) / jacks[0], 1.9, 2.1),
        ("R4", 1.1, 12.0 * track(("R4", 1.1)), 12.8, 13.4),
        ("C1", 2.0, note(2.0, ("C1", 2.0)) / plain, 0.49, 0.52),
        ("R7", 100.0, semis(note(7.0, ("R7", 100.0)), note(2.0, ("R7", 100.0))) - 60.0, -0.3, -0.2),
        ("R22", 0.5, size(0, ("R22", 0.5)) / size(0, none), 0.45, 0.55),
        ("R20", 0.9, ends(0, ("R20", 0.9)).0 - ends(0, none).0, 1.0, 2.5),
        ("R111", 1.3, width(0.35, 0.0, ("R111", 1.3)) - widths[1], 0.05, 0.3),
        ("R118", 0.5, size(1, ("R118", 0.5)) / size(1, none), 0.8, 0.87),
        ("R126", 0.5, size(2, ("R126", 0.5)) / size(2, none), 0.57, 0.64),
        ("R121", 3.0, size(3, ("R121", 3.0)) / size(3, none), 0.2, 0.7),
        ("R128", 0.5, size(3, ("R128", 0.5)) / size(3, none), 0.48, 0.52),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("arp2600_vco").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
    assert!((0.5 * (tri.0 + tri.1)).abs() > 0.5, "{tri:?}");
}

/// The SH-101's oscillator.
#[test]
fn what_the_sh101_oscillators_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 192e3;
    // of output `wave`: pitch, lowest, highest, and how much of the time it is in the upper half
    let run = |wave: usize, jacks: [f64; 3], knobs: &[(&str, f64)], (names, factor): (&str, f64)| {
        let spec = blocks::spec("sh101_vco").unwrap();
        let bom = names.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0; 3];
        let y: Vec<f64> = (0..(0.15 * SR) as usize).map(|_| { c.eval(&jacks, &k, &mut o); c.commit(); o[wave] }).skip((0.05 * SR) as usize).collect();
        let (low, high) = (y.iter().copied().fold(f64::MAX, f64::min), y.iter().copied().fold(f64::MIN, f64::max));
        let middle = 0.5 * (low + high);
        let ups: Vec<(usize, f64)> = (1..y.len()).filter(|i| y[i - 1] < middle && y[*i] >= middle).map(|i| (i, i as f64 - (y[i] - middle) / (y[i] - y[i - 1]))).collect();
        let (first, last) = (ups[0], ups[ups.len() - 1]);
        (SR * (ups.len() as f64 - 1.0) / (last.1 - first.1), low, high, y[first.0..last.0].iter().filter(|v| **v > middle).count() as f64 / (last.0 - first.0) as f64)
    };
    let none = ("", 1.0);
    let note = |volts: f64, knobs: &[(&str, f64)], p| run(1, [volts, 0.0, 0.0], knobs, p).0;
    let semis = |a: f64, b: f64| 12.0 * (a / b).log2();
    for (v, range) in [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (1.0, 2.0), (0.0, 3.0)] {
        let off = 100.0 * semis(note(v, &[("range", range)], none), 55.0 * (v + range).exp2());
        assert!(off.abs() < 2.0, "{v} V, range {range}: {off:+.2} cents");
    }
    let tunes = |p| semis(note(2.0, &[("tune", 1.0)], p), note(2.0, &[("tune", 0.0)], p));
    let shakes = |much: f64| semis(run(1, [2.0, 1.0, 0.0], &[("vibrato", much)], none).0, note(2.0, &[], none));
    let width = |jacks, knobs: &[(&str, f64)], p| run(1, jacks, knobs, p).3;
    let by = |w: f64, p| width([2.0, 0.0, 0.0], &[("width", w)], p);
    let (tune, half, full) = (tunes(none), shakes(0.5), shakes(1.0));
    println!("tuning knob {tune}, vibrato {half} {full} semitones; width {} {}", by(0.0, none), by(1.0, none));
    assert!((1.2..1.4).contains(&tune) && (-0.5..-0.4).contains(&half) && (-5.1..-4.5).contains(&full));
    assert!((0.495..0.505).contains(&by(0.0, none)) && (0.02..0.04).contains(&by(1.0, none)));
    for from in [0.0, 2.0] { // both move it, and with the slider down neither does
        let at = |w, v| width([2.0, v, v], &[("width_from", from), ("width", w)], none);
        let low = if from == 0.0 { -5.0 } else { 0.0 }; // the slow oscillator swings both ways, the envelope only up
        assert!((at(0.0, 5.0) - 0.5).abs() < 0.01 && at(1.0, low) - at(1.0, 5.0) > 0.1, "width from {from}: {} {}", at(1.0, low), at(1.0, 5.0));
    }
    let plain = note(2.0, &[], none);
    for (wave, below, up) in [(0.0, 2.0, 0.5), (1.0, 4.0, 0.5), (2.0, 4.0, 0.75)] {
        let s = run(2, [2.0, 0.0, 0.0], &[("sub_wave", wave)], none);
        assert!((plain / s.0 / below - 1.0).abs() < 1e-3 && (s.3 - up).abs() < 0.01, "sub-oscillator {wave}: {s:?}");
    }
    let track = |p| semis(note(3.0, &[], p), note(1.0, &[], p)) / 2.0;
    let size = |p| { let s = run(1, [2.0, 0.0, 0.0], &[], p); s.2 - s.1 };
    let wider = [by(0.0, ("R94", 0.8)), by(1.0, ("R94", 0.8))];
    assert!(wider[0] > 0.52, "{wider:?}");
    let measured = [
        ("R104", 2.0, track(("R104", 2.0)) / 12.0, 0.49, 0.51),
        ("R90", 0.2, tunes(("R90", 0.2)) / tune, 4.8, 5.1),
        ("R106", 1.1, track(("R106", 1.1)), 12.8, 13.3),
        ("C41", 2.0, note(2.0, &[], ("C41", 2.0)) / plain, 0.49, 0.51),
        ("R94", 0.8, wider[1], 0.08, 0.2),
        ("R92", 2.0, size(("R92", 2.0)) / size(none), 0.8, 0.88),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("sh101_vco").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The balanced tube amplifier: loudness, distortion and thump.
#[test]
fn what_the_balanced_tube_amplifiers_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 96e3;
    let spec = blocks::spec("tube_vca").unwrap();
    let play = |volts: f64, env: &dyn Fn(f64) -> f64, knobs: &[(&str, f64)], (name, factor): (&str, f64), node: Option<&str>| -> Vec<f64> {
        let bom = spec.parts.iter().filter(|p| p.id == name).map(|p| (p.id.clone(), format!("{:e}", expr::value(&p.value).unwrap() * factor))).collect();
        let mut spec = spec.clone();
        if let Some(n) = node { spec.outputs[0].id = n.into() } // look at an inner node instead
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0];
        let y = (0..(0.6 * SR) as usize).map(|i| {
            let t = i as f64 / SR;
            c.eval(&[volts * (std::f64::consts::TAU * 200.0 * t).sin(), env(t), 0.0], &k, &mut o);
            c.commit();
            o[0]
        }).collect();
        assert_eq!(c.failures(), 0);
        y
    };
    // size of the first three harmonics at the end
    let tones = |y: &[f64]| [1.0, 2.0, 3.0].map(|h| {
        let n = (0.1 * SR) as usize;
        let (s, c) = y[y.len() - n..].iter().enumerate().fold((0.0, 0.0), |(s, c), (i, v)| { let w = std::f64::consts::TAU * 200.0 * h * i as f64 / SR; (s + v * w.sin(), c + v * w.cos()) });
        2.0 * s.hypot(c) / n as f64
    });
    let none = ("", 1.0);
    let at = |volts: f64, knobs: &[(&str, f64)], part| tones(&play(5.0, &|_| volts, knobs, part, None));
    let (usual, half, shut, knob) = (at(5.0, &[], none), at(2.5, &[], none), at(0.0, &[], none), at(0.0, &[("gain", 1.0)], none));
    println!("usual {usual:?} half {half:?} shut {shut:?} knob {knob:?}");
    assert!((3.5..5.0).contains(&usual[0]) && (0.3..0.5).contains(&(half[0] / usual[0])) && shut[0] < 1e-3 * usual[0] && (knob[0] / usual[0] - 1.0).abs() < 0.01);
    // rounder when loud, and more so while half open
    let third = |volts, level| { let t = at(volts, &[("level", level)], none); t[2] / t[0] };
    println!("third harmonic: {:.4} {:.4}, half open {:.4} {:.4}", third(5.0, 0.3), third(5.0, 1.0), third(2.0, 0.3), third(2.0, 1.0));
    assert!(third(5.0, 1.0) > 0.01 && third(5.0, 0.3) < 0.001 && third(2.0, 0.7) > 1.5 * third(5.0, 0.7));
    let key = |t: f64| if t > 0.2 { 5.0 * ((t - 0.2) / 0.002).min(1.0) } else { 0.0 };
    let span = |y: &[f64]| y[(0.1 * SR) as usize..].iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let thump = |knobs: &[(&str, f64)], part| { let (a, b) = span(&play(0.0, &key, knobs, part, None)); b - a };
    let (still, turned, plate) = (thump(&[], none), thump(&[("balance", 0.0)], none), span(&play(0.0, &key, &[], none, Some("pa2"))));
    println!("thump {still:.4} V, turned away {turned:.3} V; the plate falls by {:.1} V", plate.1 - plate.0);
    assert!(still < 0.05 && turned > 2.0 && (40.0..60.0).contains(&(plate.1 - plate.0)));
    let gone = at(2.0, &[], ("R15", 0.01));
    let two = at(2.0, &[], none);
    let measured = [("R15", 0.01, (gone[1] / gone[0]) / (two[1] / two[0]), 3.0, 50.0), ("R9a", 0.8, thump(&[], ("R9a", 0.8)) / still, 30.0, 1000.0)];
    let offered: Vec<(String, f64)> = schematic::drawings("tube_vca").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| (m.0, m.1) == (o.0.as_str(), o.1))) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The ARP 2600's two envelopes: the times their knobs promise, and what their pages say about their parts.
#[test]
fn what_the_arp2600_envelopes_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 96e3;
    let spec = blocks::spec("arp2600_env").unwrap();
    // a key held from 10 ms to 6.01 s, with a pulse at the jack "trig" at 4 s if asked for
    let run = |knobs: &[(&str, f64)], (names, factor): (&str, f64), again: bool| -> Vec<Vec<f64>> {
        let bom = names.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = vec![0.0; 2];
        let y = (0..(11.5 * SR) as usize).map(|i| {
            let t = i as f64 / SR;
            c.eval(&[if (0.01..6.01).contains(&t) { 5.0 } else { 0.0 }, if again && (4.0..4.005).contains(&t) { 5.0 } else { 0.0 }], &k, &mut o);
            c.commit();
            o.clone()
        }).collect();
        assert_eq!(c.failures(), 0);
        y
    };
    // ADSR: height of the top, when it is reached, time to a tenth above the sustain level, level held, time to a tenth after the key goes up;
    // AR: time to 9 V (or never), its highest, time to a tenth after the key goes up
    let at = |t: f64| (t * SR) as usize;
    let look = |y: &[Vec<f64>]| {
        let one: Vec<f64> = y.iter().map(|o| o[0]).collect();
        let held = &one[at(0.01)..at(3.99)];
        let (when, top) = held.iter().enumerate().fold((0, 0.0), |m, (i, v)| if *v > m.1 { (i, *v) } else { m });
        let level = one[at(6.0)];
        let fall = one[at(0.01) + when..].iter().position(|v| *v <= level + 0.1 * (top - level)).unwrap();
        let end = |n: usize| y[at(6.01)..].iter().position(|o| o[n] < 0.1 * y[at(6.0)][n]).unwrap_or(0) as f64 / SR;
        let up = y[at(0.01)..].iter().position(|o| o[1] > 9.0).unwrap_or(0) as f64 / SR;
        [top, when as f64 / SR, fall as f64 / SR, level, end(0), up, y.iter().map(|o| o[1]).fold(0.0, f64::max), end(1)]
    };
    let none = ("", 1.0);
    let all = |v: f64, s: f64| [("attack", v), ("decay", v), ("sustain", s), ("release", v), ("ar_attack", v), ("ar_release", v)];
    let [first, tenth, third, half, last] = [(0.0, 1.0), (0.1, 0.5), (0.35, 0.5), (0.5, 0.5), (1.0, 1.0)].map(|(v, s)| look(&run(&all(v, s), none, false)));
    println!("{first:?}\n{tenth:?}\n{third:?}\n{half:?}\n{last:?}");
    let near = |x: f64, want: f64| assert!((x / want - 1.0).abs() < 0.2, "{x} instead of {want}");
    for (x, want) in [(first[1], 2e-3), (tenth[1], 0.012), (third[1], 0.07), (half[1], 0.15), (last[1], 1.5), (half[2], 0.5), (half[3], 4.6), (tenth[4], 0.03), (third[4], 0.2), (half[4], 0.5), (last[4], 5.0),
        (first[5], 8e-3), (tenth[5], 0.027), (half[5], 0.25), (last[5], 2.2), (tenth[7], 0.017), (third[7], 0.1), (half[7], 0.23), (last[7], 2.3)] {
        near(x, want);
    }
    assert!([first, tenth, third, half, last].iter().all(|n| (9.8..10.3).contains(&n[0]) && (10.4..11.0).contains(&n[6])) && (9.6..9.9).contains(&last[3]));
    near(look(&run(&[("attack", 0.0), ("decay", 0.0)], none, false))[2], 0.04);
    near(look(&run(&[("attack", 0.0), ("decay", 0.3)], none, false))[2], 0.2);
    let dies = run(&[("attack", 0.0), ("decay", 1.0), ("sustain", 0.0)], none, false);
    let tenth_left = dies[at(0.05)..at(6.0)].iter().position(|o| o[0] < 1.0).map(|i| i as f64 / SR);
    assert!((4.0..5.0).contains(&tenth_left.unwrap()), "{tenth_left:?}");
    // a pulse during the note starts it again
    let twice = run(&[], none, true);
    let peak = |y: &[Vec<f64>]| y[at(4.0)..at(4.3)].iter().map(|o| o[0]).fold(0.0, f64::max);
    assert!(peak(&twice) > 9.8 && peak(&run(&[], none, false)) < 5.0);
    let slow = look(&run(&all(0.35, 0.5), ("C1 C2", 2.0), false));
    let long = look(&run(&all(0.35, 0.5), ("C69", 3.0), false));
    let (low, small) = (look(&run(&all(0.35, 0.3), ("R13", 0.5), false)), look(&run(&all(0.35, 0.5), ("R177", 0.5), false)));
    println!("slow {slow:?}\nlong {long:?}\nlow {low:?}\nsmall {small:?}");
    near(slow[1], 2.0 * third[1]);
    near(slow[2], 2.0 * third[2]);
    near(long[5], 3.0 * third[5]);
    assert!(low[1] < 0.8 * third[1]);
    let measured = [("C1 C2", 2.0, slow[4] / third[4], 1.8, 2.2), ("R13", 0.5, low[0] / third[0], 0.7, 0.8), ("C69", 3.0, long[7] / third[7], 2.7, 3.3), ("R177", 0.5, small[6] / third[6], 0.62, 0.7)];
    let offered: Vec<(String, f64)> = schematic::drawings("arp2600_env").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| (m.0, m.1) == (o.0.as_str(), o.1))) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The gas tube oscillator and the one-tube filter: what their pages say about their parts, and the numbers their knobs promise.
#[test]
fn the_hints_of_the_two_tube_circuits_are_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 192e3;
    let run = |kind: &str, jacks: &[f64], knobs: &[(&str, f64)], (names, factor): (&str, f64), seconds: f64| {
        let spec = blocks::spec(kind).unwrap();
        let bom = spec.parts.iter().filter(|p| names.split(' ').any(|n| n == p.id)).map(|p| (p.id.clone(), format!("{:e}", expr::value(&p.value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0];
        let mut x = jacks.to_vec();
        let y: Vec<f64> = (0..(seconds * SR) as usize).map(|n| {
            if kind == "tube_vcf" { x[0] = if n == 100 { 5.0 } else { 0.0 } } // a click, to start the whistle
            c.eval(&x, &k, &mut o);
            c.commit();
            o[0]
        }).skip((0.6 * seconds * SR) as usize).collect();
        assert_eq!(c.failures(), 0);
        let (low, high) = (y.iter().copied().fold(f64::MAX, f64::min), y.iter().copied().fold(f64::MIN, f64::max));
        let middle = 0.5 * (low + high);
        let ups: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < middle && y[*i] >= middle).map(|i| i as f64 - (y[i] - middle) / (y[i] - y[i - 1])).collect();
        (if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) } else { 0.0 }, high - low)
    };
    let none = ("", 1.0);
    let note = |volts: f64, knobs: &[(&str, f64)], part| run("tube_vco", &[volts, 0.0, 0.0], knobs, part, 0.5).0;
    let plain = note(2.0, &[], none);
    let cents = |a: f64, b: f64| 1200.0 * (a / b).log2();
    for volts in 0..=6 {
        let off = cents(note(volts as f64, &[], none), 55.0 * 2f64.powi(volts));
        println!("{volts} V: {off:.1} cents");
        assert!(off.abs() < 8.0, "{volts} V: {off}");
    }
    // Barbour: a little over two octaves for 8 to 10 V at the grid
    let climb = (note(2.0, &[("grid", 9.0)], none) / note(2.0, &[("grid", 0.0)], none)).log2();
    let deeper = (plain / note(2.0, &[("deep_on", 1.0)], none)).log2();
    println!("grid: {climb:.2} octaves; switch: {deeper:.2} octaves");
    assert!((2.0..2.4).contains(&climb) && (1.05..1.25).contains(&deeper));
    let whistle = |knobs: &[(&str, f64)], part| run("tube_vcf", &[0.0, 0.0], &[&[("resonance", 1.0)], knobs].concat(), part, 2.0);
    let sung = whistle(&[], none);
    // what the range knob says, with the lamp off and full on
    for (range, low, high) in [(0.0, 110.0, 210.0), (1.0, 290.0, 530.0), (2.0, 740.0, 1370.0), (3.0, 1990.0, 3640.0)] {
        let (a, b) = (whistle(&[("range", range), ("cutoff", 0.0)], none), whistle(&[("range", range), ("cutoff", 1.0)], none));
        println!("range {range}: {:.0} Hz ({:.2} V) to {:.0} Hz ({:.2} V)", a.0, a.1, b.0, b.1);
        assert!((a.0 / low - 1.0).abs() < 0.03 && (b.0 / high - 1.0).abs() < 0.03);
    }
    let all = "C4a C4b C4c C4d C5a C5b C5c C5d C6a C6b C6c C6d";
    let measured = [("C3", 0.5, note(2.0, &[], ("C3", 0.5)) / plain, 1.99, 2.01), (all, 2.0, whistle(&[], (all, 2.0)).0 / sung.0, 0.48, 0.52)];
    let offered: Vec<(String, f64)> = ["tube_vco", "tube_vcf"].iter().flat_map(|k| schematic::drawings(k)).flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The Jupiter-4's oscillator: pitch, waves, and what its page says about its parts.
#[test]
fn the_hints_of_the_jupiter_4_oscillator_are_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 192e3;
    // pitch, size, and how much of the time it is in the upper half
    let run = |jacks: [f64; 4], knobs: &[(&str, f64)], (name, factor): (&str, f64)| {
        let spec = blocks::spec("jp4_vco").unwrap();
        let bom = spec.parts.iter().filter(|p| p.id == name).map(|p| (p.id.clone(), format!("{:e}", expr::value(&p.value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0];
        let y: Vec<f64> = (0..(0.25 * SR) as usize).map(|_| { c.eval(&jacks, &k, &mut o); c.commit(); o[0] }).skip((0.1 * SR) as usize).collect();
        assert_eq!(c.failures(), 0);
        let (low, high) = (y.iter().copied().fold(f64::MAX, f64::min), y.iter().copied().fold(f64::MIN, f64::max));
        let middle = 0.5 * (low + high);
        let ups: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < middle && y[*i] >= middle).map(|i| i as f64 - (y[i] - middle) / (y[i] - y[i - 1])).collect();
        let (first, last) = (ups[0], ups[ups.len() - 1]);
        // how far the middle of the way is from the middle of the time: 0 for a straight sawtooth
        let period = (last - first) / (ups.len() - 1) as f64;
        let end = &y[y.len() - (0.03 * SR) as usize..]; // the coupling capacitor has nearly settled there
        let (low, high) = (end.iter().copied().fold(f64::MAX, f64::min), end.iter().copied().fold(f64::MIN, f64::max));
        let steps: Vec<f64> = y.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 0.0).collect();
        let bent = steps.iter().copied().fold(0.0, f64::max) / (steps.iter().sum::<f64>() / steps.len() as f64);
        (SR / period, high - low, y[first as usize..last as usize].iter().filter(|v| **v > middle).count() as f64 / (last - first), bent)
    };
    let none = ("", 1.0);
    let note = |volts: f64, knobs: &[(&str, f64)], p| run([volts, 0.0, 0.0, 0.0], knobs, p).0;
    let cents = |a: f64, b: f64| 1200.0 * (a / b).log2();
    let square = ("wave", 2.0);
    for (v, range) in [(0.0, 0.0), (3.0, 0.0), (5.0, 0.0), (1.0, 2.0), (0.0, 3.0)] {
        let off = cents(note(v, &[("range", range), square], none), 55.0 * 0.5 * (v + range).exp2());
        assert!(off.abs() < 4.0, "{v} V, range {range}: {off:+.2} cents");
    }
    let plain = note(2.0, &[square], none);
    assert!((cents(note(2.0, &[square, ("tune", 1.0)], none), plain) - 100.0).abs() < 1.0);
    assert!((cents(run([2.0, 1.0, 0.0, 0.0], &[square, ("vibrato", 1.0)], none).0, plain) - 1200.0).abs() < 6.0);
    let width = |w: f64, hand: f64, pw: f64| run([2.0, 0.0, pw, 0.0], &[("wave", 1.0), ("width", w), ("by_hand", hand)], none).2;
    let half = run([2.0, 0.0, 0.0, 0.0], &[square], none).2;
    println!("square {half}, pulse {} {}, by jack {}", width(0.0, 1.0, 0.0), width(1.0, 1.0, 0.0), width(1.0, 0.0, 5.0));
    assert!((half - 0.5).abs() < 2e-3 && (width(0.0, 1.0, 0.0) - 0.5).abs() < 0.03 && (0.86..0.98).contains(&width(1.0, 1.0, 0.0)) && (width(1.0, 0.0, 5.0) - width(1.0, 1.0, 0.0)).abs() < 1e-3);
    // the sub-oscillator alone can't be had: what it adds to the square
    let size = |knobs: &[(&str, f64)], p| run([2.0, 0.0, 0.0, 0.0], knobs, p).1;
    let high = |knobs: &[(&str, f64)], p| run([4.0, 0.0, 0.0, 0.0], knobs, p).1;
    let below = |p| high(&[square, ("sub", 1.0)], p) - high(&[square], p);
    let bent = |p| run([4.0, 0.0, 0.0, 0.0], &[("range", 3.0)], p).3;
    let measured = [
        ("R1", 2.0, cents(note(3.0, &[square], ("R1", 2.0)), note(1.0, &[square], ("R1", 2.0))) / 2400.0, 0.49, 0.51),
        ("R7", 0.1, cents(note(6.0, &[square], ("R7", 0.1)), note(1.0, &[square], ("R7", 0.1))) - 6000.0, -200.0, -8.0),
        ("R12b", 2.0, note(2.0, &[square], ("R12b", 2.0)) / plain, 1.97, 2.03),
        ("C3", 2.0, cents(note(2.0, &[square], ("C3", 2.0)), plain), -0.2, 0.2),
        ("C8", 2.0, size(&[], ("C8", 2.0)) / size(&[], none), 0.48, 0.52),
        ("C6", 10.0, (bent(("C6", 10.0)) - 1.0) / (bent(none) - 1.0), 0.0, 0.35),
        ("R30", 0.5, size(&[square], ("R30", 0.5)) / size(&[square], none), 1.97, 2.03),
        ("C9", 10.0, below(("C9", 10.0)) / below(none), 0.4, 0.6),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("jp4_vco").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The SH-101's mixer, filter and volume, and the Nova mod's filter FM.
#[test]
fn what_the_sh101_filters_hints_promise_is_true() {
    use circuit_engine::{block::{Block, Port}, circuit::expr};
    const SR: f64 = 192e3;
    // size, pitch and mean of the last quarter at `node`
    let run = |(names, factor): (&str, f64), knobs: &[(&str, f64)], node: &str, jacks: &dyn Fn(&str, f64) -> f64| {
        let mut spec = blocks::spec("sh101_vcf").unwrap();
        let bom = names.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * factor))).collect();
        spec.outputs = vec![Port { id: node.into(), signal: "audio".into() }];
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(if q.id == "cutoff" { q.default } else { 0.0 }, |k| k.1)).collect();
        spec.knobs.iter_mut().zip(&k).for_each(|(q, v)| q.default = *v); // starts at rest with these knobs: the large capacitors need long after a jump
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let mut o = [0.0];
        let y: Vec<f64> = (0..(0.4 * SR) as usize).map(|i| {
            let x: Vec<f64> = spec.inputs.iter().map(|p| jacks(&p.id, i as f64 / SR)).collect();
            c.eval(&x, &k, &mut o);
            c.commit();
            o[0]
        }).skip((0.3 * SR) as usize).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < mean && y[*i] >= mean).collect();
        let hz = if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) as f64 } else { 0.0 };
        ((y.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / y.len() as f64).sqrt(), hz, mean)
    };
    let none = ("", 1.0);
    // the filter's whistle with one volt pattern at the jacks
    let whistle = |p: (&str, f64), knobs: &[(&str, f64)], jack: &str, volts: f64| run(p, &[knobs, &[("saw", 1.0), ("resonance", 1.0)][..]].concat(), "o4",
        &|id, t| if id == jack { volts } else if id == "in1" && t < 1e-3 { 5.0 } else { 0.0 });
    let moves = |p: (&str, f64), knob: &str, amount: f64, jack: &str, volts: f64| { let at = |v| whistle(p, &[("cutoff", 0.3), (knob, amount)], jack, v).1; (at(volts) / at(0.0)).log2() };
    let sine = |p: (&str, f64), knobs: &[(&str, f64)], jack: &str, node: &str| run(p, knobs, node, &|id, t| if id == "amp" { 5.0 } else if id == jack { 2.0 * (200.0 * std::f64::consts::PI * t).sin() } else { 0.0 }).0;
    let plain = whistle(none, &[], "", 0.0);
    let turns = |p| (whistle(p, &[("cutoff", 0.5)], "", 0.0).1 / whistle(p, &[("cutoff", 0.3)], "", 0.0).1).log2();
    let (keys, env, fm) = (moves(none, "follow", 1.0, "voct", 1.0), moves(none, "env_mod", 0.25, "env", 5.0), moves(none, "fm_amount", 0.5, "fm", 1.0));
    println!("whistles at {} Hz, {} V; octaves: keys {keys}, envelope {env}, FM {fm}", plain.1, plain.0);
    assert!(plain.0 > 0.2 && (0.97..1.03).contains(&keys));
    let sings = |p, resonance| whistle(p, &[("resonance", resonance)], "", 0.0).0 / plain.0;
    assert!(sings(none, 0.7) < 0.02 && sings(none, 0.85) > 0.5, "from 0.8 it whistles");
    let loud = [("saw", 0.8), ("cutoff", 0.6), ("resonance", 0.7)];
    let ratio = |p, knobs: &[(&str, f64)], jack: &str, node: &str| sine(p, knobs, jack, node) / sine(none, knobs, jack, node);
    let measured = [
        ("R112", 0.5, ratio(("R112", 0.5), &[("sub", 0.5)], "in3", "i1"), 1.85, 2.1),
        ("R115 R116 R120 R123", 3.0, whistle(("R115 R116 R120 R123", 3.0), &[], "", 0.0).1 / plain.1, 2.1, 3.0),
        ("C48 C47 C50 C51", 2.0, whistle(("C48 C47 C50 C51", 2.0), &[], "", 0.0).1 / plain.1, 0.48, 0.52),
        ("R125", 0.5, turns(("R125", 0.5)) / turns(none), 0.45, 0.6),
        ("R193", 2.0, moves(("R193", 2.0), "follow", 1.0, "voct", 1.0) / keys, 0.45, 0.55),
        ("R189", 2.0, moves(("R189", 2.0), "env_mod", 0.25, "env", 5.0) / env, 0.45, 0.6),
        ("R_FM", 0.5, moves(("R_FM", 0.5), "fm_amount", 0.5, "fm", 1.0) / fm, 1.6, 2.1),
        ("R113", 2.0, sings(("R113", 2.0), 1.0), 0.0, 0.02),
        ("R129", 0.3, sings(("R129", 0.3), 0.7), 0.5, 1.5),
        ("R132", 10.0, ratio(("R132", 10.0), &loud, "in1", "out"), 0.3, 0.85),
        ("R133", 2.0, ratio(("R133", 2.0), &[("saw", 0.5), ("cutoff", 0.6)], "in1", "out"), 0.48, 0.6),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("sh101_vcf").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The Jupiter-8's mixer, high-pass, filter and volume.
#[test]
fn what_the_jupiter_filters_hints_promise_is_true() {
    use circuit_engine::{block::{Block, Port}, circuit::expr};
    const SR: f64 = 192e3;
    // the size of what comes out at `node`, and its pitch; `parts`: (names, factor)
    let run = |parts: &[(&str, f64)], knobs: &[(&str, f64)], node: &str, seconds: f64, jacks: &dyn Fn(&str, f64) -> f64| {
        let mut spec = blocks::spec("jp8_vcf").unwrap();
        let bom = parts.iter().flat_map(|(names, k)| names.split_whitespace().map(move |r| (r, k)))
            .map(|(r, k)| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * k))).collect();
        spec.outputs = vec![Port { id: node.into(), signal: "audio".into() }];
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0];
        let y: Vec<f64> = (0..(seconds * SR) as usize).map(|i| {
            let x: Vec<f64> = spec.inputs.iter().map(|p| jacks(&p.id, i as f64 / SR)).collect();
            c.eval(&x, &k, &mut o);
            c.commit();
            o[0]
        }).collect();
        let y = &y[y.len() - (0.1 * SR) as usize..];
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < mean && y[*i] >= mean).collect();
        let hz = if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) as f64 } else { 0.0 };
        ((y.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / y.len() as f64).sqrt(), hz, mean)
    };
    // as its trimmer is set it just does not whistle, so to hear the cutoff the trimmer is turned further
    let whistle = |p: (&str, f64), trimmer: f64, follow: f64, volts: f64| run(&[p, ("VR14", trimmer)], &[("mix", 0.0), ("cutoff", 0.5), ("resonance", 1.0), ("env_mod", 0.0), ("follow", follow)], "o4", 0.3,
        &|id, t| if id == "voct" { volts } else if id == "in1" && t < 1e-3 { 1.0 } else { 0.0 });
    let size = |p: (&str, f64), knobs: &[(&str, f64)], node: &str, volts: f64| run(&[p], &[knobs, &[("mix", 0.0), ("cutoff", 1.0), ("resonance", 0.0), ("env_mod", 0.0), ("follow", 0.0)][..]].concat(), node, 0.2,
        &|id, t| if id == "amp" { 5.0 } else if id == "in1" { volts * (200.0 * std::f64::consts::PI * t).sin() } else { 0.0 }).0;
    let track = |p| (whistle(p, 0.55, 0.75, 1.0).1 / whistle(p, 0.55, 0.75, -1.0).1).log2() / 2.0;
    let opens = |p, v| run(&[p], &[("env_mod", 1.0)], "fo", 0.11, &|id, _| if id == "env" { v } else { 0.0 }).2;
    let (none, bass) = (("", 1.0), [("cutoff", 0.6), ("resonance", 1.0)]);
    let (plain, octave) = (whistle(none, 0.55, 0.0, 0.0), track(none));
    println!("whistles at {} Hz, {octave} octaves per volt; with its own trimmer {}", plain.1, whistle(none, 1.0, 0.0, 0.0).0);
    assert!((0.97..1.03).contains(&octave) && whistle(none, 1.0, 0.0, 0.0).0 < 0.01 * plain.0);
    let half = (opens(none, 2.5) - opens(none, 0.0)) / (opens(none, 5.0) - opens(none, 0.0));
    assert!((0.53..0.55).contains(&half), "bent envelope: {half}");
    let ratio = |p, knobs: &[(&str, f64)], node: &str, volts: f64| size(p, knobs, node, volts) / size(none, knobs, node, volts);
    let measured = [
        ("R36", 4.0, ratio(("R36", 4.0), &[], "mo", 5.0), 0.28, 0.36),
        ("C45", 2.0, ratio(("C45", 2.0), &[("hpf", 0.4)], "hs", 2.0), 1.8, 2.05),
        ("R139 R148 R155 R152", 3.0, whistle(("R139 R148 R155 R152", 3.0), 0.55, 0.0, 0.0).1 / plain.1, 2.1, 3.0),
        ("C47 C48 C50 C49", 2.0, whistle(("C47 C48 C50 C49", 2.0), 0.55, 0.0, 0.0).1 / plain.1, 0.48, 0.52),
        ("R135", 0.7, whistle(("R135", 0.7), 1.0, 0.0, 0.0).0, 1.0, 5.0),
        ("R137", 4.0, ratio(("R137", 4.0), &bass, "out", 2.0), 0.7, 0.8),
        ("R157", 2.0, track(("R157", 2.0)) / octave, 0.45, 0.55),
        ("R178", 3.0, (opens(("R178", 3.0), 5.0) - opens(("R178", 3.0), 0.0)) / (opens(none, 5.0) - opens(none, 0.0)), 0.3, 0.4),
        ("R168", 2.0, track(("R168", 2.0)) / octave, 0.45, 0.55),
        ("R189 VR18", 2.0, ratio(("R189 VR18", 2.0), &[], "out", 2.0), 0.48, 0.52),
        ("R165", 2.0, ratio(("R165", 2.0), &[], "out", 2.0), 1.95, 2.05),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("jp8_vcf").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The Jupiter-8's two oscillators.
#[test]
fn what_the_jupiter_oscillators_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 192e3;
    // pitch, size, how much of the time it is high, and how pointed it is
    let run = |wave: usize, volts: f64, noise: f64, knobs: &[(&str, f64)], names: &str, factor: f64| {
        let spec = blocks::spec("jp8_vco").unwrap();
        let bom = names.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * factor))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(if q.id == "detune" { 0.0 } else { q.default }, |k| k.1)).collect();
        let x: Vec<f64> = spec.inputs.iter().map(|p| match p.id.as_str() { "voct" => volts, "noise" => noise, _ => 0.0 }).collect();
        let mut o = [0.0; 2];
        let y: Vec<f64> = (0..(0.15 * SR) as usize).map(|_| { c.eval(&x, &k, &mut o); c.commit(); o[wave] }).skip((0.05 * SR) as usize).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let ups: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < mean && y[*i] >= mean).map(|i| i as f64 - (y[i] - mean) / (y[i] - y[i - 1])).collect();
        let size = y.iter().fold(f64::MIN, |a, b| a.max(*b)) - y.iter().fold(f64::MAX, |a, b| a.min(*b));
        let rms = (y.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt();
        (SR * (ups.len() as f64 - 1.0) / (ups[ups.len() - 1] - ups[0]), size, y.iter().filter(|v| **v > -1.0).count() as f64 / y.len() as f64, size / rms)
    };
    let mut measured = vec![];
    for (n, [keys, scale, reference, cap, top]) in [["R46", "R13", "R9", "C6", "R19"], ["R47", "R65", "R61", "C23", "R71"]].into_iter().enumerate() {
        let note = |v, part, k| run(n, v, 0.0, &[], part, k).0;
        for v in [1.0, 5.0, 8.0] {
            let cents = 1200.0 * (note(v, "", 1.0) / 55.0 / v.exp2()).log2();
            assert!(cents.abs() < 2.0, "oscillator {}, {v} V: {cents:+.2} cents", n + 1);
        }
        let track = |part, k| (note(3.0, part, k) / note(1.0, part, k)).log2() / 2.0;
        let plain = run(n, 1.0, 0.0, &[], "", 1.0);
        measured.push((keys, 2.0, track(keys, 2.0), 0.49, 0.51));
        measured.push((scale, 2.0, 12.0 * track(scale, 2.0), 13.7, 14.3));
        measured.push((reference, 2.0, note(1.0, reference, 2.0) / plain.0, 0.48, 0.51));
        measured.push((cap, 2.0, note(1.0, cap, 2.0) / plain.0, 0.49, 0.51));
        let sooner = run(n, 1.0, 0.0, &[], top, 3.0);
        assert!(sooner.1 < 0.75 * plain.1);
        measured.push((top, 3.0, sooner.0 / plain.0, 1.4, 1.5));
    }
    let (triangle, sine) = ([("wave1", 0.0)], [("wave2", 0.0)]);
    let (round, pointed) = (run(1, 1.0, 0.0, &sine, "", 1.0), run(1, 1.0, 0.0, &sine, "R79", 3.0));
    assert!(round.3 < 2.85 && (3.4..3.55).contains(&pointed.3), "a sine has 2.83, a triangle 3.46: {} {}", round.3, pointed.3);
    measured.push(("R29", 0.5, run(0, 1.0, 0.0, &triangle, "R29", 0.5).1 / run(0, 1.0, 0.0, &triangle, "", 1.0).1, 0.73, 0.77));
    measured.push(("R79", 3.0, pointed.1 / round.1, 0.02, 0.05));
    measured.push(("R82", 0.5, run(1, 1.0, 0.0, &sine, "R82", 0.5).1 / round.1, 0.5, 0.56));
    // the service notes: a pulse of oscillator 2 lifts oscillator 1 by three octaves at half the slider
    let lift = |part, k| { let at = |noise| run(0, 0.5, noise, &[("wave2", 3.0), ("cross", 0.5)], part, k).0; (at(9.77) / at(0.0)).log2() };
    let octaves = lift("", 1.0);
    assert!((2.95..3.05).contains(&octaves), "{octaves}");
    measured.push(("R102", 3.0, lift("R102", 3.0) / octaves, 0.3, 0.4));
    // the notes again: at the end of the slider the pulse of the middle C is 30 millionths of a second long
    let on = |width, volts, part, k| run(0, volts, 0.0, &[("wave1", 2.0), ("width", width)], part, k).2;
    let needle = on(1.0, 2.25, "", 1.0) / 261.6 * 1e6;
    assert!((26.0..34.0).contains(&needle), "{needle}");
    measured.push(("VR12 R114", 2.0, on(1.0, 1.0, "VR12 R114", 2.0), 0.23, 0.27));
    measured.push(("R111", 2.0, on(0.0, 1.0, "R111", 2.0), 0.23, 0.27));
    let offered: Vec<(String, f64)> = schematic::drawings("jp8_vco").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

/// The ladder, brassy and vactrol filters.
#[test]
fn what_the_newer_filters_hints_promise_is_true() {
    use circuit_engine::{block::{Block, Port}, circuit::expr};
    const SR: f64 = 192e3;
    // volts at `node`; `jacks`: steady volts, `play`: added to the first input
    let run = |kind: &str, (parts, k): (&str, f64), knobs: &[(&str, f64)], jacks: &dyn Fn(&str, f64) -> f64, node: &str, seconds: f64| {
        let mut spec = blocks::spec(kind).unwrap();
        let bom = parts.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * k))).collect();
        spec.outputs = vec![Port { id: node.into(), signal: "audio".into() }];
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let mut o = [0.0];
        (0..(seconds * SR) as usize).map(|i| {
            let x: Vec<f64> = spec.inputs.iter().map(|p| jacks(&p.id, i as f64 / SR)).collect();
            c.eval(&x, &k, &mut o);
            c.commit();
            o[0]
        }).collect::<Vec<f64>>()
    };
    let size_of = |y: &[f64]| { let y = &y[y.len() - 9600..]; let m = y.iter().sum::<f64>() / 9600.0; (y.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 9600.0).sqrt() };
    let push = |id: &str, t: f64| if id == "in" && t < 1e-3 { 1.0 } else { 0.0 };
    let tone = |y: &[f64]| {
        let y = &y[y.len() * 2 / 3..];
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < mean && y[*i] >= mean).collect();
        (if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) as f64 } else { 0.0 }, y.iter().fold(0.0f64, |m, v| m.max((v - mean).abs())))
    };
    let (none, r1) = (("", 1.0), ("resonance", 1.0));
    let sine = |hz: f64, volts: f64| move |id: &str, t: f64| if id == "in" { volts * (2.0 * std::f64::consts::PI * hz * t).sin() } else { 0.0 };

    let ladder = |p: (&str, f64), volt: f64| tone(&run("ladder", p, &[r1], &|id, t| if id == "voct" { volt } else { push(id, t) }, "out", 0.3));
    let bass = |p: (&str, f64), volts: f64| tone(&run("ladder", p, &[("resonance", 0.0), ("cutoff", 0.7)], &sine(100.0, volts), "out", 0.15)).1;
    let bus = |p: (&str, f64)| { let at = |v: f64| *run("ladder", p, &[], &|id, _| if id == "voct" { v } else { 0.0 }, "bus", 0.002).last().unwrap(); at(1.0) - at(0.0) };
    // frequency and height of the resonance: what a click leaves ringing, and the most any steady tone gets
    let brass = |p: (&str, f64), cutoff: f64| {
        let k = [r1, ("cutoff", cutoff), ("level", 0.02)];
        let ring = run("brass_filter", p, &k, &|id, t| if t < 0.2 { 0.0 } else { 20.0 * push(id, t - 0.2) }, "lp", 0.215);
        let y = &ring[(0.2015 * SR) as usize..];
        let ups: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).map(|i| i as f64 - y[i] / (y[i] - y[i - 1])).collect();
        let hz = SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]);
        (hz, tone(&run("brass_filter", p, &k, &sine(hz, 1.0), "lp", 0.15)).1)
    };
    let pin = |p: (&str, f64)| { let at = |v: f64| *run("brass_filter", p, &[("cutoff", v)], &|_, _| 0.0, "vf", 0.002).last().unwrap(); at(0.8) - at(0.2) };
    let quiet = |p: (&str, f64)| tone(&run("brass_filter", p, &[("resonance", 0.3)], &sine(100.0, 1.0), "out", 0.3)).1;
    // the kick comes when the LEDs have been on for a while: in the dark nothing gets in
    let light_at = |cutoff: f64, p: (&str, f64)| tone(&run("vactrol_vcf", p, &[r1, ("cutoff", cutoff)], &|id, t| if t < 0.3 { 0.0 } else { push(id, t - 0.3) }, "out", 0.9));
    let light = |p: (&str, f64)| light_at(0.05, p);
    let led = |p: (&str, f64)| { let at = |v: f64| *run("vactrol_vcf", p, &[], &|id, _| if id == "cv" { v } else { 0.0 }, "led", 0.002).last().unwrap(); at(1.0) - at(0.0) };
    let fade = |p: (&str, f64)| {
        let y = run("vactrol_vcf", p, &[], &|id, t| if id == "cv" && t < 0.3 { 3.0 } else { 0.0 }, "l1", 0.6);
        let (top, end) = (y[(0.3 * SR) as usize - 1], y[y.len() - 1]);
        y[(0.3 * SR) as usize..].iter().position(|v| *v < end + (top - end) / std::f64::consts::E).unwrap() as f64 / SR
    };
    let (m0, y0, high) = (ladder(none, 0.0), brass(none, 0.5), brass(none, 0.9));
    // the checks that a part stops the whistle mean nothing unless there is one
    assert!(m0.1 > 0.5 && light(none).1 > 0.5, "{m0:?} {:?}", light(none));
    // it stops at about 3 kHz, unless the gain is set by smaller resistors
    let (low, stopped, up) = (light(none), light_at(0.1, none), light_at(0.2, ("R2 R7", 0.2)));
    assert!((2000.0..3000.0).contains(&low.0) && stopped.1 < 0.01 && up.1 > 0.5, "{low:?} {stopped:?} {up:?}");
    let test = |kind: &str, measured: &[(&str, f64, f64, f64, f64)]| {
        let offered: Vec<(String, f64)> = schematic::drawings(kind).iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
        println!("{kind}: {measured:?}");
        assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
        assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
    };
    println!("whistles: ladder {m0:?}, vactrol {:?}; brassy rings {y0:?}, {high:?}; light fades in {} s", light(none), fade(none));
    test("ladder", &[
        ("C4 C5 C6 C7", 2.0, ladder(("C4 C5 C6 C7", 2.0), 0.0).0 / m0.0, 0.47, 0.53),
        ("R18", 0.5, ladder(("R18", 0.5), 0.0).1, 0.0, 0.05),
        ("R5", 2.0, bass(("R5", 2.0), 5.0) / bass(none, 5.0) / 2.0, 0.4, 0.9),
        ("R32", 0.5, bass(("R32", 0.5), 1.0) / bass(none, 1.0), 0.48, 0.52),
        ("R8", 2.0, (ladder(("R8", 2.0), 1.0).0 / ladder(("R8", 2.0), 0.0).0).log2() / (ladder(none, 1.0).0 / m0.0).log2(), 0.45, 0.55),
        ("R11", 0.5, bus(("R11", 0.5)) / bus(none), 0.45, 0.62),
    ]);
    let kick = |id: &str, t: f64| if id == "in" && t < 1e-3 { 1.0 } else { 0.0 };
    let sings = |kind: &str, p: (&str, f64), volt: f64| tone(&run(kind, p, &[("resonance", 1.0)], &|id, t| if id == "voct" { volt } else { kick(id, t) }, "out", 0.4));
    let (one, digi) = (sings("punchy_filter", none, 0.0), sings("chip_vcf", none, 0.0));
    let track = |kind: &str, p: (&str, f64)| (sings(kind, p, 1.0).0 / sings(kind, p, 0.0).0).log2();
    let size = |kind: &str, p: (&str, f64), knobs: &[(&str, f64)], volts: f64, node: &str| { let y = run(kind, p, knobs, &sine(100.0, volts), node, 0.2); let y = &y[y.len() / 2..]; let m = y.iter().sum::<f64>() / y.len() as f64; (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / y.len() as f64).sqrt() };
    let open: [(&str, f64); 2] = [("resonance", 0.0), ("cutoff", 0.8)];
    test("punchy_filter", &[
        ("C1 C2 C3 C4", 2.0, sings("punchy_filter", ("C1 C2 C3 C4", 2.0), 0.0).0 / one.0, 0.48, 0.52),
        ("R3k", 0.3, sings("punchy_filter", ("R3k", 0.3), 0.0).1, 0.0, 0.05),
        ("R240", 0.5, size("punchy_filter", ("R240", 0.5), &open, 1.0, "out") / size("punchy_filter", none, &open, 1.0, "out"), 0.5, 0.75),
        ("R1173", 2.0, track("punchy_filter", ("R1173", 2.0)) / track("punchy_filter", none), 0.45, 0.56),
    ]);
    test("chip_vcf", &[
        ("C8 C9 C10 C11", 2.0, sings("chip_vcf", ("C8 C9 C10 C11", 2.0), 0.0).0 / digi.0, 0.48, 0.52),
        ("R32", 2.0, sings("chip_vcf", ("R32", 2.0), 0.0).1, 0.0, 0.05),
        ("R5", 2.0, size("chip_vcf", ("R5", 2.0), &open, 1.0, "out") / size("chip_vcf", none, &open, 1.0, "out"), 1.8, 2.05),
        ("R11", 2.0, track("chip_vcf", ("R11", 2.0)) / track("chip_vcf", none), 0.45, 0.55),
    ]);
    let synthex = sings("synthex_vcf", none, 0.0);
    test("synthex_vcf", &[
        ("R1", 2.0, size("synthex_vcf", ("R1", 2.0), &open, 1.0, "out") / size("synthex_vcf", none, &open, 1.0, "out"), 0.48, 0.52),
        ("C1 C2 C3 C4", 2.0, sings("synthex_vcf", ("C1 C2 C3 C4", 2.0), 0.0).0 / synthex.0, 0.48, 0.52),
        ("R19", 2.0, size("synthex_vcf", ("R19", 2.0), &open, 1.0, "out") / size("synthex_vcf", none, &open, 1.0, "out"), 0.48, 0.56),
        ("R20", 2.0, sings("synthex_vcf", ("R20", 2.0), 0.0).1, 0.0, 0.05),
        ("R25", 2.0, track("synthex_vcf", ("R25", 2.0)) / track("synthex_vcf", none), 0.45, 0.55),
    ]);
    let first = |p: (&str, f64)| run("metalizer", p, &[("shape", 0.8)], &sine(100.0, 1.0), "f1b", 0.2).iter().skip(19200).fold(0.0f64, |m, v| m.max(v.abs()));
    test("metalizer", &[
        ("R20", 0.3, first(("R20", 0.3)) / first(none), 0.3, 0.7),
        ("R41", 0.5, size("metalizer", ("R41", 0.5), &[], 5.0, "out") / size("metalizer", none, &[], 5.0, "out"), 0.45, 0.55),
        ("R4", 0.5, size("metalizer", ("R4", 0.5), &[], 1.0, "o1") / size("metalizer", none, &[], 1.0, "o1"), 0.48, 0.55),
    ]);
    // the West Coast folder: where its first fold starts, in volts at the jack, and how strong it gets
    let fold = |p: (&str, f64)| {
        let y = run("west_folder", p, &[("fold", 1.0)], &|id: &str, t| if id == "in" { 50.0 * t } else { 0.0 }, "v1", 0.1);
        (y.iter().position(|v| v.abs() > 0.02).unwrap_or(0) as f64 / SR * 50.0, y.iter().fold(0.0f64, |m, v| m.max(v.abs())))
    };
    let pushed = |p: (&str, f64)| { let at = |v: f64| *run("west_folder", p, &[], &|id: &str, _| if id == "sym_cv" { v } else { 0.0 }, "x", 0.02).last().unwrap(); at(1.0) - at(0.0) };
    let bright = |p: (&str, f64)| tone(&run("west_folder", p, &[("fold", 1.0)], &sine(5000.0, 0.1), "out", 0.03)).1;
    let f1 = fold(none).0;
    test("west_folder", &[
        ("R1_1", 2.0, fold(("R1_1", 2.0)).0 / f1, 1.9, 2.1),
        ("R1_1", 100.0, fold(("R1_1", 100.0)).1, 0.0, 0.01),
        ("C1", 0.1, bright(("C1", 0.1)) / bright(none), 3.4, 3.9),
        ("RS", 0.5, pushed(("RS", 0.5)) / pushed(none), 1.98, 2.02),
        ("RF0", 0.5, size("west_folder", ("RF0", 0.5), &[], 1.0, "x") / size("west_folder", none, &[], 1.0, "x"), 0.49, 0.51),
    ]);
    // the ring modulator: loudness of A times B, and what is heard of one input alone
    let ring = |p: (&str, f64), a: f64, b: f64| {
        let y = run("ringmod", p, &[], &|id: &str, t| if id == "in_a" { a * (2.0 * std::f64::consts::PI * 500.0 * t).sin() } else { b * (2.0 * std::f64::consts::PI * 700.0 * t).sin() }, "u1", 1.5);
        let y = &y[y.len() - 9600..];
        let m = y.iter().sum::<f64>() / 9600.0;
        (y.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 9600.0).sqrt()
    };
    let both = ring(none, 1.0, 1.0);
    let end = |p: (&str, f64)| size_of(&run("ringmod", p, &[], &|id: &str, t| (if id == "in_a" { 1.0 } else { 0.7 }) * (2.0 * std::f64::consts::PI * 500.0 * t).sin(), "v", 1.5));
    println!("alone, of both: A {:.4}, B {:.4}", ring(none, 1.0, 0.0) / both, ring(none, 0.0, 1.0) / both);
    assert!(ring(none, 1.0, 0.0) < 0.01 * both && ring(none, 0.0, 1.0) < 0.01 * both);
    test("ringmod", &[
        ("R16", 2.0, ring(("R16", 2.0), 1.0, 1.0) / both, 0.85, 1.05),
        ("R4", 1.1, ring(("R4", 1.1), 0.0, 1.0) / both, 1.0, 99.0),
        ("R12", 1.05, ring(("R12", 1.05), 1.0, 0.0) / both, 1.0, 99.0),
        ("R23", 0.5, end(("R23", 0.5)) / end(none), 0.49, 0.51),
    ]);
    // Hz, highest and lowest of a node of the VCO-555, one volt up from its rest
    let osc = |p: (&str, f64), knobs: &[(&str, f64)], volts: f64, sync: f64, node: &str| {
        let y = run("vco555", p, knobs, &|id: &str, t: f64| match id { "voct" => volts, "sync" if (t * sync).fract() < 0.5 && sync > 0.0 => 5.0, _ => 0.0 }, node, 0.6);
        let y = &y[y.len() / 2..];
        let (hi, lo) = y.iter().fold((-99.0f64, 99.0f64), |(h, l), v| (h.max(*v), l.min(*v)));
        let up: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.5 * (hi + lo) && y[*i] >= 0.5 * (hi + lo)).collect();
        (if up.len() > 1 { (up.len() - 1) as f64 * SR / (up[up.len() - 1] - up[0]) as f64 } else { 0.0 }, hi, lo)
    };
    let tri = |p, volts| osc(p, &[], volts, 0.0, "tri");
    let plain = tri(none, 1.0);
    // how much of the VCO-555's sine is not the sine itself, as a share
    let rest = |p: (&str, f64)| { let y = run("vco555", p, &[], &|id: &str, _| if id == "voct" { 1.0 } else { 0.0 }, "sine", 0.6); let y = &y[y.len() / 2..]; let n = y.len() as f64;
        let hz = osc(p, &[], 1.0, 0.0, "sine").0; let m = y.iter().sum::<f64>() / n; let window = |i: usize| 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let part = |k: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, v)| { let w = std::f64::consts::TAU * k * hz * i as f64 / SR; (a + (v - m) * window(i) * w.sin(), b + (v - m) * window(i) * w.cos()) }); a.hypot(b) };
        (2..12).map(|k| part(k as f64).powi(2)).sum::<f64>().sqrt() / part(1.0) };
    println!("555: {plain:?}, not sine {:.5}, R34 {:.4}; sync {:?}", rest(none), rest(("R34", 0.5)), osc(none, &[], 1.0, 170.0, "tri"));
    assert!(rest(none) < 1e-3 && (plain.0 - 110.0).abs() < 0.05 && rest(("R34", 0.5)) > 0.03);
    assert!((osc(none, &[], 1.0, 170.0, "tri").0 - 110.0).abs() > 5.0); // every second pulse gets it
    test("vco555", &[
        ("R30", 2.0, tri(("R30", 2.0), 3.0).0 / tri(("R30", 2.0), 1.0).0, 1.98, 2.02),
        ("R11", 0.5, tri(("R11", 0.5), 3.0).0 / tri(("R11", 0.5), 1.0).0, 1.98, 2.02),
        ("R52", 2.0, tri(("R52", 2.0), 1.0).0 / plain.0, 0.49, 0.51),
        ("R7", 0.01, { let t = tri(("R7", 0.01), 1.0); t.1 - t.2 }, 0.0, 1e-3),
        ("C4", 2.0, tri(("C4", 2.0), 1.0).0 / plain.0, 0.49, 0.51),
        ("C2", 0.02, osc(("C2", 0.02), &[], 1.0, 170.0, "tri").0 / plain.0, 0.999, 1.001),
        ("R22", 2.0, tri(("R22", 2.0), 1.0).2, -5.0, -4.9),
        ("R18", 0.5, { let t = osc(("R18", 0.5), &[], 1.0, 0.0, "ramp"); -t.2 / t.1 }, 0.48, 0.52),
        ("R34", 0.5, osc(("R34", 0.5), &[], 1.0, 0.0, "sine").1 / osc(none, &[], 1.0, 0.0, "sine").1, 3.7, 4.1),
    ]);
    // Hz, highest and lowest of a node of the Prism oscillator at so many volts
    let prism = |p: (&str, f64), volts: f64, node: &str| {
        let y = run("prism", p, &[], &|id: &str, _| if id == "voct" { volts } else { 0.0 }, node, 0.3);
        let y = &y[y.len() / 2..];
        let (hi, lo) = y.iter().fold((-99.0f64, 99.0f64), |(h, l), v| (h.max(*v), l.min(*v)));
        let up: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.5 * (hi + lo) && y[*i] >= 0.5 * (hi + lo)).collect();
        (if up.len() > 1 { (up.len() - 1) as f64 * SR / (up[up.len() - 1] - up[0]) as f64 } else { 0.0 }, hi - lo)
    };
    let p2 = prism(none, 2.0, "tri");
    test("prism", &[
        ("R12", 2.0, prism(("R12", 2.0), 3.0, "tri").0 / prism(("R12", 2.0), 1.0, "tri").0, 1.98, 2.02),
        ("R16", 0.5, prism(("R16", 0.5), 3.0, "tri").0 / prism(("R16", 0.5), 1.0, "tri").0, 1.98, 2.02),
        ("R18", 2.0, prism(("R18", 2.0), 2.0, "tri").0 / p2.0, 0.49, 0.51),
        ("R19", 2.0, prism(("R19", 2.0), 9.0, "tri").0 / prism(none, 9.0, "tri").0, 0.45, 0.55),
        ("C1", 2.0, prism(("C1", 2.0), 2.0, "tri").0 / p2.0, 0.49, 0.51),
        ("R2", 2.0, { let t = prism(("R2", 2.0), 2.0, "tri"); assert!((t.1 / p2.1 - 0.5).abs() < 0.02); t.0 / p2.0 }, 1.95, 2.05),
        ("R1", 3.0, prism(("R1", 3.0), 2.0, "tri").1, 0.0, 0.01),
        ("R25", 0.5, prism(("R25", 0.5), 2.0, "sine").1 / prism(none, 2.0, "sine").1, 0.48, 0.52),
        ("R8", 2.0, prism(("R8", 2.0), 2.0, "sine").1 / prism(none, 2.0, "sine").1, 0.48, 0.54),
        ("R7", 0.5, prism(("R7", 0.5), 2.0, "square").1 / prism(none, 2.0, "square").1, 0.4, 0.8),
    ]);
    let tri = |id: &str, t: f64| if id == "in" { 20.0 * ((t * 200.0).fract() - 0.5).abs() - 5.0 } else { 0.0 };
    // (loudness, everything that is not the sine itself, as a share)
    let pure = |p: (&str, f64), knobs: &[(&str, f64)]| { let y = run("trisine", p, knobs, &tri, "ao", 0.4); let y = &y[y.len() / 2..]; let n = y.len() as f64;
        let m = y.iter().sum::<f64>() / n; let part = |q: f64| 2.0 / n * y.iter().enumerate().map(|(i, v)| (v - m) * (std::f64::consts::TAU * 200.0 * i as f64 / SR + q).sin()).sum::<f64>();
        let one = part(0.0).hypot(part(std::f64::consts::FRAC_PI_2)); let all = y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n; (one, (2.0 * all / one.powi(2) - 1.0).max(0.0).sqrt()) };
    let clean = pure(none, &[]);
    println!("sine: {} V, rest {}; triangle too loud {:?}", clean.0, clean.1, pure(none, &[("shape", 0.2)]));
    assert!(clean.1 < 0.01 && (5.0..5.8).contains(&clean.0));
    test("trisine", &[("R3", 3.0, pure(("R3", 3.0), &[]).1 / clean.1, 5.0, 30.0), ("R7 R8", 2.0, pure(("R7 R8", 2.0), &[]).0 / clean.0, 1.85, 2.05)]);
    let key = |id: &str, t: f64| if id == "gate" && t > 0.01 { 5.0 } else { 0.0 };
    let rise = |p: (&str, f64)| run("precision_adsr", p, &[("attack", 0.1)], &key, "ev", 0.4).iter().position(|v| *v > 7.0).unwrap_or(0) as f64 / SR - 0.01;
    let held = |p: (&str, f64)| *run("precision_adsr", p, &[("attack", 0.0), ("decay", 0.0), ("sustain", 1.0)], &key, "out", 0.2).last().unwrap();
    println!("envelope: 7 V after {} s, full sustain {} V", rise(none), held(none));
    test("precision_adsr", &[("C3", 10.0, rise(("C3", 10.0)) / rise(none), 9.0, 10.5), ("R15", 3.0, held(("R15", 3.0)), 4.8, 5.2)]);
    test("brass_filter", &[
        ("C3 C4", 2.0, brass(("C3 C4", 2.0), 0.5).0 / y0.0, 0.48, 0.52),
        ("R3", 2.0, brass(("R3", 2.0), 0.5).1 / y0.1, 1.6, 2.0),
        ("C2", 0.1, brass(("C2", 0.1), 0.9).1 / high.1, 1.5, 4.0),
        ("R12", 0.5, pin(("R12", 0.5)) / pin(none), 0.48, 0.6),
        ("R22", 2.0, quiet(("R22", 2.0)) / quiet(none), 0.74, 0.76),
    ]);
    test("vactrol_vcf", &[
        ("C5 C6", 2.0, light(("C5 C6", 2.0)).0 / light(none).0, 0.48, 0.55),
        ("R7", 1.5, light(("R7", 1.5)).1, 0.0, 0.05),
        ("R2 R7", 0.2, up.0, 10e3, 12e3),
        ("R16", 2.0, led(("R16", 2.0)) / led(none), 0.48, 0.52),
        ("U3_mem U4_mem", 0.1, fade(("U3_mem U4_mem", 0.1)) / fade(none), 0.08, 0.12),
    ]);
    let (sing, folds) = (|p: (&str, f64), cutoff: f64| tone(&run("diode_chain", p, &[r1, ("cutoff", cutoff)], &push, "out", 0.3)).1, |p: (&str, f64)| {
        let y = run("wavefolder", p, &[("range", 0.2), ("shape", 0.0)], &sine(220.0, 5.0), "out", 0.03);
        let y = &y[y.len() / 2..];
        (2..y.len()).filter(|i| (y[*i] - y[i - 1]) * (y[i - 1] - y[i - 2]) < 0.0).count() as f64
    });
    // pitch of the ring a small click leaves, below the point where it whistles
    let diode_chain = |p: (&str, f64), cutoff: f64| {
        let y = run("diode_chain", p, &[("resonance", 0.93), ("cutoff", cutoff)], &|id, t| if t < 0.3 { 0.0 } else { 0.02 * push(id, t - 0.3) }, "mid", 0.32);
        let ups: Vec<f64> = { let y: Vec<f64> = y[(0.3015 * SR) as usize..].iter().map(|v| v - y[(0.299 * SR) as usize]).collect(); (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).map(|i| i as f64 - y[i] / (y[i] - y[i - 1])).take(5).collect() };
        SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0])
    };
    let loud = |kind: &str, p: (&str, f64), k: &[(&str, f64)], volts: f64| tone(&run(kind, p, k, &sine(100.0, volts), "out", 0.15)).1;
    let howl = |p: (&str, f64), band: &'static str| tone(&run("monotropa", p, &[(band, 1.0)], &push, "out", 0.6));
    let far = |p: (&str, f64)| { let at = |v: f64| *run("diode_chain", p, &[("cutoff", v)], &|_, _| 0.0, "bus", 0.002).last().unwrap(); at(0.7) - at(0.2) };
    let (back, quiet_fold) = (|p: (&str, f64)| loud("monotropa", p, &[("feedback", 0.4)], 0.5), [("range", 0.3), ("shape", 0.0)]);
    // what goes round once: the part of the loudness that feedback adds
    let round = |p: (&str, f64)| { let none = loud("monotropa", p, &[("feedback", 0.0)], 0.5); 1.0 - none / back(p) };
    assert!(sing(none, 0.6) > 5.0 && howl(none, "highmid").1 > 5.0 && folds(none) > 0.0, "{} {:?} {}", sing(none, 0.6), howl(none, "highmid"), folds(none));
    println!("newest: diode chain rings at {}, howl {:?}, folds {}", diode_chain(none, 0.6), howl(none, "low"), folds(none));
    test("diode_chain", &[
        ("C9 C10 C11", 2.0, diode_chain(("C9 C10 C11", 2.0), 0.6) / diode_chain(none, 0.6), 0.47, 0.53),
        ("R20", 0.5, loud("diode_chain", ("R20", 0.5), &[("resonance", 0.0), ("cutoff", 0.7)], 1.0) / loud("diode_chain", none, &[("resonance", 0.0), ("cutoff", 0.7)], 1.0), 0.48, 0.52),
        ("R17", 0.5, [0.3, 0.6, 1.0].into_iter().map(|c| sing(("R17", 0.5), c)).fold(0.0, f64::max), 0.0, 0.05),
        ("R27", 2.0, far(("R27", 2.0)) / far(none), 0.48, 0.56),
        ("R18", 0.144, tone(&run("diode_chain", ("R18", 0.144), &[r1, ("cutoff", 0.7)], &push, "out", 0.1)).0 / 20e3, 1.0, 2.0),
    ]);
    test("wavefolder", &[
        ("R28", 2.0, loud("wavefolder", ("R28", 2.0), &quiet_fold, 5.0) / loud("wavefolder", none, &quiet_fold, 5.0), 1.95, 2.05),
        ("R4", 0.5, folds(("R4", 0.5)) / folds(none), 0.3, 0.8),
    ]);
    test("monotropa", &[
        ("R3", 2.0, round(("R3", 2.0)) / round(none), 0.45, 0.6),
        ("R8", 0.5, howl(("R8", 0.5), "highmid").1, 0.0, 0.05),
        ("C1 C1g", 2.0, howl(("C1 C1g", 2.0), "low").0 / howl(none, "low").0, 0.48, 0.52),
    ]);
    // the gritty multimode filter: pitch and volts of the whistle, and what the control wire makes of a knob, a volt and a wave
    let twin = |p: (&str, f64), cutoff: f64| tone(&run("gritty_multi", p, &[r1, ("cutoff", cutoff)], &push, "out", 0.06));
    let wire = |p: (&str, f64), k: f64, volt: f64| *run("gritty_multi", p, &[("cutoff", k)], &|id, _| if id == "voct" { volt } else { 0.0 }, "bus", 0.002).last().unwrap();
    // far above the cutoff, one stage lets through as much as the cutoff is high; a small wave, as the chip bends large ones
    let small = |p: (&str, f64)| tone(&run("gritty_multi", p, &[("resonance", 0.0), ("cutoff", 0.5)], &sine(8000.0, 0.2), "out_6db", 0.02)).1;
    println!("gritty: {:?}, wide open {:?}, 4.7k {:?}; a volt {} mV; starts at {:?}", twin(none, 0.5), twin(none, 1.0), twin(("R17", 1.0 / 3.0), 1.0), 1e3 * (wire(none, 0.5, 1.0) - wire(none, 0.5, 0.0)),
        [0.7, 0.72, 0.74, 0.76, 0.78, 0.8].map(|r| tone(&run("gritty_multi", none, &[("resonance", r), ("cutoff", 0.5)], &push, "out", 0.2)).1));
    assert!(twin(none, 0.5).1 > 3.0 && (16e3..19e3).contains(&twin(none, 1.0).0));
    test("gritty_multi", &[
        ("C1 C2", 2.0, twin(("C1 C2", 2.0), 0.5).0 / twin(none, 0.5).0, 0.48, 0.52),
        ("R2 R3 R6 R7", 2.0, small(("R2 R3 R6 R7", 2.0)) / small(none), 1.75, 2.05),
        ("R10", 10.0, [0.3, 0.6, 1.0].into_iter().map(|c| twin(("R10", 10.0), c).1).fold(0.0, f64::max), 0.0, 0.05),
        ("R14", 2.0, (wire(("R14", 2.0), 0.7, 0.0) - wire(("R14", 2.0), 0.3, 0.0)) / (wire(none, 0.7, 0.0) - wire(none, 0.3, 0.0)), 0.48, 0.56),
        ("R15", 0.5, (wire(("R15", 0.5), 0.7, 1.0) - wire(("R15", 0.5), 0.3, 0.0)) / (wire(none, 0.7, 1.0) - wire(none, 0.3, 0.0)), 0.48, 0.54),
        ("R17", 1.0 / 3.0, twin(("R17", 1.0 / 3.0), 1.0).0, 25e3, 60e3),
    ]);
    // the low-pass gate: its whistle, and what a 20 ms tap of 5 V leaves
    let tap = |id: &str, t: f64| match id { "in" => 5.0 * (std::f64::consts::TAU * 220.0 * t).sin(), "cv1" if (0.05..0.07).contains(&t) => 5.0, _ => 0.0 };
    let lit = |v: f64| move |id: &str, _: f64| if id == "cv1" { v } else { 0.0 };
    let ring_gate = |p: (&str, f64)| tone(&run("lowpass_gate", p, &[("mode", 2.0), r1, ("offset", 0.2)], &|id, t| if id == "cv1" { 5.0 } else if id == "in" && (0.2..0.2015).contains(&t) { 1.0 } else { 0.0 }, "out", 0.4));
    let open_gate = |p: (&str, f64)| tone(&run("lowpass_gate", p, &[("mode", 0.0)], &|id, t| if id == "cv1" { 7.0 } else { 0.2 * tap(id, t) }, "out", 0.3)).1;
    let wave = |y: &[f64]| { let m = y.iter().sum::<f64>() / y.len() as f64; (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / y.len() as f64).sqrt() };
    let after = |p: (&str, f64), mode: f64| run("lowpass_gate", p, &[("mode", mode)], &tap, "out", 0.8).chunks((SR / 220.0) as usize).map(wave).collect::<Vec<f64>>();
    // seconds from the loudest moment until a tenth of it
    let tail = |p: (&str, f64)| { let y = after(p, 1.0); let top = (0..y.len()).max_by(|a, b| y[*a].total_cmp(&y[*b])).unwrap(); y[top..].iter().position(|v| *v < 0.1 * y[top]).expect("still loud") as f64 / 220.0 };
    let quiet_tail = |p: (&str, f64)| after(p, 0.0)[66];
    let glow = |p: (&str, f64), v: f64| { let at = |n: &'static str| *run("lowpass_gate", p, &[], &lit(v), n, 0.05).last().unwrap(); (at("j2") - at("led3")) / 4.5e-3 };
    let sum_cv = |p: (&str, f64)| *run("lowpass_gate", p, &[], &lit(3.0), "co", 0.02).last().unwrap();
    println!("gate: whistle {:?}, tail {} s, LEDs {} mA at rest and {} at 10 V", ring_gate(none), tail(none), glow(none, 0.0), glow(none, 10.0));
    test("lowpass_gate", &[
        ("R12", 0.5, open_gate(("R12", 0.5)) / open_gate(none), 1.4, 1.6),
        ("C8 C9", 2.0, ring_gate(("C8 C9", 2.0)).0 / ring_gate(none).0, 0.46, 0.54),
        ("R16", 3.0, quiet_tail(("R16", 3.0)) / quiet_tail(none), 2.7, 3.1),
        ("R18", 3.0, ring_gate(("R18", 3.0)).1, 0.0, 0.01),
        ("R6", 2.0, glow(("R6", 2.0), 10.0) / glow(none, 10.0), 0.5, 0.6),
        ("R28", 2.0, sum_cv(("R28", 2.0)) / sum_cv(none), 0.49, 0.51),
        ("R30", 2.0, sum_cv(("R30", 2.0)) / sum_cv(none), 1.98, 2.02),
        ("V1_mem V2_mem", 0.33, tail(("V1_mem V2_mem", 0.33)) / tail(none), 0.3, 0.4),
    ]);
    // the Buzzy Filter: a click shows a whole curve (Hz of the top, its height, its sharpness, height at 16 kHz); a sine shows how loud it rings
    let buzzy_curve = |p: (&str, f64), node: &'static str, cut: f64| {
        let y = run("buzzy_filter", p, &[("cv_amount", 0.0), ("gain", 1.0), ("resonance", 0.0), ("cutoff", cut)], &|id: &str, t| if id == "in" && (0.2..0.2 + 1.0 / SR).contains(&t) { 1.0 } else { 0.0 }, node, 0.25);
        let y: Vec<f64> = y[(0.2 * SR) as usize - 1..].iter().map(|v| v - y[(0.2 * SR) as usize - 2]).collect();
        let at = |f: f64| { let (mut re, mut im) = (0.0, 0.0); for (i, v) in y.iter().enumerate() { let a = std::f64::consts::TAU * f * i as f64 / SR; re += v * a.cos(); im += v * a.sin(); } re.hypot(im) };
        let all: Vec<(f64, f64)> = (0..160).map(|i| 100.0 * 160f64.powf(i as f64 / 159.0)).map(|f| (f, at(f))).collect();
        let top = all.iter().fold((0.0, 0.0), |m: (f64, f64), v| if v.1 > m.1 { *v } else { m });
        let wide: Vec<f64> = all.iter().filter(|v| v.1 > top.1 / 2f64.sqrt()).map(|v| v.0).collect();
        (top.0, top.1, top.0 / (wide[wide.len() - 1] - wide[0]), all[159].1)
    };
    let buzzy_sine = |p: (&str, f64), node: &'static str, hz: f64, volts: f64, k: &[(&str, f64)]| {
        let y = run("buzzy_filter", p, k, &|id: &str, t| if id == "in" { volts * (std::f64::consts::TAU * hz * t).sin() } else { 0.0 }, node, 0.3);
        let y = &y[(0.2 * SR) as usize..];
        let part = |n: f64| { let (mut re, mut im) = (0.0, 0.0); for (i, v) in y.iter().enumerate() { let a = std::f64::consts::TAU * hz * n * i as f64 / SR; re += v * a.cos(); im += v * a.sin(); } re.hypot(im) };
        (y.iter().fold(f64::MIN, |m, v| m.max(*v)) - y.iter().fold(f64::MAX, |m, v| m.min(*v)), part(3.0) / part(1.0), part(21.0) / part(1.0))
    };
    let buzzy_pin = |p: (&str, f64), cut: f64, jack: f64| *run("buzzy_filter", p, &[("cv_amount", 1.0), ("cutoff", cut)], &|id, _| if id == "cv" { jack } else { 0.0 }, "c2", 0.05).last().unwrap();
    let rings = |p: (&str, f64)| buzzy_sine(p, "bp", 850.0, 0.05, &[("cv_amount", 0.0), ("gain", 1.0), ("resonance", 1.0), ("cutoff", 0.6)]).0;
    let square = |p: (&str, f64)| buzzy_sine(p, "out", 110.0, 0.5, &[("cv_amount", 0.0), ("gain", 1.0), ("resonance", 0.0), ("cutoff", 0.9), ("dist", 1.0)]);
    let (band, high) = (buzzy_curve(none, "bp", 0.6), buzzy_curve(none, "hp", 0.7));
    // the knob at the bottom really shuts it, and it never screams for ever: a click dies away with the resonance all the way up
    assert!(buzzy_curve(none, "lp", 0.2).3 < 2e-3 && (1.0..1.25).contains(&band.2), "{band:?}");
    let click = run("buzzy_filter", none, &[("cv_amount", 0.0), ("gain", 1.0), ("resonance", 1.0), ("cutoff", 0.6)], &|id: &str, t| if id == "in" && (0.2..0.2005).contains(&t) { 2.0 } else { 0.0 }, "bp", 1.0);
    let loud = |a: f64| { let s = &click[(a * SR) as usize..((a + 0.02) * SR) as usize]; s.iter().fold(f64::MIN, |m, v| m.max(*v)) - s.iter().fold(f64::MAX, |m, v| m.min(*v)) };
    println!("buzzy_filter: band {band:?}, high {high:?}, ringing {} V, after a click {:.3} {:.3} {:.4} V", rings(none), loud(0.21), loud(0.4), loud(0.95));
    assert!(loud(0.95) < 0.1 * loud(0.21));
    // "and the cutoff half an octave higher"
    assert!((1.35..1.48).contains(&(buzzy_curve(("R2", 2.0), "bp", 0.6).0 / band.0)));
    test("buzzy_filter", &[
        ("R2", 2.0, buzzy_curve(("R2", 2.0), "hp", 0.7).3 / high.3, 1.7, 2.0),
        ("C4 C5", 2.0, buzzy_curve(("C4 C5", 2.0), "bp", 0.6).0 / band.0, 0.48, 0.52),
        ("R23", 2.0, buzzy_curve(("R23", 2.0), "bp", 0.6).2 / band.2, 1.8, 2.2),
        ("R21 R22", 10.0, rings(("R21 R22", 10.0)) / rings(none), 1.3, 1.6),
        ("R18", 0.5, buzzy_pin(("R18", 0.5), 0.4, 0.0) - buzzy_pin(none, 0.4, 0.0), -0.2, -0.05),
        ("R20", 2.0, (buzzy_pin(("R20", 2.0), 0.3, 1.0) - buzzy_pin(("R20", 2.0), 0.3, 0.0)) / (buzzy_pin(none, 0.3, 1.0) - buzzy_pin(none, 0.3, 0.0)), 0.45, 0.65),
        ("R24", 0.1, square(("R24", 0.1)).1 / square(none).1, 0.7, 0.95),
        ("C8 C9", 4.0, square(("C8 C9", 4.0)).2 / square(none).2, 0.0, 0.4),
    ]);
    // the resonators: a click makes a filter ring, and the ring holds its whole curve. (Hz, height, sharpness)
    let bell = |p: (&str, f64)| {
        let y = run("resonators", p, &[("lfo_depth", 0.0), ("freq1", 0.5)], &|id: &str, t| if id == "in" && (0.3..0.3 + 1.0 / SR).contains(&t) { 1.0 } else { 0.0 }, "r1", 0.4);
        let y = &y[(0.299 * SR) as usize..];
        let curve: Vec<(f64, f64)> = (0..240).map(|i| 60.0 * 2f64.powf(i as f64 / 40.0)).map(|hz| {
            let (s, c) = y.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, v)| { let (a, b) = (std::f64::consts::TAU * hz * i as f64 / SR).sin_cos(); (s + (v - y[0]) * a, c + (v - y[0]) * b) });
            (hz, f64::hypot(s, c))
        }).collect();
        let top = curve.iter().fold((0.0, 0.0), |m, p| if p.1 > m.1 { *p } else { m });
        let wide: Vec<f64> = curve.iter().filter(|p| p.1 > top.1 / 2f64.sqrt()).map(|p| p.0).collect();
        (top.0, top.1, top.0 / (wide[wide.len() - 1] - wide[0]))
    };
    let lamp = |p: (&str, f64), knob: f64| run("resonators", p, &[("lfo_depth", 0.0), ("freq1", knob)], &|_, _| 0.0, "j1", 0.02).last().unwrap().log2();
    // turns of the triangle: the time from one lowest point to the next
    let period = |p: (&str, f64)| {
        let y = run("resonators", p, &[("lfo_speed", 1.0)], &|_, _| 0.0, "tri", 2.8 * p.1.min(1.0));
        let up: Vec<usize> = (1..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).collect();
        (up[1] - up[0]) as f64 / SR
    };
    let swing = |p: (&str, f64)| { let y = run("resonators", p, &[("lfo_speed", 1.0)], &|_, _| 0.0, "tri", 1.6); y.iter().fold(0.0f64, |m, v| m.max(*v)) - y.iter().fold(0.0f64, |m, v| m.min(*v)) };
    let (first, blunt) = (bell(none), bell(("C15", 0.25)));
    println!("resonator 1: {first:?}, with a quarter of C15 {blunt:?}, LFO {} V", swing(none));
    assert!((4.0..5.3).contains(&first.2) && (1.8..2.1).contains(&(blunt.0 / first.0)) && blunt.1 < first.1 && (13.0..14.0).contains(&swing(none)));
    // the cheap echo: 30 ms of 400 Hz and how loud the repeats are, how clean a steady tone is, and the hiss
    const TAU: f64 = std::f64::consts::TAU;
    let repeats = |p: (&str, f64), echo: f64| {
        let y = run("echo3205", p, &[("echo", echo), ("time", 0.3), ("jitter", 0.0)], &|id: &str, t| if id == "in" && t < 0.03 { 0.1 * (TAU * 400.0 * t).sin() } else { 0.0 }, "wet", 1.1);
        let loud = |a: f64| { let s = &y[(a * SR) as usize..((a + 0.0525) * SR) as usize]; (s.iter().map(|v| v * v).sum::<f64>() / s.len() as f64).sqrt() };
        loud(0.0525 * 17.0) / loud(0.0525)
    };
    let steady = |p: (&str, f64), hz: f64, volts: f64, time: f64| run("echo3205", p, &[("echo", 0.0), ("time", time), ("jitter", 0.0)], &|id: &str, t| if id == "in" { volts * (TAU * hz * t).sin() } else { 0.0 }, "wet", 1.0).split_off((0.5 * SR) as usize);
    let part = |y: &[f64], hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0f64, 0.0f64), |s, (i, v)| { let (x, c) = (TAU * hz * i as f64 / SR).sin_cos(); (s.0 + x * v, s.1 + c * v) }); a.hypot(b) };
    let dirt = |p: (&str, f64)| { let y = steady(p, 200.0, 0.3, 0.5); (2..8).map(|k| part(&y, 200.0 * k as f64).powi(2)).sum::<f64>().sqrt() / part(&y, 200.0) };
    let ghost = |p: (&str, f64)| part(&steady(p, 4500.0, 0.1, 1.0), 2048e3 / 25.0 / 3.585f64.exp2() - 4500.0); // the clock less the tone
    let hiss = |p: (&str, f64)| { let y = steady(p, 200.0, 0.0, 0.75); let m = y.iter().sum::<f64>() / y.len() as f64; y.iter().map(|v| (v - m).powi(2)).sum::<f64>().sqrt() };
    println!("echo: after 16 repeats x{} at 0.85, x{} at full; dirt {}", repeats(none, 0.85), repeats(none, 1.0), dirt(none));
    assert!(repeats(none, 0.85) < 0.3 && (1.0..1.5).contains(&repeats(none, 1.0)));
    test("echo3205", &[
        ("R20", 0.8, repeats(("R20", 0.8), 0.85), 1.05, 4.0),
        ("C4 C5", 0.4, ghost(("C4 C5", 0.4)) / ghost(none), 2.0, 4.0),
        ("R8", 1.7, dirt(("R8", 1.7)) / dirt(none), 5.0, 12.0),
        ("C9 C10 C11", 0.4, hiss(("C9 C10 C11", 0.4)) / hiss(none), 1.12, 1.3),
        ("R19", 0.7, repeats(("R19", 0.7), 1.0), 0.0, 0.1),
    ]);
    // the studio delay, side by side as well
    let rack = |p: (&str, f64), k: &[(&str, f64)], hz: f64, volts: f64, node: &str| {
        let k: Vec<_> = [("input", 1.0), ("mix", 1.0), ("rate", 0.0), ("depth", 0.0), ("jitter", 0.0), ("feedback", 0.0), ("time", 1.0), ("range", 1.0)].iter().map(|q| *k.iter().find(|o| o.0 == q.0).unwrap_or(q)).chain(k.iter().copied()).collect();
        run("rackdelay", p, &k, &|id: &str, t| if id == "in" { volts * (TAU * hz * t).sin() } else { 0.0 }, node, 0.9).split_off((0.6 * SR) as usize)
    };
    let heard = |p: (&str, f64), k: &[(&str, f64)], hz: f64, node: &str, at: f64| part(&rack(p, k, hz, 0.0346, node), at);
    let times = |f: &dyn Fn((&str, f64)) -> f64, p: (&str, f64)| f(p) / f(none);
    let rough = |p: (&str, f64), k: &[(&str, f64)], hz: f64, volts: f64, node: &str| { let y = rack(p, k, hz, volts, node); (2..8).map(|n| part(&y, hz * n as f64).powi(2)).sum::<f64>().sqrt() / part(&y, hz) };
    let left = |p: (&str, f64)| { // a burst with all of the echo fed back: what is there two seconds later
        let k = [("input", 1.0), ("mix", 1.0), ("rate", 0.0), ("depth", 0.0), ("jitter", 0.0), ("feedback", 1.0), ("time", 0.0), ("range", 1.0)];
        run("rackdelay", p, &k, &|id: &str, t| if id == "in" && t < 0.05 { 0.0346 * (TAU * 500.0 * t).sin() } else { 0.0 }, "out", 2.0).split_off((1.9 * SR) as usize).iter().fold(0.0f64, |m, v| m.max(v.abs()))
    };
    let notice = |p: (&str, f64)| {
        let k = [("input", 1.0), ("rate", 0.0), ("depth", 0.0), ("jitter", 0.0), ("feedback", 0.0), ("range", 0.0)];
        let y = run("rackdelay", p, &k, &|id: &str, t| if id == "in" { (if t < 0.3 { 0.01 } else { 0.1 }) * (TAU * 1000.0 * t).sin() } else { 0.0 }, "kc", 0.7);
        let mean = |i: usize| y[i..i + 192].iter().sum::<f64>() / 192.0;
        let at = (0.3 * SR) as usize; let (low, high) = (mean(at - 400), mean(y.len() - 192));
        (at..y.len() - 192).find(|i| mean(*i) > low + 0.9 * (high - low)).unwrap() as f64 - at as f64
    };
    let sways = |p: (&str, f64)| { // the clock with all the sway: how fast, how far, and its middle
        let y = run("rackdelay", p, &[("rate", 1.0), ("depth", 1.0), ("time", 1.0)], &|_, _| 0.0, "khz", 1.6).split_off((0.6 * SR) as usize);
        let (a, b) = y.iter().fold((f64::MAX, f64::MIN), |s, v| (s.0.min(*v), s.1.max(*v)));
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < (a + b) / 2.0 && y[*i] >= (a + b) / 2.0).collect();
        ((ups.len() - 1) as f64 * SR / (ups[ups.len() - 1] - ups[0]) as f64, b - a, (a + b) / 2.0)
    };
    // What the maker asks for with 24.5 mV in: level, and 50 Hz and 3 kHz against 700 Hz, in all five ranges
    let asked = |r: usize| { let k = [("range", r as f64)]; let a = [50.0, 700.0, 3000.0].map(|f| part(&rack(none, &k, f, 0.0346, "out"), f)); [20.0 * (a[1] / part(&(0..(0.3 * SR) as usize).map(|i| 0.1095 * (TAU * 700.0 * i as f64 / SR).sin()).collect::<Vec<_>>(), 700.0)).log10(), 20.0 * (a[0] / a[1]).log10(), 20.0 * (a[2] / a[1]).log10()] };
    let alias = [("time", 1.0)];
    let jobs: [Box<dyn Fn() -> [f64; 3] + Sync + '_>; 18] = [
        Box::new(|| [times(&|p| heard(p, &[("mix", 0.0)], 700.0, "out", 700.0), ("R9", 3.0)); 3]), Box::new(|| [times(&|p| heard(p, &[("bass", 1.0)], 300.0, "to", 300.0), ("C8 C9", 0.3)); 3]),
        Box::new(|| [left(("R17", 2.0)); 3]), Box::new(|| [left(none); 3]), Box::new(|| [times(&notice, ("C27", 10.0)); 3]),
        Box::new(|| [times(&|p| heard(p, &alias, 9000.0, "out", 18300.0) / heard(p, &alias, 9000.0, "out", 9000.0), ("C40 C41 C42 C43", 0.4)); 3]),
        Box::new(|| [times(&|p| rough(p, &[("range", 2.0)], 700.0, 0.1, "tap2"), ("R63", 3.0)); 3]), Box::new(|| [times(&|p| heard(p, &[], 700.0, "out", 700.0), ("R105", 20.0)); 3]),
        Box::new(|| [times(&|p| rough(p, &[], 60.0, 0.0346, "out"), ("C67", 0.1)); 3]), Box::new(|| [times(&|p| heard(p, &[], 3000.0, "out", 3000.0), ("R112", 10.0)); 3]),
        Box::new(|| [times(&|p| heard(p, &[("range", 4.0)], 3000.0, "out", 3000.0), ("C83 C84", 0.1)); 3]), Box::new(|| { let (a, b, c) = sways(none); [a, b, c] }), Box::new(|| [sways(("C90", 2.0)).0, sways(("R138", 4.0)).1, 0.0]),
        Box::new(|| asked(0)), Box::new(|| asked(1)), Box::new(|| asked(2)), Box::new(|| asked(3)), Box::new(|| asked(4)),
    ];
    let got: Vec<[f64; 3]> = std::thread::scope(|s| { let h: Vec<_> = jobs.iter().map(|f| s.spawn(f)).collect(); h.into_iter().map(|h| h.join().unwrap()).collect() });
    println!("studio delay: {got:.3?}");
    for (r, high) in [0.3, -0.3, -2.5, -3.1, -4.0].into_iter().enumerate() {
        let a = got[13 + r];
        assert!(a[0].abs() < 3.0 && (a[1] + 0.8).abs() < 2.0 && (a[2] - high).abs() < 2.0, "range {r}: {a:?}");
    }
    assert!((14.0..16.0).contains(&got[11][0]) && got[3][0] > 1.0);
    test("rackdelay", &[
        ("R9", 3.0, got[0][0], 0.5, 0.58),
        ("C8 C9", 0.3, got[1][0], 1.9, 2.5),
        ("R17", 2.0, got[2][0], 0.0, 0.01),
        ("C27", 10.0, got[4][0], 8.0, 14.0),
        ("C40 C41 C42 C43", 0.4, got[5][0], 4.0, 12.0),
        ("R63", 3.0, got[6][0], 10.0, 50.0),
        ("R105", 20.0, got[7][0], 0.4, 0.52),
        ("C67", 0.1, got[8][0], 8.0, 20.0),
        ("R112", 10.0, got[9][0], 2.0, 6.0),
        ("C83 C84", 0.1, got[10][0], 1.15, 1.35),
        ("C90", 2.0, got[12][0] / got[11][0], 0.48, 0.52),
        ("R138", 4.0, got[12][1] / got[11][1], 0.42, 0.53),
    ]);
    // the tape echo
    let tape = |p: (&str, f64), k: &[(&str, f64)], input: &(dyn Fn(&str, f64) -> f64 + Sync), node: &str, long: f64| {
        let k: Vec<_> = [("sens", 1.0), ("input", 0.5), ("rate", 0.5), ("wobble", 0.0), ("mix", 1.0), ("echo", 1.0), ("intensity", 0.0)].iter().map(|q| *k.iter().find(|o| o.0 == q.0).unwrap_or(q)).chain(k.iter().copied()).collect();
        run("tapeecho", p, &k, input, node, long)
    };
    let tape_tone = |p: (&str, f64), k: &[(&str, f64)], hz: f64, node: &str| tape(p, k, &|id: &str, t| if id == "in" { 0.03 * (TAU * hz * t).sin() } else { 0.0 }, node, 0.9).split_off((0.6 * SR) as usize);
    let tape_loud = |p: (&str, f64), k: &[(&str, f64)], hz: f64, node: &str| part(&tape_tone(p, k, hz, node), hz) / part(&tape_tone(none, k, hz, node), hz);
    let tape_react = |p: (&str, f64)| {
        let y = tape(p, &[], &|id: &str, t| if id == "in" { (if t < 0.4 { 0.005 } else { 0.05 }) * (TAU * 1000.0 * t).sin() } else { 0.0 }, "ck", 1.2);
        let mean = |i: usize| y[i..i + 192].iter().sum::<f64>() / 192.0;
        let at = (0.4 * SR) as usize; let (low, high) = (mean(at - 400), mean(y.len() - 192));
        (at..y.len() - 192).find(|i| mean(*i) > low + 0.9 * (high - low)).unwrap() as f64 - at as f64
    };
    let tape_glide = |p: (&str, f64)| { // an octave faster: when is most of the way done? It starts at the default rate, for a motor just switched on elsewhere would still be turning up
        let y = tape(p, &[("rate", 0.4)], &|id: &str, t| if id == "mod" && t > 0.1 { 1.0 } else { 0.0 }, "spd", 1.9);
        (y.iter().position(|v| *v > 1.6 * y[(0.05 * SR) as usize]).unwrap() as f64 / SR - 0.1).max(1e-3)
    };
    let tape_left = |p: (&str, f64)| part(&tape(p, &[("intensity", 1.0)], &|id: &str, t| if id == "in" && t < 0.05 { 0.03 * (TAU * 700.0 * t).sin() } else { 0.0 }, "out", 2.2).split_off((1.8 * SR) as usize), 700.0);
    let tape_grit = |p: (&str, f64)| { let y = tape_tone(p, &[], 60.0, "out"); (2..9).map(|n| part(&y, 60.0 * n as f64).powi(2)).sum::<f64>().sqrt() / part(&y, 60.0) };
    // its chorus, alone: how loud, how rough, how fast it sways
    let chorus_tone = |p: (&str, f64), hz: f64, volts: f64, node: &str| tape(p, &[("chorus", 1.0), ("sens", 0.0), ("input", 1.0), ("echo", 0.0)], &|id: &str, t| if id == "in" { volts * (TAU * hz * t).sin() } else { 0.0 }, node, 0.9).split_off((0.6 * SR) as usize);
    let wide = |y: &[f64]| { let m = y.iter().sum::<f64>() / y.len() as f64; (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / y.len() as f64).sqrt() };
    let chorus_rough = |p: (&str, f64)| { let y = chorus_tone(p, 100.0, 1.0, "q1a"); let m = y.iter().sum::<f64>() / y.len() as f64; let y: Vec<f64> = y.iter().map(|v| v - m).collect(); (2..9).map(|n| part(&y, 100.0 * n as f64).powi(2)).sum::<f64>().sqrt() / part(&y, 100.0) };
    let chorus_sway = |p: (&str, f64)| { let y = tape(p, &[("chorus", 1.0), ("chorus_int", 1.0)], &|_, _| 0.0, "lt2", 2.6).split_off((0.6 * SR) as usize); let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).collect(); (ups[ups.len() - 1] - ups[0]) as f64 / (ups.len() - 1) as f64 / SR };
    let tape_jobs: [Box<dyn Fn() -> f64 + Sync + '_>; 17] = [
        Box::new(|| tape_loud(("R304", 3.0), &[], 700.0, "io")), Box::new(|| tape_react(("C35", 5.0)) / tape_react(none)), Box::new(|| tape_loud(("C43", 0.2), &[("rate", 0.0)], 5000.0, "ro")), Box::new(|| tape_loud(("C43", 0.2), &[("rate", 1.0)], 5000.0, "ro")),
        Box::new(|| tape_glide(("INERTIA", 0.1)) / tape_glide(none)), Box::new(|| tape_loud(("C65", 10.0), &[("mode", 2.0)], 5000.0, "po")), Box::new(|| tape_loud(("R112", 3.0), &[], 5000.0, "po")), Box::new(|| tape_loud(("R112", 3.0), &[], 100.0, "po")),
        Box::new(|| tape_grit(("C88", 0.1)) / tape_grit(none)), Box::new(|| tape_left(("VR11", 2.0)) / tape_left(none)), Box::new(|| tape_loud(("C411 C412", 0.3), &[("bass", 1.0)], 300.0, "zo")), Box::new(|| tape_loud(("R139", 3.0), &[], 700.0, "out")),
        Box::new(|| wide(&chorus_tone(("R14", 0.3), 1000.0, 3.0, "go")) / wide(&chorus_tone(none, 1000.0, 3.0, "go"))), Box::new(|| chorus_rough(("VR3b", 2.0)) / chorus_rough(none)), Box::new(|| wide(&chorus_tone(("C11 C12 C13 C17 C18 C19", 0.5), 8000.0, 0.3, "cq")) / wide(&chorus_tone(none, 8000.0, 0.3, "cq"))),
        Box::new(|| chorus_sway(("C25", 3.0)) / chorus_sway(none)), Box::new(|| chorus_sway(none)),
    ];
    let taped: Vec<f64> = std::thread::scope(|s| { let h: Vec<_> = tape_jobs.iter().map(|f| s.spawn(f)).collect(); h.into_iter().map(|h| h.join().unwrap()).collect() });
    println!("tape echo: {taped:.3?}");
    // the motor is only part of the way to either speed by then; settled, it is 0.45 against 0.73
    assert!(taped[2] < 0.9 * taped[3] && (taped[7] - 1.0).abs() < 0.05 && (0.25..0.35).contains(&taped[16]));
    test("tapeecho", &[
        ("R304", 3.0, taped[0], 0.48, 0.54),
        ("C35", 5.0, taped[1], 4.0, 6.0),
        ("C43", 0.2, taped[2], 0.3, 0.6),
        ("INERTIA", 0.1, taped[4], 0.08, 0.12),
        ("C65", 10.0, taped[5], 0.2, 0.5),
        ("R112", 3.0, taped[6], 1.5, 2.2),
        ("C88", 0.1, taped[8], 2.0, 4.0),
        ("VR11", 2.0, taped[9], 0.0, 0.05),
        ("C411 C412", 0.3, taped[10], 1.8, 2.5),
        ("R139", 3.0, taped[11], 0.3, 0.36),
        ("R14", 0.3, taped[12], 1.8, 2.6),
        ("VR3b", 2.0, taped[13], 5.0, 200.0),
        ("C11 C12 C13 C17 C18 C19", 0.5, taped[14], 2.5, 8.0),
        ("C25", 3.0, taped[15], 2.8, 3.2),
    ]);
    // the tape machine and the echo with free heads
    let free = |kind: &str, p: (&str, f64), k: &[(&str, f64)], hz: f64, node: &str| {
        let k: Vec<_> = [("wobble", 0.0), ("age", 0.0)].iter().chain(k).copied().collect();
        let y = run(kind, p, &k, &|id: &str, t| if id == "in" { 0.5 * (TAU * hz * t).sin() } else { 0.0 }, node, 0.9).split_off((0.6 * SR) as usize);
        part(&y, hz)
    };
    let ratio = |kind: &str, p: (&str, f64), k: &[(&str, f64)], hz: f64, node: &str| free(kind, p, k, hz, node) / free(kind, none, k, hz, node);
    // the speed an octave up: when is it most of the way there
    let arrives = |kind: &str, p: (&str, f64), k: &[(&str, f64)], node: &str| {
        let y = run(kind, p, k, &|id: &str, t| if id == "mod" && t > 0.1 { 1.0 } else { 0.0 }, node, 1.9);
        let (a, b) = (y[(0.05 * SR) as usize], y[y.len() - 1]);
        (y.iter().position(|v| (*v - a) / (b - a) > 0.6).unwrap() as f64 / SR - 0.1).max(1e-3)
    };
    let slides = |factor: f64| { // head 1 from one end of the rail to the other: seconds until most of the way
        let mut spec = blocks::spec("tapeloop").unwrap();
        spec.outputs = vec![circuit_engine::block::Port { id: "p1".into(), signal: "audio".into() }];
        let bom = [("MASS1".to_string(), format!("{}", 1e-7 * factor))].into_iter().collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let mut k: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
        let place = spec.knobs.iter().position(|k| k.id == "place1").unwrap();
        let mut y = [0.0];
        k[place] = 0.0;
        for _ in 0..SR as usize { c.eval(&[0.0; 2], &k, &mut y); c.commit(); }
        assert!((y[0] - 5.0).abs() < 0.1, "{y:?}");
        k[place] = 1.0;
        (0..SR as usize).find(|_| { c.eval(&[0.0; 2], &k, &mut y); c.commit(); y[0] > 122.0 }).unwrap() as f64 / SR
    };
    let slow = [("speed", 0.25)];
    let jobs: [Box<dyn Fn() -> f64 + Sync + '_>; 8] = [
        Box::new(|| ratio("tapedeck", ("C1", 0.3), &slow, 6000.0, "out")), Box::new(|| arrives("tapedeck", ("INERTIA", 0.1), &[], "spd") / arrives("tapedeck", none, &[], "spd")), Box::new(|| ratio("tapedeck", ("C11", 0.5), &[], 700.0, "out")),
        Box::new(|| arrives("tapeloop", ("INERTIA", 0.1), &[], "spd") / arrives("tapeloop", none, &[], "spd")), Box::new(|| ratio("tapeloop", ("C11", 0.5), &[("repeats", 0.0)], 700.0, "head1")), Box::new(|| ratio("tapeloop", ("C2", 4.0), &[], 60.0, "hc")), Box::new(|| ratio("tapeloop", ("C3", 4.0), &[], 5000.0, "hc")),
        Box::new(|| ratio("tapeloop", ("C1", 0.3), &[("speed", 0.33), ("repeats", 0.0)], 6000.0, "head1")),
    ];
    let got: Vec<f64> = std::thread::scope(|s| { let h: Vec<_> = jobs.iter().map(|f| s.spawn(f)).collect(); h.into_iter().map(|h| h.join().unwrap()).collect() });
    println!("tape machine and free heads: {got:.3?}");
    test("tapedeck", &[("C1", 0.3, got[0], 0.3, 0.75), ("INERTIA", 0.1, got[1], 0.07, 0.13), ("C11", 0.5, got[2], 1.8, 2.1)]);
    test("tapeloop", &[("C1", 0.3, got[7], 0.3, 0.75), ("INERTIA", 0.1, got[3], 0.07, 0.13), ("MASS1", 0.1, slides(0.1) / slides(1.0), 0.07, 0.13), ("C11", 0.5, got[4], 1.8, 2.1), ("C2", 4.0, got[5], 1.3, 4.0), ("C3", 4.0, got[6], 0.2, 0.6)]);
    // the big echo, all runs side by side: they are long
    let echo = |p: (&str, f64), k: &[(&str, f64)], hz: f64, long: f64, node: &str| {
        let k: Vec<_> = [("jitter", 0.0), ("sway", 0.0), ("feedback", 0.0)].iter().chain(k).copied().collect();
        run("echo3005", p, &k, &|id: &str, t| if id == "in" && t < long { 0.1 * (TAU * hz * t).sin() } else { 0.0 }, node, 1.0).split_off((0.5 * SR) as usize)
    };
    let clock = 1e3 * run("echo3005", none, &[("time", 1.0), ("sway", 0.0)], &|_, _| 0.0, "khz", 0.6).last().unwrap();
    let ring = |p: (&str, f64)| { // one short burst, and how loud it still is after ten repeats
        let y = run("echo3005", p, &[("jitter", 0.0), ("sway", 0.0), ("feedback", 1.0), ("time", 0.2)], &|id: &str, t| if id == "in" && t < 0.05 { 0.15 * (TAU * 400.0 * t).sin() } else { 0.0 }, "eff", 1.4);
        let loud = |i: f64| part(&y[(i * 0.115 * SR) as usize..((i + 1.0) * 0.115 * SR) as usize], 400.0);
        loud(11.0) / loud(1.0)
    };
    let quick = |p: (&str, f64)| { // how long the compressor takes to notice that it got louder
        let y = run("echo3005", p, &[("jitter", 0.0), ("sway", 0.0), ("feedback", 0.0)], &|id: &str, t| if id == "in" { (if t < 0.1 { 0.02 } else { 0.3 }) * (TAU * 1000.0 * t).sin() } else { 0.0 }, "k1", 0.6);
        let mean = |i: usize| y[i..i + 192].iter().sum::<f64>() / 192.0;
        let (low, high) = (mean(18000), mean(y.len() - 192));
        (19200..y.len() - 192).find(|i| mean(*i) > low + 0.9 * (high - low)).unwrap() as f64 - 19200.0
    };
    let sway = |p: (&str, f64)| { // the clock with vibrato: how fast and how far
        let y = run("echo3005", p, &[("sway", 1.0), ("vibrato", 1.0)], &|_, _| 0.0, "khz", 2.2).split_off((0.8 * SR) as usize);
        let (a, b) = y.iter().fold((f64::MAX, f64::MIN), |s, v| (s.0.min(*v), s.1.max(*v)));
        let ups: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < (a + b) / 2.0 && y[*i] >= (a + b) / 2.0).collect();
        ((ups.len() - 1) as f64 * SR / (ups[ups.len() - 1] - ups[0]) as f64, (b - a) / (a + b))
    };
    let filth = |p: (&str, f64)| { let y = echo(p, &[("time", 0.5)], 60.0, 9.0, "eff"); (2..8).map(|k| part(&y, 60.0 * k as f64).powi(2)).sum::<f64>().sqrt() / part(&y, 60.0) };
    let at = |p: (&str, f64), k: &[(&str, f64)], hz: f64, heard: f64| part(&echo(p, k, hz, 9.0, "eff"), heard);
    let slow = [("time", 1.0)];
    let both = |what: &(dyn Fn((&str, f64)) -> f64 + Sync), p: (&str, f64)| what(p) / what(none);
    let last: [Box<dyn Fn() -> f64 + Sync + '_>; 12] = [
        Box::new(|| both(&|p| at(p, &[("level", 0.0)], 400.0, 400.0), ("R3", 2.0))), Box::new(|| ring(("R5", 3.0))), Box::new(|| both(&|p| at(p, &[], 2500.0, 2500.0), ("C19 C20", 0.1))),
        Box::new(|| both(&quick, ("C6", 5.0))), Box::new(|| both(&|p| at(p, &slow, 7000.0, clock - 7000.0), ("C10 C11 C13", 0.4))), Box::new(|| both(&|p| at(p, &[], 400.0, 400.0), ("R25", 0.5))),
        Box::new(|| both(&|p| at(p, &slow, 3000.0, clock - 3000.0), ("C31 C32 C27 C28", 0.5))), Box::new(|| both(&filth, ("C23", 0.1))), Box::new(|| both(&|p| at(p, &[], 400.0, 400.0), ("R34", 2.0))),
        Box::new(|| both(&|p| sway(p).0, ("C39 C40", 2.0))), Box::new(|| both(&|p| sway(p).1, ("C41", 10.0))), Box::new(|| ring(none)),
    ];
    let got: Vec<f64> = std::thread::scope(|s| { let h: Vec<_> = last.iter().map(|f| s.spawn(f)).collect(); h.into_iter().map(|h| h.join().unwrap()).collect() });
    println!("big echo: slowest clock {clock} Hz, hints {got:.3?}");
    assert!((9.9e3..10.1e3).contains(&clock) && (1.5..20.0).contains(&got[11]));
    test("echo3005", &[
        ("R3", 2.0, got[0], 1.95, 2.05),
        ("R5", 3.0, got[1], 0.0, 0.05),
        ("C19 C20", 0.1, got[2], 1.25, 1.45),
        ("C6", 5.0, got[3], 4.4, 5.6),
        ("C10 C11 C13", 0.4, got[4], 20.0, 60.0),
        ("R25", 0.5, got[5], 3.5, 4.1),
        ("C31 C32 C27 C28", 0.5, got[6], 7.0, 18.0),
        ("C23", 0.1, got[7], 10.0, 30.0),
        ("R34", 2.0, got[8], 1.2, 1.35),
        ("C39 C40", 2.0, got[9], 0.48, 0.52),
        ("C41", 10.0, got[10], 0.15, 0.3),
    ]);
    test("resonators", &[
        ("R4", 0.5, bell(("R4", 0.5)).1 / first.1, 1.8, 2.1),
        ("C15 C18", 2.0, bell(("C15 C18", 2.0)).0 / first.0, 0.48, 0.52),
        ("C15", 0.25, blunt.2 / first.2, 0.45, 0.62),
        ("R15", 0.5, (lamp(("R15", 0.5), 0.6) - lamp(("R15", 0.5), 0.4)) / (lamp(none, 0.6) - lamp(none, 0.4)), 0.47, 0.55),
        ("C22", 0.1, period(none) / period(("C22", 0.1)), 9.8, 10.2),
        ("R37", 0.5, swing(("R37", 0.5)) / swing(none), 0.48, 0.52),
    ]);
    // the gritty twin filters: pitch and volts of either whistle, and how many octaves the knob covers
    let mut early_ms = vec![];
    for (side, r1, r3, caps, early, late, knob, r_in, small) in [("hp", "IC9_R1", "IC9_R3", "C26 C15", "R101", "R106", "R91", "R100", "hi"), ("lp", "IC10_R1", "IC10_R3", "C29 C28", "R116", "R113", "R129", "R108", "li")] {
        let sing = |p: (&str, f64), cut: f64, peak: f64| {
            let (c, k) = (format!("{side}_cutoff"), format!("{side}_peak"));
            let open = if side == "hp" { [("lp_cutoff", 1.0), ("lp_peak", 0.0)] } else { [("hp_cutoff", 0.0), ("hp_peak", 0.0)] };
            tone(&run("gritty_twin", p, &[open[0], open[1], (&c, cut), (&k, peak)], &push, side, 0.3))
        };
        let octaves = |p: (&str, f64)| (sing(p, 0.6, 1.0).0 / sing(p, 0.4, 1.0).0).log2();
        let level = |p: (&str, f64)| size("gritty_twin", p, &[], 1.0, small);
        println!("gritty twin {side}: {:?} at 5, {} octaves from 4 to 6, volts by peak {:?}", sing(none, 0.5, 1.0), octaves(none), [0.6, 0.7, 0.75, 0.8].map(|q| sing(none, 0.5, q).1));
        assert!((495.0..505.0).contains(&sing(none, 0.5, 1.0).0), "the service manual's adjustment");
        assert!(sing(none, 0.5, 0.7).1 < 0.01 && sing(none, 0.5, 0.8).1 > 0.05);
        early_ms.extend([
            (r1, 2.0, octaves((r1, 2.0)) / octaves(none), 0.48, 0.56),
            (r3, 2.0, sing((r3, 2.0), 0.5, 1.0).0 / sing(none, 0.5, 1.0).0, 0.29, 0.33),
            (caps, 2.0, sing((caps, 2.0), 0.5, 1.0).0 / sing(none, 0.5, 1.0).0, 0.48, 0.52),
            (early, 0.5, sing((early, 0.5), 0.5, 0.6).1, 0.05, 1.0),
            (late, 2.0, sing((late, 2.0), 0.5, 1.0).1, 0.0, 0.01),
            (knob, 2.0, octaves((knob, 2.0)) / octaves(none), 0.47, 0.56),
            (r_in, 0.5, level((r_in, 0.5)) / level(none), 1.8, 2.05),
        ]);
    }
    test("gritty_twin", &early_ms);
    // the Bass++ drum: one hit; pitch between hits, how fast the envelope falls, and the loudest moment of shell or stick
    let hit = |p: (&str, f64), knobs: &[(&str, f64)], node: &str| run("basspp", p, knobs, &|id, t| if id == "trig" && t > 0.02 { 5.0 } else { 0.0 }, node, 0.25);
    let hum = |p: (&str, f64)| tone(&run("basspp", p, &[("pitch", 0.1), ("sweep", 0.0)], &|_, _| 0.0, "vco", 0.12)).0;
    let fade = |p: (&str, f64)| { let y = hit(p, &[("decay", 0.05)], "env"); let at = |t: f64| y[(t * SR) as usize]; 0.1 / (at(0.05) / at(0.15)).ln() };
    let peak = |p: (&str, f64), knobs: &[(&str, f64)]| hit(p, knobs, "mo").iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let ring = |p: (&str, f64)| { let y = hit(p, &[("impact", 0.0), ("pitch", 0.3)], "x2"); let y = &y[(0.03 * SR) as usize..(0.1 * SR) as usize]; let m = y.iter().sum::<f64>() / y.len() as f64; (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / y.len() as f64).sqrt() };
    println!("Bass++: hums at {}, fades in {} s, stick {} V, shell {} V", hum(none), fade(none), peak(none, &[("shell", 0.0)]), ring(none));
    test("basspp", &[
        ("C11", 2.0, fade(("C11", 2.0)) / fade(none), 1.9, 2.1),
        ("C2", 2.0, hum(("C2", 2.0)) / hum(none), 0.48, 0.52),
        ("R6", 2.0, hum(("R6", 2.0)) / hum(none), 1.9, 2.1),
        ("R18", 2.0, ring(("R18", 2.0)) / ring(none), 0.45, 0.56),
        ("R25", 0.5, peak(("R25", 0.5), &[("shell", 0.0)]) / peak(none, &[("shell", 0.0)]), 1.6, 1.72),
    ]);
    // the pedals: how loud a sine is at a node, against the same with the printed parts
    let at = |kind: &str, p: (&str, f64), k: &[(&str, f64)], hz: f64, volts: f64, node: &str| {
        // one period's share of the tone itself, over the last 50 ms
        let y = run(kind, p, k, &sine(hz, volts), node, 0.25);
        let y = &y[y.len() - (0.05 * SR) as usize..];
        let (s, c) = y.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, v)| { let a = 2.0 * std::f64::consts::PI * hz * i as f64 / SR; (s + v * a.sin(), c + v * a.cos()) });
        2.0 * (s * s + c * c).sqrt() / y.len() as f64
    };
    let part = |kind: &str, p: (&str, f64), k: &[(&str, f64)], hz: f64, volts: f64, node: &str| at(kind, p, k, hz, volts, node) / at(kind, none, k, hz, volts, node);
    let middle = [("tone", 0.5)];
    let blend: Vec<f64> = [100.0, 300.0, 500.0, 640.0, 800.0, 1000.0, 1200.0, 3000.0].iter().map(|hz| at("fuzz4", none, &middle, *hz, 1e-4, "tw") / at("fuzz4", none, &middle, *hz, 1e-4, "c3")).collect();
    let (all, down) = ([("distortion", 1.0)], [("filter", 1.0)]);
    println!("pedals: tone in the middle {blend:.3?}; gain of the germanium one {} at 2 kHz, {} at 100 Hz; of the other {} at 1 kHz", at("opdist", none, &all, 2e3, 1e-4, "o") / 1e-4, at("opdist", none, &all, 100.0, 1e-4, "o") / 1e-4,
        at("filtdist", none, &all, 1e3, 1e-4, "o") / 1e-4);
    assert!(blend[4] < 0.7 * blend[0] && blend[4] < 0.7 * blend[7] && blend[4] < blend[2] && blend[4] < blend[6]);
    test("fuzz4", &[
        ("R1", 2.0, part("fuzz4", ("R1", 2.0), &[], 500.0, 1e-3, "c1"), 0.5, 0.62),
        ("C11", 0.39, part("fuzz4", ("C11", 0.39), &middle, 800.0, 1e-4, "tw"), 1.2, 2.5),
        ("R23", 2.0, part("fuzz4", ("R23", 2.0), &[], 500.0, 0.1, "out"), 0.45, 0.55),
    ]);
    test("opdist", &[
        ("R6", 2.0, part("opdist", ("R6", 2.0), &all, 2e3, 1e-4, "o"), 0.45, 0.6),
        ("C4", 2.0, part("opdist", ("C4", 2.0), &all, 100.0, 1e-4, "o"), 1.8, 2.05),
        ("C7", 10.0, part("opdist", ("C7", 10.0), &[("distortion", 0.0)], 5e3, 0.05, "out"), 0.2, 0.8),
    ]);
    test("filtdist", &[
        ("R7", 12.0, part("filtdist", ("R7", 12.0), &[("distortion", 0.5)], 5e3, 1e-4, "o"), 0.1, 0.5),
        ("C7 C8", 0.2, part("filtdist", ("C7 C8", 0.2), &[], 100.0, 1e-4, "o"), 0.2, 0.6),
        ("C11", 2.0, part("filtdist", ("C11", 2.0), &down, 2e3, 0.01, "t"), 0.48, 0.52),
    ]);
    // it rings but never whistles by itself
    let left = |from: f64| { let y = run("brass_filter", none, &[r1, ("cutoff", 0.7)], &push, "lp", 0.4); y[(from * SR) as usize..][..4000].iter().fold(0.0f64, |m, v| m.max(v.abs())) };
    assert!(left(0.3) < 0.01 * left(0.0), "{} {}", left(0.0), left(0.3));
}

#[test]
fn what_the_growler_hints_promise_is_true() {
    for (kind, caps, divider, out, less) in [("growler_parts", "U3_c U4_c", "R13", "C6", 0.02), ("growler_euro", "DA3_c DA4_c", "R30", "C12", 0.005)] {
    use circuit_engine::{block::Block, circuit::expr};
    let spec = blocks::spec(kind).unwrap();
    const SR: f64 = 192e3;
    // level that comes through at one frequency
    let level = |parts: &str, k: f64, knobs: &[(&str, f64)], hz: f64, volts: f64| {
        let bom = parts.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * k))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| knobs.iter().find(|k| k.0 == q.id).map_or(q.default, |k| k.1)).collect();
        let (mut o, mut sum, n) = ([0.0], [0.0; 2], (0.2 * SR) as usize);
        for i in 0..n {
            let (s, cos) = (2.0 * std::f64::consts::PI * hz * i as f64 / SR).sin_cos();
            c.eval(&[volts * s, 0.0], &k, &mut o);
            c.commit();
            if i >= n / 2 {
                sum = [sum[0] + o[0] * s, sum[1] + o[0] * cos];
            }
        }
        sum[0].hypot(sum[1]) / n as f64 * 4.0 / volts
    };
    // where the level has fallen to half, in octaves above 50 Hz
    let corner = |parts: &str, k: f64| {
        let low = level(parts, k, &[("resonance", 0.3)], 20.0, 0.1);
        (0..60).map(|i| i as f64 / 6.0).find(|o| level(parts, k, &[("resonance", 0.3)], 50.0 * o.exp2(), 0.1) < 0.5 * low).unwrap()
    };
    let plain = corner("", 1.0);
    let measured = [
        (caps, 2.0, plain - corner(caps, 2.0), 0.8, 1.2),
        (divider, 2.0, plain - corner(divider, 2.0), 0.3, 1.0),
        (out, less, level(out, less, &[], 40.0, 0.1) / level("", 1.0, &[], 40.0, 0.1), 0.3, 0.6),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings(kind).iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("corner {plain:.2} octaves above 50 Hz; {measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
    if kind != "growler_parts" { continue }
    // the diodes: a whistle left to itself is much quieter with them
    let whistle = |limiter: f64| {
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &Default::default()).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| match q.id.as_str() { "resonance" => 1.0, "limiter" => limiter, "drive" => 1.0, _ => q.default }).collect();
        let (mut o, n) = ([0.0], (0.3 * SR) as usize);
        (0..n).map(|i| { c.eval(&[if i < 200 { 2.0 } else { 0.0 }, 0.0], &k, &mut o); c.commit(); if i > n * 3 / 4 { o[0].abs() } else { 0.0 } }).fold(0.0, f64::max)
    };
    println!("whistle at full resonance, limiter off and on: {} V {} V", whistle(0.0), whistle(1.0));
    assert!(whistle(1.0) < 0.7 * whistle(0.0));
    }
}

#[test]
fn what_the_chip_vco_hints_promise_is_true() {
    use circuit_engine::{block::Block, circuit::expr};
    const SR: f64 = 192e3;
    const JACKS: usize = 8;
    let spec = blocks::spec("chip_vco").unwrap();
    // `x`: volts in [voct, .., fm, pwm_in]; the first 0.25 s, in which the waves find their middle, are left out
    let run = |parts: &str, k: f64, x: &dyn Fn(f64) -> [f64; JACKS]| {
        let bom = parts.split_whitespace().map(|r| (r.to_string(), format!("{:e}", expr::value(&spec.parts.iter().find(|p| p.id == r).unwrap().value).unwrap() * k))).collect();
        let mut c = circuit_engine::circuit::Circuit::build(&spec, &bom).unwrap();
        c.prepare(SR);
        let k: Vec<f64> = spec.knobs.iter().map(|q| q.default).collect();
        (0..(0.5 * SR) as usize).map(|i| { let mut o = [0.0; 3]; c.eval(&x(i as f64 / SR), &k, &mut o); c.commit(); o }).skip((0.25 * SR) as usize).collect::<Vec<_>>()
    };
    let jack = |n: usize, v: f64| move |_: f64| { let mut x = [0.0; JACKS]; x[0] = 2.0; x[n] = v; x };
    let periods = |y: &[[f64; 3]]| {
        let ups: Vec<f64> = y.windows(2).enumerate().filter(|(_, w)| w[0][1] < 0.0 && w[1][1] >= 0.0).map(|(i, w)| i as f64 - w[0][1] / (w[1][1] - w[0][1])).collect();
        ups.windows(2).map(|u| SR / (u[1] - u[0])).collect::<Vec<f64>>()
    };
    let pitch = |parts: &str, k: f64, volts: f64| { let p = periods(&run(parts, k, &jack(0, volts))); (p.iter().sum::<f64>() / p.len() as f64).log2() };
    let size = |parts: &str, k: f64, wave: usize| { let y = run(parts, k, &jack(0, 2.0)); y.iter().fold(f64::MIN, |m, y| m.max(y[wave])) - y.iter().fold(f64::MAX, |m, y| m.min(y[wave])) };
    let width = |parts: &str, k: f64, v: f64| { let y = run(parts, k, &jack(3, v)); y.iter().filter(|y| y[2] < 0.0).count() as f64 / y.len() as f64 };
    let fm = |parts: &str, k: f64| {
        let p = periods(&run(parts, k, &|t| [2.0, 0.0, 5.0 * (2.0 * std::f64::consts::PI * 8.0 * t).sin(), 0.0, 0.0, 0.0, 0.0, 0.0]));
        p.iter().fold(f64::MIN, |m, v| m.max(*v)) - p.iter().fold(f64::MAX, |m, v| m.min(*v))
    };
    // strength of the lowest harmonic of the sawtooth at 55 Hz
    let bottom = |parts: &str, k: f64| {
        let y = run(parts, k, &jack(0, 0.0));
        let n = (SR / 55.0 * 13.0) as usize;
        let (s, c) = y[..n].iter().enumerate().fold((0.0, 0.0), |a, (i, y)| { let (s, c) = (2.0 * std::f64::consts::PI * 55.0 * i as f64 / SR).sin_cos(); (a.0 + s * y[0], a.1 + c * y[0]) });
        f64::hypot(s, c)
    };
    let octave = |parts: &str, k: f64| pitch(parts, k, 3.0) - pitch(parts, k, 2.0);
    let measured = [
        ("R5", 2.0, octave("R5", 2.0), 0.48, 0.52),
        ("R11", 2.0, pitch("", 1.0, 2.0) - pitch("R11", 2.0, 2.0), 0.95, 1.05),
        ("R12", 2.0, fm("R12", 2.0) / fm("", 1.0), 0.45, 0.55),
        ("R2", 1.1, octave("R2", 1.1), 0.88, 0.93),
        ("C7", 2.0, pitch("", 1.0, 2.0) - pitch("C7", 2.0, 2.0), 0.95, 1.05),
        ("C14", 0.01, bottom("C14", 0.01) / bottom("", 1.0), 0.05, 0.3),
        ("R14", 2.0, size("R14", 2.0, 1) / size("", 1.0, 1), 0.73, 0.77),
        ("R32", 0.5, size("R32", 0.5, 2) / size("", 1.0, 2), 0.48, 0.52),
        ("R27", 2.0, (width("R27", 2.0, 2.0) - width("", 1.0, 0.0)) / (width("", 1.0, 2.0) - width("", 1.0, 0.0)), 0.47, 0.53),
    ];
    let offered: Vec<(String, f64)> = schematic::drawings("chip_vco").iter().flat_map(|p| &p.zones).flat_map(|z| &z.tries).map(|t| (t.parts.join(" "), t.times)).collect();
    println!("{measured:?}");
    assert!(offered.iter().all(|o| measured.iter().any(|m| m.0 == o.0 && m.1 == o.1)) && offered.len() == measured.len(), "{offered:?}");
    assert!(measured.iter().all(|m| (m.3..=m.4).contains(&m.2)), "{measured:?}");
}

#[test]
fn the_chip_vco_opens_page_by_page() {
    let mut w = Screen::new();
    w.p = PatcherParams::starting_with(doc::factory().into_iter().find(|d| d.name.starts_with("Digisound 80 osc")).unwrap());
    let set = |w: &Screen, id: &str, knob: &str| w.doc().patch.blocks.iter().find(|b| b.id == id).unwrap().knobs.get(knob).copied();
    assert_eq!(set(&w, "osc", "fine").unwrap_or(0.5), 0.5);
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.shot("12_chip_vco_patch");
    w.click("open", 0);
    w.player.note_on(33, 0.5);
    for (n, page, sign) in [(0, "Pitch", "AS3340"), (1, "Waves", "U2D"), (2, "Sync and pulse width", "R27")] {
        w.click(page, 0);
        let sound = (0..8).map(|_| w.play(1100)).fold(0.0, f32::max);
        assert!(sound > 0.01 && !w.find(sign).is_empty(), "{page}: {sound}");
        w.shot(&format!("12_chip_vco_{n}"));
    }
}

#[test]
fn the_growler_opens_page_by_page() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name == "Polivoks filter, part by part").unwrap();
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.shot("11_growler_patch");
    w.click("open", 0);
    w.player.note_on(33, 0.5);
    for (n, page, sign) in [(0, "Filter", "R25"), (1, "Inside the two op-amps", "U3_out"), (2, "Cutoff control", "IS")] {
        w.click(page, 0);
        let sound = (0..8).map(|_| w.play(1100)).fold(0.0, f32::max);
        assert!(sound > 0.01 && !w.find(sign).is_empty(), "{page}: {sound}");
        w.shot(&format!("11_growler_{n}"));
    }
}

#[test]
fn the_three_newer_filters_open_page_by_page() {
    for (name, shot, pages) in [
        ("Gas tube oscillator", "11e_tube", [("Keyboard and grid", "RK2"), ("The gas tube", "V2"), ("Clipping stage", "V1B")]),
        ("ARP 2600 voice with its own envelopes, part by part", "11h_arp", [("Key", "Q1"), ("Attack on and off", "R13"), ("One voltage", "C1")]),
        ("ARP 2600 voice with its own envelopes, part by part", "11i_arp", [("Key", "CR22"), ("One voltage", "R180"), ("The simple envelope", "C69")]),
        ("Balanced tube amplifier", "11g_tube", [("One becomes two", "R15"), ("Two tubes", "VR2"), ("What is left", "T_core")]),
        ("One-tube band-pass filter", "11f_tube", [("The tube", "V1"), ("Twin T", "R9"), ("Light and output", "V2_mem")]),
        ("Jupiter-4 oscillator", "11c_jp4", [("What sets the pitch", "R1"), ("Volts into speed", "Q19"), ("Pulses and counter", "CORE")]),
        ("Jupiter-4 oscillator", "11d_jp4", [("How tall the sawtooth gets", "R16"), ("Waves and sub-oscillator", "IC10"), ("Volts into speed", "R7")]),
        ("Erica Synths Polivoks filter", "11b_euro", [("Filter", "R25"), ("Output", "SW1b"), ("Cutoff control", "IS")]),
        ("Minimoog filter,", "13_ladder", [("Ladder", "Q4"), ("Input and output", "R29"), ("Cutoff control", "U1c")]),
        ("Yamaha CS", "14_brass", [("Filter", "R3"), ("Cutoff and resonance", "R12"), ("Input and output", "R24")]),
        ("Vactrol", "15_vactrol", [("Filter", "RV_res"), ("Control", "RV2"), ("Inside the vactrols", "U4_mem")]),
        ("Steiner", "16_diode_chain", [("Filter", "D7"), ("Input and output", "RP5"), ("Cutoff control", "Q1")]),
        ("Wavefolder", "17_folder", [("Folds", "D18"), ("How far it folds", "Q3"), ("Folds", "R27")]),
        ("Monotropa", "18_monotropa", [("Loop", "IC1d"), ("Bands", "IC2d"), ("Loop", "RL")]),
        ("MS-20 filter", "19_gritty_multi", [("Filter", "O2"), ("Resonance", "D1"), ("Cutoff control", "R17")]),
        ("Bass++", "20_basspp", [("Trigger", "Q1"), ("Shell", "C2"), ("Loudness", "R22")]),
        ("Pro-One", "25_punchy", [("Stages 1 and 2", "IC_in2"), ("Stages 3 and 4", "C4"), ("Resonance and output", "R3k")]),
        ("Pro-One", "26_punchy", [("Cutoff control", "U115"), ("Resonance and output", "R240"), ("Stages 1 and 2", "RN2")]),
        ("SH-101 voice", "71_sh", [("What sets the pitch", "R104"), ("Oscillator chip", "C41"), ("Pulse width", "R94")]),
        ("SH-101 voice", "72_sh", [("Pulse and sawtooth", "R92"), ("Sub-oscillator", "D38"), ("Pulse width", "VR12")]),
        ("Vintage VCA", "76_vca", [("Vintage VCA", "R4"), ("Vintage VCA", "TR1"), ("Vintage VCA", "IC2")]),
        ("SH-101 voice", "73_sh", [("Key and release", "TR31"), ("Attack and decay", "C59"), ("Top reached?", "D34")]),
        ("SH-101 voice", "74_sh", [("Slow oscillator", "C9"), ("Restart", "TR4"), ("Noise", "TR23")]),
        ("SH-101 voice", "75_sh", [("Random and noise steps", "IC6"), ("Waveform", "R170"), ("Restart", "TR6")]),
        ("SH-101 with", "68_sh", [("Mixer", "R112"), ("Stages 1 and 2", "C48"), ("Resonance", "D30")]),
        ("SH-101 with", "69_sh", [("Stages 3 and 4", "C51"), ("Volume", "R133"), ("Cutoff", "R125")]),
        ("SH-101 with", "70_sh", [("What moves the cutoff", "R_FM"), ("Resonance", "R129"), ("Volume", "TR28")]),
        ("Jupiter-8 sync", "64_jp8v", [("Pitch 1", "R46"), ("Current 1", "R13"), ("Sawtooth 1", "R20")]),
        ("Jupiter-8 sync", "65_jp8v", [("Pitch 2", "R47"), ("Current 2", "R65"), ("Sawtooth 2", "R72")]),
        ("Jupiter-8 sync", "66_jp8v", [("Waves 1", "R29"), ("Waves 2", "D9"), ("Cross-modulation", "R101")]),
        ("Jupiter-8 voice", "67_jp8v", [("Pulse width", "R111"), ("Pitch 1", "R46"), ("Waves 2", "D9")]),
        ("Jupiter-8 filter", "61_jp8", [("Mixer", "R36"), ("High-pass", "TR19"), ("Stages 1 and 2", "C47")]),
        ("Jupiter-8 filter", "62_jp8", [("Stages 3 and 4", "R151"), ("Resonance", "R135"), ("Cutoff", "R156")]),
        ("Jupiter-8 filter", "63_jp8", [("Keys and envelope", "IC32"), ("Volume", "R189"), ("Volume", "IC28")]),
        ("Digisound 80 filter", "27_chip_vcf", [("Resonance", "R32"), ("Input and output", "RV8"), ("Cutoff control", "R15")]),
        ("Synthex filter", "83_synthex", [("Switches at the input", "R7"), ("Stages 1 and 2", "D2"), ("Stages 3 and 4", "R10")]),
        ("Synthex filter", "84_synthex", [("Output and resonance", "R17"), ("Cutoff control", "R28"), ("Switches at the input", "SB2")]),
        ("Pro-One filter", "85_proone", [("Cutoff control", "R1172"), ("Resonance and output", "R51"), ("Stages 1 and 2", "RA")]),
        ("Metalizer", "28_metalizer", [("Folds 1 and 2", "Q8"), ("Folds 3 and 4", "RL"), ("How loud it goes in", "R43")]),
        ("Buchla 259", "42_west", [("Five folds", "R3_3"), ("Into the folder", "SYM"), ("Five folds", "C1")]),
        ("Ring", "43_ring", [("Inside the chip", "Q9"), ("Inputs and balance", "R12"), ("Output", "U2b")]),
        ("VCO-555", "31_vco555", [("Pitch", "Q3"), ("Triangle", "C4"), ("Ramp", "IC4a")]),
        ("VCO-555", "32_vco555", [("Sine and pulse", "R26b"), ("Pitch", "R52"), ("Triangle", "Q1")]),
        ("Prism", "38_prism", [("Pitch", "R17"), ("Volts into current", "Q2"), ("Triangle", "C1")]),
        ("Prism", "39_prism", [("Outputs", "IC1B"), ("Triangle", "IC2A"), ("Pitch", "FREQ")]),
        ("Triangle", "30_sine", [("Corners", "R3"), ("Second output", "IC1d"), ("Corners", "RV2")]),
        ("Precision", "29_adsr", [("Attack, decay, release", "U2c"), ("Timer and sustain", "R14"), ("Gate and second output", "Q3")]),
        ("Effect: Big", "22_fuzz4", [("First clipper", "Q2"), ("Second clipper and tone", "R20"), ("First clipper", "C6")]),
        ("Effect: MXR", "23_opdist", [("Distortion", "D1"), ("Distortion", "IC1"), ("Distortion", "R10")]),
        ("Effect: tube box", "85_tubebox", [("Pentode", "V1"), ("Triode", "V2A"), ("Side path", "V3B")]),
        ("Effect: tube box", "86_tubebox", [("Side path", "C8"), ("Transformer and output", "T_core"), ("Triode", "V2B")]),
        ("Early MS-20", "44_gritty_twin", [("High-pass", "IC9_Q2"), ("Low-pass", "D20"), ("Cutoff controls", "R129")]),
        ("Buchla 292", "45_gate", [("Gate", "S_gain"), ("LED driver", "R17"), ("Control voltages", "R31")]),
        ("Buchla 292", "46_gate", [("Inside the vactrols", "V2_hold"), ("LED driver", "V1_rs"), ("Gate", "C10")]),
        ("PS-3100", "47_res", [("Filters", "IC1A"), ("Light 1", "V1_mem"), ("LFO and reference", "C22")]),
        ("Wasp filter", "49_buzzy", [("Filter", "U1a"), ("Cutoff", "D3"), ("Output and distortion", "C8")]),
        ("PS-3100", "48_res", [("Light 3", "Q6"), ("LFO and reference", "SW1b"), ("Light 2", "R22")]),
        ("Effect: RE-501 tape", "56_tape", [("Input", "R304"), ("Compressor", "C35"), ("Tape", "TAPE")]),
        ("Effect: RE-501 tape", "57_tape", [("Three heads", "C65"), ("Playback amplifier", "R112"), ("Expander and repeats", "VR11")]),
        ("Effect: RE-501 tape", "58_tape", [("Tone and mix", "R139"), ("Tape", "INERTIA"), ("Input", "Q1")]),
        ("Effect: RE-501 chorus", "59_chorus", [("Chorus in", "PH1_led"), ("Chorus chip", "IC5"), ("Chorus oscillator", "VR201")]),
        ("Effect: tape machine", "80_deck", [("Onto the tape", "C1"), ("The machine", "INERTIA"), ("Back from the tape", "C11")]),
        ("Effect: tape echo", "81_loop", [("Onto the tape", "TAPE"), ("Heads on a rail", "MASS2"), ("Three heads", "R33")]),
        ("Effect: tape echo", "82_loop", [("Repeats", "C2"), ("The machine", "MOTOR"), ("Heads on a rail", "MASS1")]),
        ("Effect: Yamaha", "53_rack", [("Input", "R9"), ("Tone and repeats", "R17"), ("Into the chips", "C27")]),
        ("Effect: Yamaha", "54_rack", [("Short chip, chip 1", "R60"), ("Chips 2 and 3", "R63"), ("Chip 4 and range", "SW1_2")]),
        ("Effect: Yamaha", "55_rack", [("Expander", "R112"), ("Mix", "C83"), ("Sway, clock, supply", "R138")]),
        ("Effect: Deluxe", "50_echo2", [("Input and mix", "R5"), ("Compressor", "U6A_dG"), ("Two chips", "R25")]),
        ("Effect: Deluxe", "51_echo2", [("After the chips", "R34"), ("Sway and supply", "C41"), ("Two chips", "VR8")]),
        ("Effect: echo with one", "52_echo", [("4096 buckets", "R19"), ("Into the chip", "VR1"), ("4096 buckets", "C13")]),
        ("ARP 2600 oscillator", "78_arpvco", [("What sets the pitch", "R72"), ("From volts to a sawtooth", "CORE"), ("The sawtooth's way out", "Z1d")]),
        ("ARP 2600 oscillator", "79_arpvco", [("Pulse", "A14"), ("Triangle", "A16"), ("Sine", "R128")]),
        ("ARP 2600 amplifier", "76_arpvca", [("Straight-line control", "R196"), ("Exponential control", "R192"), ("The pair", "Q9")]),
        ("ARP 2600 amplifier", "77_arpvca", [("Volts again", "C7"), ("The pair", "R19"), ("Straight-line control", "Q5")]),
        ("Effect: RAT", "24_filtdist", [("Amplifier", "U1_d1"), ("Clipping and filter", "J1"), ("Amplifier", "C8")]),
        ("Bass++", "21_basspp", [("Impact and mixer", "R14"), ("Shell", "D5"), ("Trigger", "D6")]),
    ] {
        let mut w = Screen::new();
        let mut d = doc::factory().into_iter().find(|d| d.name.starts_with(name)).unwrap();
        d.macros.fill(None); // the host of these tests would leave the macros where the last preset had them
        *w.p.doc.lock().unwrap() = d;
        let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
        w.player.install(Some(rig), 48e3);
        (0..3).for_each(|_| w.step(vec![]));
        w.shot(&format!("{shot}_patch"));
        w.click("open", match shot { "73_sh" => 3, "11h_arp" | "11i_arp" => 2, "74_sh" | "75_sh" | "11g_tube" => 1, _ => 0 }); // the block whose pages these are
        for (n, (page, sign)) in pages.into_iter().enumerate() {
            if !["Distortion", "Vintage VCA"].contains(&page) { // the only page has no button
                w.click(page, 0);
            }
            if n == 0 || name == "Bass++" {
                w.player.note_on(33 + n as u8, 0.5); // the drum dies away: strike it on every page, with the keys before still down
            }
            let sound = (0..8).map(|_| w.play(1100)).fold(0.0, f32::max);
            w.shot(&format!("{shot}_{n}"));
            assert!(sound > 0.01 && !w.find(sign).is_empty(), "{name}, {page}: {sound}");
        }
    }
}

#[test]
fn the_paired_ladder_opens_page_by_page() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.starts_with("ARP 2600 filter")).unwrap();
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.shot("10_arp_patch");
    w.click("open", 0);
    w.player.note_on(33, 0.5);
    for (n, page, sign) in [(0, "Input and output", "R44"), (1, "Four stages", "U1c"), (2, "Cutoff control", "Q4")] {
        w.click(page, 0);
        let sound = (0..8).map(|_| w.play(1100)).fold(0.0, f32::max);
        assert!(sound > 0.01 && !w.find(sign).is_empty(), "{page}: {sound}");
        w.shot(&format!("10_arp_{n}"));
    }
}

#[test]
fn a_hint_is_read_and_tried_by_clicking() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.contains("whole")).unwrap();
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.click("open", 1);
    w.player.note_on(33, 0.5);
    for (n, page) in ["Waveform and filter", "Cutoff and resonance", "Accent and volume", "Envelopes"].iter().enumerate() {
        w.click(page, 0);
        let z = &schematic::drawings("acid_bassline").iter().find(|p| p.name == *page).unwrap().zones.last().unwrap().name;
        w.click(z, 0);
        (0..4).for_each(|_| { w.play(1100); });
        w.shot(&format!("9_hints_{n}"));
    }
    w.click("Filter envelope: decay", 0);
    assert!(matches!(w.look().pick, schematic::Pick::Zone(2, _)));
    let bom = |w: &Screen| w.doc().patch.blocks.iter().find(|b| b.kind == "acid_bassline").unwrap().bom.clone();
    w.click("C62 x2:  decay twice as long", 0);
    assert_eq!(bom(&w)["C62"], "2u");
    w.click("C62 x2:  decay twice as long", 0);
    assert!(bom(&w).is_empty());
    w.click("Hints", 0);
    assert!(w.find("Filter envelope: decay").len() < 2, "the areas are still drawn");
}

// ---- the control board

fn sequencer() -> Screen {
    let mut w = Screen::new();
    let mut d = doc::factory().into_iter().find(|d| d.name.contains("sequencer")).unwrap();
    d.macros.fill(None); // the host of these tests notes parameter changes but does not carry them out
    *w.p.doc.lock().unwrap() = d;
    let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
    w.player.install(Some(rig), 48e3);
    (0..3).for_each(|_| w.step(vec![]));
    w.click("open", 0);
    w
}

impl Screen {
    fn steps(&self) -> circuit_engine::blocks::control::Setup {
        self.doc().patch.blocks.iter().find(|b| b.kind == "control").unwrap().setup.clone().unwrap()
    }
    /// Middle of a grid cell; rows below the notes: 0 accent, 1 slide, 2 tie.
    fn cell(&self, step: usize, note: i8) -> egui::Pos2 {
        let (o, c) = self.view.steps.as_ref().unwrap().grid;
        o + egui::vec2((step as f32 + 0.5) * c.x, (sequencer::TOP - note) as f32 * c.y + c.y / 2.0)
    }
    fn flag(&self, step: usize, row: usize) -> egui::Pos2 {
        let (o, _) = self.view.steps.as_ref().unwrap().grid;
        egui::pos2(self.cell(step, 0).x, o.y + 37.0 * sequencer::ROW + (row as f32 + 0.5) * sequencer::FLAG)
    }
}

#[test]
fn patterns_are_drawn_with_the_mouse() {
    let mut w = sequencer();
    w.shot("9_sequencer");
    let tap = |w: &mut Screen, at| w.press(at, at, egui::PointerButton::Primary);
    let at = w.cell(1, 7);
    tap(&mut w, at);
    let s = w.steps().patterns[0][1];
    assert!(s.on && s.note == 7, "{s:?}");
    assert!(w.player.begin_block(&w.p.positions()), "the edit did not reach the audio side");
    tap(&mut w, at);
    assert!(!w.steps().patterns[0][1].on, "a click on the note removes it");
    let (a, b) = (w.flag(3, 0), w.flag(6, 0));
    w.drag(a, b); // paint accents over four steps
    assert!((3..=6).all(|i| w.steps().patterns[0][i].accent));
    let at = w.flag(9, 1);
    let was = w.steps().patterns[0][9].slide;
    tap(&mut w, at);
    assert_eq!(w.steps().patterns[0][9].slide, !was);
    let n = w.steps().patterns.len();
    w.click("+ pattern", 0);
    assert_eq!((w.steps().patterns.len(), w.view.steps.as_ref().unwrap().pattern), (n + 1, n));
    w.click("Clear", 0);
    assert!(w.steps().patterns[n].iter().all(|s| !s.on) && w.steps().patterns[0].iter().any(|s| s.on));
    w.click("Undo", 0);
    assert_eq!(w.steps().patterns[n], w.steps().patterns[0]);
    w.click("Remove", 0);
    w.click("Carry on", 0);
    assert!(w.steps().patterns.len() == n && !w.steps().restart);
    assert_eq!(*w.shared.error.lock().unwrap(), "");
}

#[test]
fn the_window_follows_the_pattern_that_plays() {
    let mut w = sequencer();
    w.player.note_on(38, 0.8); // the third pattern
    (0..16).for_each(|_| { w.play(1000); });
    assert_eq!(w.view.steps.as_ref().unwrap().pattern, 2);
    let r = w.shared.probe.read().unwrap();
    assert_eq!([r.nodes[0][3], r.nodes[1][3], r.nodes[2][3]], [2.0, 2.0, 1.0], "a step is 6000 samples at 120 bpm");
    w.shot("9_playing");
    // drawing while it plays does not start the pattern over
    let at = w.cell(14, 3);
    w.press(at, at, egui::PointerButton::Primary);
    w.play(4000);
    assert_eq!(w.shared.probe.read().unwrap().nodes[1][3], 3.0);
}

#[test]
fn a_module_preset_changes_one_block_only() {
    let mut w = sequencer();
    w.click("< Patch", 0);
    let before = w.doc();
    w.click("v", 0); // the first panel is the control board
    w.shot("9_modules");
    w.click("Acid Bassline, played by keys", 0);
    let after = w.doc();
    assert_eq!(after.patch.cables, before.patch.cables);
    assert_eq!(after.patch.blocks[1..], before.patch.blocks[1..]);
    assert_eq!(after.patch.blocks[0].preset.as_deref(), Some("Acid Bassline, played by keys"));
    assert_eq!(w.steps().keys, circuit_engine::blocks::control::Keys::Live);
    w.click("Undo", 0);
    assert_eq!(w.doc().patch, before.patch);
}

#[test]
fn an_older_patch_gets_a_control_board_in_place() {
    let mut w = Screen::new();
    let cables = w.doc().patch.cables;
    w.press(w.find("keys")[0], w.find("keys")[0], egui::PointerButton::Secondary);
    w.click("Make it a control board", 0);
    assert_eq!(w.doc().patch.cables, cables);
    assert!(w.doc().patch.blocks.iter().any(|b| b.id == "keys" && b.kind == "control"));
    assert_eq!(*w.shared.error.lock().unwrap(), "");
}

#[test]
fn voices_are_chosen_in_the_top_bar() {
    let mut w = Screen::new();
    w.click("Mono  v", 0);
    w.shot("20_mono");
    w.click("restarts the envelopes", 0);
    assert!(w.doc().play.restart && w.doc().play.voices == 1);
    w.click("Poly 4", 0);
    assert_eq!(w.doc().play.voices, 4);
    w.shot("21_poly");
    let seed = w.doc().play.spread.seed;
    w.click("Other parts from the same bins", 0);
    assert_eq!(w.doc().play.spread.seed, seed + 1);
    assert!(!w.doc().play.spread.noise);
    w.click("Parts make their own noise", 0);
    assert!(w.doc().play.spread.noise);
    w.shot("21_poly_noise");
    for k in [36, 43, 48] {
        w.player.note_on(k, 0.8);
    }
    assert!(w.play(9600) > 0.01 && w.shared.error.lock().unwrap().is_empty());
    let stored = serde_json::to_string(&w.doc()).unwrap();
    assert_eq!(Doc::parse(&stored).unwrap().play, w.doc().play);
}

#[test]
fn looking_inside_follows_the_voice_played_last() {
    let mut w = inside();
    let mut d = w.doc();
    d.play.voices = 4;
    let before = w.doc();
    assert!(commit(d, &before, &w.p, &w.shared));
    w.player.note_on(36, 0.8);
    assert!(w.play(9600) > 0.001);
    w.player.note_on(43, 0.8);
    assert!(w.play(9600) > 0.001);
    let r = w.shared.probe.read().expect("no readings");
    assert!(r.nodes.iter().any(|n| n[1] - n[0] > 0.01), "the voice shown is still");
}

#[test]
fn ctrl_click_on_any_value_opens_a_field_to_type_it() {
    fn ctrl_click(w: &mut Screen, at: egui::Pos2) {
        w.held = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
        w.press(at, at, egui::PointerButton::Primary);
        w.held = Default::default();
        (0..2).for_each(|_| w.step(vec![]));
    }
    fn keys(w: &mut Screen, text: &str, end: egui::Key) {
        if !text.is_empty() {
            w.step(vec![egui::Event::Text(text.into())]); // the old number is marked, so this replaces it
        }
        w.step(vec![egui::Event::Key { key: end, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        (0..3).for_each(|_| w.step(vec![]));
    }
    let get = |w: &Screen, b: &str, k: &str| (w.at(&Target::Knob { block: b.into(), knob: k.into() }) * 1e5).round() / 1e5;
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    let rail = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    ctrl_click(&mut w, rail);
    w.shot("33_typing");
    assert_eq!(get(&w, "flt", "rail"), 10.5, "opening the field changes nothing");
    keys(&mut w, "12,25", egui::Key::Enter);
    assert_eq!(get(&w, "flt", "rail"), 12.25);
    w.click("Undo", 0);
    assert_eq!(get(&w, "flt", "rail"), 10.5, "typing is one undo step");
    ctrl_click(&mut w, rail);
    keys(&mut w, "14", egui::Key::Escape);
    assert_eq!(get(&w, "flt", "rail"), 10.5, "Escape keeps the old value");
    ctrl_click(&mut w, rail);
    keys(&mut w, "oops", egui::Key::Enter);
    assert_eq!(get(&w, "flt", "rail"), 10.5);
    assert_eq!(w.find("oops").len(), 1, "nonsense stays open");
    w.press(EMPTY, EMPTY, egui::PointerButton::Primary);
    assert!(w.find("oops").is_empty());
    ctrl_click(&mut w, rail);
    keys(&mut w, "99", egui::Key::Enter);
    assert_eq!(get(&w, "flt", "rail"), 15.0, "too much = the most there is");
    w.drag(rail, rail + egui::vec2(0.0, 40.0));
    assert!(get(&w, "flt", "rail") < 14.0, "dragging still works");

    // a small knob on a cable
    let (t, at) = w.view.canvas.beads.iter().find(|(t, _)| matches!(t, Target::Cable { from, to } if from == "flt.lp" && to == "vca.in")).unwrap().clone();
    ctrl_click(&mut w, at);
    keys(&mut w, "-0.3", egui::Key::Enter);
    assert!((w.at(&t) + 0.3).abs() < 1e-6);

    // a knob on a macro moves the macro
    let cutoff = w.find("cutoff")[0] - egui::vec2(0.0, 23.0);
    let k = w.doc().lookup(&Target::Knob { block: "flt".into(), knob: "cutoff".into() }).unwrap().0;
    w.host.0.lock().unwrap().clear();
    ctrl_click(&mut w, cutoff);
    keys(&mut w, "3", egui::Key::Enter);
    let sent = w.host.0.lock().unwrap().last().unwrap().1;
    assert!((k.from_unit(sent as f64) - 3.0).abs() < 1e-5, "{sent}");

    // the volume: its own Ctrl-click used to put it back to 6 dB
    let vol = w.find("Vol")[0] + egui::vec2(40.0, 0.0);
    w.host.0.lock().unwrap().clear();
    ctrl_click(&mut w, vol);
    w.shot("35_volume");
    assert!(w.host.0.lock().unwrap().is_empty(), "Ctrl-click itself must not touch the volume");
    keys(&mut w, "-12 dB", egui::Key::Enter);
    assert!(w.host.0.lock().unwrap().iter().any(|(_, v)| (*v - w.p.volume.preview_normalized(-12.0)).abs() < 1e-4), "volume");

    // a slider in the list
    let mut w = Screen::list();
    w.host.1.store(true, Relaxed); // turning takes effect
    let bar = w.find("rail")[0] - egui::vec2(110.0, 0.0);
    ctrl_click(&mut w, bar);
    assert_eq!(get(&w, "flt", "rail"), 10.5, "Ctrl-click must not move the slider");
    keys(&mut w, "9.5", egui::Key::Enter);
    assert!((get(&w, "flt", "rail") - 9.5).abs() < 1e-9);
}

#[test]
fn the_shared_current_filter_opens_and_sounds() {
    for (n, name) in ["ducking", "growling", "broken"].iter().enumerate() {
        let mut w = Screen::new();
        *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.ends_with(name)).unwrap();
        let rig = Rig::build(&w.doc(), 48e3, false).unwrap();
        w.player.install(Some(rig), 48e3);
        (0..3).for_each(|_| w.step(vec![]));
        w.player.note_on(33, 0.8);
        let sound = (0..8).map(|_| w.play(1100)).fold(0.0, f32::max);
        assert!(sound > 0.01 && !w.find("greed").is_empty(), "{name}: {sound}");
        let greed = w.find("greed")[0] - egui::vec2(0.0, 23.0);
        (0..30).for_each(|_| w.step(vec![egui::Event::PointerMoved(greed)]));
        w.shot(&format!("34_shared_{n}"));
    }
}

#[test]
fn everything_can_be_automated_and_the_host_reads_what_it_is() {
    let mut w = Screen::new().sparse();
    let slot = |w: &Screen, t: &Target| w.doc().macros.iter().position(|m| m.as_ref() == Some(t));
    let knob = |k: &str| Target::Knob { block: "flt".into(), knob: k.into() };
    let used = w.doc().macros.iter().flatten().count();
    let at = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    w.press(at, at, egui::PointerButton::Secondary);
    w.shot("36_automate");
    w.click("Automate", 0);
    let m = slot(&w, &knob("rail")).unwrap();
    assert_eq!(w.p.macros[m].pos.normalized_value_to_string(0.25, true), "10.5000");
    assert_eq!(w.p.macros[m].pos.name_now().unwrap(), "flt rail");
    assert_eq!(w.p.macros[m].pos.string_to_normalized_value("flt rail: 12.0"), Some(0.5));
    assert_eq!(w.p.macros[m].pos.string_to_normalized_value("12"), Some(0.5));
    // a cable
    let (t, at) = w.view.canvas.beads.iter().find(|(t, _)| matches!(t, Target::Cable { from, to } if from == "flt.lp" && to == "vca.in")).unwrap().clone();
    w.press(at, at, egui::PointerButton::Secondary);
    w.click("Automate", 0);
    let c = slot(&w, &t).unwrap();
    assert!(w.p.macros[c].pos.normalized_value_to_string(1.0, true).starts_with("1.0"));
    assert_eq!(w.p.macros[c].pos.name_now().unwrap(), "flt.lp > vca.in");
    assert_eq!(w.doc().macros.iter().flatten().count(), used + 2);
    // a whole block, and back
    let head = w.find("vco")[0];
    w.press(head, head, egui::PointerButton::Secondary);
    w.click("Automate all knobs", 0);
    for k in ["f0", "semi", "fm_hz_per_v"] {
        assert!(slot(&w, &Target::Knob { block: "vco".into(), knob: k.into() }).is_some(), "{k}");
    }
    w.click("Undo", 0);
    assert!(slot(&w, &Target::Knob { block: "vco".into(), knob: "f0".into() }).is_none());
    // a free slot is a plain percentage
    let free = w.doc().macros.iter().position(Option::is_none).unwrap();
    assert_eq!(w.p.macros[free].pos.normalized_value_to_string(0.5, true), "50.0 %");
    assert_eq!(w.p.macros[free].pos.name_now(), None);
}

#[test]
fn the_window_can_be_drawn_larger_and_smaller() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    let gap = |w: &Screen| w.find("vca")[0].x - w.find("keys")[0].x;
    let before = gap(&w);
    w.click("100 %  v", 0);
    w.shot("37_size");
    w.click("150 %", 0);
    (0..3).for_each(|_| w.step(vec![]));
    assert_eq!(w.ctx.zoom_factor(), 1.5);
    assert!((gap(&w) - before).abs() < 1.5, "the drawing itself does not change, only how large a point is");
    let rail = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    let get = |w: &Screen| w.at(&Target::Knob { block: "flt".into(), knob: "rail".into() });
    w.drag(rail, rail - egui::vec2(0.0, 40.0));
    assert!(get(&w) > 10.9);
}

#[test]
fn a_menu_stays_open_until_something_is_chosen() {
    let mut w = Screen::new();
    let folder = doc::FOLDERS[0];
    let name = doc::factory_folder(folder).last().unwrap().name;
    w.click(&format!("{}  v", w.doc().name), 0);
    w.click(folder, 0);
    w.click(&name, 0);
    assert_eq!(w.doc().name, name);
    assert!(w.find(folder).is_empty(), "the menu closes with the choice, not only its folder");
    w.click("Mono  v", 0);
    w.click("restarts the envelopes", 0);
    assert_eq!(w.find("restarts the envelopes").len(), 1);
    w.press(egui::pos2(500.0, 640.0), egui::pos2(500.0, 640.0), egui::PointerButton::Primary);
    assert!(w.find("restarts the envelopes").is_empty(), "a click elsewhere closes it");
}

/// The bar has three rows: a title and two of text. Everything has to fit, knobs also in the narrowest window, and no knob may be without.
#[test]
fn every_knob_has_help_that_fits_the_bar() {
    let ctx = egui::Context::default();
    look(&ctx);
    let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
        let fits = |text: &str, window: f32| !help::rows(ui, text, Color32::WHITE, help::text_width(window - 16.0), 2).elided;
        for kind in circuit_engine::blocks::kinds() {
            let s = circuit_engine::blocks::spec(kind).unwrap();
            assert!(fits(&s.what, SIZE.0 as f32), "{kind}: {}", s.what);
            for k in &s.knobs {
                assert!(k.about.len() >= 20 && fits(&k.about, 640.0), "{kind}, {}: '{}'", k.id, k.about);
            }
        }
    });
}

#[test]
fn the_help_bar_says_what_the_mouse_is_on() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.contains("tape echo") && d.is_effect()).unwrap();
    (0..3).for_each(|_| w.step(vec![]));
    let said = |w: &Screen, text: &str| w.out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains(text)));
    let on = |w: &mut Screen, at: egui::Pos2| (0..3).for_each(|_| w.step(vec![egui::Event::PointerMoved(at)]));
    assert!(said(&w, "Point at a knob"));
    let at = w.find("intensity")[0] - egui::vec2(0.0, 23.0);
    on(&mut w, at);
    w.shot("44_help_knob");
    assert!(said(&w, "echo: intensity") && said(&w, "number of repeats") && !said(&w, "Point at a knob"));
    let jack = w.jack("echo.in");
    on(&mut w, jack);
    assert!(said(&w, "echo: in   input"));
    let bead = w.view.canvas.beads[0].1;
    on(&mut w, bead);
    assert!(said(&w, "How much of this cable arrives"));
    on(&mut w, EMPTY);
    assert!(said(&w, "Point at a knob"), "the text must go when the mouse leaves");
    w.click("open", 0);
    let at = w.find("input")[0] - egui::vec2(0.0, 23.0);
    on(&mut w, at);
    w.shot("44_help_inside");
    assert!(said(&w, "How loud the sound goes onto the tape"));
    let mut w = Screen::list();
    let at = w.find("cutoff")[0] - egui::vec2(60.0, 0.0);
    on(&mut w, at);
    w.shot("44_help_list");
    assert!(said(&w, "flt: cutoff"));
}

/// A project from before the help bar: its window grows by the bar, once, so that the patch keeps its room.
#[test]
fn an_older_window_makes_room_for_the_bar_once() {
    let w = Screen::new();
    let shared = Arc::new(w.shared);
    let params = Arc::new(w.p);
    *params.window.lock().unwrap() = serde_json::from_str(r#"{"size":[1000,660]}"#).unwrap();
    let window = Window::new(params.clone(), shared);
    let want = 660 + (help::HEIGHT * doc::scale()) as u32;
    assert_eq!((window.pixels().height, window.pixels().height), (want, want));
    let saved = serde_json::to_string(&*params.window.lock().unwrap()).unwrap();
    *params.window.lock().unwrap() = serde_json::from_str(&saved).unwrap();
    assert_eq!(window.pixels().height, want);
}

/// In Draft, opening a circuit that has a Draft model sends the audio side a new build, and so does closing it; in Normal nothing is sent.
#[test]
fn opening_a_drawing_switches_its_model() {
    for (q, again) in [(Quality::Draft, true), (Quality::Normal, false)] {
        let mut w = Screen::new();
        let d = Doc { quality: q, ..doc::factory().into_iter().find(|d| d.patch.blocks.iter().any(|b| b.kind == "vintage_vca")).unwrap() };
        let id = d.patch.blocks.iter().find(|b| b.kind == "vintage_vca").unwrap().id.clone();
        *w.p.doc.lock().unwrap() = d.clone();
        w.player.install(Some(Rig::build(&d, 48e3, false).unwrap()), 48e3);
        w.view.canvas.open = Some(id.clone());
        (0..3).for_each(|_| w.step(vec![]));
        assert_eq!(*w.shared.open.lock().unwrap(), Some(id));
        assert_eq!(w.player.begin_block(&w.p.positions()), again, "{q:?}");
        (0..4800).for_each(|_| { w.player.sample(); });
        assert!(w.shared.probe.read().is_some(), "{q:?}: no voltages on the drawing");
        w.view.inside = None;
        (0..3).for_each(|_| w.step(vec![]));
        assert_eq!(*w.shared.open.lock().unwrap(), None);
        assert_eq!(w.player.begin_block(&w.p.positions()), again, "{q:?}");
    }
}

/// The host's modulation goes on while the hand turns the knob: only the knob's own position may change, by as much as the hand moved.
#[test]
fn a_modulated_knob_can_be_turned() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed);
    let t = Target::Knob { block: "flt".into(), knob: "cutoff".into() };
    let m = w.doc().macros.iter().position(|m| m.as_ref() == Some(&t)).unwrap();
    let at = w.find("cutoff")[0] - egui::vec2(0.0, 23.0);
    for (start, deep) in [(0.4f32, 0.2f32), (0.8, 0.5), (0.3, -0.5)] {
        let ptr = w.p.macros[m].pos.as_ptr();
        unsafe { ptr._internal_modulate_value(0.0); ptr._internal_set_normalized_value(start) };
        let ev = |pressed, pos| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let before = w.host.2.load(Relaxed);
        w.step(vec![egui::Event::PointerMoved(at)]);
        w.step(vec![ev(true, at)]);
        for i in 1..=30 {
            unsafe { ptr._internal_modulate_value(deep * (0.5 + 0.5 * (i as f32).sin())) };
            w.step(vec![egui::Event::PointerMoved(at - egui::vec2(0.0, i as f32))]);
        }
        w.shot("70_modulated");
        w.step(vec![ev(false, at - egui::vec2(0.0, 30.0))]);
        w.time += 1.0;
        w.step(vec![]);
        let base = w.p.macros[m].pos.unmodulated_normalized_value();
        assert!((base - (start + 0.15)).abs() < 0.006, "from {start}, modulated by {deep}: {base}");
        assert_eq!(w.host.2.load(Relaxed) - before, 1001, "one gesture");
        // and what is kept is that position, not the momentary one
        let mut d = w.doc();
        d.bake(&w.p.bases());
        let (k, v) = d.lookup(&t).unwrap();
        assert!((k.to_unit(v) as f32 - base).abs() < 1e-4);
    }
}

/// Copies: a tab each, whose knobs show and change only how far that copy is from the first. Turning copy 1 takes the others along.
#[test]
fn copies_have_tabs_with_their_own_settings() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    w.click("Mono  v", 0);
    w.click("2 copies", 0);
    w.shot("90_copies_menu");
    w.step(vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
    (0..3).for_each(|_| w.step(vec![]));
    assert_eq!(w.doc().play.copies, 2);
    // the spread stands beside the tabs, and turns like any knob
    let at = w.find("spread 100 %")[0] - egui::vec2(48.0, 0.0);
    w.press(at, at + egui::vec2(0.0, 100.0), egui::PointerButton::Primary);
    assert!((w.at(&Target::Spread) - 0.5).abs() < 0.02, "{}", w.at(&Target::Spread));
    w.click("Copy 2", 0);
    w.press(at, at + egui::vec2(0.0, 60.0), egui::PointerButton::Primary);
    assert!((w.at(&Target::Spread) - 0.2).abs() < 0.03 && w.doc().apart.is_empty(), "the same knob from every tab");
    w.click("Copy 1", 0);
    let t = Target::Knob { block: "flt".into(), knob: "cutoff".into() }; // on a macro
    let rail = Target::Knob { block: "flt".into(), knob: "rail".into() }; // on none
    let m = w.doc().macros.iter().position(|m| m.as_ref() == Some(&t)).unwrap();
    let host = |w: &Screen| w.p.macros[m].pos.unmodulated_normalized_value();
    w.host.1.store(true, Relaxed);
    let (start, stored) = (host(&w), w.doc().lookup(&rail).unwrap().1);
    let drag = |w: &mut Screen, name: &str, up: f32| { let at = w.find(name)[0] - egui::vec2(0.0, 23.0); w.press(at, at - egui::vec2(0.0, up), egui::PointerButton::Primary) };
    w.click("Copy 2", 0);
    drag(&mut w, "cutoff", 20.0);
    drag(&mut w, "rail", -30.0);
    let d = w.doc();
    println!("cutoff {} rail {} from copy 1", d.shift(1, &t), d.shift(1, &rail));
    assert!((d.shift(1, &t) - 0.1).abs() < 0.01 && (d.shift(1, &rail) + 0.15).abs() < 0.01);
    assert_eq!((host(&w), d.lookup(&rail).unwrap().1), (start, stored), "copy 1 stays");
    assert_eq!(d.patch_of(0), d.patch);
    w.step(vec![egui::Event::PointerMoved(w.find("2 settings of its own")[0])]);
    w.shot("91_copy_2");
    // stored and read back, and it plays in stereo
    assert_eq!(Doc::parse(&serde_json::to_string(&d).unwrap()).unwrap(), d);
    w.player.begin_block(&w.p.positions());
    assert!(w.player.wide());
    // copy 1 takes the second along
    w.click("Copy 1", 0);
    drag(&mut w, "cutoff", 20.0);
    assert!((host(&w) - start - 0.1).abs() < 0.01 && (w.doc().shift(1, &t) - 0.1).abs() < 0.01);
    w.shot("92_copy_1");
    w.view.as_list = true;
    w.click("Copy 2", 0);
    w.step(vec![]);
    w.shot("93_copy_list");
    w.click("Like copy 1", 0);
    assert!(w.doc().apart.is_empty());
    assert!(w.shared.error.lock().unwrap().is_empty());
}

/// Several voices bring the knob that spreads them, and a single one takes it away.
#[test]
fn voices_have_a_spread_knob() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    assert!(!w.texts().iter().any(|t| t.starts_with("voices spread")));
    w.click("Mono  v", 0);
    w.click("Poly 8", 0);
    w.step(vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
    (0..3).for_each(|_| w.step(vec![]));
    let text = w.find("voices spread 0 %")[0];
    let at = egui::pos2(19.0, text.y);
    w.press(at, at - egui::vec2(0.0, 100.0), egui::PointerButton::Primary);
    assert!((w.at(&Target::Fan) - 0.5).abs() < 0.02, "{}", w.at(&Target::Fan));
    w.step(vec![egui::Event::PointerMoved(at)]);
    w.shot("94_voice_spread");
    w.player.begin_block(&w.p.positions());
    assert!(w.player.wide() && w.shared.error.lock().unwrap().is_empty());
}

/// Modulation of single notes: a line for every voice, all inside the sector, and nothing left when the notes are over. The knob itself stays put.
#[test]
fn every_voice_shows_where_its_note_is() {
    let mut w = Screen::new();
    let t = Target::Knob { block: "flt".into(), knob: "cutoff".into() };
    let m = w.doc().macros.iter().position(|m| m.as_ref() == Some(&t)).unwrap();
    unsafe { w.p.macros[m].pos.as_ptr()._internal_set_normalized_value(0.4) };
    w.step(vec![]);
    let at = w.find("cutoff")[0] - egui::vec2(0.0, 23.0);
    w.step(vec![egui::Event::PointerMoved(at)]);
    let told = |w: &Screen| w.texts().into_iter().find(|t| t.contains("modulated to"));
    assert_eq!(told(&w), None);
    for (v, x) in [(0, 0.2), (3, 0.5), (5, 0.8)] {
        w.p.each.write(m, v, x);
    }
    w.step(vec![]);
    w.shot("71_modulated_by_note");
    let line = told(&w).expect("the help line names the positions");
    println!("{line}");
    assert_eq!(line.split("modulated to").nth(1).unwrap().matches(", ").count(), 2, "{line}");
    (0..8).for_each(|v| w.p.each.write(m, v, f32::NAN));
    for _ in 0..40 {
        w.time += 1.0;
        w.step(vec![]);
    }
    assert_eq!(told(&w), None);
    assert!((w.p.macros[m].pos.unmodulated_normalized_value() - 0.4).abs() < 1e-6);
}

/// PATCHER_TIMES=1 cargo test --release --lib what_drawing_costs -- --nocapture
#[test]
fn what_drawing_costs() {
    if std::env::var("PATCHER_TIMES").is_err() { return }
    for name in ["TB-303 with sequencer", "SH-101 voice, part by part", "Jupiter-8 voice, part by part", "Effect: Yamaha E1010 delay"] {
        let mut w = Screen::new();
        *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name == name).unwrap();
        let t = std::time::Instant::now();
        w.step(vec![]);
        let first = t.elapsed().as_secs_f64() * 1e3;
        (0..5).for_each(|_| w.step(vec![]));
        let t = std::time::Instant::now();
        (0..100).for_each(|_| w.step(vec![]));
        let layout = t.elapsed().as_secs_f64() * 10.0;
        let t = std::time::Instant::now();
        let n: usize = (0..20).map(|_| w.ctx.tessellate(w.out.shapes.clone(), 1.0).len()).sum();
        println!("{name}: first frame {first:.1} ms, later {layout:.2} ms, triangles {:.2} ms, {} draws", t.elapsed().as_secs_f64() * 50.0, n / 20);
    }
}

/// Right-click on a knob: put it on a macro, and the host's own entries for it appear in the same menu. The host is told the new name.
#[test]
fn the_hosts_menu_appears_in_ours() {
    let mut w = Screen::new().sparse();
    let said = |w: &Screen| std::mem::take(&mut *w.host.3.lock().unwrap());
    let rail = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    let t = Target::Knob { block: "flt".into(), knob: "rail".into() };
    w.press(rail, rail, egui::PointerButton::Secondary);
    assert!(w.find("Show automation").is_empty(), "the host does not know this one yet");
    assert!(said(&w).is_empty());
    w.click("Automate", 0);
    let m = w.doc().macros.iter().position(|m| m.as_ref() == Some(&t)).expect("on a macro");
    assert_eq!(said(&w), ["names", "ask"]);
    assert_eq!(w.p.macros[m].pos.name_now().unwrap(), "flt rail");
    w.shot("71_host_menu");
    w.click("Learn", 0);
    assert_eq!(said(&w), ["choose 9"]);
    assert!(w.find("Learn").is_empty(), "closed");

    // opened again it asks again, and goes into the menus inside
    w.press(rail, rail, egui::PointerButton::Secondary);
    assert_eq!(said(&w), ["ask"]);
    w.click("Map to", 0);
    w.shot("72_host_submenu");
    w.click("Knob 1", 0);
    assert_eq!(said(&w), ["choose 8"]);

    // and off again: the slot has its plain name back
    w.press(rail, rail, egui::PointerButton::Secondary);
    w.click("Stop automating", 0);
    assert_eq!(said(&w), ["ask", "names"]);
    assert_eq!(w.p.macros[m].pos.name_now(), None);
}

#[test]
fn eight_voices_can_share_one_thread() {
    let mut w = Screen::new();
    let label = "Eight voices on one thread";
    w.click("Mono  v", 0);
    assert!(w.find(label).is_empty(), "nothing to choose with fewer");
    w.click("Poly 8", 0);
    assert!(!serde_json::to_string(&w.doc()).unwrap().contains("one_thread"), "files stay readable for older versions until it is switched on");
    w.click(label, 0);
    assert_eq!(w.doc().play.one_thread, circuit_engine::poly::takes_eight());
    let d = w.doc();
    assert_eq!(crate::doc::Doc::parse(&serde_json::to_string(&d).unwrap()).unwrap().play.one_thread, d.play.one_thread);
}

/// Bitwig finds the target of a modulator by what was moved last. So a knob the host does not know yet has to get a macro the moment it is touched, and
/// the host has to see the movement on that one.
#[test]
fn a_touched_knob_is_known_to_the_host() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    let t = Target::Knob { block: "flt".into(), knob: "rail".into() };
    let slot = |w: &Screen| w.doc().macros.iter().position(|m| m.as_ref() == Some(&t));
    let was = slot(&w);
    w.p.doc.lock().unwrap().macros.iter_mut().filter(|m| m.as_ref() == Some(&t)).for_each(|m| *m = None);
    w.step(vec![]);
    assert!(slot(&w).is_none());
    let before = w.doc().lookup(&t).unwrap().1;
    let at = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    w.drag(at, at - egui::vec2(0.0, 40.0));
    let m = slot(&w).expect("a macro");
    let (k, _) = w.doc().lookup(&t).unwrap();
    let now = k.from_unit(w.p.macros[m].pos.unmodulated_normalized_value() as f64);
    assert!(now > before + 0.5, "{before} -> {now}");
    assert_eq!(w.p.macros[m].pos.name_now().unwrap(), "flt rail");
    assert!(was.is_some());
}

/// A knob on a macro is turned in the host, not in the patch, and until 2026-12-29 "Undo" did not see it.
#[test]
fn undo_takes_back_a_turned_knob_and_only_that() {
    let mut w = Screen::new();
    w.host.1.store(true, Relaxed); // turning takes effect
    let knob = |k: &str| Target::Knob { block: "flt".into(), knob: k.into() };
    let at = w.find("rail")[0] - egui::vec2(0.0, 23.0);
    let was = w.at(&knob("rail"));
    w.drag(at, at - egui::vec2(0.0, 40.0));
    let once = w.at(&knob("rail"));
    w.drag(at, at - egui::vec2(0.0, 40.0));
    assert!(w.at(&knob("rail")) > once && once > was);
    // meanwhile the host moves another one
    let m = w.doc().macros.iter().position(|m| m.as_ref() == Some(&knob("cutoff"))).unwrap();
    turn(&ParamSetter::new(&w.host), &w.p.macros[m].pos, 0.77);
    w.click("Undo", 0);
    assert!((w.at(&knob("rail")) - once).abs() < 1e-4, "a whole drag is one step");
    w.click("Undo", 0);
    assert!((w.at(&knob("rail")) - was).abs() < 1e-4);
    assert!((w.p.macros[m].pos.unmodulated_normalized_value() - 0.77).abs() < 1e-6, "the host's own movement stays");
}

/// A block from the menu is known to the host with all its knobs, and so is everything in a patch that is opened.
#[test]
fn new_blocks_and_patches_are_known_to_the_host() {
    let mut w = Screen::new();
    let missing = |w: &Screen| { let d = w.doc(); d.knobs(|_| true).into_iter().filter(|t| !d.macros.contains(&Some(t.clone()))).count() };
    assert_eq!(missing(&w), 0, "in the first patch");
    w.click("+ block", 0);
    w.click("LFOs", 0);
    w.click("LFO", 0);
    assert!(w.doc().patch.blocks.iter().any(|b| b.kind == "lfo"), "not in the menu");
    assert_eq!(missing(&w), 0, "after adding an LFO");
    let m = w.doc().macros.iter().position(|m| matches!(m, Some(Target::Knob { block, knob }) if block == "LFO 1" && knob == "rate")).unwrap();
    assert_eq!(w.p.macros[m].pos.name_now().unwrap(), "LFO 1 rate");
    w.shot("80_lfo");
    for d in doc::factory() {
        let mut d = d.clone();
        let (own, all) = (d.macros.iter().flatten().count(), d.knobs(|_| true));
        d.automate(all.clone());
        assert!(all.iter().all(|t| d.macros.contains(&Some(t.clone()))), "{}: {} knobs do not fit", d.name, all.len());
        assert!(d.macros.iter().flatten().count() >= own);
    }
}

/// Until 2026-12-30 every step of a tolerance slider built all voices before the window went on: 0.7 s each on the Jupiter-8 preset.
#[test]
fn the_window_does_not_wait_for_new_tolerances() {
    let mut w = Screen::new();
    *w.p.doc.lock().unwrap() = doc::factory().into_iter().find(|d| d.name.starts_with("Jupiter-8 voice")).unwrap();
    w.step(vec![]);
    let name = w.texts().into_iter().find(|t| t.starts_with("Poly") && t.ends_with("  v")).unwrap();
    w.click(&name, 0);
    let first = w.doc().play.spread;
    let at = w.find("capacitors")[0];
    let bar = |x: f32| egui::pos2(x, at.y);
    let left = w.find("resistors")[0].x - 215.0; // the slider lies left of its number and name
    let mut seen = vec![];
    w.step(vec![egui::Event::PointerMoved(bar(left + 60.0))]);
    w.step(vec![egui::Event::PointerButton { pos: bar(left + 60.0), button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }]);
    for i in 0..12 {
        w.step(vec![egui::Event::PointerMoved(bar(left + 60.0 + 3.0 * i as f32))]);
        seen.push(w.doc().play.spread.capacitors);
        assert!(w.shared.loose.lock().unwrap().busy.is_some() || seen.windows(2).last().is_none_or(|s| s[0] == s[1]), "built in the window: {seen:?}");
    }
    w.step(vec![egui::Event::PointerButton { pos: bar(left + 93.0), button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
    seen.dedup();
    assert!(seen.len() > 5, "the slider did not follow: {seen:?}");
    let last = |w: &Screen| w.shared.loose.lock().unwrap().busy.as_ref().map(|j| j.doc.play.spread);
    let mut built = last(&w);
    for _ in 0..2000 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        w.step(vec![]);
        let Some(now) = last(&w) else { break };
        built = Some(now);
    }
    assert!(last(&w).is_none() && built == Some(w.doc().play.spread), "the last position is the one that is heard");
    let m = w.p.positions();
    assert!(w.player.begin_block(&m) && w.shared.error.lock().unwrap().is_empty());
    // a whole drag is one step back
    w.click("Undo", 0);
    assert_eq!(w.doc().play.spread, first);
}

/// Tolerances with which a circuit cannot be built go back to the last ones that worked, and an edit in between wins over a build that is still running.
#[test]
fn a_late_build_never_replaces_a_newer_patch() {
    let mut w = Screen::new();
    w.p.doc.lock().unwrap().play.voices = 4;
    let old = w.doc();
    let mut d = old.clone();
    d.play.spread.resistors = 7.0;
    assert!(commit(d.clone(), &old, &w.p, &w.shared));
    w.step(vec![]);
    assert!(w.shared.loose.lock().unwrap().busy.is_some());
    let before = w.doc();
    d.play.voices = 8;
    assert!(commit(d, &before, &w.p, &w.shared));
    let m = w.p.positions();
    assert!(w.player.begin_block(&m) && w.player.voices() == 8);
    for _ in 0..400 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        w.step(vec![]);
        if w.shared.loose.lock().unwrap().busy.is_none() { break }
    }
    w.player.begin_block(&m);
    assert_eq!(w.player.voices(), 8);
}

/// Copies differ in their parts as voices do, so their tolerances are on the menu too, for one voice and for effects.
#[test]
fn tolerances_are_shown_wherever_they_count() {
    let mut w = Screen::new();
    w.click("Mono  v", 0);
    assert!(w.find("resistors").is_empty(), "one voice has the printed parts");
    w.click("2 copies", 0);
    assert_eq!(w.doc().play.copies, 2);
    w.step(vec![]);
    assert!(w.find("resistors").len() == 1 && w.find("tuning").len() == 1);
    w.shot("81_copies");
}
