# src

Source of the engine.

## Folders
- `blocks/`: The blocks: ready-made ones, simplified stages for Draft, and imported circuits.
- `circuit/`: The solver and the models of the parts: tubes, chips, tape, delay chips, latches.
- `netlist/`: Reads KiCad and SPICE netlists and turns them into parts lists.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `block.rs`: The contract every circuit block fulfils, and its description (one JSON file per block, shared with Python and the UI).
- `engine.rs`: Builds a patch into a running engine and solves it sample by sample.
- `lib.rs`: Live circuit engine. A `Patch` (data: blocks + cables) is built into an `Engine` off the audio thread; the audio thread
- `netlist.rs`: A schematic as a parts list: KiCad's own netlist (File > Export > Netlist) and simple SPICE ones (R C D Q J V X lines).
- `patch.rs`: A patch as plain data: what the UI edits, presets store and the compile step reads.
- `poly.rs`: Several voices of one patch. Every voice is an `Engine` with its own part values; circuits outside feedback loops are taken out of
