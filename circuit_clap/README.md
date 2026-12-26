# Circuit Patcher (`circuit_clap`)
A CLAP synth, mono or with 2, 4 or 8 voices, whose blocks and cables can be changed while it plays. Sound: `../circuit_engine`. Owner: SENDAI.
The older fixed-voice `boomstar_clap` (repo `audio-tools-avp`) is separate and unchanged.

    cargo test                                   # audio side, and the window driven without a display
    PATCHER_SHOT=/some/dir cargo test --lib      # also paints the window to .ppm files
    cargo xtask bundle circuit_clap --release && cp target/bundled/circuit_clap.clap ~/.clap/.new && mv ~/.clap/.new ~/.clap/circuit_clap.clap   # mv: safe while a host has it open

- Two plugins in one file: **Circuit Patcher** (instrument) and **Circuit Patcher FX** (effect; `Machine<true>` in `lib.rs`). The effect's sound reaches the patch through the
  block `input` (mono: left and right are averaged), whose knob says how many volts full scale stands for. Presets "Effect: ..." use it; in the instrument they are silent.
  Latency 47 samples (instrument 24). `cargo run --release --example levels` shows how loud every preset is.
- The bar at the bottom explains whatever the mouse is on: knobs (value, range, macro, part and what it does), jacks, cables, buttons, and parts in the drawings (`help.rs`; use `.tip(title, text)` for anything new). Every knob needs an `about` text next to it in its JSON file, short enough for two rows; a test checks that. Numbers in those texts were measured on the circuits.
- `doc.rs`: what is stored (patch, macro targets, quality). User patches: `~/.local/share/circuit-patcher/patches/*.json`.
- `player.rs`: the audio side. No locks, no allocation.
- `canvas.rs`: the drawn patch. Drag titles, drag cables from jack to jack, pull a plug out of an input to move or drop it;
  each cable has a small amount knob. Knobs: drag up/down, Shift = fine, double-click = default, right-click = macro,
  Ctrl-click = type the value (`value.rs`; also on cable amounts, the sliders of the list, tolerances and volume; "1.2k", "3 ms" and "0,5" are understood,
  Enter or a click elsewhere takes it, Escape does not).
- `schematic.rs`: "open" on a block shows its schematic with live voltages, currents and a waveform, and lets you change parts
  (stored in the patch as `bom`, undoable). Drawn so far: `acid_filter` (acid bassline filter), `acid_bassline` (the whole acid bassline sound board, four
  pages), `chip_vco` (oscillator module with its AS3340 chip, three pages; factory patch "Chip Oscillator, part by part"), `ladder` (classic transistor ladder), `brass_filter` (brassy filter; the inside of its chip is partly guessed), `vactrol_vcf` (light-controlled filter; three pages each), `diode_chain` (multimode filter with a chain of diodes, three pages), `gritty_multi` (gritty multimode filter with an LM13700, three pages), `gritty_twin` (a high-pass and a low-pass in a row, with the inside of their chips, three pages), `tapeecho` (tape echo with three heads, seven pages), `echo3205` (echo with one bucket brigade chip, two pages), `echo3005` (echo with two of them, compander, four-stage filters and an LFO, five pages), `rackdelay` (studio delay with five delay chips, nine pages; factory patches "Effect: studio delay with five chips", "Acid sequencer with a studio delay"), `buzzy_filter` (after Haible: CMOS inverters as amplifiers, with a distortion stage, three pages; private use only), `resonators` (three vactrol band-passes with an LFO, five pages; private use only), `lowpass_gate` (low-pass gate with the inside of its vactrols, four pages; non-commercial use only), `basspp` (Bass++ drum voice, four pages), `fuzz4`, `filtdist` (two pages each) and `opdist` (one page; distortion pedals), `wavefolder` and `monotropa` (feedback equalizer; two pages each), `punchy_filter` (four pages) and `chip_vcf` (five pages; both with a 3320 chip), `metalizer` (folder), `precision_adsr` (envelope; three pages each), `trisine` (triangle to sine, two pages), `ringmod` (ring modulator with the inside of its MC1496, three pages; factory patch "Ring modulator, part by part"), `west_folder` (West Coast folder, two pages; factory patch "West Coast folder, part by part"), `vco555` (VCO-555 oscillator, four pages, NOT PUBLISHED), `jp8_vcf` and `jp8_vco` (one voice of a polysynth of 1981: mixer, high-pass, filter and volume; both oscillators with cross-modulation, sync and pulse width, ten pages; internal names; factory patches "Jupiter-8 voice, part by part", "Jupiter-8 sync and cross-modulation", "Jupiter-8 filter, part by part"), `sh101_vco`, `sh101_env`, `sh101_lfo` and `sh101_vcf` (one mono synth of 1982: oscillator, pulse width and sub-oscillator, five pages; envelope, three pages; slow oscillator with random steps and noise, five pages; mixer, filter and volume, with a filter FM slider from a well-known modification, seven pages; internal names; factory patches "SH-101 voice, part by part", "SH-101 with the Nova filter FM, part by part"), `prism` (Prism triangle oscillator, four pages; factory patch "Prism oscillator, part by part"), `paired_ladder` (ARP 2600 low-pass filter, three pages) and `growler_parts` (three pages, the insides of its two op-amps among them; factory patch "Growler filter, part by part"). A drawing is a data file (`drawings/<kind>.json`, a list of pages; the same name on two pages is a connection); a test checks
  that it connects exactly what the parts list connects. `drawings/acid_bassline.py`, `paired_ladder.py`, `growler_parts.py`, `chip_vco.py`, `ladder.py`, `brass_filter.py`, `vactrol_vcf.py`, `diode_chain.py`, `wavefolder.py`, `monotropa.py`, `gritty_multi.py`, `basspp.py`, `fuzz4.py`, `opdist.py`, `filtdist.py`, `punchy_filter.py`, `chip_vcf.py`, `metalizer.py`, `precision_adsr.py`, `prism.py`, `west_folder.py`, `ringmod.py`, `gritty_twin.py`, `lowpass_gate.py`, `resonators.py`, `buzzy_filter.py`, `tapeecho.py`, `rackdelay.py`, `echo3205.py`, `echo3005.py`, `sh101_vcf.py`, `sh101_vco.py`, `jp8_vcf.py`, `jp8_vco.py`, `vco555.py` and `trisine.py` write the `.json` files
  (shared code in `page.py`, for the 3320 filters also `chip3320.py`): edit the script, not the file.
