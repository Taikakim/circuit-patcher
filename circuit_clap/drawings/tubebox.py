#!/usr/bin/env python3
"""Lays out the tube box on four pages and writes tubebox.json next to this file; see page.py."""
from page import Page, save, start

start("tubebox")
INSPECTOR = [480, 470, 460, 107]

p = Page("Pentode", INSPECTOR, pentode=[45, 230])
p.name("in", (60, 200), "left")
p.put("VR1", 110, 220); p.wire("in", (60, 200), "VR1.0"); p.ground("VR1.2"); p.put("R1", 180, 220, "t"); p.wire("a1", "VR1.1", "R1.0"); p.put("R2", 230, 250); p.wire("m", "R1.1", (280, 220)); p.wire("m", (230, 220), "R2.0"); p.ground("R2.1"); p.wire("m", (260, 220), (260, 190)); p.name("m", (260, 190))
p.put("C1", 300, 220, "t"); p.wire("g1", "C1.1", (390, 220)); p.put("R3", 350, 250); p.wire("g1", (350, 220), "R3.0"); p.ground("R3.1"); p.put("V1", 420, 210)
p.put("R4", 420, 110); p.name("ht", "R4.0"); p.wire("p1", "R4.1", "V1.0"); p.wire("p1", (420, 150), (480, 150)); p.name("p1", (480, 150), "right")
p.wire("s1", "V1.2", (580, 210)); p.put("C2", 520, 250); p.wire("s1", (520, 210), "C2.0"); p.ground("C2.1"); p.put("R5", 580, 170); p.name("ht", "R5.0"); p.wire("s1", "R5.1", (580, 210))
p.put("R6", 420, 290); p.wire("k1", "V1.3", "R6.0"); p.ground("R6.1"); p.put("C3", 480, 290); p.wire("k1", (420, 255), (480, 255), "C3.0"); p.ground("C3.1")
p.put("HT", 760, 110, "b"); p.wire("ht", (830, 110), (850, 110)); p.name("ht", (850, 110), "right")
p.zone("One volt decides", "blue", [330, 345], [[385, 140, 80, 105]], "The cathode is hot and sends out electrons, the plate at the top collects them. The grid between them stands about 1.6 V below the cathode, and a few tenths of a volt more or less there move the plate by many volts.")
p.zone("The second grid", "green", [600, 260], [[500, 145, 110, 130]], "At 105 V it pulls the electrons up, whatever the plate does. So the plate can swing much further than in a triode, and when it runs out of room it stops more suddenly: odd harmonics come early.")
p.zone("High voltage", "amber", [690, 60], [[685, 85, 150, 50]], "Tubes need it. In a real box 280 V can kill, also some time after it is switched off.")
p.read("k1", 500, 268); p.read("p1", 440, 135); p.read("s1", 600, 212)

p = Page("Triode", INSPECTOR, triode=[195, 250])
p.name("p1", (50, 220), "left"); p.wire("p1", (50, 220), (80, 220)); p.put("C4", 100, 220, "t"); p.wire("b1", "C4.1", (150, 220)); p.put("R7", 170, 220, "t"); p.put("VR2", 260, 240); p.wire("b2", "R7.1", "VR2.0"); p.ground("VR2.2")
p.put("V2A", 370, 240); p.wire("g2", "VR2.1", "V2A.1"); p.put("R8", 370, 140); p.name("ht", "R8.0"); p.wire("p2", "R8.1", "V2A.0"); p.put("R9", 370, 320); p.wire("k2", "V2A.2", "R9.0"); p.ground("R9.1"); p.put("C5", 430, 320); p.wire("k2", (370, 285), (430, 285), "C5.0"); p.ground("C5.1")
p.wire("p2", (370, 190), (530, 190)); p.put("V2B", 560, 190); p.wire("ht", "V2B.0", (560, 140)); p.name("ht", (560, 140)); p.put("R10", 560, 300); p.wire("k3", "V2B.2", "R10.0"); p.ground("R10.1"); p.wire("k3", (560, 250), (630, 250)); p.put("C6", 650, 250, "t"); p.wire("t1", "C6.1", (700, 250)); p.name("t1", (700, 250), "right")
p.zone("Softer", "blue", [230, 390], [[335, 165, 70, 110]], "One grid only. The plate's own voltage works against the signal a little, so it rounds off gently, and one side of the wave before the other: that makes even harmonics, first of all the octave. Driven hard, the grid itself starts to draw current and the wave shifts.")
p.zone("Muscle", "green", [600, 120], [[525, 155, 75, 70]], "The same kind of tube once more, but it does not amplify. Its cathode follows the grid and can feed the transformer, which would be too heavy a load for the tube before it.")
p.read("k2", 450, 290); p.read("p2", 440, 180); p.read("k3", 580, 275)

