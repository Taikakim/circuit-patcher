//! The drawn patch: panels with knobs and jacks, and cables between them.
//! Drag a title to move a block. Drag from jack to jack to connect; pull a cable out of an input to move or drop it. Every cable
//! carries a small amount knob. Right-click a knob, cable knob, title or the background for its menu.
use super::*;
use crate::editor;
use crate::doc::{columns, panel_size, shown, shown_end, CELL, HEAD, JACK};
use circuit_engine::{block::{Part, Port}, BlockSpec, Instance};
use egui::{pos2, vec2, Align2, FontId, Pos2, Rect, Response, Sense, Stroke};

#[derive(Default)]
pub struct State {
    wire: Option<Wire>,
    menu_at: [f32; 2],
    /// The block whose inside was asked for.
    pub open: Option<String>,
    /// A circuit is to be imported.
    pub import: bool,
    /// The block to be saved as a module preset, and the name typed so far.
    pub save: Option<(String, String)>,
    /// What a swap could not carry over. Stands above the patch until the next change.
    pub notes: Vec<String>,
    /// Where things were drawn last frame.
    pub jacks: Vec<Jack>,
    pub beads: Vec<(Target, Pos2)>,
}

#[derive(Clone)]
pub struct Jack {
    pub end: String,
    pub at: Pos2,
    pub output: bool,
    signal: String,
}

/// A cable being dragged: one end stays on a jack. `moved` = the input it was pulled out of.
struct Wire {
    fixed: String,
    from_output: bool,
    moved: Option<String>,
}

const PANEL: Color32 = Color32::from_rgb(44, 46, 52);
const LINE: Color32 = Color32::from_rgb(82, 86, 96);
const TEXT: Color32 = Color32::from_rgb(205, 208, 214);
const DIM: Color32 = Color32::from_rgb(140, 145, 155);

fn color(signal: &str) -> Color32 {
    match signal {
        "cv" => Color32::from_rgb(90, 165, 235),
        "gate" => Color32::from_rgb(120, 205, 120),
        "node" => Color32::from_rgb(190, 130, 230),
        _ => Color32::from_rgb(235, 130, 85),
    }
}

pub fn show(ui: &mut Ui, d: &mut Doc, st: &mut State, p: &PatcherParams, setter: &ParamSetter) {
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let mut need = ui.available_size() - vec2(2.0, 2.0);
        for b in &d.patch.blocks {
            let (Some(at), Some(s)) = (d.layout.get(&b.id), blocks::spec(&b.kind)) else { continue };
            let [w, h] = panel_size(&s);
            need = need.max(vec2(at[0] + w + 40.0, at[1] + h + 40.0));
        }
        let (area, background) = ui.allocate_exact_size(need, Sense::click());
        let origin = area.min.to_vec2();
        if let (true, Some(at)) = (background.secondary_clicked(), background.interact_pointer_pos()) {
            st.menu_at = (at - origin).into();
        }
        value::context_menu(&background, |ui| {
            ui.label(RichText::new("Add a block").weak());
            st.import |= add_menu(ui, d, Some(st.menu_at));
        });
        st.jacks.clear();
        let mut panels = Vec::new();
        for b in d.patch.blocks.clone() {
            panels.extend(panel(ui, d, &b, origin, st, p, setter)); // may remove the block
        }
        cables(ui, d, st, &panels, p, setter);
        drag_wire(ui, d, st);
    });
}

fn about_output(port: &Port) -> String {
    let gives = match port.signal.as_str() {
        "audio" => "Sound",
        "gate" => "Gate: on while a key is held",
        "node" => "A point inside the circuit",
        _ if port.id == "pitch" => "Pitch: one volt per octave",
        _ => "Control voltage",
    };
    format!("{gives}. Drag from here to an input to plug in a cable. One output can feed several inputs.")
}

/// The input jack a volume or amount pot sits right behind.
fn jack_behind<'a>(spec: &'a BlockSpec, part: &Part) -> Option<&'a str> {
    let first = part.nodes.first().filter(|_| part.kind == "pot")?;
    spec.inputs.iter().map(|i| i.id.as_str()).find(|i| i == first)
}

