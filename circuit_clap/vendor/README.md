# baseview 0.4.2 with two fixes

[baseview](https://github.com/RustAudio/baseview) opens the plugin's window (MIT or Apache 2.0, both texts are in the folder). Published version
0.4.2, unchanged except `present.rs` and `window_thread.rs` in `src/platform/x11`.

**1. Empty window:** on Linux the first window after loading the plugin often stayed empty (transparent) until it was closed and opened again. baseview
asks X11 to say when the next frame is due, and could ask before it had subscribed to the answer. The answer was lost, and as it never asks twice
nothing was ever drawn. **The fix:** wait with asking until the window is mapped and subscribed.

**2. Crash on quitting:** closing the window did not always wait for its thread, which could still be cleaning up when the host unloaded the plugin
or quit (5 of 12 runs of the test host that quits at once). Now it always waits.

**Test:** `tests/window_first_open.c`; before the fix 15 of 15 first openings were empty, after it none. Remove this folder and the `[patch.crates-io]` in
`Cargo.toml` when a published version has both (neither is in upstream's newest code on 2026-12-26).
