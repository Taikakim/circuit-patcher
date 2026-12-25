#!/usr/bin/env python3
"""Lays out the ring modulator on three pages and writes ringmod.json next to this file; see page.py."""
from page import Page, save, start

start("ringmod")
p = Page("Inside the chip", [560, 440, 380, 130])
p.put("Q1", 200, 170); p.put("Q2", 300, 170, "f"); p.put("Q3", 460, 170); p.put("Q4", 560, 170, "f")
p.wire("o6", "Q1.0", (210, 90), (780, 90)); p.wire("o6", "Q3.0", (470, 90)); p.wire("o12", "Q2.0", (290, 120), (780, 120)); p.wire("o12", "Q4.0", (550, 120))
p.name("o6", (780, 90), "right"); p.name("o12", (780, 120), "right")
p.put("R17", 640, 50); p.wire("o6", "R17.1", (640, 90)); p.name("vp15", "R17.0"); p.put("R18", 720, 50); p.wire("o12", "R18.1", (720, 120)); p.name("vp15", "R18.0")
p.wire("a8", "Q2.1", "Q3.1"); p.name("a8", (380, 170)); p.name("a10", "Q1.1", "left"); p.name("a10", "Q4.1", "right")
p.put("Q5", 240, 300); p.put("Q6", 520, 300, "f"); p.name("b1", "Q5.1", "left"); p.name("b4", "Q6.1", "right")
p.wire("el", "Q1.2", (210, 220), (290, 220), "Q2.2"); p.wire("el", (250, 220), "Q5.0"); p.wire("er", "Q3.2", (470, 220), (550, 220), "Q4.2"); p.wire("er", (510, 220), "Q6.0")
p.put("Q7", 330, 400); p.put("Q8", 450, 400); p.wire("ge", "Q5.2", (250, 345), (510, 345), "Q6.2"); p.wire("ge", (340, 345), "Q7.0"); p.wire("ge", (460, 345), "Q8.0")
p.put("Q9", 190, 400); p.wire("p5", "Q7.1", (240, 400), (240, 360), (200, 360), "Q9.0"); p.wire("p5", "Q9.1", (170, 360), (200, 360)); p.name("p5", "Q8.1", "left"); p.name("p5", (240, 360))
p.put("R16", 100, 360, "t"); p.wire("p5", "R16.1", (170, 360)); p.ground("R16.0")
for r, q, x in (("RE9", "Q9", 200), ("RE7", "Q7", 340), ("RE8", "Q8", 460)):
    p.put(r, x, 460); p.wire(r.replace("RE", "e"), f"{q}.2", f"{r}.0"); p.wire("vn15", f"{r}.1", (x, 500))
p.wire("vn15", (200, 500), (460, 500)); p.name("vn15", (270, 500), "down")
p.zone("Crossed pairs", "blue", [330, 62], [[165, 140, 430, 65]],
       "Input A steers the current to the left or right side. The two pairs are wired crosswise: what one does, the other undoes. Only if input B gives one of them more current than the other is anything left over. So the output is A times B.")
p.zone("B splits the current", "violet", [585, 260], [[205, 270, 355, 60]],
       "Input B decides which of the two pairs above gets how much of the current. At about 50 mV it is already mostly on one side; louder signals are rounded off, which adds overtones.")
p.zone("Current", "amber", [60, 420], [[70, 340, 420, 145]], "R16 sets the current, and Q9 passes it on to Q7 and Q8. With less current the chip amplifies less, but it also loads its inputs less.", tries=[("R16", 2, "hardly any change: the two effects cancel")])
p.read("o6", 830, 90); p.read("o12", 830, 120)

p = Page("Inputs and balance", [640, 440, 300, 130], dc_a=[45, 130], dc_b=[45, 380], null_b=[590, 165], null_a=[590, 385])
for y, c, sw, r, j, n, m in ((70, "C7", "SWA", "R3", "in_a", "a_in", "a10"), (320, "C8", "SWB", "R10", "in_b", "b_in", "b4")):
    p.put(c, 130, y, "t"); p.put(sw, 130, y + 50, "t"); p.put(r, 220, y, "t"); p.name(j, (90, y), "left")
    p.wire(j, (90, y), f"{c}.0"); p.wire(j, (100, y), (100, y + 50), f"{sw}.0"); p.wire(n, f"{c}.1", f"{r}.0"); p.wire(n, f"{sw}.1", (170, y + 50), (170, y)); p.wire(m, f"{r}.1", (500, y)); p.name(m, (500, y), "right")
