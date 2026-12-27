#!/usr/bin/env python3
"""Lays out the Synthex filter on five pages and writes synthex_vcf.json next to this file; see page.py and chip3320.py."""
from page import Page, save, start
from chip3320 import rails, resonance, stage

start("synthex_vcf")
INSPECTOR = [480, 470, 460, 107]

p = Page("Switches at the input", INSPECTOR, mode=[60, 440])
p.name("in", (40, 90), "left"); p.wire("in", (40, 90), (80, 90)); p.put("SB1", 100, 90, "t"); p.wire("b1", "SB1.1", (150, 90)); p.put("R1", 170, 90, "t"); p.wire("b2", "R1.1", (220, 90)); p.put("C5", 240, 90, "t"); p.wire("i1", "C5.1", (300, 90)); p.name("i1", (300, 90), "right")
p.wire("in", (60, 90), (60, 180), (80, 180)); p.put("R2", 100, 180, "t"); p.wire("h1", "R2.1", (300, 180)); p.name("h1", (300, 180), "right"); p.put("SB2", 200, 220); p.wire("h1", (200, 180), "SB2.0"); p.ground("SB2.1")
p.name("o1", (430, 90), "left"); p.wire("o1", (430, 90), (480, 90)); p.put("R4", 500, 90, "t"); p.wire("j", "R4.1", (700, 90)); p.put("D1", 570, 130, "u"); p.wire("j", (570, 90), "D1.1"); p.ground("D1.0"); p.put("R5", 640, 130); p.wire("j", (640, 90), "R5.0"); p.name("vn12", "R5.1", "down"); p.put("SA1", 720, 90, "t"); p.wire("i2", "SA1.1", (800, 90)); p.name("i2", (800, 90), "right")
p.wire("o1", (450, 90), (450, 300), (480, 300)); p.put("Q1", 500, 300, "u"); p.name("vn12", "Q1.0", "down"); p.put("R6", 510, 240); p.name("vp12", "R6.0"); p.wire("e", "R6.1", "Q1.2"); p.wire("e", (510, 270), (600, 270)); p.put("R7", 620, 270, "t"); p.wire("h2", "R7.1", (800, 270)); p.name("h2", (800, 270), "right"); p.put("SA2", 720, 310); p.wire("h2", (720, 270), "SA2.0"); p.ground("SA2.1")
p.zone("Stage 1: low or high", "blue", [60, 275], [[45, 60, 275, 190]], "One stage can be a low-pass or a high-pass. Sound that goes in at its input is a low-pass. Sound that pushes the foot of its capacitor is a high-pass. In modes 1 and 2 the upper way is open and the capacitor's foot is grounded, in 3 and 4 the lower way.",
       tries=[("R1", 2, "the low-pass half as loud")])
p.zone("Stage 2: low or high", "green", [600, 202], [[425, 60, 390, 125], [425, 215, 390, 120]], "The same choice once more. Mode 1 has both as low-pass, mode 2 the first low and the second high: a band-pass. Modes 3 and 4 have both as high-pass. The transistor only gives the capacitor enough current.")

p = Page("Stages 1 and 2", INSPECTOR)
stage(p, 1, 110, "R3", "C1", foot="h1"); stage(p, 2, 330, "R8", "C2", foot="h2"); p.put("D2", 790, 385, "u"); p.wire("o2", (790, 330), "D2.1"); p.ground("D2.0")
p.zone("One stage", "blue", [330, 20], [[185, 40, 575, 155]], "The chip sends the capacitor more or less current until the output and the input agree. How much more is what the cutoff control sets: more current, faster, brighter.",
       tries=[("C1 C2 C3 C4", 2, "the whole filter an octave lower")])
p = Page("Stages 3 and 4", INSPECTOR)
stage(p, 3, 110, "R11", "C3", (("R9", "o2", 0),), "R10", "vn12"); stage(p, 4, 330, "R14", "C4", (("R12", "o3", 0),), "R13", "vn12")
p.zone("Always low-pass", "violet", [70, 420], [[185, 40, 575, 155], [185, 260, 575, 155]], "These two only play in modes 1 and 3. The drawing prints 820k for the resistor over stage 3; with that its output would have to rest at 40 V, so we took 82k as in the others.")

p = Page("Output and resonance", INSPECTOR, resonance=[60, 420])
for sw, src, x, rout, y in (("SD", "o2", "x2", "R15", 40), ("SC", "o4", "x4", "R17", 145), ("SA3", "o4", "x1", "R19", 250)):
    p.put(sw, 100, y, "t"); p.name(src, f"{sw}.0", "left"); p.put(rout, 220, y, "t"); p.wire(x, f"{sw}.1", f"{rout}.0"); p.wire("ob", f"{rout}.1", (400, y)); p.wire(x, (150, y), (150, y + 50), (170 if sw == "SC" else 200, y + 50))
