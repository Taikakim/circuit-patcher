#!/usr/bin/env python3
"""Lays out the VCO-555 on four pages and writes vco555.json next to this file; see page.py. The design is Thomas Henry's (c) 2011; the layout is ours."""
from page import Page, save, start

start("vco555")
INSPECTOR = [480, 440, 460, 130]


def summed(p, bus, *rows):
    """pot, resistor, node between, y: knobs that end up on one wire at x = bus"""
    for pot, r, node, y in rows:
        p.put(pot, 170, y); p.put(r, 250, y, "t"); p.wire(node, f"{pot}.1", f"{r}.0")


p = Page("Pitch", [20, 440, 440, 130], coarse=[90, 80], fine=[90, 160], fm_amount=[90, 240], scale=[415, 260], lin_amount=[500, 442], high=[610, 105])
summed(p, 300, ("R40", "R29", "cw", 80), ("R41", "R54", "fw", 160), ("R39", "R28", "xw", 240))
for pot in ("R40", "R41"):
    p.name("vp", f"{pot}.0"); p.name("vn", f"{pot}.2", "down")
p.name("fm", "R39.0"); p.ground("R39.2"); p.put("R30", 250, 310, "t"); p.name("voct", "R30.0", "left")
p.wire("es", "R29.1", (300, 80), (300, 310), "R30.1"); p.wire("es", "R54.1", (300, 160)); p.wire("es", "R28.1", (300, 240))
p.put("IC3a", 400, 200, "u"); p.wire("es", (300, 190), "IC3a.1"); p.ground("IC3a.0"); p.put("R11", 400, 130, "t"); p.wire("es", (330, 190), (330, 130), "R11.0"); p.wire("eo", "R11.1", (450, 130), (450, 200)); p.wire("eo", "IC3a.2", (450, 200), (500, 200), (500, 240))
p.put("R1", 500, 260); p.put("R2", 500, 320); p.wire("r2", "R1.2", "R2.0"); p.ground("R2.1")
p.put("Q3", 620, 260, "u"); p.wire("bs", "R1.1", "Q3.1"); p.wire("ctl", "Q3.0", (630, 310)); p.name("ctl", (630, 310), "down")
p.put("Q2", 740, 260, "uf"); p.ground("Q2.1"); p.wire("ee", "Q3.2", (630, 190), (730, 190), "Q2.2"); p.put("R23", 680, 140); p.wire("ee", "R23.1", (680, 190))
p.put("IC3b", 840, 340, "u"); p.wire("ref", "Q2.0", (730, 430)); p.wire("ref", (730, 330), "IC3b.1"); p.ground("IC3b.0"); p.put("C1", 840, 280, "t"); p.wire("ref", (790, 330), (790, 280), "C1.0"); p.wire("ho", "C1.1", (900, 280))
p.wire("ho", "IC3b.2", (900, 340), (900, 100), (680, 100), "R23.0"); p.put("R52", 730, 450); p.name("vn", "R52.1", "down")
p.put("C12", 480, 380, "t"); p.name("lin_fm", "C12.0", "left"); p.put("R42", 550, 410); p.wire("l0", "C12.1", (550, 380), "R42.0"); p.ground("R42.2"); p.put("R48", 640, 410, "t"); p.wire("lw", "R42.1", "R48.0"); p.wire("ref", "R48.1", (730, 410))
p.put("D1", 600, 60, "tf"); p.wire("ho", (680, 100), (680, 60), "D1.0"); p.put("R36", 540, 90, "f"); p.wire("hd", "D1.1", (540, 60), "R36.0"); p.ground("R36.2"); p.put("R51", 430, 90, "tf"); p.wire("hw", "R36.1", "R51.0"); p.wire("es", "R51.1", (330, 90), (330, 130))
p.zone("What sets the pitch", "blue", [215, 24], [[130, 45, 190, 285]], "Both knobs, exponential FM and the keyboard are added up here as currents. A smaller resistor counts for more.",
       tries=[("R30", 2, "the keyboard plays half as wide: two octaves up the keys are one octave up in sound")])
p.zone("Exactly one octave per volt", "violet", [440, 218], [[440, 230, 110, 112]], "Of every volt, 18 mV may reach the pair of transistors: that doubles their current. The trimmer sets it.",
       tries=[("R11", 0.5, "the whole pitch range shrinks to half")])
