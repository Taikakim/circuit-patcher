//! The help bar: three rows at the bottom of the window that explain whatever the mouse is on. It replaces the usual pop-up texts, which
//! cover the very thing they explain. Whoever draws something says `.tip(title, text)`; the bar is drawn last and shows what was said.
use crate::doc::{Doc, Target};
use circuit_engine::{block::Knob, blocks};
use egui::{epaint::text::TextWrapping, text::LayoutJob, Color32, FontId, Galley, Id, Rect, Response, Sense, Stroke, TextFormat, Ui};
use std::sync::Arc;

const ROW: f32 = 15.0;
/// What the bar takes from the window, the gap above it included.
pub const HEIGHT: f32 = 3.0 * ROW + 13.0;
const TITLE: Color32 = Color32::from_rgb(230, 160, 60);
const TEXT: Color32 = Color32::from_gray(205);
const IDLE: &str = "Point at a knob, a jack, a cable or a button and its description appears here.\n\
    Knobs: drag up or down, with Shift for small steps. Double-click: back to the start value. Ctrl-click: type a number. Right-click: automate it.";

#[derive(Clone, Default)]
struct Said {
    title: String,
    text: String,
}

fn key() -> Id {
    Id::unique("help bar")
}

pub trait Tip {
    /// Say this in the help bar while the mouse is on it.
    fn tip(self, title: &str, text: &str) -> Self;
}

impl Tip for Response {
    fn tip(self, title: &str, text: &str) -> Self {
        if self.hovered() || self.dragged() {
            say(&self.ctx, title, text);
        }
        self
    }
}

pub fn say(ctx: &egui::Context, title: &str, text: &str) {
    ctx.data_mut(|d| d.insert_temp(key(), Said { title: title.into(), text: text.into() }));
}

/// A knob or the amount of a cable: whose it is, where it stands, what it does.
pub fn knob(r: &Response, d: &Doc, t: &Target, k: &Knob, value: &str, on: Option<usize>) {
    if !r.hovered() && !r.dragged() {
        return;
    }
    let by = on.map_or(String::new(), |m| format!("     automated: Macro {}", m + 1));
    match t {
        Target::Knob { block, knob } => {
            let kind = d.patch.blocks.iter().find(|b| &b.id == block).map_or("", |b| &b.kind);
            let part = blocks::spec(kind).and_then(|s| s.parts.iter().find(|p| p.knob.as_ref() == Some(knob)).map(|p| format!("     part {}", p.id))).unwrap_or_default();
            let range = if k.switch { String::new() } else { format!("   ({} to {})", k.min, k.max) };
            say(&r.ctx, &format!("{}: {knob}   {value}{range}{by}{part}", crate::doc::shown(block)), &k.about);
        }
        Target::Cable { from, to } => say(&r.ctx, &format!("cable {} > {}   {value}{by}", crate::doc::shown_end(from), crate::doc::shown_end(to)),
            "How much of this cable arrives. 1: all of it, 0: nothing. Below 0 it arrives upside down, so an envelope closes what it would open. Right-click to remove the cable."),
        Target::Spread | Target::Fan => say(&r.ctx, &format!("{}   {value}{by}", if *t == Target::Fan { "voice spread" } else { "stereo spread" }), &k.about),
    }
}

/// `rows` rows of text; what does not fit ends in "…" (`elided`).
pub fn rows(ui: &Ui, text: &str, color: Color32, width: f32, rows: usize) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text.into(), TextFormat { line_height: Some(ROW), ..TextFormat::simple(FontId::proportional(12.0), color) });
    job.wrap = TextWrapping { max_width: width, max_rows: rows, ..Default::default() };
    ui.painter().layout_job(job)
}

/// `area`: the bar itself, `HEIGHT` minus the gap. Forgets what was said, so it goes when the mouse leaves.
pub fn bar(ui: &mut Ui, area: Rect) {
    let said = ui.data_mut(|d| d.remove_temp::<Said>(key()));
    ui.allocate_rect(area, Sense::hover());
    let paint = ui.painter();
    paint.rect(area, 4.0, Color32::from_gray(33), Stroke::new(1.0_f32, Color32::from_gray(60)), egui::StrokeKind::Inside);
    let (at, width) = (area.min + egui::vec2(8.0, 3.0), text_width(area.width()));
    let Some(s) = said else {
        paint.galley(at, rows(ui, IDLE, Color32::from_gray(130), width, 3), TEXT);
        return;
    };
    paint.galley(at, rows(ui, &s.title, TITLE, width, 1), TITLE);
    paint.galley(at + egui::vec2(0.0, ROW), rows(ui, &s.text, TEXT, width, 2), TEXT);
}

/// The right end stays free for the corner that resizes the window.
pub fn text_width(bar: f32) -> f32 {
    bar - 24.0
}