p.put("R16", 220, 90, "t"); p.wire("rb", "R16.1", (320, 90)); p.put("RT1", 190, 195, "t"); p.put("R18", 260, 195, "t"); p.wire("xt", "RT1.1", "R18.0"); p.wire("rb", "R18.1", (320, 195)); p.put("R20", 220, 300, "t"); p.wire("rb", "R20.1", (320, 300)); p.wire("rb", (320, 90), (320, 345)); p.wire("ob", (400, 40), (400, 250))
p.put("C7", 450, 120, "t"); p.wire("ob", (400, 120), "C7.0"); p.put("IC2a", 550, 130, "u"); p.wire("sm", "C7.1", "IC2a.1"); p.ground("IC2a.0"); p.put("R22", 550, 60, "t"); p.wire("sm", (490, 120), (490, 60), "R22.0"); p.wire("so", "R22.1", (610, 60), (610, 130)); p.put("R23", 660, 130, "t"); p.wire("so", "IC2a.2", "R23.0"); p.wire("out", "R23.1", (720, 130)); p.name("out", (720, 130), "right")
p.wire("rb", (320, 345), (340, 345)); p.put("C6", 360, 345, "t"); p.put("IC_rin", 440, 385); p.wire("q", (440, 345), "IC_rin.0"); p.ground("IC_rin.1"); p.put("IC_res", 600, 345, "b"); p.wire("q", "C6.1", (530, 345)); p.wire("i1", (670, 345), (700, 345)); p.name("i1", (700, 345), "right")
p.put("RES_CV", 160, 420, "b"); p.wire("rv", (230, 420), (260, 420)); p.put("RT2", 280, 420, "t"); p.put("R21", 360, 420, "t"); p.wire("rt", "RT2.1", "R21.0"); p.wire("rc", "R21.1", (600, 420), (600, 365)); p.wire("rc", (600, 420), (760, 420), (760, 390)); p.put("IC_rc", 800, 390, "t"); p.wire("rc", (760, 390), "IC_rc.0"); p.ground("IC_rc.1")
p.zone("Where it leaves", "green", [430, 200], [[75, 20, 340, 42], [75, 125, 340, 42], [75, 230, 340, 42]], "Modes 2 and 4 are done after two stages, modes 1 and 3 after four. Each way out has its own resistor, so each has its own loudness.", tries=[("R19", 2, "the low-pass half as loud")])
p.zone("The way back", "pink", [500, 290], [[180, 70, 120, 42], [165, 175, 140, 42], [180, 280, 120, 42], [335, 318, 345, 95]], "Each way out also has its own resistor back to the first stage. The three are chosen well: every mode starts to whistle at the same place of the knob, 0.8.", tries=[("R20", 2, "too little comes back: the low-pass does not whistle")])
p.read("so", 620, 165); p.read("rc", 470, 440)

p = Page("Cutoff control", INSPECTOR, cutoff=[40, 80], cv1_amount=[40, 250], cv2_amount=[40, 330])
for pot, top, w, r, y in (("RV1", "vp12", "cw", "R24", 80), ("RV2", "cv1", "v1w", "R26", 250), ("RV3", "cv2", "v2w", "R27", 330)):
    p.put(pot, 120, y); p.name(top, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 230, y, "t"); p.wire(w, f"{pot}.1", f"{r}.0"); p.wire("cs", f"{r}.1", (300, y))
for r, node, y in (("R28", "vn12", 138), ("R25", "voct", 190)):
    p.put(r, 230, y, "t"); p.name(node, f"{r}.0", "left"); p.wire("cs", f"{r}.1", (300, y))
p.wire("cs", (300, 80), (300, 330)); p.put("IC2b", 480, 230, "u"); p.wire("cs", (300, 220), "IC2b.1"); p.ground("IC2b.0"); p.put("R29", 480, 150, "t"); p.wire("cs", (300, 150), "R29.0"); p.wire("co", "R29.1", (570, 150), (570, 230))
p.put("R30", 640, 230, "t"); p.wire("co", "IC2b.2", "R30.0"); p.put("R31", 710, 270); p.wire("fc", "R30.1", (750, 230)); p.wire("fc", (710, 230), "R31.0"); p.ground("R31.1"); p.put("IC_a", 820, 230, "b"); p.wire("ica", (820, 210), (820, 190)); p.name("ica", (820, 190)); p.read("co", 480, 275); p.read("fc", 695, 300, "left")
rails(p, 540, 380, "vp12", "vn12")
p.zone("Everything that moves the cutoff", "amber", [160, 25], [[75, 38, 240, 340]], "Ours, because the drawing starts at the next resistor: a knob, the keyboard and two inputs, one octave per volt.", tries=[("R25", 2, "the keyboard moves the cutoff half as far")])
p.zone("Upside down", "blue", [420, 300], [[385, 110, 200, 150]], "The chip gets darker with more voltage. This amplifier turns the sum over.")
p.zone("18 thousandths of a volt", "violet", [640, 60], [[610, 180, 290, 115]], "That is one octave at the chip's pin. From here on the values are the Synthex's.")
save("synthex_vcf")
