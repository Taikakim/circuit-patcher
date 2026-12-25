#!/usr/bin/env python3
"""Lays out the diode chain filter on three pages and writes diode_chain.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("diode_chain")
INSPECTOR = [480, 470, 460, 107]

p = Page("Filter", INSPECTOR, mode=[85, 262], balance=[560, 110])
p.put("R6", 40, 85); p.name("ao", "R6.0"); p.wire("sw", "R6.1", (40, 440)); p.name("sw", (40, 300), "left")
for ref, y in (("SW1a_lp", 140), ("SW1b_ap", 190), ("SW1a_bp", 350), ("SW1a_hp", 440)):
    p.put(ref, 90, y, "t"); p.wire("sw", (40, y), f"{ref}.0")
p.wire("lpn", "SW1b_ap.1", (125, 190), (125, 140)); p.put("C5", 300, 140, "tf"); p.wire("lpn", "SW1a_lp.1", "C5.1"); p.put("R7", 215, 170); p.wire("lpn", (215, 140), "R7.0"); p.ground("R7.1")
p.put("R10", 415, 60); p.name("vp15", "R10.0"); p.put("R11", 415, 115); p.wire("vf", "R10.1", "R11.0"); p.put("C7", 480, 115); p.wire("vf", (415, 87), (480, 87), "C7.0"); p.ground("C7.1")
p.put("T2", 415, 190, "tf"); p.wire("top", "R11.1", "T2.1"); p.wire("top", (415, 140), "C5.0")
p.put("R9", 160, 238); p.wire("tl", "T2.2", (290, 190), (290, 218), "R9.0"); p.put("R13", 680, 230); p.wire("tr", "T2.0", (680, 190), "R13.0")
x = (190, 235, 280, 340, 385, 445, 490, 550, 595, 640)
for i, at in enumerate(x):
    p.put(f"D{i + 1}", at, 270, "tf")
p.wire("dl", "R9.1", (160, 300)); p.wire("dl", (160, 270), "D1.1"); p.name("dl", (160, 300), "down"); p.wire("dr", "R13.1", (680, 300)); p.wire("dr", (680, 270), "D10.0"); p.name("dr", (680, 300), "down")
for i, n in enumerate(("n1", "n2", "na", "n4", "mid", "n6", "nb", "n8", "n9")):
    p.wire(n, f"D{i + 1}.0", f"D{i + 2}.1")
for ref, n, at, foot in (("C9", "na", 310, "fb"), ("C10", "mid", 415, "hpn"), ("C11", "nb", 520, "fb")):
    p.put(ref, at, 310); p.wire(n, (at, 270), f"{ref}.0"); p.wire(foot, f"{ref}.1", (at, 350 if foot == "fb" else 440))
p.wire("mid", (415, 270), (415, 235)); p.name("mid", (415, 235))
p.put("C6", 260, 350, "tf"); p.wire("fb", "C6.0", (590, 350)); p.wire("bpn", "SW1a_bp.1", "C6.1"); p.put("R8", 190, 390); p.wire("bpn", (190, 350), "R8.0"); p.ground("R8.1")
p.wire("hpn", "SW1a_hp.1", (415, 440)); p.put("R12", 460, 400); p.wire("hpn", (415, 370), (460, 370), "R12.0"); p.ground("R12.1")
p.put("R15", 630, 350, "tf"); p.wire("fb", (590, 350), "R15.1"); p.put("IC1b", 740, 350, "fu"); p.wire("bo", "R15.0", "IC1b.2")
p.wire("bo", (690, 350), (690, 315), (790, 315), (790, 340), "IC1b.1"); p.put("R22", 860, 360, "tf"); p.wire("bp", "IC1b.0", "R22.1"); p.name("c14", "R22.0", "right"); p.put("R23", 815, 395); p.wire("bp", (815, 360), "R23.0"); p.ground("R23.1")
p.zone("A chain of ten diodes", "blue", [730, 205], [[165, 247, 505, 100]],
       "The more current runs through them, the less they resist: a higher cutoff. The capacitors between them do the filtering.",
       tries=[("C9 C10 C11", 2, "an octave lower")])
p.zone("Resonance", "pink", [600, 420], [[600, 302, 310, 95]],
       "The output comes back and lifts the feet of the two outer capacitors. That pushes the wave along instead of holding it back, so the bass stays when you turn it up.")
p.zone("One filter, four doors", "green", [130, 90], [[55, 120, 80, 340]],
       "Low-pass goes in at both ends of the chain, band-pass at the feet of the outer capacitors, high-pass at the foot of the middle one. All-pass uses two doors at once.")
for n, at, y in (("dl", 170, 318), ("mid", 425, 222), ("fb", 545, 340)):
    p.read(n, at, y)

p = Page("Input and output", INSPECTOR, level=[35, 90], resonance=[665, 150])
p.put("P1", 90, 90); p.name("in", "P1.0"); p.ground("P1.2"); p.put("C3", 160, 90, "t"); p.wire("p1w", "P1.1", "C3.0"); p.put("R3", 220, 90, "t"); p.wire("c3", "C3.1", "R3.0")
p.put("C4", 160, 160, "t"); p.name("in2", "C4.0", "left"); p.put("R4", 220, 160, "t"); p.wire("c4", "C4.1", "R4.0")
p.wire("am", "R3.1", (270, 90), (270, 160), "R4.1"); p.put("IC1a", 340, 130, "u"); p.wire("am", (270, 120), "IC1a.1"); p.ground("IC1a.0")
p.put("R5", 340, 60, "t"); p.wire("am", (270, 90), (270, 60), "R5.0"); p.wire("ao", "R5.1", (400, 60), (400, 130)); p.wire("ao", "IC1a.2", (430, 130)); p.name("ao", (430, 130), "right")
p.put("C12", 110, 300, "t"); p.name("mid", "C12.0", "left"); p.put("IC1c", 270, 310); p.wire("cp", "C12.1", "IC1c.0"); p.put("R14", 165, 340); p.wire("cp", (165, 300), "R14.0"); p.ground("R14.1")
p.put("R16", 215, 420); p.wire("cm", "IC1c.1", (215, 320), "R16.0"); p.ground("R16.1"); p.put("R17", 270, 375, "t"); p.wire("cm", (215, 375), "R17.0"); p.wire("co", "R17.1", (330, 375), (330, 310))
p.put("C13", 380, 310, "t"); p.wire("co", "IC1c.2", "C13.0"); p.name("co", (330, 310)); p.put("R19", 440, 310, "t"); p.wire("c13", "C13.1", "R19.0")
p.put("IC1d", 540, 320, "u"); p.wire("dm", "R19.1", "IC1d.1"); p.ground("IC1d.0"); p.put("R20", 540, 260, "t"); p.wire("dm", (485, 310), (485, 260), "R20.0"); p.wire("do", "R20.1", (600, 260), (600, 320))
p.put("R21", 650, 320, "t"); p.wire("do", "IC1d.2", "R21.0"); p.wire("out", "R21.1", (700, 320)); p.name("out", (700, 320), "right")
p.put("R18", 660, 90, "t"); p.name("co", "R18.0", "left"); p.put("P5", 740, 150); p.wire("p5t", "R18.1", (740, 90), "P5.0"); p.ground("P5.2")
p.put("RP5", 800, 120); p.wire("p5t", (740, 90), (800, 90), "RP5.0"); p.wire("p5w", "P5.1", (800, 150), "RP5.1"); p.put("C14", 850, 150, "t"); p.wire("p5w", (800, 150), "C14.0"); p.name("c14", "C14.1", "right")
p.zone("Input", "green", [130, 40], [[75, 48, 345, 130]], "Mixes two waves. Behind it R6 makes them small, because diodes only behave as resistors for small waves.")
p.zone("Making up for it", "amber", [420, 235], [[130, 240, 485, 205]],
       "Three times louder, then 22 times. Loud peaks are cut off at about 13 V here.", tries=[("R20", 0.5, "half as loud"), ("R17", 0.5, "less goes back as well: it never whistles")])
p.zone("How much goes back", "pink", [640, 50], [[630, 62, 245, 125]],
       "Nearly all the way up it only rings; at the very top it whistles in tune with the cutoff. R18 was 3.9k. With that the whistle shoots up out of hearing and costs several times the CPU.",
       tries=[("R18", 0.144, "the original part: a whistle too high to hear; the sound may drop out")])
for n, at, y in (("ao", 405, 150), ("co", 338, 345), ("p5w", 812, 178)):
    p.read(n, at, y)

p = Page("Cutoff control", INSPECTOR, cv1_amount=[35, 55], cv2_amount=[35, 140], cutoff=[35, 280], cv_trim=[500, 390])
for pot, r, node, wiper, y in (("P4", "R24", "cv1", "p4w", 55), ("P2", "R25", "cv2", "p2w", 140), ("P3", "R27", None, "p3w", 280)):
    p.put(pot, 120, y); p.ground(f"{pot}.2"); p.put(r, 230, y, "t"); p.wire(wiper, f"{pot}.1", f"{r}.0"); p.wire("bus", f"{r}.1", (320, y))
    if node:
        p.name(node, f"{pot}.0")
p.put("R26", 120, 225); p.name("vp15", "R26.0", "right"); p.wire("p3t", "R26.1", "P3.0"); p.put("R31", 230, 350, "t"); p.name("voct", "R31.0", "left"); p.wire("bus", "R31.1", (320, 350)); p.wire("bus", (320, 55), (320, 350))
p.put("Q1", 580, 230); p.put("Q2", 700, 230, "f"); p.wire("bus", (320, 230), "Q1.1"); p.ground("Q2.1"); p.wire("dl", "Q1.0", (590, 180)); p.name("dl", (590, 180)); p.wire("dr", "Q2.0", (690, 180)); p.name("dr", (690, 180))
p.wire("em", "Q1.2", (590, 275), (690, 275), "Q2.2"); p.put("R29", 640, 310); p.wire("em", (640, 275), "R29.0"); p.put("R30", 640, 380); p.wire("em2", "R29.1", "R30.0"); p.name("vn15", "R30.1", "down"); p.put("C8", 710, 380); p.wire("em2", (640, 345), (710, 345), "C8.0"); p.ground("C8.1")
p.put("R28", 430, 275); p.wire("bus", (430, 230), "R28.0"); p.put("T1", 430, 350); p.wire("t1", "R28.1", "T1.0"); p.wire("t1", "T1.1", (465, 350), (465, 310), (430, 310)); p.ground("T1.2")
for ref, node, y in (("VP", "vp15", 460), ("VN", "vn15", 520)):
    p.put(ref, 110, y, "b"); p.wire(node, (180, y), (210, y)); p.name(node, (210, y), "right")
p.zone("Everything that moves the cutoff", "amber", [165, 24], [[75, 32, 270, 340]],
       "Two inputs, the knob and the keyboard meet on one wire.", tries=[("R27", 2, "the knob reaches about half as far")])
p.zone("How strongly", "violet", [370, 205], [[395, 240, 85, 140]],
       "Shrinks volts to millivolts. At this setting one volt is about one and a half octaves. Millivolts matter: a slightly different transistor needs this trimmer moved.")
p.zone("Tug of war", "blue", [560, 150], [[555, 192, 185, 100]],
       "The two transistors share one current. When the left one wins, its end of the chain sinks and the other rises, and current flows through the diodes.")
for n, at, y in (("bus", 335, 218), ("em", 700, 290), ("p3w", 145, 268)):
    p.read(n, at, y)

save("diode_chain")
