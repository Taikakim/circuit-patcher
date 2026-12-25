#!/usr/bin/env python3
"""Lays out the Buzzy Filter filter on three pages and writes buzzy_filter.json next to this file; see page.py."""
from page import Page, save, start

start("buzzy_filter")
INSPECTOR = [480, 470, 460, 107]
p = Page("Filter", INSPECTOR, gain=[45, 210], resonance=[195, 440])


def rails(ref):
    p.name("vp5", ref + ".2"); p.ground(ref + ".3")


p.put("P1", 90, 210); p.wire("in", (50, 160), (90, 160), "P1.0"); p.name("in", (50, 160), "left"); p.ground("P1.2"); p.put("R1", 145, 210, "t"); p.wire("pw", "P1.1", "R1.0"); p.put("C1", 200, 210, "t"); p.wire("ra", "R1.1", "C1.0")
p.wire("a", "C1.1", (240, 210)); p.wire("a", (240, 210), (240, 60)); p.put("U1a", 300, 210); p.wire("a", (240, 210), "U1a.0"); rails("U1a")
p.put("C2", 290, 60, "t"); p.wire("a", (240, 60), "C2.0"); p.put("R3", 290, 105, "t"); p.wire("a", (240, 105), "R3.0"); p.put("R2", 290, 150, "t"); p.wire("a", (240, 150), "R2.0")
p.wire("hp", "R2.1", (350, 150), (350, 210)); p.wire("hp", "U1a.1", (350, 210)); p.name("hp", (350, 150))
p.wire("lp", "C2.1", (340, 60)); p.wire("lp", "R3.1", (340, 105)); p.wire("lp", (340, 60), (340, 105)); p.wire("lp", (340, 60), (920, 60), (920, 210)); p.name("lp", (920, 60))
p.put("R7", 390, 210, "t"); p.put("R12", 660, 210, "t"); p.wire("hp", (350, 210), "R7.0")
for n, rin, rs, top, low, ota, cap, inv, out, x in ((2, "R7", "R8", "R9", "R10", "U2", "C4", "U1b", "bp", 430), (3, "R12", "R13", "R14", "R15", "U3", "C5", "U1c", "lp", 700)):
    m, h, i, c = f"m{n}", f"h{n}", f"i{n - 1}", f"c{n}"
    p.put(rs, x, 250); p.wire(m, rin + ".1", (x, 210)); p.wire(m, (x, 210), rs + ".0"); p.put(ota, x + 65, 220, "u"); p.wire(m, (x, 210), ota + ".1")
    p.wire(h, rs + ".1", (x, 290)); p.wire(h, (x + 25, 230), (x + 25, 290)); p.wire(h, (x + 25, 230), ota + ".0"); p.wire(h, (x, 290), (x + 25, 290)); p.put(low, x, 330); p.wire(h, (x, 290), low + ".0"); p.ground(low + ".1")
    p.put(top, x + 60, 290, "tf"); p.wire(h, (x + 25, 290), top + ".1"); p.name("vp5", top + ".0", "right")
    p.wire(c, ota + ".3", (x + 75, 178)); p.name(c, (x + 75, 178)); p.name("vp5", ota + ".4", "down")
    p.d["flags"].append(dict(node="0", at=p.at(ota + ".5"), side="up"))
    p.put(inv, x + 160, 220); p.wire(i, ota + ".2", inv + ".0"); rails(inv); p.put(cap, x + 160, 150, "t"); p.wire(i, (x + 115, 220), (x + 115, 150), cap + ".0"); p.wire(out, cap + ".1", (x + 205, 150), (x + 205, 220)); p.wire(out, inv + ".1", (x + 205, 220))
