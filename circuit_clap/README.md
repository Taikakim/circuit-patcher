# Circuit Patcher (`circuit_clap`)
A mono CLAP synth whose blocks and cables can be changed while it plays. Sound: `../circuit_engine`. Owner: SENDAI.
The older fixed-voice `../boomstar_clap` is separate and unchanged.

    cargo test                                   # audio side, and the window driven without a display
    PATCHER_SHOT=/some/dir cargo test --lib      # also paints the window to .ppm files
    cargo xtask bundle circuit_clap --release && cp target/bundled/circuit_clap.clap ~/.clap/

- `doc.rs`: what is stored (patch, macro targets, quality). User patches: `~/.local/share/circuit-patcher/patches/*.json`.
- `player.rs`: the audio side. No locks, no allocation.
- `canvas.rs`: the drawn patch. Drag titles, drag cables from jack to jack, pull a plug out of an input to move or drop it;
  each cable has a small amount knob. Knobs: drag up/down, Shift = fine, double-click = default, right-click = macro.
- `schematic.rs`: "open" on a block shows its schematic with live voltages, currents and a waveform, and lets you change parts
  (stored in the patch as `bom`, undoable). Drawn so far: `flt303` (TB-303 filter) and `tb303` (the whole TB-303 sound board, four
  pages). A drawing is a data file (`drawings/<kind>.json`, a list of pages; the same name on two pages is a connection); a test checks
  that it connects exactly what the parts list connects. `drawings/tb303.py` writes `tb303.json`: edit the script, not the file.
- Portamento is on the `keys` block (its description says how `glide`, `shape` and `always` work).
- `editor.rs`: the window around it, the list view, undo. Every edit goes through `commit`: build a new engine, refuse it if it cannot play, hand it over
  through a triple buffer. Moving blocks around never touches the audio side.
- The host sees 16 fixed macros and the volume. A macro turns any knob or cable amount.
- Internal rate is at least 176.4 kHz (4x at 44.1/48 kHz); High quality doubles it.

## Known limits
- "TB-303, the whole sound board" takes about 65 % of one core at 48 kHz and 118 % with High quality (2026-12-23, busy machine), so
  High quality is only for export with that patch. The accent switches on above velocity 0.78 (about 99 of 127).
- Mono, last note wins, held notes play legato. No mod wheel yet. Schematics can be viewed and re-valued, not rewired; `polivoks_parts` has no drawing yet. The drawn view has no zoom, and blocks cannot be renamed.
- Editing the patch does not mark the host project as changed; save the project yourself.
- `clap-validator` 0.4.1, release build: 32 pass, 8 skipped, 4 fail, all inside nih-plug and the same in `boomstar_clap`:
  `state-invalid-random` (aborts on random bytes as state: it allocates an unchecked length) and three state tests (no rescan
  request after a state load). In a debug build `process-varying-block-sizes` also aborts: over 512 events in one block makes
  nih-plug's event queue grow.
