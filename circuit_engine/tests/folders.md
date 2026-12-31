# tests

Tests of the engine: every circuit, voices against single ones, quality stages, import.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `circuit.rs`: The circuit solver: against ngspice, by hand-checkable circuits, under abuse, and what it says about bad circuits.
- `circuit_fixture.json`
- `control.rs`: The control board's step rules, on its own outputs.
- `engine.rs`: Parity with the SPICE-checked Python model, delay-free loops, live re-patching, no allocation while playing.
- `life.rs`: Noise and drift of the parts (`circuit/bank/life.rs`): against formulas anyone can check, and in every circuit.
- `make_fixture.py`: Regenerates polivoks_v3_fixture.json from the SPICE-checked Python model (every 20th sample of the core low-pass).
- `make_shared_fixture.py`: Writes shared_fixture.json: the shared-current filter as first tried in Python (lab repo, boomstar_diff/spice/ideas).
- `oscillator.rs`: The Chip-80 oscillator with its AS3340 against the chip's data sheet and against itself.
- `polivoks_v3_fixture.json`
- `poly.rs`: Voices of a whole patch.
- `shared.rs`: The shared-current filter: equal to the Python sketch the listening clips came from, and still doing what it was built for.
- `shared_fixture.json`
- `stages.rs`: Draft and HQ against Normal, bin by bin: differences between models sit in harmonics and sidebands, where a level or a wave hides them.
- `voices.rs`: Several voices solved side by side against each voice solved on its own: `Circuit` is what the bank has to reproduce.
