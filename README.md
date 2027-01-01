# Circuit Patcher

A synth made of circuits. Patches are blocks joined by cables, and a block can be a real circuit, solved part by part while you play: open it, watch the voltages, swap a capacitor.

Free, for Linux, Windows and macOS, as CLAP and VST3. There are two plugins: an instrument, and **Circuit Patcher FX**, the same with an audio input.

**[Download the latest version](https://github.com/Taikakim/circuit-patcher/releases)**

![Inside a filter: the schematic with live voltages and a waveform](pictures/inside.png)

## What it does

- **Patch freely.** Drag cables between jacks; every cable has its own amount knob.
- **Look inside.** 52 circuits open as schematics with live voltages and waveforms.
- **Change the parts.** Another value, another transistor, and you hear it at once. Hints suggest changes worth trying.
- **Play it.** Mono with slides, or up to eight voices whose parts differ a little, like those of real units.
- **Widen it.** Two or four stereo copies of the whole circuit, each with its own settings: two tape echoes at different speeds, one left, one right. A spread knob takes them from mono to fully apart, and can be automated. Voices of a chord or an arpeggio can stand apart too.
- **Sequence it.** Patterns with accents, slides and ties, picked or transposed from the keys.
- **Automate it.** Every knob is there for the host under its own name; a patch can have 128 of them. In CLAP hosts every note can have its own modulation.

| A patch | The step sequencer |
|---|---|
| ![Blocks joined by cables](pictures/patch.png) | ![Notes, accents and slides](pictures/sequencer.png) |

This is a first version. It needs a fast processor: if the sound crackles, choose "Draft" in the top bar.

**Three qualities.** Draft uses half the CPU or less, Normal is the usual one, and "HQ offline" is for rendering. The Jupiter-8 and SH-101 filters and the vintage VCA also have three models (the ARP 2600 amplifier two, as it has no chips to open up):
in Draft whole stages are curves worked out from the same parts, so changed values and each voice's tolerances still count (the ARP 2600 filter learned its curves by itself, from measurements of its own circuit; with a part far from its printed value it runs as Normal); in HQ every transistor inside the amplifier chips is there. Draft
is tested against Normal partial by partial, sidebands included. More circuits will follow. While you look into a circuit it plays as in Normal, so that the drawing shows its real voltages.

## Licence

Free to use, share and change, but not to sell: MIT with the Commons Clause, see [LICENSE](LICENSE). **Music you make with it is yours.**

The circuits belong to their designers and keep their own terms. Four of them ask for more care:

- **Buchla 292 low-pass gate:** its schematic is marked "Non-Commercial Use Only".
- **Vintage VCA:** its schematic is shared under CC BY-NC-SA 4.0 (Tom Wiltshire, Electric Druid): non-commercial, and changed versions under the same licence.
- **PS-3100 resonators** and **Wasp filter:** their documents are marked "for private use only". Please do not sell these designs or boards made from them.
- **Prism:** open hardware under the [CERN-OHL-W licence](https://ohwr.org/cern_ohl_w_v2.txt), and so is our parts list `circuit_engine/circuits/prism.json`. Changed by us: the comparator is drawn as what it does, and the two trimmers are knobs.

If one of these designs is yours and you want its credit changed or the circuit taken out, please open an issue.

## The circuits

Names of instruments and makers belong to their owners and only say which circuit was the model. None of this is made, endorsed or approved by those makers. The parts lists are our transcriptions; no schematics or manuals of others are included. "Part" numbers are those of [Eddy Bergman's build pages](https://www.eddybergman.com/).

### Filters

| Name | Design | Shown in |
|---|---|---|
| Minimoog filter | YuSynth, after Moog | [part 7](https://www.eddybergman.com/2019/12/synthesizer-build-part-7-moog-ladder.html) |
| ARP 2600 filter (4072) | YuSynth, after ARP | [part 21](https://www.eddybergman.com/2020/03/synthesizer-build-part-21-arp2600.html) |
| ARP 2600 amplifier (4019) | ARP (Tonus Inc.), 1970-71 | drawing B-4019-001 from the [ARPtech archive](https://till.com/arptech/modmain.htm) and the 2600 service manual; common transistors stand in for ARP's, so where its exponential control begins to open is approximate |
| Steiner-Parker | YuSynth, after Nyle Steiner | [part 26](https://www.eddybergman.com/2020/04/synthesizer-build-part-26-steiner-vcf.html) |
| MS-20 filter | [René Schmitz](https://www.schmitzbits.de/ms20.html) | [part 12](https://www.eddybergman.com/2019/12/synthesizer-build-part-12-korg-ms20.html) |
| Early MS-20 filters | Korg, 1978 | its service manual; [T. Stinchcombe's study](https://www.timstinchcombe.co.uk/index.php?pge=korg) |
| Polivoks filter | Formanta, 1982; no filter capacitors | |
| Erica Synths Polivoks filter | the DIY kit, 2016: less damping, low-pass or band-pass | Erica Synths' schematic and parts list |
| TB-303 filter | Roland, 1982 | its service notes |
| Yamaha CS filter | Eddy Bergman, round Yamaha's IG00156 chip | [build page](https://www.eddybergman.com/2025/02/Yamaha%20CS%20VCF.html) |
| Pro-One filter | Sequential, 1981; 3320 chip | [part 6](https://www.eddybergman.com/2019/12/synthesizer-build-part-6-prophet-5.html), [Electric Druid](https://electricdruid.net/cem3320-filter-designs/) |
| Jupiter-4 oscillator | Roland, 1978: pulse core, divided down to four octaves, with a sawtooth rebuilt from the pulses; pulse width, sub-oscillator | its circuit diagram, as explained by T. Wiltshire, [Electric Druid](https://electricdruid.net/jupiter4osc/) |
| Gas tube oscillator | a gas-filled tube that lights and goes out makes the sawtooth, and a vacuum tube clips it to a pulse; played on its keyboard or on its grid; after the Trautonium of 1930 | E. Barbour, "Audio Synthesis via Vacuum Tubes", 1998 |
| Jupiter-8 oscillators | Roland, 1981: two oscillators, cross-modulation, sync, pulse width | its service notes |
| SH-101 oscillator | Roland, 1982: oscillator with its 3340 chip, pulse width, sub-oscillator | its service notes |
| SH-101 envelope | Roland, 1982: its one envelope, 1 ms to 10 s | its service notes |
| ARP 2600 envelopes (4020 and AR) | ARP (Tonus Inc.), 1970s: the ADSR and the simpler AR side by side, both from the same key | sheet 4020 from the [ARPtech archive](https://till.com/arptech/modmain.htm), the 2600 service manual, and a [corrected drawing](https://electro-music.org/forum/topic-57716.html) by patroche |
| SH-101 LFO | Roland, 1982: triangle, square, random steps and the noise; with the two extra speed ranges of the Nova mod | its service notes; the Nova mod's sheet |
| SH-101 filter | Roland, 1982: mixer, filter, volume; with the filter FM of the Nova mod | its service notes; the Nova mod's sheet |
| Jupiter-8 filter | Roland, 1981: mixer, high-pass, filter, volume | its service notes |
| Digisound 80 filter | module of the 1980s, 3320 chip | [part 23](https://www.eddybergman.com/2020/03/synthesizer-build-part-23-digisound-80.html) |
| Synthex filter | Elka, 1981: low-pass at two slopes, band-pass, high-pass; 3320 chip | [Electric Druid](https://electricdruid.net/cem3320-filter-designs/) |
| One-tube band-pass filter | a single pentode with a twin T from its output back to its grid; tuned by a lamp and a light-dependent resistor, four ranges; whistles by itself near the end of the resonance knob | E. Barbour, "Audio Synthesis via Vacuum Tubes", 1998 |
| Wasp filter | Juergen Haible, after Chris Huggett (EDP) | drawn by [Matthias Herrmann](http://www.modular.fonik.de), 2006 |
| Vactrol filter | Skull & Circuits | [part 43](https://www.eddybergman.com/2021/07/synthesizer-build-part-43-vactrol-vcf-1.html) |
| Buchla 292 low-pass gate | [Thomas White](https://naturalrhythmmusic.com/lopass), after Don Buchla and with his approval; changes by [David J. Brown](https://modularsynthesis.com/nrm/lopass/lopass.htm) | [part 35](https://www.eddybergman.com/2020/10/synthesizer-build-part-35-resonant.html) |
| PS-3100 resonators | [Matthias Herrmann](http://www.modular.fonik.de), 2009, after Korg | |
| Shared-current filter | our own idea, in equations | |

### Oscillators

| Name | Design | Shown in |
|---|---|---|
| ARP 2600 oscillator (4027-1) | ARP (Tonus Inc.), 1973: sawtooth, pulse, triangle and sine at once, three pitch inputs, low range | drawing B-4027 from the [ARPtech archive](https://till.com/arptech/modmain.htm) and the 2600 service manual; common transistors stand in for ARP's, and its field-effect transistors are assumed |
| VCO-555 | Thomas Henry, © 2011 | Eddy Bergman, part 37 |
| Prism | [Aidan Taylor, Electric Noodle Box](https://electricnoodlebox.com/diy-pages/prism-triangle-core-voltage-controlled-oscillator/), 2020 | [its sources](https://github.com/AidanTek/ElectricNoodleBox) |
| Digisound 80 oscillator | module of the 1980s, AS3340 chip | [part 18](https://www.eddybergman.com/2020/01/synthesizer-build-part-18-really-good.html) |
| Triangle to sine | Thomas Henry | [part 3](https://www.eddybergman.com/2019/11/synthersizer-build-part-3-triangle-to.html) |

### Folders, ring modulator and distortion

| Name | Design | Shown in |
|---|---|---|
| Wavefolder | YuSynth | [part 28](https://www.eddybergman.com/2020/04/synthesizer-build-part-28-wavefolder.html) |
| Metalizer | [YuSynth](http://yusynth.net/Modular/EN/METALIZER/index.html) | [part 41](https://www.eddybergman.com/2021/03/synthesizer-build-part-41-metalizer-by.html) |
| Buchla 259 folder | [Esqueda, Pöntynen, Välimäki and Parker](http://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_82.pdf), DAFx-17 (CC BY) | |
| Ring modulator | [YuSynth](http://yusynth.net/Modular/EN/RINGMOD/index.html) | [part 22](https://www.eddybergman.com/2020/03/synthesizer-build-part-22-ring.html) |
| Monotropa | reverselandfill.org | [build page](https://www.eddybergman.com/2023/03/Feedbackequalizer.html) |
| Big Muff Pi, "Triangle" | Electro-Harmonix | [General Guitar Gadgets](https://generalguitargadgets.com/effects-projects/distortion/big-muff-pi); later versions: [Aion FX](https://aionfx.com) |
| Distortion+ | MXR | [drawing by rdehaggart1](https://rdehaggart1.github.io/mxrDistortionPlus.html) |
| RAT | ProCo | [drawing by Cushychicken](https://github.com/Cushychicken/ltspice-guitar-pedals) |
| Tube box | ours: a pentode, a triode and an output transformer in a row, and two more triodes in a side path; for warmth or for a lot of dirt |
| Tape machine | ours: studio, long-play and 1950s reel tape, ferric, chrome and metal cassettes, 4.76 to 76 cm/s; bias, dirt, dropouts, wobble |

### Echoes

| Name | Design |
|---|---|
| Echo with one delay chip | example circuit in CoolAudio's data sheet of the V3205 |
| Deluxe Memory Man | Electro-Harmonix, values from its factory drawing |
| E1010 analog delay | Yamaha, around 1980, values from its service manual |
| RE-501 tape echo | Roland, 1980, with its chorus, 290 parts, values from its service notes; the tape is a model of our own |
| Tape echo, free heads | ours: three playback heads you can move along the tape, each with its own output, and six kinds of tape |

### Whole voices and envelopes

| Name | Design | Shown in |
|---|---|---|
| TB-303 | Roland, 1982: the whole sound board, 146 parts | its service notes |
| Bass++ drum | Thomas Henry, who holds the copyright | Eddy Bergman, part 59 |
| Precision ADSR | [Kassutronics](https://kassu2000.blogspot.com/2015/05/precision-adsr.html) | [build page](https://www.eddybergman.com/2025/04/Kassutronic-precision-adsr.html) |
| Vintage VCA, LM13700 | [Electric Druid](https://electricdruid.net/design-a-eurorack-vintage-vca-with-the-lm13700/) (Tom Wiltshire), 2020 | his article; its input of the next module, 100k, is ours |
| Balanced tube amplifier | ours: E. Barbour's one-tube amplifier ("Audio Synthesis via Vacuum Tubes", 1997) twice, in balance, with a splitter before and a transformer after it, so that the envelope's thump cancels | his article for the EF86 stage; the rest is ours |

<details>
<summary><b>Where we guessed or changed something</b></summary>

- **Steiner-Parker, MS-20 filter, PS-3100 resonators:** one resistor is ours in the resonance control, in the cutoff control, and at each control jack.
- **Early MS-20 filters:** R101 cannot be read in either scan we have, so its value is assumed.
- **Both Polivoks filters:** the two op-amps are a model of ours, from the data sheet of a similar chip. How early they run out of speed is not settled, so there is a knob for it, `wildness`; at 0 it follows the data sheet. The cutoff control is simplified to one octave per volt.
- **Erica Synths Polivoks filter:** its parts list and its drawing disagree on the resonance knob; we took the parts list, a linear one. The gain option and the protection diodes at the input are left out.
- **Jupiter-4 oscillator:** its digital chips are followed as one block: pulses, counter, the sawtooth's integrator and the pulse width comparator, whose edges are faster than the real ones. The heated transistor pair and the other transistors are stand-ins, the three trimmers stand where the instrument is in tune, and the pulse width control is ours. The output op-amp is a faster one.
- **Yamaha CS filter:** the inside of its chip is partly guessed.
- **Synthex filter:** its cutoff control and output amplifier are ours. One resistor reads 820k in the drawing; with that its stage could not work, so we took 82k.
- **ARP 2600 envelopes:** ARP's published drawing of the ADSR has mistakes, so four resistors follow a corrected one; ARP's own correction gives R7 as 10k, but only with 33k do the longest attack (1.5 seconds) and the highest sustain level (9.8 volts) agree with what Broadwave measured on a real 2600 and reported in the same forum thread. The field-effect transistors are formulas from the middle of their data sheets, the other transistors are stand-ins. The start pulse comes together with the key; in the machine its keyboard gives it 15 ms later.
- **Gas tube oscillator:** the gas tube is followed as one block: a switch that closes at a firing voltage and opens when the capacitor is empty. That it lights at 70 V with the grid at 0 V is Barbour's figure; how the voltage falls when the grids go positive, and what current they take, is our guess, set so that the grid moves the pitch by a little over two octaves, as he measured. Real gas tubes differ from one to the next and drift; this one does not. The keyboard's resistors are computed from 1 V per octave, and the output is a tenth of the real one.
- **One-tube band-pass filter:** the tube follows Philips's curves. Below 60 V on its screen, where this filter works, there are none: there it follows what Barbour reports. When its grid begins to take current is a guess, set so that the filter begins to whistle about where he says (ours: 16 to 18 V, his: 17 to 20 V). The light-dependent resistor is our model of a VTL5C3, and the lamp's curve is ours. R5 and R9 differ from his drawing, so that both knobs reach the useful range.
- **Balanced tube amplifier:** the control voltages are added and amplified in one ideal block. The transformer is the simple one of the tube box. The same guesses about the EF86 as in the band-pass filter, and it matters more here: at low volume the tubes work where no data sheet has curves. The tubes themselves are always a perfect pair; only the resistors and capacitors around them differ when tolerances are on.
- **Tube box:** the tubes follow data sheets, except the current into a grid driven positive, which is a rough figure from the literature. The transformer is a simple model with a core that fills up, without the core's memory; its size and losses are our choice.
- **RE-501, dry sound:** the original has a switch for it; ours is a knob, and the dry sound passes the input amplifier, so it keeps its colour.
- **TB-303 filter:** input, resonance loop and output are a shell of ours.
- **Buchla 259 folder:** the input stage with its two knobs is ours.
- **Echo with one delay chip:** the knobs for time and mix are ours.
- **Deluxe Memory Man:** one resistor is connected otherwise than drawn, because as drawn the second chip would be overdriven 10 to 30 times.
- **E1010:** R112 is 4.7k, not the printed 47k: only then is the treble boost before the chips undone after them. The level meter is left out.
- **RE-501:** the tape itself is fitted to the data sheet of a studio tape, not to the cartridge the machine uses. The inside of its field-effect transistors, how heavy the motor is, how unsteady it runs, how loud the tape hisses and the settings of the trimmers are our choice. Knobs for bias, wear and unsteadiness are additions. The chorus is built part by part, but its clock chip is a formula, a lamp and light-dependent resistor of a common kind stand in for its own, and one tone control does the work of the two in the machine. Reverb, sound on sound and the meter are left out.
- **Tape machine, tape echo with free heads, RE-501:** the tape model follows the data sheet of RTM's SM911: its overload curves at 1 to 16 kHz and three speeds within 0.6 dB rms, its hiss within 0.2 dB. RTM's LPR35 is built from its data sheet too, but takes loud treble better than the sheet says: 2 dB at 10 kHz and 19 cm/s, up to 11 dB at 14 kHz and 9.5 cm/s; the ferric cassette about 3 dB. The 1950s tape, chrome and metal use typical figures, not those of one product. How uneven the coating is, dropouts and the flutter are estimates from textbooks. The amplifiers around the tape are ordinary ones of ours. Print-through is left out.
- **All echoes with chips:** how unsteady the clock is, is our guess.

</details>

<details>
<summary><b>Data sheets and papers behind the chips</b></summary>

- **Vactrols:** VTL5C3 and VTL5C3/2 data sheets (PerkinElmer); [Najnudel, Müller, Hélie and Roze, DAFx 2023](https://hal.science/hal-04452215) (CC BY).
- **Delay chips:** MN3004, MN3005, MN3007 and the clock chip MN3101 (Panasonic), V3205 (CoolAudio); C. Raffel and J. Smith, "Practical Modeling of Bucket-Brigade Device Circuits", DAFx 2010; L. Gabrielli and others, DAFx 2025 (CC BY 4.0).
- **Tape:** SM911, LPR35 and C90 data sheets (RTM); J. Chowdhury, "Real-time Physical Modelling for Analog Tape Machines", DAFx 2019; H. N. Bertram, "Long Wavelength AC Bias Recording Theory", IEEE Trans. Magn. 1974; motor times from J. Downing and C. Terjesen, University of Rochester, 2016.
- **Tubes:** 12AX7 and 6AU6 (Tung-Sol, 1954 and 1960), EF86 (Philips, 1953), 12AT7 (Ei, as ECC81), 2D21 (Tung-Sol, 1958; J. Gewartowski and H. Watson, "Principles of Electron Tubes", 1965); shape of the formulas after K. Dempwolf and U. Zölzer, DAFx 2011; grid current from G. Valley and H. Wallman, "Vacuum Tube Amplifiers", 1948, and [N. Koren](https://www.normankoren.com/Audio/Tubemodspice_article.html).
- **Compander:** NE570 (Philips). **Ring modulator:** [MC1496](https://www.onsemi.com/pdf/datasheet/mc1496-d.pdf) (onsemi).
- **Wasp filter:** CD4069UB (Texas Instruments), CA3080 (Intersil).
- **Three resonators:** checked against G. Richter's simulation (synth-diy list, 2002).

</details>

## For builders

- `circuit_engine/`: the sound, no plugin code. Patches, circuit solver, blocks, parts lists (`circuits/*.json`), control board.
- `circuit_clap/`: the plugin and its window. Build, install, tests and known limits: `circuit_clap/README.md`.
- `release/`: the script that makes a release.
- `circuit_engine/src/netlist.rs`: reads the netlists of your own circuits, see below.

**Your own circuit.** Export the netlist from KiCad (File > Export > Netlist), or take a simple SPICE one. In the plugin choose **+ block > Import a circuit**, pick the file and click which nets are
jacks. You get a block with those jacks and your pots as knobs, a schematic drawn by the program, live voltages, and parts you can change. It is also kept under **+ block > Your circuits**, and projects
and presets carry it along. The drawing may be unfinished; the window lists what was left out or replaced by a similar model. For a chip it does not know,
choose a similar one with the same pins or a wire past it, or teach it with a small text file: [circuit_engine/chips/README.md](circuit_engine/chips/README.md). After a change in KiCad: export, "Read again", "Renew it in the patch".
The same without the plugin: `cd circuit_engine && cargo run --release --example import_netlist -- my_filter.net --in IN=audio --in CV=cv --out OUT`. Such a circuit runs without the generated code the built-in ones have, so it takes more
CPU: a board with a few op-amps about a tenth of a core, a stereo filter with 159 parts more than a whole one at Normal.

**Which parts matter?** Look inside a block and press "What matters?": every part is put a little off its value, and the parts that change the sound most glow. The same for any parts list, also an imported one:

```
cd circuit_engine && cargo run --release --example matter -- paired_ladder cutoff=0.6
cargo run --release --example matter -- ../my_filter.json
cargo run --release --example matter -- paired_ladder builds=60
```

The last line also plays 60 random builds with every part somewhere within its tolerance, and the two with every part off in the same direction.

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
The code is compiled for AVX2 and for AVX-512, and the plugin picks by processor.

### Checking

The circuits are checked against ngspice from the same parts lists, with a tool in the project's lab repo (`audio-tools-avp`).
