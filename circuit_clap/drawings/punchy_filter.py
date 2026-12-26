#!/usr/bin/env python3
"""Lays out the punchy filter on four pages and writes punchy_filter.json next to this file; see page.py and chip3320.py."""
from page import Page, save, start
from chip3320 import control, rails, resonance, stage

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
       "The output returns to the first stage. With enough of it the filter whistles by itself, here from about two thirds of the knob. Eddy Bergman's build never did; by these values it should.",
       tries=[("R3k", 0.3, "too little comes back: no whistle")])
p.zone("Output amplifier", "green", [60, 60], [[130, 88, 215, 160]], "Makes the wave 3.4 times bigger, before it goes out and back.", tries=[("R240", 0.5, "quieter, and less resonance")])
p.read("ao", 340, 160); p.read("rc", 530, 365)

p = Page("Cutoff control", INSPECTOR, cutoff=[40, 80], cv1_amount=[40, 250], cv2_amount=[40, 330], voct_trim=[500, 85])
control(p, (("RV5", "vp15", "cw", "R9", 80), ("RV4", "cv1", "v1w", "R10", 250), ("RV10", "cv2", "v2w", "R33", 330)), (("R12", "vn15", 138), ("R11", "voct", 190)), "R100c", "R1k8")
p.zone("Everything that moves the cutoff", "amber", [160, 25], [[75, 38, 240, 340]],
       "Not in the original drawing, which only shows the chip's pin: this part is borrowed from the Digisound 80 filter (chip_vcf), so that the filter follows a keyboard.",
       tries=[("R11", 2, "the keyboard moves the cutoff half as far")])
p.zone("Upside down", "blue", [420, 300], [[385, 110, 200, 150]], "The chip gets darker with more voltage. This amplifier turns the sum over.")
p.zone("18 thousandths of a volt", "violet", [640, 310], [[610, 180, 290, 115]], "That is one octave at the chip's pin.")
save("punchy_filter")
