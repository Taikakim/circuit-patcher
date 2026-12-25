#!/usr/bin/env python3
"""Lays out the YuSynth wavefolder on two pages and writes wavefolder.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("wavefolder")
INSPECTOR = [480, 470, 460, 107]

p = Page("Folds", INSPECTOR, shape=[45, 340])
Y = [444 - 46 * i for i in range(9)]
nodes = ["f"] + [f"l{i}" for i in range(1, 9)]
for i in range(8):
    p.put(f"D{3 + 2 * i}", 400, Y[i] - 23, "u"); p.put(f"D{4 + 2 * i}", 440, Y[i] - 23)
for i, n in enumerate(nodes):
    lo, hi = (Y[i] if i == 0 else Y[i] + 3), (Y[i] if i == 8 else Y[i] - 3)
    p.wire(n, (400, lo), (400, hi)); p.wire(n, (440, lo), (440, hi)); p.wire(n, (400, Y[i]), (440, Y[i]))
for i, ref in ((2, "R18"), (4, "R19"), (6, "R20"), (8, "R21")):
    p.put(ref, 330, Y[i], "tf"); p.wire(nodes[i], (400, Y[i]), f"{ref}.0"); p.wire("x", f"{ref}.1", (270, Y[i]))
for i, ref in ((1, "R22"), (3, "R23"), (5, "R24"), (7, "R25")):
    p.put(ref, 510, Y[i], "t"); p.wire(nodes[i], (440, Y[i]), f"{ref}.0"); p.wire("y", f"{ref}.1", (570, Y[i]))
p.wire("x", (270, Y[8]), (270, Y[2])); p.wire("y", (570, 40), (570, Y[1]))
p.put("U1b", 170, 220, "fu"); p.wire("x", (270, 210), "U1b.1"); p.ground("U1b.0"); p.put("R16", 170, 150, "tf"); p.wire("x", (230, 210), (230, 150), "R16.0"); p.wire("bo", "R16.1", (110, 150), (110, 220)); p.wire("bo", "U1b.2", (80, 220)); p.name("bo", (80, 220), "left")
p.put("P2", 100, 340); p.put("R15", 170, 320, "t"); p.wire("sh", "P2.0", "R15.0"); p.wire("sh", "P2.1", (135, 340), (135, 320)); p.wire("x", "R15.1", (270, 320))
p.wire("f", "P2.2", (100, 444)); p.wire("f", (60, 444), (400, 444)); p.name("f", (60, 444), "left")
p.put("R17", 510, 40, "t"); p.name("bo", "R17.0", "left"); p.wire("y", "R17.1", (570, 40))
p.put("U1a", 665, 210, "u"); p.wire("y", (570, 200), "U1a.1"); p.ground("U1a.0"); p.wire("y", (605, 200), (605, 70)); p.wire("ao", (725, 70), (725, 210))
p.put("R26", 665, 150, "t"); p.put("D19", 665, 110, "t"); p.put("D20", 665, 70, "tf")
for ref, a, b, y in (("R26", 0, 1, 150), ("D19", 0, 1, 110), ("D20", 1, 0, 70)):
    p.wire("y", (605, y), f"{ref}.{a}"); p.wire("ao", f"{ref}.{b}", (725, y))
p.put("R27", 770, 210, "t"); p.wire("ao", "U1a.2", "R27.0"); p.put("U1d", 855, 220, "u"); p.wire("om", "R27.1", "U1d.1"); p.ground("U1d.0")
p.put("R28", 855, 150, "t"); p.wire("om", (805, 210), (805, 150), "R28.0"); p.wire("oo", "R28.1", (905, 150), (905, 220)); p.wire("oo", "U1d.2", (905, 220)); p.put("R29", 905, 270); p.wire("oo", (905, 220), "R29.0"); p.wire("out", "R29.1", (905, 310)); p.name("out", (905, 310), "down")
p.zone("A ladder of diodes", "blue", [300, 30], [[310, 60, 225, 392]],
       "As the wave rises, one rung after another starts to conduct. Every other rung pulls the output the opposite way, so the wave turns back on itself: a fold.")
p.zone("Plain wave", "green", [70, 275], [[75, 298, 130, 72]],
       "Shape decides how much of the unfolded wave is mixed in. Less of it, and the folds dominate.")
p.zone("Turned over", "violet", [100, 105], [[95, 125, 150, 130]],
       "The rungs on the left end here and are turned upside down before they join the ones on the right.")
p.zone("Sum and output", "amber", [640, 30], [[590, 42, 340, 220]],
       "Two diodes round off what is too loud; that adds to the character.", tries=[("R28", 2, "twice as loud")])
for n, x, y in (("f", 200, 430), ("ao", 735, 245), ("l4", 455, 254)):
    p.read(n, x, y)

p = Page("How far it folds", INSPECTOR, symmetry=[350, 60], silence=[45, 420], cv_amount=[375, 290], range=[375, 380])
p.put("R3", 80, 200, "t"); p.name("in", "R3.0", "left"); p.put("Q1", 210, 200); p.wire("b1", "R3.1", "Q1.1"); p.put("R4", 140, 240); p.wire("b1", (140, 200), "R4.0"); p.ground("R4.1")
p.put("Q2", 320, 200, "f"); p.ground("Q2.1"); p.wire("em", "Q1.2", (220, 245), (310, 245), "Q2.2")
p.put("R5", 220, 130); p.put("R6", 310, 130); p.wire("c1", "R5.1", "Q1.0"); p.wire("c2", "R6.1", "Q2.0"); p.put("A1", 265, 80, "tf"); p.wire("al", "A1.2", (220, 80), "R5.0"); p.wire("ar", "A1.0", (310, 80), "R6.0"); p.name("vp15", "A1.1")
p.wire("c1", (220, 165), (195, 165)); p.name("c1", (195, 165), "left")
p.put("R35", 265, 280); p.wire("em", (265, 245), "R35.0"); p.put("R36", 265, 355); p.wire("e3", "R35.1", "R36.0"); p.name("vn15", "R36.1", "down"); p.put("Q3", 200, 335, "u"); p.wire("e3", "Q3.2", (265, 315)); p.ground("Q3.0")
p.put("R33", 110, 335, "t"); p.name("uo", "R33.0", "left"); p.wire("b3", "R33.1", "Q3.1"); p.put("R34", 155, 375, "u"); p.wire("b3", "R34.1", (155, 335)); p.put("A2", 100, 420); p.wire("a2w", "A2.1", (155, 420), "R34.0"); p.name("vp15", "A2.0"); p.name("vn15", "A2.2", "down")
p.put("R7", 420, 110, "t"); p.name("c1", "R7.0", "left"); p.put("R8", 420, 170, "t"); p.wire("c2", (310, 170), "R8.0"); p.put("U2a", 540, 160, "u"); p.wire("dm", "R7.1", (480, 110), (480, 150), "U2a.1"); p.wire("dp", "R8.1", "U2a.0"); p.put("R9", 470, 210); p.wire("dp", (470, 170), "R9.0"); p.ground("R9.1")
p.put("R10", 540, 90, "t"); p.wire("dm", (480, 110), (480, 90), "R10.0"); p.wire("do", "R10.1", (595, 90), (595, 160)); p.put("R11", 640, 160, "t"); p.wire("do", "U2a.2", "R11.0")
p.put("U1c", 760, 170, "u"); p.wire("lm", "R11.1", "U1c.1"); p.ground("U1c.0"); p.wire("lm", (690, 160), (690, 40)); p.put("R12", 760, 120, "t"); p.wire("lm", (690, 120), "R12.0"); p.put("D1", 760, 80, "t"); p.wire("lm", (690, 80), "D1.0"); p.put("D2", 760, 40, "tf"); p.wire("lm", (690, 40), "D2.1")
p.wire("k", "D2.0", (820, 40), (820, 80)); p.wire("k", "D1.1", (900, 80)); p.put("R13", 900, 115); p.wire("k", (900, 80), "R13.0"); p.ground("R13.1"); p.put("R14", 850, 130, "u"); p.wire("k", "R14.1", (850, 80)); p.wire("f", "R14.0", (850, 170))
p.wire("f", "R12.1", (815, 120), (815, 170)); p.wire("f", "U1c.2", (890, 170)); p.name("f", (890, 170), "right")
for pot, r, top, w, y in (("P3", "R30", "cv", "p3w", 290), ("P1", "R31", "vp15", "p1w", 380)):
    p.put(pot, 440, y); p.name(top, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 510, y, "t"); p.wire(w, f"{pot}.1", f"{r}.0"); p.wire("um", f"{r}.1", (560, y))
p.wire("um", (560, 265), (560, 380)); p.put("U2b", 640, 330, "u"); p.wire("um", (560, 320), "U2b.1"); p.ground("U2b.0"); p.put("R32", 640, 265, "t"); p.wire("um", (560, 265), "R32.0"); p.wire("uo", "R32.1", (695, 265), (695, 330)); p.wire("uo", "U2b.2", (710, 330)); p.name("uo", (710, 330), "right")
for ref, node, y in (("VP", "vp15", 330), ("VN", "vn15", 395)):
    p.put(ref, 830, y, "b"); p.wire(node, (900, y), (915, y)); p.name(node, (915, y), "right")
p.zone("Volume before folding", "blue", [120, 60], [[165, 68, 180, 190]],
       "A pair of transistors shares one current. More current, a louder wave, more folds: this is why turning it up changes the tone and hardly the level.",
       tries=[("R4", 0.5, "half the drive, fewer folds")])
p.zone("Range and CV", "amber", [440, 240], [[415, 250, 290, 158]],
       "An envelope or a slow LFO in the CV jack sweeps the folds. This is the sound to try first.")
p.zone("Silence", "violet", [30, 285], [[65, 300, 165, 160]],
       "Set the trimmer so that the module is just silent with range at zero and nothing in the CV jack.")
p.zone("Soft limit", "green", [700, 20], [[680, 28, 245, 160]],
       "Holds very loud waves back so the ladder is not driven far past its last rung.")
for n, x, y in (("do", 600, 180), ("em", 230, 262), ("uo", 640, 365)):
    p.read(n, x, y)

save("wavefolder")
