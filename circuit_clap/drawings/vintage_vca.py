#!/usr/bin/env python3
"""Lays out the vintage VCA on one page and writes vintage_vca.json next to this file; see page.py."""
from page import Page, save, start

start("vintage_vca")
p = Page("Vintage VCA", [700, 60, 240, 170], gain=[85, 120], cv_amount=[85, 250])
p.put("R12", 150, 70); p.name("vp", "R12.0"); p.put("VR1", 150, 120); p.wire("top", "R12.1", "VR1.0"); p.ground("VR1.2")
p.put("R7", 260, 120, "t"); p.wire("w1", "VR1.1", "R7.0"); p.wire("sum", "R7.1", (340, 120))
p.put("R9", 260, 190, "t"); p.wire("env", (150, 190), "R9.0"); p.name("env", (150, 190), "left"); p.wire("sum", "R9.1", (340, 190))
p.put("VR2", 150, 250); p.name("cv", "VR2.0"); p.ground("VR2.2"); p.put("R6", 260, 250, "t"); p.wire("w2", "VR2.1", "R6.0")
p.put("A2", 430, 260, "u"); p.wire("sum", "R6.1", "A2.1"); p.ground("A2.0"); p.wire("sum", (340, 250), (340, 100)); p.name("sum", (300, 250), "down")
p.put("C1", 430, 150, "t"); p.put("D1", 430, 200, "tf"); p.wire("sum", (370, 250), (370, 150), "C1.0"); p.wire("sum", (370, 200), "D1.1")
p.wire("drv", "A2.2", (550, 260)); p.wire("drv", (490, 260), (490, 150), "C1.1"); p.wire("drv", (490, 200), "D1.0")
p.put("TR1", 570, 260, "u"); p.put("R10", 430, 100, "t"); p.wire("sum", (340, 100), "R10.0"); p.wire("em", "R10.1", (640, 100)); p.wire("em", (580, 100), "TR1.2")
p.put("R11", 640, 130); p.wire("em", (640, 100), "R11.0"); p.ground("R11.1")
p.put("R8", 580, 320); p.wire("ctl", "TR1.0", "R8.0"); p.put("IC2", 570, 400, "u"); p.wire("iabc", "R8.1", "IC2.3")
p.name("vn", "IC2.5", "up"); p.name("vp", "IC2.4", "down")
p.put("C2", 200, 390, "t"); p.wire("in", (130, 390), "C2.0"); p.name("in", (130, 390), "left"); p.put("R1", 300, 390, "t"); p.wire("c2", "C2.1", "R1.0"); p.wire("m", "R1.1", "IC2.1")
p.put("R2", 400, 440); p.wire("m", (400, 390), "R2.0"); p.ground("R2.1"); p.put("R3", 490, 450); p.wire("p", "IC2.0", (490, 410), "R3.0"); p.ground("R3.1")
p.put("A1", 730, 410, "u"); p.wire("iv", "IC2.2", "A1.1"); p.ground("A1.0"); p.put("R4", 730, 340, "t"); p.wire("iv", (660, 400), (660, 340), "R4.0"); p.wire("o", "R4.1", (800, 340), (800, 410))
p.put("R5", 850, 410, "t"); p.wire("o", "A1.2", "R5.0"); p.wire("out", "R5.1", (910, 410)); p.name("out", (910, 410)); p.put("RL", 910, 460); p.wire("out", (910, 410), "RL.0"); p.ground("RL.1")
p.zone("Adds the controls", "blue", [205, 40], [[45, 50, 250, 235]], "Gain knob, envelope and a second control are added at the point 'sum'. 5 V at any of them opens the VCA fully; two at once make it twice as loud.")
p.zone("Current source", "amber", [450, 70], [[355, 82, 320, 210]],
       "The chip wants a current, not a voltage. The op-amp moves TR1 until the voltage over R11 answers the controls: 5 V gives half a milliamp. The way is a straight line, so a falling envelope sounds shorter than in a VCA that works in decibels.",
       tries=[("R10", 0.5, "half as loud")])
p.zone("Small enough for the chip", "green", [250, 350], [[170, 368, 340, 110]],
       "The chip takes a few hundredths of a volt before it rounds a wave off. A wave of 5 V arrives here as 31 mV: just enough to be rounded a little, which is the sound of this VCA.",
       tries=[("R1", 0.3, "louder and much rounder: three times as much into the chip")])
p.zone("Volts again", "violet", [725, 300], [[640, 318, 240, 125]], "The chip gives a current of up to half a milliamp; R4 turns it into volts. With one control at 5 V, a 5 V wave leaves at about 4.8 V.")
p.read("ctl", 610, 290); p.read("o", 800, 440)
save("vintage_vca")
