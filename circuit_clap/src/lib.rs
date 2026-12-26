// Owner: SENDAI (created 2026-12-23). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md
//! Circuit Patcher: a CLAP synth whose patch (blocks and cables) is freely editable while it plays.
//! `doc` = what is stored, `player` = the audio side, `editor` = the window, circuit_engine = the sound.
pub mod doc;
mod value;
mod help;
mod editor;
pub mod player;

use doc::{Doc, MACROS};
use nice_plug::{midi::Key, prelude::*};
use player::{Player, Probe, Rig, Sender};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Params)]
pub struct PatcherParams {
    #[persist = "editor"]
    pub window: Arc<Mutex<WindowSize>>,
    #[persist = "patch"]
    pub doc: Arc<Mutex<Doc>>,
    #[id = "volume"]
    pub volume: FloatParam,
    #[nested(array)]
    pub macros: [Macro; MACROS],
}

/// The window in pixels; saved with the project.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct WindowSize {
    pub size: (u32, u32),
    /// False in projects from before there was a help bar: the window then grows by its height, once.
    #[serde(default)]
    pub bar: bool,
}

/// A plugin cannot add parameters while it runs, so the host sees this fixed bank; the patch says what each one turns.
#[derive(Params)]
pub struct Macro {
    #[id = "macro"]
    pub pos: FloatParam,
}

impl PatcherParams {
    pub fn starting_with(doc: Doc) -> Self {
        let pos = doc.macro_positions();
        let doc = Arc::new(Mutex::new(doc));
        let size = doc::scale();
        PatcherParams {
            window: Arc::new(Mutex::new(WindowSize { size: ((1000.0 * size) as u32, ((660.0 + help::HEIGHT) * size) as u32), bar: true })),
            volume: FloatParam::new("Volume", 6.0, FloatRange::Linear { min: -60.0, max: 24.0 })
                .with_unit(" dB")
                .with_smoother(SmoothingStyle::Linear(10.0))
                .with_step_size(0.1),
            macros: std::array::from_fn(|i| Macro {
                pos: FloatParam::new(format!("Macro {}", i + 1), pos[i].unwrap_or(0.5), FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_value_to_string(shown(doc.clone(), i))
                    .with_string_to_value(typed(doc.clone(), i)),
            }),
            doc,
        }
    }
    pub fn positions(&self) -> [f32; MACROS] {
        std::array::from_fn(|i| self.macros[i].pos.value())
    }
}

// The host fixes a parameter's name when it loads the plugin, but asks for the value's text again and again: so the text says what the
// slot turns. `try_lock`: the host may ask from anywhere, and must never wait.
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

/// +12 dB: chords may pass full scale, which hosts allow inside, but nothing gets out that is far louder than meant.
const LOUDEST: f32 = 4.0;

/// Between the window and the audio side.
pub struct Shared {
    pub sample_rate: AtomicU32, // f32 bits; 0 = not running yet
    pub troubles: AtomicU64,
    /// Time spent on a block over the time the block lasts, as f32 bits: the highest lately. Above 1 the host drops sound.
    pub load: AtomicU32,
    pub rendering: AtomicBool,
    pub rendered: AtomicU32, // oversampling of the last render to a file; 0 = none yet
    pub error: Mutex<String>,
    pub tx: Mutex<Sender>, // locked by the window only
    pub probe: Arc<Probe>,
}

/// `FX` = the effect version: the same thing with an audio input, for patches with an "input" block.
pub struct Machine<const FX: bool> {
    params: Arc<PatcherParams>,
    player: Player,
    shared: Arc<Shared>,
}

pub type Patcher = Machine<false>;
pub type PatcherFx = Machine<true>;

impl<const FX: bool> Default for Machine<FX> {
    fn default() -> Self {
        let (player, tx) = Player::new();
        let shared = Shared { sample_rate: AtomicU32::new(0), troubles: AtomicU64::new(0), load: AtomicU32::new(0), rendering: AtomicBool::new(false), rendered: AtomicU32::new(0), error: Mutex::default(), tx: Mutex::new(tx), probe: player.probe.clone() };
        let params = Arc::new(if FX { PatcherParams::starting_with(doc::first_effect()) } else { PatcherParams::default() });
        Machine { params, player, shared: Arc::new(shared) }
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
            doc.tidy();
            Rig::build(&doc, config.sample_rate as f64, rendering)
        };
        // A patch we cannot build stays stored and visible, and plays silence.
        *self.shared.error.lock().unwrap_or_else(|e| e.into_inner()) = rig.as_ref().err().cloned().unwrap_or_default();
        self.player.install(rig.ok(), config.sample_rate as f64);
        if rendering {
            self.shared.rendered.store(self.player.oversampling() as u32, Relaxed);
        }
        context.set_latency_samples(self.player.latency());
        true
    }

    fn reset(&mut self) {
        self.player.reset();
    }

    fn process(&mut self, buffer: &mut Buffer, _: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let begun = std::time::Instant::now();
        if let Some(bpm) = context.transport().tempo {
            self.player.tempo(bpm);
        }
        if self.player.begin_block(&self.params.positions()) {
            context.set_latency_samples(self.player.latency());
        }
        let mut next = context.next_event();
        let out = buffer.as_slice();
        let n = out.first().map_or(0, |c| c.len());
        let mut at = 0;
        while at < n {
            while let Some(event) = next.filter(|e| e.timing() as usize <= at) {
                match event {
                    NoteEvent::NoteOn { key: Key::Number(note), velocity, .. } => self.player.note_on(note, velocity),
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
            if FX {
                // the circuits are mono
                let share = 1.0 / (1 + others.len()) as f32;
                first.iter_mut().enumerate().for_each(|(i, v)| *v = (*v + others.iter().map(|c| c[at + i]).sum::<f32>()) * share);
                self.player.treat(first);
            } else {
                self.player.render(first);
            }
            for v in first.iter_mut() {
                *v = (*v * util::db_to_gain_fast(self.params.volume.smoothed.next())).clamp(-LOUDEST, LOUDEST);
            }
            others.iter_mut().for_each(|c| c[at..end].copy_from_slice(first));
            at = end;
        }
        self.shared.troubles.store(self.player.troubles(), Relaxed);
        if n > 0 {
            let lasts = n as f32 / f32::from_bits(self.shared.sample_rate.load(Relaxed));
            let before = f32::from_bits(self.shared.load.load(Relaxed)) * (-lasts / 1.0).exp(); // forgotten in about a second
            self.shared.load.store((begun.elapsed().as_secs_f32() / lasts).max(before).to_bits(), Relaxed);
        }
        ProcessStatus::KeepAlive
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
