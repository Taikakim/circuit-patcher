#!/usr/bin/env python3
"""Lays out the Jupiter-8's two oscillators on ten pages and writes jp8_vco.json next to this file; see page.py."""
from page import Page, save, start

start("jp8_vco")
INSPECTOR = [480, 470, 460, 107]


def amp(p, ic, x, y, ctl, tr, e, cv, r, vr, box, bx):
    """A controlled amplifier at x, y with its supplies, and below it what sets its current: box, trimmer, resistor, transistor"""
    p.put(ic, x, y); p.name("vp15", ic + ".4"); p.name("vn15", ic + ".5", "down"); p.put(tr, x, y + 80); p.wire(ctl, ic + ".3", tr + ".0"); p.ground(tr + ".1")
    w = y + 125; p.put(r, x - 50, w, "t"); p.wire(e, tr + ".2", (x + 10, w), r + ".1"); p.put(vr, x - 130, w, "t"); p.wire(cv + "t", vr + ".1", r + ".0"); p.put(box, bx, w, "b"); p.wire(cv, (bx + 70, w), vr + ".0")


def down(p, ref, node, x, y):
    "a resistor or capacitor from the wire at x, y to ground"
    p.put(ref, x, y + 40); p.wire(node, (x, y), ref + ".0"); p.ground(ref + ".1")


def across(p, ref, a, b, x, y, to, left=None):
    "a part lying at x, y, its left end from a name or a point, its right end to a point"
    p.put(ref, x, y, "t")
    if left: p.wire(a, left, ref + ".0")
    else: p.name(a, ref + ".0", "left")
    p.wire(b, ref + ".1", to)


ONE = dict(n=1, kv="R46", rr="R98", low="R4", t=("VR1", "R1", "R2", "R3"), vib="R231", vib2="R100", lin="R5", fb="R6", vr="VR2", c="C1", ic="IC1", r7="R7", r13="R13", r15="R15", r14="R14", q="IC2", r9="R9", r8="R8", cc="C4", r11="R11", r12="R12", tr="TR1", r10="R10", vr3="VR3")
TWO = dict(n=2, kv="R47", rr="R97", low="R56", t=("VR4", "R53", "R54", "R55"), vib="R230", vib2="R96", lin="R57", fb="R58", vr="VR5", c="C18", ic="IC9", r7="R59", r13="R65", r15="R67", r14="R66", q="IC10", r9="R61", r8="R60", cc="C21", r11="R68", r12="R64", tr="TR7", r10="R62", vr3="VR6")


