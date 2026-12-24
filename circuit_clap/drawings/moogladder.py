#!/usr/bin/env python3
"""Lays out the Moog ladder filter on three pages and writes moogladder.json next to this file; see page.py and tb303.py."""
from page import Page, save, start

start("moogladder")
INSPECTOR = [480, 470, 460, 107]

p = Page("Ladder", INSPECTOR, res_trim=[690, 410])
rows = (("U1a", "b4", 90), ("Q6 Q7", "b3", 180), ("Q4 Q5", "b2", 270), ("Q2 Q3", "b1", 360), ("U1b", "", 450))
for i, (name, base, y) in enumerate(rows):
    left, right = name.split() if " " in name else (name + "_l", name + "_r")
    p.put(left, 300, y); p.put(right, 440, y, "f")
    if base:
        p.name(base, f"{right}.1", "right")
    if i:
        n, above = f"c{8 - i}", (rows[i - 1][0].split() if " " in rows[i - 1][0] else ["U1a_l", "U1a_r"])
        for side, q, a, x in (("l", left, above[0], 310), ("r", right, above[1], 430)):
            p.wire(n + side, f"{a}.2", f"{q}.0")
        cap = f"C{8 - i}"
        p.put(cap, 370, y - 45, "t"); p.wire(n + "l", (310, y - 45), f"{cap}.0"); p.wire(n + "r", f"{cap}.1", (430, y - 45))
p.name("vp15", "U1a_l.0"); p.name("vp15", "U1a_r.0")
p.wire("c7l", (310, 135), (260, 135)); p.name("c7l", (260, 135), "left"); p.wire("c7r", (430, 135), (490, 135)); p.name("c7r", (490, 135), "right")
# the chain that holds each pair of bases still
p.put("R22", 180, 60); p.name("vp15", "R22.0"); p.wire("b4", "R22.1", (180, 90)); p.wire("b4", (180, 90), "U1a_l.1"); p.name("b4", (180, 90), "left")
for r, above, below, y in (("R21", "b4", "b3", 135), ("R20", "b3", "b2", 225), ("R19", "b2", "b1", 315)):
    p.put(r, 180, y); p.wire(above, (180, y - 45), f"{r}.0"); p.wire(below, f"{r}.1", (180, y + 45))
for b, q, y in (("b3", "Q6", 180), ("b2", "Q4", 270), ("b1", "Q2", 360)):
    p.wire(b, (180, y), f"{q}.1"); p.name(b, (180, y), "left")
p.put("R17", 180, 395); p.wire("b1", (180, 360), "R17.0"); p.wire("vb", "R17.1", (180, 430))
p.wire("vb", (50, 430), (210, 430)); p.name("vb", (50, 430), "left")
p.put("R14", 80, 465); p.wire("vb", (80, 430), "R14.0"); p.put("C8", 150, 465); p.wire("vb", (150, 430), "C8.0"); p.ground("R14.1", "C8.1")
# the wave comes in at the bottom left, the resonance at the bottom right
p.put("R15", 230, 430, "tf"); p.wire("bl", "R15.0", (265, 430), (265, 450)); p.wire("bl", (265, 450), "U1b_l.1")
p.put("R6", 70, 540, "t"); p.name("u3o", "R6.0", "left"); p.put("C3", 150, 540, "t"); p.wire("c3", "R6.1", "C3.0"); p.wire("bl", "C3.1", (265, 540), (265, 450))
p.wire("em", "U1b_l.2", (310, 495), (430, 495), "U1b_r.2"); p.put("R16", 370, 515); p.name("cs", "R16.1", "down")
p.put("T3", 520, 410, "f"); p.wire("br", "U1b_r.1", (480, 450), (480, 410), "T3.1"); p.name("rf", "T3.0"); p.put("R18", 580, 430, "t"); p.wire("rt", "T3.2", "R18.0"); p.name("vb", "R18.1", "right")
p.zone("The ladder", "blue", [530, 60], [[235, 110, 270, 290]],
       "Each rung is a pair of transistors with a capacitor across it. The more current runs down the ladder, the faster every capacitor fills: a higher "
       "cutoff. Four rungs make 24 dB per octave.",
       tries=[("C4 C5 C6 C7", 2, "the whole filter an octave lower")])
p.zone("Where the wave gets in", "green", [530, 120], [[212, 412, 252, 112]],
       "The bottom pair shares out one current between the two sides, following the wave. A loud wave sends all of it to one side: that is the soft, round "
       "distortion of this filter.")
