#!/usr/bin/env python3
"""Lays out the Bass++ drum on four pages and writes basspp.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("basspp")
INSPECTOR = [480, 470, 460, 107]

p = Page("Trigger", INSPECTOR, sensitivity=[40, 130], decay=[430, 300], sweep=[565, 250])
p.put("R17", 120, 70); p.name("vp15", "R17.0"); p.put("R13", 120, 130, "u"); p.wire("s2", "R17.1", "R13.2"); p.put("R1", 120, 190); p.wire("s1", "R13.0", "R1.0"); p.ground("R1.1")
p.put("IC2a", 260, 180, "u"); p.wire("sw", "R13.1", (200, 130), (200, 170), "IC2a.1")
p.put("C1", 150, 270, "t"); p.name("trig", "C1.0", "left"); p.wire("tp", "C1.1", (200, 270), (200, 190), "IC2a.0"); p.put("R34", 200, 310); p.wire("tp", (200, 270), "R34.0"); p.ground("R34.1")
p.put("D1", 370, 180, "t"); p.wire("go", "IC2a.2", (330, 180), "D1.0"); p.name("go", (330, 180)); p.wire("env", "D1.1", (430, 180), (490, 180), (540, 180)); p.put("C11", 430, 220); p.wire("env", (430, 180), "C11.0"); p.ground("C11.1")
p.put("R4", 490, 220); p.wire("env", (490, 180), "R4.0"); p.put("R33", 490, 300); p.wire("dk", "R4.1", (490, 260), "R33.0"); p.wire("dk", "R33.1", (530, 300), (530, 260), (490, 260)); p.ground("R33.2")
p.put("R10", 560, 180, "t"); p.put("Q1", 640, 180); p.wire("b1", "R10.1", "Q1.1"); p.name("vp15", "Q1.0"); p.put("R15", 650, 250); p.wire("ev", "Q1.2", (650, 215), "R15.0"); p.wire("ev", (650, 215), (720, 215)); p.name("ev", (720, 215), "right")
p.wire("swp", "R15.1", (720, 250)); p.name("swp", (720, 250), "right"); p.ground("R15.2")
p.put("D2", 120, 450, "t"); p.name("go", "D2.0", "left"); p.put("C8", 180, 490); p.wire("led", "D2.1", (180, 450), "C8.0"); p.ground("C8.1"); p.put("R32", 240, 450, "t"); p.wire("led", (180, 450), "R32.0")
p.put("Q2", 310, 450); p.wire("b2", "R32.1", "Q2.1"); p.ground("Q2.2"); p.put("R5", 320, 390); p.wire("c2", "R5.1", "Q2.0"); p.put("D6", 320, 330); p.wire("lk", "D6.1", "R5.0"); p.name("vp15", "D6.0")
p.zone("From edge to pulse", "blue", [230, 100], [[60, 40, 235, 310]],
       "C1 lets only the edge of the gate through. While it is above the threshold of the knob, the op-amp gives out its full 13 V: 0.4 to 5 ms, however hard you play.")
p.zone("Envelope", "green", [400, 130], [[400, 160, 140, 170]],
       "D1 fills C11 at once and does not let it back. It empties through the decay knob.", tries=[("C11", 2, "rings twice as long")])
p.zone("Two jobs", "amber", [700, 160], [[590, 155, 85, 130]],
       "Q1 reads the envelope without emptying it. It sets the loudness, and through the sweep knob the pitch.")
p.zone("Lamp", "violet", [60, 400], [[90, 305, 280, 225]], "Shows the trigger. It has no part in the sound.")
for n, at, y in (("env", 440, 170), ("go", 270, 215), ("ev", 662, 205)):
    p.read(n, at, y)

p = Page("Shell", [20, 465, 290, 107], range=[40, 90], pitch=[40, 250])
p.put("R28", 110, 90); p.name("cv", "R28.0"); p.ground("R28.2"); p.put("R21", 200, 90, "t"); p.wire("rng", "R28.1", "R21.0"); p.put("R23", 200, 170, "t"); p.name("swp", "R23.0", "left")
p.put("R29", 110, 250); p.name("vp15", "R29.0"); p.put("R8", 110, 310); p.wire("pe", "R29.2", "R8.0"); p.ground("R8.1")
p.put("R20", 200, 250, "t"); p.wire("pw", "R29.1", "R20.0"); p.wire("sum", "R21.1", (280, 90), (280, 170)); p.wire("sum", "R23.1", (280, 170)); p.wire("sum", "R20.1", (280, 250), (280, 170))
p.put("Q4", 510, 200, "u"); p.wire("sum", (280, 170), (520, 170), "Q4.2"); p.ground("Q4.1"); p.put("IC1a", 470, 360, "u"); p.wire("ctl1", "Q4.0", (520, 310), (480, 310), "IC1a.3")
p.name("vn15", "IC1a.5"); p.name("vp15", "IC1a.4", "down")
p.put("R6", 330, 390); p.wire("m1", "IC1a.1", (400, 350), (330, 350), "R6.0"); p.ground("R6.1"); p.put("R19", 440, 260, "tf"); p.wire("m1", (400, 350), (400, 260), "R19.1"); p.wire("vco", "R19.0", (700, 260), (700, 420))
p.wire("p1", "IC1a.0", (400, 370), (400, 460)); p.put("C2", 470, 460, "t"); p.wire("p1", (400, 460), "C2.0"); p.wire("x1", "C2.1", (540, 460), (540, 360)); p.wire("x1", "IC1a.2", (540, 360))
p.put("D4", 400, 500); p.wire("p1", (400, 460), "D4.0"); p.ground("D4.1"); p.put("D5", 350, 500, "u"); p.wire("p1", (400, 460), (350, 460), "D5.1"); p.ground("D5.0")
p.put("IC1a_b1", 580, 360); p.wire("x1", (540, 360), "IC1a_b1.1"); p.name("vp15", "IC1a_b1.0"); p.put("IC1a_b2", 650, 400); p.wire("y1", "IC1a_b1.2", (590, 400), "IC1a_b2.1"); p.wire("vp15", "IC1a_b2.0", (660, 340)); p.name("vp15", (660, 340))
p.wire("vco", "IC1a_b2.2", (700, 420)); p.put("R9", 700, 470); p.wire("vco", (700, 420), "R9.0"); p.name("vn15", "R9.1", "down"); p.wire("vco", (700, 420), (750, 420)); p.name("vco", (750, 420), "right")
p.zone("Everything that moves the pitch", "amber", [140, 45], [[70, 55, 225, 280]],
       "The knob, the envelope and the CV jack add up as currents. Even steps of voltage give even steps in Hz, not in octaves. A fast wave in the CV jack makes bells and noise.")
p.zone("The skin", "blue", [560, 290], [[385, 325, 145, 90]],
       "The chip fills C2 with the current from Q4, first one way, then the other. It turns round when a tenth of the output reaches the voltage of a diode.",
       tries=[("C2", 2, "an octave lower"), ("R6", 2, "an octave higher")])
p.zone("Inside the chip", "violet", [760, 370], [[562, 325, 122, 115]],
       "Two transistors in a row, so that reading C2 takes almost nothing from it. Almost: with the pitch knob at zero the oscillator stands still and they slowly pull C2 down. The next hit starts with a loud thump.")
p.zone("The turning point", "green", [420, 545], [[322, 475, 125, 50]], "Two diodes, one each way, hold this side near 0.4 V.")
for n, at, y in (("vco", 712, 405), ("x1", 548, 440), ("sum", 300, 160)):
    p.read(n, at, y)

p = Page("Loudness", INSPECTOR, shell=[765, 395])
p.put("R18", 120, 90, "t"); p.name("ev", "R18.0", "left"); p.put("Q3", 240, 130, "u"); p.wire("e3", "R18.1", (250, 90), "Q3.2"); p.ground("Q3.1"); p.put("IC1b", 420, 240, "u"); p.wire("ctl2", "Q3.0", (250, 180), (430, 180), "IC1b.3")
p.name("vn15", "IC1b.5"); p.name("vp15", "IC1b.4", "down"); p.put("R3", 300, 230, "tf"); p.wire("m2", "IC1b.1", "R3.0"); p.ground("R3.1")
p.put("C14", 140, 330, "t"); p.name("vco", "C14.0", "left"); p.put("R24", 220, 330, "t"); p.wire("cp", "C14.1", "R24.0"); p.put("R2", 300, 370); p.wire("p2", "R24.1", (300, 330), (360, 330), (360, 250), "IC1b.0"); p.wire("p2", (300, 330), "R2.0"); p.ground("R2.1")
p.put("R22", 500, 280); p.put("C7", 560, 280); p.wire("x2", "IC1b.2", (500, 240), (560, 240), (600, 240)); p.wire("x2", (500, 240), "R22.0"); p.wire("x2", (560, 240), "C7.0"); p.ground("R22.1", "C7.1")
p.put("IC1b_b1", 620, 240); p.name("vp15", "IC1b_b1.0"); p.put("IC1b_b2", 690, 280); p.wire("y2", "IC1b_b1.2", (630, 280), "IC1b_b2.1"); p.wire("vp15", "IC1b_b2.0", (700, 220)); p.name("vp15", (700, 220))
p.put("R12", 700, 360); p.wire("sh", "IC1b_b2.2", (700, 320), "R12.0"); p.name("vn15", "R12.1", "down"); p.put("C15", 770, 320, "t"); p.wire("sh", (700, 320), "C15.0"); p.put("R30", 830, 360); p.wire("sv", "C15.1", (830, 320), "R30.0"); p.ground("R30.2"); p.wire("svw", "R30.1", (880, 360)); p.name("svw", (880, 360), "right")
p.zone("Made small", "amber", [120, 285], [[190, 305, 145, 105]], "The chip only works evenly for waves under some 20 mV. The wave from the oscillator is shrunk 455 times.")
p.zone("As loud as the envelope", "blue", [300, 60], [[90, 65, 180, 105]], "Turns the envelope into a current, and that current is how strongly the chip amplifies. No envelope, no sound.",
       tries=[("R18", 2, "about half as loud")])
p.zone("Back to volts", "green", [500, 180], [[475, 225, 115, 95]], "The chip gives out a current. R22 makes a voltage of it, and C7 rounds the edges above 280 Hz.")
for n, at, y in (("x2", 508, 228), ("svw", 850, 345), ("p2", 312, 318)):
    p.read(n, at, y)

p = Page("Impact and mixer", INSPECTOR, impact_tone=[225, 150], impact=[360, 205], level=[755, 305])
p.put("D3", 100, 150, "t"); p.name("go", "D3.0", "left"); p.wire("hit", "D3.1", (160, 150)); p.put("C9", 210, 90, "t"); p.wire("hit", (160, 150), (160, 90), "C9.0"); p.put("R11", 210, 210, "t"); p.wire("hit", (160, 150), (160, 210), "R11.0")
p.put("R14", 280, 150); p.wire("bright", "C9.1", (280, 90), "R14.0"); p.put("R7", 330, 90, "t"); p.wire("bright", (280, 90), "R7.0"); p.ground("R7.1"); p.wire("dull", "R11.1", (280, 210), "R14.2"); p.put("C10", 280, 250); p.wire("dull", (280, 210), "C10.0"); p.ground("C10.1")
p.put("C12", 360, 150, "t"); p.wire("tone", "R14.1", "C12.0"); p.put("R31", 420, 190); p.wire("iv", "C12.1", (420, 150), "R31.0"); p.ground("R31.2"); p.put("R25", 490, 190, "t"); p.wire("ivw", "R31.1", "R25.0")
p.wire("mix", "R25.1", (550, 190), (550, 240), (550, 280)); p.put("R26", 490, 280, "t"); p.name("svw", "R26.0", "left"); p.wire("mix", "R26.1", (550, 280)); p.put("IC2b", 640, 250, "u"); p.wire("mix", (550, 240), "IC2b.1"); p.ground("IC2b.0")
p.put("R27", 640, 190, "t"); p.wire("mix", (550, 190), "R27.0"); p.wire("mo", "R27.1", (710, 190), (710, 250)); p.wire("mo", "IC2b.2", (710, 250)); p.put("C13", 750, 250, "t"); p.wire("mo", (710, 250), "C13.0")
p.put("R16", 820, 290); p.wire("mv", "C13.1", (820, 250), "R16.0"); p.ground("R16.2"); p.wire("out", "R16.1", (870, 290)); p.name("out", (870, 290), "right")
for ref, node, y in (("VP", "vp15", 420), ("VN", "vn15", 490)):
    p.put(ref, 110, y, "b"); p.wire(node, (180, y), (210, y)); p.name(node, (210, y), "right")
p.zone("The stick", "pink", [120, 45], [[145, 60, 210, 220]], "The same pulse goes two ways: through C9 comes the click, through R11 and C10 the thud. The tone knob goes from one to the other.")
p.zone("Mixer", "green", [580, 140], [[465, 160, 260, 145]], "Adds stick and shell.", tries=[("R25", 0.5, "1.7 times as much stick")])
for n, at, y in (("tone", 292, 172), ("mo", 716, 180), ("hit", 60, 185)):
    p.read(n, at, y)

save("basspp")