def pitch(n, kv, rr, low, t, vib, vib2, lin, fb, vr, c, ic, **_):
    p = Page(f"Pitch {n}", INSPECTOR, **{f"range{n}": [150, 22]}, **(dict(vibrato=[150, 480]) if n == 1 else dict(detune=[300, 22])))
    z, bus = f"z{n}", 450
    across(p, rr, f"r{n}", z, 340, 90, (bus, 90), (200, 90)); p.put(f"CV_R{n}", 130, 90, "b")
    across(p, kv, "voct", z, 340, 150, (bus, 150)); p.put(low, 340, 210, "tf"); p.name("vn15", low + ".1", "left"); p.wire(z, low + ".0", (bus, 210))
    p.put(t[0], 90, 280, "b"); across(p, t[1], f"v{n}", f"v{n}a", 210, 280, (320, 280), (160, 280)); down(p, t[2], f"v{n}a", 260, 280); across(p, t[3], f"v{n}a", z, 340, 280, (bus, 280), (320, 280))
    if n == 1: p.put("CV_FM", 100, 420, "b"); p.wire("fm", (30, 420), (15, 420)); p.name("fm", (15, 420)); across(p, vib, "fv", f"m{n}", 220, 420, (320, 420), (170, 420)); p.wire("fv", (185, 420), (185, 450)); p.name("fv", (185, 450), "down")
    else: across(p, vib, "fv", f"m{n}", 210, 420, (320, 420))
    across(p, vib2, f"m{n}", z, 340, 420, (bus, 420), (320, 420)); across(p, lin, f"l{n}", z, 340, 480 if n == 1 else 520, (bus, 480 if n == 1 else 520))
    p.wire(z, (bus, 90), (bus, 480 if n == 1 else 520)); p.wire(z, (bus, 190), (560, 190)); p.put(ic + "a", 590, 200, "u"); p.ground(ic + "a.0")
    p.put(fb, 560, 120, "t"); p.put(vr, 640, 120, "t"); p.put(c, 600, 60, "t"); p.wire(z, (510, 190), (510, 60), c + ".0"); p.wire(z, (510, 120), fb + ".0"); p.wire(f"z{n}a", fb + ".1", vr + ".0")
    q = f"p{n}"; p.wire(q, c + ".1", (700, 60), (700, 200)); p.wire(q, vr + ".1", (700, 120)); p.wire(q, ic + "a.2", (760, 200)); p.name(q, (760, 200), "right"); p.read(q, 705, 222)
    if n == 1: p.wire(z, (bus, 320), (520, 320)); p.name(z, (520, 320), "right")
    p.zone("Everything that moves the pitch", "amber", [560, 290], [[315, 65, 150, 385 if n == 1 else 375]], "Keys, octave switch, trimmer and vibrato meet on one wire, each as a current, and simply add up." + (" The cross-modulation joins them." if n == 1 else ""), tries=[(kv, 2, "the keys move the pitch half as far")])
    p.zone("The last bit of tuning", "green", [560, 380], [[315, 455 if n == 1 else 495, 150, 45]], "At high notes the sawtooth's reset takes up more and more of every cycle and the pitch falls behind. A little of the current comes back here and makes up for it.")


def current(n, r7, r13, r15, r14, q, r9, r8, cc, r11, r12, tr, r10, vr3, ic, **_):
    p = Page(f"Current {n}", INSPECTOR); b, k, j, y, u, l = (f"{c}{n}" for c in "bkjyul")
    across(p, r7, f"p{n}", b, 130, 150, (330, 150)); down(p, r14, b, 180, 150); p.put(r13, 250, 190); p.wire(b, (250, 150), r13 + ".0"); p.put(r15, 250, 250); p.wire(b + "a", r13 + ".1", r15 + ".0"); p.ground(r15 + ".1")
    p.put(q + "a", 350, 150); p.put(q + "b", 470, 150, "f"); p.wire("0", q + "b.1", (510, 150), (510, 170)); p.ground((510, 170)); p.wire(j, q + "a.2", (360, 200), (460, 200), q + "b.2"); p.read(j, 465, 202)
    p.put(r9, 360, 70); p.name("vp15", r9 + ".0"); p.wire(k, r9 + ".1", q + "a.0"); p.wire(k, (360, 105), (320, 105)); p.name(k, (320, 105), "left"); i = f"i{n}"; p.wire(i, q + "b.0", (460, 90), (600, 90)); p.name(i, (600, 90), "right")
    p.put(r12, 410, 240); p.wire(j, (410, 200), r12 + ".0"); p.put(tr, 400, 340, "u"); p.wire(f"t{n}", r12 + ".1", tr + ".2"); p.put(ic + "b", 210, 340); across(p, r11, y, u, 310, 340, tr + ".1", ic + "b.2")
    p.wire(f"g{n}", ic + "b.0", (120, 330)); down(p, r8, f"g{n}", 120, 330); p.wire(k, ic + "b.1", (170, 350), (170, 420), (190, 420)); p.name(k, (170, 420), "left"); p.put(cc, 210, 420, "tf"); p.wire(y, (260, 340), (260, 420), cc + ".0")
    p.put(r10, 410, 420); p.wire(l, tr + ".0", r10 + ".0"); p.wire(l, (410, 385), (450, 385)); p.name(l, (450, 385), "right"); p.put(vr3, 410, 490); p.wire(l + "a", r10 + ".1", vr3 + ".0"); p.name("vn15", vr3 + ".1", "down")
    p.zone("18 thousandths of a volt", "violet", [40, 480], [[95, 125, 180, 165]], "One octave at the transistor. The lower resistor grows warm with the transistors, so the tuning stays.", tries=[(r13, 2, "twelve keys become fourteen semitones: out of tune everywhere")])
    p.zone("Volts to current", "blue", [610, 130], [[320, 110, 185, 110]], "18 millivolts more double the current of the right transistor. The left one is there to cancel the heat, which would bend this. The current goes to the capacitor of the sawtooth.", tries=[(r9, 2, "an octave lower")])
    p.zone("Holds the left one steady", "green", [610, 260], [[95, 305, 330, 135]], "The amplifier pulls at both transistors until the left one draws exactly the current of the resistor above it, 32 millionths of an ampere.")