p.wire("bp", (635, 220), (635, 210), "R12.0"); p.wire("lp", (905, 220), (920, 220), (920, 210)); p.name("bp", (635, 150))
p.put("R23", 180, 390, "tf"); p.wire("a", (240, 210), (240, 390)); p.wire("a", "R23.0", (240, 390)); p.put("P3", 135, 440); p.wire("qw", "R23.1", (155, 390), "P3.1"); p.name("bp", "P3.2", "down"); p.wire("qb", "P3.0", (135, 410), (62, 410))
p.put("C6", 62, 440); p.wire("qb", (62, 410), "C6.0"); p.ground("C6.1"); p.name("qb", (62, 410))
p.put("D1", 290, 390, "t"); p.put("D2", 290, 430, "tf"); p.wire("a", (240, 390), "D1.0"); p.wire("a", (240, 390), (240, 430), "D2.1"); p.wire("dd", "D1.1", (335, 390)); p.wire("dd", "D2.0", (335, 430)); p.wire("dd", (335, 390), (335, 430))
p.put("R21", 380, 390, "t"); p.wire("dd", (335, 390), "R21.0"); p.name("bp", "R21.1", "right"); p.put("R22", 380, 430, "t"); p.wire("dd", (335, 430), "R22.0"); p.name("qb", "R22.1", "right")
p.put("D5", 185, 280, "u"); p.wire("a", (240, 310), "D5.0"); p.name("vp5", "D5.1"); p.put("D4", 185, 340, "u"); p.wire("a", (185, 310), "D4.1"); p.ground("D4.0")
p.zone("Adds up", "green", [232, 20], [[222, 28, 142, 222]], "A digital inverter, meant for switching between 0 and 5 V. With R2 from its output to its input it hangs in the middle, at 2.5 V, and amplifies. It bends the wave softly long before it clips: that is the buzz of this filter.", tries=[("R2", 2, "a high-pass nearly twice as loud, and the cutoff half an octave higher")])
p.zone("Two integrators", "blue", [560, 95], [[410, 128, 240, 170], [682, 128, 235, 170]], "Each is a CA3080, which turns volts into a current, and an inverter with a capacitor. The current fills the capacitor; how much current there is sets the cutoff.", tries=[("C4 C5", 2, "the whole filter an octave lower")])
p.zone("Resonance", "amber", [60, 358], [[44, 366, 188, 106]], "Some band-pass goes back to the start and damps the filter. Turned up, less of it does, and the filter rings.", tries=[("R23", 2, "rings twice as sharply with the knob all the way down")])
p.zone("Keeps it in check", "violet", [350, 350], [[265, 365, 145, 85]], "When the ringing gets loud these diodes open and damp it, so the filter growls where others would scream.", tries=[("R21 R22", 10, "rings almost half as loud again")])
p.zone("Protection", "pink", [185, 238], [[160, 255, 50, 115]], "Two fast diodes keep a loud input from pushing the chip beyond its supply. Added by Haible.")
p.read("hp", 355, 180); p.read("bp", 600, 262); p.read("lp", 850, 262)

p = Page("Cutoff", INSPECTOR, cutoff=[210, 190], cv_amount=[210, 380])
p.put("U4", 130, 110, "b"); p.wire("vp5", (130, 90), (130, 75)); p.name("vp5", (130, 75))
p.put("R17", 270, 130); p.name("vp5", "R17.0"); p.put("P2", 270, 190); p.wire("ct", "R17.1", "P2.0"); p.put("D3", 270, 260); p.wire("cb", "P2.2", "D3.0"); p.ground("D3.1"); p.put("R18", 340, 260); p.wire("cb", (270, 225), (340, 225), "R18.0"); p.ground("R18.1")
p.put("R19", 400, 190, "t"); p.wire("cw", "P2.1", "R19.0"); p.wire("bus", "R19.1", (480, 190)); p.put("P4", 270, 380); p.wire("cv", (200, 330), (270, 330), "P4.0"); p.name("cv", (200, 330), "left"); p.ground("P4.2"); p.put("R20", 400, 380, "t"); p.wire("cj", "P4.1", "R20.0"); p.wire("bus", "R20.1", (480, 380), (480, 190)); p.wire("bus", (480, 190), (480, 150))
p.put("R11", 560, 150, "t"); p.wire("bus", (480, 150), "R11.0"); p.wire("c2", "R11.1", (620, 150)); p.name("c2", (620, 150), "right"); p.put("R16", 560, 230, "t"); p.wire("bus", (480, 190), (480, 230), "R16.0"); p.wire("c3", "R16.1", (620, 230)); p.name("c3", (620, 230), "right")
p.zone("Knob", "amber", [330, 90], [[245, 105, 175, 190]], "Volts for the control pins of the two CA3080. Those are single junctions: below about 0.5 V hardly any current flows, so the lowest quarter of the knob keeps the filter shut.", tries=[("R18", 0.5, "shut over even more of the knob")])
p.zone("Control voltage", "green", [330, 320], [[245, 345, 175, 75]], "The jack goes to the same point. The amount knob is ours; the board has the jack alone. This is a plain filter without a volt per octave: envelopes yes, playing it in tune no.", tries=[("R20", 2, "the jack does about half as much")])
p.zone("Shared", "blue", [560, 115], [[535, 130, 55, 125]], "Two equal resistors give both amplifiers the same current. If they differed, the band-pass would change its loudness.")
p.read("bus", 490, 320)

