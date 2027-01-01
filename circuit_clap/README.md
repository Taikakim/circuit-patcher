# Circuit Patcher (`circuit_clap`)
A CLAP synth, mono or with 2, 4 or 8 voices, whose blocks and cables can be changed while it plays. Sound: `../circuit_engine`. Owner: SENDAI.
The older fixed-voice `boomstar_clap` (repo `audio-tools-avp`) is separate and unchanged.

    cargo test                                   # audio side, and the window driven without a display
    PATCHER_SHOT=/some/dir cargo test --lib      # also paints the window to .ppm files
    cargo xtask bundle circuit_clap --release && cp target/bundled/circuit_clap.clap ~/.clap/.new && mv ~/.clap/.new ~/.clap/circuit_clap.clap   # mv: safe while a host has it open

- Two plugins in one file: **Circuit Patcher** (instrument) and **Circuit Patcher FX** (effect; `Machine<true>` in `lib.rs`). The effect's sound reaches the patch through the
  block `input` (mono: left and right are averaged), whose knob says how many volts full scale stands for. Presets "Effect: ..." use it; in the instrument they are silent.
  Latency 47 samples (instrument 24), the same live and while rendering; none where neither oversamples. `cargo run --release --example levels` shows how loud every preset is.
- The bar at the bottom explains whatever the mouse is on: knobs (value, range, macro, part and what it does), jacks, cables, buttons, and parts in the drawings (`help.rs`; use `.tip(title, text)` for anything new). Every knob needs an `about` text next to it in its JSON file, short enough for two rows; a test checks that. Numbers in those texts were measured on the circuits.
- `doc.rs`: what is stored (patch, macro targets, quality). User patches: `~/.local/share/circuit-patcher/patches/*.json`.
- `player.rs`: the audio side. No locks, no allocation.
- `canvas.rs`: the drawn patch. Drag titles, drag cables from jack to jack, pull a plug out of an input to move or drop it;
  each cable has a small amount knob. Knobs: drag up/down, Shift = fine, double-click = default, right-click = macro,
  Ctrl-click = type the value (`value.rs`; also on cable amounts, the sliders of the list, tolerances and volume; "1.2k", "3 ms" and "0,5" are understood,
  Enter or a click elsewhere takes it, Escape does not).
