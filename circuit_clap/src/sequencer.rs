//! A control board opened up: what the keys do, and the patterns as a grid. Click or paint notes; the rows below switch accent,
//! slide and tie, and the lane sets a free value per step.
use super::*;
use circuit_engine::blocks::control::{Keys, Setup, Step, MAX_PATTERNS, MAX_STEPS};
use egui::{pos2, vec2, Align2, FontId, Pos2, Rect, Sense, Stroke};

pub struct State {
    pub block: String,
    pub pattern: usize,
    follow: bool,
    paint: Option<Paint>,
    copied: Option<Vec<Step>>,
    /// Where the grid was drawn last: top left corner, and the size of a cell.
    pub grid: (Pos2, egui::Vec2),
}

/// What dragging does, decided by the first cell.
#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Notes,
    Erase,
    Flag(usize, bool),
    Lane,
}

impl State {
    pub fn new(block: String) -> State {
        State { block, pattern: 0, follow: true, paint: None, copied: None, grid: (Pos2::ZERO, vec2(1.0, 1.0)) }
    }
}

pub const TOP: i8 = 24;
const LOW: i8 = -12;
const ROWS: usize = (TOP - LOW + 1) as usize;
pub const ROW: f32 = 10.0;
pub const FLAG: f32 = 20.0;
const LANE: f32 = 50.0;
const MARGIN: f32 = 58.0;
const FLAGS: [(&str, Color32); 3] = [("accent", ACCENT), ("slide", Color32::from_rgb(90, 165, 235)), ("tie", Color32::from_rgb(120, 205, 120))];
const LENGTHS: [(f64, &str); 6] = [(0.125, "1/32"), (1.0 / 6.0, "1/16 triplet"), (0.25, "1/16"), (1.0 / 3.0, "1/8 triplet"), (0.5, "1/8"), (1.0, "1/4")];

/// C3 = 60, as Bitwig counts.
pub fn note_name(n: i32) -> String {
    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", names[n.rem_euclid(12) as usize], n.div_euclid(12) - 2)
}

fn flag(s: &mut Step, n: usize) -> &mut bool {
    match n {
        0 => &mut s.accent,
        1 => &mut s.slide,
        _ => &mut s.tie,
    }
}

