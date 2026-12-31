//! The window: patch menu, undo, and the patch either drawn (`canvas`) or as lists. Both edit the same `Doc`; `commit` is the
//! only way an edit gets out.
#[path = "canvas.rs"]
mod canvas;
#[path = "import.rs"]
mod import;
#[path = "schematic.rs"]
mod schematic;
#[path = "sequencer.rs"]
mod sequencer;

use crate::doc::{Quality, self, Doc, Play, Target, MACROS};
use crate::player::{self, Parcel, Rig};
use crate::{help::{self, Tip}, value, PatcherParams, Shared};
use circuit_engine::{block::Knob, blocks, circuit::Spread};
use egui::{Color32, RichText, Ui};
use nice_plug::prelude::*;
use nice_plug::editor::{dpi::{NativeSize, PhysicalSize}, HostMethods, ParentWindowHandle, SpawnedEditor};
use nice_plug::context::gui::{GuiContext, GuiContextInner, HostMenuItem};
use nice_plug::params::internals::ParamPtr;
use nice_plug_egui::{baseview, create_egui_editor, resizable_window::ResizableWindow, EguiEditor, EguiEditorHandle, EguiEditorState, EguiNiceSettings, NiceEguiApp, RepaintNotifier};
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, Arc, Mutex};

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;

const ACCENT: Color32 = Color32::from_rgb(230, 160, 60);
const WARN: Color32 = Color32::from_rgb(240, 100, 80);

#[derive(Default)]
struct View {
    /// The user's patches as (folder, patch).
    user: Vec<(String, Doc)>,
    save_as: Option<String>,
    from: String,
    to: String,
    as_list: bool,
    canvas: canvas::State,
    steps: Option<sequencer::State>,  // editing a control board's patterns
    inside: Option<schematic::State>, // looking into a block instead of at the patch
    import: import::State,
    importing: bool, // the window shows that instead of the patch
    undo: Vec<Step>,
    in_gesture: bool, // everything done during one press of the mouse button is one undo step
}

/// What the host opens and closes. The host asks for the size in pixels before the system's scaling is known, so all sizes here are in
/// pixels and every opening gets a new editor of nice-plug's, made from the saved size.
pub struct Window {
    params: Arc<PatcherParams>,
    shared: Arc<Shared>,
    view: Arc<Mutex<View>>,
    system: Arc<AtomicU64>, // the system's scaling when the window was last open, f64 bits
}

impl Window {
    pub fn new(params: Arc<PatcherParams>, shared: Arc<Shared>) -> Self {
        Window { params, shared, view: Arc::default(), system: Arc::new(1f64.to_bits().into()) }
    }
    fn pixels(&self) -> PhysicalSize<u32> {
        let mut now = self.params.window.lock().unwrap_or_else(|e| e.into_inner());
        if !std::mem::replace(&mut now.bar, true) {
            now.size.1 += (help::HEIGHT * doc::scale()) as u32;
        }
        PhysicalSize::new(now.size.0, now.size.1)
    }
    fn open(&self) -> EguiEditor<App> {
        let app = App { params: self.params.clone(), shared: self.shared.clone(), view: self.view.clone(), system: self.system.clone(), host: None, first: true };
        let zoom = doc::scale() as f64 / f64::from_bits(self.system.load(Relaxed));
        create_egui_editor(EguiEditorState::from_size(self.pixels(), zoom as f32), RepaintNotifier::new(), EguiNiceSettings::new().with_resize_hint(self.resize_hint()), app).unwrap()
    }
}

impl Editor for Window {
    type Handle = EguiEditorHandle;
    fn spawn(&self, parent: Option<ParentWindowHandle>, wait: bool, scale: Option<f64>, gui: GuiContext, host: Option<HostMethods>) -> Result<SpawnedEditor<Self::Handle>, Box<dyn std::error::Error>> {
        self.open().spawn(parent, wait, scale, gui, host)
    }
    fn size(&self) -> NativeSize<u32> {
        NativeSize::from_size(self.pixels().into(), f64::from_bits(self.system.load(Relaxed)))
    }
    fn resize_hint(&self) -> ResizeHint {
        ResizeHint::resizable().with_min_physical_size(PhysicalSize::new(480, 360)) // the smallest window at 75 %
    }
}

pub struct App {
    params: Arc<PatcherParams>,
    shared: Arc<Shared>,
    view: Arc<Mutex<View>>,
    system: Arc<AtomicU64>,
    host: Option<GuiContext>, // while the window is open
    first: bool,
}

/// Compact and dark. Written out, because the toolkit's own measures change with its versions and the top bar has no room to spare.
fn look(ctx: &egui::Context) {
    ctx.options_mut(|o| {
        o.zoom_with_keyboard = false; // the menu does it, and remembers it
        o.theme_preference = egui::ThemePreference::Dark;
    });
    ctx.all_styles_mut(|s| {
        s.visuals = egui::Visuals::dark();
        for t in [egui::TextStyle::Body, egui::TextStyle::Button, egui::TextStyle::Monospace] {
            s.text_styles.get_mut(&t).unwrap().size = if t == egui::TextStyle::Monospace { 12.0 } else { 12.5 };
        }
        s.spacing.button_padding = egui::vec2(4.0, 1.0);
        s.spacing.interact_size = egui::vec2(40.0, 18.0);
        s.visuals.handle_shape = egui::style::HandleShape::Circle;
        let w = &mut s.visuals.widgets;
        for (w, round, fill, expand) in [(&mut w.noninteractive, 2, None, 0.0), (&mut w.inactive, 2, Some(60), 0.0), (&mut w.hovered, 3, Some(70), 1.0), (&mut w.active, 2, Some(55), 1.0), (&mut w.open, 2, None, 0.0)] {
            w.corner_radius = egui::CornerRadius::same(round);
            w.expansion = expand;
            if let Some(grey) = fill {
                w.weak_bg_fill = Color32::from_gray(grey);
            }
        }
        s.visuals.widgets.inactive.fg_stroke.color = Color32::from_gray(180);
    });
}

