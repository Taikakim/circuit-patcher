// Owner: SENDAI (created 2026-12-23). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md
//! Circuit Patcher: a CLAP synth whose patch (blocks and cables) is freely editable while it plays.
//! `doc` = what is stored, `player` = the audio side, `editor` = the window, circuit_engine = the sound.
pub mod doc;
mod value;
mod help;
mod editor;
pub mod player;
pub mod swap;

use doc::{Doc, MACROS};
use nice_plug::{midi::{Channel, Key, VoiceID}, prelude::*};
use player::{Player, Probe, Rig, Sender};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Params)]
pub struct PatcherParams {
    #[persist = "editor"]
    pub window: Arc<Mutex<WindowSize>>,
    #[persist = "patch"]
    pub doc: Arc<Mutex<Doc>>,
    /// The host's own bypass switch if it has one, and the button in the window.
    #[id = "bypass"]
    pub bypass: BoolParam,
    #[id = "volume"]
    pub volume: FloatParam,
    #[nested(array)]
    pub macros: [Macro; MACROS],
    /// What the host moves for single notes, from the audio side to the window.
    pub each: Arc<player::Each>,
}

/// The window in pixels; saved with the project.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct WindowSize {
    pub size: (u32, u32),
    /// False in projects from before there was a help bar: the window then grows by its height, once.
    #[serde(default)]
    pub bar: bool,
}

/// A plugin cannot add parameters while it runs, so the host sees this fixed bank; the patch says what each one turns. Every knob gets one by itself:
/// those of a patch when it is opened, those of a block when it is added, any other (cables, older projects) when it is first touched.
#[derive(Params)]
pub struct Macro {
    #[id = "macro"]
    pub pos: FloatParam,
}

impl PatcherParams {
    pub fn starting_with(mut doc: Doc) -> Self {
        doc.automate(doc.knobs(|_| true));
        let pos = doc.macro_positions();
        let doc = Arc::new(Mutex::new(doc));
        let size = doc::scale();
        PatcherParams {
            window: Arc::new(Mutex::new(WindowSize { size: ((1000.0 * size) as u32, ((660.0 + help::HEIGHT) * size) as u32), bar: true })),
            bypass: BoolParam::new("Bypass", false).with_value_to_string(formatters::v2s_bool_bypass()).with_string_to_value(formatters::s2v_bool_bypass()).make_bypass(),
            volume: FloatParam::new("Volume", 6.0, FloatRange::Linear { min: -60.0, max: 24.0 })
                .with_unit(" dB")
                .with_smoother(SmoothingStyle::Linear(10.0))
                .with_step_size(0.1),
            macros: std::array::from_fn(|i| Macro {
                pos: FloatParam::new(format!("Macro {}", i + 1), pos[i].unwrap_or(0.5), FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_name_now({ let doc = doc.clone(); Arc::new(move || doc.lock().unwrap_or_else(|e| e.into_inner()).slot_name(i)) })
                    .with_poly_modulation_id(i as u32)
                    .with_value_to_string(shown(doc.clone(), i))
                    .with_string_to_value(typed(doc.clone(), i)),
            }),
            doc,
            each: Arc::default(),
        }
    }
    /// Where the knobs stand, without what the host's modulators add: what the hand turns and what a patch keeps.
    pub fn bases(&self) -> [f32; MACROS] {
        std::array::from_fn(|i| self.macros[i].pos.unmodulated_normalized_value())
    }
    /// What the circuits get: with the modulation.
    pub fn positions(&self) -> [f32; MACROS] {
        std::array::from_fn(|i| self.macros[i].pos.value())
    }
}

// The value's text, in the units of what the slot turns. `try_lock`: the host may ask from anywhere, and must never wait. (Names it asks for on its main
// thread, and would keep a wrong one, so those wait for the lock.)
fn shown(doc: Arc<Mutex<Doc>>, i: usize) -> Arc<dyn Fn(f32) -> String + Send + Sync> {
    let percent = formatters::v2s_f32_percentage(1);
    Arc::new(move |u| doc.try_lock().ok().and_then(|d| d.slot_text(i, u)).unwrap_or_else(|| format!("{} %", percent(u))))
}
fn typed(doc: Arc<Mutex<Doc>>, i: usize) -> Arc<dyn Fn(&str) -> Option<f32> + Send + Sync> {
    let percent = formatters::s2v_f32_percentage();
    Arc::new(move |s| if s.trim().ends_with('%') { percent(s) } else { doc.try_lock().ok()?.slot_position(i, s).or_else(|| percent(s)) })
}

impl Default for PatcherParams {
    fn default() -> Self {
        Self::starting_with(Doc::default())
    }
}

/// The end of the way out. Up to full scale nothing happens; above it is bent softly and never passes +6 dB, so a howling echo or filter, which
/// may be a hundred times louder than what it is fed, stays bearable.
pub fn ceiling(x: f32) -> f32 {
    let over = x.abs() - 1.0;
    if over <= 0.0 { x } else { (1.0 + over / (1.0 + over)).copysign(x) }
}

const STRETCH: usize = 1024;

/// Between the window and the audio side.
pub struct Shared {
    pub sample_rate: AtomicU32, // f32 bits; 0 = not running yet
    pub troubles: AtomicU64,
    /// Time spent on a block over the time the block lasts, as f32 bits: the highest lately. Above 1 the host drops sound.
    pub load: AtomicU32,
    pub awake: AtomicU32, // voices being computed
    pub rendering: AtomicBool,
    pub rendered: AtomicU32, // oversampling of the last render to a file; 0 = none yet
    pub error: Mutex<String>,
    pub tx: Mutex<Sender>, // locked by the window only
    pub probe: Arc<Probe>,
    /// The block whose drawing is on the screen; never locked by the audio side.
    pub open: Mutex<Option<String>>,
    pub ahead: Ahead,
    pub loose: Mutex<editor::Loose>,
}

/// Circuits whose resting point takes long to find (30 to 400 ms) are built once in the background when the window opens; the engine keeps them, and
/// opening a patch with one does not make the window wait.
#[derive(Default)]
pub struct Ahead {
    stop: Arc<AtomicBool>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}
pub const SLOW: [&str; 9] = ["tapeloop", "tapedeck", "rackdelay", "echo3005", "tapeecho", "basspp", "vco555", "resonators", "prism"];
impl Ahead {
    pub fn start(&self) {
        let mut thread = self.thread.lock().unwrap_or_else(|e| e.into_inner());
        if thread.is_some() {
            return;
        }
        let stop = self.stop.clone();
        let spread = circuit_engine::circuit::Spread { noise: Doc::default().play.spread.noise, ..Default::default() };
        // if there is no thread to be had, the window waits as before
        *thread = std::thread::Builder::new().stack_size(8 << 20).spawn(move || for kind in SLOW {
            if stop.load(Relaxed) { return }
            let _ = circuit_engine::blocks::circuit_at(circuit_engine::blocks::stage::Stage::Normal, kind, &Default::default(), "", 0, &spread);
        }).ok();
    }
    /// Until all are built.
    pub fn wait(&self) {
        if let Some(t) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = t.join();
        }
    }
}
/// The host may unload this code right after the plugin is gone, so the thread has to be gone first.
impl Drop for Ahead {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        self.wait();
    }
}