/// Returns false when the patch view should come back.
pub fn show(ui: &mut Ui, d: &mut Doc, st: &mut State, save: &mut Option<(String, String)>, p: &PatcherParams, shared: &Shared, setter: &ParamSetter) -> bool {
    let Some(at) = d.patch.blocks.iter().position(|b| b.id == st.block && b.kind == "control") else { return false };
    let mut s = d.patch.blocks[at].setup.clone().unwrap_or_default();
    let before = s.clone();
    shared.probe.block.store(at + 1, Relaxed);
    // [pattern, step, running]
    let playing = shared.probe.read().filter(|r| r.nodes[2][3] > 0.5 && s.keys != Keys::Live).map(|r| (r.nodes[0][3] as usize, r.nodes[1][3] as usize));
    if let (true, Some((pattern, _))) = (st.follow, playing) {
        if pattern < s.patterns.len() {
            st.pattern = pattern;
        }
    }
    let mut stay = true;
    let mut loaded = None;
    ui.horizontal(|ui| {
        stay = !ui.button("< Patch").clicked();
        ui.label(RichText::new(&st.block).strong().color(ACCENT));
        value::menu(ui, "Module presets  v", |ui| {
            let mut new = d.clone();
            module_menu(ui, &mut new, &st.block, save, &mut Vec::new(), p, setter);
            if new != *d {
                loaded = Some(new);
            }
        });
        let text = |k| match k {
            Keys::Live => "Keys play live",
            Keys::Patterns => "Each key plays a pattern",
            Keys::Transpose => "Keys transpose the pattern",
        };
        egui::ComboBox::from_id_salt("keys").width(180.0).selected_text(text(s.keys)).show_ui(ui, |ui| {
            for k in [Keys::Live, Keys::Patterns, Keys::Transpose] {
                ui.selectable_value(&mut s.keys, k, text(k));
            }
        });
        if s.keys != Keys::Live {
            ui.selectable_value(&mut s.restart, true, "Restart").tip("Restart", "A new key starts at step 1, at once.");
            ui.selectable_value(&mut s.restart, false, "Carry on").tip("Carry on", "A new key takes over from the next step, at the place the pattern had reached.");
        }
        let name = LENGTHS.iter().find(|l| (l.0 - s.step).abs() < 1e-6).map_or("other", |l| l.1);
        egui::ComboBox::from_id_salt("step").width(90.0).selected_text(name).show_ui(ui, |ui| {
            for (v, n) in LENGTHS {
                ui.selectable_value(&mut s.step, v, n);
            }
        });
    });
    if let Some(new) = loaded {
        *d = new;
        return stay;
    }
    st.pattern = st.pattern.min(s.patterns.len() - 1);
    ui.horizontal_wrapped(|ui| {
        ui.label("Pattern");
        for n in 0..s.patterns.len() {
            let name = if s.keys == Keys::Patterns { format!("{}: {}", n + 1, note_name(s.first as i32 + n as i32)) } else { format!("{}", n + 1) };
            let lit = playing.is_some_and(|p| p.0 == n);
            if ui.selectable_label(st.pattern == n, RichText::new(name).color(if lit { ACCENT } else { TEXT })).clicked() {
                st.pattern = n;
                st.follow = false;
            }
        }
        if ui.add_enabled(s.patterns.len() < MAX_PATTERNS, egui::Button::new("+ pattern")).tip("+ pattern", "Adds a copy of this pattern at the end.").clicked() {
            s.patterns.push(s.patterns[st.pattern].clone());
            st.pattern = s.patterns.len() - 1;
            st.follow = false;
        }
        if ui.add_enabled(s.patterns.len() > 1, egui::Button::new("Remove")).tip("Remove", "Removes this pattern. The ones after it move one key down.").clicked() {
            s.patterns.remove(st.pattern);
            st.pattern = st.pattern.min(s.patterns.len() - 1);
        }
        if ui.button("Copy").tip("Copy", "Remembers this pattern, for Paste.").clicked() {
            st.copied = Some(s.patterns[st.pattern].clone());
        }
        if ui.add_enabled(st.copied.is_some(), egui::Button::new("Paste")).tip("Paste", "Replaces this pattern with the copied one.").clicked() {
            s.patterns[st.pattern] = st.copied.clone().unwrap();
        }
        if ui.button("Clear").tip("Clear", "Empties all steps of this pattern.").clicked() {
            s.patterns[st.pattern].fill(Step::default());
        }
        let mut n = s.patterns[st.pattern].len();
        if ui.add(egui::DragValue::new(&mut n).range(1..=MAX_STEPS).suffix(" steps")).changed() {
            s.patterns[st.pattern].resize(n, Step::default());
        }
        if s.keys == Keys::Patterns {
            let mut first = s.first as i32;
            if ui.add(egui::DragValue::new(&mut first).range(0..=127).prefix("from key ").custom_formatter(|v, _| note_name(v as i32))).changed() {
                s.first = first as u8;
            }
        }
        ui.checkbox(&mut st.follow, "Follow").tip("Follow", "Always shows the pattern that is playing.");
    });
    if s.keys == Keys::Live {
        ui.label(RichText::new("The keys play the notes themselves now. Choose another mode above to hear the patterns.").weak());
    }
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        grid(ui, d, st, &mut s, playing, p);
        ui.add_space(6.0);
        let spec = blocks::spec("control").unwrap();
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
        for (n, k) in spec.knobs.iter().enumerate() {
            let t = Target::Knob { block: st.block.clone(), knob: k.id.clone() };
            canvas::dial(ui, d, &t, area.min + vec2(MARGIN + 25.0 + n as f32 * 66.0, 18.0), 14.0, Some(&k.id), p, setter);
        }
    });
    if s != before {
        d.patch.blocks[at].setup = Some(s);
    }
    ui.ctx().request_repaint(); // the playing step moves
    stay
}

const TEXT: Color32 = Color32::from_rgb(205, 208, 214);
const DIM: Color32 = Color32::from_rgb(140, 145, 155);