impl NiceEguiApp for App {
    fn build(&mut self, ctx: egui::Context, host: GuiContext, frame: &mut nice_plug_egui::Frame) -> Result<(), baseview::HandlerError> {
        look(&ctx);
        let system = frame.baseview_window().size().scale_factor;
        self.system.store(system.to_bits(), Relaxed);
        ctx.set_zoom_factor(doc::scale() / system as f32); // so that 100 % is 100 % on every screen
        self.view.lock().unwrap_or_else(|e| e.into_inner()).user = doc::user_patches().0;
        self.shared.ahead.start();
        self.host = Some(host);
        Ok(())
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut nice_plug_egui::Frame) {
        let Some(host) = &self.host else { return };
        if std::mem::take(&mut self.first) {
            // the zoom may just have been put right, and the window would follow it
            let (w, h) = self.params.window.lock().unwrap_or_else(|e| e.into_inner()).size;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w as f32, h as f32) / ui.ctx().pixels_per_point()));
        }
        let mut view = self.view.lock().unwrap_or_else(|e| e.into_inner());
        ResizableWindow::new("patcher").min_size(egui::vec2(640.0, 480.0)).show(ui, |ui| {
            egui::Frame::new().inner_margin(8.0).show(ui, |ui| frame(ui, &mut view, &self.params, &self.shared, &host.param_setter()));
        });
        // knobs the host turns repaint by themselves; this is for the CPU meter and the messages
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
    fn resized(&mut self, now: baseview::WindowSize) {
        self.params.window.lock().unwrap_or_else(|e| e.into_inner()).size = (now.physical.width as u32, now.physical.height as u32);
    }
    fn editor_closed(&mut self) {
        self.shared.loose.lock().unwrap_or_else(|e| e.into_inner()).finish(&self.params, &self.shared);
        self.shared.probe.block.store(0, Relaxed); // nobody looks inside any more, so the circuit may sleep
        look_into(None, &self.params.doc.lock().unwrap_or_else(|e| e.into_inner()).clone(), &self.shared);
        self.host = None;
    }
}

/// The patch before a change, with the knobs where they stood, and the one that was turned, if one was.
struct Step {
    old: Doc,
    turned: Option<Target>,
}
/// A knob on a macro is turned in the host and not in the patch, so whoever turns one says so here; once for a whole drag.
pub(crate) fn turned(ui: &Ui, t: &Target) {
    ui.data_mut(|m| m.insert_temp(egui::Id::unique("turned"), Some(t.clone())));
}

fn frame(ui: &mut Ui, view: &mut View, p: &PatcherParams, shared: &Shared, setter: &ParamSetter) {
    if shared.loose.lock().unwrap_or_else(|e| e.into_inner()).go_on(p, shared) {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(15));
    }
    let before = p.doc.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut d = before.clone();
    let before_names: [Option<String>; MACROS] = std::array::from_fn(|m| before.slot_name(m));
    let bases = p.bases();
    let all = ui.available_rect_before_wrap();
    let above = egui::Rect::from_min_max(all.min, egui::pos2(all.right(), (all.bottom() - help::HEIGHT).max(all.top())));
    let notes = view.canvas.notes.clone();
    let undone = ui.scope_builder(egui::UiBuilder::new().max_rect(above), |ui| {
        ui.shrink_clip_rect(above.expand(8.0)); // up to the window's edge, but not into the bar
        draw(ui, &mut d, view, p, shared, setter)
    }).inner;
    help::bar(ui, egui::Rect::from_min_max(egui::pos2(all.left(), above.bottom() + 5.0), all.max));
    let held = ui.input(|i| i.pointer.any_down());
    let came = |b: &circuit_engine::Instance| before.patch.blocks.iter().all(|o| (&o.id, &o.kind) != (&b.id, &b.kind));
    if !undone && d.patch.blocks.iter().any(came) {
        let new = d.knobs(came);
        automate(&mut d, new, p, setter);
    }
    if d != before && view.canvas.notes == notes {
        view.canvas.notes.clear(); // they were about the change before this one
    }
    let turned = ui.data_mut(|m| m.remove_temp::<Option<Target>>(egui::Id::unique("turned"))).flatten();
    if (d != before && commit(d, &before, p, shared) || turned.is_some()) && !undone {
        if !view.in_gesture || turned.is_some() {
            let mut old = before;
            old.bake(&bases);
            view.undo.push(Step { old, turned });
            if view.undo.len() > 100 {
                view.undo.remove(0);
            }
        }
        view.in_gesture = held;
    }
    view.in_gesture &= held;
    let now = p.doc.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if (0..MACROS).any(|m| now.slot_name(m) != before_names[m]) {
        setter.raw_context.names_changed();
    }
    look_into(view.inside.as_ref().map(|s| s.block.as_str()), &now, shared);
}

/// Build the patch and hand it to the audio side, if that is running.
fn send(d: &Doc, shared: &Shared) -> Result<(), String> {
    shared.loose.lock().unwrap_or_else(|e| e.into_inner()).overtaken();
    let now = Running::now(shared);
    let rig = now.build(d)?;
    now.hand_over(rig, shared);
    Ok(())
}

