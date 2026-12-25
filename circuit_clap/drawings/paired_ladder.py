#!/usr/bin/env python3
"""Lays out the paired ladder filter on three pages and writes paired_ladder.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("paired_ladder")

p = Page("Input and output", [480, 455, 460, 122], level=[32, 140], level2=[32, 250], resonance=[215, 450])
# mixer and first pair
for ref, r, y, node, wiper in (("P1", "R3", 90, "in", "p1w"), ("P2", "R4", 200, "in2", "p2w")):
    p.put(ref, 80, y); p.name(node, f"{ref}.0"); p.ground(f"{ref}.2")
    p.put(r, 150, y, "t"); p.wire(wiper, f"{ref}.1", f"{r}.0")
p.put("U2a", 270, 150, "u"); p.wire("u2am", "R3.1", (200, 90), (200, 200), "R4.1"); p.wire("u2am", (200, 140), "U2a.1"); p.ground("U2a.0")
p.put("R5", 270, 90, "t"); p.wire("u2am", (200, 90), "R5.0"); p.wire("u2ao", "R5.1", (320, 90), (320, 150))
p.put("R6", 370, 150, "t"); p.wire("u2ao", "U2a.2", "R6.0")
p.put("Q1", 480, 150, "u"); p.put("Q2", 580, 150, "uf"); p.wire("b1", "R6.1", "Q1.1")
p.put("R7", 420, 190); p.wire("b1", (420, 150), "R7.0"); p.ground("R7.1")
p.put("R44", 420, 100); p.name("rw", "R44.0"); p.wire("b1", "R44.1", (420, 150))
p.put("R45", 530, 75); p.name("vp15", "R45.0"); p.wire("e12", "Q1.2", (490, 115), (570, 115), "Q2.2"); p.wire("e12", "R45.1", (530, 115))
p.name("c1", "Q1.0", "down"); p.name("c2", "Q2.0", "down")
p.put("R8", 640, 170); p.wire("b2", "Q2.1", (640, 150)); p.ground("R8.1")
# supplies and the -7.5 V in the middle
for ref, node, y in (("VP", "vp15", 50), ("VN", "vn15", 105)):
    p.put(ref, 780, y, "b"); p.wire(node, (850, y), (880, y)); p.name(node, (880, y), "right")
p.put("R35", 740, 185); p.wire("0", "R35.0", (712, 165)); p.ground((712, 165)); p.put("R36", 740, 235); p.name("vn15", "R36.1", "down")
p.wire("vd", "R35.1", "R36.0"); p.put("U2d", 830, 220); p.wire("vd", (740, 210), "U2d.0")
p.wire("vref", "U2d.1", (785, 230), (785, 255), (880, 255), (880, 220)); p.wire("vref", "U2d.2", (895, 220)); p.name("vref", (895, 220), "right")
# back to ground level, resonance, output
p.put("R37", 90, 305, "t"); p.name("vref", "R37.0", "left"); p.put("R28", 90, 355, "t"); p.name("s4", "R28.0", "left")
p.put("U2c", 230, 345, "u"); p.wire("u2cp", "R28.1", "U2c.0"); p.put("R39", 140, 395); p.wire("u2cp", (140, 355), "R39.0"); p.ground("R39.1")
p.wire("u2cm", "R37.1", (170, 305), (170, 335), "U2c.1"); p.put("R38", 230, 290, "t"); p.wire("u2cm", (170, 305), (170, 290), "R38.0"); p.wire("u2co", "R38.1", (300, 290), (300, 345))
p.put("C10", 420, 345, "t"); p.wire("u2co", "U2c.2", "C10.0"); p.put("C9", 300, 385); p.wire("u2co", (300, 345), "C9.0")
p.put("P4a", 300, 455); p.put("P4b", 400, 455); p.wire("rt", "C9.1", "P4a.0"); p.wire("rt", (300, 418), (400, 418), "P4b.0"); p.ground("P4a.2", "P4b.2")
p.wire("rw", "P4a.1", (335, 455), (335, 485)); p.name("rw", (335, 485), "down")
p.put("R43", 510, 405, "t"); p.wire("rv", "P4b.1", (450, 455), (450, 405), "R43.0"); p.wire("u2bm", "R43.1", (570, 405), (570, 345))
p.put("R40", 510, 345, "t"); p.wire("c10", "C10.1", "R40.0"); p.put("U2b", 650, 355, "u"); p.wire("u2bm", "R40.1", "U2b.1"); p.ground("U2b.0")
p.put("R41", 650, 300, "t"); p.wire("u2bm", (570, 345), (570, 300), "R41.0"); p.wire("u2bo", "R41.1", (710, 300), (710, 355))
p.put("R42", 770, 355, "t"); p.wire("u2bo", "U2b.2", "R42.0"); p.wire("out", "R42.1", (830, 355)); p.name("out", (830, 355), "right")
p.zone("Into the filter", "green", [330, 42], [[325, 38, 345, 185]],
       "R6 and R7 shrink the wave a hundred times. What comes back from the resonance knob through R44 is added at the same point.",
       tries=[("R44", 2, "resonance never gets as far as whistling")])
p.zone("Middle voltage", "violet", [690, 132], [[690, 130, 255, 150]],
       "The four stages work between ground and -15 V, so their waves sit around -7.5 V. U2d makes that voltage; U2c takes it off again.")
p.zone("Output", "blue", [560, 268], [[480, 265, 400, 155]],
       "The second half of the resonance pot adds level as resonance goes up, to give back the bass that resonance takes away.",
       tries=[("R41", .56, "as on the schematic: quieter, and it clips later"), ("R43", 4.7, "bass gets thinner as resonance goes up")])
for n, x, y in (("u2ao", 325, 105), ("e12", 575, 108), ("u2co", 305, 316), ("u2bo", 715, 320)):
    p.read(n, x, y)

p = Page("Four stages", [480, 455, 460, 122], cutoff=[70, 480])
stages = (("Q5", "Q6", "R9", "U1a", "C3", "R11", "R10", "R12", None), ("Q7", "Q8", "R14", "U1b", "C4", "R16", "R15", "R17", "R13"),
          ("Q9", "Q10", "R19", "U1c", "C5", "R21", "R20", "R22", "R18"), ("Q11", "Q12", "R24", "U1d", "C6", "R26", "R25", "R27", "R23"))
for i, (low, high, share, amp, cap, r_high, r_low, back, into) in enumerate(stages):
    x0, k = 5 + 235 * i, i + 1
    at = lambda x, y: (x0 + x, y)
    b_low, b_high = (f"b{5 + 2 * k - 2}", f"b{6 + 2 * k - 2}") if i else ("c1", "c2")
    p.put(high, x0 + 95, 170, "tfu"); p.put(low, x0 + 95, 220, "tf")
    p.wire(f"e{k}", f"{high}.2", f"{low}.2"); p.put(share, x0 + 35, 235, "u"); p.wire(f"e{k}", at(75, 195), at(35, 195), f"{share}.1"); p.name("ctl", f"{share}.0", "down")
    p.put(amp, x0 + 175, 195); p.wire(f"im{k}", f"{high}.0", at(130, 180), at(130, 185), f"{amp}.1"); p.wire(f"ip{k}", f"{low}.0", at(130, 210), at(130, 205), f"{amp}.0")
    p.wire("0", f"{amp}.3", at(196, 175)); p.ground(at(196, 175)); p.name("vn15", f"{amp}.4", "down")
    p.put(cap, x0 + 175, 130, "tf"); p.wire(f"im{k}", at(130, 180), at(130, 130), f"{cap}.1"); p.wire(f"s{k}", f"{cap}.0", at(220, 130), at(220, 195)); p.wire(f"s{k}", f"{amp}.2", at(220, 195))
    p.put(r_high, x0 + 95, 105, "u"); p.wire(b_high, f"{high}.1", f"{r_high}.0"); p.name("vref", f"{r_high}.1")
    p.put(r_low, x0 + 95, 300); p.wire(b_low, f"{low}.1", f"{r_low}.0"); p.name("vref", f"{r_low}.1", "down")
    p.put(back, x0 + 170, 262, "tf"); p.wire(b_low, at(95, 262), f"{back}.1"); p.wire(f"s{k}", f"{back}.0", at(220, 262), at(220, 195))
    if into:
        p.put(into, x0 + 35, 350, "t"); p.wire(f"s{i}", at(-15, 262), at(-15, 350), f"{into}.0"); p.wire(b_low, f"{into}.1", at(66, 350), at(66, 262), at(95, 262))
    p.read(f"s{k}", *at(140, 98))
p.name("c1", (100, 240), "left")
p.name("c2", (100, 137), "left"); p.name("s4", (930, 262), "down")
p.zone("One stage of four", "blue", [20, 48], [[8, 45, 228, 295]],
       "The pair Q5 and Q6 acts as a variable resistor: more current from the cutoff control, less resistance. U1a and C3 turn that into a filter that takes 6 dB per octave.",
       tries=[("C3 C4 C5 C6", 2, "the whole filter an octave lower")])
p.zone("The same again, three times", "green", [250, 48], [[243, 45, 700, 330]],
       "Four stages after each other make 24 dB per octave. U1 is an LM3900: it compares two currents instead of two voltages, so the pair can feed it directly.",
       tries=[("C3", 2, "one stage out of step: it no longer whistles. This is why builders match the four capacitors")])

p = Page("Cutoff control", [560, 455, 380, 122], cutoff=[35, 80], cv1_amount=[35, 220], cv2_amount=[35, 310], low_freq=[35, 400], voct_trim=[470, 375])
for ref, top, r, y, wiper in (("P3", "vp15", "R33", 80, "p3w"), ("P5", "cv1", "R31", 220, "p5w"), ("P6", "cv2", "R30", 310, "p6w"), ("T1", "vp15", "R34", 400, "t1w")):
    p.put(ref, 120, y); p.name(top, f"{ref}.0"); p.put(r, 230, y, "t"); p.wire(wiper, f"{ref}.1", f"{r}.0")
    p.ground(f"{ref}.2") if ref != "T1" else p.name("vn15", "T1.2", "down")
p.wire("bus", "R33.1", (320, 80), (320, 400), "R34.1"); p.put("R32", 230, 150, "t"); p.name("voct", "R32.0", "left")
for r in ("R32", "R31", "R30"):
    p.wire("bus", f"{r}.1", (320, p.at(f"{r}.1")[1]))
p.put("Q3", 480, 220, "u"); p.put("Q4", 600, 220, "uf"); p.wire("bus", (320, 220), "Q3.1"); p.ground("Q3.0")
p.put("R29", 540, 130); p.name("vp15", "R29.0"); p.wire("e34", "Q3.2", (490, 180), (590, 180), "Q4.2"); p.wire("e34", "R29.1", (540, 180))
p.wire("0", "Q4.1", (650, 220)); p.ground((650, 220)); p.wire("ctl", "Q4.0", (590, 285)); p.name("ctl", (590, 285), "down")
p.put("R46", 400, 290); p.wire("bus", (400, 220), "R46.0"); p.put("T2", 400, 370); p.wire("t2", "R46.1", "T2.0"); p.wire("t2", "T2.1", (435, 370), (435, 330), (400, 330)); p.ground("T2.2")
p.zone("Everything that moves the cutoff", "amber", [80, 26], [[75, 22, 270, 425]],
       "The knob, the keyboard and two modulation inputs meet on one wire, each through its own resistor. A bigger resistor has less say.",
       tries=[("R31", 2, "CV 1 moves the cutoff half as far")])
p.zone("One volt, one octave", "violet", [570, 100], [[430, 95, 330, 220]],
       "Q3 and Q4 turn even steps in volts into doublings of current. About 18 mV more at Q3 doubles what Q4 sends to the four stages.")
for n, x, y in (("bus", 325, 205), ("e34", 595, 170), ("ctl", 600, 262), ("p3w", 145, 66), ("t1w", 145, 386)):
    p.read(n, x, y)

save("paired_ladder")