- `schematic.rs`: "open" on a block shows its schematic with live voltages, currents and a waveform, and lets you change parts
  (stored in the patch as `bom`, undoable). Drawn so far: `tubebox` (tube box, four pages; tubes are the kinds `triode` and `pentode`), `synthex_vcf` (Synthex filter, five pages), `acid_filter` (TB-303 filter), `acid_bassline` (the whole TB-303 sound board, four
  pages), `chip_vco` (oscillator module with its AS3340 chip, three pages; factory patch "Digisound 80 oscillator, part by part"), `ladder` (classic transistor ladder), `brass_filter` (brassy filter; the inside of its chip is partly guessed), `vactrol_vcf` (light-controlled filter; three pages each), `diode_chain` (multimode filter with a chain of diodes, three pages), `gritty_multi` (MS-20 filter with an LM13700, three pages), `gritty_twin` (a high-pass and a low-pass in a row, with the inside of their chips, three pages), `tapeecho` (tape echo with three heads, seven pages), `echo3205` (echo with one bucket brigade chip, two pages), `echo3005` (echo with two of them, compander, four-stage filters and an LFO, five pages), `rackdelay` (Yamaha E1010, five delay chips, nine pages; factory patches "Effect: Yamaha E1010 delay", "TB-303 sequencer with the E1010 delay"), `buzzy_filter` (after Haible: CMOS inverters as amplifiers, with a distortion stage, three pages; private use only), `resonators` (three vactrol band-passes with an LFO, five pages; private use only), `lowpass_gate` (low-pass gate with the inside of its vactrols, four pages; non-commercial use only), `basspp` (Bass++ drum voice, four pages), `fuzz4`, `filtdist` (two pages each) and `opdist` (one page; distortion pedals), `wavefolder` and `monotropa` (feedback equalizer; two pages each), `punchy_filter` (four pages) and `chip_vcf` (five pages; both with a 3320 chip), `metalizer` (folder), `precision_adsr` (envelope; three pages each), `trisine` (triangle to sine, two pages), `ringmod` (ring modulator with the inside of its MC1496, three pages; factory patch "Ring modulator, part by part"), `west_folder` (Buchla 259 folder, two pages; factory patch "Buchla 259 folder, part by part"), `vco555` (VCO-555 oscillator, four pages, NOT PUBLISHED), `jp8_vcf` and `jp8_vco` (one voice of a polysynth of 1981: mixer, high-pass, filter and volume; both oscillators with cross-modulation, sync and pulse width, ten pagess; factory patches "Jupiter-8 voice, part by part", "Jupiter-8 sync and cross-modulation", "Jupiter-8 filter, part by part"), `sh101_vco`, `sh101_env`, `sh101_lfo` and `sh101_vcf` (one mono synth of 1982: oscillator, pulse width and sub-oscillator, five pages; envelope, three pages; slow oscillator with random steps and noise, five pages; mixer, filter and volume, with a filter FM slider from a well-known modification, seven pagess; factory patches "SH-101 voice, part by part", "SH-101 with the Nova filter FM, part by part"), `prism` (Prism triangle oscillator, four pages; factory patch "Prism oscillator, part by part"), `paired_ladder` (ARP 2600 low-pass filter, three pages) and `growler_parts` (three pages, the insides of its two op-amps among them; factory patch "Polivoks filter, part by part"). A drawing is a data file (`drawings/<kind>.json`, a list of pages; the same name on two pages is a connection); a test checks
  that it connects exactly what the parts list connects. `drawings/acid_bassline.py`, `tubebox.py`, `synthex_vcf.py`, `vintage_vca.py` (one page), `arp2600_vca.py` (four pages), `arp2600_vco.py` (six pages), `arp2600_env.py` (four pages; factory patch "ARP 2600 voice with its own envelopes, part by part"), `jp4_vco.py` (five pages), `tube_vco.py`, `tube_vcf.py` and `tube_vca.py` (three pages each), `paired_ladder.py`, `growler_parts.py`, `growler_euro.py` (four pages), `chip_vco.py`, `ladder.py`, `brass_filter.py`, `vactrol_vcf.py`, `diode_chain.py`, `wavefolder.py`, `monotropa.py`, `gritty_multi.py`, `basspp.py`, `fuzz4.py`, `opdist.py`, `filtdist.py`, `punchy_filter.py`, `chip_vcf.py`, `metalizer.py`, `precision_adsr.py`, `prism.py`, `west_folder.py`, `ringmod.py`, `gritty_twin.py`, `lowpass_gate.py`, `resonators.py`, `buzzy_filter.py`, `tapeecho.py`, `rackdelay.py`, `echo3205.py`, `echo3005.py`, `sh101_vcf.py`, `sh101_vco.py`, `jp8_vcf.py`, `jp8_vco.py`, `vco555.py` and `trisine.py` write the `.json` files
  (shared code in `page.py`, for the 3320 filters also `chip3320.py`): edit the script, not the file.
- `sequencer.rs`: "open" on a control board. Block `control` (`../circuit_engine/src/blocks/control.rs`) is universal: it turns keys into
  pitch, gate, accent, velocity and a free `lane` value per step. Keys play live, pick a pattern (first key C1 = MIDI 36), or transpose
  the pattern chosen by the knob `pattern`; a new key restarts, or carries on from the current step. Tempo is the host's; the start is
  the note, not the song position. A step with slide holds its gate and the next note glides. What makes it the TB-303's is a preset.