p.zone("Volts into current", "amber", [782, 235], [[590, 225, 180, 75]], "Two alike transistors. The right one is held at 8 uA; the left one gives twice as much for every 18 mV less at its base. In the real thing they are glued together, so that heat moves both alike.")
p.zone("The current it starts from", "green", [765, 400], [[700, 315, 185, 160]], "R52 takes 8 uA, and the amplifier drives the pair until the right transistor gives exactly that. Linear FM adds to it.", tries=[("R52", 2, "an octave lower")])
p.zone("The highest notes", "pink", [440, 24], [[405, 40, 230, 90]], "The higher the note, the more this pushes it up further. It makes up for the moments that are lost at every turn.")
p.read("eo", 458, 180); p.read("ref", 740, 372)

p = Page("Triangle", INSPECTOR)
p.put("R14", 210, 140, "t"); p.put("IC2a", 340, 150); p.wire("ip", "R14.1", "IC2a.0"); p.put("R7", 250, 180); p.wire("ip", (250, 140), "R7.0"); p.ground("R7.1")
p.put("R16", 210, 240, "t"); p.name("vp", "R16.0", "left"); p.wire("im", "R16.1", (290, 240), (290, 160), "IC2a.1"); p.put("R6", 290, 270); p.wire("im", (290, 240), "R6.0"); p.ground("R6.1")
p.name("vp", "IC2a.4"); p.name("vn", "IC2a.5", "down"); p.wire("ctl", "IC2a.3", (350, 215)); p.name("ctl", (350, 215), "down")
p.put("C4", 420, 190); p.put("IC3c", 510, 160); p.wire("v", "IC2a.2", "IC3c.0"); p.wire("v", (420, 150), "C4.0"); p.ground("C4.1")
p.put("IC1_q", 690, 160, "b"); p.wire("tb", "IC3c.2", (620, 160)); p.wire("tb", (560, 160), (560, 210), (465, 210), (465, 170), "IC3c.1"); p.name("tb", (590, 160))
p.wire("vp", (690, 140), (690, 120)); p.name("vp", (690, 120)); p.wire("rst", (690, 180), (690, 195)); p.name("rst", (690, 195), "down")
p.put("IC1_dis", 870, 90, "b"); p.put("IC1_out", 690, 280, "b"); p.wire("q", (760, 160), (780, 160), (780, 280), (760, 280)); p.wire("q", (780, 160), (870, 160), (870, 110)); p.wire("dis", (870, 70), (870, 50)); p.name("dis", (870, 50))
p.wire("vp", (690, 260), (690, 245)); p.name("vp", (690, 245)); p.wire("o", (620, 280), (580, 280), (580, 340), (130, 340), (130, 140), "R14.0")
p.put("C2", 110, 420, "t"); p.name("sync", "C2.0", "left"); p.put("R31", 190, 420, "t"); p.wire("s1", "C2.1", "R31.0"); p.put("D2", 250, 470, "u"); p.put("Q1", 330, 420); p.wire("sb", "R31.1", "Q1.1"); p.wire("sb", (250, 420), "D2.1"); p.ground("D2.0", "Q1.2")
p.put("R15", 420, 385, "tf"); p.name("vp", "R15.0", "right"); p.wire("rst", "R15.1", (340, 385), "Q1.0"); p.name("rst", (340, 385))
p.zone("Up or down", "blue", [190, 84], [[180, 100, 200, 210]], "The timer's output decides which way the pitch current goes: into C4 or out of it. Always the same amount, so the way up is as steep as the way down.",
       tries=[("R7", 0.01, "it cannot tell up from down any more: silence")])
p.zone("Triangle", "amber", [400, 240], [[395, 140, 65, 85]], "The current fills this capacitor evenly and empties it evenly. That is the triangle, from 4 to 8 V.", times=[("half a period at 110 Hz", "0.5/110")], tries=[("C4", 2, "an octave lower")])
p.zone("The timer (555)", "green", [800, 214], [[600, 60, 345, 135], [600, 235, 175, 75]], "It turns round at a third and at two thirds of its supply: up at 4 V, down at 8 V. Drawn as what it does, not as the 25 transistors inside.")
p.zone("Sync", "pink", [150, 372], [[90, 390, 370, 110]], "A rising edge at the jack stops the way up for 0.05 ms, and the triangle has to go down first. Against a second oscillator this gives the tearing sync sound.",
       tries=[("C2", 0.02, "the edge is too short, sync stops working")])
