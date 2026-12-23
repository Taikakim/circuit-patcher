# Circuit Patcher (`circuit_clap`)
A mono CLAP synth whose blocks and cables can be changed while it plays. Sound: `../circuit_engine`. Owner: SENDAI.
The older fixed-voice `../boomstar_clap` is separate and unchanged.

    cargo test                                   # audio side, and the window driven without a display
    PATCHER_SHOT=/some/dir cargo test --lib      # also paints the window to .ppm files
    cargo xtask bundle circuit_clap --release && cp target/bundled/circuit_clap.clap ~/.clap/

- `doc.rs`: what is stored (patch, macro targets, quality). User patches: `~/.local/share/circuit-patcher/patches/*.json`.
- `player.rs`: the audio side. No locks, no allocation.
- `editor.rs`: the window. Every edit goes through `commit`: build a new engine, refuse it if it cannot play, hand it over
  through a triple buffer. A drawn patch view should use the same `commit`.
- The host sees 16 fixed macros and the volume. A macro turns any knob or cable amount.
- Internal rate is at least 176.4 kHz (4x at 44.1/48 kHz); High quality doubles it.

## Known limits
- Mono, last note wins, held notes play legato. No mod wheel yet.
- Editing the patch does not mark the host project as changed; save the project yourself.
- `clap-validator` 0.4.1, release build: 32 pass, 8 skipped, 4 fail, all inside nih-plug and the same in `boomstar_clap`:
  `state-invalid-random` (aborts on random bytes as state: it allocates an unchecked length) and three state tests (no rescan
  request after a state load). In a debug build `process-varying-block-sizes` also aborts: over 512 events in one block makes
  nih-plug's event queue grow.