/// What the host and the window want at the moment.
#[derive(Clone, PartialEq)]
struct Running {
    rate: f32, // 0 = not running
    rendering: bool,
    open: Option<String>,
}
impl Running {
    fn now(shared: &Shared) -> Running {
        Running { rate: f32::from_bits(shared.sample_rate.load(Relaxed)), rendering: shared.rendering.load(Relaxed), open: shared.open.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    }
    fn build(&self, d: &Doc) -> Result<Rig, String> {
        Rig::build_open(d, if self.rate > 0.0 { self.rate as f64 } else { 48e3 }, self.rendering, self.open.as_ref())
    }
    fn hand_over(&self, rig: Rig, shared: &Shared) {
        if self.rate > 0.0 {
            shared.tx.lock().unwrap_or_else(|e| e.into_inner()).write(Parcel(Some(Box::new(rig))));
        }
    }
}

/// Other tolerances mean other part values in every voice, and finding all their resting points can take longer than a frame of the window. So this is
/// done beside the window, one build at a time and always the newest wish: the slider follows the mouse, and the sound follows as fast as it can.
#[derive(Default)]
pub struct Loose {
    busy: Option<Job>,
    again: bool,          // the sliders have moved on since that job began
    good: Option<Spread>, // the last tolerances that could be built
}
struct Job {
    doc: Doc,
    running: Running,
    thread: std::thread::JoinHandle<Result<Rig, String>>,
}
impl Loose {
    fn wish(&mut self, before: &Doc) {
        self.good.get_or_insert(before.play.spread);
        self.again = true;
    }
    /// The whole patch is built anew by somebody else, with the newest tolerances.
    fn overtaken(&mut self) {
        self.again = false;
        self.good = None;
        if let Some(job) = &mut self.busy {
            job.running.rate = -1.0; // nobody waits for this one now
        }
    }
    /// Called with every frame. True: there is still something to do.
    fn go_on(&mut self, p: &PatcherParams, shared: &Shared) -> bool {
        if self.busy.as_ref().is_some_and(|j| j.thread.is_finished()) {
            let Job { doc, running, thread } = self.busy.take().unwrap();
            let made = thread.join().unwrap_or_else(|_| Err("the voices could not be built".into()));
            let mut now = p.doc.lock().unwrap_or_else(|e| e.into_inner());
            if running == Running::now(shared) && same_sound(&Doc { play: Play { spread: now.play.spread, ..doc.play.clone() }, ..doc.clone() }, &now) {
                let mut error = shared.error.lock().unwrap_or_else(|e| e.into_inner());
                match made {
                    Ok(rig) => {
                        running.hand_over(rig, shared);
                        self.good = Some(doc.play.spread);
                        error.clear();
                    }
                    Err(e) if !self.again => {
                        now.play.spread = self.good.unwrap_or(now.play.spread);
                        *error = e;
                    }
                    Err(_) => {} // the next one may work
                }
            }
        }
        if self.busy.is_none() && std::mem::take(&mut self.again) {
            let doc = p.doc.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let running = Running::now(shared);
            let (d, r) = (doc.clone(), running.clone());
            match std::thread::Builder::new().stack_size(8 << 20).spawn(move || r.build(&d)) {
                Ok(thread) => self.busy = Some(Job { doc, running, thread }),
                Err(_) => if let Ok(rig) = running.build(&doc) { running.hand_over(rig, shared) }, // no thread to be had: the window waits
            }
        }
        if self.busy.is_none() {
            self.good = None;
        }
        self.busy.is_some()
    }
    /// The window closes: what was asked for still has to happen.
    fn finish(&mut self, p: &PatcherParams, shared: &Shared) {
        while self.go_on(p, shared) {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}
/// The host may unload this code right after the plugin is gone, so the thread has to be gone first.
impl Drop for Loose {
    fn drop(&mut self) {
        if let Some(job) = self.busy.take() {
            let _ = job.thread.join();
        }
    }
}

/// Do they differ in nothing that the audio side knows?
fn same_sound(d: &Doc, old: &Doc) -> bool {
    Doc { layout: old.layout.clone(), name: old.name.clone(), render_high: old.render_high, ..d.clone() } == *old
}

/// Another drawing was opened, or closed. In Draft and HQ the block then changes its model, so the patch has to be built again.
fn look_into(open: Option<&str>, d: &Doc, shared: &Shared) {
    let was = { let mut o = shared.open.lock().unwrap_or_else(|e| e.into_inner()); if o.as_deref() == open { return } std::mem::replace(&mut *o, open.map(Into::into)) };
    let stage = player::stage(d.quality_when(shared.rendering.load(Relaxed)));
    let staged = |id: Option<&str>| d.patch.blocks.iter().any(|b| Some(b.id.as_str()) == id && circuit_engine::blocks::stage::has(stage, &b.kind));
    if staged(open) || staged(was.as_deref()) {
        let _ = send(d, shared); // what is stored has been built before, so this works; if not, the old one plays on
    }
}

/// Keep an edit only if it can be played, and hand it to the audio side. Moving blocks around does not concern the audio.
fn commit(mut d: Doc, before: &Doc, p: &PatcherParams, shared: &Shared) -> bool {
    d.prune();
    if !same_sound(&d, before) && same_sound(&Doc { play: Play { spread: before.play.spread, ..d.play.clone() }, ..d.clone() }, before) {
        shared.loose.lock().unwrap_or_else(|e| e.into_inner()).wish(before);
    } else if !same_sound(&d, before) {
        let mut error = shared.error.lock().unwrap_or_else(|e| e.into_inner());
        if let Err(e) = send(&d, shared) {
            *error = e;
            return false;
        }
        error.clear();
    }
    *p.doc.lock().unwrap_or_else(|e| e.into_inner()) = d;
    true
}

fn turn(setter: &ParamSetter, p: &FloatParam, v: f32) {
    setter.begin_set_parameter(p);
    setter.set_parameter(p, v);
    setter.end_set_parameter(p);
}

fn open(d: &mut Doc, new: Doc, p: &PatcherParams, setter: &ParamSetter) {
    for (m, pos) in p.macros.iter().zip(new.macro_positions()) {
        if let Some(pos) = pos {
            turn(setter, &m.pos, pos);
        }
    }
    *d = new;
}

/// How large everything is drawn. The window grows and shrinks along, so it keeps showing the same part of the patch.
fn size_menu(ui: &mut Ui, shared: &Shared) {
    let now = ui.ctx().pixels_per_point();
    value::menu(ui, format!("{:.0} %  v", 100.0 * now), |ui| {
        for s in doc::SCALES {
            if ui.selectable_label((s - now).abs() < 0.01, format!("{:.0} %", 100.0 * s)).clicked() {
                ui.ctx().set_zoom_factor(s / ui.ctx().native_pixels_per_point().unwrap_or(1.0)); // the window follows
                if !cfg!(test) {
                    if let Err(e) = doc::save_scale(s) {
                        *shared.error.lock().unwrap_or_else(|e| e.into_inner()) = format!("size not remembered: {e}");
                    }
                }
                ui.close();
            }
        }
    }).response.tip("Size", "Size of the window and everything in it, for all your projects.");
}

/// Returns true if the change it made was an undo.
fn draw(ui: &mut Ui, d: &mut Doc, view: &mut View, p: &PatcherParams, shared: &Shared, setter: &ParamSetter) -> bool {
    let mut undone = false;
    ui.horizontal(|ui| {
        let off = p.bypass.value();
        if ui.selectable_label(!off, if off { "Off" } else { "On" }).tip("On / Off", "Off: nothing is computed. The effect then lets the sound through as it came in, the instrument is silent. The same as the bypass switch of your host.").clicked() {
            setter.begin_set_parameter(&p.bypass);
            setter.set_parameter(&p.bypass, !off);
            setter.end_set_parameter(&p.bypass);
        }
        ui.label(RichText::new("PATCHER").strong().color(ACCENT));
        // a long name would push the window's size menu over the edge
        let short = if d.name.chars().count() > 24 { d.name.chars().take(23).chain(['…']).collect() } else { d.name.clone() };
        value::menu(ui, format!("{short}  v"), |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend); // a menu is narrow by itself
            let mut chosen = None;
            let mut offer = |ui: &mut Ui, title: &str, list: Vec<Doc>| {
                value::menu(ui, title, |ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    // side by side when there are many: a list that has to be scrolled hides its end
                    egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| ui.horizontal_top(|ui| for part in list.chunks(if list.len() > 16 { list.len().div_ceil(2) } else { 16 }) {
                        ui.vertical(|ui| for new in part {
                            if ui.selectable_label(new.name == d.name, &new.name).clicked() {
                                chosen = Some(new.clone());
                            }
                        });
                    }));
                });
            };
            for folder in doc::FOLDERS {
                offer(ui, folder, doc::factory_folder(folder).collect());
            }
            if !view.user.is_empty() {
                ui.separator();
                ui.label(RichText::new("Yours").weak());
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| for list in view.user.chunk_by(|a, b| a.0 == b.0) {
                    let title = if list[0].0.is_empty() { "In no folder" } else { &list[0].0 };
                    offer(ui, title, list.iter().map(|l| l.1.clone()).collect());
                });
            }
            if let Some(mut new) = chosen {
                new.automate(new.knobs(|_| true));
                open(d, new, p, setter);
                ui.close();
            }
        });
        if ui.button("Save as...").tip("Save as", "Saves the patch with all its knobs as one of your own. It then appears in the patch menu.").clicked() {
            let folder = view.user.iter().find(|u| u.1.name == d.name).map_or("", |u| &u.0);
            view.save_as = Some(if folder.is_empty() { d.name.clone() } else { format!("{folder}/{}", d.name) });
        }
        if ui.add_enabled(!view.undo.is_empty(), egui::Button::new("Undo")).tip("Undo", "Takes back the last change to the patch, up to a hundred of them.").clicked() {
            let Step { old, turned } = view.undo.pop().unwrap();
            let kinds = |d: &Doc| d.patch.blocks.iter().map(|b| (b.id.clone(), b.kind.clone(), b.preset.clone())).collect::<Vec<_>>();
            if old.macros != d.macros || old.name != d.name || kinds(&old) != kinds(d) {
                open(d, old, p, setter); // the macros meant something else then: put them back too
            } else {
                // only the knob that was turned: the host may have moved others since
                let at = turned.and_then(|t| Some((old.macros.iter().position(|m| m.as_ref() == Some(&t))?, old.lookup(&t)?)));
                if let Some((m, (k, v))) = at {
                    turn(setter, &p.macros[m].pos, k.to_unit(v) as f32);
                }
                *d = old;
            }
            undone = true;
        }
        let add = value::menu(ui, "+ block", |ui| add_menu(ui, d, None));
        view.importing |= add.inner == Some(true);
        add.response.tip("+ block", "Adds a filter, oscillator, effect or envelope to the patch. A right-click on the background does the same, at that place.");
        ui.selectable_value(&mut view.as_list, false, "Patch").tip("Patch", "The patch as blocks and cables.");
        ui.selectable_value(&mut view.as_list, true, "List").tip("List", "The same patch as a plain list of sliders.");
        egui::ComboBox::from_id_salt("quality").width(80.0).selected_text(d.quality.name()).show_ui(ui, |ui| {
            for (q, about) in [(Quality::Draft, "half the internal sample rate and simpler models, half the CPU or less"), (Quality::Normal, "at least 176 kHz inside"), (Quality::High, "for rendering: twice the internal sample rate and the most detailed models")] {
                ui.selectable_value(&mut d.quality, q, format!("{}: {about}", q.name()));
            }
        }).response.tip("Quality", "How finely the circuits are worked out while you play. Draft: half the CPU or less. HQ offline: twice or more, for rendering. The Jupiter-8 and SH-101 filters and the vintage VCA also switch to simpler or more detailed models of their parts; while their drawing is open they play as in Normal.");
        voices_menu(ui, d);
        let last = shared.rendered.load(Relaxed);
        ui.checkbox(&mut d.render_high, if last > 0 { format!("Render HQ (last {last}x)") } else { "Render HQ".into() })
            .tip("Render HQ", "Switches to HQ offline while the host renders to a file. Afterwards it says how much oversampling was really used; if nothing, the host did not say it was rendering.");
        ui.label("Vol");
        let bar = ui.add(nice_plug_egui::widgets::ParamSlider::for_param(&p.volume, setter).with_width(50.0));
        let bar = bar.tip(&format!("Vol   {:.1} dB", p.volume.value()), "Volume of the plugin. It belongs to your project, not to the patch.");
        if let Some(v) = value::over(ui, &bar, &format!("{:.1}", p.volume.value())) {
            turn(setter, &p.volume, (v as f32).clamp(-60.0, 24.0));
        }
        let load = 100.0 * f32::from_bits(shared.load.load(Relaxed));
        let text = RichText::new(if p.bypass.value() { "off".into() } else if shared.awake.load(Relaxed) == 0 { "asleep".into() } else { format!("CPU {load:.0} %") });
        ui.label(if load > 90.0 { text.color(WARN) } else { text.weak() })
            .tip("CPU", "How much of the time there is goes into the sound, at the worst moment lately. At 100 % it breaks up: choose Draft, use fewer voices, or turn down a filter that whistles very high: that is the most expensive thing to solve. Asleep: no key is down, nothing comes in and the last sound has died away for three seconds, so nothing is computed.");
        let n = shared.troubles.load(Relaxed);
        size_menu(ui, shared);
        if n > 0 {
            ui.label(RichText::new(format!("{n} unsettled")).color(WARN))
                .tip("Unsettled", "Samples on which the feedback did not settle. High quality usually helps.");
        }
    });
    if let Some(name) = &mut view.save_as {
        let (mut done, mut save) = (false, false);
        ui.horizontal(|ui| {
            ui.text_edit_singleline(name).tip("Name", "Write Folder/Name to put it in a folder.");
            let exists = doc::file_for(name).is_some_and(|f| f.exists());
            save = ui.button(if exists { "Replace" } else { "Save" }).clicked();
            done = ui.button("Cancel").clicked();
        });
        if save {
            let (folder, new) = doc::split_name(name);
            d.name = new.to_string();
            let mut file = d.clone();
            file.bake(&p.bases());
            match doc::save(folder, &file) {
                Ok(()) => done = true,
                Err(e) => *shared.error.lock().unwrap_or_else(|e| e.into_inner()) = format!("not saved: {e}"),
            }
            view.user = doc::user_patches().0;
        }
        if done {
            view.save_as = None;
        }
    }
    let error = shared.error.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !error.is_empty() {
        ui.label(RichText::new(error).color(WARN));
    }
    if !view.canvas.notes.is_empty() {
        ui.label(RichText::new(view.canvas.notes.join(" ")).color(WARN));
    }
    copy_tabs(ui, d, p, setter, shared);
    ui.separator();
    if let Some((id, name)) = &mut view.canvas.save {
        let kind = d.patch.blocks.iter().find(|b| &b.id == id).map(|b| b.kind.clone());
        let mut done = kind.is_none();
        ui.horizontal(|ui| {
            ui.label(format!("Module preset from '{id}':"));
            ui.text_edit_singleline(name);
            let exists = kind.as_ref().and_then(|k| doc::module_file(k, name)).is_some_and(|f| f.exists());
            if ui.button(if exists { "Replace module" } else { "Save module" }).clicked() {
                let mut now = d.clone();
                now.bake(&p.bases());
                if let Some(b) = now.patch.blocks.iter().find(|b| &b.id == id) {
                    match doc::save_module(&doc::Module::of(b, name.trim())) {
                        Ok(()) => {
                            d.patch.blocks.iter_mut().filter(|b| &b.id == id).for_each(|b| b.preset = Some(name.trim().into()));
                            done = true;
                        }
                        Err(e) => *shared.error.lock().unwrap_or_else(|e| e.into_inner()) = format!("not saved: {e}"),
                    }
                }
            }
            done |= ui.button("Cancel").clicked();
        });
        if done {
            view.canvas.save = None;
        }
    }
    view.importing |= std::mem::take(&mut view.canvas.import);
    if view.importing {
        view.importing = import::show(ui, d, &mut view.import);
        return undone;
    }
    if let Some(id) = view.canvas.open.take() {
        if d.patch.blocks.iter().any(|b| b.id == id && b.kind == "control") {
            view.steps = Some(sequencer::State::new(id));
        } else {
            view.inside = Some(schematic::State::new(id));
        }
    }
    if let Some(s) = &mut view.steps {
        if sequencer::show(ui, d, s, &mut view.canvas.save, p, shared, setter) {
            return undone;
        }
        view.steps = None;
        shared.probe.block.store(0, Relaxed);
    }
    if let Some(s) = &mut view.inside {
        if schematic::show(ui, d, s, p, shared, setter) {
            return undone;
        }
        view.inside = None;
        shared.probe.block.store(0, Relaxed);
    }
    if !view.as_list {
        canvas::show(ui, d, &mut view.canvas, p, setter);
        return undone;
    }
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        blocks_ui(ui, d, p, setter);
        ui.separator();
        cables_ui(ui, d, view, p, setter);
    });
    undone
}

