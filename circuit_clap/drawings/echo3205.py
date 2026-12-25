#!/usr/bin/env python3
"""Lays out the single-chip echo on two pages and writes echo3205.json next to this file; see page.py."""
from page import Page, save, start

start("echo3205")
INSPECTOR = [480, 470, 460, 107]

p = Page("Into the chip", INSPECTOR, bias=[40, 460])
p.wire("in", (40, 200), (60, 200)); p.name("in", (40, 200)); p.put("C1", 80, 200, "t"); p.put("R1", 140, 200, "t"); p.wire("x", "C1.1", "R1.0")
p.wire("a", "R1.1", (230, 200)); p.put("R3", 250, 200, "t"); p.put("C2", 190, 240); p.wire("a", (190, 200), (190, 220)); p.wire("a", (190, 200), (190, 100)); p.ground("C2.1")
p.put("R20", 110, 100, "t"); p.name("h", "R20.0", "left"); p.wire("a", "R20.1", (270, 100)); p.put("R2", 290, 100, "t")
p.put("IC1A", 330, 210, "u"); p.wire("m1", "R3.1", "IC1A.1"); p.name("vb", "IC1A.0", "down"); p.put("C3", 330, 150, "t"); p.wire("m1", (285, 200), (285, 150), "C3.0")
p.wire("o1", "C3.1", (380, 150)); p.wire("o1", "R2.1", (380, 100), (380, 210)); p.wire("o1", "IC1A.2", (410, 210)); p.put("R4", 430, 210, "t")
p.wire("b", "R4.1", (490, 210)); p.put("C4", 470, 250); p.wire("b", (470, 210), "C4.0"); p.ground("C4.1"); p.put("R5", 510, 210, "t")
p.wire("c", "R5.1", (590, 210)); p.put("C5", 550, 250); p.wire("c", (550, 210), (550, 230)); p.wire("c", (550, 210), (550, 110), (630, 110)); p.ground("C5.1"); p.put("R7", 610, 210, "t"); p.put("R6", 650, 110, "t")
p.put("IC1B", 690, 220, "u"); p.wire("m2", "R7.1", "IC1B.1"); p.name("vb", "IC1B.0", "down"); p.put("C6", 690, 160, "t"); p.wire("m2", (645, 210), (645, 160), "C6.0")
p.wire("o2", "C6.1", (740, 160)); p.wire("o2", "R6.1", (740, 110), (740, 220)); p.wire("o2", "IC1B.2", (790, 220)); p.name("o2", (790, 220), "right")
p.put("R8", 110, 400); p.name("vcc", "R8.0"); p.put("VR1", 110, 460); p.wire("vb", "R8.1", "VR1.0"); p.wire("vb", (110, 430), (220, 430)); p.name("vb", (220, 430), "right"); p.wire("vb", "VR1.1", (150, 460), (150, 430)); p.ground("VR1.2")
p.put("C7", 190, 460); p.wire("vb", (190, 430), "C7.0"); p.ground("C7.1"); p.put("VCC", 360, 440, "b"); p.wire("vcc", (360, 420), (360, 400)); p.name("vcc", (360, 400))
p.zone("Adds the repeats", "green", [90, 40], [[85, 82, 50, 36], [115, 182, 50, 36]], "The new sound and the last echo meet here. The amplifier turns both upside down.", tries=[("R20", 0.8, "with the echo knob near 0.85, the repeats no longer die away")])
p.zone("Nothing above half the clock", "blue", [430, 40], [[172, 82, 215, 185], [405, 92, 345, 185]], "The chip looks at the sound only once per clock beat. Whatever is faster than half the clock would come back as a wrong, lower tone. So five resistors and capacitors take the treble away first: "
       "at 4 kHz about a tenth is left. That is why such echoes are dark.", tries=[("C4 C5", 0.4, "brighter, and at long times a metallic edge")])
p.zone("Resting voltage", "amber", [240, 375], [[85, 370, 125, 125]], "The chip runs on 5 V and only has room for about 1 V up and down. The trimmer puts the sound in the middle of that room; off to a side it is cut on one half first.",
       tries=[("R8", 1.7, "a tone of 0.3 V distorts more than five times as much")])
p.read("o1", 345, 262); p.read("o2", 750, 205)

