# Circuit Patcher (`circuit_clap`)
A mono CLAP synth whose blocks and cables can be changed while it plays. Sound: `../circuit_engine`. Owner: SENDAI.
The older fixed-voice `../boomstar_clap` is separate and unchanged.

    cargo test                                   # audio side, and the window driven without a display
    PATCHER_SHOT=/some/dir cargo test --lib      # also paints the window to .ppm files
    cargo xtask bundle circuit_clap --release && cp target/bundled/circuit_clap.clap ~/.clap/.new && mv ~/.clap/.new ~/.clap/circuit_clap.clap   # mv: safe while a host has it open

- `doc.rs`: what is stored (patch, macro targets, quality). User patches: `~/.local/share/circuit-patcher/patches/*.json`.
- `player.rs`: the audio side. No locks, no allocation.
- `canvas.rs`: the drawn patch. Drag titles, drag cables from jack to jack, pull a plug out of an input to move or drop it;
  each cable has a small amount knob. Knobs: drag up/down, Shift = fine, double-click = default, right-click = macro.
- `schematic.rs`: "open" on a block shows its schematic with live voltages, currents and a waveform, and lets you change parts
  (stored in the patch as `bom`, undoable). Drawn so far: `flt303` (TB-303 filter) and `tb303` (the whole TB-303 sound board, four
  pages). A drawing is a data file (`drawings/<kind>.json`, a list of pages; the same name on two pages is a connection); a test checks
  that it connects exactly what the parts list connects. `drawings/tb303.py` writes `tb303.json`: edit the script, not the file.
- `sequencer.rs`: "open" on a control board. Block `control` (`../circuit_engine/src/blocks/control.rs`) is universal: it turns keys into
  pitch, gate, accent, velocity and a free `lane` value per step. Keys play live, pick a pattern (first key C1 = MIDI 36), or transpose
  the pattern chosen by the knob `pattern`; a new key restarts, or carries on from the current step. Tempo is the host's; the start is
  the note, not the song position. A step with slide holds its gate and the next note glides. What makes it a TB-303's is a preset.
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
  measured on the circuit by the test `what_the_hints_promise_is_true`; a new one without a line there fails the test.

## Known limits
- CPU of "TB-303, the whole sound board" at 48 kHz: Draft 45 %, Normal 86 %, High 138 % of one core (2026-12-24, very busy machine;
  Normal was 65 % on a quieter one). It opens in Draft. Played live, the accent switches on above
  velocity 0.78 (about 99 of 127): knob `accent_at` on the control board.
- A key without a pattern is silent. With swing, a pattern with an odd number of steps does not keep the beat.
- Mono, last note wins, held notes play legato. No mod wheel yet. Schematics can be viewed and re-valued, not rewired; `polivoks_parts` has no drawing yet. The drawn view has no zoom, and blocks cannot be renamed.
- Editing the patch does not mark the host project as changed; save the project yourself.
- `clap-validator` 0.4.1, release build: 32 pass, 8 skipped, 4 fail, all inside nih-plug and the same in `boomstar_clap`:
  `state-invalid-random` (aborts on random bytes as state: it allocates an unchecked length) and three state tests (no rescan
  request after a state load). In a debug build `process-varying-block-sizes` also aborts: over 512 events in one block makes
  nih-plug's event queue grow.
