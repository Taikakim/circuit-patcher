//! The window: patch menu, macro bank, every block's knobs, and the cables as a list. The drawn patch view comes later; it can
//! edit the same `Doc` through the same `commit`.
use crate::doc::{self, cable_range, Doc, Target, MACROS};
use crate::player::{Parcel, Rig};
use crate::{PatcherParams, Shared};
use circuit_engine::{block::Knob, blocks, Cable, Instance};
use nih_plug::prelude::*;
use nih_plug_egui::egui::{self, Color32, RichText, Ui};
use nih_plug_egui::{create_egui_editor, resizable_window::ResizableWindow};
use std::sync::{atomic::Ordering::Relaxed, Arc};

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;

const ACCENT: Color32 = Color32::from_rgb(230, 160, 60);
const WARN: Color32 = Color32::from_rgb(240, 100, 80);

#[derive(Default)]
struct View {
    user: Vec<Doc>,
    save_as: Option<String>,
    from: String,
    to: String,
}

pub fn create(params: Arc<PatcherParams>, shared: Arc<Shared>) -> Option<Box<dyn Editor>> {
    let (state, p) = (params.editor.clone(), params.clone());
    create_egui_editor(
        state,
        View::default(),
        |ctx, view| {
            ctx.set_visuals(egui::Visuals::dark());
            view.user = doc::user_patches().0;
        },
        move |ctx, setter, view| {
            ResizableWindow::new("patcher").min_size(egui::vec2(640.0, 420.0)).show(ctx, &p.editor, |ui| {
                frame(ui, view, &p, &shared, setter);
            });
        },
    )
}

fn frame(ui: &mut Ui, view: &mut View, p: &PatcherParams, shared: &Shared, setter: &ParamSetter) {
    let before = p.doc.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut d = before.clone();
    draw(ui, &mut d, view, p, shared, setter);
    if d != before {
        commit(d, p, shared);
    }
}

/// Keep an edit only if it can be played, and hand it to the audio side.
fn commit(mut d: Doc, p: &PatcherParams, shared: &Shared) {
    d.prune();
    let running = f32::from_bits(shared.sample_rate.load(Relaxed)) as f64;
    let rig = Rig::build(&d, if running > 0.0 { running } else { 48e3 });
    let mut error = shared.error.lock().unwrap_or_else(|e| e.into_inner());
    match rig {
        Ok(rig) => {
            error.clear();
            *p.doc.lock().unwrap_or_else(|e| e.into_inner()) = d;
            if running > 0.0 {
                shared.tx.lock().unwrap_or_else(|e| e.into_inner()).write(Parcel(Some(Box::new(rig))));
            }
        }
        Err(e) => *error = e,
    }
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

fn draw(ui: &mut Ui, d: &mut Doc, view: &mut View, p: &PatcherParams, shared: &Shared, setter: &ParamSetter) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("CIRCUIT PATCHER").strong().color(ACCENT));
        ui.menu_button(format!("{}  v", d.name), |ui| {
            for (title, list) in [("Factory", doc::factory()), ("Yours", view.user.clone())] {
                ui.label(RichText::new(title).weak());
                for new in list {
                    if ui.button(&new.name).clicked() {
                        open(d, new, p, setter);
                        ui.close_menu();
                    }
                }
            }
        });
        if ui.button("Save as...").clicked() {
            view.save_as = Some(d.name.clone());
        }
        ui.checkbox(&mut d.high_quality, "High quality").on_hover_text("Twice the internal sample rate, about twice the CPU");
        ui.label("Volume");
        ui.add(nih_plug_egui::widgets::ParamSlider::for_param(&p.volume, setter).with_width(90.0));
        let n = shared.troubles.load(Relaxed);
        if n > 0 {
            ui.label(RichText::new(format!("{n} unsettled")).color(WARN))
                .on_hover_text("Samples on which the feedback did not settle. High quality usually helps.");
        }
    });
    if let Some(name) = &mut view.save_as {
        let (mut done, mut save) = (false, false);
        ui.horizontal(|ui| {
            ui.text_edit_singleline(name);
            let exists = doc::file_for(name).is_some_and(|f| f.exists());
            save = ui.button(if exists { "Replace" } else { "Save" }).clicked();
            done = ui.button("Cancel").clicked();
        });
        if save {
            d.name = name.trim().to_string();
            let mut file = d.clone();
            file.bake(&p.positions());
            match doc::save(&file) {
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
    ui.separator();
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        blocks_ui(ui, d, p, setter);
        ui.separator();
        cables_ui(ui, d, view, p, setter);
    });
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
                        ui.label(RichText::new(&id).strong().color(ACCENT)).on_hover_text(&spec.what);
                        ui.label(RichText::new(&kind).weak());
                        if kind != "out" && kind != "host" && ui.small_button("remove").clicked() {
                            remove = Some(i);
                        }
                    });
                    for k in &spec.knobs {
                        let t = Target::Knob { block: id.clone(), knob: k.id.clone() };
                        let stored = d.patch.blocks[i].knobs.get(&k.id).copied().unwrap_or(k.default);
                        if let Some(v) = row(ui, d, &t, k, stored, &k.id, p, setter) {
                            d.patch.blocks[i].knobs.insert(k.id.clone(), v);
                        }
                    }
                });
            });
        });
    }
    if let Some(i) = remove {
        d.patch.blocks.remove(i);
    }
    ui.menu_button("+ block", |ui| {
        for kind in blocks::kinds().filter(|k| *k != "out") {
            if kind == "host" && d.patch.blocks.iter().any(|b| b.kind == "host") {
                continue;
            }
            if ui.button(kind).clicked() {
                let id = (1..).map(|n| format!("{kind}{n}")).find(|id| d.patch.blocks.iter().all(|b| &b.id != id)).unwrap();
                d.patch.blocks.push(Instance { id, kind: kind.into(), knobs: Default::default() });
                ui.close_menu();
            }
        }
    });
}