- Voices (menu "Mono" / "Poly 4" in the top bar, stored in the patch as `play`):
  - Mono: the last key wins. A key pressed while another is down slides on with the envelopes running, or restarts them, as you choose
    (`restart`). Letting go of it returns to the key still held, never with a new start. No effect on a control board that plays patterns.
  - Poly 2/4/8: every key gets its own copy of the whole patch. Resistors, capacitors, transistors and tuning differ from voice to voice by
    up to the set amounts; another `seed` = other parts. Oscillators are then tuned voice by voice as their builder would, with the parts marked `trim` in their parts list
    (`cargo run --release --example voice_pitch` in `circuit_engine` shows the result, `voice_cutoff` how far filters stand apart). Filters are not trimmed. Mono plays the printed values. When no voice is free, the oldest key loses its own.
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
- Swapping ("v" on a block, "Swap for"): another filter for a filter, another envelope for an envelope, and so on for oscillators, amplifiers, wavefolders,
  distortions and echoes (`src/swap.rs`). Settings are carried over by what they do: cutoff in Hz, resonance by the height of its peak, control cables by
  octaves per volt, times in seconds, sounds by loudness. Cables without a jack of their own share one or are unplugged, and a line above the patch says so. A filter
  with an amplifier inside (SH-101, Jupiter-8) takes over the plain amplifier behind it, or gets one when it goes. Which jacks and knobs correspond is in `swap/roles.json`,
  written by hand; what every knob does is in `swap/measured.json`, measured on the circuits: `cargo run --release --example measure_swap` (about 90 s). Run it after changing
  a circuit in there, and add a new circuit to `roles.json`. Tests: `tests/swap.rs`.
- Portamento is on the `keys` block (its description says how `glide`, `shape` and `always` work).
- `editor.rs`: the window around it, the list view, undo. Every edit goes through `commit`: build a new engine, refuse it if it cannot play, hand it over
  through a triple buffer. Moving blocks around never touches the audio side.
- Automation: the host sees 128 fixed macros (a plugin cannot add parameters while it runs) and the volume. Every knob gets one by itself, and with it its name: those of a patch when it is opened, those of a block when it is added, cables and older projects' knobs when they are first turned. When none is free, a knob works but the host does not see it. By hand: right-click a knob, a cable's knob or a block's title. A macro
  is called after what it turns ("flt cutoff"), and the host is told when that changes; a free one is "Macro 7". The host accepts typed values in the knob's own unit. Controller pages of eight.
  When another patch brings other names the CLAP restarts itself for a moment, because Bitwig otherwise keeps the old ones (test: `tests/names.c`).
  In CLAP the same menu then also shows the host's own entries for that knob (test: `tests/host_menu.c`).
- Modulation (CLAP): a knob shows its own position; the yellow sector is where the host's modulators have taken it in the last seconds, the thin line where it is.
  In VST3 a host sends only the sum, so there the knob itself moves.
  Every macro can also be modulated for single notes (Bitwig: a modulator set to per voice). Such an offset counts from the knob's own position and replaces the modulation of all
  notes while that note sounds, its release included; the knob then shows a line for every voice. A voice that is taken or has died away is reported to the host. With one voice
  (mono) the note that sounds decides. Tests: `tests/player.rs`, and `tests/note_modulation.c`, a host that plays the built plugin. Eight notes modulated one by one cost the same as all
  modulated together (`MOVE=each` and `MOVE=all` in `examples/bench_presets.rs`).
- Stereo copies (voices menu): 2 or 4 circuits for every voice, from left to right, `play.copies` and `play.width` in the patch. The spread knob beside the copies' tabs is `play.width`; it glides and can be automated (`Target::Spread`). In the effect version each copy hears the side it
  stands on. A tab per copy shows the same patch with that copy's settings; stored is only how far each is from copy 1 (`apart`, in knob travel), so turning or automating copy 1
  moves all. Grey lines on a knob are the other copies. `play.rendering` = other numbers of voices and copies while the host writes a file, on up to eight threads.
  Copies are lanes of the same solver: four RE-501s cost about twice one. Average / 99 % of blocks at 48 kHz, 1, 2 and 4 copies: RE-501 in Draft 35/53, 49/70, 73/103 %, in Normal 69/104,
  95/137, 138/197 %; Memory Man in Normal 22/40, 45/68, 79/111 % (`COPIES=2` with `examples/bench_presets.rs`).
- Voice spread (`play.fan`, `Target::Fan`): several voices without copies stand apart, 0 = mono and the default. Each new note takes the voice unused for longest, and neighbours stand on
  opposite sides (`seat` in `poly.rs`), so arpeggios jump about and chords stay balanced. A voice at the far side is as loud there as in the middle.
