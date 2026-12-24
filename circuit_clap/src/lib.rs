// Owner: SENDAI (created 2026-12-23). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md
//! Circuit Patcher: a CLAP synth whose patch (blocks and cables) is freely editable while it plays.
//! `doc` = what is stored, `player` = the audio side, `editor` = the window, circuit_engine = the sound.
pub mod doc;
mod editor;
pub mod player;

use doc::{Doc, MACROS};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use player::{Player, Probe, Rig, Sender};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Params)]
pub struct PatcherParams {
    #[persist = "editor"]
    pub editor: Arc<EguiState>,
    #[persist = "patch"]
    pub doc: Arc<Mutex<Doc>>,
    #[id = "volume"]
    pub volume: FloatParam,
    #[nested(array)]
    pub macros: [Macro; MACROS],
}

/// A plugin cannot add parameters while it runs, so the host sees this fixed bank; the patch says what each one turns.
#[derive(Params)]
pub struct Macro {
    #[id = "macro"]
    pub pos: FloatParam,
}

impl Default for PatcherParams {
    fn default() -> Self {
        let doc = Doc::default();
        let pos = doc.macro_positions();
        PatcherParams {
            editor: EguiState::from_size(1000, 660),
            volume: FloatParam::new("Volume", 6.0, FloatRange::Linear { min: -60.0, max: 24.0 })
                .with_unit(" dB")
                .with_smoother(SmoothingStyle::Linear(10.0))
                .with_step_size(0.1),
            macros: std::array::from_fn(|i| Macro {
                pos: FloatParam::new(format!("Macro {}", i + 1), pos[i].unwrap_or(0.5), FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_value_to_string(formatters::v2s_f32_percentage(1))
                    .with_string_to_value(formatters::s2v_f32_percentage())
                    .with_unit(" %"),
            }),
            doc: Arc::new(Mutex::new(doc)),
        }
    }
}

impl PatcherParams {
    pub fn positions(&self) -> [f32; MACROS] {
        std::array::from_fn(|i| self.macros[i].pos.value())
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

pub struct Patcher {
    params: Arc<PatcherParams>,
    player: Player,
    shared: Arc<Shared>,
}

impl Default for Patcher {
    fn default() -> Self {
        let (player, tx) = Player::new();
        let shared = Shared { sample_rate: AtomicU32::new(0), troubles: AtomicU64::new(0), load: AtomicU32::new(0), rendering: AtomicBool::new(false), rendered: AtomicU32::new(0), error: Mutex::default(), tx: Mutex::new(tx), probe: player.probe.clone() };
        Patcher { params: Arc::default(), player, shared: Arc::new(shared) }
    }
}

impl Plugin for Patcher {
    const NAME: &'static str = "Circuit Patcher";
    const VENDOR: &'static str = "Aavepyora Audio";
    const URL: &'static str = "https://aavepyora.online";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] =
        &[AudioIOLayout { main_input_channels: None, main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.clone(), self.shared.clone())
    }

    /// Also called after the host loads a saved state, and when it switches between playing live and rendering to a file (as far as
    /// it restarts the plugin for that: the framework tells us at no other moment).
    fn initialize(&mut self, _: &AudioIOLayout, config: &BufferConfig, context: &mut impl InitContext<Self>) -> bool {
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
                    NoteEvent::NoteOn { note, velocity, .. } => self.player.note_on(note, velocity),
                    NoteEvent::NoteOff { note, .. } | NoteEvent::Choke { note, .. } => self.player.note_off(note),
                    NoteEvent::MidiPitchBend { value, .. } => self.player.bend(4.0 * value as f64 - 2.0),
                    _ => {}
                }
                next = context.next_event();
            }
            let end = next.map_or(n, |e| n.min(e.timing() as usize));
            let (first, others) = out.split_at_mut(1);
            let first = &mut first[0][at..end];
            self.player.render(first);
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

impl ClapPlugin for Patcher {
    const CLAP_ID: &'static str = "online.aavepyora.circuit-patcher";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Freely patchable circuit-model synthesizer");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Mono];
}

nih_export_clap!(Patcher);