/// One value: slider plus the macro it hangs on. A value on a macro moves that macro. Returns a new value for the patch.
#[allow(clippy::too_many_arguments)]
fn row(ui: &mut Ui, d: &mut Doc, t: &Target, k: &Knob, stored: f64, label: &str, p: &PatcherParams, setter: &ParamSetter) -> Option<f64> {
    let on = d.macros.iter().position(|m| m.as_ref() == Some(t));
    let mut v = on.map_or(stored, |m| k.from_unit(p.macros[m].pos.value() as f64));
    let mut out = None;
    ui.horizontal(|ui| {
        let slider = egui::Slider::new(&mut v, k.min..=k.max)
            .logarithmic(k.log)
            // egui's own rounding would count as an edit on every frame and fight the host's automation
            .clamping(egui::SliderClamping::Edits)
            .custom_formatter(|v, _| if v.abs() < 10.0 { format!("{v:.3}") } else { format!("{v:.1}") })
            .text(label);
        if ui.add(slider).changed() {
            match on {
                Some(m) => turn(setter, &p.macros[m].pos, k.to_unit(v) as f32),
                None => out = Some(v),
            }
        }
        let name = on.map_or("-".into(), |m| format!("M{}", m + 1));
        ui.menu_button(RichText::new(name).color(if on.is_some() { ACCENT } else { Color32::GRAY }), |ui| {
            if on.is_some() && ui.button("no macro").clicked() {
                d.macros.iter_mut().filter(|m| m.as_ref() == Some(t)).for_each(|m| *m = None);
                out = Some(v); // keep the sound where the macro left it
                ui.close_menu();
            }
            for m in 0..MACROS {
                let free = d.macros[m].is_none();
                if free && ui.button(format!("Macro {}", m + 1)).clicked() {
                    d.macros.iter_mut().filter(|m| m.as_ref() == Some(t)).for_each(|m| *m = None);
                    d.macros[m] = Some(t.clone());
                    turn(setter, &p.macros[m].pos, k.to_unit(v) as f32);
                    out = Some(v);
                    ui.close_menu();
                }
            }
        });
    });
    out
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
                if let Some(v) = row(ui, d, &t, &cable_range(), c.amount, &format!("{}  >  {}", c.from, c.to), p, setter) {
                    d.patch.cables[i].amount = v;
                }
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
            egui::ComboBox::from_id_salt(salt).selected_text(if choice.is_empty() { salt } else { choice.as_str() }).show_ui(ui, |ui| {
                for o in list {
                    ui.selectable_value(choice, o.clone(), o);
                }
            });
        }
        let new = !d.patch.cables.iter().any(|c| c.from == view.from && c.to == view.to);
        let ready = new && !view.from.is_empty() && !view.to.is_empty();
        if ui.add_enabled(ready, egui::Button::new("+ cable")).clicked() {
            d.patch.cables.push(Cable { from: view.from.clone(), to: view.to.clone(), amount: 0.2 });
        }
    });
}