- An effect without a keys block always has one voice: more would hear the same input and only add level and noise.
- Way out: untouched up to full scale, bent softly above, never past +6 dB (`ceiling` in `lib.rs`). A circuit that feeds itself may be far louder than its input: the RE-501 with all heads
  howls from an intensity of about 0.7, some 20 dB above full scale, and only hiss is needed to start it.
- Hiss: the RE-501's knob `hiss` scales its tape, its chorus chip and the noise of all its other parts; 0, the default, is silence, 1 the machine as estimated: the hiss of the tape from its data sheet plus 6 dB for the narrow track. Until 2026-12-27 it was 8 dB louder.
- Tape (`tape.rs`): `3 heads` is the RE-501's, `free heads` the one of `tapedeck` and `tapeloop`, with six stocks and movable heads. Checks: `loud_treble_has_its_own_ceiling` (data sheet), `hiss_of_the_tapes`, `tapes_and_places`, `uneven_tape`; `cargo test --release --lib cost -- --ignored --nocapture` for the load.
  Any circuit with a knob of that name does the same (`Circuit::calm`).
- Size: the "100 %" menu, 75 to 250 %, remembered for all projects in `scale.txt` in the data folder. 100 % means the same on every screen: the
  system's own scaling is taken out again. All sizes are in pixels, because the host asks before that scaling is known. The window tests feed egui
  directly and never see that layer: after touching it, run `tests/window_test.c`.
- Framework: nice-plug and egui (versions pinned in `Cargo.toml`; Rust 1.95, which rustup fetches by itself). `look` in `editor.rs` holds our own
  measures and `value::menu` our way of closing menus, because egui changes its defaults between versions.
- Quality: Normal runs at 176.4 kHz or more inside (4x at 44.1/48 kHz), Draft at half of that, "HQ offline" (`Quality::High`, "High" below) at double. "Render HQ" switches to
  High while the host renders to a file and then shows the oversampling really used. The plugin only learns of a render when the host
  restarts it for that; not yet confirmed in Bitwig. Against High, on a held note: Draft 1-3 % off, Normal 0.3-1.2 %, except
  "Polivoks feedback": it is chaotic, so every quality gives a different take.
- Three models of a circuit (`../circuit_engine/src/blocks/stage.rs`; so far `jp8_vcf`, `sh101_vcf`, `vintage_vca`; and as Draft only `arp2600_vca`, `paired_ladder`, the ARP 2600 filter, and `sh101_lfo`): Draft plays `circuits/draft/<kind>.json`, where stages are
  curves whose numbers come from the part values and tolerances; Normal the parts list; HQ the parts list with the transistors inside the CA3080 and LM13700. A block falls back to Normal if a part was changed
  that its Draft does not know, and while its drawing is open. `../circuit_engine/tests/stages.rs` compares them bin by bin down to -80 dB, with modulation, changed parts and tolerances: compare that way,
  because levels and harmonics alone missed sidebands that were 50 dB wrong. Draft: 95 % of the bins within 0.5 dB down to -40 dB; at one resistor 5 % off it is up to 3 dB.
  HQ on a CA3080 or LM13700 filter near self-oscillation differs from Normal by several dB in single bins: that is the difference between the models.
- Hints: coloured zones on a drawing say what an area does, show its times and offer part changes to try. Every offer and time is
  measured on the circuit by the tests named `what_..._hints_promise_is_true`; a new one without a line there fails the test.

## Known limits
- Sleep: a team of up to four voices stops computing when no key is down, nothing comes in and three seconds have passed without anything to hear (steady hiss of tape and
  delay chips below -50 dB counts as nothing; it fades out). A key, a sound or a knob that moves wakes it. An open drawing keeps it awake. `Nap` in `../circuit_engine/src/poly.rs`.
