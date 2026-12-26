#!/usr/bin/env python3
"""Lays out the SH-101's slow oscillator and noise on five pages and writes sh101_lfo.json next to this file; see page.py."""
from page import Page, save, start

start("sh101_lfo")
INSPECTOR = [480, 470, 460, 107]

p = Page("Slow oscillator", INSPECTOR, rate=[90, 290], speed=[200, 220])
p.put("VR10", 90, 150); p.put("R168", 90, 200); p.wire("rb", "VR10.2", "R168.0"); p.name("r5", "R168.1", "down"); p.put("R_LOW", 190, 150, "t"); p.put("S_LOW", 190, 100, "t"); p.wire("rw", "VR10.1", "R_LOW.0"); p.wire("rw", (140, 150), (140, 100), "S_LOW.0"); p.wire("ra", "S_LOW.1", (240, 100), (240, 150)); p.put("R15", 310, 150, "t"); p.wire("ra", "R_LOW.1", "R15.0")
p.put("R_HIGH", 290, 100, "t"); p.wire("ra", (240, 100), "R_HIGH.0"); p.put("S_HIGH", 360, 100, "t"); p.wire("hx", "R_HIGH.1", "S_HIGH.0"); p.wire("m", "S_HIGH.1", (400, 100), (400, 150)); p.put("IC3a", 480, 160, "u"); p.wire("m", "R15.1", "IC3a.1"); p.name("r5", "IC3a.0", "down"); p.put("C9", 480, 90, "t"); p.wire("m", (430, 150), (430, 90), "C9.0"); p.name("m", (430, 90)); p.wire("tri", "C9.1", (540, 90), (540, 160)); p.name("tri", (540, 90)); p.read("tri", 550, 130)
p.put("R30", 590, 160, "t"); p.wire("tri", "IC3a.2", "R30.0"); p.put("IC3b", 680, 170); p.wire("p3", "R30.1", "IC3b.0"); p.wire("sq", "IC3b.2", (760, 170), (760, 45), (90, 45), "VR10.0"); p.name("sq", (760, 45), "right")
p.put("R29", 600, 230, "t"); p.wire("n3", "R29.1", (640, 230), (640, 180), "IC3b.1"); p.wire("hy", (350, 230), "R29.0"); p.name("hy", (350, 230), "left"); p.read("hy", 440, 218); p.put("TR5", 540, 290, "f"); p.wire("hy", "TR5.0", (530, 230)); p.ground("TR5.2"); p.put("R28", 660, 290, "tf"); p.wire("sq", "R28.0", (760, 290), (760, 170)); p.wire("b5", "R28.1", "TR5.1"); p.put("R25", 600, 330); p.wire("b5", (600, 290), "R25.0"); p.ground("R25.1")
p.put("R_TR6", 380, 190); p.name("v15", "R_TR6.0"); p.wire("hy", "R_TR6.1", (380, 230)); p.put("R_TR5", 450, 270); p.wire("hy", (450, 230), "R_TR5.0"); p.name("sqo", "R_TR5.1", "down"); p.put("R27", 380, 270); p.wire("hy", (380, 230), "R27.0"); p.put("R37", 380, 330); p.wire("w4", "R27.1", "R37.0"); p.put("R38", 380, 390); p.wire("w5", "R37.1", "R38.0"); p.ground("R38.1")
p.zone("Up and down", "amber", [560, 60], [[455, 65, 50, 45]], "This capacitor fills and empties at a steady pace, and that is the triangle. The rate slider sets the current, the switch \"speed\" the range.", tries=[("C9", 2, "half as fast")])
p.zone("Turns round", "green", [40, 390], [[425, 215, 200, 140]], "When the triangle reaches 10 volts, the right amplifier jumps up and the transistor pulls the turning point down to zero. At zero it jumps back. The square comes from here too.")
p.zone("Range", "violet", [215, 60], [[160, 78, 225, 85]], "Low adds a resistor, up to half a minute per turn. High goes round the large one and reaches a thousand turns a second: then it is a second oscillator.")

