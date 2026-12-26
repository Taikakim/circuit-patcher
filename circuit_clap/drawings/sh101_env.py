#!/usr/bin/env python3
"""Lays out the SH-101's envelope on three pages and writes sh101_env.json next to this file; see page.py."""
from page import Page, save, start

start("sh101_env")
INSPECTOR = [480, 470, 460, 107]

p = Page("Key and release", INSPECTOR, release=[790, 270])
p.put("KEY", 100, 220, "b"); p.wire("gate", (30, 220), (15, 220)); p.name("gate", (15, 220)); p.put("R151", 210, 220, "t"); p.wire("gi", (170, 220), "R151.0"); p.put("TR29", 320, 220); p.wire("b29", "R151.1", "TR29.1"); p.put("R150", 260, 260); p.wire("b29", (260, 220), "R150.0"); p.ground("R150.1", "TR29.2")
p.put("R144", 330, 150); p.put("R145", 330, 80); p.name("vpp", "R145.0"); p.wire("b30", "R145.1", "R144.0"); p.wire("gc", "R144.1", "TR29.0"); p.wire("gc", (330, 185), (365, 185)); p.name("gc", (365, 185), "right")
p.put("TR30", 420, 115, "u"); p.wire("b30", (330, 115), "TR30.1"); p.name("vpp", "TR30.2"); p.put("R142", 480, 150, "t"); p.wire("c30", "TR30.0", (430, 150), "R142.0"); p.wire("go", "R142.1", (700, 150))
p.put("R41", 540, 190); p.wire("go", (540, 150), "R41.0"); p.name("r5", "R41.1", "down"); p.put("C57", 600, 190); p.wire("go", (600, 150), "C57.0"); p.ground("C57.1"); p.put("OUT_gate", 770, 150, "b"); p.wire("held", (840, 150), (855, 150)); p.name("held", (855, 150), "right"); p.read("go", 560, 138)
p.put("R149", 110, 360, "t"); p.name("gc", "R149.0", "left"); p.put("TR32", 300, 360); p.wire("b32", "R149.1", "TR32.1"); p.put("TRIG", 100, 430, "b"); p.wire("trig", (30, 430), (15, 430)); p.name("trig", (15, 430)); p.put("R147", 210, 430, "t"); p.wire("ti", (170, 430), "R147.0"); p.wire("b32", "R147.1", (255, 430), (255, 360)); p.ground("TR32.2")
p.put("R152", 370, 320, "t"); p.wire("c32", "TR32.0", (310, 320), "R152.0"); p.name("c32", (310, 320)); p.put("TR33", 440, 320, "u"); p.wire("b33", "R152.1", "TR33.1"); p.put("R153", 405, 270); p.name("vpp", "R153.0"); p.wire("b33", (405, 320), "R153.1"); p.name("vpp", "TR33.2")
p.wire("c33", "TR33.0", (450, 360)); p.put("R157", 560, 360, "t"); p.wire("c33", (450, 360), "R157.0"); p.name("c33", (500, 360)); p.put("R146", 450, 400); p.wire("c33", (450, 360), "R146.0"); p.name("r5", "R146.1", "down")
p.put("TR31", 680, 360); p.wire("b31", "R157.1", "TR31.1"); p.put("R148", 690, 310, "u"); p.wire("k31", "TR31.0", "R148.0"); p.put("VR25", 690, 260); p.wire("rl", "R148.1", "VR25.2"); p.name("ca", "VR25.0"); p.wire("ca", "VR25.1", (725, 260), (725, 240), "VR25.0")
p.put("R163", 690, 420); p.wire("e31", "TR31.2", "R163.0"); p.name("r5", "R163.1", "down"); p.put("C58", 760, 430); p.wire("e31", (690, 400), (760, 400), "C58.0"); p.ground("C58.1")
p.zone("The key", "blue", [60, 120], [[195, 60, 160, 235]], "While a key is held this transistor conducts. It switches the volume on directly (\"held\", for an organ's plain on and off) and stops the release.")
p.zone("Letting go", "pink", [565, 300], [[655, 235, 80, 160]], "When the key goes up, the lower transistor connects the capacitor through the slider to the machine's zero, 5 volts. The larger the resistance, the slower it empties.")

