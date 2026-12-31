# examples

Command line tools around the plugin: what presets cost, how loud they are, and the measurements for swapping blocks.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `bench_moments.rs`: CPU share of one voice in situations that differ: a held note over four seconds, the silence
- `bench_presets.rs`: what each factory preset costs at 48 kHz in 256-sample blocks, as shares of the time available
- `bench_swaps.rs`: every factory patch with a block of the same class: what it costs as saved, and with `kind` (buzzy_filter) in the place of that block.
- `bench_worst.rs`: looks for the situations where a block costs most: at random places of its knobs in its own patch, and
- `growl.rs`: does a preset play below the note? For held notes, how much of the sound does not repeat after
- `levels.rs`: how loud every factory preset is as saved, over two seconds of notes: peak and average in dB, 0 = full scale. Presets with an audio input hear a 110 Hz saw at -6 dB.
- `measure_swap.rs`: measures every block in swap/roles.json and writes swap/measured.json
- `open_times.rs`: how long the window waits when a patch is opened: building all its circuits
- `play_cost.rs`: What tolerances cost while playing: percent of real time for a factory patch, eight voices sounding, at several settings of the voices menu.
- `rebuild_times.rs`: How long the window waits for the engine after each step of a slider in the voices menu: milliseconds, the median of 7 steps.
- `turned.rs`: what a knob on a macro does to a whole patch, turned while it plays
