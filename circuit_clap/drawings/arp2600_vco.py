#!/usr/bin/env python3
"""Lays out the ARP 2600's oscillator on six pages and writes arp2600_vco.json next to this file; see page.py."""
from page import Page, save, start

start("arp2600_vco")
INSPECTOR = [480, 470, 460, 107]


def down(p, ref, node, x, y, to="0"):
    "a part from the wire at x, y down to ground or another name"
    p.put(ref, x, y + 40); p.wire(node, (x, y), ref + ".0"); p.name(to, ref + ".1", "down")


def box(p, ref, jack, out, x, y, to):
    "a box that makes a voltage, from a jack or a knob"
    p.put(ref, x, y, "b")
    if jack: p.wire(jack, (x - 70, y), (x - 85, y)); p.name(jack, (x - 85, y))
    p.wire(out, (x + 70, y), to)


p = Page("What sets the pitch", INSPECTOR, fm_amt=[45, 120], fm2_amt=[45, 185], fm3_amt=[45, 250], freq=[45, 315], fine=[45, 380], slow=[660, 330])
bus = 560
box(p, "S5B", "voct", "key", 110, 45, (240, 45)); p.put("R78a", 260, 45, "t"); p.wire("kt", "R78a.1", (320, 45)); p.put("R78b", 320, 85); p.wire("kt", (320, 45), "R78b.0"); p.ground("R78b.1"); p.put("R72", 440, 45, "t"); p.wire("kt", (320, 45), "R72.0"); p.wire("sum", "R72.1", (bus, 45))
for pot, res, jack, w, y in (("R79", "R74", "fm", "f1", 110), ("R80", "R75", "fm2", "f2", 175), ("R81", "R76", "fm3", "f3", 240), ("R64", "R65", "vp15", "fq", 305), ("R66", "R67", "vp15", "fi", 370)):
    p.put(pot, 180, y); p.wire(jack, (120, y - 20), pot + ".0"); p.name(jack, (120, y - 20), "left"); p.name("vn15" if pot == "R66" else "0", pot + ".2", "down")
    p.put(res, 440, y, "t"); p.wire(w, pot + ".1", res + ".0"); p.wire("sum", res + ".1", (bus, y))
box(p, "R68", None, "ct", 110, 435, (420, 435)); p.put("R1", 440, 435, "t"); p.wire("sum", "R1.1", (bus, 435))
p.wire("sum", (bus, 45), (bus, 435))
p.put("R107", 660, 80, "t"); p.wire("sum", (bus, 80), "R107.0"); p.wire("lo", "R107.1", (750, 80)); p.put("S5A", 750, 120); p.wire("lo", (750, 80), "S5A.0"); p.ground("S5A.1"); p.put("R71", 830, 80, "t"); p.wire("lo", (750, 80), "R71.0"); p.name("vn15", "R71.1", "right")
p.wire("sum", (bus, 200), (800, 200)); p.name("sum", (800, 200), "right"); down(p, "R2", "sum", 640, 200, "vn15"); down(p, "C6", "sum", 720, 200); p.read("sum", 740, 185)
for ref, node, y in (("S5", "sw", 330), ("VP", "vp15", 375), ("VN", "vn15", 420)):
    p.put(ref, 790, y, "b"); p.wire(node, (860, y), (875, y)); p.name(node, (875, y), "right")
p.zone("Everything that moves the pitch", "amber", [590, 440], [[545, 30, 30, 420]], "Keys, sliders and trimmers meet on this wire, each as a current, and simply add up. A larger resistor counts for less.", tries=[("R72", 2, "the keys move the pitch half as far"), ("R74", 0.5, "the first input moves it twice as far")])
p.zone("Low range", "violet", [650, 30], [[625, 55, 250, 100]], "In the low range the switch opens, and these two pull the pitch down. The keyboard is cut off as well, and a second, larger capacitor joins the core: from about 10 Hz down to one swing in half a minute.")

