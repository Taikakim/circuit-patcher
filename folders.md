# circuit-patcher

A synth made of circuits. Patches are blocks joined by cables, and a block can be a real circuit, solved part by part while you play: open it, watch the voltages, swap a …

## Folders
- `circuit_clap/`: The plugin: a CLAP and VST3 synth and effect whose blocks and cables can be changed while it plays.
- `circuit_engine/`: The sound engine, without any plugin code: circuits from parts lists, solved sample by sample, and patches made of them.
- `docs/`: Notes and papers for our own use; not in the repository.
- `pictures/`: Screenshots for the README.
- `release/`: The script that builds the release files for Linux and Windows, with the notes and licences that go into them.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `.gitignore`
- `LICENSE`
- `merge_main.py`: Merging a branch into vco555-local: every conflict so far was "both sides added a circuit to a list". Run while the merge is open, from the repo root.
- `README.md`: Circuit Patcher
