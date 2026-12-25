#!/usr/bin/env python3
"""Lays out the three resonators on five pages and writes resonators.json next to this file; see page.py."""
from page import Page, save, start

start("resonators")
INSPECTOR = [480, 470, 460, 107]
N = {1: "R11 P1 R12 T1 R13 R14 R15 Q1 R16 Q2 R17 R18 D1 C15 C18 IC1B R6", 2: "R19 P2 R20 T2 R21 R22 R23 Q3 R24 Q4 R25 R26 D2 C16 C19 IC2A R7", 3: "R27 P3 R28 T3 R29 R30 R31 Q5 R32 Q6 R33 R34 D3 C17 C20 IC2B R8"}

p = Page("Filters", INSPECTOR)
p.put("C13", 110, 150, "t")
p.wire("in", (50, 150), "C13.0"); p.name("in", (50, 150), "left"); p.put("R1", 70, 190); p.wire("in", (70, 150), "R1.0"); p.ground("R1.1")
p.put("C14", 190, 150, "t"); p.wire("ha", "C13.1", "C14.0"); p.put("R3", 230, 90, "t"); p.wire("ha", (150, 150), (150, 90), "R3.0")
p.put("IC1A", 300, 160); p.wire("hb", "C14.1", "IC1A.0"); p.put("R2", 225, 190); p.wire("hb", (225, 150), "R2.0"); p.ground("R2.1")
p.wire("ho", "IC1A.1", (270, 215), (345, 215), (345, 160)); p.wire("ho", "R3.1", (345, 90), (345, 160)); p.put("R4", 390, 160, "t"); p.wire("ho", "IC1A.2", "R4.0")
p.wire("d", "R4.1", (450, 160)); p.wire("d", (450, 110), (450, 390)); p.put("R5", 420, 200); p.wire("d", (420, 160), "R5.0"); p.ground("R5.1")
for n, y in ((1, 110), (2, 250), (3, 390)):
    ci, cf, op, rm = N[n].split()[-4:]; t, r, m = f"t{n}", f"r{n}", f"n{n}"
    p.put(ci, 490, y, "t"); p.wire("d", (450, y), ci + ".0"); p.wire(t, ci + ".1", (530, y)); p.wire(t, (530, y - 35), (530, y + 15))
    p.put(f"V{n}_a", 620, y - 35, "b"); p.put(f"V{n}_b", 620, y + 15, "b"); p.wire(t, (530, y - 35), (550, y - 35)); p.wire(t, (530, y + 15), (550, y + 15))
    for node, x in ((f"q{n}", 600), (f"h{n}", 640)):
        p.wire(node, (x, y - 55), (x, y - 62)); p.name(node, (x, y - 62)); p.wire(node, (x, y + 35), (x, y + 42)); p.name(node, (x, y + 42), "down")
    p.put(op, 790, y + 25, "u"); p.wire(m, (690, y + 15), op + ".1"); p.ground(op + ".0"); p.put(cf, 735, y - 10); p.wire(m, cf + ".1", (735, y + 15)); p.wire(r, (735, y - 35), cf + ".0")
    p.wire(r, (690, y - 35), (840, y - 35), (840, y + 25)); p.wire(r, op + ".2", (870, y + 25)); p.name(r, (870, y + 25), "right")
    p.put(rm, 120, 280 + 50 * n, "t"); p.name(r, rm + ".0", "left"); p.wire("mx", rm + ".1", (170, 280 + 50 * n))
p.wire("mx", (170, 330), (170, 430)); p.put("IC3A", 270, 390, "u"); p.wire("mx", (170, 380), "IC3A.1"); p.ground("IC3A.0"); p.put("R9", 270, 330, "t"); p.wire("mx", (170, 330), "R9.0"); p.wire("mo", "R9.1", (320, 330), (320, 390))
p.put("R10", 360, 390, "t"); p.wire("mo", "IC3A.2", "R10.0"); p.wire("out", "R10.1", (400, 390)); p.name("out", (400, 390), "right")
p.zone("Less bass", "green", [90, 60], [[85, 70, 270, 155]], "Cuts below 120 Hz: the resonators get louder the darker their vactrols are, and would boom.")
p.zone("Made small", "amber", [372, 105], [[365, 142, 90, 90]], "33 times smaller, because each filter then makes its own note 50 times larger. In the real Korg this is 1k and 27 ohm.", tries=[("R4", 0.5, "twice as loud")])
p.zone("Three band-pass filters", "blue", [700, 38], [[462, 50, 390, 100], [462, 190, 390, 100], [462, 330, 390, 100]], "Each lets through one narrow band, like a vowel. The two capacitors differ a hundred times: half the square root of that, 5, is how sharp the peak is, at every pitch. "
       "Both boxes are resistors that see the same light: more light, a higher note.", tries=[("C15 C18", 2, "the first filter an octave lower"), ("C15", 0.25, "the first filter an octave higher, half as sharp, and quieter")])