p = Page("From volts to a sawtooth", INSPECTOR)
p.put("R3", 90, 310, "t"); p.name("sum", "R3.0", "left"); p.put("Q1", 200, 310, "u"); p.wire("b1", "R3.1", "Q1.1"); down(p, "R4", "b1", 140, 310); p.ground("Q1.0")
p.put("R5", 210, 190); p.name("vp15", "R5.0"); p.wire("e1", "R5.1", (210, 250)); p.wire("e1", (210, 250), "Q1.2"); p.put("Q2", 330, 250); p.wire("e1", (210, 250), "Q2.1"); p.ground("Q2.2")
p.put("R8", 400, 230, "t"); p.wire("k", "Q2.0", "R8.0"); p.put("CORE", 560, 230); p.wire("i", "R8.1", "CORE.0")
p.name("sw", "CORE.2", "left"); p.name("sym", "CORE.4", "left"); p.name("wd", "CORE.5", "left"); p.name("fold", "CORE.9", "right"); p.name("pw", "CORE.7", "right"); p.wire("ramp", "CORE.1", (680, 230)); p.name("ramp", (680, 230), "right"); p.read("cap", 575, 350)
p.put("C41", 440, 340); p.wire("slow_c", "CORE.6", (440, 290), "C41.0"); p.ground("C41.1"); p.put("C1", 530, 360); p.wire("cap", "CORE.10", "C1.0"); p.ground("C1.1", "CORE.3")
p.put("R6", 260, 320); p.wire("e1", (260, 250), "R6.0"); p.wire("hf", "R6.1", (260, 430)); p.put("R7", 380, 430, "t"); p.wire("hf", (260, 430), "R7.0"); p.put("C3", 180, 450, "tf"); p.wire("hf", (260, 430), (260, 450), "C3.0"); p.ground("C3.1"); p.wire("rst", "R7.1", (670, 430), (670, 290), "CORE.8"); p.read("e1", 225, 238)
p.zone("Twice as much per octave", "amber", [250, 130], [[165, 150, 200, 200]], "Two transistors turn even steps of voltage into doublings of current. The first cancels most of what heat would do to the second; R4 grows with the heat for the rest.", tries=[("R4", 1.1, "twelve keys become thirteen semitones: out of tune")])
p.zone("Fills and runs down", "blue", [600, 370], [[505, 325, 60, 65]], "The current pulls this capacitor down from 12 to 5 volts. A comparator in the core sees that and fills it again within 1.4 millionths of a second.", tries=[("C1", 2, "an octave lower")])
p.zone("The highest notes", "green", [420, 400], [[345, 410, 70, 40]], "Refilling takes a moment, which would make high notes flat. Every refill sends a short push back here, and that raises the pitch a little: the more often, the more.", tries=[("R7", 100, "the highest notes come out a quarter of a semitone flat")])

p = Page("The sawtooth's way out", INSPECTOR)
p.put("R10", 120, 250, "t"); p.name("ramp", "R10.0", "left"); p.put("Z1d", 420, 250); p.wire("x", "R10.1", "Z1d.1"); down(p, "R20", "x", 190, 250, "vn15"); down(p, "R24", "x", 250, 250, "vn15")
p.put("Z1c", 520, 250, "f"); p.name("vp15", "Z1c.0"); p.wire("u", "Z1d.2", (430, 300), (510, 300)); p.wire("u", (510, 300), "Z1c.2"); p.put("R18", 470, 340); p.wire("u", (470, 300), "R18.0"); p.name("vn15", "R18.1", "down"); p.put("R17", 590, 290); p.wire("bc", "Z1c.1", (590, 250), "R17.0"); p.ground("R17.1")
p.put("R19", 430, 100); p.name("vp15", "R19.0"); p.wire("v", "R19.1", "Z1d.0"); p.put("Z1e", 670, 160); p.wire("v", (430, 160), "Z1e.1"); p.name("vp15", "Z1e.0")
p.put("R23", 680, 310); p.wire("ew", "Z1e.2", "R23.0"); p.name("vn15", "R23.1", "down"); p.put("R21", 740, 210, "t"); p.wire("ew", (680, 210), "R21.0"); p.wire("so", "R21.1", (790, 210)); p.put("R108", 840, 210, "t"); p.wire("so", (790, 210), "R108.0"); p.wire("saw", "R108.1", (890, 210)); p.name("saw", (890, 210), "right"); p.read("so", 800, 258)
p.put("R22", 400, 430, "tf"); p.wire("so", (790, 210), (790, 430), "R22.0"); p.wire("x", "R22.1", (310, 430), (310, 250))
p.zone("Turned over and larger", "pink", [480, 130], [[395, 215, 160, 95]], "Seven volts running down become ten volts running up. Five transistors of one chip do it; these two compare, the third one drives the output.", tries=[("R22", 0.5, "the sawtooth half as large")])
p.zone("From zero", "violet", [160, 180], [[165, 265, 110, 60]], "These two move the wave so that it runs from 0 to 10 volts. The larger one was picked at the factory.", tries=[("R20", 0.9, "the sawtooth sits more than a volt higher")])

p = Page("Pulse", INSPECTOR, width=[50, 130], pwm_amt=[50, 360])
p.put("R70", 130, 120); p.name("vn15", "R70.0"); p.put("R111b", 130, 180); p.wire("wb", "R70.2", "R111b.0"); p.ground("R111b.1"); p.put("R110", 260, 120, "t"); p.wire("wa", "R70.1", "R110.0")
p.wire("am", "R110.1", (400, 120)); p.put("R111", 460, 120, "t"); p.wire("am", (400, 120), "R111.0"); p.put("A14", 460, 210, "u"); p.wire("am", (400, 120), (400, 200), "A14.1"); p.wire("wd", "R111.1", (540, 120), (540, 210)); p.wire("wd", (540, 210), "A14.2"); p.wire("wd", (540, 210), (620, 210)); p.name("wd", (620, 210), "right"); p.read("wd", 560, 190)
p.put("R82", 130, 310); p.wire("pwm", (90, 290), "R82.0"); p.name("pwm", (90, 290), "left"); p.ground("R82.2"); p.put("R77", 260, 310, "t"); p.wire("pa", "R82.1", "R77.0"); p.wire("ap", "R77.1", (340, 310)); p.wire("ap", (340, 310), (340, 220), "A14.0"); down(p, "R134", "ap", 340, 310)
p.put("R116", 660, 330, "t"); p.name("pw", "R116.0", "left"); p.wire("pulse", "R116.1", (760, 330)); down(p, "R118", "pulse", 760, 330); p.wire("pulse", (760, 330), (850, 330)); p.name("pulse", (850, 330), "right")
p.zone("Where the pulse ends", "blue", [560, 80], [[395, 175, 230, 60]], "The pulse is up while the sawtooth is below this voltage. The slider sets it, whatever comes in at \"pwm\" moves it. In the machine the comparator is another op-amp; here it is part of the core.", tries=[("R111", 1.3, "the pulse gets wider")])
p.zone("10 volts", "green", [650, 270], [[635, 310, 145, 90]], "The comparator gives nearly 13 volts; these two divide it down to 10.", tries=[("R118", 0.5, "the pulse a sixth smaller")])