/// `FX` = the effect version: the same thing with an audio input, for patches with an "input" block.
pub struct Machine<const FX: bool> {
    params: Arc<PatcherParams>,
    player: Player,
    shared: Arc<Shared>,
    dry: Dry,
    away: f32, // 0: playing, 1: bypassed; in between while it fades
}

/// The untouched sound for the bypass, as late as the circuits' would be.
struct Dry {
    kept: [[f32; 256]; 2],
    at: usize,
}
impl Dry {
    fn pass(&mut self, x: [f32; 2], late: usize) -> [f32; 2] {
        let n = self.kept[0].len();
        self.at = (self.at + 1) % n;
        std::array::from_fn(|c| {
            self.kept[c][self.at] = x[c];
            self.kept[c][(self.at + n - late.min(n - 1)) % n]
        })
    }
}

pub type Patcher = Machine<false>;
pub type PatcherFx = Machine<true>;

impl<const FX: bool> Default for Machine<FX> {
    fn default() -> Self {
        let (player, tx) = Player::new();
        let shared = Shared { sample_rate: AtomicU32::new(0), troubles: AtomicU64::new(0), load: AtomicU32::new(0), awake: AtomicU32::new(0), rendering: AtomicBool::new(false), rendered: AtomicU32::new(0), error: Mutex::default(), tx: Mutex::new(tx), probe: player.probe.clone(), open: Mutex::default(), ahead: Ahead::default(), loose: Mutex::default() };
        let params = Arc::new(if FX { PatcherParams::starting_with(doc::first_effect()) } else { PatcherParams::default() });
        Machine { params, player, shared: Arc::new(shared), dry: Dry { kept: [[0.0; 256]; 2], at: 0 }, away: 0.0 }
    }
}

const STEREO_OUT: AudioIOLayout = AudioIOLayout { main_input_channels: None, main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() };