p = Page("Restart", INSPECTOR)
p.put("RESET", 100, 220, "b"); p.wire("reset", (30, 220), (15, 220)); p.name("reset", (15, 220)); p.put("R36", 220, 220, "t"); p.wire("rs", (170, 220), "R36.0"); p.put("TR7", 320, 220); p.wire("b7", "R36.1", "TR7.1"); p.ground("TR7.2"); p.put("R_TR7", 330, 130); p.name("v15", "R_TR7.0"); p.wire("c7", "R_TR7.1", "TR7.0")
p.put("R26", 440, 175, "t"); p.wire("c7", (330, 175), "R26.0"); p.put("TR6", 520, 175); p.wire("b6", "R26.1", "TR6.1"); p.ground("TR6.2"); p.wire("hy", "TR6.0", (530, 130)); p.name("hy", (530, 130)); p.put("D10", 440, 290, "t"); p.wire("c7", (380, 175), (380, 290), "D10.0"); p.put("R17", 520, 290, "t"); p.wire("d10", "D10.1", "R17.0"); p.put("TR4", 640, 290); p.wire("b4", "R17.1", "TR4.1"); p.wire("m", "TR4.2", (650, 330)); p.name("m", (650, 330), "down")
p.put("D9", 650, 220); p.wire("c4", "D9.1", "TR4.0"); p.put("R16", 650, 150); p.wire("d9", "R16.1", "D9.0"); p.name("sq", "R16.0")
for ref, node, y in (("IC1b", "v15", 80), ("TR3", "vpp", 130), ("IC2a", "r5", 180), ("BAT", "v9", 230)): p.put(ref, 800, y, "b"); p.wire(node, (870, y), (885, y)); p.name(node, (885, y), "right")
p.zone("Back to the start", "pink", [80, 330], [[495, 110, 180, 200]], "A short pulse at \"reset\" pushes the triangle to the bottom, so that every note gets the same movement. Held longer, it is pushed even lower and stays there.")

p = Page("Noise", INSPECTOR)
p.put("TR23", 110, 200); p.ground("TR23.1"); p.put("R84", 210, 140); p.name("vpp", "R84.0"); p.put("C34", 260, 200, "t"); p.wire("nz", "TR23.0", "C34.0"); p.wire("nz", "R84.1", (210, 200)); p.put("TR22", 370, 200); p.wire("b22", "C34.1", "TR22.1"); p.ground("TR22.2"); p.put("R85", 370, 130, "tf"); p.wire("b22", (310, 200), (310, 130), "R85.1"); p.wire("c22", "R85.0", (420, 130)); p.put("R83", 420, 80); p.name("vpp", "R83.0"); p.wire("c22", "R83.1", (420, 165)); p.wire("c22", "TR22.0", (380, 165), (420, 165)); p.put("C33", 480, 165, "t"); p.wire("c22", (420, 165), "C33.0")
p.put("C31", 540, 215); p.put("R87", 590, 215); p.put("IC12a", 690, 175); p.wire("pn", "C33.1", "IC12a.0"); p.wire("pn", (540, 165), "C31.0"); p.wire("pn", (590, 165), "R87.0"); p.ground("C31.1", "R87.1")
p.wire("mn", "IC12a.1", (640, 185), (640, 315)); p.put("R88", 640, 335); p.ground("R88.1"); p.put("R86", 690, 230, "t"); p.wire("mn", (640, 230), "R86.0"); p.wire("no", "R86.1", (745, 230), (745, 175)); p.put("C32", 690, 285, "t"); p.wire("mn", (640, 285), "C32.0"); p.wire("no", "C32.1", (745, 285), (745, 230)); p.wire("no", "IC12a.2", (780, 175)); p.name("no", (745, 175)); p.put("OUT_noise", 850, 175, "b"); p.wire("noise", (850, 195), (850, 215)); p.name("noise", (850, 215), "down"); p.read("no", 755, 215)
p.zone("Hisses", "pink", [60, 110], [[45, 165, 130, 75]], "A transistor connected the wrong way round. At 8 volts it breaks down, does so unevenly, and that is the sound. Roland picked out the ones that hissed well.")
p.zone("Softer highs", "green", [500, 320], [[520, 185, 45, 60], [660, 270, 60, 30]], "These two take away the highs. The noise sounds more like surf than like steam.", tries=[("C31", 0.2, "the noise gets sharper")])
p.zone("Louder", "blue", [760, 330], [[620, 310, 45, 55]], "Together with the 220k above it, this resistor makes the noise 23 times larger. The amplifier has no voltage below zero, so only the upper half of the hiss comes out.", tries=[("R88", 2, "about half as loud")])