p = Page("Triangle", INSPECTOR)
box(p, "R115", None, "sy", 120, 50, (240, 50)); p.put("R114", 260, 50, "t"); p.wire("sym", "R114.1", (330, 50)); p.name("sym", (330, 50), "right")
p.put("A16", 500, 190); p.wire("fold", (120, 180), "A16.0"); p.name("fold", (120, 180), "left"); p.put("R119", 220, 130); p.name("vp15", "R119.0"); p.wire("fold", "R119.1", (220, 180)); down(p, "R123", "fold", 220, 180); p.read("fold", 300, 160)
p.wire("tm", "A16.1", (440, 200), (440, 350)); p.wire("tm", (330, 330), (440, 330)); p.put("R121a", 330, 280); p.name("vp15", "R121a.0"); p.wire("tm", "R121a.1", (330, 330)); down(p, "R122", "tm", 330, 330)
box(p, "R125", None, "of", 100, 440, (230, 440)); p.put("R124", 250, 440, "t"); p.wire("tm", "R124.1", (400, 440), (400, 330))
p.put("R126", 510, 290, "t"); p.wire("tm", (440, 290), "R126.0"); p.put("C56", 510, 350, "t"); p.wire("tm", (440, 350), "C56.0"); p.wire("tb", "C56.1", (580, 350), (580, 190)); p.wire("tb", "R126.1", (580, 290)); p.wire("tb", "A16.2", (580, 190)); p.wire("tb", (580, 190), (680, 190)); p.name("tb", (630, 190))
p.put("R132", 700, 190, "t"); p.wire("tri", "R132.1", (790, 190)); down(p, "R133", "tri", 790, 190); p.wire("tri", (790, 190), (860, 190)); p.name("tri", (860, 190), "right")
p.zone("Folded", "amber", [120, 270], [[200, 105, 45, 145]], "Two transistors in the core pull this wire down with the sawtooth, and from the middle on up with it: one half is turned over. The trimmer above decides where, and at the corner a small notch stays, as in the machine.")
p.zone("Four times larger", "pink", [600, 370], [[485, 170, 60, 200]], "Four and a half volts become twenty, around zero. The two resistors behind it halve that for the output; the sine is made from the full twenty.", tries=[("R126", 0.5, "the triangle four tenths smaller, and no longer around zero")])

p = Page("Sine", INSPECTOR)
p.put("R121", 140, 210, "t"); p.name("tb", "R121.0", "left"); p.put("Q3a", 240, 250); p.wire("d1", "R121.1", "Q3a.0"); p.put("Q3b", 240, 350, "u"); p.wire("gs", "Q3a.1", "Q3b.1"); p.read("gs", 255, 300)
p.put("A17", 680, 220, "u"); p.wire("sm", "Q3b.0", (240, 420), (600, 420), (600, 210), "A17.1"); p.ground("A17.0"); p.put("R128", 680, 140, "t"); p.wire("sm", (600, 210), (600, 140)); p.wire("sm", (600, 140), "R128.0"); p.put("C53", 680, 80, "t"); p.wire("sm", (600, 140), (600, 80), "C53.0")
p.wire("sb", "C53.1", (770, 80), (770, 220)); p.wire("sb", "R128.1", (770, 140)); p.wire("sb", "A17.2", (770, 220)); p.put("R131", 830, 220, "t"); p.wire("sb", (770, 220), "R131.0"); p.wire("sine", "R131.1", (890, 220)); p.name("sine", (890, 220), "right"); p.read("sb", 780, 180)
p.zone("Rounds the peaks", "violet", [215, 170], [[215, 222, 330, 160]], "Two field-effect transistors back to back. Each lets less and less more current through the harder it is driven, one for the upper peak, one for the lower: a triangle goes in, something close to a sine comes out.", tries=[("R121", 3, "smaller, and hardly rounded any more")])
p.zone("Back to a voltage", "green", [720, 45], [[645, 60, 70, 180]], "The rounded current becomes a voltage again, turned over.", tries=[("R128", 0.5, "the sine half as large")])
save("arp2600_vco")