impl<const FX: bool> Plugin for Machine<FX> {
    const NAME: &'static str = if FX { "Circuit Patcher FX" } else { "Circuit Patcher" };
    const VENDOR: &'static str = "Aavepyora Audio";
    const URL: &'static str = "https://aavepyora.online";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] =
        if FX { &[AudioIOLayout { main_input_channels: NonZeroU32::new(2), ..STEREO_OUT }] } else { &[STEREO_OUT] };
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type Editor = editor::Window;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<editor::Window> {
        Some(editor::Window::new(self.params.clone(), self.shared.clone()))
    }

    /// Also called after the host loads a saved state, and when it switches between playing live and rendering to a file (as far as
    /// it restarts the plugin for that: the framework tells us at no other moment).
    fn activate(&mut self, _: &AudioIOLayout, config: &BufferConfig, context: &mut impl ActivateContext<Self>) -> bool {
        self.shared.sample_rate.store(config.sample_rate.to_bits(), Relaxed);
        let rendering = config.process_mode == ProcessMode::Offline;
        self.shared.rendering.store(rendering, Relaxed);
        let rig = {
            let mut doc = self.params.doc.lock().unwrap_or_else(|e| e.into_inner());
            doc.keep_old(&self.params.bases());
            doc.tidy();
            Rig::build_open(&doc, config.sample_rate as f64, rendering, self.shared.open.lock().unwrap_or_else(|e| e.into_inner()).as_ref())
        };
        // A patch we cannot build stays stored and visible, and plays silence.
        *self.shared.error.lock().unwrap_or_else(|e| e.into_inner()) = rig.as_ref().err().cloned().unwrap_or_default();
        self.player.install(rig.ok(), config.sample_rate as f64);
        if rendering {
            self.shared.rendered.store(self.player.oversampling() as u32, Relaxed);
        }
        context.set_latency_samples(self.player.latency());
        context.set_current_voice_capacity(self.player.voices() as u32);
        true
    }

    fn reset(&mut self) {
        self.player.reset();
        self.dry.kept = [[0.0; 256]; 2];
    }