p = Page("Output and distortion", INSPECTOR, mode=[60, 190], dist=[675, 225])
for i, (r, n) in enumerate((("SW1a", "lp"), ("SW1b", "bp"), ("SW1c", "hp"), ("SW1d", "np"))):
    y = 90 + 45 * i; p.put(r, 140, y, "t"); p.name(n, r + ".0", "left"); p.wire("sel", r + ".1", (200, y))
p.wire("sel", (200, 90), (200, 225)); p.wire("sel", (200, 90), (700, 90)); p.put("SW2a", 750, 90, "t"); p.wire("sel", (700, 90), "SW2a.0"); p.wire("dc", "SW2a.1", (800, 90), (800, 180))
p.put("C7", 250, 180, "t"); p.wire("sel", (200, 180), "C7.0"); p.put("U1e", 330, 180); p.wire("di", "C7.1", "U1e.0"); p.name("vp5", "U1e.2") ; p.ground("U1e.3"); p.put("R24", 330, 115, "t"); p.wire("di", (285, 180), (285, 115), "R24.0"); p.wire("do", "R24.1", (375, 115), (375, 180)); p.wire("do", "U1e.1", (375, 180))
p.put("R25", 410, 180, "t"); p.wire("do", (375, 180), "R25.0"); p.put("C8", 445, 210); p.wire("df", "R25.1", (445, 180), "C8.0"); p.ground("C8.1"); p.put("R26", 485, 180, "t"); p.wire("df", (445, 180), "R26.0"); p.put("U1f", 580, 180); p.wire("dg", "R26.1", "U1f.0"); p.name("vp5", "U1f.2"); p.ground("U1f.3")
p.put("R27", 580, 260, "t"); p.put("C9", 580, 310, "t"); p.wire("dg", (530, 180), (530, 310), "C9.0"); p.wire("dg", (530, 260), "R27.0"); p.wire("dist_out", "R27.1", (640, 260)); p.wire("dist_out", "C9.1", (640, 310), (640, 180)); p.wire("dist_out", "U1f.1", (640, 180)); p.put("SW2b", 750, 180, "t"); p.wire("dist_out", (640, 180), "SW2b.0"); p.wire("dc", "SW2b.1", (800, 180))
p.put("C10", 840, 130, "t"); p.wire("dc", (800, 130), "C10.0"); p.wire("out", "C10.1", (890, 130)); p.name("out", (890, 130), "right"); p.put("R28", 880, 170); p.wire("out", (880, 130), "R28.0"); p.ground("R28.1")
p.put("R4", 140, 330, "t"); p.name("lp", "R4.0", "left"); p.put("R5", 140, 390, "t"); p.name("hp", "R5.0", "left"); p.wire("ns", "R4.1", (185, 330)); p.wire("ns", "R5.1", (185, 390), (185, 330)); p.put("C3", 225, 330, "t"); p.wire("ns", (185, 330), "C3.0"); p.put("U1d", 320, 330); p.wire("ni", "C3.1", "U1d.0"); p.name("vp5", "U1d.2"); p.ground("U1d.3")
p.put("R6", 320, 400, "t"); p.wire("ni", (265, 330), (265, 400), "R6.0"); p.wire("np", "R6.1", (370, 400), (370, 330)); p.wire("np", "U1d.1", (400, 330)); p.name("np", (400, 330), "right")
p.zone("Notch", "green", [180, 292], [[110, 305, 280, 120]], "Low-pass and high-pass together are everything except the cutoff itself.")
p.zone("Which one", "blue", [140, 58], [[108, 68, 80, 178]], "0 low-pass, 1 band-pass, 2 high-pass, 3 notch. In between two of them mix. Ours: the board has solder pads here.")
p.zone("Distortion", "pink", [470, 85], [[262, 92, 250, 155], [512, 92, 145, 240]], "An inverter with almost nothing to hold it back makes nearly a square wave of any sound. C8 and C9 take off the edge, and the second inverter makes it three times smaller.", tries=[("R24", 0.1, "distorts a little less"), ("C8 C9", 4, "a duller distortion")])
p.read("do", 382, 140); p.read("dist_out", 645, 165)
save("buzzy_filter")
