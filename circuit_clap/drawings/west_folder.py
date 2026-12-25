#!/usr/bin/env python3
"""Lays out the West Coast folder on two pages and writes west_folder.json next to this file; see page.py."""
from page import Page, save, start

start("west_folder")
INSPECTOR = [480, 440, 460, 130]

p = Page("Five folds", INSPECTOR)
ROWS = [60, 135, 210, 285, 360]
p.wire("x", (60, 30), (60, 420)); p.name("x", (60, 30))
for i, y in enumerate(ROWS, 1):
    sum_, v = "sa" if i < 4 else "sb", f"v{i}"
    p.put(f"R{i}_1", 120, y - 10, "t"); p.wire("x", (60, y - 10), f"R{i}_1.0"); p.put(f"IC{i}", 220, y, "u"); p.wire(v, f"R{i}_1.1", f"IC{i}.1"); p.ground(f"IC{i}.0")
    p.put(f"R{i}_2", 310, y, "t"); p.wire(f"o{i}", f"IC{i}.2", f"R{i}_2.0"); p.put(f"R{i}_3", 400, y, "t"); p.wire(v, f"R{i}_2.1", f"R{i}_3.0")
    p.wire(v, (165, y - 10), (165, y - 32), (355, y - 32), (355, y)); p.wire(sum_, f"R{i}_3.1", (450, y))
p.put("R6_3", 400, 420, "t"); p.wire("x", (60, 420), "R6_3.0"); p.wire("sb", "R6_3.1", (450, 420), (450, 285)); p.wire("sa", (450, 60), (450, 210))
p.put("IC6", 700, 145, "u"); p.wire("sa", (450, 135), "IC6.1"); p.ground("IC6.0"); p.put("RF2", 700, 95, "t"); p.put("C1", 700, 38, "t")
p.wire("sa", (610, 135), (610, 38), "C1.0"); p.wire("sa", (610, 95), "RF2.0"); p.wire("out", "C1.1", (780, 38), (780, 145)); p.wire("out", "RF2.1", (780, 95)); p.wire("out", "IC6.2", (850, 145)); p.name("out", (850, 145), "right")
p.put("R7", 560, 185); p.wire("sa", (560, 135), "R7.0"); p.wire("v7", "R7.1", (560, 230), (780, 230), (780, 330))
p.put("IC7", 700, 330, "u"); p.wire("sb", (450, 320), "IC7.1"); p.ground("IC7.0"); p.put("RF1", 700, 270, "t"); p.wire("sb", (610, 320), (610, 270), "RF1.0"); p.wire("v7", "RF1.1", (780, 270)); p.wire("v7", "IC7.2", (780, 330))
p.zone("Folds", "blue", [130, 12], [[85, 22, 340, 365]],
       "While the wave is small, each op-amp holds its input at 0 V and nothing gets through. When it has reached 6 V, the end of its supply, it can not hold any longer, and the rest of the wave goes on to the right. The five give up one after the other: at 0.6, 1.8, 3, 4.1 and 5.5 V.",
       tries=[("R1_1", 2, "the first fold starts twice as high up"), ("R1_1", 100, "the first fold never starts")])
p.zone("Adding and taking away", "amber", [625, 180], [[500, 165, 90, 40], [640, 250, 120, 105]],
       "Folds 4 and 5 and the plain wave are turned over once more than the others. So one fold pushes the wave up, the next one pulls it down: it turns back and forth.")
p.zone("Tone", "green", [800, 60], [[660, 18, 85, 100]], "Above 1.3 kHz it gets gradually softer, or the many corners would sound sharp.", tries=[("C1", 0.1, "brighter: softer only above 13 kHz")])
p.read("v1", 372, 22); p.read("v7", 790, 300)

p = Page("Into the folder", INSPECTOR, fold=[110, 140], symmetry=[110, 270])
p.put("FOLD", 200, 140); p.name("in", "FOLD.0"); p.ground("FOLD.2"); p.put("RA", 280, 140, "t"); p.wire("fw", "FOLD.1", "RA.0")
p.put("SYM", 200, 270); p.name("vp", "SYM.0"); p.name("vn", "SYM.2", "down"); p.put("RB", 280, 270, "t"); p.wire("sw", "SYM.1", "RB.0"); p.put("RS", 280, 350, "t"); p.name("sym_cv", "RS.0", "left")
p.wire("im", "RA.1", (340, 140), (340, 350), "RS.1"); p.wire("im", "RB.1", (340, 270)); p.put("IC0", 460, 210, "u"); p.wire("im", (340, 200), "IC0.1"); p.ground("IC0.0")
p.put("RF0", 460, 140, "t"); p.wire("im", (390, 200), (390, 140), "RF0.0"); p.wire("x", "RF0.1", (540, 140), (540, 210)); p.wire("x", "IC0.2", (600, 210)); p.name("x", (600, 210), "right")
p.zone("How far it folds", "blue", [250, 90], [[165, 105, 150, 70]], "The louder the wave goes in, the more of the five folds it reaches. An envelope here opens the sound the way a filter does elsewhere.")
p.zone("Off centre", "violet", [250, 220], [[165, 235, 150, 135]], "Pushes the wave up or down, so that its two halves fold differently: a hollow sound gets a full, reedy one.", tries=[("RS", 0.5, "the jack pushes twice as far")])
p.zone("Input", "amber", [460, 100], [[415, 118, 90, 125]], "Not in the paper; ours. Adds the wave and the push, and makes the wave twice as big.", tries=[("RF0", 0.5, "half as far into the folds")])
p.read("x", 555, 190)
save("west_folder")
