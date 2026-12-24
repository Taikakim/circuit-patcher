#!/usr/bin/env python3
"""Lays out the triangle to sine converter on two pages and writes trisine.json next to this file; see page.py."""
from page import Page, save, start

start("trisine")
INSPECTOR = [480, 440, 460, 130]

p = Page("Corners", INSPECTOR, shape=[170, 300], symmetry=[430, 420], offset=[290, 45])
p.put("C1", 70, 240, "t"); p.name("in", "C1.0", "left"); p.put("RV1", 170, 240, "t"); p.wire("t0", "C1.1", "RV1.0"); p.wire("t0", "RV1.1", (120, 220), (120, 240)); p.wire("b1", "RV1.2", (270, 240)); p.put("R1", 230, 280); p.wire("b1", (230, 240), "R1.0"); p.ground("R1.1")
p.put("Q1", 290, 240); p.put("Q2", 430, 240, "f"); p.put("R2", 490, 280); p.wire("b2", "Q2.1", (490, 240), "R2.0"); p.ground("R2.1")
p.put("RV3", 360, 60, "t"); p.name("vp", "RV3.1"); p.put("R5", 300, 110); p.put("R6", 420, 110); p.wire("rl", "RV3.0", (300, 60), "R5.0"); p.wire("rr", "RV3.2", (420, 60), "R6.0")
p.wire("c1", "R5.1", "Q1.0"); p.wire("c2", "R6.1", "Q2.0"); p.put("IC1a", 660, 180, "u"); p.wire("c1", (300, 170), "IC1a.1"); p.wire("c2", (420, 190), "IC1a.0")
p.put("R3", 360, 300, "t"); p.wire("e1", "Q1.2", (300, 350)); p.wire("e1", (300, 300), "R3.0"); p.wire("e2", "Q2.2", (420, 350)); p.wire("e2", (420, 300), "R3.1")
p.put("RV2", 360, 350, "tu"); p.wire("e1", (300, 350), "RV2.0"); p.wire("e2", (420, 350), "RV2.2"); p.put("R4", 360, 410); p.wire("es", "RV2.1", "R4.0"); p.name("vn", "R4.1", "down")
p.put("R7", 660, 110, "t"); p.wire("c1", (590, 170), (590, 110), "R7.0"); p.wire("ao", "R7.1", (740, 110), (740, 180)); p.put("R8", 590, 240); p.wire("c2", (590, 190), "R8.0"); p.ground("R8.1")
p.put("R9", 820, 180, "t"); p.wire("ao", "IC1a.2", "R9.0"); p.wire("out", "R9.1", (880, 180)); p.name("out", (880, 180), "right"); p.wire("ao", (740, 180), (740, 230)); p.name("ao", (740, 230), "down")
p.zone("Rounding the corners", "blue", [510, 330], [[265, 205, 200, 165]],
       "The two transistors share one current. As the triangle climbs, one of them takes more and more of it, and there is less and less left to take: the straight line bends, like the top of a sine.",
       tries=[("R3", 3, "it bends too little: a triangle with soft corners")])
p.zone("How loud it goes in", "amber", [60, 170], [[125, 205, 130, 105]],
       "Too loud and the tops get flat, too quiet and the corners stay. Just right, less than a hundredth of the sound is not sine.")
p.zone("Difference", "green", [620, 60], [[570, 85, 145, 185]], "Takes one side away from the other. What both have in common disappears, the sine stays.", tries=[("R7 R8", 2, "twice as loud")])
p.read("b1", 215, 215); p.read("ao", 750, 215)

p = Page("Second output", INSPECTOR, lift=[60, 290])
p.name("ao", (90, 180), "left"); p.put("R10", 160, 180, "t"); p.wire("ao", (90, 180), "R10.0"); p.put("IC1d", 300, 190, "u"); p.wire("d1", "R10.1", "IC1d.1"); p.put("R11", 300, 120, "t"); p.wire("d1", (230, 180), (230, 120), "R11.0"); p.wire("do", "R11.1", (370, 120), (370, 190))
p.put("RV4", 130, 290); p.name("vp", "RV4.0"); p.name("vn", "RV4.2", "down"); p.wire("sh", "RV4.1", (220, 290), (220, 200), "IC1d.0")
p.put("R12", 440, 190, "t"); p.wire("do", "IC1d.2", "R12.0"); p.put("IC1c", 580, 200, "u"); p.wire("g1", "R12.1", "IC1c.1"); p.ground("IC1c.0"); p.put("R13", 580, 130, "t"); p.wire("g1", (510, 190), (510, 130), "R13.0"); p.wire("go", "R13.1", (650, 130), (650, 200))
p.put("R14", 720, 200, "t"); p.wire("go", "IC1c.2", "R14.0"); p.wire("lifted", "R14.1", (780, 200)); p.name("lifted", (780, 200), "right")
p.zone("Lifted", "violet", [250, 60], [[110, 90, 270, 235]], "The same sine, turned over and moved up by the trimmer until it never goes below zero. Some modules want it that way.")
p.zone("And back", "green", [540, 80], [[415, 100, 250, 120]], "Turns it the right way up again.")
p.read("go", 660, 230)
save("trisine")