- "On" at the top left, or the host's bypass: nothing is computed; the effect passes the sound on unchanged and equally late, the instrument is silent. Coming back it starts without old echoes.
- "Eight voices on one thread" (voices menu, `Play::one_thread`, off by default, needs AVX-512): eight voices as one group of eight lanes instead of two groups of four on two threads. Less CPU in all,
  but a block takes longer. Draft with 8 voices, average time per block, two threads / one (2026-12-29, 9900X in low-power mode, no host): Jupiter-8 voice 33 / 49 %, ARP 2600 voice 30 / 52, SH-101 voice 55 / 87,
  Polivoks acid 20 / 38. Version 0.2.3 and older cannot read a project in which it is on.

- CPU, factory presets with their saved knobs at 48 kHz, 256-sample blocks, average share of the time available (2026-12-24, 9900X, machine
  busy, `cargo run --release --example bench_presets`; that also prints the slowest blocks, often 1.3 to 2 times the average). In
  brackets: before the circuits were frozen (`../circuit_engine/src/circuit/bank/freeze.rs`):

  | preset | Draft | Normal | High | Draft, 8 voices, two cores |
  |---|---|---|---|---|
  | Polivoks acid | 5 % | 9 % | 17 % | 20 % |
  | Shared-current filter (all three) | 9 % | 11 % | 14 % | 36 % |
  | Cross modulation | 5 % | 10 % | 19 % | 22 % |
  | Polivoks feedback | 14 % | 24 % | 44 % | 60 % |
  | TB-303 filter, part by part | 6 % (12) | 11 % (22) | 21 % (43) | 21 % (28) |
  | Polivoks filter, part by part | 6 % (17) | 11 % (32) | 20 % (58) | 13 % (40) |
  | Digisound 80 oscillator, part by part | 9 % (12) | 17 % (22) | 34 % (43) | 35 % (35) |
  | Early MS-20 filters, part by part | 11 % | 24 % | 26 % | 22 % |
  | Wasp filter, part by part | 9 % | 16 % | 29 % | 17 % |
  | Effect: echo with one delay chip | 4 % | 7 % | 14 % | 14 % |
  | Effect: Deluxe Memory Man echo | 14 % | 22 % | 42 % | 39 % |
  | Effect: Yamaha E1010 delay | 27 % | 52 % | 90 % | 53 % |
  | Effect: RE-501 tape echo, with its chorus on or off | 34 % | 66 % | 131 % | 70 % |
  | TB-303 sequencer with the RE-501 echo | 48 % | 92 % | 179 % | 98 % |
  | TB-303 sequencer with the E1010 delay | 41 % | 78 % | 141 % | 83 % |
  | TB-303 sequencer with a long echo | 30 % | 53 % | 99 % | 69 % |
  | PS-3100 resonators, part by part | 20 % | 39 % | 70 % | 46 % |
  | Buchla 292 low-pass gate, part by part | 9 % | 17 % | 29 % | 33 % |
  | Ring modulator, part by part | 8 % | 15 % | 31 % | 21 % |
  | Buchla 259 folder, part by part | 7 % | 15 % | 27 % | 25 % |
  | VCO-555 oscillator, part by part | 19 % | 32 % | 53 % | 57 % |
  | Prism oscillator, part by part | 16 % | 29 % | 48 % | 48 % |
  | ARP 2600 filter, part by part | 13 % (19) | 25 % (36) | 48 % (69) | 44 % (59) |
  | Minimoog filter, part by part | 9 % | 18 % | 33 % | 28 % |
  | Yamaha CS filter, part by part | 6 % | 12 % | 22 % | 21 % |
  | Vactrol filter, part by part | 4 % | 9 % | 17 % | 18 % |
  | Steiner-Parker filter, part by part | 7 % | 14 % | 25 % | 23 % |
  | Wavefolder, part by part | 11 % | 21 % | 38 % | 35 % |
  | Monotropa, part by part | 7 % | 12 % | 22 % | 27 % |
  | MS-20 filter, part by part | 9 % | 16 % | 29 % | 23 % |
  | Pro-One filter, part by part | 7 % | 12 % | 21 % | 17 % |
  | Digisound 80 filter, part by part | 8 % | 16 % | 30 % | 21 % |
  | Jupiter-8 filter, part by part (opens with 8 voices, noise and drift on) | 5 % | 52 % | 217 % | 14 % |
  | Jupiter-8 voice, part by part (opens with 8 voices, noise and drift on) | 18 % | 75 % | 263 % | 45 % |
  | Jupiter-8 sync and cross-modulation (opens with 8 voices, noise and drift on) | 20 % | 76 % | 261 % | 50 % |
  | Metalizer, part by part | 12 % | 23 % | 40 % | 56 % |
  | Precision ADSR, part by part (with the Chip filter) | 11 % | 21 % | 40 % | 28 % |
  | Vintage VCA, part by part | 2 % | 7 % | 18 % | 5 % |
  | ARP 2600 amplifier, part by part | 4 % | 12 % | 24 % | 10 % |
  | ARP 2600 oscillator, part by part (no Draft model: cheap as it is) | 6 % | 11 % | 21 % | 21 % |
  | ARP 2600 voice, part by part (oscillator, filter, amplifier) | 13 % | 49 % | 90 % | 40 % |
  | ARP 2600 basic | 5 % | 23 % | 44 % | 15 % |
  | SH-101 voice, part by part | 25 % | 73 % | 157 % | 70 % |
  | Bass++ drum, part by part | 12 % | 22 % | 37 % | 21 % |
  | TB-303 with sequencer | 15 % (24) | 27 % (46) | 49 % (82) | 30 % (54) |
  | TB-303, the whole sound board | 17 % (27) | 30 % (49) | 52 % (86) | 44 % (69) |

  The ARP 2600 voice, ARP 2600 basic and SH-101 voice are from 2026-12-28, with the Drafts of the ARP 2600 filter and the SH-101 LFO (before: Draft 24, 12 and 37 %). Since then Draft
  also stops its passes at 3 mV instead of 0.1 mV (`TOL_DRAFT`; not for `basspp`, `prism` and `vco555`, where small errors add up over time).
  The three Jupiter-8 rows and the vintage VCA are from 2026-12-26, with their three models (Draft without: 26, 38, 40 and 3 %), and after the solver's stopping rule was loosened from 1e-5 to 1e-4 V (`TOL` in `../circuit_engine/src/circuit/mod.rs`,
  with what that costs in accuracy); the others are older and should be a little lower now. Slowest blocks with eight voices: 93, 98 and 45 %.

  Eight voices of the whole TB-303 board still had single blocks at 82 %, so they can crackle while other programs use the processor.
