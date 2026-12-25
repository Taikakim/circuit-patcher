# Circuit Patcher
A synth made of circuits, and the same as an effect with an audio input (Circuit Patcher FX), as CLAP and VST3 for Linux and Windows. A patch is a set of blocks joined
by cables, and a block can be a real circuit solved part by part while you play: open it, watch the voltages, swap a capacitor.

**Download:** https://github.com/Taikakim/circuit-patcher/releases

It is free, and it is for playing and learning, not for selling: see [LICENSE](LICENSE). Music made with it is yours. If one of these designs is yours and you want its credit
changed or the circuit taken out, please open an issue.

## The circuits and whose they are

The names are ours. None of this is made or endorsed by the makers of the instruments some of these circuits come from. The designs belong to their designers
and keep their own terms; the parts lists are our transcriptions. No schematics or manuals of others are included.

| Block | Where the circuit comes from |
|---|---|
| Acid Bassline (146 parts, with a step sequencer), Acid Bassline filter | service notes of a bass synth of 1982; the filter alone in a shell of ours |
| Growler | a filter without capacitors from a synth of 1982, in equations and part by part |
| Classic Ladder | YuSynth's transistor ladder, [shown by Eddy Bergman, part 7](https://www.eddybergman.com/2019/12/synthesizer-build-part-7-moog-ladder.html) |
| Paired Ladder | YuSynth's ladder of transistor pairs, [part 21](https://www.eddybergman.com/2020/03/synthesizer-build-part-21-arp2600.html) |
| Diode Chain | YuSynth, [part 26](https://www.eddybergman.com/2020/04/synthesizer-build-part-26-steiner-vcf.html); one resistor of the resonance control is ours |
| Gritty Multimode | [René Schmitz](https://www.schmitzbits.de/ms20.html), [part 12](https://www.eddybergman.com/2019/12/synthesizer-build-part-12-korg-ms20.html); one resistor of the cutoff control is ours |
| Gritty Twin | service manual of a semi-modular synth of 1978; the inside of its filter chips from [T. Stinchcombe's study](https://www.timstinchcombe.co.uk/index.php?pge=korg), 2006. One value unreadable in both scans we have, R101, is assumed |
| Silky Brass filter | [part 65](https://www.eddybergman.com/2025/02/Yamaha%20CS%20VCF.html); the inside of its chip is partly guessed |
| Punchy Mono filter | the 3320 filter of a mono synth of 1981: [part 6](https://www.eddybergman.com/2019/12/synthesizer-build-part-6-prophet-5.html), [Electric Druid](https://electricdruid.net/cem3320-filter-designs/); its cutoff control is borrowed from the Chip Filter |
| Chip Filter, Chip Oscillator | modules of the 1980s with a 3320 and an AS3340: [part 23](https://www.eddybergman.com/2020/03/synthesizer-build-part-23-digisound-80.html), [part 18](https://www.eddybergman.com/2020/01/synthesizer-build-part-18-really-good.html) |
| Buzzy Filter | CMOS inverter filter rev. 1.1 by Juergen Haible, drawn by [Matthias Herrmann](http://www.modular.fonik.de), 2006, after Chris Huggett. **Its document is marked "for private use only".** CD4069UB after Texas Instruments' data sheet, CA3080 after Intersil's |
| Vactrol filter | VCF-1 by Skull & Circuits, [part 43](https://www.eddybergman.com/2021/07/synthesizer-build-part-43-vactrol-vcf-1.html) |
| Low-pass gate | Thomas White's [Resonant Lopass Gate, rev. 3.0](https://naturalrhythmmusic.com/lopass), after Don Buchla and with his approval, with [David J. Brown's changes](https://modularsynthesis.com/nrm/lopass/lopass.htm), [part 35](https://www.eddybergman.com/2020/10/synthesizer-build-part-35-resonant.html). **Its schematic is marked "Non-Commercial Use Only".** Vactrols fitted to the VTL5C3 data sheet, working as in [Najnudel, Müller, Hélie and Roze, DAFx 2023](https://hal.science/hal-04452215) (CC BY) |
| Three resonators | [Matthias Herrmann's](http://www.modular.fonik.de) Resonators v3, 2009. **The documents are marked "for private use only": please do not sell this design or boards made from it.** One resistor per control jack is ours. Checked against G. Richter's simulation (synth-diy list, 2002) |
| Shared-current filter | not a copy of anything: an idea of this project, in equations. The louder it rings, the more of its control current moves from the cutoff to the damping, so it keeps the bass, ducks instead of clipping, and at the right settings plays an octave below the note |
| VCO-555 | a design by Thomas Henry, (c) 2011, who holds the copyright; built by Eddy Bergman, part 37 |
| Prism oscillator | Aidan Taylor ([Electric Noodle Box](https://electricnoodlebox.com/diy-pages/prism-triangle-core-voltage-controlled-oscillator/), 2020), [open hardware](https://github.com/AidanTek/ElectricNoodleBox) under the [CERN-OHL-W licence](https://ohwr.org/cern_ohl_w_v2.txt). Our parts list `circuit_engine/circuits/prism.json` stays under it; changed: the comparator is drawn as what it does, and the two trimmers are knobs |
| Triangle to sine | after Thomas Henry, [part 3](https://www.eddybergman.com/2019/11/synthersizer-build-part-3-triangle-to.html) |
| Wavefolder | YuSynth, [part 28](https://www.eddybergman.com/2020/04/synthesizer-build-part-28-wavefolder.html) |
| Metalizer | [YuSynth](http://yusynth.net/Modular/EN/METALIZER/index.html), [part 41](https://www.eddybergman.com/2021/03/synthesizer-build-part-41-metalizer-by.html) |
| West Coast folder | values from [Esqueda, Pöntynen, Välimäki and Parker, DAFx-17](http://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_82.pdf) (CC BY); the input stage with its two knobs is ours |
| Ring modulator | [YuSynth](http://yusynth.net/Modular/EN/RINGMOD/index.html), [part 22](https://www.eddybergman.com/2020/03/synthesizer-build-part-22-ring.html); the inside of its chip from the [MC1496 data sheet](https://www.onsemi.com/pdf/datasheet/mc1496-d.pdf) |
| Monotropa | reverselandfill.org, [part 52](https://www.eddybergman.com/2023/03/Feedbackequalizer.html) |
| Four-transistor fuzz | [General Guitar Gadgets](https://generalguitargadgets.com/effects-projects/distortion/big-muff-pi); its later versions from [Aion FX](https://aionfx.com) |
| Op-amp distortion, germanium | [drawing by rdehaggart1](https://rdehaggart1.github.io/mxrDistortionPlus.html) |
| Op-amp distortion with filter | [drawing by Cushychicken](https://github.com/Cushychicken/ltspice-guitar-pedals) |
| Echo with one delay chip | the application circuit in CoolAudio's data sheet of the V3205, plus knobs for time and mix |
| Echo with two delay chips | values from the factory drawing of an analog echo pedal. One resistor is connected otherwise than drawn, because as drawn the second chip would be overdriven 10 to 30 times |
| Studio delay with five chips | values from the service manual of a rack unit of around 1980, checked against the levels, frequency responses and delay times it asks for. R112 is 4.7k, not the printed 47k: only then is the treble boost before the chips undone after them |
| Precision ADSR | [Kassutronics](https://kassu2000.blogspot.com/2015/05/precision-adsr.html), [as built by Eddy Bergman](https://www.eddybergman.com/2025/04/Kassutronic-precision-adsr.html) |
| Bass++ drum | a design by Thomas Henry, who holds the copyright; built by [Eddy Bergman](https://www.eddybergman.com/), part 59 |

The delay chips follow the data sheets of the MN3004, MN3005 and V3205, and C. Raffel and J. Smith, "Practical Modeling of Bucket-Brigade Device Circuits", DAFx 2010, and
L. Gabrielli and others, DAFx 2025 (CC BY 4.0); the compander follows Philips' data sheet of the NE570. How unsteady the clocks are is our guess.

## For builders

- `circuit_engine/`: the sound, no plugin code. Patches, circuit solver, blocks, parts lists (`circuits/*.json`), control board.
- `circuit_clap/`: the plugin and its window. Build, install, tests and known limits: `circuit_clap/README.md`.
- `vst3/`: the VST3 version, and the script that makes a release.

      cd circuit_engine && cargo test --release
      cd circuit_clap && cargo test --release && cargo xtask bundle circuit_clap --release

**A new parts list:** run `cargo run --release --example sweep -- <circuit>` first. It tries hundreds of knob settings and shows where the circuit gets expensive
or cannot be solved, before any work goes into its drawing. `bench_whistle -- <circuit> [R17:15k ...]` measures the hard corner with other part values.

**Frozen circuits.** `cargo run --release --example freeze` (in `circuit_engine`) turns the wiring of every circuit into straight-line code,
`src/circuit/bank/frozen/`, about twice as fast as the general solver and up to four times where a circuit uses formulas. Part values,
knobs and tolerances stay adjustable. Run it again after changing a parts list's wiring, a formula or the solver: a test says when. Without
it, or on a processor without AVX2, the general solver plays the circuit, with the same result but slower.

The circuits are checked against ngspice from the same parts lists, with a tool in the project's lab repo (`audio-tools-avp`).
