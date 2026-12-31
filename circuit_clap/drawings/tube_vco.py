#!/usr/bin/env python3
"""Lays out the gas tube oscillator on three pages and writes tube_vco.json next to this file; see page.py."""
from page import Page, save, start

start("tube_vco")
INSPECTOR = [480, 470, 460, 107]

p = Page("Keyboard and grid", INSPECTOR, tune=[400, 125], fm_amount=[45, 345], grid=[110, 460])
p.name("voct", (40, 60), "left"); p.wire("voct", (40, 60), (90, 60)); p.put("RK1", 110, 60, "t"); p.wire("kx", "RK1.1", (330, 60)); p.put("RK2", 170, 100); p.wire("kx", (170, 60), "RK2.0"); p.ground("RK2.1")
p.put("BIAS", 110, 180, "b"); p.put("RK3", 240, 130, "u"); p.wire("kx", (240, 60), "RK3.1"); p.wire("b10", (180, 180), (240, 180), "RK3.0")
p.put("KEYS", 400, 60, "b"); p.wire("key", (470, 60), (520, 60)); p.name("key", (520, 60), "right")
p.name("fm", (40, 290), "left"); p.put("VR1", 110, 310); p.wire("fm", (40, 290), "VR1.0"); p.ground("VR1.2"); p.put("RG1", 180, 310, "t"); p.wire("fw", "VR1.1", "RG1.0"); p.wire("ci", "RG1.1", (350, 310))
p.put("GRID", 110, 400, "b"); p.put("RG2", 220, 400, "t"); p.wire("gb", (180, 400), "RG2.0"); p.wire("ci", "RG2.1", (270, 400), (270, 310)); p.put("R1", 320, 350); p.wire("ci", (320, 310), "R1.0"); p.ground("R1.1")
p.put("V1A", 380, 310); p.wire("reg", "V1A.0", (380, 260)); p.name("reg", (380, 260)); p.put("R2", 380, 400); p.wire("k1", "V1A.2", "R2.0"); p.name("lt", "R2.1", "down"); p.put("R3", 460, 360, "t"); p.wire("k1", (380, 360), "R3.0")
p.wire("g", "R3.1", (760, 360)); p.name("g", (760, 360), "right"); p.put("V2_g", 600, 420, "b"); p.wire("g", (600, 360), (600, 400))
p.name("sync", (560, 250), "left"); p.wire("sync", (560, 250), (600, 250)); p.put("C1", 620, 250, "t"); p.put("R4", 680, 250, "t"); p.wire("sy", "C1.1", "R4.0"); p.wire("g", "R4.1", (720, 250), (720, 360))
p.zone("The keyboard", "blue", [560, 40], [[85, 35, 460, 170]], "The first of these instruments was played on a wire: where the finger pressed it down decided how much resistance was left. Here the keyboard does that. One octave up means half the resistance, so the capacitor fills twice as fast. The wave keeps its shape and its size.")
p.zone("The grid", "green", [780, 200], [[345, 255, 70, 175], [525, 340, 150, 105]], "The other way to play it. A tube that only follows its grid hands the voltage on to the grids of the gas tube. The more positive they are, the earlier the gas lights. They also begin to draw current, so each further volt does less: the note climbs fast at first and then slower.")
p.read("kx", 200, 45, "right"); p.read("k1", 400, 385); p.read("g", 500, 345)

p = Page("The gas tube", INSPECTOR, deep_on=[130, 310])
p.put("V2", 420, 230); p.name("g", (300, 230), "left"); p.wire("g", (300, 230), "V2.0"); p.put("V3", 130, 120, "b"); p.wire("reg", (200, 120), (240, 120), (240, 200), "V2.2"); p.name("reg", (240, 120)); p.name("key", (300, 170), "left"); p.wire("key", (300, 170), "V2.4")
p.put("BIG", 130, 260, "b"); p.wire("deep", (200, 260), "V2.5"); p.put("C2", 310, 340); p.wire("c2", "V2.6", (310, 290), "C2.0"); p.ground("C2.1", "V2.3"); p.put("C3", 560, 310); p.wire("c3", "V2.7", (560, 260), "C3.0"); p.ground("C3.1")
p.put("C4", 640, 230, "t"); p.wire("pl", "V2.1", "C4.0"); p.wire("m", "C4.1", (720, 230)); p.name("m", (720, 230), "right")
p.put("HT", 130, 420, "b"); p.wire("ht", (200, 420), (230, 420)); p.name("ht", (230, 420), "right"); p.put("LT", 130, 490, "b"); p.wire("lt", (200, 490), (230, 490)); p.name("lt", (230, 490), "right")
p.zone("Neon light with a trigger", "pink", [600, 60], [[345, 145, 150, 150]], "There is a little gas in this tube. For a while nothing happens: the capacitor fills through the plate resistor. At 34 V, or later or earlier as the grid says, the gas lights up, the tube is almost a short circuit, and within a few millionths of a second the capacitor is empty. Then the gas goes dark and it starts again. That is the whole oscillator.")
p.zone("What decides the pitch", "blue", [600, 330], [[285, 315, 50, 55], [535, 285, 50, 55]], "A bigger capacitor takes longer to fill. The smaller one is always in; the switch adds the other, and together they are as big as the one in the drawing.", tries=[("C3", 0.5, "Half as big: an octave higher")])
p.zone("Steady supply", "amber", [30, 25], [[55, 95, 150, 50]], "Another tube with gas in it, always lit. It keeps 108 V, whatever is drawn. That matters, because the pitch follows this voltage.")
p.read("pl", 560, 215)

p = Page("Clipping stage", INSPECTOR, drive=[140, 275])
p.name("m", (50, 220), "left"); p.wire("m", (50, 220), (90, 220)); p.put("R5", 110, 220, "t"); p.put("VR2", 200, 240); p.wire("top", "R5.1", "VR2.0"); p.ground("VR2.2"); p.put("V1B", 330, 240); p.wire("g2", "VR2.1", "V1B.1")
p.put("R6", 330, 130); p.name("ht", "R6.0"); p.wire("p2", "R6.1", "V1B.0"); p.put("R7", 330, 310); p.wire("k2", "V1B.2", "R7.0"); p.ground("R7.1"); p.put("C5", 440, 180, "t"); p.wire("p2", (330, 180), "C5.0")
p.put("R8", 540, 180, "t"); p.wire("o1", "C5.1", "R8.0"); p.wire("out", "R8.1", (720, 180)); p.name("out", (720, 180), "right"); p.put("R9", 630, 230); p.wire("out", (630, 180), "R9.0"); p.ground("R9.1")
p.zone("From saw to pulse", "blue", [440, 270], [[285, 195, 80, 140]], "The last tube turns the wave over and makes it 28 times bigger. A small sawtooth stays one. A big one does not fit: at the top the tube is shut, at the bottom it is wide open, and what is left is a pulse with slanted sides.")
p.zone("Ten times less", "green", [690, 60], [[515, 155, 135, 105]], "The tube gives more than 100 V from end to end. Other modules expect a tenth of that.")
p.read("p2", 350, 165); p.read("k2", 350, 285)
save("tube_vco")