p.zone("Fixed voltages", "violet", [530, 180], [[30, 36, 190, 450]],
       "A chain of resistors tells each rung how high it sits. They do nothing to the sound until one of them is far off.")
p.zone("Resonance comes back here", "pink", [530, 240], [[470, 375, 175, 72]],
       "The output returns to the other side of the bottom pair, against the wave. The trimmer decides how early the whistle starts.",
       tries=[("R18", 0.5, "it never gets as far as whistling")])
for n, x, y in (("b4", 215, 76), ("b1", 215, 346), ("c7l", 235, 118), ("em", 385, 484)):
    p.read(n, x, y)

p = Page("Input and output", INSPECTOR, level=[32, 145], level2=[32, 255], resonance=[915, 60])
for ref, r, y, node, wiper in (("P1", "R3", 90, "in", "p1w"), ("P2", "R4", 200, "in2", "p2w")):
    p.put(ref, 80, y); p.name(node, f"{ref}.0"); p.ground(f"{ref}.2")
    p.put(r, 150, y, "t"); p.wire(wiper, f"{ref}.1", f"{r}.0")
p.put("U3b", 270, 150, "u"); p.wire("u3m", "R3.1", (200, 90), (200, 200), "R4.1"); p.wire("u3m", (200, 140), "U3b.1"); p.ground("U3b.0")
p.put("R5", 270, 90, "t"); p.wire("u3m", (200, 90), "R5.0"); p.wire("u3o", "R5.1", (320, 90), (320, 150)); p.wire("u3o", "U3b.2", (340, 150)); p.name("u3o", (340, 150), "right")
# output amplifier: two followers and a pair
p.put("U2_a", 540, 180); p.put("U2_c", 600, 230); p.put("U2_d", 700, 230, "f"); p.put("U2_b", 760, 180, "f")
p.wire("e7", "U2_a.2", (550, 230), "U2_c.1"); p.wire("e10", "U2_b.2", (750, 230), "U2_d.1")
p.wire("oa", "U2_a.0", (550, 145), (610, 145), "U2_c.0"); p.put("R25", 610, 115); p.wire("oa", "R25.1", (610, 145)); p.name("vp15", "R25.0")
p.wire("ob", "U2_b.0", (750, 145), (690, 145), "U2_d.0"); p.put("R28", 690, 120); p.wire("ob", "R28.1", (690, 145)); p.name("ob", (720, 145))
p.put("R29", 690, 70); p.name("vp15", "R29.0"); p.wire("ra", "R29.1", "R28.0")
p.put("C11", 760, 95, "t"); p.wire("ra", (690, 95), "C11.0")
p.put("P5", 850, 115); p.name("rf", "P5.0"); p.wire("rw", "C11.1", (800, 95), (800, 150), (850, 150), "P5.2"); p.wire("rw", "P5.1", (885, 115), (885, 150), (850, 150))
for c, r, base, out, x, how, rx in (("C9", "R23", "b6", "c7r", 470, "t", 505), ("C10", "R30", "b9", "c7l", 840, "tf", 800)):
    p.put(c, x, 180, how); p.name(out, f"{c}.0", "left" if x < 600 else "right")
    p.wire(base, f"{c}.1", "U2_a.1" if x < 600 else "U2_b.1"); p.put(r, rx, 215); p.wire(base, (rx, 180), f"{r}.0"); p.ground(f"{r}.1")
for r, node, x in (("R24", "e7", 550), ("R27", "e10", 750)):
    p.put(r, x, 275); p.wire(node, (x, 230), f"{r}.0"); p.name("vn15", f"{r}.1", "down")
p.wire("e3", "U2_c.2", (610, 265), (690, 265), "U2_d.2"); p.put("R26", 650, 295); p.wire("e3", (650, 265), "R26.0"); p.name("vn15", "R26.1", "down")
p.put("C12", 90, 370, "t"); p.name("ob", "C12.0", "left"); p.put("R31", 170, 370, "t"); p.wire("c12", "C12.1", "R31.0")
p.put("U3a", 280, 380, "u"); p.wire("u3n", "R31.1", "U3a.1"); p.ground("U3a.0")
p.put("R32", 280, 320, "t"); p.wire("u3n", (220, 370), (220, 320), "R32.0"); p.wire("u3p", "R32.1", (340, 320), (340, 380))
p.put("R33", 390, 380, "t"); p.wire("u3p", "U3a.2", "R33.0"); p.wire("out", "R33.1", (440, 380)); p.name("out", (440, 380), "right")
for ref, node, y in (("VP", "vp15", 470), ("VN", "vn15", 530)):
    p.put(ref, 110, y, "b"); p.wire(node, (180, y), (210, y)); p.name(node, (210, y), "right")