p = Page("Random and noise steps", INSPECTOR)
p.put("R32", 130, 180, "t"); p.name("sq", "R32.0", "left"); p.put("TR8", 240, 180); p.wire("b8", "R32.1", "TR8.1"); p.put("R34", 180, 220); p.wire("b8", (180, 180), "R34.0"); p.ground("R34.1", "TR8.2"); p.put("R33", 250, 90); p.name("v9", "R33.0"); p.wire("c8", "R33.1", "TR8.0"); p.put("IC6", 420, 135); p.wire("c8", (250, 135), "IC6.2"); p.ground("IC6.1"); p.put("R175", 580, 135, "t"); p.wire("rn", "IC6.0", "R175.0"); p.name("rx", "R175.1", "right"); p.put("OUT_random", 650, 220, "b"); p.wire("rn", (530, 135), (530, 220), (580, 220)); p.wire("random", (720, 220), (740, 220)); p.name("random", (740, 220), "right"); p.read("rn", 540, 175)
p.put("C61", 130, 350, "t"); p.name("no", "C61.0", "left"); p.wire("nw", "C61.1", (310, 350)); p.put("R173", 190, 390); p.wire("nw", (190, 350), "R173.0"); p.name("r5", "R173.1", "down"); p.put("R174", 250, 390); p.wire("nw", (250, 350), "R174.0"); p.ground("R174.1"); p.put("R172", 330, 350, "t"); p.put("C60", 400, 390); p.wire("nx", "R172.1", (430, 350)); p.wire("nx", (400, 350), "C60.0"); p.ground("C60.1"); p.name("nx", (430, 350), "right")
p.zone("A new voltage each time", "violet", [330, 60], [[345, 95, 150, 80]], "Once per turn of the slow oscillator the machine's processor throws the dice and holds the result until the next turn.")

p = Page("Waveform", INSPECTOR, wave=[480, 110])
p.put("R170", 160, 100, "t"); p.name("tri", "R170.0", "left"); p.put("S2_1", 330, 100, "t"); p.wire("tx", "R170.1", "S2_1.0")
for k, node, y in ((2, "sqo", 170), (3, "rx", 240), (4, "nx", 310)): p.put(f"S2_{k}", 330, y, "t"); p.name(node, f"S2_{k}.0", "left")
for k, y in ((1, 100), (2, 170), (3, 240), (4, 310)): p.wire("mo", f"S2_{k}.1", (400, y))
p.wire("mo", (400, 100), (400, 310)); p.wire("mo", (400, 200), (590, 200)); p.put("R188", 460, 240); p.wire("mo", (460, 200), "R188.0"); p.name("r5", "R188.1", "down"); p.put("VR11", 530, 240); p.wire("mo", (530, 200), "VR11.0"); p.name("r5", "VR11.1", "down"); p.put("OUT_mod", 660, 200, "b"); p.wire("mod", (730, 200), (750, 200)); p.name("mod", (750, 200), "right"); p.read("mo", 410, 185)
p.put("S2a", 180, 400, "t"); p.name("sqo", "S2a.0", "left"); p.put("R169", 250, 440); p.wire("sqx", "S2a.1", (250, 400), "R169.0"); p.name("r5", "R169.1", "down")
for ref, a, b, y in (("OUT_tri", "tri", "triangle", 330), ("OUT_square", "sqo", "square", 390)): p.put(ref, 720, y, "b"); p.wire(a, (635, y), (650, y)); p.name(a, (635, y), "left"); p.wire(b, (790, y), (805, y)); p.name(b, (805, y), "right")
p.zone("Four shapes", "amber", [130, 45], [[295, 75, 70, 255]], "Triangle, square, random steps or noise: one of them goes to the jack \"mod\", and from there to pitch and filter. The other jacks give each shape all the time.")
save("sh101_lfo")
