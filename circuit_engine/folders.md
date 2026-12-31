# circuit_engine

The sound engine, without any plugin code: circuits from parts lists, solved sample by sample, and patches made of them.

## Folders
- `blocks/`: Descriptions of the blocks that are written by hand instead of coming from a parts list.
- `chips/`: Chips as files for the circuit import: pins, limits and what happens inside.
- `circuits/`: The circuits: one parts list per file, with values, sources and knobs.
- `examples/`: Command line tools: run, measure, import and freeze circuits.
- `patches/`: Patches for the engine's own tests and tools.
- `src/`: Source of the engine.
- `tests/`: Tests of the engine: every circuit, voices against single ones, quality stages, import.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `.gitignore`
- `Cargo.toml`