const COPY: &str = "copy shown";
/// Whose settings the knobs show: 0 = the first copy's.
pub fn copy_shown(ui: &Ui, d: &Doc) -> usize {
    ui.data(|m| m.get_temp::<usize>(egui::Id::unique(COPY))).unwrap_or(0).min(d.copies() - 1)
}

/// One tab per copy. All show the same patch, each with its copy's settings.
/// A small knob for how far apart copies or voices stand, with its value beside it.
fn spread_knob(ui: &mut Ui, d: &mut Doc, t: &Target, name: &str, p: &PatcherParams, setter: &ParamSetter) {
    let (at, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
    canvas::dial(ui, d, t, at.center(), 9.0, None, p, setter);
    let stored = d.lookup(t).map_or(0.0, |l| l.1);
    let now = d.macros.iter().position(|m| m.as_ref() == Some(t)).map_or(stored, |m| p.macros[m].pos.unmodulated_normalized_value() as f64);
    ui.label(format!("{name} {:.0} %", 100.0 * now));
}

fn copy_tabs(ui: &mut Ui, d: &mut Doc, p: &PatcherParams, setter: &ParamSetter, shared: &Shared) {
    let now = copy_shown(ui, d);
    shared.probe.copy.store(now, Relaxed);
    if d.copies() < 2 {
        if d.fans() {
            ui.horizontal(|ui| spread_knob(ui, d, &Target::Fan, "voices spread", p, setter));
        }
        return;
    }
    ui.horizontal(|ui| {
        for c in 0..d.copies() {
            let name = format!("Copy {}", c + 1);
            let about = if c == 0 { "What you turn here, or automate, moves the other copies along." } else { "What you turn here is kept as the distance from copy 1. Double-click a knob: like copy 1." };
            if ui.selectable_label(now == c, &name).tip(&name, about).clicked() {
                ui.data_mut(|m| m.insert_temp(egui::Id::unique(COPY), c));
            }
        }
        ui.separator();
        spread_knob(ui, d, &Target::Spread, "spread", p, setter);
        if d.fans() {
            spread_knob(ui, d, &Target::Fan, "voices", p, setter);
        }
        ui.separator();
        if now > 0 {
            let own = d.apart.iter().filter(|a| a.copy == now + 1).count();
            if ui.add_enabled(own > 0, egui::Button::new("Like copy 1").small()).tip("Like copy 1", "Puts all knobs of this copy where those of the first copy are.").clicked() {
                d.apart.retain(|a| a.copy != now + 1);
            }
            ui.label(RichText::new(match own { 0 => "same settings as copy 1".into(), 1 => "1 setting of its own".into(), n => format!("{n} settings of its own") }).weak());
        } else {
            ui.label(RichText::new("grey lines on a knob: where the other copies are").weak());
        }
    });
}

/// For all circuits of the patch at once. Blocks that are formulas have no parts, so of these sliders they only follow the tuning.
fn tolerances(ui: &mut Ui, s: &mut Spread, keys: bool) {
    for (v, most, unit, label) in [(&mut s.resistors, 10.0, " %", "resistors"), (&mut s.capacitors, 20.0, " %", "capacitors"),
                                   (&mut s.transistors, 50.0, " %", "transistors, diodes"), (&mut s.tuning, 50.0, " cents", "tuning")] {
        if label == "tuning" && !keys {
            continue; // there are no notes to be out of tune
        }
        let bar = ui.add(egui::Slider::new(v, 0.0..=most).suffix(unit).max_decimals(1).text(label));
        if let Some(new) = value::over(ui, &bar, &format!("{v:.1}")) {
            *v = new.clamp(0.0, most);
        }
    }
    if ui.button("Other parts from the same bins").clicked() {
        s.seed = s.seed.wrapping_add(1);
    }
}

fn voices_menu(ui: &mut Ui, d: &mut Doc) {
    let (effect, keys) = (d.is_effect(), d.has_keys());
    let play = &mut d.play;
    let name = |n: usize| if n == 1 { "Mono".into() } else { format!("Poly {n}") };
    let voices = name(if keys { play.voices } else { 1 });
    let title = if play.copies > 1 { format!("{voices} x{}  v", play.copies) } else { format!("{voices}  v") };
    value::menu(ui, title, |ui| {
        ui.set_min_width(300.0);
        if keys {
            ui.horizontal(|ui| {
                for n in circuit_engine::poly::COUNTS {
                    ui.selectable_value(&mut play.voices, n, name(n));
                }
            });
            ui.separator();
            if play.voices == 1 {
                ui.label("A key pressed while another is down");
                ui.radio_value(&mut play.restart, false, "slides on, envelopes keep running");
                ui.radio_value(&mut play.restart, true, "restarts the envelopes");
                ui.label(RichText::new("Patterns of a control board go their own way.").weak());
            } else {
                ui.label("Every voice is its own copy of the circuit. Parts differ by up to");
                tolerances(ui, &mut play.spread, true);
            }
        } else {
            ui.label(RichText::new("No keys play this effect, so it has one voice.").weak());
        }
        ui.separator();
        ui.label(if effect { "Stereo copies: each hears its side, and has a tab with its own settings" } else { "Stereo copies of every voice, each with a tab for its own settings" });
        ui.horizontal(|ui| {
            for n in circuit_engine::poly::COPIES {
                ui.selectable_value(&mut play.copies, n, if n == 1 { "none".into() } else { format!("{n} copies") });
            }
        });
        if play.copies > 1 && (!keys || play.voices == 1) {
            ui.label("Each copy has parts of its own. They differ by up to");
            tolerances(ui, &mut play.spread, keys);
        }
        let mut other = play.rendering.is_some();
        if ui.checkbox(&mut other, "Other numbers while rendering")
            .tip("Other numbers while rendering", "More voices and copies when the host writes a file, where it does not matter how long that takes. Up to eight processor cores work side by side.").changed() {
            play.rendering = other.then_some([play.voices, play.copies]);
        }
        if let Some([voices, copies]) = &mut play.rendering {
            ui.horizontal(|ui| {
                for n in circuit_engine::poly::COUNTS.into_iter().filter(|_| keys) {
                    ui.selectable_value(voices, n, if n == 1 { "1 voice".into() } else { format!("{n}") });
                }
                ui.separator();
                for n in circuit_engine::poly::COPIES {
                    ui.selectable_value(copies, n, if n == 1 { "1 copy".into() } else { format!("x{n}") });
                }
            });
        }
        let circuits = if keys { play.voices } else { 1 } * play.copies;
        if circuits > 8 {
            ui.label(RichText::new(format!("{circuits} circuits at once: probably too many to play live")).color(WARN));
        }
        if circuits >= 8 {
            let can = circuit_engine::poly::takes_eight();
            ui.add_enabled(can, egui::Checkbox::new(&mut play.one_thread, "Eight voices on one thread"))
                .tip("Eight voices on one thread", "On: less CPU in all, good for a big project. Off: two threads share the work, so each block is done sooner, good for playing live. Same sound.");
            if !can {
                ui.label(RichText::new("needs a processor with AVX-512").weak());
            }
        }
        ui.separator();
        let s = &mut play.spread;
        ui.checkbox(&mut s.noise, "Parts make their own noise")
            .tip("Noise of the parts", "Every resistor, transistor and op-amp hisses as much as a real one, so quiet passages breathe and no two notes are the same. Costs some CPU.");
        let bar = ui.add(egui::Slider::new(&mut s.drift, 0.0..=20.0).suffix(" cents").max_decimals(1).text("slow drift"))
            .tip("Slow drift", "Transistors warm and cool by tiny amounts, each on its own, over some 15 seconds. Oscillators and filters built from parts wander by about this much. 1 to 3 is a healthy old synth, 10 a sick one.");
        if let Some(new) = value::over(ui, &bar, &format!("{:.1}", s.drift)) {
            s.drift = new.clamp(0.0, 20.0);
        }
    })
    .response
    .tip("Voices", "One voice or several, how much they differ, and whether parts make noise and drift. Each voice costs CPU; Draft helps most.");
}

/// `at`: where the background was clicked. Folders then open in place, because next to a menu at the window's edge there is no room.
/// True: a circuit is to be imported.
fn add_menu(ui: &mut Ui, d: &mut Doc, at: Option<[f32; 2]>) -> bool {
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    let kinds: Vec<&str> = d.addable().collect();
    let mut list = |ui: &mut Ui, here: &[&str]| for kind in here {
        let what = blocks::spec(kind).map(|s| s.what).unwrap_or_default();
        if ui.button(doc::title(kind)).tip(doc::title(kind), &what).clicked() {
            d.add_block(kind, at);
            ui.close();
        }
    };
    let id = egui::Id::unique("open block folder");
    let mut open = ui.data(|m| m.get_temp::<usize>(id));
    for (n, (folder, all)) in doc::BLOCK_FOLDERS.iter().enumerate() {
        let here: Vec<&str> = all.iter().filter(|k| kinds.contains(k)).copied().collect();
        if here.is_empty() {
            continue;
        }
        if at.is_none() {
            value::menu(ui, *folder, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                list(ui, &here);
            });
            continue;
        }
        if ui.selectable_label(open == Some(n), *folder).clicked() {
            open = if open == Some(n) { None } else { Some(n) };
        }
        if open == Some(n) {
            ui.indent(n, |ui| list(ui, &here));
        }
    }
    let (own, bad) = doc::user_circuits();
    if !own.is_empty() || !bad.is_empty() {
        let n = doc::BLOCK_FOLDERS.len();
        let all = |ui: &mut Ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            list(ui, &own.iter().map(|k| k.as_str()).collect::<Vec<_>>());
            for (file, why) in &bad {
                ui.label(RichText::new(format!("{file} can't be used")).weak()).tip(file, why);
            }
        };
        if at.is_none() {
            value::menu(ui, "Your circuits", all);
        } else {
            if ui.selectable_label(open == Some(n), "Your circuits").clicked() {
                open = if open == Some(n) { None } else { Some(n) };
            }
            if open == Some(n) {
                ui.indent(n, all);
            }
        }
    }
    ui.data_mut(|m| match open {
        Some(n) => { m.insert_temp(id, n); }
        None => m.remove::<usize>(id),
    });
    ui.separator();
    let import = ui.button("Import a circuit...").tip("Import a circuit", "Makes a block of your own schematic, from a netlist of KiCad or SPICE.").clicked();
    if import {
        ui.close();
    }
    import
}

