#!/usr/bin/env python3
"""Lays out the echo with free heads and writes tapeloop.json next to this file; see page.py."""
from page import Page, save, start
from tapedeck import CURVE, INSPECTOR, heads, machine, names, onto

start("tapeloop")
onto(["p1", "p2", "p3"], True)
machine(True)
p = Page("Heads on a rail", INSPECTOR, place1=[110, 165], place2=[110, 305], place3=[110, 445])
for n, y in ((1, 100), (2, 240), (3, 380)):
    p.put(f"PLACE{n}", 110, y, "b"); p.wire(f"w{n}", (180, y), (210, y)); p.put(f"SLIDE{n}", 230, y, "t"); p.wire(f"p{n}", (250, y), (350, y)); p.name(f"p{n}", (350, y), "right")
    p.put(f"MASS{n}", 290, y + 40); p.wire(f"p{n}", (290, y), (290, y + 20)); p.ground(f"MASS{n}.1"); p.read(f"p{n}", 355, y - 20)
p.zone("Echo time is distance", "green", [40, 30], [[38, 78, 282, 100], [38, 218, 282, 100], [38, 358, 282, 100]], "One volt here stands for a millimetre between the record head and this playback head. At 19 cm a second, 100 mm are half a second. "
       "While a head slides, it runs along with the tape or against it, and the pitch bends: the sound of a hand on the rail.", tries=[("MASS1", 0.1, "the head gets there ten times faster")])
p = heads([(1, 50), (2, 195), (3, 340)], True)
p.zone("Playback curve", "blue", [600, 60], [[85, 20, 340, 135], [85, 165, 340, 135], [85, 310, 340, 135]], CURVE, tries=[("C11", 0.5, "head 1 twice as loud, except in the highest notes")])
p = Page("Repeats", INSPECTOR, level1=[70, 185], level2=[125, 185], level3=[180, 185], low_cut=[395, 185], high_cut=[580, 185], echo=[770, 185], dry=[830, 185], repeats=[70, 330])
p.put("MIX", 120, 120, "b"); names(p, "up", ("o1", 80, 100), ("o2", 120, 100), ("o3", 160, 100)); p.wire("m", (190, 120), (220, 120)); p.put("C2", 240, 120, "t"); p.wire("lc", (260, 120), (350, 120)); p.put("R2", 290, 185, "b"); p.wire("lc", (290, 120), (290, 165));
p.put("BUFFER", 420, 120, "b"); p.wire("lb", (490, 120), (510, 120)); p.put("R3", 580, 120, "b"); p.wire("hc", (650, 120), (730, 120)); p.put("C3", 690, 160); p.wire("hc", (690, 120), (690, 140)); p.ground("C3.1"); p.name("hc", (690, 120), "up")
p.put("OUTPUT", 800, 120, "b"); names(p, "up", ("in", 800, 100)); p.wire("out", (870, 120), (900, 120)); p.name("out", (900, 120), "right"); p.read("out", 875, 105)
for n, x in ((1, 230), (2, 470), (3, 710)):
    p.put(f"TAP{n}", x, 330, "b"); names(p, "left", (f"o{n}", x - 70, 330)); names(p, "right", (f"head{n}", x + 70, 330))
p.zone("Every time round", "amber", [40, 40], [[48, 90, 666, 115]], "What the heads hear goes back to the record head, past two filters. So the first echo is hardly changed, the fifth has been through them five times. Less bass keeps many repeats clear, less treble moves them away. "
       "The tape does its own part each time.", tries=[("C2", 4.0, "fuller repeats"), ("C3", 4.0, "darker repeats")])
p.zone("Single heads", "green", [180, 270], [[158, 305, 144, 50], [398, 305, 144, 50], [638, 305, 144, 50]], "Each head once more by itself, for its own place in the stereo picture, or a filter of its own.")
save("tapeloop")
