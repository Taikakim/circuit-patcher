#!/usr/bin/env python3
"""Lays out the Chip 80-6 filter on five pages and writes chip_vcf.json next to this file; see page.py and chip3320.py."""
from page import Page, save, start
from chip3320 import control, rails, resonance, stage

start("chip_vcf")
INSPECTOR = [480, 470, 460, 107]

p = Page("Stages 1 and 2", INSPECTOR)
stage(p, 1, 110, "R21", "C9"); stage(p, 2, 330, "R24", "C8", (("R23", "o1", 0),), "R22")
p.zone("One stage", "blue", [330, 20], [[185, 40, 575, 155]],
       "The chip sends the capacitor more or less current until the output and the input agree. How much more is what the cutoff control sets: more current, faster, brighter.",
       tries=[("C8 C9 C10 C11", 2, "the whole filter an octave lower")])
p.zone("Resting current", "violet", [70, 420], [[120, 345, 60, 60]],
       "Every output rests at 6.9 V, not at zero. This resistor takes away what that would push into the next stage.")
p = Page("Stages 3 and 4", INSPECTOR)
stage(p, 3, 110, "R29", "C10", (("R30", "o2", 0),), "R28"); stage(p, 4, 330, "R26", "C11", (("R27", "o3", 0),), "R25")

p = Page("Resonance", INSPECTOR, resonance=[60, 330])
p.put("C12", 90, 130, "t"); p.name("o4", "C12.0", "left"); p.put("R32", 180, 130, "t"); p.wire("qa", "C12.1", "R32.0"); p.put("IC_rin", 260, 170); p.wire("q", (260, 130), "IC_rin.0"); p.ground("IC_rin.1")
resonance(p, 420, 130, "R32.1", (260, 330)); p.put("R6", 130, 260); p.name("vp15", "R6.0"); p.put("RV3", 130, 330); p.wire("rt", "R6.1", "RV3.0"); p.ground("RV3.2"); p.put("R7", 240, 330, "t"); p.wire("rw", "RV3.1", "R7.0")
rails(p, 700, 130)
p.zone("The way back", "pink", [250, 60], [[65, 105, 435, 100]],
       "The output returns to the first stage. By the data sheet's curve it whistles from about 0.7 of the knob. Eddy Bergman's whistles only nearly at the top; chips differ by 20 % either way.", tries=[("R32", 2, "too little comes back: no whistle")])
p.read("rc", 275, 350)

p = Page("Input and output", INSPECTOR, level=[40, 140], level2=[40, 230], offset=[90, 440])
for pot, jack, w, r, y in (("RV1", "in", "l1", "R1", 140), ("RV2", "in2", "l2", "R2", 230)):
    p.put(pot, 100, y); p.name(jack, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 170, y, "t"); p.wire(w, f"{pot}.1", f"{r}.0"); p.wire("im", f"{r}.1", (220, y))
p.wire("im", (220, 38), (220, 230)); p.put("IC1", 320, 150, "u"); p.wire("im", (220, 140), "IC1.1"); p.put("R4", 260, 200); p.wire("ip", "IC1.0", (260, 160), "R4.0"); p.ground("R4.1")
p.put("R5", 320, 90, "t"); p.wire("im", (220, 90), "R5.0"); p.put("C5", 320, 38, "t"); p.wire("im", (220, 38), "C5.0"); p.wire("io", "C5.1", (385, 38), (385, 150)); p.wire("io", "R5.1", (385, 90))
p.put("C7", 440, 150, "t"); p.wire("io", "IC1.2", "C7.0"); p.put("R20", 520, 150, "t"); p.wire("a", "C7.1", "R20.0"); p.wire("i1", "R20.1", (575, 150)); p.name("i1", (575, 150), "right")
p.put("R16", 100, 350, "t"); p.name("o4", "R16.0", "left"); p.put("IC2a", 300, 360, "u"); p.wire("om", "R16.1", "IC2a.1"); p.ground("IC2a.0"); p.put("R17", 160, 390); p.wire("om", (160, 350), "R17.0")
p.put("RV8", 160, 450); p.wire("tz", "R17.1", "RV8.0"); p.wire("tz", "RV8.1", (205, 450), (205, 420), (160, 420)); p.name("vn15", "RV8.2", "down")
p.put("R18", 300, 305, "t"); p.wire("om", (230, 350), (230, 305), "R18.0"); p.put("C6", 300, 258, "t"); p.wire("om", (230, 305), (230, 258), "C6.0"); p.wire("ao", "C6.1", (365, 258), (365, 360)); p.wire("ao", "R18.1", (365, 305))
p.put("R19", 430, 360, "t"); p.wire("ao", "IC2a.2", "R19.0"); p.wire("out", "R19.1", (480, 360)); p.name("out", (480, 360), "right")
p.zone("A third", "green", [420, 60], [[245, 20, 150, 202]], "Synth waves are too big for the chip, so they go in at a third.", tries=[("R5", 2, "twice as loud into the chip, more distortion")])
p.zone("Three times", "amber", [420, 260], [[240, 240, 135, 145]], "And come out three times bigger.")
p.zone("Resting voltage", "violet", [240, 445], [[135, 370, 85, 115]], "The chip rests at 6.9 V. This path takes it away again; set the trimmer for 0 V at the output.")
p.read("io", 395, 190); p.read("ao", 380, 395)

p = Page("Cutoff control", INSPECTOR, cutoff=[40, 80], fine=[40, 330], cv1_amount=[40, 250], voct_trim=[500, 85])
control(p, (("RV5", "vp15", "cw", "R9", 80), ("RV4", "cv1", "v1w", "R10", 250), ("RV6", "vp15", "fw", "R8", 330)), (("R12", "vn15", 138), ("R11", "voct", 190)), "R14", "R15")
p.zone("Everything that moves the cutoff", "amber", [160, 25], [[75, 38, 240, 340]],
       "Two knobs, keyboard and modulation meet on one wire, each through its own resistor. A smaller resistor has more say.",
       tries=[("R11", 2, "the keyboard moves the cutoff half as far")])
p.zone("Upside down", "blue", [420, 300], [[385, 110, 200, 150]], "The chip gets darker with more voltage. This amplifier turns the sum over.")
p.zone("18 thousandths of a volt", "violet", [640, 310], [[610, 180, 290, 115]], "That is one octave at the chip's pin.")
save("chip_vcf")