/// Presets for one block. Loading one leaves the cables and the other blocks alone.
fn module_menu(ui: &mut Ui, d: &mut Doc, id: &str, save: &mut Option<(String, String)>, notes: &mut Vec<String>, p: &PatcherParams, setter: &ParamSetter) {
    let Some(b) = d.patch.blocks.iter().find(|b| b.id == id).cloned() else { return };
    if let Some(now) = &b.preset {
        ui.label(RichText::new(format!("from: {now}")).weak());
    }
    for (title, list) in [("Factory", doc::factory_modules()), ("Yours", doc::user_modules())] {
        for (n, m) in list.iter().filter(|m| m.kind == b.kind).enumerate() {
            if n == 0 {
                ui.label(RichText::new(title).weak());
            }
            if ui.button(&m.name).clicked() {
                let mut new = d.clone();
                new.bake(&p.bases());
                new.patch.blocks.iter_mut().filter(|b| b.id == id).for_each(|b| m.apply(b));
                open(d, new, p, setter);
                ui.close();
            }
        }
    }
    if let Some((class, others)) = crate::swap::choices(&b.kind) {
        value::menu(ui, "Swap for", |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            for kind in others {
                let what = blocks::spec(kind).map(|s| s.what).unwrap_or_default();
                if ui.button(doc::title(kind)).tip(doc::title(kind), &what).clicked() {
                    let mut new = d.clone();
                    new.bake(&p.bases());
                    match new.swap(id, kind) {
                        Ok(said) => {
                            open(d, new, p, setter);
                            *notes = said;
                        }
                        Err(e) => *notes = vec![e],
                    }
                    ui.close();
                }
            }
        }).response.tip("Swap for", &format!("Puts another one of \"{class}\" in its place. Cables, cutoff, times and loudness are carried over to do about the same as now."));
    }
    if ui.button("Save this module...").clicked() {
        *save = Some((id.into(), b.preset.unwrap_or_default()));
        ui.close();
    }
}

