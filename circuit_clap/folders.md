# circuit_clap

The plugin: a CLAP and VST3 synth and effect whose blocks and cables can be changed while it plays.

## Folders
- `drawings/`: The circuit drawings shown in the plugin: one Python file per circuit lays out its pages and writes the JSON file of the same name.
- `examples/`: Command line tools around the plugin: what presets cost, how loud they are, and the measurements for swapping blocks.
- `modules/`: Groups of blocks and settings that can be loaded into a patch, such as the acid sequencer or the versions of a fuzz.
- `patches/`: The factory presets.
- `src/`: Source of the plugin: window, patch view, circuit drawings, import, presets, player.
- `swap/`: Data for swapping a block for another of its class: what each knob does, and measured tables.
- `tests/`: Tests that play whole presets, and small C programs that act as a host.
- `vendor/`: Other people's libraries with our fixes in them (nice-plug, baseview); README.md there lists each change.
- `xtask/`: The build command that packs the plugin files (cargo xtask bundle).

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `.gitignore`
- `Cargo.toml`
- `README.md`: Circuit Patcher (`circuit_clap`)
- `rust-toolchain.toml`
