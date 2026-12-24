#!/usr/bin/env python3
"""Lays out the Digisound-80 oscillator on three pages and writes digisound80.json next to this file; see page.py and tb303.py."""
from page import Page, save, start

start("digisound80")

p = Page("Pitch", [480, 455, 460, 122], octave=[125, 150], fine=[125, 225], tune=[125, 305], scale=[345, 385], high=[725, 365])
p.put("U1", 640, 250)
# everything that is added up at the pitch pin
for ref, y in (("R5", 50), ("R6", 100), ("R7", 150), ("R8", 225), ("R4", 305)):
    p.put(ref, 300, y, "t")
p.name("voct", "R5.0", "left"); p.name("cv1", "R6.0", "left")
for pot, r, node, y in (("RV1", "R7", "octw", 150), ("RV2", "R8", "finew", 225)):
    p.put(pot, 200, y); p.name("vp", f"{pot}.0"); p.name("vn", f"{pot}.2", "down"); p.wire(node, f"{pot}.1", f"{r}.0")
p.put("A1", 200, 305, "u"); p.name("vp", "A1.2"); p.wire("tn", "A1.1", "R4.0"); p.wire("tn", "A1.0", (240, 325), (240, 305))
p.wire("expo", "R5.1", (350, 50), (350, 305), "R4.1")
for r, y in (("R6", 100), ("R7", 150), ("R8", 225)):
    p.wire("expo", f"{r}.1", (350, y))
p.wire("expo", (350, 220), "U1.14"); p.name("expo", (350, 50))
p.put("R9", 400, 260); p.wire("expo", (400, 220), "R9.0"); p.put("C5", 400, 310); p.wire("c5", "R9.1", "C5.0"); p.ground("C5.1")
# the current every pitch is a multiple of
p.put("C6", 420, 50, "tf"); p.ground("C6.1"); p.put("R13", 480, 50, "tf"); p.wire("c6", "C6.0", "R13.1")
p.put("R11", 480, 100, "t"); p.name("vp", "R11.0", "left")
p.put("C13", 420, 150, "t"); p.name("fm", "C13.0", "left"); p.put("R12", 480, 150, "t"); p.wire("fmc", "C13.1", "R12.0")
p.wire("lin", "R13.0", (540, 50), (540, 190), "U1.12"); p.wire("lin", "R11.1", (540, 100)); p.wire("lin", "R12.1", (540, 150))
# scale
p.put("R3", 490, 290); p.wire("mult", "U1.13", (490, 250), "R3.0"); p.ground("R3.1")
p.put("R1", 480, 355, "tf"); p.wire("p1", "U1.0", (545, 280), (545, 355), "R1.0")
p.put("B1", 420, 385, "u"); p.wire("r1b", "R1.1", (420, 355), "B1.2"); p.wire("vee", "B1.0", (420, 420), (710, 420)); p.wire("vee", "B1.1", (450, 385), (450, 420))
p.put("R2", 560, 380); p.wire("p2", "U1.1", (560, 310), "R2.0"); p.wire("vee", "R2.1", (560, 420))
p.put("C7", 610, 375); p.wire("ct", "U1.10", "C7.0"); p.ground("C7.1", "U1.11"); p.wire("vee", "U1.2", (670, 420)); p.name("vee", (690, 420))
p.put("R23", 730, 420, "tf"); p.name("vn", "R23.0", "right")
# the other pins
p.name("vp", "U1.15"); p.name("hs", "U1.5"); p.name("ss", "U1.8")
for node, pin in (("tripin", 9), ("ramp", 7), ("pulse", 3), ("pwm", 4)):
    p.name(node, f"U1.{pin}", "right")
p.put("C1t", 790, 330); p.wire("hft", "U1.6", "C1t.0"); p.ground("C1t.2"); p.put("R10", 860, 330, "t"); p.wire("hfw", "C1t.1", "R10.0"); p.name("expo", "R10.1", "right")
p.read("mult", 500, 238); p.read("tripin", 715, 176)
p.zone("What sets the pitch", "blue", [160, 14], [[92, 28, 275, 315]],
       "Keyboard, modulation and the three knobs are added up here as currents. A smaller resistor counts for more: 100k is one octave per volt, "
       "2.7M is a twenty-seventh of that.",
       tries=[("R5", 2, "the keyboard plays half as wide: two octaves up the keys are one octave up in sound")])
