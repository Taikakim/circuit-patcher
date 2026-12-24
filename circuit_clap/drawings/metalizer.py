#!/usr/bin/env python3
"""Lays out the YuSynth Metalizer on three pages and writes metalizer.json next to this file; see page.py and chip3320.py."""
from page import Page, save, start
from chip3320 import rails

start("metalizer")


def fold(p, n, x, y, c, ri, rb, qp, qn, rp, rn, ro, op, rf, cf):
    a, b, cc, ep, en, m, o = (f"f{n}{k}" for k in ("a", "b", "c", "p", "n", "m", "o"))
    X = lambda d: x + d
    p.put(c, X(55), y, "t"); p.put(ri, X(120), y, "t"); p.wire(a, f"{c}.1", f"{ri}.0"); p.wire(b, f"{ri}.1", (X(205), y)); p.put(rb, X(165), y + 45); p.wire(b, (X(165), y), f"{rb}.0"); p.ground(f"{rb}.1")
    p.wire(b, (X(205), y - 35), (X(205), y + 35)); p.put(qp, X(240), y - 35, "u"); p.put(qn, X(240), y + 35); p.wire(b, (X(205), y - 35), f"{qp}.1"); p.wire(b, (X(205), y + 35), f"{qn}.1")
    p.put(rp, X(250), y - 95); p.name("vp15", f"{rp}.0"); p.wire(ep, f"{rp}.1", f"{qp}.2"); p.put(rn, X(250), y + 95); p.name("vn15", f"{rn}.1", "down"); p.wire(en, f"{qn}.2", f"{rn}.0")
    p.wire(cc, f"{qp}.0", f"{qn}.0"); p.put(ro, X(305), y, "t"); p.wire(cc, (X(250), y), f"{ro}.0"); p.put(op, X(400), y + 10, "u"); p.wire(m, f"{ro}.1", f"{op}.1"); p.ground(f"{op}.0")
    p.put(rf, X(400), y - 45, "t"); p.put(cf, X(400), y - 98, "t"); p.wire(m, (X(345), y), (X(345), y - 98), f"{cf}.0"); p.wire(m, (X(345), y - 45), f"{rf}.0")
    p.wire(o, f"{cf}.1", (X(450), y - 98), (X(450), y + 10)); p.wire(o, f"{rf}.1", (X(450), y - 45)); p.wire(o, f"{op}.2", (X(480), y + 10))


p = Page("Folds 1 and 2", [480, 400, 460, 150])
fold(p, 1, 20, 190, "C3", "R19", "R20", "Q5", "Q6", "R21", "R22", "R23", "IC2b", "R24", "C4"); fold(p, 2, 495, 190, "C5", "R25", "R26", "Q7", "Q8", "R27", "R28", "R29", "IC2c", "R30", "C6")
p.name("o1", "C3.0", "left"); p.wire("f1o", (500, 200), (515, 200), (515, 190), "C5.0"); p.wire("f2o", (975, 200), (978, 200)); p.name("f2o", (945, 200), "down")
p.zone("One fold", "blue", [130, 40], [[190, 60, 105, 265]],
       "Two transistors pull against each other. A small wave goes through; a bigger one shuts one of them, the other takes over, and the wave turns back. That is a fold.",
       tries=[("R20", 0.3, "the first fold comes later")])
p.zone("Louder again", "green", [400, 60], [[355, 78, 130, 147]], "What one fold has flattened is made bigger, so that the next one can fold it again. Four in a row: up to dozens of corners in one period.")
p.read("f1o", 440, 235); p.read("f1b", 90, 160)

p = Page("Folds 3 and 4", [480, 440, 460, 125])
fold(p, 3, 20, 190, "C7", "R31", "R32", "Q9", "Q10", "R33", "R34", "R36", "IC2d", "R35", "C8"); fold(p, 4, 495, 190, "C9", "R37", "R38", "Q11", "Q12", "R39", "R40", "R42", "IC2a", "R41", "C10")
p.name("f2o", "C7.0", "left"); p.wire("f3o", (500, 200), (515, 200), (515, 190), "C9.0")
p.wire("f4o", (945, 200), (945, 370), (860, 370)); p.put("C11", 840, 370, "tf"); p.wire("out", "C11.1", (770, 370)); p.put("RL", 790, 405); p.wire("out", (790, 370), "RL.0"); p.ground("RL.1"); p.name("out", (770, 370), "left")
p.zone("How loud it comes out", "amber", [830, 60], [[830, 78, 125, 147]], "The last fold always hands over about the same height, so the shape knob changes the tone and hardly the level.", tries=[("R41", 0.5, "half as loud")])