p.zone("Mixer", "violet", [200, 292], [[90, 312, 300, 132]], "Adds the three together. The outputs r1, r2 and r3 of the block give each by itself, for panning them apart.")
p.read("ho", 350, 128); p.read("mo", 325, 362)

for n, refs in N.items():
    top, pot, rf, trim, rt, rl, rb, qa, rc, qb, rv, rd, led = refs.split()[:13]; b, k, j, q, h = (c + str(n) for c in "bkjqh")
    p = Page(f"Light {n}", INSPECTOR, **{f"freq{n}": [45, 140], f"trim{n}": [45, 330]})
    p.put(top, 110, 90); p.name("vp15", top + ".0"); p.put(pot, 110, 140); p.wire(f"pt{n}", top + ".1", pot + ".0"); p.ground(pot + ".2"); p.put(rf, 190, 140, "t"); p.wire(f"pw{n}", pot + ".1", rf + ".0")
    p.put(rl + "c", 190, 200, "t"); p.name(f"cv{n}", rl + "c.0", "left"); p.put(rl, 190, 250, "t"); p.name("lfo" if n < 3 else "l3", rl + ".0", "left")
    p.put(trim, 110, 330, "u"); p.name("vn15", trim + ".2"); p.ground(trim + ".0"); p.put(rt, 190, 330, "t"); p.wire(f"tw{n}", trim + ".1", rt + ".0")
    for r, y in ((rf, 140), (rl + "c", 200), (rl, 250), (rt, 330)):
        p.wire(b, r + ".1", (235, y))
    p.wire(b, (235, 140), (235, 330)); p.put(qa, 350, 200); p.wire(b, (235, 200), qa + ".1"); p.put(rb, 280, 240); p.wire(b, (280, 200), rb + ".0"); p.ground(rb + ".1"); p.name("e", qa + ".2", "down")
    p.put(rc, 360, 140, "u"); p.wire(f"c{n}", qa + ".0", rc + ".0"); p.put(qb, 420, 90, "u"); p.wire(f"g{n}", rc + ".1", (360, 90), qb + ".1"); p.name("vp15", qb + ".2")
    p.put(rv, 430, 150); p.wire(k, qb + ".0", rv + ".0"); p.put(f"V{n}_led", 430, 210); p.wire(f"a{n}", rv + ".1", f"V{n}_led.0"); p.put(f"V{n}_rs", 430, 270); p.wire(j, f"V{n}_led.1", f"V{n}_rs.0"); p.ground(f"V{n}_rs.1"); p.name(j, (430, 240), "left")
    p.put(rd, 520, 150); p.wire(k, (430, 120), (520, 120), rd + ".0"); p.put(led, 520, 210); p.wire(f"m{n}", rd + ".1", led + ".0"); p.ground(led + ".1")
    p.put(f"V{n}_on", 720, 130, "b"); p.put(f"V{n}_trap", 720, 220, "b"); p.wire(j, (620, 130), (650, 130)); p.name(j, (620, 130), "left"); p.wire(j, (630, 130), (630, 220), (650, 220))
    p.wire(q, (790, 130), (910, 130)); p.name(q, (910, 130), "right"); p.put(f"V{n}_mem", 850, 155); p.wire(q, (850, 130), f"V{n}_mem.0"); p.ground(f"V{n}_mem.1")
    p.wire(h, (790, 220), (910, 220)); p.name(h, (910, 220), "right"); p.wire(h, (810, 220), (810, 180), (720, 180), (720, 150))
    p.put(f"V{n}_slow", 835, 250); p.wire(h, (835, 220), f"V{n}_slow.0"); p.ground(f"V{n}_slow.1"); p.put(f"V{n}_hold", 890, 250); p.wire(h, (890, 220), f"V{n}_hold.0"); p.ground(f"V{n}_hold.1")
    p.zone("Adds up", "green", [240, 90], [[165, 122, 155, 222]], "Knob, jack, LFO and trimmer are added, and made about 80 times smaller: the transistor wants thousandths of a volt.", tries=[(rb, 0.5, "everything moves this filter half as far")] if n == 1 else [])
    p.zone("Octaves", "amber", [345, 262], [[325, 178, 65, 72]], "Every 18 mV more double the current. That turns volts into octaves, the way we hear pitch. All three transistors share one reference (last page).")
    p.zone("LED driver", "pink", [470, 45], [[395, 62, 165, 235]], "Makes the current a few hundred times larger for the LED, the panel lamp beside it included. How much depends on this transistor's gain, and that differs from one to the next: the trimmer is there to make up for it.")
    p.zone("Inside the vactrol", "blue", [690, 90], [[645, 105, 270, 175]], "Not real parts: they stand in for what light does in the two light-dependent resistors on the first page. Set to match the data sheet of the VTL5C3/2: 55k at 1 mA, 1.5k at 40 mA. Real ones differ from each other, most of all in dim light.")
    p.read(k, 440, 110); p.read(q, 860, 118)