p.read("v", 385, 138); p.read("sb", 262, 408); p.read("ip", 235, 125)

p = Page("Ramp", INSPECTOR, ramp_join=[60, 480])
p.name("tb", (60, 80), "left"); p.put("IC3d", 280, 90); p.wire("tb", (60, 80), "IC3d.0"); p.put("R17", 150, 150, "t"); p.name("vp", "R17.0", "left"); p.wire("tm", "R17.1", (220, 150), (220, 100), "IC3d.1"); p.put("R21", 220, 190); p.wire("tm", (220, 150), "R21.0"); p.ground("R21.1")
p.put("R22", 280, 150, "t"); p.wire("tm", (220, 150), "R22.0"); p.wire("t8", "R22.1", (340, 150), (340, 90)); p.put("R9", 440, 90, "t"); p.wire("t8", "IC3d.2", "R9.0"); p.name("t8", (380, 90)); p.wire("tri", "R9.1", (560, 90)); p.name("tri", (560, 90), "right"); p.put("R10", 500, 130); p.wire("tri", (500, 90), "R10.0"); p.ground("R10.1")
p.put("R32", 160, 330, "t"); p.name("tb", "R32.0", "left"); p.put("R46", 160, 400, "t"); p.name("vn", "R46.0", "left"); p.put("R37", 140, 480); p.name("vp", "R37.0"); p.name("vn", "R37.2", "down"); p.put("R49", 210, 480, "t"); p.wire("cn", "R37.1", "R49.0")
p.put("IC4b", 350, 340, "u"); p.wire("wm", "R32.1", "IC4b.1"); p.wire("wm", "R49.1", (250, 480), (250, 330)); p.wire("wm", "R46.1", (250, 400)); p.ground("IC4b.0"); p.put("R33", 350, 270, "t"); p.wire("wm", (290, 330), (290, 270), "R33.0"); p.wire("w", "R33.1", (410, 270), (410, 340))
p.wire("w", "IC4b.2", (440, 340)); p.put("R19", 500, 310, "tf"); p.put("R20", 500, 370, "tf"); p.wire("w", (440, 340), (440, 310), "R19.1"); p.wire("w", (440, 340), (440, 370), "R20.1")
p.put("IC4a", 660, 340, "u"); p.wire("rm", "R19.0", (590, 310), (590, 330), "IC4a.1"); p.wire("dis", "R20.0", (590, 370), (590, 350), "IC4a.0"); p.name("dis", (550, 370), "down"); p.put("R18", 660, 270, "t"); p.wire("rm", (590, 310), (590, 270), "R18.0"); p.wire("ro", "R18.1", (720, 270), (720, 340))
p.put("R4", 780, 340, "t"); p.wire("ro", "IC4a.2", "R4.0"); p.wire("ramp", "R4.1", (840, 340)); p.name("ramp", (840, 340), "right")
p.zone("Triangle out", "blue", [130, 34], [[120, 55, 260, 160]], "Moves the triangle down to the middle and makes it four times bigger.", tries=[("R22", 2, "too big: the lower corners get cut off")])
p.zone("Upside down", "amber", [270, 235], [[265, 250, 160, 125]], "The triangle again, turned over, with its top exactly at zero.")
p.zone("One half turned over", "green", [465, 235], [[460, 250, 275, 150]],
       "On the way down the timer pulls the lower side to ground, and the amplifier turns the wave over. On the way up it does not, and the wave passes as it is. Two slopes that used to go up and down now both go down: a ramp.",
       tries=[("R18", 0.5, "one half gets only half as high: a step in the middle")])
p.zone("Where the halves meet", "pink", [90, 532], [[95, 452, 140, 60]], "Moves one half against the other until the step in the middle of the ramp is gone.")
p.read("w", 380, 386); p.read("ro", 726, 304)

