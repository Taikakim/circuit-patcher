//! A bare window drawn at 150 %, to check with a real mouse that clicks land where things are drawn. Prints the pixel of the button's
//! middle, and "clicked" when it is hit. Nothing else is tested here; the window tests feed egui directly and never see the window layer.
use baseview::{Size, WindowOpenOptions, WindowScalePolicy};
use egui_baseview::{egui, EguiWindow};

fn main() {
    let zoom: f32 = std::env::args().nth(1).map_or(1.5, |a| a.parse().unwrap());
    let settings = WindowOpenOptions { title: "zoom".into(), size: Size::new(900.0, 600.0), scale: WindowScalePolicy::ScaleFactor(1.0), gl_config: Some(Default::default()) };
    EguiWindow::open_blocking(settings, Default::default(), 0, move |ctx, _, _| ctx.set_zoom_factor(zoom), move |ctx, _, n: &mut u32| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let b = ui.put(egui::Rect::from_min_size(egui::pos2(400.0, 300.0), egui::vec2(60.0, 20.0)), egui::Button::new("here"));
            *n += 1;
            if *n == 30 {
                let c = b.rect.center() * ctx.pixels_per_point();
                println!("button {} {} screen {:?}", c.x, c.y, ctx.screen_rect().max * ctx.pixels_per_point());
            }
            if b.clicked() {
                println!("clicked");
                std::process::exit(0);
            }
        });
        ctx.request_repaint();
    });
}