p.zone("The current it starts from", "green", [385, 14], [[372, 28, 180, 142]],
       "R11 gives the chip 10 uA. The pitch pin multiplies it, FM adds to it. That is why FM through this jack keeps the note in tune: it adds and "
       "takes away the same amount.",
       tries=[("R11", 2, "one octave lower"), ("R12", 2, "FM half as deep")])
p.zone("Exactly one octave per volt", "violet", [320, 429], [[312, 340, 290, 88]],
       "How strongly the pitch pin multiplies is set here. The trimmer is turned to where every volt is one octave; anywhere else, notes drift out of tune the "
       "further they are from the middle.",
       tries=[("R2", 1.1, "octaves come out about a tenth too small")])
p.zone("Triangle", "amber", [588, 429], [[585, 350, 70, 62]],
       "The one capacitor of the oscillator. The chip charges it to 4 V and discharges it to 0 V, over and over. All waves are made from this.",
       tries=[("C7", 2, "one octave lower")])
p.zone("The highest notes", "pink", [780, 280], [[690, 292, 230, 105]],
       "The chip gets a little flat in the top octaves. This sends back some of the charging current to push them up again.")

p = Page("Waves", [480, 455, 460, 122], center=[290, 322])
p.put("U2A", 250, 90); p.name("ramp", "U2A.0", "left"); p.wire("u2ao", "U2A.1", (210, 100), (210, 125), (300, 125), (300, 90))
p.put("C14", 405, 90, "t"); p.wire("u2ao", "U2A.2", "C14.0"); p.wire("saw", "C14.1", (540, 90)); p.name("saw", (540, 90), "right")
p.put("RL1", 470, 125); p.wire("saw", (470, 90), "RL1.0"); p.ground("RL1.1")
p.put("U2D", 250, 220); p.name("tripin", "U2D.0", "left"); p.put("R15", 250, 265, "t"); p.wire("u2dm", "U2D.1", (205, 230), (205, 265), "R15.0")
p.put("R14", 150, 265, "t"); p.ground("R14.0"); p.wire("u2dm", "R14.1", (205, 265)); p.wire("u2do", "R15.1", (300, 265), (300, 220))
p.put("C12", 405, 220, "t"); p.wire("u2do", "U2D.2", "C12.0"); p.wire("tri", "C12.1", (540, 220)); p.name("tri", (540, 220), "right")
p.put("RL2", 470, 250); p.wire("tri", (470, 220), "RL2.0"); p.ground("RL2.1")
p.put("R22", 110, 370, "t"); p.name("pulse", "R22.0", "left"); p.put("R34", 430, 370, "t"); p.wire("sq", "R22.1", "R34.0")
p.put("R21", 180, 410); p.wire("sq", (180, 370), "R21.0"); p.ground("R21.1"); p.put("ZD1", 250, 410); p.wire("sq", (250, 370), "ZD1.0"); p.ground("ZD1.1")
p.put("U2B", 580, 370, "u"); p.wire("u2bm", "R34.1", (490, 370), (490, 360), "U2B.1"); p.ground("U2B.0")
p.put("R32", 580, 310, "t"); p.wire("u2bm", (490, 360), (490, 310), "R32.0"); p.wire("u2bo", "R32.1", (640, 310), (640, 370))
p.put("RV3", 370, 322, "u"); p.ground("RV3.0"); p.name("vn", "RV3.2"); p.put("R33", 430, 322, "t"); p.wire("ofs", "RV3.1", "R33.0"); p.wire("u2bm", "R33.1", (490, 322))
p.put("R25", 740, 370, "t"); p.wire("u2bo", "U2B.2", "R25.0"); p.wire("square", "R25.1", (860, 370)); p.name("square", (860, 370), "right")
p.put("RL3", 800, 400); p.wire("square", (800, 370), "RL3.0"); p.ground("RL3.1")
for n, x, y in (("u2ao", 305, 105), ("u2do", 305, 235), ("u2bo", 645, 385)):
    p.read(n, x, y)
p.zone("Sawtooth", "green", [160, 42], [[155, 55, 440, 105]],
       "The chip makes it by turning the falling half of the triangle upside down. U2A only makes it stronger; C14 takes away the steady 4 V.",
       tries=[("C14", .01, "low notes lose their bottom")])
