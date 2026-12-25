#!/usr/bin/env python3
"""Lays out the Prism oscillator on four pages and writes prism.json next to this file; see page.py. The circuit is Aidan Taylor's (Electric Noodle Box, CERN-OHL-W), the layout ours."""
from page import Page, save, start

start("prism")
INSPECTOR = [480, 440, 460, 130]

p = Page("Pitch", INSPECTOR, freq=[90, 110], low_end=[90, 190], fine=[90, 280], fm_amount=[90, 365], scale=[790, 320])
p.put("R21", 170, 50); p.name("ref", "R21.0"); p.put("FREQ", 170, 110); p.wire("ft", "R21.1", "FREQ.0"); p.put("R22", 170, 180); p.wire("fb", "FREQ.2", "R22.0")
p.wire("refn", "R22.1", (210, 180), (210, 200), "R22.2"); p.name("refn", "R22.2", "down")
p.put("FINE", 170, 280); p.name("ref", "FINE.0"); p.name("refn", "FINE.2", "down"); p.put("FM", 170, 365); p.name("fm", "FM.0"); p.ground("FM.2")
p.put("R11", 250, 110, "t"); p.wire("fw", "FREQ.1", "R11.0"); p.put("R26", 250, 280, "t"); p.wire("fi", "FINE.1", "R26.0"); p.put("R13", 250, 365, "t"); p.wire("xw", "FM.1", "R13.0"); p.put("R12", 250, 420, "t"); p.name("voct", "R12.0", "left")
p.wire("es", "R11.1", (300, 110), (300, 420), "R12.1"); p.wire("es", "R26.1", (300, 280)); p.wire("es", "R13.1", (300, 365))
p.put("IC3C", 400, 250, "u"); p.wire("es", (300, 240), "IC3C.1"); p.ground("IC3C.0"); p.put("R14", 400, 180, "t"); p.wire("es", (330, 240), (330, 180), "R14.0"); p.wire("eo", "R14.1", (450, 180), (450, 250))
p.put("R15", 500, 250, "t"); p.wire("eo", "IC3C.2", "R15.0"); p.put("IC3B", 610, 260, "u"); p.wire("xs", "R15.1", "IC3B.1"); p.ground("IC3B.0")
p.put("R16", 610, 190, "t"); p.wire("xs", (550, 250), (550, 190), "R16.0"); p.wire("xo", "R16.1", (660, 190), (660, 260)); p.put("R17", 710, 300); p.wire("xo", "IC3B.2", (710, 260), "R17.0")
p.put("R20", 710, 360); p.wire("r20", "R17.2", "R20.0"); p.ground("R20.1"); p.wire("bs", "R17.1", (760, 300)); p.name("bs", (760, 300), "right")
p.put("PREF1", 610, 60, "b"); p.wire("ref", (610, 80), (610, 95)); p.name("ref", (610, 95), "down"); p.put("PREF2", 800, 60, "b"); p.wire("refn", (800, 80), (800, 95)); p.name("refn", (800, 95), "down")
p.zone("What sets the pitch", "blue", [230, 60], [[125, 30, 190, 408]], "Knobs, keyboard and FM are added up here as currents. A smaller resistor counts for more: the big knob moves 17 octaves, the fine one less than one.",
       tries=[("R12", 2, "the keyboard plays half as wide: two octaves up the keys are one octave up in sound")])
p.zone("Exactly one octave per volt", "violet", [540, 150], [[535, 165, 145, 125], [680, 270, 60, 115]], "Every volt is made 50 times smaller, and the trimmer takes a bit more off: 18 mV double the current of a transistor.",
       tries=[("R16", 0.5, "the whole pitch range shrinks to half")])
p.zone("Steady voltages", "green", [660, 20], [[530, 32, 350, 90]], "The knobs hang on plus and minus 10 V from two reference chips, so the pitch does not follow a wobbling supply.")
p.read("eo", 458, 225); p.read("bs", 748, 285)

