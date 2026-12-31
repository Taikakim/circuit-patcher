# netlist

Reads KiCad and SPICE netlists and turns them into parts lists.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `chips.rs`: Chips as files: which pin is which, and what sits between them, in the parts and formulas of `circuits/*.json`. So a chip can be added without a new
- `stand_ins.rs`: What to do with a part nobody knows: let it work like one that is known and has the same pins, or put wires in its place. The user chooses; the result says so.
- `tests.rs`
