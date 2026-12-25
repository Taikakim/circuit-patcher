#!/usr/bin/env python3
"""Lays out the gritty twin filters on three pages and writes gritty_twin.json next to this file; see page.py."""
from page import Page, save, start

start("gritty_twin")
BOX = [520, 470, 420, 108]
FILTERS = {
    "h": dict(page="High-pass", side="hp", ic="IC9", c1="C26", fa="R107", fb="R106", fc="C27", c2="C15", op="IC8", gf="R99", d1="D10", d2="D9", gc="C16", gr="R101", co="C14", pr="R92", peak="VR19", bb="R105", ba="R103"),
    "l": dict(page="Low-pass", side="lp", ic="IC10", c1="C29", fa="R111", fb="R113", fc="C30", c2="C28", op="IC11", gf="R117", d1="D20", d2="D21", gc="C31", gr="R116", co="C32", pr="R127", peak="VR22", bb="R115", ba="R112")}
for k, n in FILTERS.items():
    high, side, q = k == "h", n["side"], lambda r: f"{n['ic']}_{r}"
    p = Page(n["page"], BOX, **{side + "_peak": [800, 405]})
    # control
    p.put(q("R1"), 110, 90, "t"); p.name(k + "c", q("R1") + ".0", "left"); p.put(q("R2"), 200, 90, "t"); p.wire(k + "q", q("R1") + ".1", q("R2") + ".0"); p.put(q("Q1"), 160, 150, "f"); p.wire(k + "q", (150, 90), q("Q1") + ".0")
    p.put(n["bb"], 240, 50, "u"); p.wire(k + "b", (240, 90), n["bb"] + ".0"); p.name("m6", n["bb"] + ".1"); p.put(n["ba"], 290, 90, "t"); p.wire(k + "b", q("R2") + ".1", n["ba"] + ".0"); p.ground(n["ba"] + ".1")
    # the two resistors
    p.put(q("Q2"), 300, 290, "tu"); p.put(q("Q3"), 440, 290, "tu"); p.wire(k + "base", q("Q1") + ".1", (440, 150), q("Q3") + ".1"); p.wire(k + "base", (300, 150), q("Q2") + ".1")
    p.put(q("R3"), 370, 110); p.wire(k + "base", q("R3") + ".1", (370, 150)); p.name("vp15", q("R3") + ".0"); p.name(k + "e", q("Q1") + ".2", "down")
    p.wire(k + "m", q("Q2") + ".2", q("Q3") + ".0"); p.put(n["c1"], 370, 350); p.wire(k + "m", (370, 300), n["c1"] + ".0")
    # follower
    p.put(q("J1"), 570, 300, "b"); p.wire(k + "g", q("Q3") + ".2", (500, 300)); p.put(q("R4"), 570, 150); p.name("vp15", q("R4") + ".0"); p.wire(k + "jd", q("R4") + ".1", q("J1") + ".0")
    p.put(q("Q5"), 650, 200, "u"); p.wire(k + "jd", (570, 200), q("Q5") + ".1"); p.name("vp15", q("Q5") + ".2")
    p.put(q("R5"), 615, 345, "t"); p.put(q("R6"), 570, 385); p.wire(k + "js", q("J1") + ".1", q("R6") + ".0"); p.wire(k + "js", (570, 345), q("R5") + ".0"); p.name("m6", q("R6") + ".1", "down")
    # amplifier
    p.put(n["op"], 740, 335, "u"); p.wire(k + "o", q("R5") + ".1", n["op"] + ".0"); p.wire(k + "o", q("Q5") + ".0", (660, 345))
    p.wire(k + "n", n["op"] + ".1", (690, 325), (690, 125))
    p.wire(k + "v", (790, 335), (790, 180))
    for r, y, how in ((n["gf"], 280, "t"), (n["d1"], 230, "t"), (n["d2"], 180, "tf")):
        p.put(r, 740, y, how); a, b = (r + ".0", r + ".1") if how == "t" else (r + ".1", r + ".0"); p.wire(k + "n", (690, y), a); p.wire(k + "v", b, (790, y))
    p.put(n["gc"], 740, 125, "t"); p.wire(k + "n", (690, 125), n["gc"] + ".0"); p.put(n["gr"], 840, 150); p.wire(k + "k", n["gc"] + ".1", n["gr"] + ".0"); p.ground(n["gr"] + ".1")
    # output and feedback
    p.put(n["co"], 840, 335, "t"); p.wire(k + "v", n["op"] + ".2", n["co"] + ".0"); p.wire(k + "p", n["co"] + ".1", (910, 335)); p.name(k + "p", (910, 335), "right")
    p.put(n["peak"], 910, 405, "f"); p.wire(k + "p", (910, 335), n["peak"] + ".0"); p.ground(n["peak"] + ".2"); p.put(n["pr"], 860, 380); p.wire(k + "p", n["pr"] + ".0", n["co"] + ".1"); p.wire(k + "w", n["pr"] + ".1", (860, 405), n["peak"] + ".1")
    p.put(n["fb"], 450, 450, "t"); p.put(n["fc"], 450, 495, "t"); p.wire(k + "w", (860, 405), (860, 450), n["fb"] + ".1"); p.wire(k + "w", n["fc"] + ".1", (490, 495), (490, 450))
    p.wire(k + "f", n["c1"] + ".1", (370, 450), n["fb"] + ".0"); p.wire(k + "f", (410, 450), (410, 495), n["fc"] + ".0"); p.put(n["fa"], 370, 500); p.wire(k + "f", (370, 450), n["fa"] + ".0"); p.ground(n["fa"] + ".1")
    if high:
        p.ground(q("Q2") + ".0"); p.put("R100", 110, 410, "t"); p.name("in", "R100.0", "left"); p.put("R104", 170, 460); p.wire("hi", (170, 410), "R104.0"); p.ground("R104.1")
        p.put("C15", 480, 350, "u"); p.wire("hi", "R100.1", (480, 410), "C15.0"); p.wire("hg", (480, 300), "C15.1")
        p.zone("Input", "green", [70, 340], [[85, 390, 110, 95]], "A 10 V wave becomes 23 mV here. The two transistors only work as resistors while the voltage across them is tiny.", tries=[("R100", 0.5, "twice the level into the filter")])
    else:
        p.put("R108", 110, 300, "t"); p.name("hp", "R108.0", "left"); p.put("R109", 190, 350); p.wire("li", "R108.1", q("Q2") + ".0"); p.wire("li", (190, 300), "R109.0"); p.ground("R109.1")
        p.put("C28", 480, 350); p.wire("lg", (480, 300), "C28.0"); p.ground("C28.1")
        p.zone("From the high-pass", "green", [60, 225], [[85, 280, 125, 95]], "48 times smaller again, for the same reason as at the input.", tries=[("R108", 0.5, "twice the level into the low-pass")])
    p.zone("Cutoff control", "amber", [40, 30], [[85, 70, 240, 105]], f"The three transistors share the current through {q('R3')}. The higher the control voltage lifts the left one, the less it takes, and the more is left for the other two: the cutoff rises. 14 mV for every volt; 18 mV double the current.",
           tries=[(q("R1"), 2, "the knob and the jacks move the cutoff half as far"), (q("R3"), 2, "half the current: 1.7 octaves lower, as the left one then also sits lower")])
    p.zone("Two transistors as resistors", "blue", [300, 215], [[270, 262, 225, 52]], "No supply reaches them: they carry only the wave, running backwards, with their collectors and emitters swapped. The current into their bases sets how well they conduct. The wave disturbs that current a little, so the whistle is lopsided."
           + (" Here the input comes in through C15, at the end where a low-pass has its ground; that makes a high-pass of 6 dB per octave." if high else ""), tries=[(f"{n['c1']} {n['c2']}", 2, "the whole filter an octave lower")])
    p.zone("Follower", "violet", [590, 105], [[500, 170, 175, 195]], "Passes the voltage of the last capacitor on without loading it. A JFET takes no current at its input; the transistor behind it makes it stiff.")
    p.zone("Amplifier with diodes", "pink", [700, 82], [[695, 160, 90, 197]], "58 times louder, for small waves only. From about 0.3 V the diodes conduct and hold the output there. They lie in the path of the wave itself, not in the feedback: this filter growls at every pitch, the later one mostly at the cutoff.",
           tries=[(n["gr"], 0.5, "whistles much earlier")])
    p.zone("Peak", "green", [600, 420], [[395, 432, 110, 75], [845, 355, 85, 70]], "Part of the output goes back to the first capacitor, 26 times smaller. From 7.5 on the filter whistles by itself.", tries=[(n["fb"], 2, "no longer whistles")])
    p.read(k + "v", 795, 300); p.read(k + "g", 505, 268)

