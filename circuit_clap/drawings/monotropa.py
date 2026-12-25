#!/usr/bin/env python3
"""Lays out the Monotropa feedback equalizer on two pages and writes monotropa.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("monotropa")
INSPECTOR = [480, 470, 460, 107]

p = Page("Loop", INSPECTOR, feedback=[130, 85], level=[655, 320])
p.put("P6", 50, 90); p.ground("P6.2"); p.put("R3", 100, 140, "t"); p.wire("fw", "P6.1", (80, 90), "R3.0"); p.put("R1", 100, 190, "t"); p.name("in", "R1.0", "left"); p.put("R2", 100, 240, "t"); p.name("in2", "R2.0", "left")
p.wire("am", "R3.1", (145, 140), (145, 240), "R2.1"); p.put("IC1a", 215, 200, "u"); p.wire("am", "R1.1", (145, 190)); p.wire("am", (145, 190), "IC1a.1"); p.ground("IC1a.0"); p.put("R4", 215, 130, "t"); p.wire("am", (165, 190), (165, 130), "R4.0"); p.wire("ao", "R4.1", (270, 130), (270, 200))
p.put("R5", 310, 200, "t"); p.wire("ao", "IC1a.2", "R5.0"); p.put("IC1b", 400, 210); p.wire("p", "R5.1", "IC1b.0"); p.name("p", (350, 200)); p.wire("m", "IC1b.1", (350, 220), (350, 290)); p.name("m", (350, 290), "down")
p.put("R6", 400, 265, "t"); p.wire("m", (350, 265), "R6.0"); p.wire("bo", "R6.1", (450, 265), (450, 210)); p.put("R7", 490, 210, "t"); p.wire("bo", "IC1b.2", "R7.0")
p.put("IC1c", 580, 220, "u"); p.wire("cm", "R7.1", "IC1c.1"); p.ground("IC1c.0"); p.wire("cm", (530, 210), (530, 110)); p.wire("co", (635, 110), (635, 220)); p.wire("co", "IC1c.2", (680, 220))
for ref, y in (("R8", 150), ("C5", 110)):
    p.put(ref, 580, y, "t"); p.wire("cm", (530, y), f"{ref}.0"); p.wire("co", f"{ref}.1", (635, y))
p.put("P5", 680, 250); p.wire("co", (680, 220), "P5.0"); p.ground("P5.2"); p.put("IC1d", 765, 260); p.wire("p5w", "P5.1", "IC1d.0"); p.wire("do", "IC1d.2", (825, 260)); p.wire("do", "IC1d.1", (720, 270), (720, 300), (825, 300))
p.put("R9", 825, 200, "u"); p.wire("do", "R9.0", (825, 325)); p.put("C6", 825, 130, "u"); p.wire("c6", "R9.1", "C6.0"); p.wire("ft", "C6.1", (825, 45), (50, 45), "P6.0")
p.put("R10", 825, 345); p.wire("do", (825, 325), "R10.0"); p.put("C7", 825, 400); p.wire("c7", "R10.1", "C7.0"); p.wire("out", "C7.1", (825, 435)); p.wire("out", (790, 435), (890, 435)); p.name("out", (790, 435), "left"); p.put("RL", 890, 400, "u"); p.wire("out", "RL.0", (890, 435)); p.ground("RL.1")
p.zone("Round again", "pink", [420, 30], [[30, 60, 75, 92], [800, 105, 50, 120]],
       "The output goes back to the input. The bigger a band is, the sooner it feeds itself and howls at its own pitch.",
       tries=[("R3", 2, "about half as much goes back")])
p.zone("Mixer", "green", [205, 100], [[80, 112, 200, 148]], "Two waves and the feedback meet here.")
p.zone("Equalizer", "blue", [390, 165], [[290, 178, 170, 105]], "Works together with the four bands on the next page: they are connected between its two inputs.")
p.zone("Amplifier", "amber", [540, 72], [[515, 84, 135, 166]],
       "Lifts the loop to just about as loud as it went in. When it has to give more than 11 V it cuts the tops off: that is the distortion.",
       tries=[("R8", 0.5, "too weak to howl")])
for n, x, y in (("ao", 215, 245), ("bo", 440, 185), ("do", 850, 300)):
    p.read(n, x, y)

p = Page("Bands", INSPECTOR, low=[88, 120], lowmid=[298, 120], highmid=[508, 120], high=[718, 120])
for k, x in enumerate((130, 340, 550, 760), 1):
    p.put(f"P{k}", x, 120); p.wire("m", (x, 70), f"P{k}.0"); p.wire("p", f"P{k}.2", (x, 170)); p.put(f"C{k}", x + 60, 120, "t"); p.wire(f"w{k}", f"P{k}.1", f"C{k}.0"); g, q, h = f"g{k}", f"q{k}", f"h{k}"
    p.wire(g, f"C{k}.1", (x + 80, 240)); p.put(f"C{k}g", x + 80, 265); p.wire(g, (x + 80, 240), f"C{k}g.0"); p.put(f"IC2{'abcd'[k - 1]}", x + 135, 310); p.wire(q, f"C{k}g.1", (x + 80, 325)); p.wire(q, (x + 80, 300), f"IC2{'abcd'[k - 1]}.0")
    p.put(f"R{k}g", x + 80, 345); p.wire(q, (x + 80, 325), f"R{k}g.0"); p.ground(f"R{k}g.1"); p.put(f"R{k}s", x + 125, 220, "t"); p.wire(g, (x + 80, 220), f"R{k}s.0"); p.wire(h, f"R{k}s.1", (x + 172, 220), (x + 172, 350), (x + 105, 350), f"IC2{'abcd'[k - 1]}.1"); p.wire(h, f"IC2{'abcd'[k - 1]}.2", (x + 172, 310))
p.wire("m", (60, 70), (760, 70)); p.name("m", (60, 70), "left"); p.wire("p", (60, 170), (760, 170)); p.name("p", (60, 170), "left")
p.zone("Which way the band pulls", "amber", [150, 50], [[115, 90, 85, 62], [325, 90, 85, 62], [535, 90, 85, 62], [745, 90, 85, 62]],
       "Turned up, the band is made louder; turned down, quieter; in the middle it does nothing.")
p.zone("Coils without wire", "blue", [130, 410], [[185, 200, 122, 180], [395, 200, 122, 180], [605, 200, 122, 180], [815, 200, 122, 180]],
       "An equalizer needs coils, and coils for low notes are as big as an apple. An op-amp with a small capacitor behaves like one. The bands lie near 60, 180, 930 and 2800 Hz.",
       tries=[("C1 C1g", 2, "the lowest band an octave lower")])
for n, x, y in (("w1", 150, 108), ("w3", 570, 108)):
    p.read(n, x, y)

save("monotropa")