p = Page("LFO and reference", [620, 440, 320, 130], lfo_speed=[785, 330], lfo_depth=[165, 310], invert3=[530, 425])
p.put("VP", 110, 110, "b"); p.wire("vp15", (110, 90), (110, 75)); p.name("vp15", (110, 75)); p.put("VN", 110, 210, "b"); p.wire("vn15", (110, 190), (110, 175)); p.name("vn15", (110, 175))
p.put("IC4B_q", 420, 110, "b"); p.put("IC4B", 600, 110, "b"); p.wire("tq", (490, 110), (530, 110))
for x in (420, 600):
    p.wire("vp15", (x, 90), (x, 75)); p.name("vp15", (x, 75))
p.wire("lq", (670, 110), (720, 110), (720, 250)); p.put("R38", 510, 180, "tf"); p.wire("lq", "R38.0", (720, 180)); p.wire("lp", (350, 110), (320, 110), (320, 180)); p.put("R37", 270, 180, "t"); p.wire("lp", "R37.1", (320, 180)); p.wire("lp", (320, 180), "R38.1")
p.put("P4", 720, 270, "f"); p.put("R40", 720, 320); p.wire("slow", "P4.2", "R40.0"); p.ground("R40.1"); p.put("R39", 620, 270, "tf"); p.wire("lw", "P4.1", "R39.0")
p.put("IC4A", 430, 280, "fu"); p.wire("li", "R39.1", "IC4A.1"); p.ground("IC4A.0"); p.put("C22", 430, 225, "t"); p.wire("li", "C22.1", (480, 225), (480, 270)); p.wire("tri", "C22.0", (380, 225), (380, 280)); p.wire("tri", "R37.0", (230, 180), (230, 280)); p.wire("tri", (230, 280), "IC4A.2")
p.put("P5", 230, 310); p.wire("tri", (230, 280), "P5.0"); p.ground("P5.2"); p.wire("lfo", "P5.1", (300, 310)); p.name("lfo", (300, 310))
p.put("R43", 330, 370, "t"); p.wire("lfo", (290, 310), (290, 370)); p.wire("lfo", (290, 370), "R43.0"); p.put("IC4C", 420, 380, "u"); p.wire("iv", "R43.1", "IC4C.1"); p.ground("IC4C.0"); p.put("R42", 420, 430, "t"); p.wire("iv", (370, 370), (370, 430), "R42.0"); p.wire("lx", "R42.1", (465, 430), (465, 380)); p.wire("lx", "IC4C.2", (465, 380))
p.put("SW1b", 520, 380, "t"); p.wire("lx", (465, 380), "SW1b.0"); p.put("SW1a", 380, 490, "t"); p.wire("lfo", (290, 370), (290, 490), "SW1a.0"); p.wire("l3", "SW1b.1", (580, 380), (580, 490)); p.wire("l3", "SW1a.1", (590, 490)); p.name("l3", (590, 490))
p.put("R35", 850, 90); p.name("vp15", "R35.0"); p.put("Q7", 860, 150, "f"); p.wire("ref", "R35.1", "Q7.0"); p.ground("Q7.1"); p.put("R36", 850, 210); p.wire("e", "Q7.2", "R36.0"); p.put("IC3B", 890, 290, "fu"); p.wire("eo", "R36.1", (850, 290), "IC3B.2")
p.wire("ref", (850, 120), (935, 120), (935, 280), "IC3B.1"); p.ground("IC3B.0"); p.put("C21", 890, 240, "tf"); p.wire("ref", "C21.0", (935, 240)); p.wire("eo", "C21.1", (850, 240)); p.put("D4", 800, 210); p.wire("e", (850, 180), (800, 180), "D4.0"); p.ground("D4.1"); p.name("e", (800, 180), "left")
p.zone("Up and down", "blue", [500, 240], [[375, 200, 300, 112]], "A capacitor filled and emptied at a steady rate makes a triangle. At its fastest it takes 1.4 seconds: this is a slow, breathing movement.", tries=[("C22", 0.1, "ten times faster")])
p.zone("Turns round", "amber", [470, 48], [[250, 58, 440, 140]], "Sits at one of two ends, and changes over when the triangle has reached 6.5 to 7 V. On the board this is one op-amp; here it is a switch with two states.", tries=[("R37", 0.5, "turns round earlier: half as high and twice as fast")])
p.zone("Against each other", "violet", [330, 455], [[285, 345, 310, 160]], "Turns the triangle upside down for the third filter. With the knob invert3 up, it falls while the others rise.")
p.zone("Reference", "pink", [815, 45], [[775, 65, 170, 260]], "Holds 4.5 millionths of an ampere through one transistor. The other three start from there, and because all four are alike, warmth moves them together.")
p.read("tri", 235, 235); p.read("e", 760, 160)
save("resonators")
