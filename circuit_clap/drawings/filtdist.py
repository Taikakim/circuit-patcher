#!/usr/bin/env python3
"""Lays out the op-amp distortion with a filter on two pages and writes filtdist.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("filtdist")
p = Page("Amplifier", [560, 455, 390, 120], distortion=[790, 340])
p.put("B1", 100, 60, "b"); p.wire("v9", (170, 60), (200, 60)); p.name("v9", (200, 60), "right")
p.put("R5", 300, 90); p.name("v9", "R5.0"); p.put("R6", 300, 170); p.wire("vb", "R5.1", "R6.0"); p.ground("R6.1"); p.put("C6", 240, 170); p.wire("vb", (300, 130), (240, 130), "C6.0"); p.ground("C6.1")
p.put("R2", 360, 190); p.wire("vb", (300, 130), (360, 130), "R2.0"); p.wire("x1", "R2.1", (360, 240))
p.put("C3", 200, 240, "t"); p.wire("in", (60, 240), "C3.0"); p.name("in", (60, 240), "left"); p.put("R1", 410, 240, "t"); p.wire("x1", "C3.1", "R1.0")
p.put("U1", 610, 250); p.wire("p", "R1.1", "U1.0"); p.put("C2", 455, 290); p.wire("p", (455, 240), "C2.0"); p.ground("C2.1")
p.put("U1_d1", 500, 290); p.wire("p", (500, 240), "U1_d1.0"); p.wire("m", "U1_d1.1", (500, 340)); p.put("U1_d2", 540, 290, "u"); p.wire("p", (540, 240), "U1_d2.1"); p.wire("m", "U1_d2.0", (540, 340))
p.wire("m", "U1.1", (570, 260), (570, 340)); p.put("R9", 640, 340, "t"); p.wire("m", (400, 340), "R9.0"); p.wire("m", "R9.1", (600, 320), (600, 340)); p.wire("o", "R9.2", (720, 340), (720, 250))
p.put("C9", 640, 400, "tf"); p.wire("m", (570, 340), (570, 400), "C9.1"); p.wire("o", "C9.0", (720, 400), (720, 340))
p.put("C10", 820, 250, "t"); p.wire("o", "U1.2", "C10.0"); p.wire("c10", "C10.1", (870, 250)); p.name("c10", (870, 250), "right")
for r, c, x, f in (("R7", "C7", 400, "f1"), ("R8", "C8", 480, "f2")):
    p.put(r, x, 400); p.wire("m", (x, 340), f"{r}.0"); p.put(c, x, 460); p.wire(f, f"{r}.1", f"{c}.0"); p.ground(f"{c}.1")
p.zone("Half the battery", "blue", [215, 45], [[215, 62, 170, 152]], "A battery only has plus and minus. The wave rests on 4.5 V, the middle, so that it has room both ways.")
p.zone("A slow amplifier", "amber", [590, 205], [[575, 220, 160, 205]],
       "Asked for up to two thousand times, this old chip cannot keep up: its output climbs no faster than 0.3 V in a millionth of a second. High tones come out as smaller, rounder ramps.")
p.zone("Highs before lows", "green", [330, 520], [[375, 372, 130, 118]],
       "Two ways to ground set the gain: one opens at 60 Hz, the other at 1.5 kHz. So highs are distorted most and the bass stays clear.",
       tries=[("R7", 12, "less bite"), ("C7 C8", 0.2, "less bass in the distortion")])
for n, x, y in (("o", 740, 285), ("vb", 330, 118)):
    p.read(n, x, y)

p = Page("Clipping and filter", [480, 440, 460, 130], filter=[380, 285], volume=[870, 385])
p.put("R10", 120, 200, "t"); p.wire("c10", (60, 200), "R10.0"); p.name("c10", (60, 200), "left"); p.wire("d", "R10.1", (360, 200))
p.put("D2", 200, 250, "u"); p.wire("d", (200, 200), "D2.1"); p.ground("D2.0"); p.put("D3", 250, 250); p.wire("d", (250, 200), "D3.0"); p.ground("D3.1")
p.put("R17", 380, 200, "t"); p.wire("d", "R17.1", (340, 180), (340, 200)); p.put("R15", 460, 200, "t"); p.wire("t1", "R17.2", "R15.0"); p.put("C12", 600, 200, "t"); p.wire("t", "R15.1", "C12.0")
p.put("C11", 520, 250); p.wire("t", (520, 200), "C11.0"); p.ground("C11.1"); p.put("J1", 740, 200, "b"); p.wire("g", "C12.1", (670, 200)); p.put("R12", 645, 250); p.wire("g", (645, 200), "R12.0"); p.ground("R12.1")
p.wire("v9", (740, 150), (740, 180)); p.name("v9", (740, 150)); p.put("R13", 740, 290); p.wire("s", (740, 220), "R13.0"); p.ground("R13.1"); p.put("C13", 810, 250, "t"); p.wire("s", (740, 250), "C13.0")
p.put("R14", 870, 300); p.wire("vt", "C13.1", (870, 250), "R14.0"); p.ground("R14.2"); p.wire("out", "R14.1", (920, 300)); p.name("out", (920, 300), "right")
p.zone("Clipping", "pink", [175, 150], [[180, 180, 95, 105]], "Two silicon diodes cut everything off at about 0.6 V, up and down alike. Harder than germanium, and louder.")
p.zone("Filter", "blue", [400, 145], [[325, 165, 225, 120]], "One knob, turned up for darker. It only takes highs away, after the distortion has made them.",
       tries=[("C11", 2, "an octave darker")])
p.zone("Output transistor", "green", [650, 115], [[630, 135, 195, 190]], "Adds nothing: it only keeps what is plugged in from pulling the filter down.")
for n, x, y in (("d", 285, 225), ("s", 690, 262)):
    p.read(n, x, y)
save("filtdist")