def core(n, ic, cap, ra, rb):
    p = Page(f"Sawtooth {n}", INSPECTOR, **(dict(sync=[290, 30]) if n == 2 else {})); h = f"top{n}"
    p.put(ic, 480, 240); p.name(f"i{n}", ic + ".0", "left"); p.wire(h, ic + ".2", (90, 210)); p.put(rb, 240, 160); p.name("vp13", rb + ".0"); p.wire(h, rb + ".1", (240, 210)); down(p, ra, h, 170, 210)
    if n == 1: down(p, "C11", h, 90, 210); p.name("0", ic + ".4", "left")
    else: p.wire(h, (90, 210), (70, 210)); p.name(h, (70, 210)); p.put("TR6", 160, 70, "b"); p.wire("d1", (90, 70), (75, 70)); p.name("d1", (75, 70), "left"); p.wire("sy", (230, 70), (380, 70), (380, 180), ic + ".4"); down(p, "R49", "sy", 310, 70)
    across(p, "R42" if n == 1 else "R88", "pwv", f"pw{n}", 330, 270, ic + ".5")
    if n == 1:
        p.wire("sq", ic + ".6", (380, 300), (380, 380)); across(p, "R31", "vp15", "sq", 300, 360, (380, 360)); p.put("R32", 380, 400); p.ground("R32.1")
    else: p.name("0", ic + ".6", "left")
    p.ground(ic + ".3"); p.put(cap, 450, 370); p.wire(f"ca{n}", ic + ".10", cap + ".0"); p.ground(cap + ".1")
    outs = [("9", f"f{n}"), ("1", f"s{n}"), ("7", f"e{n}")] + ([("8", "d1")] if n == 1 else [])
    for pin, node in outs: p.wire(node, f"{ic}.{pin}", (620, p.at(f"{ic}.{pin}")[1])); p.name(node, (620, p.at(f"{ic}.{pin}")[1]), "right")
    if n == 2: p.wire("nc", ic + ".8", (570, 300)); down(p, "R_nc", "nc", 570, 300)
    p.zone("The sawtooth", "blue", [690, 60], [[410, 150, 140, 250]], "The current fills the capacitor in a straight line. At 10 volts a transistor empties it at once, within a few millionths of a second, and it starts again. Twice the current: an octave up.", tries=[(cap, 2, "an octave lower")])
    p.zone("Where it ends", "green", [690, 235], [[60 if n == 1 else 135, 120, 140 if n == 2 else 215, 160]], "Two resistors share 13 volts: 10 are left. Reaching that ends the sawtooth." + (" A pulse from oscillator 1 pulls this voltage down for a moment, and the sawtooth ends early: sync." if n == 2 else ""), tries=[(rb, 3, "it turns back sooner: higher and softer")])
    p.zone("Pulses", "pink", [690, 370], [[270, 250, 125, 175 if n == 1 else 45]], "As long as the sawtooth is below this voltage the pulse is on. The higher the voltage, the wider the pulse." + (" The square has its own, 5 volts: half." if n == 1 else ""))


pitch(**ONE); current(**ONE); core(1, "IC3", "C6", "R20", "R19")
pitch(**TWO); current(**TWO); core(2, "IC11", "C23", "R72", "R71")

