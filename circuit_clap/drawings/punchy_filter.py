#!/usr/bin/env python3
"""Lays out the punchy filter on four pages and writes punchy_filter.json next to this file; see page.py and chip3320.py."""
from page import Page, save, start
from chip3320 import rails, resonance, stage

start("punchy_filter")
INSPECTOR = [480, 470, 460, 107]
TRY = [("C1 C2 C3 C4", 2, "the whole filter an octave lower")]

p = Page("Stages 1 and 2", INSPECTOR)
stage(p, 1, 110, "RF1", "C1", (("RA", "in", 0), ("RB", "in2", 45))); stage(p, 2, 330, "RF2", "C2", (("RI2", "o1", 0),), "RN2")
p.zone("One stage", "blue", [330, 20], [[185, 40, 575, 155]],
       "The chip sends the capacitor more or less current until the output and the input agree. How much more is what the cutoff control sets: more current, faster, brighter.", tries=TRY)
p.zone("Resting current", "violet", [70, 420], [[120, 345, 60, 60]],
       "Every output rests at 6.9 V, not at zero. This resistor takes away what that would push into the next stage.")
p = Page("Stages 3 and 4", INSPECTOR)
stage(p, 3, 110, "RF3", "C3", (("RI3", "o2", 0),), "RN3"); stage(p, 4, 330, "RF4", "C4", (("RI4", "o3", 0),), "RN4")

p = Page("Resonance and output", INSPECTOR, resonance=[350, 380])
p.put("C5", 90, 110, "t"); p.name("o4", "C5.0", "left"); p.put("IC2a", 260, 120); p.wire("a", "C5.1", "IC2a.0"); p.put("R68", 150, 150); p.wire("a", (150, 110), "R68.0"); p.ground("R68.1")
p.wire("am", "IC2a.1", (200, 130), (200, 175)); p.put("R100", 200, 210); p.wire("am", (200, 175), "R100.0"); p.ground("R100.1"); p.put("R240", 270, 175, "t"); p.wire("am", (200, 175), "R240.0")
p.wire("ao", "R240.1", (330, 175)); p.wire("ao", (330, 120), (330, 230)); p.put("R1k", 390, 120, "t"); p.wire("ao", "IC2a.2", "R1k.0"); p.wire("out", "R1k.1", (440, 120)); p.name("out", (440, 120), "right")
p.put("R51", 390, 230, "t"); p.wire("ao", (330, 230), "R51.0"); p.put("R3k", 450, 270); p.put("IC_rin", 510, 270); p.wire("q", (450, 230), "R3k.0"); p.wire("q", (510, 230), "IC_rin.0"); p.ground("R3k.1", "IC_rin.1")
resonance(p, 660, 230, "R51.1", (520, 380)); p.put("RES", 420, 380); p.name("vp15", "RES.0"); p.ground("RES.2"); p.put("R200", 500, 380, "t"); p.wire("rw", "RES.1", "R200.0")
rails(p, 100, 330)
p.zone("The way back", "pink", [600, 130], [[365, 205, 375, 95]],
       "The output returns to the first stage. With enough of it the filter whistles by itself, by the data sheet's curve from about 0.4 of the knob. Chips differ: 20 % either way is normal, and Eddy Bergman's build with a newer copy never whistled.",
       tries=[("R3k", 0.3, "too little comes back: no whistle")])
p.zone("Output amplifier", "green", [60, 60], [[130, 88, 215, 160]], "Makes the wave 3.4 times bigger, before it goes out and back.", tries=[("R240", 0.5, "quieter, and less resonance")])
p.read("ao", 340, 160); p.read("rc", 530, 365)

p = Page("Cutoff control", INSPECTOR, cutoff=[40, 80], keyboard=[40, 170], cv1_amount=[40, 260], cv2_amount=[40, 350])
for pot, top, w, r, y in (("R1188", "vp15", "cw", "R1171", 80), ("R1191", "voct", "kw", "R1173", 170), ("R1190", "cv1", "v1w", "R1172", 260), ("RMOD", "cv2", "v2w", "R1170", 350)):
    p.put(pot, 120, y); p.name(top, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 230, y, "t"); p.wire(w, f"{pot}.1", f"{r}.0"); p.wire("fs", f"{r}.1", (300, y))
p.put("R1175", 230, 430, "t"); p.name("vn15", "R1175.0", "left"); p.wire("fs", "R1175.1", (300, 430)); p.wire("fs", (300, 80), (300, 430))
p.put("U115", 480, 230, "u"); p.wire("fs", (300, 220), "U115.1"); p.ground("U115.0"); p.put("R1174", 480, 150, "t"); p.wire("fs", (300, 150), "R1174.0"); p.wire("fc", "R1174.1", (570, 150), (570, 230))
p.wire("fc", "U115.2", (650, 230)); p.put("IC_a", 720, 230, "b"); p.wire("ica", (720, 210), (720, 190)); p.name("ica", (720, 190)); p.read("fc", 590, 260)
p.zone("Everything that moves the cutoff", "amber", [160, 25], [[75, 38, 240, 415]],
       "Four knobs, each through its own resistor. A smaller resistor moves the cutoff further: the envelope is 2.4 times as strong as one octave per volt, so a short stab of it opens the filter far.",
       tries=[("R1173", 2, "the keyboard moves the cutoff half as far")])
p.zone("Upside down and small", "blue", [420, 300], [[385, 110, 200, 150]], "The chip gets darker with more voltage, so this amplifier turns the sum over. With 2k against 100k it also makes it fifty times smaller, which is just what the chip wants.")
p.zone("18 thousandths of a volt", "violet", [620, 300], [[645, 180, 150, 80]], "That is one octave at the chip's pin.")
save("punchy_filter")