    fn process(&mut self, buffer: &mut Buffer, _: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let begun = std::time::Instant::now();
        if let Some(bpm) = context.transport().tempo {
            self.player.tempo(bpm);
        }
        if self.player.begin_block_with(&self.params.positions(), &self.params.bases()) {
            context.set_latency_samples(self.player.latency());
            context.set_current_voice_capacity(self.player.voices() as u32);
        }
        let mut next = context.next_event();
        let out = buffer.as_slice();
        let n = out.first().map_or(0, |c| c.len());
        let mut at = 0;
        let off = self.params.bypass.value();
        let (late, step) = (self.player.latency() as usize, 1.0 / (0.01 * f32::from_bits(self.shared.sample_rate.load(Relaxed)).max(1.0)));
        while at < n {
            while let Some(event) = next.filter(|e| e.timing() as usize <= at) {
                match event {
                    NoteEvent::NoteOn { key: Key::Number(note), velocity, voice_id, channel, .. } => {
                        let id = if let VoiceID::ID(id) = voice_id { Some(id) } else { None };
                        self.player.note_on_as(note, velocity, id, if let Channel::Number(c) = channel { c } else { 0 });
                    }
                    NoteEvent::PolyModulation { voice_id, poly_modulation_id, normalized_offset, .. } => self.player.move_for_note(voice_id, poly_modulation_id as usize, normalized_offset),
                    NoteEvent::NoteOff { key, .. } | NoteEvent::Choke { key, .. } => match key {
                        Key::Number(note) => self.player.note_off(note),
                        Key::Wildcard => (0..128).for_each(|note| self.player.note_off(note)), // the host means every key
                    },
                    NoteEvent::MidiPitchBend { value, .. } => self.player.bend(4.0 * value as f64 - 2.0),
                    _ => {}
                }
                next = context.next_event();
            }
            let end = next.map_or(n, |e| n.min(e.timing() as usize));
            let (first, others) = out.split_at_mut(1);
            let first = &mut first[0][at..end];
            if off && self.away == 1.0 {
                // bypassed: nothing is computed
                if FX {
                    for i in 0..first.len() {
                        let d = self.dry.pass([first[i], others.first().map_or(first[i], |c| c[at + i])], late);
                        first[i] = d[0];
                        others.iter_mut().for_each(|c| c[at + i] = d[1]);
                    }
                } else {
                    first.fill(0.0);
                    others.iter_mut().for_each(|c| c[at..end].fill(0.0));
                }
                at = end;
                continue;
            }
            // the effect's untouched sound goes round the circuits, in stretches as long as this store
            let end = end.min(at + STRETCH);
            let first = &mut first[..end - at];
            // copies of the voices stand left and right; without them the circuits are mono
            let wide = self.player.wide() && !others.is_empty();
            let mut dry = [[0.0f32; 2]; STRETCH];
            if FX {
                for (i, d) in dry[..first.len()].iter_mut().enumerate() {
                    *d = self.dry.pass([first[i], others.first().map_or(first[i], |c| c[at + i])], late);
                }
            }
            if wide {
                let right = &mut others[0][at..end];
                if FX { self.player.treat_both(first, right) } else { self.player.render_both(first, right) }
            } else if FX {
                let share = 1.0 / (1 + others.len()) as f32;
                first.iter_mut().enumerate().for_each(|(i, v)| *v = (*v + others.iter().map(|c| c[at + i]).sum::<f32>()) * share);
                self.player.treat(first);
            } else {
                self.player.render(first);
            }
            for (i, v) in first.iter_mut().enumerate() {
                let gain = util::db_to_gain_fast(self.params.volume.smoothed.next());
                let sound = [*v, if wide { others[0][at + i] } else { *v }].map(|v| ceiling(v * gain));
                self.away = (self.away + if off { step } else { -step }).clamp(0.0, 1.0);
                let [left, right] = [0, 1].map(|c| sound[c] * (1.0 - self.away) + self.away * dry[i][c]);
                *v = left;
                others.iter_mut().for_each(|c| c[at + i] = right);
            }
            if off && self.away == 1.0 {
                self.player.reset(); // no old echoes when it comes back
            }
            at = end;
        }
        self.player.show(&self.params.each);
        let (ended, count) = self.player.take_ended();
        for (id, channel, key) in &ended[..count] {
            // the host then stops working out modulation for that note
            let _ = context.try_send_event(NoteEvent::VoiceTerminated { timing: 0, // the framework sends the knobs' events after this one, at 0: hosts want them in order
                 voice_id: VoiceID::ID(*id), channel: Channel::Number(*channel), key: Key::Number(*key) });
        }
        let resting = (off && self.away == 1.0) || self.player.awake() == 0;
        self.shared.awake.store(if resting { 0 } else { self.player.awake() as u32 }, Relaxed);
        self.shared.troubles.store(self.player.troubles(), Relaxed);
        if n > 0 {
            let lasts = n as f32 / f32::from_bits(self.shared.sample_rate.load(Relaxed));
            let before = f32::from_bits(self.shared.load.load(Relaxed)) * (-lasts / 1.0).exp(); // forgotten in about a second
            self.shared.load.store((begun.elapsed().as_secs_f32() / lasts).max(before).to_bits(), Relaxed);
        }
        // then the host need not even call until something happens
        if resting { ProcessStatus::Normal } else { ProcessStatus::KeepAlive }
    }
}

impl<const FX: bool> ClapPlugin for Machine<FX> {
    const CLAP_ID: &'static str = if FX { "online.aavepyora.circuit-patcher-fx" } else { "online.aavepyora.circuit-patcher" };
    const CLAP_DESCRIPTION: Option<&'static str> = Some(if FX { "Freely patchable circuit-model effect" } else { "Freely patchable circuit-model synthesizer" });
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = if FX {
        &[ClapFeature::AudioEffect, ClapFeature::Distortion, ClapFeature::Mono]
    } else {
        &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Mono]
    };

    /// Modulation for single notes. One key has one voice, so notes of the same key replace each other.
    const CLAP_POLY_MODULATION_CONFIG: Option<PolyModulationConfig> = Some(PolyModulationConfig { max_voice_capacity: 8, supports_overlapping_voices: false });

    /// The pages of eight a controller steps through.
    fn remote_controls(&self, context: &mut impl RemoteControlsContext) {
        context.add_section("Macros", |section| for (i, eight) in self.params.macros.chunks(8).enumerate() {
            section.add_page(format!("Macros {}-{}", 8 * i + 1, 8 * i + 8), |page| eight.iter().for_each(|m| page.add_param(&m.pos)));
        });
    }
}

impl<const FX: bool> Vst3Plugin for Machine<FX> {
    const VST3_CLASS_ID: [u8; 16] = if FX { *b"AavepCircPatchFX" } else { *b"AavepCircPatcher" };
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        if FX { &[Vst3SubCategory::Fx, Vst3SubCategory::Distortion] } else { &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth] };
}

nice_export_clap!(Patcher, PatcherFx);
nice_export_vst3!(Patcher, PatcherFx);
