#!/usr/bin/env python3
"""Lays out the four-transistor fuzz on two pages and writes fuzz4.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("fuzz4")


def stage(p, x, n, q, rb, rf, cf, rc, re, xb, clip=()):
    """Transistor at x + 240, feedback between x + 100 and x + 250."""
    b, c, e, d = f"b{n}", f"c{n}", f"e{n}", f"d{n}"
    p.put(q, x + 240, 260); p.put(rb, xb, 320); p.wire(b, (xb, 260), f"{rb}.0"); p.ground(f"{rb}.1"); p.put(re, x + 250, 320); p.wire(e, f"{q}.2", f"{re}.0"); p.ground(f"{re}.1")
    p.put(rc, x + 250, 60); p.name("v9", f"{rc}.0"); p.wire(c, f"{rc}.1", f"{q}.0")
    p.wire(b, (x + 100, 260), (x + 100, 85 if clip else 160))
    for ref, y in ((rf, 205), (cf, 160)):
        p.put(ref, x + 175, y, "tf"); p.wire(b, (x + 100, y), f"{ref}.1"); p.wire(c, f"{ref}.0", (x + 250, y))
    if clip:
        d1, d2, cd = clip
        p.put(d1, x + 140, 125, "t"); p.put(d2, x + 140, 85, "tf"); p.wire(b, (x + 100, 125), f"{d1}.0"); p.wire(b, (x + 100, 85), f"{d2}.1")
        p.wire(d, f"{d2}.0", (x + 175, 85), (x + 175, 125), f"{d1}.1"); p.put(cd, x + 212, 110, "t"); p.wire(d, (x + 175, 110), f"{cd}.0"); p.wire(c, f"{cd}.1", (x + 250, 110))


p = Page("First clipper", [540, 440, 400, 130], sustain=[430, 395])
p.name("in", (40, 260), "left"); p.put("R1", 80, 260, "t"); p.wire("in", (40, 260), "R1.0"); p.put("C1", 140, 260, "t"); p.wire("i1", "R1.1", "C1.0");
stage(p, 80, 1, "Q1", "R2", "R3", "C2", "R5", "R4", 210); p.wire("b1", "C1.1", "Q1.1")
p.put("C3", 380, 230, "t"); p.wire("c1", (330, 230), "C3.0"); p.put("R6", 430, 260); p.wire("st", "C3.1", (430, 230), "R6.0"); p.put("R7", 430, 320); p.wire("sb", "R6.2", "R7.0"); p.ground("R7.1")
p.put("C4", 490, 260, "t"); p.wire("sw", "R6.1", "C4.0"); p.put("R8", 550, 260, "t"); p.wire("i2", "C4.1", "R8.0")
stage(p, 510, 2, "Q2", "R9", "R10", "C5", "R11", "R12", 590, ("D1", "D2", "C6")); p.wire("b2", "R8.1", "Q2.1"); p.wire("c2", (760, 230), (810, 230)); p.name("c2", (810, 230), "right")
p.put("B1", 865, 60, "b"); p.wire("v9", (865, 80), (865, 100)); p.name("v9", (865, 100), "down")
p.zone("First stage", "green", [130, 60], [[165, 140, 185, 135], [310, 282, 45, 75]], "Lifts the wave before anything is cut off.", tries=[("R1", 2, "tamer: nearly half the gain in front")])
p.zone("Sustain", "amber", [375, 195], [[405, 210, 65, 140]], "How hard the clippers are driven. More of it squares the wave and holds quiet tails up, which is where the name comes from.")
p.zone("Clipper", "pink", [625, 15], [[600, 64, 145, 76]],
       "Two silicon diodes from the output back to the input: when the wave there passes about half a volt they open and take the gain away.")
for n, x, y in (("c1", 345, 190), ("c2", 775, 215)):
    p.read(n, x, y)

p = Page("Second clipper and tone", [480, 440, 460, 130], tone=[625, 345], volume=[870, 345])
p.name("c2", (50, 260), "left"); p.put("C7", 90, 260, "t"); p.wire("c2", (50, 260), "C7.0"); p.put("R13", 150, 260, "t"); p.wire("i3", "C7.1", "R13.0")
stage(p, 110, 3, "Q3", "R14", "R15", "C8", "R17", "R16", 190, ("D3", "D4", "C9")); p.wire("b3", "R13.1", "Q3.1")
p.wire("c3", (360, 225), (420, 225)); p.put("C10", 460, 225, "t"); p.wire("c3", (420, 225), "C10.0"); p.put("R20", 560, 260); p.wire("th", "C10.1", (560, 225), "R20.0"); p.put("R18", 510, 275); p.wire("th", (510, 225), "R18.0"); p.ground("R18.1")
p.put("R19", 460, 340, "t"); p.wire("c3", (420, 225), (420, 340), "R19.0"); p.put("C11", 560, 380); p.wire("tl", "R20.2", "C11.0"); p.wire("tl", "R19.1", (560, 340)); p.ground("C11.1")
p.put("C12", 620, 260, "t"); p.wire("tw", "R20.1", "C12.0"); p.put("Q4", 740, 260); p.wire("b4", "C12.1", "Q4.1"); p.put("R22", 670, 190); p.name("v9", "R22.0"); p.wire("b4", "R22.1", (670, 260)); p.put("R21", 670, 320); p.wire("b4", (670, 260), "R21.0"); p.ground("R21.1")
p.put("R24", 750, 170); p.name("v9", "R24.0"); p.wire("c4", "R24.1", (750, 240)); p.put("R23", 750, 320); p.wire("e4", "Q4.2", "R23.0"); p.ground("R23.1")
p.put("C13", 810, 215, "t"); p.wire("c4", (750, 215), "C13.0"); p.put("R25", 870, 260); p.wire("vt", "C13.1", (870, 215), "R25.0"); p.ground("R25.2"); p.wire("out", "R25.1", (920, 260)); p.name("out", (920, 260), "right")
p.zone("The same again", "pink", [130, 20], [[200, 64, 145, 76]], "What the first clipper left round becomes nearly square here.")
p.zone("Tone", "blue", [440, 180], [[435, 200, 160, 205]],
       "Highs come through the upper way, lows through the lower one, and the knob blends the two. In the middle neither carries much around 800 Hz: the hollow sound this circuit is known for.",
       tries=[("C11", 0.39, "fills the hollow")])
p.zone("Last stage", "green", [650, 120], [[640, 140, 135, 210]], "Makes up for what the tone knob took.", tries=[("R23", 2, "half as loud")])
for n, x, y in (("c3", 375, 195), ("tw", 590, 295)):
    p.read(n, x, y)
save("fuzz4")