/// Put a value on a macro or take it off. `v` is what it is now, so the sound stays put.
fn macro_menu(ui: &mut Ui, d: &mut Doc, t: &Target, k: &Knob, v: f64, p: &PatcherParams, setter: &ParamSetter) {
    let on = d.macros.iter().position(|m| m.as_ref() == Some(t));
    let mut to = None;
    let free: Vec<usize> = (0..MACROS).filter(|m| d.macros[*m].is_none()).collect();
    if let Some(m) = on {
        ui.label(format!("Automated: \"{}\" in the host (M{})", d.slot_name(m).unwrap_or_default(), m + 1));
        if ui.button("Stop automating").tip("Stop automating", "Takes it away from the host, until you turn it again. That frees its macro.").clicked() {
            to = Some(None);
        }
    } else if let Some(m) = free.first() {
        let b = ui.button("Automate").tip("Automate", "The host then sees this value under its name, to record, draw or modulate. Turning it does the same.");
        if b.clicked() {
            to = Some(Some(*m));
        }
    }
    value::menu(ui, "Choose macro", |ui| {
        ui.set_width(330.0);
        ui.horizontal_wrapped(|ui| for m in free {
            if ui.button(format!("Macro {}", m + 1)).clicked() {
                to = Some(Some(m));
            }
        });
    });
    if let Some(to) = to {
        if let Some(on) = on {
            d.macros[on] = None;
        }
        if let Some(m) = to {
            d.macros[m] = Some(t.clone());
            turn(setter, &p.macros[m].pos, k.to_unit(v) as f32);
        }
        d.set(t, v);
        if to.is_none() {
            ui.close();
        } // else it stays open: now the host's own entries appear in it
    } else if let Some(m) = on {
        host_menu(ui, p.macros[m].pos.as_ptr(), setter.raw_context);
    }
}

