#!/usr/bin/env python3
"""Lays out the balanced tube amplifier on three pages and writes tube_vca.json next to this file; see page.py."""
from page import Page, save, start

start("tube_vca")
INSPECTOR = [480, 470, 460, 107]

p = Page("One becomes two", INSPECTOR, level=[55, 270], gain=[430, 400], cv_amount=[500, 400])
p.name("in", (50, 190), "left"); p.put("VR1", 120, 210); p.wire("in", (50, 190), "VR1.0"); p.ground("VR1.2"); p.put("C1", 180, 210, "t"); p.wire("iw", "VR1.1", "C1.0"); p.put("R1", 250, 210, "t"); p.wire("ia", "C1.1", "R1.0")
p.put("V1", 400, 210); p.wire("g1", "R1.1", "V1.1"); p.put("R2", 320, 150); p.wire("g1", (320, 210), "R2.1"); p.name("ht", "R2.0"); p.put("R3", 320, 260); p.wire("g1", (320, 210), "R3.0"); p.ground("R3.1")
p.put("R4", 400, 110); p.name("ht", "R4.0"); p.wire("pa", "R4.1", "V1.0"); p.wire("pa", (400, 160), (560, 160)); p.name("pa", (560, 160), "right")
p.put("R5", 400, 310); p.wire("ka", "V1.2", "R5.0"); p.ground("R5.1"); p.put("R15", 480, 260, "t"); p.wire("ka", (400, 260), "R15.0"); p.wire("kb", "R15.1", (560, 260)); p.name("kb", (560, 260), "right")
p.put("CV", 250, 440, "b"); p.name("env", (90, 432), "left"); p.wire("env", (90, 432), (180, 432)); p.name("cv", (90, 448), "left"); p.wire("cv", (90, 448), (180, 448)); p.wire("c", (320, 440), (345, 440)); p.name("c", (345, 440), "right")
p.put("HT", 780, 330, "b"); p.wire("ht", (850, 330), (880, 330)); p.name("ht", (880, 330), "right"); p.put("LT", 780, 400, "b"); p.wire("lt", (850, 400), (880, 400)); p.name("lt", (880, 400), "right")
p.zone("A seesaw", "blue", [600, 60], [[355, 80, 95, 265]], "The same current flows through the resistor above the tube and the one below it. When it grows, the lower end goes up and the upper end goes down by just as much: the sound, once upright and once upside down.")
p.zone("Making both alike", "green", [600, 200], [[450, 235, 60, 50]], "The lower half is strong, the upper one is weak. The next tubes take a little current from both, and only one of them would give way. This resistor makes the strong half just as weak.",
       tries=[("R15", 0.01, "Gone: more second harmonic while the amplifier is half open")])
p.read("pa", 470, 145); p.read("ka", 465, 305); p.read("c", 330, 425)

p = Page("Two tubes", INSPECTOR, balance=[560, 50])
p.put("V2", 260, 250); p.put("V3", 640, 250, "f"); p.put("VR2", 450, 80, "t"); p.wire("ht", "VR2.1", (450, 40)); p.name("ht", (450, 40), "up")
for s, x, f in (("a", 260, 1), ("b", 640, -1)):
    v = "V2" if s == "a" else "V3"
    p.put("R9" + s, x, 150); p.wire("b" + s, "VR2." + ("0" if s == "a" else "2"), (x, 80), f"R9{s}.0"); p.wire(f"p{s}2", f"R9{s}.1", f"{v}.0")
    p.put("C3" + s, x - 60 * f, 200, "tf" if f > 0 else "t"); p.wire(f"p{s}2", (x, 200), f"C3{s}.0"); p.wire("q" + s, f"C3{s}.1", (x - 110 * f, 200)); p.name("q" + s, (x - 110 * f, 200), "left" if f > 0 else "right")
    p.put("R7" + s, x + 120 * f, 250, "tf" if f > 0 else "t"); p.wire("s" + s, f"{v}.2", f"R7{s}.1"); p.wire("c", f"R7{s}.0", (450, 250)); p.put("R8" + s, x + 60 * f, 205, "u"); p.wire("s" + s, (x + 60 * f, 250), f"R8{s}.0"); p.name("lt", f"R8{s}.1")
    p.put("C2" + s, x - 150 * f, 260, "t" if f > 0 else "tf"); src = "pa" if s == "a" else "kb"; p.wire(src, (x - 200 * f, 260), f"C2{s}.0"); p.name(src, (x - 200 * f, 260), "left" if f > 0 else "right")
    p.put("R6" + s, x - 80 * f, 310); p.wire("g" + s, f"C2{s}.1", f"{v}.1"); p.wire("g" + s, (x - 80 * f, 260), f"R6{s}.0"); p.ground(f"R6{s}.1")
    p.wire("k", f"{v}.3", (x, 350), (450, 350))