p = Page("How loud it goes in", [480, 470, 460, 107], cv1_amount=[415, 250], cv2_amount=[415, 325], shape=[415, 400])
p.put("R3", 80, 180, "t"); p.name("in", "R3.0", "left"); p.put("Q1", 210, 180); p.wire("b1", "R3.1", "Q1.1"); p.put("R4", 140, 220); p.wire("b1", (140, 180), "R4.0"); p.ground("R4.1")
p.put("Q2", 320, 180, "f"); p.put("R7", 380, 220); p.wire("b2", "Q2.1", (380, 180), "R7.0"); p.ground("R7.1"); p.wire("em", "Q1.2", (220, 225), (310, 225), "Q2.2")
p.put("R5", 220, 90); p.put("R6", 310, 90); p.name("vp15", "R5.0"); p.name("vp15", "R6.0"); p.wire("c1", "R5.1", "Q1.0"); p.wire("c2", "R6.1", "Q2.0"); p.wire("c1", (220, 135), (190, 135)); p.name("c1", (190, 135), "left"); p.wire("c2", (310, 135), (340, 135)); p.name("c2", (340, 135), "right")
p.put("R15", 265, 260); p.wire("em", (265, 225), "R15.0"); p.put("Q4", 255, 320); p.wire("ct", "R15.1", "Q4.0"); p.ground("Q4.1"); p.put("R18", 265, 400); p.wire("e3", "Q4.2", "R18.0"); p.name("vn15", "R18.1", "down")
p.put("Q3", 160, 330, "u"); p.ground("Q3.0"); p.wire("e3", "Q3.2", (170, 290), (205, 290), (205, 365), (265, 365)); p.put("R16", 70, 330, "t"); p.name("sv", "R16.0", "left"); p.wire("b3", "R16.1", "Q3.1")
p.put("R43", 115, 285); p.name("vp15", "R43.0"); p.wire("b3", "R43.1", (115, 330)); p.put("R17", 115, 375); p.wire("b3", (115, 330), "R17.0"); p.ground("R17.1")
p.put("R8", 480, 90, "t"); p.name("c2", "R8.0", "left"); p.put("R9", 480, 150, "t"); p.name("c1", "R9.0", "left"); p.put("IC1b", 610, 120, "u"); p.wire("m1", "R8.1", (530, 90), (530, 110), "IC1b.1"); p.wire("p1", "R9.1", (545, 150), (545, 130), "IC1b.0")
p.put("R10", 545, 185); p.wire("p1", (545, 150), "R10.0"); p.ground("R10.1"); p.put("R11", 610, 50, "t"); p.wire("m1", (530, 90), (530, 50), "R11.0"); p.wire("o1", "R11.1", (670, 50), (670, 120)); p.wire("o1", "IC1b.2", (710, 120)); p.name("o1", (710, 120), "right")
for pot, top, w, r, y in (("VR1", "cv1", "w1", "R44", 250), ("VR2", "cv2", "w2", "R12", 325), ("VR3", "vp15", "w3", "R13", 400)):
    p.put(pot, 480, y); p.name(top, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 560, y, "t"); p.wire(w, f"{pot}.1", f"{r}.0"); p.wire("sm", f"{r}.1", (620, y))
p.wire("sm", (620, 250), (620, 400)); p.put("IC1a", 710, 330, "u"); p.wire("sm", (620, 320), "IC1a.1"); p.ground("IC1a.0"); p.put("R14", 710, 265, "t"); p.wire("sm", (620, 265), "R14.0"); p.wire("sv", "R14.1", (770, 265), (770, 330)); p.wire("sv", "IC1a.2", (790, 330)); p.name("sv", (790, 330), "right")
rails(p, 830, 50)
p.zone("Volume before folding", "blue", [150, 45], [[165, 55, 190, 185]], "A pair of transistors shares one current. More current, a louder wave, more folds.", tries=[("R4", 0.5, "half as loud into the folds")])
p.zone("Shape and two CVs", "amber", [650, 215], [[455, 222, 330, 208]], "An envelope or a slow LFO here sweeps the folds. This is the sound to try first.")
p.zone("Who gets the current", "violet", [60, 440], [[100, 255, 195, 172]], "Q3 and Q4 split what R18 pulls. A little more voltage on Q3 and much less is left for the wave.")
p.read("o1", 680, 145); p.read("em", 275, 240); p.read("sv", 720, 365)
save("metalizer")