- CPU, whole ARP 2600 patch at full resonance, one voice, slowest block: Draft 52 % at cutoff 0.7, 87 % at 0.85, 152 % at 1; Normal 81, 130 and
  342 %. Above 100 % the host drops sound; the status bar shows the load. The whistle there is 15-24 kHz, where it also takes over the
  output amplifier, so the audible part really does get quiet. The patch opens in Draft.
- Steiner-Parker with its original R18 (3.9k, offered as a hint): the last part of the resonance knob whistles at 12-28 kHz and costs several whole cores,
  so the host drops the sound. That is why R18 is 27k here.
- MS-20 filter near its original R17 (offered as a hint): wide open it whistles above 25 kHz and costs up to three cores. R17 is 15k here.
- Bass++ drum: with fast notes one voice takes about 40 % of a core in Draft and 75 % in Normal up to pitch 0.6. At the very top of the pitch knob it takes more than a whole core and
  the host drops sound. Eight voices had single blocks above 100 %. The keys move its pitch in even steps of Hz, so it does not play in tune, like the original.
- The TB-303 board opens in Draft. Played live, the accent switches on above velocity 0.85 (from 108 of 127; many hosts draw notes at 100, which must not count): knob `accent_at` on the
  control board.
- A key without a pattern is silent. With swing, a pattern with an odd number of steps does not keep the beat.
- No mod wheel yet. Schematics can be viewed and re-valued, not rewired. The drawn view has no zoom, and blocks cannot be renamed.
- Editing the patch does not mark the host project as changed; save the project yourself.
- `clap-validator`, release build: 69 pass, 12 skipped, none fail. `pluginval` on the VST3: level 10 without its window test, level 5 with it.
- The VST3 of version 0.1 was made in another way and had other identifiers: hosts see this one as a different plugin. CLAP projects are not affected.