/// What the host itself can do with a parameter: map a controller or a modulator, show its automation, and whatever else it has. The answer to the
/// question comes a moment later. Hosts without such a menu leave this empty.
fn host_menu(ui: &mut Ui, param: ParamPtr, host: &dyn GuiContextInner) {
    let (key, pass) = (egui::Id::unique("host's menu"), ui.ctx().cumulative_pass_nr());
    let asked = ui.data(|d| d.get_temp::<(ParamPtr, u64)>(key)).is_some_and(|(of, seen)| of == param && pass <= seen + 2);
    ui.data_mut(|d| d.insert_temp(key, (param, pass)));
    if !asked {
        host.ask_host_menu(param); // the menu was just opened
    }
    let Some(items) = host.host_menu(param).filter(|_| asked) else {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(20));
        return;
    };
    if !items.is_empty() {
        ui.separator();
    }
    if let Some(action) = host_items(ui, &items) {
        host.choose_host_menu(param, action);
        ui.close();
    }
}

fn host_items(ui: &mut Ui, mut items: &[HostMenuItem]) -> Option<u32> {
    let mut chosen = None;
    while let Some((item, rest)) = items.split_first() {
        items = rest;
        match item {
            HostMenuItem::Entry { label, enabled, checked, action } => {
                let clicked = match checked {
                    Some(on) => ui.add_enabled(*enabled, egui::Checkbox::new(&mut on.clone(), label)).clicked(),
                    None => ui.add_enabled(*enabled, egui::Button::new(label)).clicked(),
                };
                if clicked {
                    chosen = Some(*action);
                }
            }
            HostMenuItem::Title(text) => { ui.label(RichText::new(text).weak()); }
            HostMenuItem::Separator => { ui.separator(); }
            HostMenuItem::Begin { label, enabled } => {
                // up to the end that belongs to it
                let mut deep = 1;
                let end = rest.iter().position(|i| {
                    deep += match i { HostMenuItem::Begin { .. } => 1, HostMenuItem::End => -1, _ => 0 };
                    deep == 0
                }).unwrap_or(rest.len());
                let inside = ui.add_enabled_ui(*enabled, |ui| value::menu(ui, label.as_str(), |ui| host_items(ui, &rest[..end])).inner.flatten()).inner;
                chosen = chosen.or(inside);
                items = rest.get(end + 1..).unwrap_or_default();
            }
            HostMenuItem::End => {}
        }
    }
    chosen
}

/// Slots for everything among `ts` that has none yet.
pub(crate) fn automate(d: &mut Doc, ts: Vec<Target>, p: &PatcherParams, setter: &ParamSetter) {
    for (m, u) in d.automate(ts) {
        // The host answers a block later, and until then a circuit that is built faster would play wherever this macro stood before. Nothing hears it yet.
        unsafe { p.macros[m].pos.as_ptr()._internal_set_normalized_value(u) };
        turn(setter, &p.macros[m].pos, u);
    }
}

/// The slot of a value that is about to be turned by hand; it gets one now if it has none. So the host learns of everything that is touched.
pub(crate) fn touch(d: &mut Doc, t: &Target, p: &PatcherParams, setter: &ParamSetter) -> Option<usize> {
    automate(d, vec![t.clone()], p, setter);
    d.macros.iter().position(|m| m.as_ref() == Some(t))
}

/// The colour of what the host's modulators do.
/// The other copies' settings on a knob.
pub const OTHERS: Color32 = Color32::from_rgba_premultiplied(120, 130, 140, 140);
const SWING: Color32 = Color32::from_rgb(255, 224, 110);

/// How far the host's modulation has lately taken this macro down and up, and where it is now: positions from 0 to 1. The host says only where it is, so
/// the edges are found by watching, and are forgotten in a few seconds. None while nothing modulates it. The last ones are the positions now: one, or one
/// for every note if the host moves it for each note on its own.
fn swing(ui: &Ui, m: usize, p: &PatcherParams) -> Option<(f64, f64, Vec<f64>)> {
    let pos = &p.macros[m].pos;
    let (base, now) = (pos.unmodulated_normalized_value() as f64, pos.modulated_normalized_value() as f64);
    let mut now: Vec<f64> = Some(now).into_iter().collect();
    if p.each.read(m).next().is_some() {
        now = p.each.read(m).collect();
    }
    let (least, most) = now.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v - base), h.max(v - base)));
    let still = least.abs().max(most.abs()) < 1e-4;
    let (key, time) = (egui::Id::unique(("swing", m)), ui.input(|i| i.time));
    let was = ui.data(|d| d.get_temp::<(f64, f64, f64)>(key));
    if still && was.is_none() {
        return None;
    }
    let (lo, hi, before) = was.unwrap_or((least, most, time));
    let fade = 1.0 - (-(time - before) / 3.0).exp();
    let (lo, hi) = (least.min(lo + fade * (least - lo)), most.max(hi + fade * (most - hi)));
    if still && hi - lo < 0.004 {
        ui.data_mut(|d| d.remove::<(f64, f64, f64)>(key));
        return None;
    }
    ui.data_mut(|d| d.insert_temp(key, (lo, hi, time)));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(20));
    Some(((base + lo).clamp(0.0, 1.0), (base + hi).clamp(0.0, 1.0), now))
}

fn number(v: f64) -> String {
    if v.abs() < 10.0 { format!("{v:.3}") } else { format!("{v:.1}") }
}

