//! Drives the real window code without a display: finds buttons by their text, clicks them, and can paint what it shows.
//! PATCHER_SHOT=/some/dir cargo test --lib   writes the screens there as .ppm
use super::*;
use crate::player::Player;
use nih_plug::prelude::{GuiContext, ParamPtr, PluginApi, PluginState};
use std::sync::Mutex;

#[derive(Default)]
struct Host(Mutex<Vec<(ParamPtr, f32)>>);
impl GuiContext for Host {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    fn request_resize(&self) -> bool {
        true
    }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {}
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        self.0.lock().unwrap().push((p, v));
    }
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {}
    fn get_state(&self) -> PluginState {
        unimplemented!()
    }
    fn set_state(&self, _: PluginState) {}
}

struct Window {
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

const SIZE: (usize, usize) = (860, 720);

impl Window {
    fn new() -> Window {
        let (player, tx) = Player::new();
        let shared = Shared { sample_rate: 48e3f32.to_bits().into(), troubles: 0.into(), error: Mutex::default(), tx: Mutex::new(tx) };
        let mut w = Window { ctx: egui::Context::default(), view: View::default(), p: PatcherParams::default(), shared, host: Host::default(), player,
                             time: 0.0, texture: (0, 0, vec![]), out: Default::default() };
        (0..3).for_each(|_| w.step(vec![]));
        w
    }
    fn step(&mut self, events: Vec<egui::Event>) {
        self.time += 0.05;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE.0 as f32, SIZE.1 as f32))),
                                     time: Some(self.time), events, ..Default::default() };
        let setter = ParamSetter::new(&self.host);
        let (view, p, shared) = (&mut self.view, &self.p, &self.shared);
        self.out = self.ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| frame(ui, view, p, shared, &setter));
        });
        for (_, d) in &self.out.textures_delta.set {
            let (at, [w, h]) = (d.pos.unwrap_or([0, 0]), d.image.size());
            let px: Vec<Color32> = match &d.image {
                egui::ImageData::Font(f) => f.srgba_pixels(None).collect(),
                egui::ImageData::Color(c) => c.pixels.clone(),
            };
            if d.pos.is_none() {
                self.texture = (w, h, px);
            } else {
                (0..h).for_each(|y| (0..w).for_each(|x| self.texture.2[(at[1] + y) * self.texture.0 + at[0] + x] = px[y * w + x]));
            }
        }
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
    fn click(&mut self, text: &str, nth: usize) {
        let hits = self.find(text);
        let at = *hits.get(nth).unwrap_or_else(|| panic!("'{text}' number {nth} is not on screen ({} found)", hits.len()));
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.step(vec![egui::Event::PointerMoved(at)]);
        self.step(vec![press(true)]);
        self.step(vec![press(false)]);
        (0..3).for_each(|_| self.step(vec![]));
    }
    fn doc(&self) -> Doc {
        self.p.doc.lock().unwrap().clone()
    }
    fn scroll(&mut self, y: f32) {
        let pos = egui::pos2(400.0, 400.0);
        self.step(vec![egui::Event::PointerMoved(pos), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, y), modifiers: Default::default() }]);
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
    let mut w = Window::new();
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
    let mut w = Window::new();
    let m = [0.5; MACROS];
    assert!(!w.player.begin_block(&m));
    w.click("+ block", 0);
    w.shot("3_menu");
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
    let mut w = Window::new();
    for d in doc::factory() {
        *w.p.doc.lock().unwrap() = d.clone();
        (0..50).for_each(|_| w.step(vec![]));
        assert_eq!(w.doc(), d);
    }
    assert_eq!(w.host.0.lock().unwrap().len(), 0, "sent parameter changes on its own");
    assert!(!w.player.begin_block(&[0.5; MACROS]));
}

#[test]
fn a_macro_can_be_moved_off_and_onto_a_knob() {
    let mut w = Window::new();
    let on = |d: &Doc, k: &str| d.macros.iter().position(|m| matches!(m, Some(Target::Knob { knob, .. }) if knob == k));
    assert_eq!(on(&w.doc(), "cutoff"), Some(0));
    w.click("M1", 0);
    w.click("no macro", 0);
    assert_eq!(on(&w.doc(), "cutoff"), None);
    w.click("-", 0); // the first knob without a macro: the oscillator's f0
    w.click("Macro 1", 0);
    assert_eq!(on(&w.doc(), "f0"), Some(0));
    let sent = w.host.0.lock().unwrap();
    assert_eq!(sent.len(), 1, "the macro must jump to where the knob was");
}

#[test]
fn factory_patches_open_from_the_menu() {
    let mut w = Window::new();
    w.click("Polivoks feedback  v", 0);
    w.click("Cross modulation", 0);
    assert_eq!(w.doc(), doc::factory().remove(2));
    assert!(w.player.begin_block(&[0.5; MACROS]));
    w.shot("4_cross");
}