p.wire("c", (450, 250), (450, 290)); p.name("c", (450, 290), "down"); p.put("R13", 450, 390); p.wire("k", (450, 350), "R13.0"); p.ground("R13.1")
p.zone("How much they amplify", "pink", [30, 400], [[225, 215, 115, 75], [560, 215, 115, 75]], "Each tube has a second grid, which pulls the electrons on. At 0 V it pulls none: silence. The more volts the envelope puts there, the more the tube amplifies.")
p.zone("Balance", "amber", [30, 60], [[235, 60, 430, 120]], "When the envelope opens the tubes, both plates drop by some 50 V. Heard alone, that is a loud thump. But both drop alike, while the sound goes up in one and down in the other. The next page keeps only the difference.",
       tries=[("R9a", 0.8, "One plate resistor a fifth smaller: every envelope thumps")])
p.read("pa2", 150, 175); p.read("sb", 490, 300); p.read("k", 470, 340)

p = Page("What is left", INSPECTOR)
for s, y, v in (("a", 110, "V4A"), ("b", 300, "V4B")):
    p.name("q" + s, (40, y), "left"); p.put("R10" + s, 90, y, "t"); p.wire("q" + s, (40, y), f"R10{s}.0"); p.put("R11" + s, 140, y + 40); p.wire("f" + s, f"R10{s}.1", (230 - 30, y)); p.wire("f" + s, (140, y), f"R11{s}.0"); p.ground(f"R11{s}.1")
    p.put(v, 230, y); p.name("ht", f"{v}.0"); p.put("R12" + s, 230, y + 80); p.wire("t" + s, f"{v}.2", f"R12{s}.0"); p.name("lt", f"R12{s}.1", "down")
p.put("T_rp", 330, 140, "t"); p.wire("ta", (230, 140), "T_rp.0"); p.wire("tc", "T_rp.1", (640, 140)); p.wire("tb", (230, 330), (640, 330))
p.put("T_loss", 365, 235); p.wire("tc", (365, 140), "T_loss.0"); p.wire("tb", (365, 330), "T_loss.1")
p.put("T_core", 490, 235, "b"); p.wire("tc", (490, 140), (490, 215)); p.wire("tb", (490, 330), (490, 255)); p.put("T_back", 640, 235, "b"); p.wire("tc", (640, 140), (640, 215)); p.wire("tb", (640, 330), (640, 255))
p.name("tc", (590, 140), "up"); p.name("tb", (590, 330), "down"); p.put("T_sec", 780, 140, "b"); p.wire("tc", (640, 140), (710, 140)); p.wire("tb", (640, 330), (690, 330), (690, 150), (710, 150)); p.wire("out", (850, 140), (900, 140)); p.name("out", (900, 140), "right"); p.wire("out", (870, 140), (870, 235), (710, 235)); p.put("R14", 870, 290); p.wire("out", (870, 235), "R14.0"); p.ground("R14.1")
p.put("T_flux", 220, 500, "b"); p.name("tc", (110, 492), "left"); p.wire("tc", (110, 492), (150, 492)); p.name("tb", (110, 508), "left"); p.wire("tb", (110, 508), (150, 508)); p.wire("tf", (290, 500), (390, 500)); p.put("T_store", 340, 540); p.wire("tf", (340, 500), "T_store.0"); p.ground("T_store.1"); p.name("tf", (390, 500), "right")
p.name("tf", (580, 200), "up"); p.wire("tf", (580, 200), (580, 235), (560, 235))
p.zone("Only the difference", "violet", [560, 40], [[300, 110, 420, 245]], "A transformer: current through one winding makes magnetism, and that makes a voltage in the other. When both ends of the winding move together, no current flows through it, and nothing comes out. So the thump stays here, and the sound goes on. The even harmonics of the tubes cancel in the same way.")
p.zone("Followers", "blue", [40, 40], [[185, 70, 80, 145], [185, 260, 80, 145]], "They do not amplify. They only give the transformer the current that the weak plates before them could not.")
p.read("ta", 270, 105); p.read("tb", 250, 348); p.read("tc", 420, 125)
save("tube_vca")