p = Page("Waves 1", INSPECTOR, wave1=[720, 460 - 30])
p.wire("f1", (60, 120), (230, 120)); p.name("f1", (60, 120), "left"); p.put("R34", 100, 80); p.name("vp15", "R34.0"); p.wire("f1", "R34.1", (100, 120)); down(p, "R24", "f1", 150, 120)
p.put("IC5", 260, 130); p.wire("o1m", "IC5.1", (210, 140), (210, 270)); down(p, "R28", "o1m", 210, 270); across(p, "R27", "vp15", "o1m", 130, 270, (210, 270)); p.put("R29", 260, 190, "t"); p.wire("o1m", (210, 190), "R29.0"); p.put("C16", 260, 235, "t"); p.wire("o1m", (210, 235), "C16.0")
p.wire("tri", "IC5.2", (320, 130), (320, 235), "C16.1"); p.wire("tri", "R29.1", (320, 190)); across(p, "R35", "tri", "x10", 390, 130, (470, 130), (320, 130)); p.put("IC7a", 540, 130, "b")
for sw, r, node, x, y in (("IC7b", "R30", "s1", "x11", 210), ("IC7c", "R33", "e1", "x12", 290), ("IC7d", "R41", "d1", "x13", 390)): across(p, r, node, x, 410, y, (470, y)); p.put(sw, 540, y, "b")
down(p, "R40", "x12", 450, 290); down(p, "R39", "x13", 450, 390)
for y in (130, 210, 290, 390): p.wire("w1", (610, y), (650, y))
p.wire("w1", (650, 130), (650, 390)); p.wire("w1", (650, 170), (740, 170)); down(p, "R_l1", "w1", 700, 170); p.put("OUT1", 810, 170, "b"); p.wire("out1", (880, 170), (900, 170)); p.name("out1", (900, 170), "right")
p.zone("Folds it into a triangle", "blue", [40, 370], [[60, 45, 275, 280]], "Two transistors in the core pull this voltage down while the sawtooth climbs. Halfway up the first gives in and the voltage follows the sawtooth up again: a triangle. The amplifier makes it twice as large.", tries=[("R29", 0.5, "a quarter softer")])
p.zone("Chooses the wave", "amber", [680, 270], [[465, 105, 150, 305]], "Four electronic switches, of which one is closed. The pulses are cut to the same height as the sawtooth by the resistors before them.")

p = Page("Waves 2", INSPECTOR, wave2=[810, 360])
p.wire("f2", (50, 120), (150, 120)); p.name("f2", (50, 120), "left"); p.put("R80", 80, 80); p.name("vp15", "R80.0"); p.wire("f2", "R80.1", (80, 120)); down(p, "R76", "f2", 110, 120); across(p, "R79", "f2", "n2", 170, 120, (430, 120), (150, 120))
down(p, "D9", "n2", 220, 120); p.put("D10", 270, 160, "u"); p.wire("n2", (270, 120), "D10.1"); p.ground("D10.0"); down(p, "R81", "n2", 320, 120); p.put("R89", 370, 160); p.wire("n2", (370, 120), "R89.0"); p.name("vn15", "R89.1", "down")
p.put("IC13", 460, 130); p.wire("o2m", "IC13.1", (420, 140), (420, 240)); down(p, "R86", "o2m", 420, 240); p.put("R82", 470, 190, "t"); p.wire("o2m", (420, 190), "R82.0"); p.put("C30", 470, 235, "t"); p.wire("o2m", (420, 235), "C30.0"); p.wire("sin", "IC13.2", (510, 130), (510, 235), "C30.1"); p.wire("sin", "R82.1", (510, 190))
across(p, "R83", "sin", "x20", 550, 130, (600, 130), (510, 130)); p.put("IC14a", 670, 130, "b")
for sw, r, node, x, y in (("IC14b", "R75", "s2", "x21", 290), ("IC14c", "R84", "e2", "x22", 340), ("IC14d", "R_no", "noise", "x23", 440)): across(p, r, node, x, 540, y, (600, y)); p.put(sw, 670, y, "b")
down(p, "R87", "x22", 580, 340)
for y in (130, 290, 340, 440): p.wire("w2", (740, y), (755, y))
p.wire("w2", (755, 130), (755, 440)); p.wire("w2", (755, 210), (790, 210)); down(p, "R_l2", "w2", 775, 210); p.put("OUT2", 860, 210, "b"); p.wire("out2", (930, 210), (940, 210), (940, 180)); p.name("out2", (940, 180)); p.wire("w2", (755, 60), (755, 130)); p.name("w2", (755, 60))
p.zone("Rounds the triangle", "blue", [40, 270], [[195, 95, 145, 110]], "Close to its peaks the two diodes begin to conduct and press them flat. What is left of the triangle is nearly a sine.", tries=[("R79", 3, "a triangle again, but hardly anything left of it")])
p.zone("Makes it large again", "green", [40, 370], [[400, 100, 125, 195]], "The diodes leave half a volt. The amplifier makes it eleven times larger.", tries=[("R82", 0.5, "half as loud")])