p.zone("Triangle", "amber", [100, 166], [[95, 180, 500, 104]],
       "The chip's triangle is half as large as its sawtooth, so U2D doubles it.",
       tries=[("R14", 2, "a quarter quieter")])
p.zone("Pulse", "blue", [660, 290], [[80, 286, 830, 160]],
       "The zener cuts the pulse to 10 V. U2B turns it upside down and moves it to the middle, so it swings about 5 V each way.",
       tries=[("R32", .5, "half as loud")])

p = Page("Sync and pulse width", [480, 455, 460, 122], pulse_width=[435, 215])
p.put("C9", 110, 80, "t"); p.name("pos_sync", "C9.0", "left"); p.put("D1", 250, 80, "t"); p.wire("d1a", "C9.1", "D1.0")
p.put("R24", 180, 120, "u"); p.wire("d1a", (180, 80), "R24.1"); p.name("vee", "R24.0", "down")
p.put("C11", 110, 200, "t"); p.name("hard_sync", "C11.0", "left"); p.wire("hs", "C11.1", (330, 200)); p.wire("hs", (330, 200), (370, 200)); p.name("hs", (370, 200), "right")
p.put("D2", 250, 320, "tf")
p.wire("hs", "D1.1", (330, 80), (330, 320), "D2.0")
p.put("C10", 110, 320, "t"); p.name("neg_sync", "C10.0", "left"); p.wire("d2k", "C10.1", "D2.1"); p.put("R26", 180, 360); p.wire("d2k", (180, 320), "R26.0"); p.ground("R26.1")
p.put("C8", 110, 440, "t"); p.name("soft_sync", "C8.0", "left"); p.name("ss", "C8.1", "right")
p.put("R18", 480, 90); p.name("vp", "R18.0"); p.put("RV4", 480, 150); p.wire("rv", "R18.1", "RV4.0"); p.ground("RV4.2")
p.put("R28", 560, 150, "t"); p.wire("pw", "RV4.1", "R28.0"); p.put("R27", 560, 210, "t"); p.name("pwm_in", "R27.0", "left")
p.put("U3A", 680, 160, "u"); p.wire("u3am", "R28.1", (610, 150)); p.wire("u3am", (610, 150), "U3A.1"); p.wire("u3am", "R27.1", (610, 210), (610, 90), (660, 90)); p.ground("U3A.0")
p.put("R29", 680, 90, "t"); p.wire("u3ao", "R29.1", (740, 90), (740, 160)); p.put("R30", 790, 160, "t"); p.wire("u3ao", "U3A.2", "R30.0")
p.put("U2C", 890, 170, "u"); p.wire("u2cm", "R30.1", "U2C.1"); p.ground("U2C.0"); p.put("R31", 890, 90, "t"); p.wire("u2cm", (840, 160), (840, 90), "R31.0")
p.wire("u2co", "R31.1", (940, 90), (940, 300)); p.wire("u2co", "U2C.2", (940, 170))
p.put("R19", 880, 300, "tf"); p.wire("u2co", (940, 300), "R19.0"); p.put("R16", 700, 300, "t"); p.name("pulse", "R16.0", "left"); p.wire("pwm", "R19.1", "R16.1")
p.put("R20", 800, 340); p.wire("pwm", (800, 300), "R20.0"); p.ground("R20.1"); p.name("pwm", (760, 300))
p.read("hs", 335, 185); p.read("pwm", 728, 313)
p.zone("Sync", "pink", [60, 42], [[20, 55, 380, 342]],
       "Another oscillator's square goes in here. The capacitors let only its edges through, and an edge turns the triangle round on the spot, so this "
       "oscillator starts over with the other one. The diodes sort out rising and falling edges.")
p.zone("Soft sync", "violet", [60, 402], [[20, 416, 180, 48]],
       "An edge here pulls down the point where the triangle turns. It only takes hold if the triangle is almost there, so the pitch jumps to simple ratios.")
p.zone("Pulse width", "blue", [440, 42], [[405, 55, 545, 325]],
       "The knob and the jack are added up. The chip compares the result with the sawtooth: while the sawtooth is below it, the pulse is high. "
       "R16 feeds a little of the pulse back so it switches cleanly.",
       tries=[("R27", 2, "the jack moves the width half as far")])
save("digisound80")
