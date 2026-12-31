# blocks

The blocks: ready-made ones, simplified stages for Draft, and imported circuits.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `basic.rs`: The plain modules around the filters. Ideal behaviour, not circuit models (yet).
- `control.rs`: Control board: live keys or a step sequencer between the host and the instrument. Knows nothing about any synth; what makes it
- `growler.rs`: Growler filter, the same equations as `boomstar_diff/spice/polivoks_v3.py` (VERSION 3, SPICE-checked). Constants and their
- `mod.rs`: Block registry. Adding a block = one JSON description in `blocks/`, one Rust file here, one line in the table.
- `own.rs`: Circuits that came in while the program runs: imported from a netlist, or carried by a project. Their kind is made from what is in them,
- `shared.rs`: Shared-current filter: a state variable filter whose cutoff and damping live on one supply of control current. A rectifier listens to
- `stage.rs`: Three models of a circuit. Normal is its parts list. Draft (`circuits/draft/<kind>.json`) has whole stages as curves, so there is far less to