p = Page("Cross-modulation", INSPECTOR, cross=[370, 280])
across(p, "R102", "w2", "cp", 120, 110, (570, 110)); down(p, "R104", "cp", 330, 110); p.put("VR10", 110, 190, "b"); across(p, "R101", "cb", "cm", 220, 190, (500, 190), (180, 190)); p.wire("cm", (500, 190), (500, 130), (570, 130)); down(p, "R103", "cm", 260, 190)
amp(p, "IC18", 600, 120, "cc", "TR13", "ce", "xv", "R105", "VR11", "CV_XM", 370); p.wire("z1", (630, 120), (740, 120)); p.name("z1", (740, 120), "right")
for ref, node, x in (("PS1", "vp15", 110), ("PS2", "vn15", 110), ("PS3", "vp13", 110)):
    y = 370 + 60 * int(ref[2]) - 60; p.put(ref, x, y, "b"); p.wire(node, (180, y), (195, y)); p.name(node, (195, y), "right")
p.zone("One bends the other", "pink", [660, 170], [[85, 85, 560, 130]], "The wave of oscillator 2 goes to the pitch of oscillator 1, and the slider decides how much of it. Because pitch counts in octaves, the wave lifts the note more than it lowers it: the pitch rises.", tries=[("R102", 3, "a third of the effect")])

p = Page("Pulse width", INSPECTOR, width=[350, 280], by_hand=[120, 50])
p.put("PW_IN", 120, 110, "b"); p.wire("pw", (50, 110), (30, 110)); p.name("pw", (30, 110)); across(p, "R110", "pi", "pa", 240, 110, (570, 110), (190, 110)); down(p, "R113", "pa", 290, 110); p.wire("pb", (570, 130), (420, 130)); down(p, "R112", "pb", 420, 130)
amp(p, "IC20", 600, 120, "pc", "TR14", "pe", "pv", "R114", "VR12", "CV_PW", 350); p.wire("pm", (630, 120), (770, 120)); p.put("R111", 670, 170); p.wire("pm", (670, 120), "R111.0"); p.name("vn15", "R111.1", "down")
p.put("IC21", 800, 130, "u"); p.ground("IC21.0"); p.put("R115", 800, 80, "t"); p.put("C40", 800, 25, "t"); p.wire("pm", (730, 120), (730, 25), "C40.0"); p.wire("pm", (730, 80), "R115.0"); p.wire("pwv", "C40.1", (860, 25), (860, 130)); p.wire("pwv", "R115.1", (860, 80)); p.wire("pwv", "IC21.2", (890, 130)); p.name("pwv", (890, 130), "right")
p.zone("How far", "amber", [60, 380], [[275, 220, 350, 60]], "The slider becomes a current, and that sets how much of the voltage from the left comes through.", tries=[("VR12 R114", 2, "the pulse never gets thinner than a quarter")])
p.zone("Around the middle", "green", [650, 260], [[650, 55, 230, 175]], "With nothing coming in, this resistor alone holds the voltage at 5 volts, half of the sawtooth: a square.", tries=[("R111", 2, "narrow already at zero")])
save("jp8_vco")