p = Page("Sine and pulse", INSPECTOR, symmetry=[60, 220], round=[600, 50], pulse_width=[60, 330], pwm_amount=[60, 410])
p.put("R34", 150, 100, "t"); p.name("t8", "R34.0", "left"); p.put("IC2b", 340, 110, "u"); p.wire("sm", "R34.1", "IC2b.1"); p.put("R3", 210, 140); p.wire("sm", (210, 100), "R3.0"); p.ground("R3.1", "IC2b.0")
p.put("R38", 140, 220); p.name("vp", "R38.0"); p.name("vn", "R38.2", "down"); p.put("R50", 210, 220, "t"); p.wire("sy", "R38.1", "R50.0"); p.wire("sm", "R50.1", (265, 220), (265, 100))
p.name("vn", "IC2b.5"); p.name("vp", "IC2b.4", "down"); p.put("R27", 410, 50, "tf"); p.wire("sc", "IC2b.3", (350, 50), "R27.1"); p.put("R24", 490, 50, "tf"); p.wire("rr", "R27.0", "R24.2"); p.wire("vp", "R24.1", (530, 30), (530, 50), "R24.0"); p.name("vp", (530, 50), "right")
p.put("R26", 340, 190, "t"); p.name("t8", "R26.0", "left"); p.wire("so", "R26.1", (400, 190), (400, 110)); p.put("R26b", 450, 150, "u"); p.wire("so", (450, 110), "R26b.1"); p.name("vp", "R26b.0", "down")
p.put("IC2b_b1", 520, 110); p.wire("so", "IC2b.2", "IC2b_b1.1"); p.name("vp", "IC2b_b1.0"); p.put("IC2b_b2", 600, 150); p.wire("sd", "IC2b_b1.2", (530, 150), "IC2b_b2.1"); p.name("vp", "IC2b_b2.0")
p.put("R26c", 610, 230); p.wire("sq", "IC2b_b2.2", "R26c.0"); p.name("vn", "R26c.1", "down"); p.put("R5", 690, 190, "t"); p.wire("sq", (610, 190), "R5.0"); p.wire("sine", "R5.1", (750, 190)); p.name("sine", (750, 190), "right")
p.put("R44", 140, 330); p.name("vp", "R44.0"); p.name("vn", "R44.2", "down"); p.put("R47", 210, 330, "t"); p.wire("pw", "R44.1", "R47.0"); p.put("R43", 140, 410); p.name("pwm", "R43.0"); p.ground("R43.2"); p.put("R35", 210, 410, "t"); p.wire("pa", "R43.1", "R35.0")
p.put("IC4c", 360, 340, "u"); p.wire("pm", "R47.1", "IC4c.1"); p.wire("pm", "R35.1", (260, 410), (260, 330)); p.ground("IC4c.0"); p.put("R45", 360, 280, "t"); p.wire("pm", (295, 330), (295, 280), "R45.0"); p.wire("pc", "R45.1", (420, 280), (420, 340))
p.put("IC4d", 560, 350, "u"); p.wire("pc", "IC4c.2", "IC4d.1"); p.put("R12", 440, 410, "t"); p.name("t8", "R12.0", "left"); p.wire("pp", "R12.1", (500, 410), (500, 360), "IC4d.0"); p.put("R53", 560, 410, "t"); p.wire("pp", (500, 410), "R53.0"); p.wire("po", "R53.1", (620, 410), (620, 350))
p.put("R13", 690, 350, "t"); p.wire("po", "IC4d.2", "R13.0"); p.wire("pulse", "R13.1", (800, 350)); p.name("pulse", (800, 350), "right"); p.put("R8", 760, 390); p.wire("pulse", (760, 350), "R8.0"); p.ground("R8.1")
p.zone("Triangle into sine", "blue", [130, 60], [[290, 65, 130, 145], [125, 75, 115, 95]],
       "The chip can only pass so much current: a triangle comes out with its corners pressed flat. Taking away some of the plain triangle leaves a sine.", tries=[("R34", 0.5, "driven too hard: four times as loud, and no longer a clean sine")])
p.zone("How round", "violet", [385, 14], [[380, 25, 135, 45]], "Sets how much current the chip has. With the right amount less than a tenth of a per cent of the sound is not sine.")
p.zone("Both halves alike", "pink", [100, 265], [[105, 190, 135, 65]], "Without it the upper half comes out larger than the lower.")
p.zone("Buffer", "amber", [515, 192], [[500, 85, 125, 90]], "Two transistors that are in the chip anyway. They read the sine without loading it.")
p.zone("Pulse", "green", [440, 300], [[430, 315, 205, 115]], "Compares the triangle with a voltage: high while the triangle is above it, low while it is below. Move the voltage and the pulse gets wider or narrower.")
p.read("pc", 428, 330, ); p.read("so", 408, 98)
save("vco555")
