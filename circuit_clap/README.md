# Circuit Patcher (`circuit_clap`)
A CLAP synth, mono or with 2, 4 or 8 voices, whose blocks and cables can be changed while it plays. Sound: `../circuit_engine`. Owner: SENDAI.
The older fixed-voice `boomstar_clap` (repo `audio-tools-avp`) is separate and unchanged.

    cargo test                                   # audio side, and the window driven without a display
    PATCHER_SHOT=/some/dir cargo test --lib      # also paints the window to .ppm files
    cargo xtask bundle circuit_clap --release && cp target/bundled/circuit_clap.clap ~/.clap/.new && mv ~/.clap/.new ~/.clap/circuit_clap.clap   # mv: safe while a host has it open

- `doc.rs`: what is stored (patch, macro targets, quality). User patches: `~/.local/share/circuit-patcher/patches/*.json`.
- `player.rs`: the audio side. No locks, no allocation.
- `canvas.rs`: the drawn patch. Drag titles, drag cables from jack to jack, pull a plug out of an input to move or drop it;
  each cable has a small amount knob. Knobs: drag up/down, Shift = fine, double-click = default, right-click = macro.
- `schematic.rs`: "open" on a block shows its schematic with live voltages, currents and a waveform, and lets you change parts
  (stored in the patch as `bom`, undoable). Drawn so far: `flt303` (TB-303 filter), `tb303` (the whole TB-303 sound board, four
  pages), `digisound80` (Digisound-80 oscillator with its AS3340 chip, three pages; factory patch "Digisound oscillator, part by part"), `arp4072` (ARP 2600 low-pass filter, three pages) and `polivoks_parts` (three pages, the insides of its two op-amps among them; factory patch "Polivoks filter, part by part"). A drawing is a data file (`drawings/<kind>.json`, a list of pages; the same name on two pages is a connection); a test checks
  that it connects exactly what the parts list connects. `drawings/tb303.py`, `arp4072.py`, `polivoks_parts.py` and `digisound80.py` write the `.json` files
  (shared code in `page.py`): edit the script, not the file.
- `sequencer.rs`: "open" on a control board. Block `control` (`../circuit_engine/src/blocks/control.rs`) is universal: it turns keys into
  pitch, gate, accent, velocity and a free `lane` value per step. Keys play live, pick a pattern (first key C1 = MIDI 36), or transpose
  the pattern chosen by the knob `pattern`; a new key restarts, or carries on from the current step. Tempo is the host's; the start is
  the note, not the song position. A step with slide holds its gate and the next note glides. What makes it a TB-303's is a preset.
- Voices (menu "Mono" / "Poly 4" in the top bar, stored in the patch as `play`):
  - Mono: the last key wins. A key pressed while another is down slides on with the envelopes running, or restarts them, as you choose
    (`restart`). Letting go of it returns to the key still held, never with a new start. No effect on a control board that plays patterns.
  - Poly 2/4/8: every key gets its own copy of the whole patch. Resistors, capacitors, transistors and tuning differ from voice to voice by
    up to the set amounts; another `seed` = other parts. Mono plays the printed values. When no voice is free, the oldest key loses its own.
  - Sequencer in poly: every key held plays its own pattern (or transposition). Set to carry on, all voices share one position: a key
    pressed later joins with the next step. The window shows the voice that started last.