/// What an input takes, and which knob sets how much of it.
pub(crate) fn about_input(spec: &BlockSpec, port: &Port) -> String {
    let takes = match port.signal.as_str() {
        "audio" => "Sound",
        "gate" => "Gate: on while a key is held",
        _ if ["voct", "pitch"].contains(&port.id.as_str()) => "Pitch: one volt per octave",
        _ => "Control voltage",
    };
    let knob = spec.parts.iter().find(|p| jack_behind(spec, p) == Some(&port.id)).and_then(|p| p.knob.as_ref());
    let by = knob.map_or(String::new(), |k| format!(" Its amount: the knob \"{k}\"."));
    format!("{takes}.{by} Drag a cable here from an output, or drag a plugged one away. The small knob on a cable sets how much of it arrives.")
}

fn panel(ui: &mut Ui, d: &mut Doc, b: &Instance, origin: egui::Vec2, st: &mut State, p: &PatcherParams, setter: &ParamSetter) -> Option<Rect> {
    let (spec, at) = (blocks::spec(&b.kind)?, *d.layout.get(&b.id)?);
    let rect = Rect::from_min_size(Pos2::from(at) + origin, panel_size(&spec).into());
    let id = ui.scope_id().with(("block", &b.id));
    ui.interact(rect, id.with("body"), Sense::hover());
    let head = ui.interact(Rect::from_min_size(rect.min, vec2(rect.width(), HEAD)), id, Sense::click_and_drag()).tip(&format!("{}   {}", shown(&b.id), if b.id == b.kind || shown(&b.id).starts_with(crate::doc::title(&b.kind)) { "" } else { crate::doc::title(&b.kind) }), &spec.what);
    if head.dragged() {
        let to = Pos2::from(at) + head.drag_delta();
        d.layout.insert(b.id.clone(), [to.x.max(0.0), to.y.max(0.0)]);
    }
    value::context_menu(&head, |ui| {
        if b.kind == "out" {
            ui.label("The output cannot be removed");
        } else if ui.button(format!("Remove {}", shown(&b.id))).clicked() {
            d.patch.blocks.retain(|o| o.id != b.id);
            ui.close();
        }
        if !spec.knobs.is_empty() && ui.button("Automate all knobs").tip("Automate all knobs", "Each knob gets the next free \"Macro\" of the host.").clicked() {
            automate(d, spec.knobs.iter().map(|k| Target::Knob { block: b.id.clone(), knob: k.id.clone() }).collect(), p, setter);
            ui.close();
        }
        if b.kind == "host" && ui.button("Make it a control board").tip("Make it a control board", "Same notes and cables, plus a step sequencer and an accent threshold.").clicked() {
            d.patch.blocks.iter_mut().filter(|o| o.id == b.id).for_each(|o| o.kind = "control".into());
            ui.close();
        }
    });
    let paint = ui.painter().clone();
    paint.rect(rect, 5.0, PANEL, Stroke::new(1.0_f32, if head.hovered() { ACCENT } else { LINE }), egui::StrokeKind::Inside);
    let opens = b.kind == "control" || schematic::opens(&b.kind);
    let buttons = if opens { 64.0 } else { 22.0 };
    let mut name = egui::text::LayoutJob::simple_singleline(shown(&b.id), FontId::proportional(13.0), ACCENT);
    name.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - buttons - 10.0);
    let name = paint.layout_job(name);
    let left = rect.width() - buttons - 20.0 - name.size().x;
    paint.galley(rect.min + vec2(8.0, 12.0 - 0.5 * name.size().y), name, ACCENT);
    if !shown(&b.id).starts_with(crate::doc::title(&b.kind)) && left > 20.0 {
        let mut kind = egui::text::LayoutJob::simple_singleline(crate::doc::title(&b.kind).into(), FontId::proportional(10.0), DIM);
        kind.wrap = egui::text::TextWrapping::truncate_at_width(left);
        let kind = paint.layout_job(kind);
        paint.galley(rect.right_top() + vec2(-buttons - 4.0 - kind.size().x, 12.0 - 0.5 * kind.size().y), kind, DIM);
    }
    if b.kind != "out" {
        let at = Rect::from_min_size(rect.right_top() + vec2(-22.0, 4.0), vec2(18.0, 16.0));
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(at).id_salt(id.with("presets")));
        inner.spacing_mut().button_padding = vec2(4.0, 0.0);
        value::menu(&mut inner, RichText::new("v").size(10.0), |ui| module_menu(ui, d, &b.id, &mut st.save, &mut st.notes, p, setter));
    }
    if opens {
        let at = Rect::from_min_size(rect.right_top() + vec2(-64.0, 4.0), vec2(40.0, 16.0));
        if ui.put(at, egui::Button::new(RichText::new("open").size(10.0)).small()).tip(&format!("{}: open", shown(&b.id)), if b.kind == "control" { "Patterns, and what the keys do." } else { "Look inside: every part of the circuit, live voltages, and other values to try." }).clicked() {
            st.open = Some(b.id.clone());
        }
    }
    let cols = columns(spec.knobs.len());
    let inset = (rect.width() - cols as f32 * CELL[0]) / 2.0;
    for (n, k) in spec.knobs.iter().enumerate() {
        let c = rect.min + vec2(inset + (n % cols) as f32 * CELL[0] + CELL[0] / 2.0, HEAD + (n / cols) as f32 * CELL[1] + 18.0);
        let t = Target::Knob { block: b.id.clone(), knob: k.id.clone() };
        dial(ui, d, &t, c, 14.0, Some(&k.id), p, setter);
    }
    let top = rect.top() + HEAD + spec.knobs.len().div_ceil(cols) as f32 * CELL[1] + JACK / 2.0;
    for (output, ports) in [(false, &spec.inputs), (true, &spec.outputs)] {
        for (n, port) in ports.iter().enumerate() {
            let y = top + n as f32 * JACK;
            let (at, align, text) = if output { (pos2(rect.right() - 10.0, y), Align2::RIGHT_CENTER, -9.0) } else { (pos2(rect.left() + 10.0, y), Align2::LEFT_CENTER, 9.0) };
            let j = Jack { end: format!("{}.{}", b.id, port.id), at, output, signal: port.signal.clone() };
            let r = ui.interact(Rect::from_center_size(at, vec2(18.0, JACK)), id.with((output, &port.id)), Sense::drag());
            let r = r.tip(&format!("{}: {}   {}", b.id, port.id, if output { "output" } else { "input" }), &if output { about_output(port) } else { about_input(&spec, port) });
            if r.drag_started() {
                // a plugged input gives up its cable, anything else starts a new one
                let plugged = if output { None } else { d.patch.cables.iter().rfind(|c| c.to == j.end) };
                st.wire = Some(match plugged {
                    Some(c) => Wire { fixed: c.from.clone(), from_output: true, moved: Some(c.to.clone()) },
                    None => Wire { fixed: j.end.clone(), from_output: output, moved: None },
                });
            }
            paint.circle(at, 5.5, Color32::from_gray(18), Stroke::new(if r.hovered() { 3.0_f32 } else { 2.0 }, color(&port.signal)));
            paint.text(at + vec2(text, 0.0), align, &port.id, FontId::proportional(11.0), TEXT);
            st.jacks.push(j);
        }
    }
    Some(rect)
}

