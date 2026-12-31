# examples

Command line tools: run, measure, import and freeze circuits.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `bench_own.rs`: what an imported circuit costs in the plugin's way of running it: voices x notes, 48 kHz.
- `bench_poly.rs`: cost of a whole acid bassline patch per number of voices, in blocks as a host asks for them
- `bench_voices.rs`: cost of 1, 2, 4 and 8 voices of a circuit, per wide-instruction set
- `bench_whistle.rs`: what a filter costs where it whistles: the hard corner
- `build_times.rs`: Milliseconds to build circuits: with printed values, then as one voice with tolerances (an oscillator is trimmed as well), the median of 5 voices.
- `circuit_run.rs`: `kind` can also be a file from examples/import_netlist.rs. Runs one circuit block on its own. in.f64: one row per sample with all inputs;
- `freeze.rs`: turns the wiring of every circuit into code: src/circuit/bank/frozen/<kind>.rs
- `idle_noise.rs`: how loud a circuit is with nothing at its inputs
- `import_netlist.rs`: A netlist of KiCad or SPICE as a parts list, with a report of what was understood. The plugin does the same in its window: + block > Import a circuit.
- `matter.rs`: `kind` can also be a file from examples/import_netlist.rs. Which parts matter? See `circuit/matter.rs`.
- `osc_pitch.rs`: Pitch of an oscillator made of parts, for every volt at its first input: cents off an octave per volt (0 at 1 V), how even its periods are, levels, load.
- `render.rs`: raw mono f32, 48 kHz, volts / 10
- `spectrum.rs`: what a knob does to the sound
- `sweep.rs`: what a circuit costs all over its knobs: run this first on a new parts list
- `vco555_pitch.rs`: pitch of the VCO-555 per volt, evenness of its periods, levels
- `vco_pitch.rs`: pitch of the Chip-80 against 1 V per octave, in cents, and its levels
- `voice_cutoff.rs`: How far apart the voices of a low-pass filter open when parts differ from voice to voice: cents off the printed parts, eight voices, at the point where the response is …
- `voice_pitch.rs`: How far apart the voices of every oscillator play when parts differ from voice to voice: cents off the printed parts, eight voices, 0 to 5 V.
