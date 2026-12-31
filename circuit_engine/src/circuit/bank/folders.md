# bank

The fast solver for 1 to 8 voices together, and the generator that writes a circuit as code.

## Folders
- `frozen/`: Circuits written as code by the generator; do not edit, run the example freeze.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `freeze.rs`: Writes the Rust code of a circuit's sample step: `Bank::pass` with everything that follows from the wiring worked out beforehand.
- `life.rs`: What makes parts unsteady: their own noise, and transistors that slowly warm and cool. Both are switched on in `Spread`.
