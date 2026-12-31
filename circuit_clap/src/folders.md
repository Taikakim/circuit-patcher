# src

Source of the plugin: window, patch view, circuit drawings, import, presets, player.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `autodraw.rs`: A schematic for a circuit nobody has drawn: imported ones. The parts sit in a grid and are swapped about until the wires are short (simulated annealing,
- `canvas.rs`: The drawn patch: panels with knobs and jacks, and cables between them.
- `doc.rs`: What the project and preset files store: the patch, what the macro knobs turn, and the quality setting.
- `editor.rs`: The window: patch menu, undo, and the patch either drawn (`canvas`) or as lists. Both edit the same `Doc`; `commit` is the
- `editor_tests.rs`: Drives the real window code without a display: finds buttons by their text, clicks them, and can paint what it shows.
- `help.rs`: The help bar: three rows at the bottom of the window that explain whatever the mouse is on. It replaces the usual pop-up texts, which
- `import.rs`: Import a circuit: choose a netlist, say which nets are jacks, read what was understood, play it. The reading itself is `circuit_engine::netlist`.
- `lib.rs`: Circuit Patcher: a CLAP synth whose patch (blocks and cables) is freely editable while it plays.
- `player.rs`: The audio side: plays the current engine, swaps in new ones, turns notes into pitch and gate. Never allocates or locks.
- `schematic.rs`: Looking inside a block that runs from its parts list: its schematic, live voltages and currents, and other part values.
- `sequencer.rs`: A control board opened up: what the keys do, and the patterns as a grid. Click or paint notes; the rows below switch accent,
- `swap.rs`: Swapping a block for another of its class: a Minimoog filter for one of an ARP 2600, an envelope for another envelope.
- `value.rs`: Typing a value: Ctrl-click (Cmd on a Mac) on any knob, slider or cable amount opens a small field on it. Enter or a click elsewhere