p.put("R5", 350, 110); p.put("R6", 350, 210); p.put("R4", 430, 110); p.put("A1", 430, 160); p.put("R7", 430, 210)
p.wire("a10", "R5.0", (350, 70)); p.wire("a10", "R4.0", (430, 70)); p.wire("ab", "R5.1", "R6.0"); p.wire("a1l", "R4.1", "A1.0"); p.wire("a1r", "A1.2", "R7.0"); p.wire("a8", "R6.1", (350, 250), (500, 250)); p.wire("a8", "R7.1", (430, 250)); p.name("a8", (500, 250), "right")
p.wire("vp15", "A1.1", (480, 160)); p.name("vp15", (480, 160), "right")
p.put("R9", 290, 125); p.name("vp15", "R9.0"); p.put("R8", 290, 200); p.put("C3", 220, 200); p.wire("ab", "R9.1", "R8.0"); p.wire("ab", (290, 160), (350, 160)); p.wire("ab", (290, 160), (220, 160), "C3.0"); p.ground("R8.1", "C3.1")
p.put("R13", 330, 365); p.wire("b4", "R13.0", (330, 320)); p.ground("R13.1"); p.put("R12", 430, 355); p.wire("b4", "R12.0", (430, 320)); p.put("A2", 430, 405); p.wire("a2l", "R12.1", "A2.0"); p.put("R14", 430, 455); p.wire("a2r", "A2.2", "R14.0")
p.wire("vn15", "A2.1", (480, 405)); p.name("vn15", (480, 405), "right"); p.wire("b1", "R14.1", (430, 500), (330, 500)); p.wire("b1", (430, 500), (500, 500)); p.name("b1", (500, 500), "right"); p.put("R15", 330, 530); p.wire("b1", (330, 500), "R15.0"); p.ground("R15.1")
p.zone("Input A", "blue", [205, 25], [[75, 48, 180, 95]], "The chip can only take a few hundredths of a volt, so R3, R5 and the load of the chip itself make the wave about 200 times smaller. The switch goes past the capacitor, for slow or steady voltages. That also pulls the balance off centre, as in the real module: some of B is then always heard.")
p.zone("Balance of A", "amber", [520, 105], [[325, 85, 130, 150]], "Holds both sides of the upper transistors at the same voltage. If they differ, B is heard alone; turn null_b until it is gone.", tries=[("R4", 1.1, "out of balance: B is heard alone")])
p.zone("Input B", "violet", [205, 275], [[75, 298, 180, 95]], "The same for B, with R10 and R13.")
p.zone("Balance of B", "green", [520, 345], [[305, 335, 150, 140]], "The same for the lower transistors: turn null_a until A is no longer heard alone.", tries=[("R12", 1.05, "out of balance: A is heard alone")])

p = Page("Output", [480, 440, 460, 130])
p.put("R19", 220, 190, "t"); p.put("R11", 220, 260, "t"); p.name("o6", "R19.0", "left"); p.name("o12", "R11.0", "left"); p.put("U2a", 380, 200, "u"); p.wire("u2", "R19.1", "U2a.1"); p.wire("u3", "R11.1", (320, 260), (320, 210), "U2a.0")
p.put("R21", 320, 310); p.wire("u3", (320, 260), "R21.0"); p.ground("R21.1"); p.put("R20", 380, 130, "t"); p.wire("u2", (300, 190), (300, 130), "R20.0"); p.wire("u1", "R20.1", (440, 130), (440, 200)); p.put("R22", 500, 200, "t"); p.wire("u1", "U2a.2", "R22.0")
p.put("U2b", 620, 210, "u"); p.wire("w", "R22.1", "U2b.1"); p.ground("U2b.0"); p.put("R23", 620, 140, "t"); p.wire("w", (560, 200), (560, 140), "R23.0"); p.wire("v", "R23.1", (680, 140), (680, 210)); p.put("R24", 740, 210, "t"); p.wire("v", "U2b.2", "R24.0")
p.put("C9", 840, 210, "t"); p.wire("dc_out", "R24.1", "C9.0"); p.name("dc_out", (790, 210)); p.wire("out", "C9.1", (900, 210)); p.name("out", (900, 210)); p.put("RL", 900, 260); p.wire("out", (900, 210), "RL.0"); p.ground("RL.1")
p.zone("Difference", "blue", [200, 120], [[185, 105, 230, 175]], "The chip's two outputs both rest at about 13 V and move in opposite directions. Only the difference between them is wanted.")
p.zone("Loudness", "amber", [560, 95], [[470, 115, 185, 125]], "Makes it 6.8 times louder. Two full 10 V waves come out at about 8 V.", tries=[("R23", 0.5, "half as loud")])
for ref, node, y in (("VP", "vp15", 390), ("VN", "vn15", 480)):
    p.put(ref, 160, y, "b"); p.wire(node, f"{ref}.0", (160, y - 30)); p.name(node, (160, y - 30))
p.read("u1", 425, 250); p.read("v", 690, 255)
save("ringmod")
