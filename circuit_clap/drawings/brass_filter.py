#!/usr/bin/env python3
"""Lays out the brassy filter on three pages and writes brass_filter.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("brass_filter")
INSPECTOR = [480, 470, 460, 107]

p = Page("Filter", INSPECTOR)
p.put("R1", 40, 230, "t"); p.name("c1", "R1.0", "up"); p.put("IC_op1", 150, 240); p.wire("p1", "R1.1", "IC_op1.0")
p.put("R2", 72, 275); p.wire("p1", (72, 230), "R2.0"); p.ground("R2.1")
p.wire("p16", "IC_op1.1", (105, 250), (105, 350)); p.put("R4", 150, 300, "t"); p.wire("p16", (105, 300), "R4.0"); p.put("R5", 150, 350, "t"); p.wire("p16", (105, 350), "R5.0"); p.name("lp", "R5.1", "right")
p.wire("hp", "IC_op1.2", (230, 240)); p.wire("hp", "R4.1", (200, 300), (200, 240)); p.name("hp", (215, 240))
# damping: the band-pass goes back to the start
p.wire("p1", (100, 230), (100, 60)); p.put("R3", 330, 60, "tf"); p.wire("p1", (100, 60), "R3.1"); p.put("C2", 330, 106, "tf"); p.wire("p1", (100, 106), "C2.1")
p.put("IC_q", 330, 156, "b"); p.wire("p1", (100, 156), (260, 156)); p.wire("gq", (290, 176), (290, 185)); p.name("gq", (290, 185), "down")
p.wire("bp", "R3.0", (520, 60), (520, 250)); p.wire("bp", "C2.0", (520, 106)); p.wire("bp", (400, 156), (520, 156)); p.name("bp", (520, 60), "right")
for gm, amp, cap, leak, into, mid, out, x, y in (("IC_gm1", "IC_op2", "C3", "R6", "hp", "p14", "bp", 300, 240), ("IC_gm2", "IC_op3", "C4", "R7", "bp", "p11", "lp", 630, 250)):
    p.put(gm, x, y, "b"); p.wire("gm", (x, y + 20), (x, y + 36)); p.name("gm", (x, y + 36), "down")
    p.put(amp, x + 160, y + 10, "u"); p.wire(mid, (x + 70, y), f"{amp}.1"); p.ground(f"{amp}.0")
    p.put(cap, x + 160, y - 40, "t"); p.wire(mid, (x + 100, y), (x + 100, y - 40), f"{cap}.0"); p.wire(out, f"{cap}.1", (x + 220, y - 40)); p.wire(out, f"{amp}.2", (x + 220, y + 10))
    p.put(leak, x, y + 90, "t"); p.wire(into, (x - 85 if x < 500 else x - 95, y), (x - 85 if x < 500 else x - 95, y + 90), f"{leak}.0"); p.wire(mid, f"{leak}.1", (x + 85, y + 90), (x + 85, y))
p.wire("bp", (520, 250), (560, 250)); p.wire("lp", (850, 210), (850, 260), (880, 260)); p.name("lp", (880, 260), "right")
p.zone("Round and round", "blue", [570, 60], [[212, 188, 645, 160]],
       "Two stages in a ring. Before them the high notes are left, between them a band, after them the low ones, all at the same time. The two boxes are "
       "resistors inside the chip that the cutoff control turns.",
       tries=[("C3 C4", 2, "the whole filter an octave lower")])
p.zone("Damping", "pink", [570, 100], [[245, 42, 290, 140]],
       "This part calms the ring. Turning up the resonance takes it away, but R3 always stays: that is why this filter rings and never whistles by itself.",
       tries=[("R3", 2, "it rings nearly twice as strongly at full resonance"), ("C2", 0.1, "the highest notes ring much more")])
p.zone("First amplifier", "green", [30, 392], [[15, 210, 180, 165]],
       "Adds the wave, the damping and the low-pass that comes back.")
for n, x, y in (("p1", 20, 200), ("hp", 212, 262), ("bp", 530, 215), ("lp", 815, 285)):
    p.read(n, x, y)

p = Page("Cutoff and resonance", INSPECTOR, cutoff=[35, 115], cutoff_trim=[35, 200], cv1_amount=[35, 300], cv2_amount=[35, 385], resonance=[645, 115], res_trim=[645, 335])
p.put("R10", 120, 60); p.name("vp", "R10.0"); p.put("P2", 120, 115); p.wire("p2t", "R10.1", "P2.0"); p.ground("P2.2")
p.put("T1", 120, 200); p.name("vp", "T1.0", "right"); p.name("vn", "T1.2", "down")
for ref, node, y in (("P3", "cv1", 300), ("P4", "cv2", 385)):
    p.put(ref, 120, y); p.name(node, f"{ref}.0"); p.ground(f"{ref}.2")
for pot, r, node, y in (("P2", "R11", "p2w", 115), ("T1", "R13", "t1w", 200), ("P3", "R14", "p3w", 300), ("P4", "R15", "p4w", 385)):
    p.put(r, 230, y, "t"); p.wire(node, f"{pot}.1", f"{r}.0"); p.wire("vf", f"{r}.1", (320, y))
p.wire("vf", (320, 115), (320, 385)); p.put("IC_fc", 540, 230, "b"); p.wire("vf", (320, 230), (470, 230))
p.put("R12", 370, 270); p.wire("vf", (370, 230), "R12.0"); p.put("C5", 430, 270); p.wire("vf", (430, 230), "C5.0"); p.ground("R12.1", "C5.1")
p.put("R8", 450, 340, "t"); p.name("voct", "R8.0", "left"); p.wire("kv", "R8.1", (540, 340), (540, 250)); p.put("R9", 500, 380); p.wire("kv", (500, 340), "R9.0"); p.ground("R9.1")
p.wire("gm", (540, 210), (540, 185)); p.name("gm", (540, 185))
p.put("R16", 720, 60); p.name("vp", "R16.0"); p.put("P5", 720, 115, "u"); p.wire("p5t", "R16.1", "P5.2"); p.ground("P5.0")
p.put("R17", 790, 115, "t"); p.wire("p5w", "P5.1", "R17.0"); p.wire("vq", "R17.1", (910, 115))
p.put("R18", 860, 155); p.wire("vq", (860, 115), "R18.0"); p.put("C6", 910, 155); p.wire("vq", (910, 115), "C6.0"); p.ground("R18.1", "C6.1")
p.put("IC_qc", 820, 250, "b"); p.wire("vq", (825, 115), (825, 230)); p.wire("gq", (890, 250), (910, 250)); p.name("gq", (910, 250), "right")
p.put("T2", 720, 335); p.name("vp", "T2.0"); p.wire("q0", "T2.2", (720, 370)); p.wire("q0", "T2.1", (780, 335), (780, 270)); p.wire("q0", (755, 335), (755, 370), (720, 370)); p.put("IC_rq", 720, 400); p.wire("q0", (720, 370), "IC_rq.0"); p.ground("IC_rq.1")
p.zone("Everything that moves the cutoff", "amber", [165, 26], [[75, 34, 262, 385]],
       "Three knobs and two inputs are shrunk to less than half a volt. In the chip, 46 mV more is an octave more.",
       tries=[("R12", 0.5, "every knob and input here counts about half as much")])
p.zone("The keyboard's own pin", "violet", [370, 426], [[385, 322, 170, 85]],
       "The original feeds this pin a voltage that doubles every octave. Eddy Bergman's version gives it 1 V per octave, like other synths, and reports that it follows the keys.")
p.zone("Resonance, upside down", "pink", [765, 26], [[665, 34, 275, 160]],
       "Full voltage is full damping, so the pot is wired the other way round: turned up means less voltage.")
for n, x, y in (("vf", 375, 215), ("gm", 550, 196), ("vq", 835, 102), ("gq", 880, 285)):
    p.read(n, x, y)

p = Page("Input and output", INSPECTOR, level=[35, 95], mode=[340, 465], gain=[660, 345])
p.put("P1", 100, 95); p.name("in", "P1.0"); p.ground("P1.2"); p.put("A1a", 220, 105); p.wire("p1w", "P1.1", "A1a.0")
p.wire("a1", "A1a.1", (175, 115), (175, 145), (270, 145), (270, 105)); p.wire("a1", "A1a.2", (300, 105)); p.put("C1", 320, 105, "t"); p.wire("c1", "C1.1", (370, 105)); p.name("c1", (370, 105), "right")
for n, c, r, y in (("hp", "C7", "R19", 220), ("bp", "C8", "R20", 300), ("lp", "C9", "R21", 380)):
    p.put(c, 120, y, "t"); p.name(n, f"{c}.0", "left"); p.put(r, 190, y + 32); p.wire(f"{n}_out", (190, y), f"{r}.0"); p.ground(f"{r}.1")
    p.put(f"S1_{n}", 340, y, "t"); p.wire(f"{n}_out", f"{c}.1", f"S1_{n}.0"); p.name(f"{n}_out", (260, y)); p.wire("sw", f"S1_{n}.1", (410, y))
p.wire("sw", (410, 220), (410, 380)); p.put("A1b", 510, 300); p.wire("sw", (410, 290), "A1b.0")
p.wire("a2", "A1b.1", (460, 310), (460, 350)); p.put("R22", 460, 385); p.wire("a2", (460, 350), "R22.0"); p.ground("R22.1")
p.put("R23", 520, 350, "t"); p.wire("a2", (460, 350), "R23.0"); p.put("P6", 590, 330); p.wire("g1", "R23.1", "P6.2")
p.wire("a2o", "A1b.2", (660, 300)); p.wire("a2o", (590, 300), "P6.0"); p.wire("a2o", "P6.1", (625, 330), (625, 300)); p.put("R24", 680, 300, "t"); p.wire("out", "R24.1", (730, 300)); p.name("out", (730, 300), "right")
p.zone("Level", "green", [130, 40], [[72, 58, 325, 100]],
       "This filter clips early. A strong wave needs turning down here, or its resonance has no room left.")
p.zone("Three filters at once", "blue", [90, 176], [[85, 188, 340, 238]],
       "The chip makes high-pass, band-pass and low-pass together. The switch picks one; the three outputs of the block give you all of them.")
p.zone("Output level", "amber", [570, 260], [[440, 275, 320, 135]],
       "Two to four times louder, by the gain knob.",
       tries=[("R22", 2, "the lowest gain goes from 2 to 1.5 times")])
for n, x, y in (("a1", 275, 160), ("sw", 418, 325), ("a2o", 632, 322)):
    p.read(n, x, y)

save("brass_filter")
