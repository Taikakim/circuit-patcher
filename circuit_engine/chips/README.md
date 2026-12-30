# Chip files

A chip file tells the import which pin of a chip is which, and what sits between them. It needs no new version of the program: put yours into the folder `chips` beside your presets
(Linux: `~/.local/share/circuit-patcher/chips/`), then press "Read again" in the import window. A file of yours goes before one of ours for the same chip.

On the command line: `import_netlist board.net --chip my_chip.json --out OUT`.

No data for a chip, or no time for a file? In the import window choose what stands in for it: "works like" takes a known chip with the same pins, "bypassed" puts a wire from one pin to another. That is
remembered for the next drawing (`stand-ins.json` beside the folder `chips`), and a chip file for the part goes before it.

```json
{
 "chip": "Buffer 1",
 "called": ["BUF1", "BUFFER1"],
 "what": "One line on what it does.",
 "source": "Where the numbers are from",
 "pins": {"1": "in", "2": "gnd", "3": "out", "4": "vcc"},
 "supplies": ["vcc"],
 "simplified": ["the real one gets warm"],
 "parts": [
  {"ref": "rin", "kind": "res", "value": "1meg", "nodes": ["in", "gnd"], "role": "input"},
  {"ref": "gain", "kind": "volts", "value": "min(max(in,1),vcc-1)", "nodes": ["x"], "role": "stops 1 V from its supplies"},
  {"ref": "rout", "kind": "res", "value": "100", "nodes": ["x", "out"], "role": "output"}
 ]
}
```

- **called**: names it has in drawings. One of them must be in the part's value or symbol: "3320" finds AS3320 and CEM3320P, but not 33200. A number alone may hit something else: say as much as is needed.
- **pins**: the number of a pin and a name of your choice for it. Ground is a pin: call it `gnd`. The numbers are those of the drawing's symbol.
- **supplies**: pins that need a fixed voltage. The import says so if the drawing gives them none. In a formula such a pin is simply its voltage.
- **simplified**: what the real chip does and yours does not. The import window shows it.
- **parts**: `nodes` are names of pins, or new names for places inside the chip. `status` may be `ASSUMED` or `GENERIC` for what you are not sure of.

| kind | nodes | value |
|---|---|---|
| `res`, `cap` | 2 | "4.7k", "1meg", "220p" |
| `volts` | 1 | a formula: this node has that voltage, against ground |
| `amps` | from, to | a formula: this current flows from the first to the second node, through the part |
| `latch` | 1 | a memory, two formulas: "set; reset". Its node is 1 or 0: it goes to 1 while the first is above 0, else to 0 while the second is, and stays otherwise |
| `switch` | 2 | a formula: 0 is open, 1 is closed (300 ohm) |
| `diode` | anode, cathode | a model, as "1N4148" |
| `npn`, `pnp` | collector, base, emitter | a model, as "2N3904" |
| `opamp` | +, -, output | a model, as "TL072" |
| `norton` | +, -, output, + supply, ground | "LM3900" |
| `ota` | +, -, output, control, + supply, - supply | "LM13700", "CA3080" |

A formula knows `+ - * /`, `tanh exp exp2 ln sinh sqrt abs`, `min(a,b) max(a,b) pwr(a,b)`, numbers as "1.5m", and the voltages of up to 10 nodes by their names. It has no memory: what changes over time
is done with capacitors, and what remembers with a `latch`. A Schmitt trigger that turns up at 5 V and down at 3: `in-5; 3-in`. When a latch changes is found exactly, wherever in a sample it is, so
oscillators keep their pitch. A flip-flop with a clock is two latches in a row, see `cd4013.json`. Rounded limits (`tanh`) are solved faster than sharp ones (`min`, `max`). If something is wrong, the window says which part and why.