p = Page("Attack and decay", INSPECTOR, attack=[480, 200], decay=[455, 345])
p.put("R156", 150, 110, "t"); p.name("co", "R156.0", "left"); p.put("D32", 210, 70); p.name("c33", "D32.0"); p.put("R155", 270, 110, "t"); p.wire("n1", "R156.1", "R155.0"); p.wire("n1", "D32.1", (210, 110)); p.put("TR34", 370, 110, "u"); p.wire("b34", "R155.1", "TR34.1"); p.put("R154", 320, 70, "u"); p.name("vpp", "R154.1"); p.wire("b34", "R154.0", (320, 110)); p.name("vpp", "TR34.2")
p.put("R141", 380, 160); p.wire("k34", "TR34.0", "R141.0"); p.put("VR22", 380, 210, "u"); p.wire("al", "R141.1", "VR22.2"); p.wire("ca", "VR22.0", (380, 280)); p.wire("ca", "VR22.1", (415, 210), (415, 230), "VR22.0")
p.put("VR23", 380, 300); p.wire("ca", "VR23.1", (415, 300), (415, 280), "VR23.0"); p.put("R164", 380, 350, "u"); p.wire("dl", "VR23.2", "R164.1"); p.put("TR35", 370, 400); p.wire("k35", "R164.0", "TR35.0"); p.put("R159", 200, 360, "t"); p.name("co", "R159.0", "left"); p.wire("b35", "R159.1", (330, 360), (330, 400), "TR35.1")
p.put("R165", 330, 430); p.wire("b35", (330, 400), "R165.0"); p.put("TR36", 370, 460, "u"); p.wire("e35", "TR35.2", "TR36.2"); p.wire("e35", "R165.1", (345, 450), (345, 430), (380, 430)); p.ground("TR36.0"); p.put("TR37", 230, 440); p.name("sw", "TR37.1", "left"); p.name("vpp", "TR37.0"); p.wire("b36", "TR37.2", "TR36.1"); p.put("R166", 290, 510); p.wire("b36", (290, 460), "R166.0"); p.ground("R166.1")
p.put("C59", 530, 295); p.wire("ca", (380, 255), (570, 255)); p.wire("ca", (530, 255), "C59.0"); p.ground("C59.1"); p.name("ca", (450, 255)); p.read("ca", 480, 272, "left"); p.put("IC16b", 600, 265); p.wire("eo", "IC16b.2", (650, 265), (650, 310), (560, 310), (560, 275), "IC16b.1"); p.wire("eo", (650, 265), (690, 265)); p.name("eo", (665, 265)); p.put("OUT_env", 760, 265, "b"); p.wire("out", (830, 265), (850, 265)); p.name("out", (850, 265), "right")
p.zone("One capacitor", "amber", [640, 220], [[505, 265, 45, 65]], "Its voltage is the envelope: 5 volts at rest, 10.2 at the top. Everything else on this page only decides through which resistor it fills or empties.", tries=[("C59", 2, "attack, decay and release all take twice as long")])
p.zone("Up", "green", [130, 200], [[345, 85, 85, 160]], "While a key is held and the top is not yet reached, the upper transistor lets current through the attack slider. It aims at 14 volts but is stopped at 10, so the rise is nearly straight.")
p.zone("Down to the sustain level", "violet", [40, 290], [[345, 285, 85, 200]], "After the top the lower three transistors empty the capacitor through the decay slider, but only as far as the voltage of the sustain slider at \"sw\".")

p = Page("Top reached?", INSPECTOR, sustain=[120, 200])
p.put("R158", 200, 100); p.name("vpp", "R158.0"); p.put("VR24", 200, 200); p.wire("th", "R158.1", "VR24.0"); p.name("sw", "VR24.1", "right"); p.name("r5", "VR24.2", "down"); p.put("IC16a", 400, 160, "u"); p.wire("th", (200, 150), "IC16a.1"); p.read("th", 250, 138)
p.wire("cp", "IC16a.0", (330, 170), (330, 300)); p.wire("co", "IC16a.2", (560, 160)); p.name("co", (560, 160), "right"); p.read("co", 520, 142); p.put("R162", 270, 240, "t"); p.name("eo", "R162.0", "left"); p.wire("cp", "R162.1", (330, 240)); p.put("D33", 270, 300, "tf"); p.wire("cp", "D33.0", (330, 300)); p.name("c32", "D33.1", "left"); p.put("D34", 330, 350, "u"); p.wire("cp", (330, 300), "D34.1")
p.wire("nd", "D34.0", (330, 390)); p.put("R161", 240, 390, "t"); p.name("vpp", "R161.0", "left"); p.wire("nd", "R161.1", (400, 390)); p.put("R160", 420, 390, "tf"); p.wire("co", "R160.0", (500, 390), (500, 160))
for ref, node, y in (("TR3", "vpp", 250), ("IC2a", "r5", 300)): p.put(ref, 740, y, "b"); p.wire(node, (810, y), (825, y)); p.name(node, (825, y), "right")
p.zone("How high", "blue", [60, 60], [[175, 70, 50, 65]], "These two resistors set the top: 10.2 volts, 5 above rest.", tries=[("R158", 2, "every note rises only two thirds as high, and gets there sooner")])
p.zone("Remembers it", "amber", [530, 330], [[185, 325, 270, 90]], "When the top is reached, the amplifier's output jumps up and, through the diode, holds its own input up. So the attack stays over although the envelope falls again.")
p.zone("Forgets it", "pink", [100, 335], [[240, 280, 65, 40]], "Letting go of the key pulls the input down through this diode, and the next note begins with an attack again.")
save("sh101_env")