/// A rotary control for any target, or the small one on a cable (no label). Drag up and down, Shift = fine, double-click = default,
/// Ctrl-click = type the value.
#[allow(clippy::too_many_arguments)]
pub fn dial(ui: &mut Ui, d: &mut Doc, t: &Target, c: Pos2, radius: f32, label: Option<&str>, p: &PatcherParams, setter: &ParamSetter) -> Option<Response> {
    let (k, stored) = d.lookup(t)?;
    let mut on = d.macros.iter().position(|m| m.as_ref() == Some(t));
    // The knob is where the hand left it; what the host's modulators add is drawn, but never taken for the knob's own position.
    let first = on.map_or(k.to_unit(stored), |m| p.macros[m].pos.unmodulated_normalized_value() as f64);
    // Another copy than the first: its knobs say how far it is from there, and never touch the host's parameter.
    let copy = if matches!(t, Target::Spread | Target::Fan) { 0 } else { editor::copy_shown(ui, d) };
    let place = |c: usize, u: f64| (u + d.shift(c, t)).clamp(0.0, 1.0);
    let own = place(copy, first);
    let others: Vec<f64> = (0..d.copies()).filter(|c| *c != copy).map(|c| place(c, first)).filter(|u| (u - own).abs() > 1e-4).collect();
    let shift = d.shift(copy, t);
    let r = ui.interact(Rect::from_center_size(c, vec2(2.0 * radius + 4.0, 2.0 * radius + 4.0)), ui.scope_id().with(("dial", format!("{t:?}"))), Sense::click_and_drag());
    // While it is held it follows the hand alone, even if the host goes on setting it.
    let held = ui.data(|d| d.get_temp::<f64>(r.id)).filter(|_| r.dragged_by(egui::PointerButton::Primary));
    let u = held.unwrap_or(own);
    let v = if on.is_none() && shift == 0.0 && held.is_none() { stored } else { k.from_unit(u) };
    let mut new = None;
    if k.switch {
        new = r.clicked().then_some(1.0 - u.round());
    } else if let Some(v) = value::typed(ui, &r, &number(v)) {
        new = Some(k.to_unit(v));
    } else if r.double_clicked() {
        new = Some(if copy > 0 { first } else { k.to_unit(k.default) });
    } else if r.dragged_by(egui::PointerButton::Primary) {
        let started = r.drag_started_by(egui::PointerButton::Primary);
        if started && copy == 0 && on.is_none() {
            on = editor::touch(d, t, p, setter);
        }
        if started && copy == 0 && on.is_some() {
            editor::turned(ui, t);
        }
        let by = if started { r.total_drag_delta().unwrap_or_default().y } else { r.drag_delta().y } as f64;
        let fine = ui.input(|i| i.modifiers.shift);
        let to = (u - by * if fine { 0.0005 } else { 0.005 }).clamp(0.0, 1.0);
        ui.data_mut(|d| d.insert_temp(r.id, to));
        // to the host the whole drag is one gesture, so it can stop its automation meanwhile
        let hand = on.filter(|_| copy == 0).map(|m| &p.macros[m].pos);
        if let Some(pos) = hand.filter(|_| started) {
            setter.begin_set_parameter(pos);
        }
        if to != u {
            match hand {
                Some(pos) => setter.set_parameter(pos, to as f32),
                None if copy > 0 => d.set_shift(copy, t, to - first),
                None => d.set(t, k.from_unit(to)),
            }
        }
    }
    if r.drag_stopped_by(egui::PointerButton::Primary) && !k.switch && ui.data_mut(|d| d.remove_temp::<f64>(r.id)).is_some() {
        if let Some(m) = on.filter(|_| copy == 0) {
            setter.end_set_parameter(&p.macros[m].pos);
        }
    }
    if let Some(u) = new {
        if copy == 0 && on.is_none() {
            on = editor::touch(d, t, p, setter);
        }
        if copy == 0 && on.is_some() {
            editor::turned(ui, t);
        }
        match on {
            _ if copy > 0 => d.set_shift(copy, t, u - first),
            Some(m) => turn(setter, &p.macros[m].pos, u as f32),
            None => d.set(t, k.from_unit(u)),
        }
    }
    value::context_menu(&r, |ui| {
        if let Target::Cable { from, to } = t {
            ui.label(format!("{} > {}", shown_end(from), shown_end(to)));
            if ui.button("Remove cable").clicked() {
                d.patch.cables.retain(|c| (&c.from, &c.to) != (from, to));
                ui.close();
            }
            ui.separator();
        }
        macro_menu(ui, d, t, &k, v, p, setter);
    });
    let paint = ui.painter();
    let ink = if on.is_some() { ACCENT } else { TEXT };
    let lit = r.hovered() || r.dragged();
    paint.circle(c, radius, Color32::from_gray(if lit { 40 } else { 28 }), Stroke::new(1.5_f32, if lit { ink } else { LINE }));
    let point = |u: f64, r: f32| {
        let a = (-0.75 + 1.5 * u as f32) * std::f32::consts::PI; // 0 = straight up
        c + r * vec2(a.sin(), -a.cos())
    };
    let swing = on.and_then(|m| swing(ui, m, p)).map(|(lo, hi, now)| { let at = |u: f64| (u + shift).clamp(0.0, 1.0); (at(lo), at(hi), now.into_iter().map(at).collect::<Vec<_>>()) });
    if let Some((lo, hi, now)) = swing.clone() {
        let mut sector = egui::Mesh::default();
        sector.colored_vertex(c, SWING.gamma_multiply(0.35));
        for i in 0..=24 {
            sector.colored_vertex(point(lo + (hi - lo) * i as f64 / 24.0, radius - 1.0), SWING.gamma_multiply(0.35));
            if i > 0 {
                sector.add_triangle(0, i, i + 1);
            }
        }
        paint.add(sector);
        now.iter().for_each(|now| { paint.line_segment([c, point(*now, radius)], Stroke::new(1.0_f32, SWING)); });
    }
    if k.switch {
        paint.circle(c, radius * 0.5, if u >= 0.5 { ACCENT } else { Color32::from_gray(18) }, Stroke::new(1.0_f32, LINE));
    } else {
        let zero = if k.min < 0.0 { k.to_unit(0.0) } else { 0.0 };
        let arc = (0..=20).map(|i| point(zero + (u - zero) * i as f64 / 20.0, radius)).collect();
        paint.add(egui::Shape::line(arc, Stroke::new(if radius > 10.0 { 3.0_f32 } else { 2.0 }, ink)));
        paint.line_segment([point(u, radius * 0.25), point(u, radius * 0.8)], Stroke::new(2.0_f32, ink));
        others.iter().for_each(|u| { paint.line_segment([point(*u, radius * 0.3), point(*u, radius + 2.0)], Stroke::new(1.0_f32, editor::OTHERS)); });
    }
    let value = if k.switch { if u >= 0.5 { "on".into() } else { "off".into() } } else { number(v) };
    let told = swing.map_or(value.clone(), |s| format!("{value}, modulated to {}", s.2.iter().map(|u| number(k.from_unit(*u))).collect::<Vec<_>>().join(", ")));
    help::knob(&r, d, t, &k, &told, on);
    if let Some(label) = label {
        paint.text(c + vec2(0.0, radius + 9.0), Align2::CENTER_CENTER, if lit { &value } else { label }, FontId::proportional(10.0), if lit { ink } else { DIM });
        if let Some(m) = on.filter(|_| lit) {
            paint.text(c + vec2(radius - 1.0, -radius), Align2::LEFT_CENTER, format!("M{}", m + 1), FontId::proportional(9.0), ACCENT);
        }
    } else if lit {
        let Target::Cable { from, to } = t else { return Some(r) };
        let note = on.map_or(String::new(), |m| format!("  M{}", m + 1));
        let g = paint.layout_no_wrap(format!("{} > {}  {value}{note}", shown_end(from), shown_end(to)), FontId::proportional(11.0), TEXT);
        let at = c + vec2(12.0, -20.0);
        paint.rect_filled(Rect::from_min_size(at, g.size()).expand(3.0), 3.0, Color32::from_black_alpha(220));
        paint.galley(at, g, TEXT);
    }
    Some(r)
}

