//! Typing a value: Ctrl-click (Cmd on a Mac) on any knob, slider or cable amount opens a small field on it. Enter or a click elsewhere
//! takes the value, Escape leaves the old one.
use egui::{Color32, Id, Response, Ui};
use egui::containers::menu::{is_in_menu, MenuButton, MenuConfig, SubMenuButton};
use egui::{InnerResponse, IntoAtoms, Popup, PopupCloseBehavior};

#[derive(Clone)]
struct Typing {
    of: Id,
    text: String,
    fresh: bool,
    wrong: bool,
    seen: u64,
}

fn key() -> Id {
    Id::unique("typing a value")
}

/// "0.5", "0,5", "1.2k", "20m", with a unit behind it if you like: "440 Hz", "3 ms", "-6 dB".
pub fn parse(text: &str) -> Option<f64> {
    let t = text.trim().replace(',', ".");
    // the longest front part that is a number ("1e3" is one, "3 ms" starts with one)
    let end = (1..=t.len()).rev().find(|&i| t.is_char_boundary(i) && t[..i].trim_end().parse::<f64>().is_ok_and(f64::is_finite))?;
    let v: f64 = t[..end].trim_end().parse().ok()?;
    let k = match t[end..].trim().to_lowercase().as_str() {
        "" | "hz" | "s" | "v" | "db" | "%" | "cent" | "cents" => 1.0,
        "k" | "khz" => 1e3,
        "m" | "ms" | "mv" => 1e-3,
        _ => return None,
    };
    Some(v * k)
}

/// For something that is drawn already: the value typed for it, once. `shown` = what the field starts with.
pub fn typed(ui: &Ui, r: &Response, shown: &str) -> Option<f64> {
    let (ctx, frame) = (ui.ctx(), ui.ctx().cumulative_pass_nr());
    if r.clicked() && ui.input(|i| i.modifiers.command || i.modifiers.ctrl) {
        let new = Typing { of: r.id, text: shown.into(), fresh: true, wrong: false, seen: frame };
        ctx.data_mut(|d| d.insert_temp(key(), new));
    }
    let mut t: Typing = ctx.data(|d| d.get_temp(key())).filter(|t: &Typing| t.of == r.id)?;
    if frame > t.seen + 2 {
        ctx.data_mut(|d| d.remove::<Typing>(key())); // the page was left while typing
        return None;
    }
    let mut out = None;
    let area = egui::Area::new(key().with(r.id)).order(egui::Order::Foreground).fixed_pos(r.rect.center() + egui::vec2(-38.0, -14.0));
    let done = area.show(ctx, |ui| egui::Frame::popup(ui.style()).inner_margin(4.0).show(ui, |ui| {
        let ink = if t.wrong { Color32::from_rgb(255, 110, 100) } else { ui.visuals().strong_text_color() };
        let mut f = egui::TextEdit::singleline(&mut t.text).desired_width(68.0).text_color(ink).show(ui);
        if t.fresh {
            let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(t.text.chars().count()));
            f.state.cursor.set_char_range(Some(all));
            f.state.store(ui.ctx(), f.response.id);
            f.response.request_focus();
            t.fresh = false;
            return false;
        }
        t.wrong &= !f.response.changed();
        if !f.response.lost_focus() {
            return false;
        }
        let (enter, escape) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
        if escape {
            return true;
        }
        out = parse(&t.text);
        t.wrong = out.is_none();
        if t.wrong && enter {
            f.response.request_focus(); // stays open, in red
            return false;
        }
        true
    }).inner).inner;
    t.seen = frame;
    ctx.data_mut(|d| if done { d.remove::<Typing>(key()) } else { d.insert_temp(key(), t); });
    out
}

/// The same for a finished widget with its own ideas about the mouse: while Ctrl is held, this lies on top of it.
pub fn over(ui: &mut Ui, w: &Response, shown: &str) -> Option<f64> {
    let id = w.id.with("typed");
    let open = ui.ctx().data(|d| d.get_temp::<Typing>(key())).is_some_and(|t| t.of == id);
    if !open && !ui.input(|i| i.modifiers.command || i.modifiers.ctrl) {
        return None;
    }
    let r = ui.interact(w.rect, id, egui::Sense::click_and_drag()); // with click alone, egui hands the drag to what is below
    typed(ui, &r, shown)
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers_with_and_without_units() {
        for (t, v) in [("0.5", Some(0.5)), (" -0,25 ", Some(-0.25)), ("1.2k", Some(1200.0)), ("440 Hz", Some(440.0)), ("3 ms", Some(0.003)), ("1e3", Some(1000.0)),
                       ("-6 dB", Some(-6.0)), ("", None), ("abc", None), ("5 apples", None), ("inf", None), ("nan", None), ("5 µ", None)] {
            assert_eq!(super::parse(t), v, "{t}");
        }
    }
}

fn stays_open() -> MenuConfig {
    MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside)
}

/// A menu that closes when what is in it says so (`ui.close()`) or on a click elsewhere: ours hold knobs, folders and several choices.
pub fn menu<'a, R>(ui: &mut Ui, title: impl IntoAtoms<'a>, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
    let (button, inside) = if is_in_menu(ui) {
        SubMenuButton::new(title).config(stays_open()).ui(ui, add)
    } else {
        MenuButton::new(title).config(stays_open()).ui(ui, add)
    };
    InnerResponse::new(inside.map(|i| i.inner), button)
}

pub fn context_menu(of: &Response, add: impl FnOnce(&mut Ui)) {
    Popup::context_menu(of).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(add);
}