p = Page("Cutoff controls", [660, 440, 280, 130], hp_cutoff=[50, 70], hp_depth=[50, 170], hp_mod=[245, 170], lp_cutoff=[50, 340], lp_depth=[50, 440], lp_mod=[245, 440])
for k, side, y, (cut, cutr, cv, cvr, mod, modr, adj, adjr, s, op, f, g) in (("h", "hp", 20, "VR20 R91 VR17 R78 VR18 R79 VR7 R76 R96 IC12A R93 R98".split()), ("l", "lp", 290, "VR21 R129 VR24 R130 VR23 R131 VR8 R128 R95 IC12B R94 R97".split())):
    p.put(cut, 110, y + 50); p.name("vp15", cut + ".0"); p.name("vn15", cut + ".2", "down"); p.put(cutr, 175, y + 50, "t"); p.wire(k + "kw", cut + ".1", cutr + ".0")
    p.put(cv, 110, y + 150); p.name(side + "_cv", cv + ".0"); p.ground(cv + ".2"); p.put(cvr, 175, y + 150, "t"); p.wire(k + "cw", cv + ".1", cvr + ".0")
    p.put(mod, 300, y + 150); p.name("mod", mod + ".0"); p.ground(mod + ".2"); p.put(modr, 360, y + 150, "t"); p.wire(k + "dw", mod + ".1", modr + ".0")
    p.put(adj, 285, y + 45, "b"); p.put(adjr, 374, y + 15, "t"); p.wire(k + "adj", adj + ".0", (285, y + 15), adjr + ".0")
    p.wire(k + "s", cutr + ".1", (205, y + 50), (205, y + 150), cvr + ".1"); p.wire(k + "s", (205, y + 100), (400, y + 100), (400, y + 90), (510, y + 90)); p.wire(k + "s", adjr + ".1", (400, y + 15), (400, y + 90)); p.wire(k + "s", modr + ".1", (400, y + 150), (400, y + 100))
    p.put(s, 440, y + 130); p.wire(k + "s", (440, y + 90), s + ".0"); p.ground(s + ".1")
    p.put(op, 540, y + 100); p.wire(k + "s", (510, y + 90), op + ".0"); p.wire(k + "sn", op + ".1", (490, y + 110), (490, y + 160)); p.put(f, 540, y + 160, "t"); p.wire(k + "sn", (490, y + 160), f + ".0"); p.put(g, 490, y + 205); p.wire(k + "sn", (490, y + 160), g + ".0"); p.ground(g + ".1")
    p.wire(k + "c", f + ".1", (590, y + 160), (590, y + 100), op + ".2"); p.wire(k + "c", (590, y + 100), (610, y + 100)); p.name(k + "c", (610, y + 100), "right")
    what = "high-pass" if k == "h" else "low-pass"
    p.zone(f"Adds up, {what}", "blue" if k == "h" else "violet", [420, y + 35], [[425, y + 75, 175, 155]], "Knob, trimmer and jacks are added in one resistor, then made 22 times larger. The trimmer stands where the service manual wants it: whistling at 500 Hz with the knob in the middle.",
           tries=[(cutr, 2, "the knob reaches half as far up and down")])
p.put("VP", 730, 85, "b"); p.wire("vp15", "VP.0", (730, 50)); p.name("vp15", (730, 50)); p.put("VN", 870, 85, "b"); p.wire("vn15", "VN.0", (870, 50)); p.name("vn15", (870, 50))
p.put("R110", 740, 180, "t"); p.name("vn15", "R110.0", "left"); p.put("C25", 800, 220); p.wire("m6", "R110.1", (850, 180)); p.wire("m6", (800, 180), "C25.0"); p.ground("C25.1"); p.name("m6", (850, 180), "right")
p.put("R123", 740, 320, "t"); p.name("lp", "R123.0", "left"); p.put("R121", 800, 360); p.wire("va", "R123.1", (800, 320), "R121.0"); p.ground("R121.1")
save("gritty_twin")