p = Page("4096 buckets", INSPECTOR, time=[30, 385], jitter=[270, 375], echo=[735, 405], mix=[910, 420])
p.put("IC3", 170, 160); p.name("o2", "IC3.0", "left"); p.ground("IC3.3")
p.put("IC4_f", 90, 300, "b"); p.wire("khz", "IC3.4", (140, 262), (90, 262), (90, 280)); p.wire("mod", (90, 320), (90, 345)); p.name("mod", (90, 345), "down"); p.put("IC4_j", 270, 300, "b"); p.wire("unst", "IC3.5", (200, 262), (270, 262), (270, 280))
p.put("R9", 270, 90, "u"); p.wire("q1", "IC3.1", (270, 140)); p.wire("q1", (270, 120), (300, 120)); p.wire("q1", (270, 140), "R9.0"); p.name("0", "R9.1", "up"); p.put("R10", 270, 210); p.wire("q2", "IC3.2", (300, 180)); p.wire("q2", (270, 180), "R10.0"); p.ground("R10.1")
p.put("R11", 320, 120, "t"); p.put("R12", 320, 180, "t"); p.wire("mx", "R11.1", (360, 120), (360, 180), "R12.1"); p.wire("mx", (360, 160), (380, 160)); p.put("C8", 400, 160, "t")
p.put("R13", 460, 160, "t"); p.wire("y", "C8.1", "R13.0")
for c, r, node, x in (("C9", "R14", "d", 500), ("C10", "R15", "e", 580), ("C11", "R17", "f", 660)):
    p.put(c, x, 200); p.wire(node, (x, 160), c + ".0"); p.ground(c + ".1")
    p.put(r, x + (50 if r == "R17" else 40), 160, "t"); p.wire(node, (x - 20, 160), r + ".0")
p.put("IC2A", 790, 170, "u"); p.wire("m3", "R17.1", "IC2A.1"); p.name("vb", "IC2A.0", "down"); p.put("C12", 790, 110, "t"); p.wire("m3", (745, 160), (745, 110), "C12.0")
p.put("R16", 740, 60, "t"); p.wire("f", (660, 160), (660, 60), "R16.0"); p.wire("o3", "R16.1", (840, 60), (840, 170)); p.wire("o3", "C12.1", (840, 110)); p.wire("o3", "IC2A.2", (860, 170)); p.put("C13", 880, 170, "t")
p.wire("wet", "C13.1", (925, 170), (925, 390), (860, 390), (860, 400)); p.name("wet", (925, 170)); p.put("VR2", 860, 320, "f"); p.wire("wet", (925, 290), (860, 290), "VR2.0"); p.ground("VR2.2")
p.put("C14", 800, 320, "tf"); p.wire("w", "VR2.1", "C14.0"); p.put("R18", 745, 320, "tf"); p.wire("g", "C14.1", "R18.0"); p.put("IC2B", 660, 330, "uf"); p.wire("m4", "R18.1", "IC2B.1"); p.name("vb", "IC2B.0", "down")
p.put("R19", 660, 270, "tf"); p.wire("m4", (705, 320), (705, 270), "R19.0"); p.wire("o4", "R19.1", (610, 270), (610, 330)); p.wire("o4", "IC2B.2", (590, 330)); p.put("C15", 570, 330, "tf"); p.wire("h", "C15.1", (530, 330)); p.name("h", (530, 330), "left")
p.put("VR3", 860, 420, "f"); p.wire("out", "VR3.1", (800, 420)); p.name("out", (800, 420), "left"); p.name("in", "VR3.2", "down")
p.zone("Buckets on a rope", "blue", [40, 40], [[95, 115, 150, 88]], "4096 tiny capacitors in a chain. Every clock beat each hands its charge on to the next, like firemen with buckets. Two hold one step of the sound, so 2048 beats later it comes out: "
       "a slow clock is a long echo. A little charge stays behind at each hand-over, and it hisses: 60 dB below the loudest sound.")
p.zone("Clock", "amber", [40, 425], [[15, 275, 335, 50]], "Not a part list but what the clock chip does. Turn the time knob while an echo plays: the buckets run faster than they were filled, and the pitch bends. "
       "The unsteady clock makes the pitch swim; how much a real one does is our guess. Beyond 205 ms the chip runs slower than its data sheet allows.")
p.zone("From stairs to a wave", "violet", [440, 40], [[440, 142, 310, 78], [655, 42, 190, 85]], "The chip gives out a staircase. This filter rounds it off again, and takes the clock's whistle away.", tries=[("C9 C10 C11", 0.4, "about a fifth more hiss")])
p.zone("Repeats", "green", [500, 225], [[590, 252, 285, 95]], "Sends some of the echo back to the start. At the very end of the knob every repeat is a little louder than the last, until the chip is full.", tries=[("R19", 0.7, "even at full, the repeats die away")])
p.read("mx", 375, 215); p.read("wet", 865, 235)
save("echo3205")