- Module presets ("v" on a block): one block's knobs, parts and patterns. Factory `modules/*.json`, yours
  `~/.local/share/circuit-patcher/modules/<kind>/*.json`. A patch file is the master preset: `"load": "<module name>"` on a block fetches
  one (the block's own knobs win). Saved patches and projects hold full copies, so changing a module never changes an old song.
- Portamento is on the `keys` block (its description says how `glide`, `shape` and `always` work).
- `editor.rs`: the window around it, the list view, undo. Every edit goes through `commit`: build a new engine, refuse it if it cannot play, hand it over
  through a triple buffer. Moving blocks around never touches the audio side.
- The host sees 16 fixed macros and the volume. A macro turns any knob or cable amount.
- Quality: Normal runs at 176.4 kHz or more inside (4x at 44.1/48 kHz), Draft at half of that, High at double. "Render high" switches to
  High while the host renders to a file and then shows the oversampling really used. The plugin only learns of a render when the host
  restarts it for that; not yet confirmed in Bitwig. Against High, on a held note: Draft 1-3 % off, Normal 0.3-1.2 %, except
  "Polivoks feedback": it is chaotic, so every quality gives a different take.
- Hints: coloured zones on a drawing say what an area does, show its times and offer part changes to try. Every offer and time is
  measured on the circuit by the tests `what_the_hints_promise_is_true` and `what_the_arp_hints_promise_is_true`; a new one without a line there fails the test.

## Known limits
- CPU, factory presets with their saved knobs at 48 kHz, 256-sample blocks, average share of the time available (2026-12-24, 9900X, machine
  busy, `cargo run --release --example bench_presets`; that also prints the slowest blocks, often 1.3 to 2 times the average):

  | preset | Draft | Normal | High | Draft, 8 voices, two cores |
  |---|---|---|---|---|
  | Polivoks acid | 5 % | 9 % | 17 % | 20 % |
  | Cross modulation | 5 % | 10 % | 19 % | 22 % |
  | Polivoks feedback | 14 % | 24 % | 44 % | 60 % |
  | TB-303 filter, part by part | 12 % | 22 % | 43 % | 28 % |
  | Digisound oscillator, part by part | 12 % | 22 % | 43 % | 35 % |
  | Polivoks filter, part by part | 17 % | 32 % | 58 % | 40 % |
  | ARP 2600 filter, part by part | 19 % | 36 % | 69 % | 59 % |
  | TB-303 with sequencer | 24 % | 46 % | 82 % | 54 % |
  | TB-303, the whole sound board | 27 % | 49 % | 86 % | 69 % |
- CPU by voices, whole TB-303 board in Draft at 48 kHz, 256-sample blocks, share of the time available, busy machine (2026-12-24,
  `cargo run --release --example bench_poly` in `../circuit_engine`): 1: 32 %, 2: 46 %, 4: 63 %, 8: 75 % on two cores. The slowest single
  blocks took 73, 85, 118 and 132 % there, so 4 and 8 voices can crackle while other programs use the processor. Different tolerances
  cost nothing; different notes do (all voices wait for the slowest). Normal quality costs about twice as much.
- CPU, whole ARP 2600 patch, one voice at 48 kHz, slowest 256-sample block over a decaying note (2026-12-24, 9900X, machine busy). Draft: 27-47 % up to
  resonance 0.8 or cutoff 0.3, 81 % at cutoff 0.7 with full resonance, 137 % at 0.85, 213 % at 1. Normal: 52-91 % up to resonance 0.8, above 100 %
  from cutoff 0.7 with resonance 0.9. Above 100 % the host drops sound; the status bar shows the load. The whistle there is 15-24 kHz, where it also
  takes over the output amplifier, so the audible part really does get quiet (a run at 1.5 MHz does the same). The patch opens in Draft.
- CPU, one voice, older solver: "TB-303, the whole sound board" at 48 kHz: Draft 45 %, Normal 86 %, High 138 % of one core (2026-12-24, very busy machine;
  Normal was 65 % on a quieter one). It opens in Draft. Played live, the accent switches on above
  velocity 0.78 (about 99 of 127): knob `accent_at` on the control board.
- A key without a pattern is silent. With swing, a pattern with an odd number of steps does not keep the beat.
- No mod wheel yet. Schematics can be viewed and re-valued, not rewired. The drawn view has no zoom, and blocks cannot be renamed.
- Editing the patch does not mark the host project as changed; save the project yourself.
- `clap-validator` 0.4.1, release build: 32 pass, 8 skipped, 4 fail, all inside nih-plug and the same in `boomstar_clap`:
  `state-invalid-random` (aborts on random bytes as state: it allocates an unchecked length) and three state tests (no rescan
  request after a state load). In a debug build `process-varying-block-sizes` also aborts: over 512 events in one block makes
  nih-plug's event queue grow.
