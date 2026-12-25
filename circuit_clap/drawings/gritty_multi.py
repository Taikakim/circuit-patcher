#!/usr/bin/env python3
"""Lays out the gritty multimode filter on three pages and writes gritty_multi.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("gritty_multi")
INSPECTOR = [480, 470, 460, 107]

p = Page("Filter", INSPECTOR, mode=[270, 500])
# first stage
p.put("O1", 260, 200); p.name("vp15", "O1.4"); p.wire("vn15", "O1.5", (250, 245)); p.name("vn15", (250, 245), "down"); p.wire("ctl1", "O1.3", (270, 235)); p.name("ctl1", (270, 235), "right")
p.put("R3", 170, 210); p.wire("p1", "O1.0", "R3.0"); p.ground("R3.1")
p.put("R1", 150, 320, "t"); p.name("lp", "R1.0", "left"); p.wire("m1", "R1.1", (210, 320)); p.wire("m1", "O1.1", (210, 210), (210, 320)); p.put("R2", 210, 360); p.wire("m1", (210, 320), "R2.0"); p.ground("R2.1")
p.put("R4", 350, 320, "t"); p.wire("m1", (210, 320), "R4.0"); p.wire("a1", "R4.1", (460, 320), (460, 250), (460, 210))
p.put("C1", 330, 235); p.wire("o1", "O1.2", (330, 200), "C1.0"); p.name("fb", "C1.1", "down"); p.put("A1", 410, 210); p.wire("o1", (330, 200), "A1.0"); p.wire("a1", "A1.1", (380, 250), (460, 250)); p.wire("a1", "A1.2", (460, 210))
p.put("C4", 500, 120, "t"); p.wire("a1", (460, 210), (460, 120), "C4.0"); p.name("a1", (460, 120)); p.wire("out_6db", "C4.1", (560, 120), (585, 120)); p.name("out_6db", (585, 120), "right"); p.put("RL", 560, 145); p.wire("out_6db", (560, 120), "RL.0"); p.ground("RL.1")
# second stage
p.put("R5", 505, 210, "t"); p.wire("a1", (460, 210), "R5.0"); p.put("O2", 620, 220); p.name("vp15", "O2.4"); p.wire("vn15", "O2.5", (610, 265)); p.name("vn15", (610, 265), "down"); p.wire("ctl2", "O2.3", (630, 255)); p.name("ctl2", (630, 255), "right")
p.wire("p2", "R5.1", (545, 210), "O2.0"); p.put("R6", 545, 245); p.wire("p2", (545, 210), "R6.0"); p.ground("R6.1")
p.wire("m2", "O2.1", (580, 230), (580, 320)); p.put("R7", 580, 360); p.wire("m2", (580, 320), "R7.0"); p.ground("R7.1"); p.put("R8", 670, 320, "t"); p.wire("m2", (580, 320), "R8.0"); p.wire("a2", "R8.1", (830, 320), (830, 270), (830, 230))
p.put("C2", 700, 255); p.wire("o2", "O2.2", (700, 220), "C2.0"); p.name("hp", "C2.1", "down"); p.put("A2", 780, 230); p.wire("o2", (700, 220), "A2.0"); p.wire("a2", "A2.1", (750, 270), (830, 270)); p.wire("a2", "A2.2", (830, 230)); p.name("a2", (830, 230))
p.put("C3", 870, 230, "t"); p.wire("a2", (830, 230), "C3.0"); p.name("out", "C3.1", "right")
# the switch
for x, a, b, n in ((90, "SWa_lp", "SWa_0", "lp"), (320, "SWb_hp", "SWb_0", "hp")):
    p.put(a, x, 440, "t"); p.name("in", f"{a}.0", "left"); p.wire(n, f"{a}.1", (x + 50, 440), (x + 90, 440)); p.name(n, (x + 90, 440), "right"); p.put(b, x + 50, 475); p.wire(n, (x + 50, 440), f"{b}.0"); p.ground(f"{b}.1")
p.zone("First stage", "blue", [370, 150], [[215, 165, 260, 110]],
       "The chip O1 is a resistor for hire: the current into its control pin sets how fast it fills C1. A slowly filled capacitor cannot follow fast waves. The feedback returns through the foot of C1.",
       tries=[("C1 C2", 2, "an octave lower")])
p.zone("Second stage", "green", [715, 165], [[575, 185, 270, 115]],
       "The same once more: treble falls 12 dB per octave. The output after one stage, 6 dB per octave, is there as well.")
p.zone("Made small", "amber", [60, 270], [[130, 180, 60, 85], [130, 300, 115, 110]],
       "The chip only works evenly for waves under some 20 mV. These resistors shrink everything 46 times first.",
       tries=[("R2 R3 R6 R7", 2, "the cutoff sits an octave higher")])
p.zone("Two doors", "violet", [40, 510], [[60, 415, 370, 100]],
       "Low-pass goes in at the front. High-pass goes in at the foot of C2, and the front is held at 0 V.")
for n, at, y in (("o1", 312, 174), ("o2", 682, 194), ("m1", 220, 300)):
    p.read(n, at, y)

p = Page("Resonance", INSPECTOR, resonance=[110, 210])
p.put("P1", 200, 210); p.name("out", "P1.0"); p.ground("P1.2"); p.put("A3", 360, 220); p.wire("rw", "P1.1", "A3.0")
p.wire("r3", "A3.1", (300, 230), (300, 310), (300, 370), (300, 430)); p.put("R10", 240, 345); p.wire("r3", (300, 310), (240, 310), "R10.0"); p.ground("R10.1")
p.put("R9", 380, 310, "tf"); p.wire("r3", (300, 310), "R9.1"); p.put("D1", 380, 370, "t"); p.wire("r3", (300, 370), "D1.0"); p.put("D2", 380, 430, "tf"); p.wire("r3", (300, 430), "D2.1")
p.wire("fb", "A3.2", (460, 220), (500, 220)); p.wire("fb", (460, 220), (460, 310), (460, 370), (460, 430)); p.name("fb", (500, 220), "right")
for ref, y in (("R9.0", 310), ("D1.1", 370), ("D2.0", 430)):
    p.wire("fb", ref, (460, y))
p.zone("How much goes back", "pink", [560, 160], [[165, 160, 270, 95]],
       "Six and a half times louder, back to the foot of C1. From about three quarters of the knob it whistles in tune with the cutoff.",
       tries=[("R10", 10, "less goes back: it never whistles")])
p.zone("The bite", "amber", [560, 330], [[335, 285, 100, 170]],
       "Two green lamps, one each way. When the voltage across them passes about 2 V they let the feedback through directly, and the resonance can grow no more. Loud notes push it aside: that is the growl.")
for n, at, y in (("rw", 260, 200), ("fb", 470, 245), ("r3", 308, 262)):
    p.read(n, at, y)

p = Page("Cutoff control", INSPECTOR, cv1_amount=[35, 55], cv2_amount=[35, 140], cutoff=[35, 265])
for pot, r, node, wiper, y in (("P2", "R11", "cv1", "w1", 55), ("P3", "R12", "cv2", "w2", 140), ("P4", "R14", None, "w3", 265)):
    p.put(pot, 120, y); p.put(r, 230, y, "t"); p.wire(wiper, f"{pot}.1", f"{r}.0"); p.wire("bus", f"{r}.1", (320, y))
    if node:
        p.name(node, f"{pot}.0"); p.ground(f"{pot}.2")
p.name("vp15", "P4.0"); p.name("vn15", "P4.2", "down"); p.put("R13", 230, 350, "t"); p.name("voct", "R13.0", "left"); p.wire("bus", "R13.1", (320, 350)); p.wire("bus", (320, 55), (320, 140), (320, 230), (320, 265), (320, 350))
p.put("R15", 380, 265); p.wire("bus", (320, 230), (380, 230), "R15.0"); p.ground("R15.1")
p.put("Q1", 480, 230, "u"); p.wire("bus", (380, 230), "Q1.1"); p.put("Q2", 620, 230, "uf"); p.ground("Q2.1")
p.wire("em", "Q1.2", (490, 170), (550, 170), (610, 170), "Q2.2"); p.put("R17", 550, 120); p.wire("em", "R17.1", (550, 170)); p.name("a4", "R17.0")
p.wire("c1", "Q1.0", (490, 340)); p.put("R16", 490, 380); p.wire("c1", (490, 340), "R16.0"); p.name("vn15", "R16.1", "down")
p.put("A4", 420, 350, "fu"); p.wire("c1", "A4.1", (470, 340), (490, 340)); p.ground("A4.0"); p.put("C5", 420, 420, "t"); p.wire("c1", "C5.1", (470, 420), (470, 340)); p.wire("a4", "A4.2", (390, 420), "C5.0"); p.name("a4", (390, 350), "left")
p.wire("ic", "Q2.0", (610, 290)); p.put("R18", 580, 330); p.put("R19", 690, 330); p.wire("ic", (610, 290), (580, 290), "R18.0"); p.wire("ic", (610, 290), (690, 290), "R19.0"); p.name("ctl1", "R18.1", "down"); p.name("ctl2", "R19.1", "down")
for ref, node, y in (("VP", "vp15", 460), ("VN", "vn15", 520)):
    p.put(ref, 110, y, "b"); p.wire(node, (180, y), (210, y)); p.name(node, (210, y), "right")
p.zone("Everything that moves the cutoff", "amber", [165, 24], [[75, 32, 270, 340]],
       "Two inputs, the knob and the keyboard meet on one wire.", tries=[("R14", 2, "the knob reaches about half as far")])
p.zone("From volts to octaves", "violet", [700, 215], [[455, 160, 190, 110]],
       "18 mV more on the left base and the right transistor carries twice the current: an octave up. R15 shrinks one volt to 17 mV, nearly an octave. A4 keeps 32 uA in the left one.",
       tries=[("R15", 0.5, "every knob and key moves the cutoff half as far")])
p.zone("How far it opens", "pink", [600, 90], [[520, 92, 80, 55]],
       "Holds the current back, so the filter opens to about 17 kHz. The original has 4.7k and opens further, but then a whistle far above hearing costs several times the CPU.",
       tries=[("R17", 1 / 3, "close to the original part: whistles above 25 kHz; the sound may drop out")])
for n, at, y in (("bus", 335, 218), ("em", 508, 182), ("ic", 620, 280)):
    p.read(n, at, y)

save("gritty_multi")
