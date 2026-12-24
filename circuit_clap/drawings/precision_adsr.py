#!/usr/bin/env python3
"""Lays out the precision ADSR on three pages and writes precision_adsr.json next to this file; see page.py."""
from page import Page, save, start

start("precision_adsr")
INSPECTOR = [480, 470, 460, 107]

p = Page("Attack, decay, release", INSPECTOR, attack=[300, 145], decay=[380, 265], release=[380, 395])
p.put("D5", 100, 90, "t"); p.name("o", "D5.0", "left"); p.put("R8", 180, 90, "t"); p.wire("a0", "D5.1", "R8.0"); p.put("R9", 300, 90, "tf"); p.wire("a1", "R8.1", "R9.2"); p.wire("e", "R9.1", (340, 70), (340, 90)); p.wire("e", "R9.0", (480, 90))
for y, amp, d, r, pot, plus, k, o, x1 in ((205, "U2d", "D4", "R12", "R13", "sw", "dk", "do", "d1"), (335, "U2a", "D3", "R10", "R11", "g", "rk", "ro", "r1")):
    p.put(amp, 120, y); p.name(plus, f"{amp}.0", "left"); p.put(d, 200, y, "tf"); p.wire(o, f"{amp}.2", f"{d}.1"); p.put(r, 290, y, "t"); p.wire(k, f"{d}.0", f"{r}.0"); p.wire(k, (240, y), (240, y + 50), (70, y + 50), (70, y + 10), f"{amp}.1")
    p.put(pot, 380, y, "tf"); p.wire(x1, f"{r}.1", f"{pot}.2"); p.wire("e", f"{pot}.1", (420, y - 20), (420, y)); p.wire("e", f"{pot}.0", (480, y))
p.wire("e", (480, 90), (480, 335)); p.wire("e", (480, 205), (650, 205)); p.put("C3", 560, 250); p.wire("e", (560, 205), "C3.0"); p.ground("C3.1")
p.put("U2c", 680, 215); p.wire("ev", "U2c.1", (635, 225), (635, 270), (745, 270)); p.wire("ev", (745, 215), (745, 270)); p.put("R16", 800, 215, "t"); p.wire("ev", "U2c.2", "R16.0"); p.name("ev", (745, 270), "down"); p.wire("out", "R16.1", (850, 215)); p.name("out", (850, 215), "right")
p.zone("One capacitor", "blue", [540, 165], [[535, 190, 50, 95]], "Its voltage is the envelope. Three ways lead to it: one fills it, two empty it, each through its own knob.", tries=[("C3", 10, "everything takes ten times as long")])
p.zone("Attack", "amber", [60, 45], [[65, 60, 290, 50]], "The timer's output fills the capacitor until it reaches 8 V.")
p.zone("Decay, down to sustain", "green", [140, 160], [[60, 175, 370, 90]], "A diode alone would stop 0.6 V too early. The amplifier around it makes up for that, so it lands exactly on the sustain level.")
p.zone("Release, down to zero", "violet", [140, 415], [[60, 305, 370, 90]], "The same trick with the gate instead of the sustain knob: 0 V when the key is up.")
p.read("e", 495, 190)

p = Page("Timer and sustain", INSPECTOR, sustain=[860, 250])
p.put("U1_q", 300, 200, "b"); p.wire("g", (150, 190), (230, 190)); p.name("g", (150, 190), "left"); p.wire("tr", (170, 210), (230, 210)); p.name("tr", (170, 210), "down"); p.wire("ev", (300, 145), (300, 180)); p.name("ev", (300, 145))
p.wire("q", (370, 200), (470, 200)); p.put("U1_c", 420, 240); p.wire("q", (420, 200), "U1_c.0"); p.ground("U1_c.1")
p.wire("q", (470, 120), (470, 290)); p.put("U1_out", 570, 120, "b"); p.wire("q", (470, 120), (500, 120)); p.wire("o", (640, 120), (690, 120)); p.name("o", (690, 120), "right")
p.put("U1_dis", 570, 290, "b"); p.wire("q", (470, 290), (500, 290)); p.put("R15", 780, 120); p.name("vp", "R15.0"); p.put("R14", 780, 200); p.wire("st", "R15.1", "R14.0"); p.wire("dis", "R14.2", (780, 290)); p.wire("dis", (780, 290), (640, 290)); p.wire("sw", "R14.1", (840, 200)); p.name("sw", (840, 200), "right")
p.zone("The timer", "blue", [230, 90], [[215, 95, 435, 225]],
       "A 7555. The start pulse switches it on: the attack begins. At 8 V, or when the key goes up, it switches off. It is made of formulas for what the chip does, not its transistors.")