p = Page("Volts into current", INSPECTOR)
p.put("Q2", 300, 260, "u"); p.name("bs", "Q2.1", "left"); p.put("Q1", 520, 260, "uf"); p.ground("Q1.1"); p.wire("ee", "Q2.2", (310, 200), (510, 200), "Q1.2"); p.wire("ctl", "Q1.0", (510, 300), (560, 300)); p.name("ctl", (560, 300), "right")
p.put("D1", 410, 160); p.wire("ee", "D1.1", (410, 200)); p.put("R19", 410, 95); p.wire("hd", "R19.1", "D1.0")
p.put("IC3A", 410, 370, "u"); p.wire("cr", "Q2.0", (310, 360), "IC3A.1"); p.ground("IC3A.0"); p.put("C3", 410, 315, "t"); p.wire("cr", (340, 360), (340, 315), "C3.0"); p.wire("ho", "C3.1", (470, 315), (470, 370))
p.wire("ho", "IC3A.2", (680, 370), (680, 60), (410, 60), "R19.0"); p.put("R18", 310, 420); p.wire("cr", (310, 360), "R18.0"); p.name("refn", "R18.1", "down")
p.zone("Volts into current", "amber", [420, 225], [[270, 232, 285, 56]], "Two alike transistors. The left one is held at 10 uA; the right one gives twice as much for every 18 mV more at the left one's base. In the real thing they touch each other, so that both get equally warm.")
p.zone("The current it starts from", "green", [150, 330], [[285, 295, 200, 145]], "R18 takes 10 uA, and the amplifier drives the pair until the left transistor gives exactly that.", tries=[("R18", 2, "an octave lower")])
p.zone("The highest note", "pink", [450, 85], [[375, 68, 75, 118]], "All current for the pair comes through here, 0.2 mA at the most. That is where the pitch stops rising, at about 10 kHz. The diode lets it flow one way only.",
       tries=[("R19", 2, "it stops an octave earlier")])
p.read("ho", 600, 355); p.read("ee", 322, 190)

p = Page("Triangle", INSPECTOR)
p.put("R4", 190, 170, "t"); p.put("IC1A", 300, 180, "u"); p.wire("im", "R4.1", "IC1A.1"); p.put("R5", 240, 230); p.wire("im", (240, 170), "R5.0"); p.ground("R5.1", "IC1A.0")
p.wire("ctl", "IC1A.3", (310, 110), (350, 110)); p.name("ctl", (350, 110), "right"); p.name("vn", "IC1A.5"); p.name("vp", "IC1A.4", "down")
p.put("C1", 390, 230); p.put("IC2B", 480, 190); p.wire("v", "IC1A.2", "IC2B.0"); p.wire("v", (390, 180), "C1.0"); p.ground("C1.1"); p.wire("tb", (540, 190), (540, 260), (430, 260), (430, 200), "IC2B.1"); p.wire("tb", (540, 190), (540, 160)); p.name("tb", (540, 160))
p.put("R1", 600, 190, "t"); p.wire("tb", "IC2B.2", "R1.0"); p.put("IC2A_q", 760, 190, "b"); p.wire("ps", "R1.1", (690, 190)); p.put("R2", 760, 110, "t"); p.wire("ps", (660, 190), (660, 110), "R2.0"); p.wire("o", "R2.1", (820, 110)); p.name("o", (820, 110), "right")
p.wire("ctl", (730, 210), (730, 225)); p.name("ctl", (730, 225), "down"); p.wire("vn", (790, 210), (790, 225)); p.name("vn", (790, 225), "down")
p.put("IC2A", 760, 340, "b"); p.wire("q", (830, 190), (870, 190), (870, 340), (830, 340)); p.wire("vp", (760, 320), (760, 305)); p.name("vp", (760, 305)); p.wire("vn", (760, 360), (760, 375)); p.name("vn", (760, 375), "down")
p.wire("o", (690, 340), (130, 340), (130, 170), "R4.0"); p.name("o", (600, 340))
p.zone("Up or down", "blue", [170, 84], [[160, 135, 190, 130]], "The comparator's output decides which way the pitch current goes: into C1 or out of it. Always the same amount, so the way up is as steep as the way down.")
p.zone("Triangle", "amber", [385, 285], [[355, 165, 70, 105]], "The current fills this capacitor evenly and empties it evenly. That is the triangle.", times=[("half a period at 110 Hz", "0.5/110")], tries=[("C1", 2, "an octave lower")])
p.zone("Where it turns round", "green", [590, 84], [[575, 95, 215, 55], [575, 150, 105, 60]], "The output holds the comparator's input up until the triangle has pulled it down to zero, and the other way round. R1 and R2 set how far that is: about 5 V.",
       tries=[("R2", 2, "the triangle gets half as high, and an octave higher in pitch"), ("R1", 3, "it would have to get higher than the chip can go: it stops, silence")])