- `sequencer.rs`: "open" on a control board. Block `control` (`../circuit_engine/src/blocks/control.rs`) is universal: it turns keys into
  pitch, gate, accent, velocity and a free `lane` value per step. Keys play live, pick a pattern (first key C1 = MIDI 36), or transpose
  the pattern chosen by the knob `pattern`; a new key restarts, or carries on from the current step. Tempo is the host's; the start is
  the note, not the song position. A step with slide holds its gate and the next note glides. What makes it the acid bassline's is a preset.
- Voices (menu "Mono" / "Poly 4" in the top bar, stored in the patch as `play`):
  - Mono: the last key wins. A key pressed while another is down slides on with the envelopes running, or restarts them, as you choose
    (`restart`). Letting go of it returns to the key still held, never with a new start. No effect on a control board that plays patterns.
  - Poly 2/4/8: every key gets its own copy of the whole patch. Resistors, capacitors, transistors and tuning differ from voice to voice by
    up to the set amounts; another `seed` = other parts. Mono plays the printed values. When no voice is free, the oldest key loses its own.
  - For both, off unless switched on: "Parts make their own noise" (thermal and shot noise of every part, op-amps by their data sheets; within a third of ngspice's noise
    analysis in 23 circuits, most within 10 %) and "slow drift" (each transistor's temperature wanders a little, over some 15 s). On in the three Jupiter-8 patches.
    `../circuit_engine/src/circuit/bank/life.rs` says what is left out. It costs up to a third more CPU.
  - Sequencer in poly: every key held plays its own pattern (or transposition). Set to carry on, all voices share one position: a key
    pressed later joins with the next step. The window shows the voice that started last.
- Folders: presets and blocks lie in folders in their menus (`FOLDERS`, `BLOCK_FOLDERS` in `src/doc.rs`; a test checks that nothing is
  left out). Your own patches: "Save as..." with `Folder/Name` puts one in a folder, a real folder inside `~/.local/share/circuit-patcher/patches`.
- Module presets ("v" on a block): one block's knobs, parts and patterns. Factory `modules/*.json`, yours
  `~/.local/share/circuit-patcher/modules/<kind>/*.json`. A patch file is the master preset: `"load": "<module name>"` on a block fetches
  one (the block's own knobs win). Saved patches and projects hold full copies, so changing a module never changes an old song.
  The fuzz has its versions of 1969, 1973 (two) and 1991 there: same wiring, 20 to 30 other part values, set equally loud.
- Portamento is on the `keys` block (its description says how `glide`, `shape` and `always` work).
- `editor.rs`: the window around it, the list view, undo. Every edit goes through `commit`: build a new engine, refuse it if it cannot play, hand it over
  through a triple buffer. Moving blocks around never touches the audio side.
- Automation: right-click a knob, a cable's knob or a block's title: "Automate". The host sees 64 fixed macros (a plugin cannot add parameters while it runs) and the volume; a macro's
  name stays "Macro 7", but its value text says what it turns and how far ("flt cutoff: 220.0000"), and the host accepts typed values in the knob's own unit. Controller pages of eight.
- Size: the "100 %" menu, 75 to 250 %, remembered for all projects in `scale.txt` in the data folder. 100 % means the same on every screen: the
  system's own scaling is taken out again. All sizes are in pixels, because the host asks before that scaling is known. The window tests feed egui
  directly and never see that layer: after touching it, run `tests/window_test.c`.
- Framework: nice-plug and egui (versions pinned in `Cargo.toml`; Rust 1.95, which rustup fetches by itself). `look` in `editor.rs` holds our own
  measures and `value::menu` our way of closing menus, because egui changes its defaults between versions.
- Quality: Normal runs at 176.4 kHz or more inside (4x at 44.1/48 kHz), Draft at half of that, "HQ offline" (`Quality::High`, "High" below) at double. "Render HQ" switches to
  High while the host renders to a file and then shows the oversampling really used. The plugin only learns of a render when the host
  restarts it for that; not yet confirmed in Bitwig. Against High, on a held note: Draft 1-3 % off, Normal 0.3-1.2 %, except
  "Growler feedback": it is chaotic, so every quality gives a different take.
- Hints: coloured zones on a drawing say what an area does, show its times and offer part changes to try. Every offer and time is
  measured on the circuit by the tests named `what_..._hints_promise_is_true`; a new one without a line there fails the test.

## Known limits
- Sleep: a team of up to four voices stops computing when no key is down, nothing comes in and three seconds have passed without anything to hear (steady hiss of tape and
  delay chips below -50 dB counts as nothing; it fades out). A key, a sound or a knob that moves wakes it. An open drawing keeps it awake. `Nap` in `../circuit_engine/src/poly.rs`.
- "On" at the top left, or the host's bypass: nothing is computed; the effect passes the sound on unchanged and equally late, the instrument is silent. Coming back it starts without old echoes.
- CPU, factory presets with their saved knobs at 48 kHz, 256-sample blocks, average share of the time available (2026-12-24, 9900X, machine
  busy, `cargo run --release --example bench_presets`; that also prints the slowest blocks, often 1.3 to 2 times the average). In
  brackets: before the circuits were frozen (`../circuit_engine/src/circuit/bank/freeze.rs`):

  | preset | Draft | Normal | High | Draft, 8 voices, two cores |
  |---|---|---|---|---|
  | Growler acid | 5 % | 9 % | 17 % | 20 % |
  | Shared-current filter (all three) | 9 % | 11 % | 14 % | 36 % |
  | Cross modulation | 5 % | 10 % | 19 % | 22 % |
  | Growler feedback | 14 % | 24 % | 44 % | 60 % |
  | Acid Bassline filter, part by part | 6 % (12) | 11 % (22) | 21 % (43) | 21 % (28) |
  | Growler filter, part by part | 6 % (17) | 11 % (32) | 20 % (58) | 13 % (40) |
  | Chip Oscillator, part by part | 9 % (12) | 17 % (22) | 34 % (43) | 35 % (35) |
  | Gritty Twin filters, part by part | 11 % | 24 % | 26 % | 22 % |
  | Buzzy Filter, part by part | 9 % | 16 % | 29 % | 17 % |
  | Effect: echo with one delay chip | 4 % | 7 % | 14 % | 14 % |
  | Effect: echo with two delay chips | 14 % | 22 % | 42 % | 39 % |
  | Effect: studio delay with five chips | 27 % | 52 % | 90 % | 53 % |
  | Effect: tape echo with three heads, with its chorus on or off | 34 % | 66 % | 131 % | 70 % |
  | Acid sequencer with a tape echo | 48 % | 92 % | 179 % | 98 % |
  | Acid sequencer with a studio delay | 41 % | 78 % | 141 % | 83 % |
  | Acid sequencer with a long echo | 30 % | 53 % | 99 % | 69 % |
  | Three resonators, part by part | 20 % | 39 % | 70 % | 46 % |
  | Low-pass gate, part by part | 9 % | 17 % | 29 % | 33 % |
  | Ring modulator, part by part | 8 % | 15 % | 31 % | 21 % |
  | West Coast folder, part by part | 7 % | 15 % | 27 % | 25 % |
  | VCO-555 oscillator, part by part | 19 % | 32 % | 53 % | 57 % |
  | Prism oscillator, part by part | 16 % | 29 % | 48 % | 48 % |
  | Paired Ladder, part by part | 13 % (19) | 25 % (36) | 48 % (69) | 44 % (59) |
  | Classic Ladder, part by part | 9 % | 18 % | 33 % | 28 % |
  | Silky Brass filter, part by part | 6 % | 12 % | 22 % | 21 % |
  | Vactrol filter, part by part | 4 % | 9 % | 17 % | 18 % |
  | Diode Chain filter, part by part | 7 % | 14 % | 25 % | 23 % |
  | Wavefolder, part by part | 11 % | 21 % | 38 % | 35 % |
  | Monotropa, part by part | 7 % | 12 % | 22 % | 27 % |
  | Gritty Multimode, part by part | 9 % | 16 % | 29 % | 23 % |
  | Punchy Mono filter, part by part | 7 % | 12 % | 21 % | 17 % |
  | Chip Filter, part by part | 8 % | 16 % | 30 % | 21 % |
  | Jupiter-8 filter, part by part (opens with 8 voices, noise and drift on) | 27 % | 53 % | 106 % | 35 % |
  | Jupiter-8 voice, part by part (opens with 8 voices, noise and drift on) | 41 % | 80 % | 164 % | 64 % |
  | Jupiter-8 sync and cross-modulation (opens with 8 voices, noise and drift on) | 43 % | 83 % | 165 % | 70 % |
  | Metalizer, part by part | 12 % | 23 % | 40 % | 56 % |
  | Precision ADSR, part by part (with the Chip filter) | 11 % | 21 % | 40 % | 28 % |
  | Bass++ drum, part by part | 12 % | 22 % | 37 % | 21 % |
  | Acid Bassline with sequencer | 15 % (24) | 27 % (46) | 49 % (82) | 30 % (54) |
  | Acid Bassline, the whole sound board | 17 % (27) | 30 % (49) | 52 % (86) | 44 % (69) |

  The three Jupiter-8 rows are from 2026-12-26, after the solver's stopping rule was loosened from 1e-5 to 1e-4 V (`TOL` in `../circuit_engine/src/circuit/mod.rs`,
  with what that costs in accuracy); the others are older and should be a little lower now. Slowest blocks with eight voices: 93, 98 and 45 %.

  Eight voices of the whole acid bassline board still had single blocks at 82 %, so they can crackle while other programs use the processor.
- CPU, whole Paired Ladder patch at full resonance, one voice, slowest block: Draft 52 % at cutoff 0.7, 87 % at 0.85, 152 % at 1; Normal 81, 130 and
  342 %. Above 100 % the host drops sound; the status bar shows the load. The whistle there is 15-24 kHz, where it also takes over the
  output amplifier, so the audible part really does get quiet. The patch opens in Draft.
- Diode Chain with its original R18 (3.9k, offered as a hint): the last part of the resonance knob whistles at 12-28 kHz and costs several whole cores,
  so the host drops the sound. That is why R18 is 27k here.
- Gritty Multimode near its original R17 (offered as a hint): wide open it whistles above 25 kHz and costs up to three cores. R17 is 15k here.
- Bass++ drum: with fast notes one voice takes about 40 % of a core in Draft and 75 % in Normal up to pitch 0.6. At the very top of the pitch knob it takes more than a whole core and
  the host drops sound. Eight voices had single blocks above 100 %. The keys move its pitch in even steps of Hz, so it does not play in tune, like the original.
- The acid bassline board opens in Draft. Played live, the accent switches on above velocity 0.78 (about 99 of 127): knob `accent_at` on the
  control board.
- A key without a pattern is silent. With swing, a pattern with an odd number of steps does not keep the beat.
- No mod wheel yet. Schematics can be viewed and re-valued, not rewired. The drawn view has no zoom, and blocks cannot be renamed.
- Editing the patch does not mark the host project as changed; save the project yourself.
- `clap-validator`, release build: 69 pass, 12 skipped, none fail. `pluginval` on the VST3: level 10 without its window test, level 5 with it.
- The VST3 of version 0.1 was made in another way and had other identifiers: hosts see this one as a different plugin. CLAP projects are not affected.