p.zone("Sustain", "green", [730, 60], [[740, 90, 110, 135]], "While charging, the bottom of this knob hangs in the air and decay waits. Then the timer pulls it to ground and the knob sets 0 to 8 V.",
       tries=[("R15", 3, "sustain reaches 5 V instead of 8 V")])
p.read("q", 380, 185); p.read("sw", 800, 180)

p = Page("Gate and second output", INSPECTOR, amount=[70, 345])
p.put("R2", 90, 160, "t"); p.name("gate", "R2.0", "left"); p.put("Q1", 200, 160); p.wire("b1", "R2.1", "Q1.1"); p.put("D1", 145, 200, "u"); p.wire("b1", (145, 160), "D1.1"); p.ground("D1.0", "Q1.2")
p.put("R3", 210, 90); p.name("vp", "R3.0"); p.wire("c1", "R3.1", "Q1.0"); p.put("R5", 270, 125, "t"); p.wire("c1", (210, 125), "R5.0"); p.put("Q2", 350, 160); p.wire("b2", "R5.1", (310, 125), (310, 160), "Q2.1"); p.ground("Q2.2")
p.put("R4", 360, 90); p.name("vp", "R4.0"); p.wire("g", "R4.1", "Q2.0"); p.put("C1", 480, 125, "t"); p.wire("g", (360, 125), "C1.0"); p.name("g", (420, 125)); p.put("D2", 530, 165, "u"); p.wire("t1", "C1.1", (530, 125), "D2.1"); p.ground("D2.0")
p.put("R1", 590, 125, "t"); p.wire("t1", (530, 125), "R1.0"); p.put("Q3", 680, 160); p.wire("b3", "R1.1", (635, 125), (635, 160), "Q3.1"); p.ground("Q3.2"); p.put("R7", 690, 90); p.name("vp", "R7.0"); p.wire("tr", "R7.1", "Q3.0"); p.wire("tr", (690, 125), (750, 125)); p.name("tr", (750, 125), "right")
p.put("P5", 150, 345); p.name("ev", "P5.0"); p.ground("P5.2"); p.put("U2b", 310, 355); p.wire("aw", "P5.1", "U2b.0"); p.put("R17", 200, 420, "t"); p.name("ev", "R17.0", "left"); p.wire("im", "R17.1", (250, 420), (250, 365), "U2b.1"); p.put("R18", 310, 420, "t"); p.wire("im", (250, 420), "R18.0")
p.wire("io", "R18.1", (370, 420), (370, 355)); p.put("R19", 420, 355, "t"); p.wire("io", "U2b.2", "R19.0"); p.wire("scaled", "R19.1", (470, 355)); p.name("scaled", (470, 355), "right")
p.zone("A clean gate", "blue", [230, 40], [[180, 60, 200, 140]], "Whatever the keyboard sends becomes exactly 0 or 12 V, with steep edges.")
p.zone("Start pulse", "amber", [540, 50], [[455, 65, 260, 140]], "Only the edge gets through the small capacitor: a pulse of some hundred-thousandths of a second.")
p.zone("Up or down", "green", [220, 290], [[125, 305, 260, 135]], "Knob in the middle: nothing. To one side the envelope, to the other the same upside down.")
save("precision_adsr")
