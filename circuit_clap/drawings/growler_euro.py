#!/usr/bin/env python3
"""Lays out the Eurorack Growler filter on four pages and writes growler_euro.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("growler_euro")

p = Page("Filter", [480, 455, 460, 122], level=[62, 175], resonance=[175, 415])
# input: level knob and buffer
p.put("C1", 60, 70, "t"); p.wire("in", (14, 70), "C1.0"); p.name("in", (14, 70), "up"); p.put("R11", 130, 110); p.wire("j", "C1.1", (130, 70), "R11.0"); p.ground("R11.2")
p.put("R12", 210, 110, "t"); p.wire("jw", "R11.1", "R12.0"); p.put("DA1D", 300, 120); p.wire("p", "R12.1", "DA1D.0")
p.wire("u", "DA1D.1", (255, 130), (255, 165), (345, 165), (345, 120)); p.put("R24", 410, 120, "t"); p.wire("u", "DA1D.2", "R24.0")
# what DA3 adds up at `a`: the wave, the low-pass coming back, and part of the band-pass
p.put("R26", 410, 180, "t"); p.name("lp_core", "R26.0", "left"); p.put("R25", 410, 270, "tf")
p.wire("a", "R24.1", (470, 120), (470, 270), "R25.0"); p.wire("a", "R26.1", (470, 180)); p.wire("a", (470, 180), (585, 180)); p.name("a", (555, 180))
p.put("R27", 515, 215); p.wire("a", (515, 180), "R27.0"); p.ground("R27.1")
p.wire("bp_core", (680, 180), (735, 180)); p.name("bp_core", (705, 180)); p.put("R30", 755, 180, "t")
p.wire("b", "R30.1", (855, 180)); p.name("b", (835, 180)); p.put("R31", 805, 215); p.wire("b", (805, 180), "R31.0"); p.ground("R31.1")
p.wire("lp_core", (925, 180), (945, 180)); p.name("lp_core", (935, 180))
# resonance: less of the band-pass comes back as the knob goes up
p.put("R29", 250, 360); p.wire("0", "R29.0", (220, 340)); p.ground((220, 340)); p.name("bp_core", "R29.2", "down"); p.wire("w", "R29.1", (330, 360), (330, 270), "R25.1")
p.zone("Input", "green", [20, 35], [[12, 48, 345, 160]],
       "The level knob and a buffer. A loud oscillator at full level is what makes this filter growl.")
p.zone("Op-amp DA3 goes here", "blue", [560, 108], [[585, 135, 95, 90]],
       "From a to bp_core sits a whole op-amp; another page opens it up. It has no capacitor around it: its own slowness is the filter.")
p.zone("Op-amp DA4 goes here", "violet", [770, 108], [[855, 135, 70, 90]],
       "The same kind of op-amp again, from b to lp_core. Two slow op-amps after each other make 12 dB per octave.",
       tries=[("R30", 2, "less reaches the second op-amp: a lower cutoff")])
p.zone("Resonance", "amber", [150, 292], [[140, 305, 215, 160], [370, 235, 80, 65]],
       "The knob takes away what calms the filter: less of the band-pass comes back through R25, so it rings, and at the end it whistles. R25 is larger here than in other versions, so it is never quite calm.")
for n, x, y in (("u", 270, 182), ("w", 335, 320)):
    p.read(n, x, y)

p = Page("Output", [480, 455, 460, 122], mode=[230, 205])
for ref, r, sw, core, o, y in (("C12", "R34", "SW1a", "lp_core", "o1", 110), ("C11", "R33", "SW1b", "bp_core", "o2", 290)):
    p.put(ref, 130, y, "t"); p.name(core, f"{ref}.0", "left"); p.put(r, 210, y + 35); p.put(sw, 310, y, "t"); p.wire(o, f"{ref}.1", f"{sw}.0"); p.wire(o, (210, y), f"{r}.0"); p.ground(f"{r}.1")
    p.read(o, 160, y - 8)
p.wire("sel", "SW1a.1", (380, 110), (380, 290), "SW1b.1"); p.put("R35", 440, 190, "t"); p.wire("sel", (380, 190), "R35.0")
p.put("DA1B", 570, 200, "u"); p.wire("m", "R35.1", "DA1B.1"); p.wire("0", "DA1B.0", (520, 210), (520, 235)); p.ground((520, 235))
p.put("R37", 570, 110, "t"); p.wire("m", (500, 190), (500, 110), "R37.0"); p.wire("q", "R37.1", (640, 110), (640, 200), "DA1B.2")
p.put("C13", 710, 200, "t"); p.wire("q", (640, 200), "C13.0"); p.wire("out", "C13.1", (860, 200)); p.put("R38", 790, 235); p.wire("out", (790, 200), "R38.0"); p.ground("R38.1"); p.name("out", (860, 200), "right")
p.zone("Which output", "amber", [90, 50], [[95, 65, 300, 300]],
       "The switch picks the low-pass or the band-pass. The large capacitors keep steady voltage away.",
       tries=[("C12", 0.005, "thinner bass")])
p.zone("Output stage", "green", [430, 50], [[410, 65, 470, 200]],
       "It turns the wave upside down and leaves its size alone, so you hear the two slow op-amps themselves, up to their supplies.")
p.read("q", 650, 222)

p = Page("Inside the two op-amps", [480, 455, 460, 122], rail=[222, 50])
for u, k, into, out, y in (("DA3", 3, "a", "bp_core", 130), ("DA4", 4, "b", "lp_core", 360)):
    n, m = f"n{k}", f"m{k}"
    p.put(f"{u}_in", 100, y, "b")
    for node, x in ((into, 70), ("wl", 100), ("is", 130)):
        p.wire(node, (x, y - 20), (x, y - 40)); p.name(node, (x, y - 40))
    p.wire(n, (170, y), (430, y)); p.put(f"{u}_c", 215, y + 40); p.wire(n, (215, y), f"{u}_c.0"); p.ground(f"{u}_c.1")
    p.put(f"{u}_clip", 340, y - 70, "b"); p.wire(n, (300, y - 50), (300, y)); p.put(f"{u}_r", 350, y + 60, "b"); p.wire(n, (320, y + 40), (320, y))
    p.wire("is", (420, y + 60), (440, y + 60)); p.name("is", (440, y + 60), "right")
    p.put(f"{u}_p", 500, y, "b"); p.wire("w2", (500, y - 20), (500, y - 40)); p.name("w2", (500, y - 40))
    p.wire(m, (570, y), (670, y)); p.put(f"{u}_cp", 620, y + 40); p.wire(m, (620, y), f"{u}_cp.0"); p.ground(f"{u}_cp.1")
    p.put(f"{u}_out", 740, y, "b")
    for node, x in (("im", 710), ("iq", 770)):
        p.wire(node, (x, y - 20), (x, y - 40)); p.name(node, (x, y - 40))
    p.wire(out, (810, y), (890, y)); p.name(out, (890, y), "right"); p.put(f"{u}_co", 850, y + 40); p.wire(out, (850, y), f"{u}_co.0"); p.ground(f"{u}_co.1")
    p.read(n, 225, y - 8); p.read(m, 580, y - 8); p.read(out, 820, y - 8)
p.zone("The slow part", "blue", [20, 224], [[15, 60, 445, 155], [15, 290, 445, 155]],
       "The input pair charges a 16.5 pF capacitor with at most the current you set. A small current charges it slowly: a low cutoff. A loud wave asks for more than there is, and that is the growl.",
       tries=[("DA3_c DA4_c", 2, "the whole filter an octave lower")])
p.zone("Output pair", "amber", [560, 224], [[655, 60, 285, 145], [655, 290, 285, 145]],
       "It gets weaker along with the set current, and with a low cutoff it can hardly push 47 k: part of the sound, not a fault.")

p = Page("Cutoff control", [480, 455, 460, 122], cutoff=[180, 215], wildness=[180, 425])
p.put("IS", 180, 150, "b"); p.wire("cv", (90, 150), (110, 150)); p.name("cv", (90, 150), "left")
p.wire("is", (250, 150), (430, 150)); p.wire("is", (340, 150), (340, 290), (430, 290)); p.wire("is", (340, 220), (430, 220)); p.name("is", (340, 150))
for ref, node, y in (("IM", "im", 150), ("IQ", "iq", 220), ("W2", "w2", 290)):
    p.put(ref, 500, y, "b"); p.wire(node, (570, y), (610, y)); p.name(node, (610, y), "right")
p.zone("One current sets everything", "violet", [95, 78], [[60, 100, 205, 155]],
       "Knob and control voltage are turned into a tiny current, doubling per volt, for both op-amps at once. It ends at 108 uA, so the filter never opens all the way.")
p.zone("What follows from it", "green", [425, 78], [[420, 100, 240, 215]],
       "The same current also decides how hard each op-amp can push, how smoothly it crosses zero, and how fast its second half is.")
p.read("is", 262, 142)
p.put("WL", 180, 360, "b"); p.wire("wl", (250, 360), (300, 360)); p.name("wl", (300, 360), "right")
p.zone("How soon they give up", "pink", [95, 300], [[60, 315, 250, 160]],
       "How large a wave the input pairs can follow. Turned up, they give up sooner and are slower too, so the cutoff stays and the breaking up begins earlier.")

save("growler_euro")
