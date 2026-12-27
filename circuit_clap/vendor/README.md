# baseview 0.4.2 with three fixes

[baseview](https://github.com/RustAudio/baseview) opens the plugin's window (MIT or Apache 2.0, both texts are in the folder). Published version
0.4.2, unchanged except in `src/platform/x11`: `present.rs`, `window_thread.rs`, `sizing.rs`, `xcb_window.rs` and one line of `event_loop.rs`.

**1. Empty window:** on Linux the first window after loading the plugin often stayed empty (transparent) until it was closed and opened again. baseview
asks X11 to say when the next frame is due, and could ask before it had subscribed to the answer. The answer was lost, and as it never asks twice
nothing was ever drawn. **The fix:** wait with asking until the window is mapped and subscribed.

**2. Crash on quitting:** closing the window did not always wait for its thread, which could still be cleaning up when the host unloaded the plugin
or quit (5 of 12 runs of the test host that quits at once). Now it always waits.

**3. The host's frame grows, the plugin does not:** some hosts change their window without telling the plugin (a double click on the title bar). baseview has
code to follow, but never asked X11 to report the size of the host's window, so it never ran. **The fix:** it asks. And it keeps apart what it asked the
host for itself, so that a late answer does not pull the window back. Test: `tests/resize_host.c`, ten situations.

**Test of 1:** `tests/window_first_open.c`; before the fix 15 of 15 first openings were empty, after it none. Remove this folder and the `[patch.crates-io]` in
`Cargo.toml` when a published version has all three (the first two are not in upstream's newest code on 2026-12-26).

# nice-plug and nice-plug-core 0.4.2 with one fix and two additions

[nice-plug](https://codeberg.org/BillyDM/nice-plug) is the plugin framework (ISC, text in the folders). Published version 0.4.2; what we changed is marked
"circuit-patcher" in the source.

**A knob that could not be turned:** a parameter keeps its own value and the one with the host's modulation added. When the modulated value stood at the
end of the range, a new own value was thrown away, because the sum had not changed. **The fix:** the own value is always stored.

**Test:** `a_modulated_knob_can_be_turned` in `src/editor_tests.rs`.

**Names that change:** `FloatParam::with_name_now` and `GuiContextInner::names_changed`. The framework reads names once; now it asks each time, and tells the
host to ask again (CLAP `rescan`, VST3 `kParamTitlesChanged`), also after loading a project. Bitwig 6 kept the first names all the same. So when more than two
names change at once, which means another patch, the CLAP also asks for a restart and then declares everything the host knows outdated
(`CLAP_PARAM_RESCAN_ALL`, allowed only while the plugin is not active). Test: `tests/names.c`.

**The host's menu:** `ask_host_menu`, `host_menu`, `choose_host_menu` (CLAP extension `context-menu`, `src/wrapper/clap/menu.rs`). The calls go to the host's
main thread, since on Linux the window has its own; so the entries arrive a moment after asking.
