#!/usr/bin/env python3
"""Lays out the op-amp distortion with germanium diodes on one page and writes opdist.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("opdist")
p = Page("Distortion", [540, 440, 400, 130], distortion=[480, 480], volume=[890, 385])
p.put("B1", 100, 60, "b"); p.wire("v9", (170, 60), (200, 60)); p.name("v9", (200, 60), "right")
p.put("R2", 300, 90); p.name("v9", "R2.0");
p.put("R3", 300, 170); p.wire("vb", "R2.1", "R3.0"); p.ground("R3.1"); p.put("C1", 240, 170); p.wire("vb", (300, 130), (240, 130), "C1.0"); p.ground("C1.1")
p.put("R4", 360, 190); p.wire("vb", (300, 130), (360, 130), "R4.0"); p.wire("p", "R4.1", (360, 240))
p.put("C2", 100, 240, "t"); p.wire("in", (60, 240), "C2.0"); p.name("in", (60, 240), "left"); p.put("R5", 180, 240, "t"); p.wire("x1", "C2.1", "R5.0")
p.put("IC1", 460, 250); p.wire("p", "R5.1", "IC1.0"); p.wire("m", "IC1.1", (400, 260), (400, 330)); p.put("R8", 460, 330, "tf"); p.wire("m", (400, 330), "R8.1"); p.wire("o", "R8.0", (530, 330), (530, 250))
p.put("C4", 400, 370); p.wire("m", (400, 330), "C4.0"); p.put("R6", 400, 430); p.wire("g1", "C4.1", "R6.0"); p.put("R7", 400, 490); p.wire("g2", "R6.1", "R7.0"); p.wire("0", "R7.1", (430, 490), (430, 510), "R7.2"); p.ground("R7.2")
p.put("C6", 600, 250, "t"); p.wire("o", "IC1.2", "C6.0"); p.put("R9", 680, 250, "t"); p.wire("c6", "C6.1", "R9.0"); p.wire("d", "R9.1", (890, 250), (890, 280))
p.put("D1", 750, 300); p.wire("d", (750, 250), "D1.0"); p.ground("D1.1"); p.put("D2", 795, 300, "u"); p.wire("d", (795, 250), "D2.1"); p.ground("D2.0")
p.put("C7", 840, 300); p.wire("d", (840, 250), "C7.0"); p.ground("C7.1"); p.put("R10", 890, 300); p.ground("R10.2"); p.wire("out", "R10.1", (925, 300)); p.name("out", (925, 300), "right")
p.zone("Half the battery", "blue", [215, 45], [[215, 62, 170, 152]], "A battery only has plus and minus. The wave rests on 4.5 V, the middle, so that it has room both ways.")
p.zone("Amplifier", "amber", [410, 205], [[385, 225, 160, 125]], "Makes the wave up to two hundred times bigger. When that is more than the battery allows, it cuts the tops off by itself.")
p.zone("How much", "green", [290, 440], [[375, 352, 70, 175]],
       "The less resistance here, the more gain. The knob is an even 1M one, so nearly everything happens in its last quarter. Lows get less than highs.",
       tries=[("R6", 2, "half the most gain"), ("C4", 2, "lows are distorted as well")])
p.zone("Germanium diodes", "pink", [735, 215], [[725, 232, 140, 100]],
       "Whatever is above 0.3 V leaks away through them, up and down alike. Germanium starts early and gently: a softer edge than silicon.",
       tries=[("C7", 10, "takes the edge off")])
for n, x, y in (("o", 560, 290), ("vb", 330, 118), ("d", 712, 238)):
    p.read(n, x, y)
save("opdist")