fn grid(ui: &mut Ui, d: &Doc, st: &mut State, s: &mut Setup, playing: Option<(usize, usize)>, p: &PatcherParams) {
    let n = s.patterns[st.pattern].len();
    let high = ROWS as f32 * ROW;
    let bottom = high + 3.0 * FLAG;
    let (area, r) = ui.allocate_exact_size(vec2(ui.available_width(), bottom + LANE), Sense::click_and_drag());
    let w = ((area.width() - MARGIN - 6.0) / n as f32).min(56.0);
    let o = area.min + vec2(MARGIN, 0.0);
    st.grid = (o, vec2(w, ROW));

    // painting
    let held = ui.input(|i| i.pointer.primary_down());
    if let (true, Some(m)) = (held && r.is_pointer_button_down_on(), r.interact_pointer_pos()) {
        let (x, y) = ((m.x - o.x) / w, m.y - o.y);
        if x >= 0.0 && (x as usize) < n {
            let step = &mut s.patterns[st.pattern][x as usize];
            let note = TOP - (y.clamp(0.0, high - 1.0) / ROW) as i8;
            let paint = *st.paint.get_or_insert_with(|| {
                if y < high {
                    if step.on && step.note == note { Paint::Erase } else { Paint::Notes }
                } else if y < bottom {
                    let f = ((y - high) / FLAG) as usize;
                    Paint::Flag(f, !*flag(step, f))
                } else {
                    Paint::Lane
                }
            });
            match paint {
                Paint::Notes => (step.on, step.note, step.tie) = (true, note, false),
                Paint::Erase => step.on = false,
                Paint::Flag(f, v) => {
                    *flag(step, f) = v;
                    if f == 2 && v {
                        step.on = false;
                    }
                }
                Paint::Lane => step.lane = (1.0 - (y - bottom - 4.0) / (LANE - 8.0)).clamp(0.0, 1.0),
            }
        }
    }
    if !held {
        st.paint = None;
    }

    // drawing
    let paint = ui.painter_at(area);
    let steps = &s.patterns[st.pattern];
    let root = {
        let t = Target::Knob { block: st.block.clone(), knob: "root".into() };
        let on = d.macros.iter().position(|m| m.as_ref() == Some(&t));
        d.lookup(&t).map_or(36.0, |(k, v)| on.map_or(v, |m| k.from_unit(p.macros[m].pos.value() as f64))).round() as i32
    };
    let faint = if s.keys == Keys::Live { 0.45 } else { 1.0 };
    let ink = |c: Color32| c.gamma_multiply(faint);
    for row in 0..ROWS {
        let note = TOP as i32 - row as i32;
        let black = [1, 3, 6, 8, 10].contains(&((note + if s.keys == Keys::Transpose { 0 } else { root }).rem_euclid(12)));
        let line = Rect::from_min_size(o + vec2(0.0, row as f32 * ROW), vec2(w * n as f32, ROW));
        paint.rect_filled(line, 0.0, Color32::from_gray(if note == 0 { 58 } else if black { 32 } else { 42 }));
        if note % 12 == 0 {
            let name = if s.keys == Keys::Transpose { format!("key{note:+}") } else { note_name(root + note) };
            paint.text(line.left_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, name, FontId::proportional(10.0), DIM);
        }
    }
    for (f, (name, _)) in FLAGS.iter().enumerate() {
        paint.text(o + vec2(-6.0, high + (f as f32 + 0.5) * FLAG), Align2::RIGHT_CENTER, *name, FontId::proportional(11.0), TEXT);
    }
    paint.text(o + vec2(-6.0, bottom + LANE / 2.0), Align2::RIGHT_CENTER, "lane", FontId::proportional(11.0), TEXT);
    let mut sounding: Option<i8> = None; // the note a tie carries on
    for (i, step) in steps.iter().enumerate() {
        let x = o.x + i as f32 * w;
        if playing == Some((st.pattern, i)) {
            paint.rect_filled(Rect::from_min_size(pos2(x, o.y), vec2(w, bottom + LANE)), 0.0, Color32::WHITE.gamma_multiply(0.07));
        }
        let strong = if i % 4 == 0 { 95 } else { 24 };
        paint.line_segment([pos2(x, o.y), pos2(x, o.y + bottom + LANE)], Stroke::new(1.0_f32, Color32::from_gray(strong)));
        sounding = if step.tie { sounding } else { step.on.then_some(step.note) };
        if let Some(note) = sounding {
            let next = &steps[(i + 1) % n];
            let wide = if step.slide || next.tie { w } else { w * 0.6 };
            let y = o.y + (TOP - note.clamp(LOW, TOP)) as f32 * ROW;
            let c = if step.accent && !step.tie { ACCENT } else { Color32::from_rgb(150, 170, 200) };
            paint.rect_filled(Rect::from_min_size(pos2(x + 1.0, y + 1.0), vec2(wide - 1.0, ROW - 2.0)), 2.0, ink(c));
            if !(LOW..=TOP).contains(&note) {
                paint.text(pos2(x + 3.0, y + ROW / 2.0), Align2::LEFT_CENTER, format!("{note:+}"), FontId::proportional(9.0), Color32::BLACK);
            }
            if step.slide && next.on && !next.tie {
                let to = o.y + (TOP - next.note.clamp(LOW, TOP)) as f32 * ROW + ROW / 2.0;
                paint.line_segment([pos2(x + w - 4.0, y + ROW / 2.0), pos2(x + w + 4.0, to)], Stroke::new(2.0_f32, ink(FLAGS[1].1)));
            }
        }
        for (f, (_, c)) in FLAGS.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(x, o.y + high + f as f32 * FLAG), vec2(w, FLAG)).shrink(2.5);
            let lit = *flag(&mut step.clone(), f);
            paint.rect(cell, 3.0, if lit { ink(*c) } else { Color32::from_gray(30) }, Stroke::new(1.0_f32, Color32::from_gray(60)), egui::StrokeKind::Inside);
        }
        let h = (LANE - 8.0) * step.lane;
        let foot = o.y + bottom + LANE - 4.0;
        paint.rect_filled(Rect::from_min_max(pos2(x + 3.0, foot - h.max(1.0)), pos2(x + w - 3.0, foot)), 1.0, ink(Color32::from_rgb(170, 130, 215)));
    }
    if let Some(m) = r.hover_pos().filter(|m| m.y - o.y < high && m.x >= o.x && m.x < o.x + w * n as f32) {
        let note = TOP as i32 - ((m.y - o.y) / ROW) as i32;
        let name = if s.keys == Keys::Transpose { format!("{note:+}") } else { note_name(root + note) };
        paint.text(pos2(area.right() - 8.0, o.y + 8.0), Align2::RIGHT_CENTER, name, FontId::proportional(12.0), TEXT);
    }
}