/// A hanging cable from an output to an input. One that runs backwards (feedback) hangs lower, clear of the panel.
fn curve(a: Pos2, b: Pos2) -> [Pos2; 4] {
    let (reach, sag) = (30.0 + 0.25 * (b.x - a.x).abs(), 20.0 + 0.12 * a.distance(b) + if b.x < a.x && (b.y - a.y).abs() < 60.0 { 75.0 } else { 0.0 });
    [a, a + vec2(reach, sag), b + vec2(-reach, sag), b]
}

fn along(c: &[Pos2; 4], t: f32) -> Pos2 {
    let s = 1.0 - t;
    let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    (0..4).fold(Pos2::ZERO, |p, i| p + w[i] * c[i].to_vec2())
}

fn stroke(ui: &Ui, c: [Pos2; 4], width: f32, ink: Color32) {
    for (w, ink) in [(width + 2.0, Color32::from_black_alpha(140)), (width, ink)] {
        ui.painter().add(egui::epaint::CubicBezierShape::from_points_stroke(c, false, Color32::TRANSPARENT, Stroke::new(w, ink)));
    }
}

fn cables(ui: &mut Ui, d: &mut Doc, st: &mut State, panels: &[Rect], p: &PatcherParams, setter: &ParamSetter) {
    st.beads.clear();
    let mut drawn = Vec::new();
    for c in &d.patch.cables {
        let find = |end: &str, output| st.jacks.iter().find(|j| j.end == end && j.output == output);
        let (Some(a), Some(b)) = (find(&c.from, true), find(&c.to, false)) else { continue };
        if st.wire.as_ref().is_some_and(|w| w.fixed == c.from && w.moved.as_ref() == Some(&c.to)) {
            continue;
        }
        let shape = curve(a.at, b.at);
        stroke(ui, shape, 3.0, color(&a.signal).gamma_multiply(0.85));
        // the amount knob sits where it covers neither a panel nor another one, if there is such a place; never on a jack
        let others = |q: &Pos2| st.beads.iter().map(|b| b.1).chain(st.jacks.iter().map(|j| j.at)).map(|o| o.distance(*q)).fold(f32::MAX, f32::min);
        let free = |q: &Pos2| panels.iter().all(|r| !r.expand(9.0).contains(*q)) && others(q) > 18.0;
        let spots = (0..18).map(|n| 0.5 + 0.025 * n as f32 * if n % 2 == 0 { 1.0 } else { -1.0 }).map(|t| along(&shape, t));
        let at = spots.clone().find(free).unwrap_or_else(|| spots.max_by(|a, b| others(a).total_cmp(&others(b))).unwrap());
        let t = Target::Cable { from: c.from.clone(), to: c.to.clone() };
        st.beads.push((t.clone(), at));
        drawn.push((t, at));
    }
    for (t, at) in drawn {
        dial(ui, d, &t, at, 7.0, None, p, setter);
    }
}

