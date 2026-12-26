# Circuit Patcher

A synth made of circuits. Patches are blocks joined by cables, and a block can be a real circuit, solved part by part while you play: open it, watch the voltages, swap a capacitor.

Free, for Linux and Windows, as CLAP and VST3. There are two plugins: an instrument, and **Circuit Patcher FX**, the same with an audio input.

**[Download the latest version](https://github.com/Taikakim/circuit-patcher/releases)**

![Inside a filter: the schematic with live voltages and a waveform](pictures/inside.png)

## What it does

- **Patch freely.** Drag cables between jacks; every cable has its own amount knob.
- **Look inside.** 33 circuits open as schematics with live voltages and waveforms.
- **Change the parts.** Another value, another transistor, and you hear it at once. Hints suggest changes worth trying.
- **Play it.** Mono with slides, or up to eight voices whose parts differ a little, like those of real units.
- **Sequence it.** Patterns with accents, slides and ties, picked or transposed from the keys.
- **Automate it.** 16 macros that you assign to any knob.

| A patch | The step sequencer |
|---|---|
| ![Blocks joined by cables](pictures/patch.png) | ![Notes, accents and slides](pictures/sequencer.png) |

This is a first version. It needs a fast processor: if the sound crackles, choose "Draft" in the top bar.

## Licence

Free to use, share and change, but not to sell: MIT with the Commons Clause, see [LICENSE](LICENSE). **Music you make with it is yours.**

The circuits belong to their designers and keep their own terms. Four of them ask for more care:

- **Low-pass gate:** its schematic is marked "Non-Commercial Use Only".
- **Three resonators** and **Buzzy Filter:** their documents are marked "for private use only". Please do not sell these designs or boards made from them.
- **Prism:** open hardware under the [CERN-OHL-W licence](https://ohwr.org/cern_ohl_w_v2.txt), and so is our parts list `circuit_engine/circuits/prism.json`. Changed by us: the comparator is drawn as what it does, and the two trimmers are knobs.

If one of these designs is yours and you want its credit changed or the circuit taken out, please open an issue.

## The circuits

The names are ours, and none of this is made or endorsed by the makers of the original instruments. The parts lists are our transcriptions; no schematics or manuals of others are included. "Part" numbers are those of [Eddy Bergman's build pages](https://www.eddybergman.com/).

### Filters

| Name | Design | Shown in |
|---|---|---|
| Classic Ladder | YuSynth | [part 7](https://www.eddybergman.com/2019/12/synthesizer-build-part-7-moog-ladder.html) |
| Paired Ladder | YuSynth | [part 21](https://www.eddybergman.com/2020/03/synthesizer-build-part-21-arp2600.html) |
| Diode Chain | YuSynth | [part 26](https://www.eddybergman.com/2020/04/synthesizer-build-part-26-steiner-vcf.html) |
| Gritty Multimode | [René Schmitz](https://www.schmitzbits.de/ms20.html) | [part 12](https://www.eddybergman.com/2019/12/synthesizer-build-part-12-korg-ms20.html) |
| Gritty Twin | semi-modular synth of 1978 | its service manual; [T. Stinchcombe's study](https://www.timstinchcombe.co.uk/index.php?pge=korg) |
| Growler | synth of 1982, no filter capacitors | |
| Acid Bassline filter | bass synth of 1982 | its service notes |
| Silky Brass | Eddy Bergman, round a chip of the 1970s | [build page](https://www.eddybergman.com/2025/02/Yamaha%20CS%20VCF.html) |
| Punchy Mono | mono synth of 1981, 3320 chip | [part 6](https://www.eddybergman.com/2019/12/synthesizer-build-part-6-prophet-5.html), [Electric Druid](https://electricdruid.net/cem3320-filter-designs/) |
| Jupiter-8 oscillators (internal name) | the same synth: two oscillators, cross-modulation, sync, pulse width | its service notes |
| SH-101 oscillator (internal name) | mono synth of 1982: oscillator with its 3340 chip, pulse width, sub-oscillator | its service notes |
| SH-101 envelope (internal name) | mono synth of 1982: its one envelope, 1 ms to 10 s | its service notes |
| SH-101 slow oscillator (internal name) | mono synth of 1982: triangle, square, random steps and the noise; with the two extra speed ranges of the Nova mod | its service notes; the Nova mod's sheet |
| SH-101 filter (internal name) | mono synth of 1982: mixer, filter, volume; with the filter FM of the Nova mod | its service notes; the Nova mod's sheet |
| Jupiter-8 filter (internal name) | polysynth of 1981: mixer, high-pass, filter, volume | its service notes |
| Chip Filter | module of the 1980s, 3320 chip | [part 23](https://www.eddybergman.com/2020/03/synthesizer-build-part-23-digisound-80.html) |
| Buzzy Filter | Juergen Haible, after Chris Huggett | drawn by [Matthias Herrmann](http://www.modular.fonik.de), 2006 |
| Vactrol filter | Skull & Circuits | [part 43](https://www.eddybergman.com/2021/07/synthesizer-build-part-43-vactrol-vcf-1.html) |
| Low-pass gate | [Thomas White](https://naturalrhythmmusic.com/lopass), after Don Buchla and with his approval; changes by [David J. Brown](https://modularsynthesis.com/nrm/lopass/lopass.htm) | [part 35](https://www.eddybergman.com/2020/10/synthesizer-build-part-35-resonant.html) |
| Three resonators | [Matthias Herrmann](http://www.modular.fonik.de), 2009 | |
| Shared-current filter | our own idea, in equations | |

### Oscillators

| Name | Design | Shown in |
|---|---|---|
| VCO-555 | Thomas Henry, © 2011 | Eddy Bergman, part 37 |
| Prism | [Aidan Taylor, Electric Noodle Box](https://electricnoodlebox.com/diy-pages/prism-triangle-core-voltage-controlled-oscillator/), 2020 | [its sources](https://github.com/AidanTek/ElectricNoodleBox) |
| Chip Oscillator | module of the 1980s, AS3340 chip | [part 18](https://www.eddybergman.com/2020/01/synthesizer-build-part-18-really-good.html) |
| Triangle to sine | Thomas Henry | [part 3](https://www.eddybergman.com/2019/11/synthersizer-build-part-3-triangle-to.html) |

### Folders, ring modulator and distortion

| Name | Design | Shown in |
|---|---|---|
| Wavefolder | YuSynth | [part 28](https://www.eddybergman.com/2020/04/synthesizer-build-part-28-wavefolder.html) |
| Metalizer | [YuSynth](http://yusynth.net/Modular/EN/METALIZER/index.html) | [part 41](https://www.eddybergman.com/2021/03/synthesizer-build-part-41-metalizer-by.html) |
| West Coast folder | [Esqueda, Pöntynen, Välimäki and Parker](http://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_82.pdf), DAFx-17 (CC BY) | |
| Ring modulator | [YuSynth](http://yusynth.net/Modular/EN/RINGMOD/index.html) | [part 22](https://www.eddybergman.com/2020/03/synthesizer-build-part-22-ring.html) |
| Monotropa | reverselandfill.org | [build page](https://www.eddybergman.com/2023/03/Feedbackequalizer.html) |
| Four-transistor fuzz | classic guitar pedal | [General Guitar Gadgets](https://generalguitargadgets.com/effects-projects/distortion/big-muff-pi); later versions: [Aion FX](https://aionfx.com) |
| Op-amp distortion, germanium | classic guitar pedal | [drawing by rdehaggart1](https://rdehaggart1.github.io/mxrDistortionPlus.html) |
| Op-amp distortion with filter | classic guitar pedal | [drawing by Cushychicken](https://github.com/Cushychicken/ltspice-guitar-pedals) |

### Echoes

| Name | Design |
|---|---|
| Echo with one delay chip | example circuit in CoolAudio's data sheet of the V3205 |
| Echo with two delay chips | analog echo pedal, values from its factory drawing |
| Studio delay with five chips | rack unit of around 1980, values from its service manual |
| Tape echo with three heads | tape machine of 1980 with its chorus, 290 parts, values from its service notes; the tape is a model of our own |

### Whole voices and envelopes

| Name | Design | Shown in |
|---|---|---|
| Acid Bassline | whole sound board of a bass synth of 1982, 146 parts | its service notes |
| Bass++ drum | Thomas Henry, who holds the copyright | Eddy Bergman, part 59 |
| Precision ADSR | [Kassutronics](https://kassu2000.blogspot.com/2015/05/precision-adsr.html) | [build page](https://www.eddybergman.com/2025/04/Kassutronic-precision-adsr.html) |

<details>
<summary><b>Where we guessed or changed something</b></summary>

- **Diode Chain, Gritty Multimode, Three resonators:** one resistor is ours in the resonance control, in the cutoff control, and at each control jack.
- **Gritty Twin:** R101 cannot be read in either scan we have, so its value is assumed.
- **Silky Brass:** the inside of its chip is partly guessed.
- **Punchy Mono:** its cutoff control is borrowed from the Chip Filter.
- **Acid Bassline filter:** input, resonance loop and output are a shell of ours.
- **West Coast folder:** the input stage with its two knobs is ours.
- **Echo with one delay chip:** the knobs for time and mix are ours.
- **Echo with two delay chips:** one resistor is connected otherwise than drawn, because as drawn the second chip would be overdriven 10 to 30 times.
- **Studio delay:** R112 is 4.7k, not the printed 47k: only then is the treble boost before the chips undone after them. The level meter is left out.
- **Tape echo:** the tape itself is fitted to the data sheet of a studio tape, not to the cartridge the machine uses. The inside of its field-effect transistors, how heavy the motor is, how unsteady it runs, how loud the tape hisses and the settings of the trimmers are our choice. Knobs for bias, wear and unsteadiness are additions. The chorus is built part by part, but its clock chip is a formula, a lamp and light-dependent resistor of a common kind stand in for its own, and one tone control does the work of the two in the machine. Reverb, sound on sound and the meter are left out.
- **All echoes with chips:** how unsteady the clock is, is our guess.

</details>

<details>
<summary><b>Data sheets and papers behind the chips</b></summary>

- **Vactrols:** VTL5C3 and VTL5C3/2 data sheets (PerkinElmer); [Najnudel, Müller, Hélie and Roze, DAFx 2023](https://hal.science/hal-04452215) (CC BY).
- **Delay chips:** MN3004, MN3005, MN3007 and the clock chip MN3101 (Panasonic), V3205 (CoolAudio); C. Raffel and J. Smith, "Practical Modeling of Bucket-Brigade Device Circuits", DAFx 2010; L. Gabrielli and others, DAFx 2025 (CC BY 4.0).
- **Tape:** LPR35 data sheet (RTM); J. Chowdhury, "Real-time Physical Modelling for Analog Tape Machines", DAFx 2019; H. N. Bertram, "Long Wavelength AC Bias Recording Theory", IEEE Trans. Magn. 1974; motor times from J. Downing and C. Terjesen, University of Rochester, 2016.
- **Compander:** NE570 (Philips). **Ring modulator:** [MC1496](https://www.onsemi.com/pdf/datasheet/mc1496-d.pdf) (onsemi).
- **Buzzy Filter:** CD4069UB (Texas Instruments), CA3080 (Intersil).
- **Three resonators:** checked against G. Richter's simulation (synth-diy list, 2002).

</details>

## For builders

- `circuit_engine/`: the sound, no plugin code. Patches, circuit solver, blocks, parts lists (`circuits/*.json`), control board.
- `circuit_clap/`: the plugin and its window. Build, install, tests and known limits: `circuit_clap/README.md`.
- `release/`: the script that makes a release.

```
cd circuit_engine && cargo test --release
cd circuit_clap && cargo test --release && cargo xtask bundle circuit_clap --release
```

### A new parts list

Run `cargo run --release --example sweep -- <circuit>` first. It tries hundreds of knob settings and shows where the circuit gets expensive
or cannot be solved, before any work goes into its drawing. `bench_whistle -- <circuit> [R17:15k ...]` measures the hard corner with other part values.

### Frozen circuits

`cargo run --release --example freeze` (in `circuit_engine`) turns the wiring of every circuit into straight-line code,
`src/circuit/bank/frozen/`, about twice as fast as the general solver and up to four times where a circuit uses formulas. Part values,
knobs and tolerances stay adjustable. Run it again after changing a parts list's wiring, a formula or the solver: a test says when. Without
it, or on a processor without AVX2, the general solver plays the circuit, with the same result but slower.

### Checking

The circuits are checked against ngspice from the same parts lists, with a tool in the project's lab repo (`audio-tools-avp`).