p = Page("Side path", INSPECTOR, band=[60, 230], saturation=[800, 130])
p.name("in", (40, 130), "left"); p.wire("in", (40, 130), (60, 130)); p.put("R11", 80, 130, "t"); p.wire("c1", "R11.1", (210, 130)); p.put("BL", 140, 180); p.wire("c1", (140, 130), "BL.0"); p.put("C7", 140, 250); p.wire("c2", "BL.1", "C7.0"); p.ground("C7.1")
p.put("C8", 230, 130, "t"); p.put("BH", 230, 80, "t"); p.wire("c1", (180, 130), (180, 80), "BH.0"); p.wire("c3", "BH.1", (270, 80), (270, 130)); p.wire("c3", "C8.1", (320, 130)); p.put("R12", 290, 170); p.wire("c3", (290, 130), "R12.0"); p.ground("R12.1")
p.put("V3A", 350, 130); p.put("R13", 350, 50); p.name("ht", "R13.0"); p.wire("p4", "R13.1", "V3A.0"); p.put("R14", 350, 200); p.wire("k4", "V3A.2", "R14.0"); p.ground("R14.1"); p.wire("p4", (350, 85), (410, 85)); p.put("C9", 430, 85, "t"); p.wire("d1", "C9.1", (470, 85)); p.put("R15", 490, 85, "t")
p.wire("g5", "R15.1", (570, 85), (570, 130), (600, 130)); p.put("R16", 570, 170); p.wire("g5", (570, 130), "R16.0"); p.ground("R16.1"); p.put("V3B", 630, 130); p.put("R17", 630, 50); p.name("ht", "R17.0"); p.wire("p5", "R17.1", "V3B.0"); p.put("R18", 630, 200); p.wire("k5", "V3B.2", "R18.0"); p.ground("R18.1")
p.wire("p5", (630, 85), (690, 85)); p.put("C10", 710, 85, "t"); p.wire("d2", "C10.1", (750, 85)); p.put("R19", 770, 85, "t"); p.put("VR3", 850, 115); p.wire("d3", "R19.1", (850, 85), "VR3.0"); p.ground("VR3.2"); p.put("R20", 900, 170); p.wire("d4", "VR3.1", (900, 115), "R20.0"); p.name("m", "R20.1", "down")
p.zone("What it hears", "amber", [60, 300], [[105, 60, 180, 215]], "Lows only: the lower capacitor swallows the highs. Highs only: the upper switch opens and only the small capacitor is left, which lets no bass through. In the middle everything passes.")
p.zone("Two in a row", "pink", [430, 230], [[315, 65, 90, 100], [595, 65, 90, 100]], "Both triodes are always driven hard, whatever the main path does. The second one turns the wave the right way up again, so that it adds to the direct sound instead of cancelling it.")
p.read("p4", 410, 105); p.read("p5", 690, 105)

p = Page("Transformer and output", INSPECTOR, air=[840, 40], output=[840, 210])
p.name("t1", (50, 150), "left"); p.wire("t1", (50, 150), (90, 150)); p.put("T_rp", 110, 150, "t"); p.wire("tc", "T_rp.1", (570, 150)); p.put("T_loss", 170, 200); p.wire("tc", (170, 150), "T_loss.0"); p.ground("T_loss.1")
p.put("T_flux", 280, 230, "b"); p.wire("tc", (280, 150), (280, 210)); p.wire("tf", (350, 230), (420, 230)); p.put("T_store", 385, 280); p.wire("tf", (385, 230), "T_store.0"); p.ground("T_store.1"); p.put("T_core", 490, 230, "b"); p.wire("tc", (490, 150), (490, 210))
p.put("T_sec", 640, 150, "b"); p.put("T_back", 640, 230, "b"); p.wire("tc", (545, 150), (545, 190), (630, 190), (630, 210)); p.wire("ts", (710, 150), (770, 150)); p.wire("ts", (710, 230), (735, 230), (735, 150))
p.put("R21", 790, 150, "t"); p.wire("o1", "R21.1", (900, 150)); p.wire("ts", (755, 150), (755, 80), (770, 80)); p.put("C11", 790, 80, "t"); p.put("VR4", 870, 100); p.wire("o2", "C11.1", (870, 80), "VR4.0"); p.wire("o1", "VR4.2", (870, 150)); p.wire("o1", "VR4.1", (900, 100), (900, 170)); p.put("VR5", 900, 190); p.ground("VR5.2"); p.wire("out", "VR5.1", (930, 190)); p.name("out", (930, 190), "down")
p.zone("The core", "violet", [300, 330], [[205, 205, 215, 110], [418, 205, 145, 50]], "Voltage builds up magnetism in the iron, and the lower the note, the longer it builds. Iron can only hold so much. Loud, deep notes fill it, then the winding suddenly draws a lot of current and the wave caves in. High notes never get there.")
p.zone("Four to one", "blue", [600, 290], [[565, 125, 150, 130]], "Four times as many turns before as after: a quarter of the voltage, but it can feed a lower load. What the output takes is taken from the tube, too.")
p.zone("Air", "green", [700, 25], [[765, 55, 150, 65]], "The volume loses a little in the resistor. The highest notes can go round it through the capacitor.")
p.read("tf", 260, 265); p.read("ts", 720, 270)
save("tubebox")