fn drag_wire(ui: &mut Ui, d: &mut Doc, st: &mut State) {
    let Some(w) = &st.wire else { return };
    let (Some(mouse), Some(fixed)) = (ui.input(|i| i.pointer.latest_pos()), st.jacks.iter().find(|j| j.end == w.fixed && j.output == w.from_output)) else {
        st.wire = None;
        return;
    };
    let near = |j: &&Jack| j.output != w.from_output && j.at.distance(mouse) < 16.0;
    let target = st.jacks.iter().filter(near).min_by(|a, b| a.at.distance(mouse).total_cmp(&b.at.distance(mouse)));
    if ui.input(|i| i.pointer.primary_down()) {
        let end = target.map_or(mouse, |t| t.at);
        let (a, b) = if w.from_output { (fixed.at, end) } else { (end, fixed.at) };
        stroke(ui, curve(a, b), 3.0, color(&fixed.signal));
        if let Some(t) = target {
            ui.painter().circle_stroke(t.at, 9.0, Stroke::new(2.0_f32, ACCENT));
        }
        return;
    }
    // looked up now: the host may have loaded another patch during the drag
    let moved = w.moved.as_ref().map(|to| d.patch.cables.iter().position(|c| c.from == w.fixed && &c.to == to));
    match (target, moved) {
        (_, Some(None)) => {}
        (Some(t), Some(Some(c))) if d.patch.cables[c].to != t.end => d.replug(c, &t.end),
        (Some(_), Some(_)) => {} // back where it was
        (Some(t), None) if w.from_output => d.connect(&w.fixed, &t.end),
        (Some(t), None) => d.connect(&t.end, &w.fixed),
        (None, Some(Some(c))) => {
            d.patch.cables.remove(c);
        }
        (None, None) => {}
    }
    st.wire = None;
}