p.zone("Input", "green", [130, 40], [[55, 58, 300, 180]],
       "Mixes two waves. How hard they push the ladder is most of this filter's character.",
       tries=[("R5", 2, "twice the push: the peaks get flattened")])
p.zone("Reading the ladder", "blue", [470, 30], [[440, 48, 330, 280]],
       "The wave is the difference between the two sides at the top of the ladder. This amplifier takes only that, and none of the 10 V they sit at.")
p.zone("Resonance", "pink", [790, 30], [[730, 48, 170, 112]],
       "R29 taps a small part of the output. The knob lets it back into the ladder. Little happens on the first half of the turn, which is how these pots are.")
p.zone("Output level", "amber", [100, 290], [[60, 300, 420, 110]],
       "Turning up the resonance takes bass away, and this stage does not make up for it. A real one gets quieter too.",
       tries=[("R32", 0.5, "half as loud")])
for n, x, y in (("u3o", 325, 122), ("ob", 700, 158), ("u3p", 345, 348)):
    p.read(n, x, y)

p = Page("Cutoff control", INSPECTOR, cutoff=[35, 115], cv1_amount=[35, 220], cv2_amount=[35, 350], low_freq=[420, 85], voct_trim=[525, 385])
p.put("R34", 120, 60); p.name("vp15", "R34.0"); p.put("P4", 120, 115); p.wire("p4t", "R34.1", "P4.0"); p.ground("P4.2")
p.put("R10", 230, 115, "t"); p.wire("p4w", "P4.1", "R10.0")
p.put("P3", 120, 220); p.name("cv1", "P3.0"); p.ground("P3.2"); p.put("R7", 230, 220, "t"); p.wire("p3w", "P3.1", "R7.0")
p.put("R8", 230, 290, "t"); p.name("voct", "R8.0", "left"); p.put("P6", 120, 350); p.name("cv2", "P6.0"); p.ground("P6.2"); p.put("R9", 230, 350, "t"); p.wire("p6w", "P6.1", "R9.0")
p.wire("bus", "R10.1", (320, 115), (320, 350), "R9.1"); p.wire("bus", "R7.1", (320, 220)); p.wire("bus", "R8.1", (320, 290))
p.put("Q1", 560, 235, "u"); p.wire("bus", (320, 235), "Q1.1")
p.put("C14", 370, 275); p.wire("bus", (370, 235), "C14.0"); p.ground("C14.1")
p.put("R11", 440, 275); p.wire("bus", (440, 235), "R11.0"); p.put("T1", 440, 355); p.wire("t1", "R11.1", "T1.0"); p.wire("t1", "T1.1", (475, 355), (475, 315), (440, 315)); p.ground("T1.2")
p.put("R12", 570, 295); p.wire("q1c", "Q1.0", "R12.0"); p.name("vn15", "R12.1", "down")
p.put("R13", 570, 140, "u"); p.wire("b12", "R13.0", "Q1.2"); p.put("T2", 500, 85); p.name("vp15", "T2.0"); p.ground("T2.2"); p.wire("t2w", "T2.1", (570, 85), "R13.1")
p.put("U1c", 700, 185); p.wire("b12", (570, 185), "U1c.1"); p.name("cs", "U1c.0"); p.ground("U1c.2")
p.zone("Everything that moves the cutoff", "amber", [165, 40], [[75, 34, 270, 370]],
       "Knob, keyboard and modulation meet on one wire, each through its own resistor. A smaller resistor has more say.",
       tries=[("R8", 2, "the keyboard moves the cutoff half as far")])
p.zone("One volt, one octave", "violet", [600, 345], [[355, 248, 140, 135]],
       "R11 and the trimmer shrink a volt to about 19 mV, which is what doubles the current in the transistor on the right.",
       tries=[("R11", 0.5, "every volt counts about half as much")])
p.zone("The current source", "blue", [640, 110], [[540, 128, 200, 130]],
       "U1c pulls the current down the ladder. It doubles with every 18 mV, and drifts with heat. Q1 bends the opposite way and takes most of that drift out.")
for n, x, y in (("bus", 325, 205), ("b12", 580, 172), ("p4w", 150, 100)):
    p.read(n, x, y)

save("moogladder")