fn blocks_ui(ui: &mut Ui, d: &mut Doc, p: &PatcherParams, setter: &ParamSetter) {
    let mut remove = None;
    let per_row = ((ui.available_width() / 284.0) as usize).max(1); // frames do not wrap by themselves
    for first in (0..d.patch.blocks.len()).step_by(per_row) {
        ui.horizontal_top(|ui| for i in first..(first + per_row).min(d.patch.blocks.len()) {
            let (id, kind) = (d.patch.blocks[i].id.clone(), d.patch.blocks[i].kind.clone());
            let Some(spec) = blocks::spec(&kind) else { continue };
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(260.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(doc::shown(&id)).strong().color(ACCENT)).tip(&doc::shown(&id), &spec.what);
                        ui.label(RichText::new(doc::title(&kind)).weak());
                        if kind != "out" && !blocks::plays_notes(&kind) && ui.small_button("remove").clicked() {
                            remove = Some(i);
                        }
                    });
                    for k in &spec.knobs {
                        let t = Target::Knob { block: id.clone(), knob: k.id.clone() };
                        row(ui, d, &t, &k.id, p, setter);
                    }
                });
            });
        });
    }
    if let Some(i) = remove {
        d.patch.blocks.remove(i);
    }
}

/// One value: slider plus the macro it hangs on. A value on a macro moves that macro.
fn row(ui: &mut Ui, d: &mut Doc, t: &Target, label: &str, p: &PatcherParams, setter: &ParamSetter) {
    let Some((k, stored)) = d.lookup(t) else { return };
    let on = d.macros.iter().position(|m| m.as_ref() == Some(t));
    let copy = copy_shown(ui, d);
    let first = on.map_or(k.to_unit(stored), |m| p.macros[m].pos.unmodulated_normalized_value() as f64);
    let shift = d.shift(copy, t);
    let mut v = if on.is_none() && shift == 0.0 { stored } else { k.from_unit((first + shift).clamp(0.0, 1.0)) };
    ui.horizontal(|ui| {
        let slider = egui::Slider::new(&mut v, k.min..=k.max)
            .logarithmic(k.log)
            // egui's own rounding would count as an edit on every frame and fight the host's automation
            .clamping(egui::SliderClamping::Edits)
            .custom_formatter(|v, _| number(v))
            .text(label);
        let bar = ui.add(slider);
        let inset = bar.rect.height() / 2.5; // the handle's radius: the rail's ends
        let wide = ui.spacing().slider_width - 2.0 * inset;
        let x = |u: f64| bar.rect.left() + inset + (u + shift).clamp(0.0, 1.0) as f32 * wide;
        let y = bar.rect.y_range();
        for by in (0..d.copies()).filter(|c| *c != copy).map(|c| d.shift(c, t) - shift).filter(|by| by.abs() > 1e-4) {
            ui.painter().vline(x(first + by), y, egui::Stroke::new(1.0_f32, OTHERS));
        }
        if let Some((lo, hi, now)) = on.and_then(|m| swing(ui, m, p)) {
            ui.painter().rect_filled(egui::Rect::from_x_y_ranges(x(lo)..=x(hi), y.shrink(3.0)), 0.0, SWING.gamma_multiply(0.3));
            now.iter().for_each(|now| { ui.painter().vline(x(*now), y, egui::Stroke::new(1.0_f32, SWING)); });
        }
        help::knob(&bar, d, t, &k, &number(v), on);
        let new = value::over(ui, &bar, &number(v)).map(|v| k.from_unit(k.to_unit(v)));
        let on = if copy == 0 && on.is_none() && (bar.drag_started() || bar.changed() || new.is_some()) { touch(d, t, p, setter) } else { on };
        let hand = on.filter(|_| copy == 0 && (bar.dragged() || bar.drag_stopped())).map(|m| &p.macros[m].pos);
        if on.is_some() && copy == 0 && (bar.drag_started() || new.is_some() || bar.changed() && !bar.dragged()) {
            turned(ui, t);
        }
        if let Some(pos) = hand.filter(|_| bar.drag_started()) {
            setter.begin_set_parameter(pos);
        }
        if bar.changed() || new.is_some() {
            v = new.unwrap_or(v);
            match (on, hand) {
                _ if copy > 0 => d.set_shift(copy, t, k.to_unit(v) - first),
                (_, Some(pos)) => setter.set_parameter(pos, k.to_unit(v) as f32),
                (Some(m), None) => turn(setter, &p.macros[m].pos, k.to_unit(v) as f32),
                _ => d.set(t, v),
            }
        }
        if let Some(pos) = hand.filter(|_| bar.drag_stopped()) {
            setter.end_set_parameter(pos);
        }
        let name = on.map_or("-".into(), |m| format!("M{}", m + 1));
        value::menu(ui, RichText::new(name).color(if on.is_some() { ACCENT } else { Color32::GRAY }), |ui| macro_menu(ui, d, t, &k, v, p, setter));
    });
}

fn cables_ui(ui: &mut Ui, d: &mut Doc, view: &mut View, p: &PatcherParams, setter: &ParamSetter) {
    ui.label(RichText::new("Cables").strong().color(ACCENT));
    let mut remove = None;
    for i in 0..d.patch.cables.len() {
        let c = d.patch.cables[i].clone();
        ui.push_id(i, |ui| {
            ui.horizontal(|ui| {
                if ui.small_button("remove").clicked() {
                    remove = Some(i);
                }
                let t = Target::Cable { from: c.from.clone(), to: c.to.clone() };
                row(ui, d, &t, &format!("{}  >  {}", c.from, c.to), p, setter);
            });
        });
    }
    if let Some(i) = remove {
        d.patch.cables.remove(i);
    }
    let (mut outs, mut ins) = (Vec::new(), Vec::new());
    for b in &d.patch.blocks {
        let Some(s) = blocks::spec(&b.kind) else { continue };
        outs.extend(s.outputs.iter().filter(|_| b.kind != "out").map(|o| format!("{}.{}", b.id, o.id)));
        ins.extend(s.inputs.iter().map(|o| format!("{}.{}", b.id, o.id)));
    }
    ui.horizontal(|ui| {
        for (salt, choice, list) in [("from", &mut view.from, &outs), ("to", &mut view.to, &ins)] {
            if !list.contains(choice) {
                choice.clear();
            }
            egui::ComboBox::from_id_salt(salt).selected_text(if choice.is_empty() { salt.into() } else { doc::shown_end(choice) }).show_ui(ui, |ui| {
                for o in list {
                    ui.selectable_value(choice, o.clone(), doc::shown_end(o));
                }
            });
        }
        let new = !d.patch.cables.iter().any(|c| c.from == view.from && c.to == view.to);
        let ready = new && !view.from.is_empty() && !view.to.is_empty();
        if ui.add_enabled(ready, egui::Button::new("+ cable")).clicked() {
            d.connect(&view.from, &view.to);
        }
    });
}
