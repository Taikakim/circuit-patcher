# Circuit Patcher
A CLAP synth made of circuits, and the same as an effect with an audio input (Circuit Patcher FX). A patch is a set of blocks joined by cables, and a block can be a real circuit solved part by part while
you play: open it, watch the voltages, swap a capacitor. First whole product: the TB-303 sound board (146 parts) with a step sequencer.
Second circuit: the low-pass filter of the ARP 2600 (4072), after the YuSynth clone as documented by Eddy Bergman
(https://www.eddybergman.com/2020/03/synthesizer-build-part-21-arp2600.html). Third: the Digisound-80 oscillator with its AS3340 chip
(https://www.eddybergman.com/2020/01/synthesizer-build-part-18-really-good.html). Also from Eddy Bergman's
pages: the Moog ladder after YuSynth (https://www.eddybergman.com/2019/12/synthesizer-build-part-7-moog-ladder.html), the Yamaha CS filter (the inside of
its chip is partly guessed; https://www.eddybergman.com/2025/02/Yamaha%20CS%20VCF.html), the vactrol filter of Skull & Circuits
(https://www.eddybergman.com/2021/07/synthesizer-build-part-43-vactrol-vcf-1.html), the Steiner-Parker filter after YuSynth
(https://www.eddybergman.com/2020/04/synthesizer-build-part-26-steiner-vcf.html; one resistor of the resonance control is ours), the wavefolder after YuSynth
(https://www.eddybergman.com/2020/04/synthesizer-build-part-28-wavefolder.html), the Monotropa feedback equalizer of
reverselandfill.org (https://www.eddybergman.com/2023/03/Feedbackequalizer.html) and the late MS-20 filter after René Schmitz (https://www.schmitzbits.de/ms20.html,
https://www.eddybergman.com/2019/12/synthesizer-build-part-12-korg-ms20.html; one resistor of the cutoff control is ours).
Three distortion pedals after well-known circuits, on their 9 V battery: a four-transistor fuzz (values from https://generalguitargadgets.com/effects-projects/distortion/big-muff-pi; its later versions from Aion FX's Halo documents, https://aionfx.com),
a 741 with germanium diodes (https://rdehaggart1.github.io/mxrDistortionPlus.html) and an LM308 with a filter (https://github.com/Cushychicken/ltspice-guitar-pedals).
Two low-pass filters with the 3320 chip, whose inside is modelled from its data sheet: the Pro-One's (https://www.eddybergman.com/2019/12/synthesizer-build-part-6-prophet-5.html,
https://electricdruid.net/cem3320-filter-designs/; its cutoff control is borrowed from the other one) and the Digisound 80's (https://www.eddybergman.com/2020/03/synthesizer-build-part-23-digisound-80.html).
The shared-current filter (block `shared_vcf`; presets "Shared-current filter, ducking / growling / broken") is not a copy of anything: an idea of this project, in equations. The louder it rings, the more
of its control current moves from the cutoff to the damping, so it keeps the bass, ducks instead of clipping, and at the right settings plays an octave below the note.
The Metalizer folder after YuSynth (http://yusynth.net/Modular/EN/METALIZER/index.html, https://www.eddybergman.com/2021/03/synthesizer-build-part-41-metalizer-by.html), the precision ADSR envelope
of Kassutronics (https://kassu2000.blogspot.com/2015/05/precision-adsr.html, https://www.eddybergman.com/2025/04/Kassutronic-precision-adsr.html) and a triangle to sine converter after
Thomas Henry (https://www.eddybergman.com/2019/11/synthersizer-build-part-3-triangle-to.html).
The Prism triangle core oscillator is a design by Aidan Taylor (Electric Noodle Box, 2020; https://electricnoodlebox.com/diy-pages/prism-triangle-core-voltage-controlled-oscillator/), open hardware
under the CERN-OHL-W licence (https://github.com/AidanTek/ElectricNoodleBox, https://ohwr.org/cern_ohl_w_v2.txt). Our parts list `circuit_engine/circuits/prism.json` follows that schematic and stays under
that licence; changed: the comparator is drawn as what it does, and the two trimmers are knobs.
The early MS-20 filters follow Korg's service manual (circuit diagram 1); the inside of the Korg35 chip and the idea of how it works are from T. Stinchcombe, "A Study of the Korg MS10 & MS20
Filters", 2006 (https://www.timstinchcombe.co.uk/index.php?pge=korg). One value unreadable in both scans we have, R101, is assumed. Not made or endorsed by Korg.
The low-pass gate follows Thomas White's Resonant Lopass Gate, rev. 3.0 (https://naturalrhythmmusic.com/lopass), after Don Buchla's 292 and with his approval, with David J. Brown's changes
(https://modularsynthesis.com/nrm/lopass/lopass.htm), as shown by Eddy Bergman (https://www.eddybergman.com/2020/10/synthesizer-build-part-35-resonant.html). **Its schematic is marked "Non-Commercial Use Only":
please keep to that with this circuit.** Its vactrols are fitted to the VTL5C3 data sheet; the way of working is after Najnudel, Müller, Hélie and Roze, DAFx 2023 (CC BY; https://hal.science/hal-04452215).
Not made or endorsed by Buchla.
The three resonators follow M. Herrmann's "PS3100 Resonators" v3 (2009, http://www.modular.fonik.de), after the Korg PS-3100. **The documents are marked "for private use only":
please do not sell this design or boards made from it.** They are not included here; the parts list is our own transcription. One resistor
per control jack is ours. Checked against G. Richter's simulation (synth-diy list, 2002); vactrols fitted to PerkinElmer's VTL5C3/2 data sheet. Not made or endorsed by Korg.
The ring modulator follows the YuSynth dual balanced modulator (http://yusynth.net/Modular/EN/RINGMOD/index.html, https://www.eddybergman.com/2020/03/synthesizer-build-part-22-ring.html);
the inside of its chip is from the MC1496 data sheet (https://www.onsemi.com/pdf/datasheet/mc1496-d.pdf).
The West Coast folder follows the timbre circuit of the Buchla 259 as simplified, with values, in F. Esqueda, H. Pöntynen, V. Välimäki and J. D. Parker, "Virtual Analog Buchla 259 Wavefolder",
DAFx-17, 2017 (CC BY; http://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_82.pdf); the input stage with its two knobs is ours.
The Bass++ drum is a design by Thomas Henry and carries his copyright; built by Eddy Bergman (part 59, https://www.eddybergman.com/). Mono, or up to eight voices whose parts differ like those of real units.

This is a free, non-commercial project. If one of these designs is yours and you want its credit changed or the circuit taken out, please open an issue.

- `circuit_engine/`: the sound, no plugin code. Patches, circuit solver, blocks, parts lists (`circuits/*.json`), control board.
- `circuit_clap/`: the plugin and its window. Build, install, tests and known limits: `circuit_clap/README.md`.

      cd circuit_engine && cargo test --release
      cd circuit_clap && cargo test --release && cargo xtask bundle circuit_clap --release

**A new parts list:** run `cargo run --release --example sweep -- <circuit>` first. It tries hundreds of knob settings and shows where the circuit gets expensive
or cannot be solved, before any work goes into its drawing. `bench_whistle -- <circuit> [R17:15k ...]` measures the hard corner with other part values.

**Frozen circuits.** `cargo run --release --example freeze` (in `circuit_engine`) turns the wiring of every circuit into straight-line code,
`src/circuit/bank/frozen/`, about twice as fast as the general solver and up to four times where a circuit uses formulas. Part values,
knobs and tolerances stay adjustable. Run it again after changing a parts list's wiring, a formula or the solver: a test says when. Without
it, or on a processor without AVX2, the general solver plays the circuit, with the same result but slower.

The circuits are checked against ngspice from the same parts lists. That tool and the notes on sources live in the lab repo
`audio-tools-avp`, `scripts/synth_inversion/boomstar_diff/spice/` (`circuit_check.py`, `circuits/*.md`); the design document is
`docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md` in `avp-audio-craft`. This repo was split out of
`audio-tools-avp` on 2026-12-24 with its history.

## Download

Ready-made CLAP and VST3 versions for Linux and Windows: https://github.com/Taikakim/circuit-patcher/releases . How they are built: `vst3/README.md`.
# Circuit Patcher
A CLAP synth made of circuits, and the same as an effect with an audio input (Circuit Patcher FX). A patch is a set of blocks joined by cables, and a block can be a real circuit solved part by part while
you play: open it, watch the voltages, swap a capacitor. First whole product: the TB-303 sound board (146 parts) with a step sequencer.
Second circuit: the low-pass filter of the ARP 2600 (4072), after the YuSynth clone as documented by Eddy Bergman
(https://www.eddybergman.com/2020/03/synthesizer-build-part-21-arp2600.html). Third: the Digisound-80 oscillator with its AS3340 chip
(https://www.eddybergman.com/2020/01/synthesizer-build-part-18-really-good.html). Also from Eddy Bergman's
pages: the Moog ladder after YuSynth (https://www.eddybergman.com/2019/12/synthesizer-build-part-7-moog-ladder.html), the Yamaha CS filter (the inside of
its chip is partly guessed; https://www.eddybergman.com/2025/02/Yamaha%20CS%20VCF.html), the vactrol filter of Skull & Circuits
(https://www.eddybergman.com/2021/07/synthesizer-build-part-43-vactrol-vcf-1.html), the Steiner-Parker filter after YuSynth
(https://www.eddybergman.com/2020/04/synthesizer-build-part-26-steiner-vcf.html; one resistor of the resonance control is ours), the wavefolder after YuSynth
(https://www.eddybergman.com/2020/04/synthesizer-build-part-28-wavefolder.html), the Monotropa feedback equalizer of
reverselandfill.org (https://www.eddybergman.com/2023/03/Feedbackequalizer.html) and the late MS-20 filter after René Schmitz (https://www.schmitzbits.de/ms20.html,
https://www.eddybergman.com/2019/12/synthesizer-build-part-12-korg-ms20.html; one resistor of the cutoff control is ours).
Three distortion pedals after well-known circuits, on their 9 V battery: a four-transistor fuzz (values from https://generalguitargadgets.com/effects-projects/distortion/big-muff-pi; its later versions from Aion FX's Halo documents, https://aionfx.com),
a 741 with germanium diodes (https://rdehaggart1.github.io/mxrDistortionPlus.html) and an LM308 with a filter (https://github.com/Cushychicken/ltspice-guitar-pedals).
Two low-pass filters with the 3320 chip, whose inside is modelled from its data sheet: the Pro-One's (https://www.eddybergman.com/2019/12/synthesizer-build-part-6-prophet-5.html,
https://electricdruid.net/cem3320-filter-designs/; its cutoff control is borrowed from the other one) and the Digisound 80's (https://www.eddybergman.com/2020/03/synthesizer-build-part-23-digisound-80.html).
The shared-current filter (block `shared_vcf`; presets "Shared-current filter, ducking / growling / broken") is not a copy of anything: an idea of this project, in equations. The louder it rings, the more
of its control current moves from the cutoff to the damping, so it keeps the bass, ducks instead of clipping, and at the right settings plays an octave below the note.
The Metalizer folder after YuSynth (http://yusynth.net/Modular/EN/METALIZER/index.html, https://www.eddybergman.com/2021/03/synthesizer-build-part-41-metalizer-by.html), the precision ADSR envelope
of Kassutronics (https://kassu2000.blogspot.com/2015/05/precision-adsr.html, https://www.eddybergman.com/2025/04/Kassutronic-precision-adsr.html) and a triangle to sine converter after
Thomas Henry (https://www.eddybergman.com/2019/11/synthersizer-build-part-3-triangle-to.html).
The Prism triangle core oscillator is a design by Aidan Taylor (Electric Noodle Box, 2020; https://electricnoodlebox.com/diy-pages/prism-triangle-core-voltage-controlled-oscillator/), open hardware
under the CERN-OHL-W licence (https://github.com/AidanTek/ElectricNoodleBox, https://ohwr.org/cern_ohl_w_v2.txt). Our parts list `circuit_engine/circuits/prism.json` follows that schematic and stays under
that licence; changed: the comparator is drawn as what it does, and the two trimmers are knobs.
The early MS-20 filters follow Korg's service manual (circuit diagram 1); the inside of the Korg35 chip and the idea of how it works are from T. Stinchcombe, "A Study of the Korg MS10 & MS20
Filters", 2006 (https://www.timstinchcombe.co.uk/index.php?pge=korg). One value unreadable in both scans we have, R101, is assumed. Not made or endorsed by Korg.
The low-pass gate follows Thomas White's Resonant Lopass Gate, rev. 3.0 (https://naturalrhythmmusic.com/lopass), after Don Buchla's 292 and with his approval, with David J. Brown's changes
(https://modularsynthesis.com/nrm/lopass/lopass.htm), as shown by Eddy Bergman (https://www.eddybergman.com/2020/10/synthesizer-build-part-35-resonant.html). **Its schematic is marked "Non-Commercial Use Only":
please keep to that with this circuit.** Its vactrols are fitted to the VTL5C3 data sheet; the way of working is after Najnudel, Müller, Hélie and Roze, DAFx 2023 (CC BY; https://hal.science/hal-04452215).
Not made or endorsed by Buchla.
The three resonators follow M. Herrmann's "PS3100 Resonators" v3 (2009, http://www.modular.fonik.de), after the Korg PS-3100. **The documents are marked "for private use only":
please do not sell this design or boards made from it.** They are not included here; the parts list is our own transcription. One resistor
per control jack is ours. Checked against G. Richter's simulation (synth-diy list, 2002); vactrols fitted to PerkinElmer's VTL5C3/2 data sheet. Not made or endorsed by Korg.
The ring modulator follows the YuSynth dual balanced modulator (http://yusynth.net/Modular/EN/RINGMOD/index.html, https://www.eddybergman.com/2020/03/synthesizer-build-part-22-ring.html);
the inside of its chip is from the MC1496 data sheet (https://www.onsemi.com/pdf/datasheet/mc1496-d.pdf).
The West Coast folder follows the timbre circuit of the Buchla 259 as simplified, with values, in F. Esqueda, H. Pöntynen, V. Välimäki and J. D. Parker, "Virtual Analog Buchla 259 Wavefolder",
DAFx-17, 2017 (CC BY; http://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_82.pdf); the input stage with its two knobs is ours.
The Bass++ drum is a design by Thomas Henry and carries his copyright; built by Eddy Bergman (part 59, https://www.eddybergman.com/). Mono, or up to eight voices whose parts differ like those of real units.

This is a free, non-commercial project. If one of these designs is yours and you want its credit changed or the circuit taken out, please open an issue.

- `circuit_engine/`: the sound, no plugin code. Patches, circuit solver, blocks, parts lists (`circuits/*.json`), control board.
- `circuit_clap/`: the plugin and its window. Build, install, tests and known limits: `circuit_clap/README.md`.

      cd circuit_engine && cargo test --release
      cd circuit_clap && cargo test --release && cargo xtask bundle circuit_clap --release

**A new parts list:** run `cargo run --release --example sweep -- <circuit>` first. It tries hundreds of knob settings and shows where the circuit gets expensive
or cannot be solved, before any work goes into its drawing. `bench_whistle -- <circuit> [R17:15k ...]` measures the hard corner with other part values.

**Frozen circuits.** `cargo run --release --example freeze` (in `circuit_engine`) turns the wiring of every circuit into straight-line code,
`src/circuit/bank/frozen/`, about twice as fast as the general solver and up to four times where a circuit uses formulas. Part values,
knobs and tolerances stay adjustable. Run it again after changing a parts list's wiring, a formula or the solver: a test says when. Without
it, or on a processor without AVX2, the general solver plays the circuit, with the same result but slower.

The circuits are checked against ngspice from the same parts lists. That tool and the notes on sources live in the lab repo
`audio-tools-avp`, `scripts/synth_inversion/boomstar_diff/spice/` (`circuit_check.py`, `circuits/*.md`); the design document is
`docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md` in `avp-audio-craft`. This repo was split out of
`audio-tools-avp` on 2026-12-24 with its history.