p.zone("Comparator", "pink", [620, 282], [[685, 160, 150, 95], [685, 290, 150, 95]], "An op-amp that is always driven from one end to the other. Drawn as what it does, not as its 20 transistors. It needs 1.4 millionths of a second to turn, which makes the highest notes a little flat.")
p.read("v", 355, 168); p.read("ps", 668, 140)

p = Page("Outputs", INSPECTOR, sine_shape=[130, 395])
p.put("IC2C", 200, 70); p.wire("tb", (110, 60), "IC2C.0"); p.name("tb", (110, 60), "left"); p.wire("t2", (260, 70), (260, 110), (150, 110), (150, 80), "IC2C.1"); p.put("R3", 320, 70, "t"); p.wire("t2", "IC2C.2", "R3.0"); p.wire("tri", "R3.1", (390, 70)); p.name("tri", (390, 70), "right")
p.put("R6", 140, 180, "t"); p.name("o", "R6.0", "left"); p.put("IC2D", 300, 190); p.wire("sd", "R6.1", "IC2D.0"); p.put("R7", 200, 220); p.wire("sd", (200, 180), "R7.0"); p.ground("R7.1")
p.wire("s2", (360, 190), (360, 240), (245, 240), (245, 200), "IC2D.1"); p.put("R23", 420, 190, "t"); p.wire("s2", "IC2D.2", "R23.0"); p.wire("square", "R23.1", (490, 190)); p.name("square", (490, 190), "right")
p.put("DIST", 140, 330, "t"); p.name("tb", (90, 330), "left"); p.wire("tb", (90, 330), "DIST.0"); p.wire("tb", "DIST.1", (105, 310), (105, 330)); p.put("R9", 220, 330, "t"); p.wire("dw", "DIST.2", "R9.0")
p.put("IC1B", 350, 340); p.wire("sp", "R9.1", "IC1B.0"); p.put("R10", 270, 370); p.wire("sp", (270, 330), "R10.0"); p.ground("R10.1", "IC1B.1"); p.name("vp", "IC1B.4"); p.name("vn", "IC1B.5", "down")
p.put("R8", 420, 415, "tf"); p.wire("sc", "IC1B.3", (360, 415), (400, 415)); p.name("vp", "R8.0", "right"); p.put("R25", 510, 380); p.put("IC3D", 610, 350); p.wire("so", "IC1B.2", "IC3D.0"); p.wire("so", (510, 340), "R25.0"); p.ground("R25.1")
p.wire("s3", (670, 350), (670, 400), (560, 400), (560, 360), "IC3D.1"); p.put("R24", 730, 350, "t"); p.wire("s3", "IC3D.2", "R24.0"); p.wire("sine", "R24.1", (800, 350)); p.name("sine", (800, 350), "right")
p.zone("Triangle into sine", "blue", [180, 290], [[200, 305, 200, 90]], "The chip can only pass so much current: the triangle comes out with its corners pressed round. The knob sets how hard it is pressed. At 0.6 a thirtieth of the sound is not sine; turned down it gets close to a square.")
p.zone("How loud", "amber", [495, 290], [[395, 360, 145, 70]], "R8 sets the current of the chip, R25 turns it into volts.", tries=[("R25", 0.5, "half as loud"), ("R8", 2, "half as loud too")])
p.zone("Square", "green", [130, 140], [[115, 155, 110, 105]], "The comparator's output, made smaller to fit the other two.", tries=[("R7", 0.5, "quieter")])
p.zone("Buffers", "violet", [270, 24], [[165, 45, 75, 50], [265, 165, 75, 50], [575, 325, 75, 50]], "They pass the wave on without loading what comes before.")
p.read("sp", 285, 318); p.read("so", 440, 328)
save("prism")
