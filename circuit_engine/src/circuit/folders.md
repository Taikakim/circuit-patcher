# circuit

The solver and the models of the parts: tubes, chips, tape, delay chips, latches.

## Folders
- `bank/`: The fast solver for 1 to 8 voices together, and the generator that writes a circuit as code.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `arp4027.rs`: The core of ARP's oscillator module 4027-1 (drawing B-4027, 1973): the transistor pair's current pulls a capacitor down from 12 V to 5 V, a
- `bank.rs`: The same circuit several times side by side, one voice per lane, each with its own part values. All lanes share the solver's
- `bbd.rs`: Bucket brigade delay chips (MN3005, MN3007, MN3205): what their data sheets measure, not their 4096 transistors.
- `chance.rs`: Two sources of chance. Each is a voltage behind a resistance.
- `chip.rs`: Chips that are described by what they do instead of by their parts: a few ordinary resistors at their pins, and currents out of the pins worked
- `expr.rs`: Formulas for idealised parts ("0.5*tanh(v/2)"), over node voltages and knobs, evaluated together with their slopes.
- `flipflops.rs`: Two flip-flops of a CMOS 4013 in a row, each connected so that it changes over at every rising edge: the clock's pitch one and two octaves down.
- `jp4.rs`: The digital heart of the Jupiter-4's oscillator (service notes, module board 181-020): a chain of CMOS inverters (4069) that the transistor Q2 makes run,
- `latch.rs`: A part that remembers: its node is 0 or 1. Its value is two formulas, "set; reset": it goes to 1 while the first is above 0, else to 0 while the second is,
- `lu.rs`: Sparse linear solver with a fixed order of operations, worked out once per circuit. Circuits touch few nodes per part, so
- `matter.rs`: Which parts matter? Every part in turn is put a little off its printed value, the circuit plays the same sound again, and all bins from 20 Hz to
- `mod.rs`: Runs any circuit given as a parts list with its wiring: every sample, find the node voltages at which the currents into every
- `sawcore.rs`: A sawtooth oscillator's core as in the Jupiter-8 (service notes, module board): integrator, comparator and the transistor that empties the
- `split.rs`: A circuit with latches in stages. Every change of a latch takes several solves, but only of what can hear the latch and be heard by it: an oscillator's core.
- `tape.rs`: Magnetic tape running past a record head and three playback heads.
- `thyratron.rs`: A gas-filled tube that makes a sawtooth: the thyratron 2D21 (5727) with the capacitor from its plate to its cathode, charged through a resistor. Nothing flows until
- `vco3340.rs`: The AS3340 / CEM3340 oscillator chip: what its datasheet says it does, not its transistors.
