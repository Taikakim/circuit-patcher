# baseview 0.4.2 with four fixes

[baseview](https://github.com/RustAudio/baseview) opens the plugin's window (MIT or Apache 2.0, both texts are in the folder). Published version
0.4.2, unchanged except in `src/platform/macos/gl.rs` and in `src/platform/x11`: `present.rs`, `window_thread.rs`, `sizing.rs`, `xcb_window.rs` and one line of `event_loop.rs`.

**1. Empty window:** on Linux the first window after loading the plugin often stayed empty (transparent) until it was closed and opened again. baseview
asks X11 to say when the next frame is due, and could ask before it had subscribed to the answer. The answer was lost, and as it never asks twice
nothing was ever drawn. **The fix:** wait with asking until the window is mapped and subscribed.

**2. Crash on quitting:** closing the window did not always wait for its thread, which could still be cleaning up when the host unloaded the plugin
or quit (5 of 12 runs of the test host that quits at once). Now it always waits.

**3. The host's frame grows, the plugin does not:** some hosts change their window without telling the plugin (a double click on the title bar). baseview has
code to follow, but never asked X11 to report the size of the host's window, so it never ran. **The fix:** it asks. And it keeps apart what it asked the
host for itself, so that a late answer does not pull the window back. Test: `tests/resize_host.c`, ten situations.

**4. No window on a virtual Mac:** it insisted on a graphics card. **The fix:** where there is none, the processor draws.

**Test of 1:** `tests/window_first_open.c`; before the fix 15 of 15 first openings were empty, after it none. Remove this folder and the `[patch.crates-io]` in
`Cargo.toml` when a published version has all four (the first two are not in upstream's newest code on 2026-12-26).

# nice-plug and nice-plug-core 0.4.2 with one fix and two additions

[nice-plug](https://codeberg.org/BillyDM/nice-plug) is the plugin framework (ISC, text in the folders). Published version 0.4.2; what we changed is marked
"circuit-patcher" in the source.

**A knob that could not be turned:** a parameter keeps its own value and the one with the host's modulation added. When the modulated value stood at the
end of the range, a new own value was thrown away, because the sum had not changed. **The fix:** the own value is always stored.

**Test:** `a_modulated_knob_can_be_turned` in `src/editor_tests.rs`.

**Names that change:** `FloatParam::with_name_now` and `GuiContextInner::names_changed`. The framework reads names once; now it asks each time, and tells the
host to ask again (CLAP `rescan`, VST3 `kParamTitlesChanged`), also after loading a project. In Bitwig 6 the knobs of the
device panel then follow at once, but its full list of parameters keeps the first names. So when more than two names are replaced at once, which means another patch,
or more than two are new while nothing sounds (a block was added), the CLAP also asks for a restart and then declares everything the host knows outdated
(`CLAP_PARAM_RESCAN_ALL`, allowed only while the plugin is not active). Test: `tests/names.c`.

**The host's menu:** `ask_host_menu`, `host_menu`, `choose_host_menu` (CLAP extension `context-menu`, `src/wrapper/clap/menu.rs`). The calls go to the host's
main thread, since on Linux the window has its own; so the entries arrive a moment after asking.

**Offline rendering and state loading:**
- CLAP `ext_render_set`: `nice-plug` called `host->request_restart()` when switching render mode while activated, which freezes Bitwig 6's bounce before `BounceTask` starts. Now it updates `current_buffer_config` and reactivates the plugin in place without requesting a host restart.
- VST3 `setupProcessing`: updated `current_process_mode` before storing `current_buffer_config` so `setActive(true)` sees `ProcessMode::Offline`.
- CLAP & VST3 `set_state_inner`: restored `nih-plug`'s in-place `Plugin::activate` + `Plugin::reset` when loading state while active so non-parameter patch state updates the audio engine immediately.
- Fixed off-by-one bounds checks (`>=`) in CLAP `ext_params_get_info` and VST3 `getParameterInfo`, plus null checks in `handle_in_events` and `ext_gui_adjust_size`, and initialized `known_names` in CLAP `init()` so project loads before first activation rescan changed macro names.
- A latency that differs between live and offline also led to `request_restart()`, as it is only sent when the activation context is dropped. While the mode is switched it is
  now kept back until after that, and our plugin has the same latency in both modes (`Rig::wait` in `src/player.rs`). Tests: `tests/render_mode.c`,
  `as_late_as_it_says_and_the_same_while_rendering` in `tests/player.rs`.
- A latency set in `Plugin::activate()` was answered with `request_restart()`, which Bitwig 6 leaves pending. During activation it now calls the host's `latency.changed()`, as the
  specification says and as `nih-plug` did. Test: `tests/render_mode.c`.
