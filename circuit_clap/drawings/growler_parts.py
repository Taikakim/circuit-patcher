#!/usr/bin/env python3
"""Lays out the Growler filter on three pages and writes growler_parts.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("growler_parts")

p = Page("Filter", [480, 455, 460, 122], drive=[50, 135], resonance=[45, 385], limiter=[330, 490])
# what U3 adds up at `a`: the wave, the low-pass coming back, and part of the band-pass
p.put("VIN", 100, 70, "b"); p.wire("in", (14, 70), (30, 70)); p.name("in", (14, 70), "up"); p.put("R24", 225, 70, "t"); p.wire("ii", (170, 70), "R24.0")
p.put("R16", 225, 130, "t"); p.name("lp_core", "R16.0", "left"); p.put("R25", 225, 220, "tf")
p.wire("a", "R24.1", (285, 70), (285, 220), "R25.0"); p.wire("a", "R16.1", (285, 130)); p.wire("a", (285, 130), (410, 130)); p.name("a", (390, 130))
p.put("R15", 335, 165); p.wire("a", (335, 130), "R15.0"); p.ground("R15.1")
p.wire("bp_core", (505, 130), (560, 130)); p.name("bp_core", (530, 130)); p.put("R13", 580, 130, "t")
p.wire("b", "R13.1", (725, 130)); p.name("b", (700, 130)); p.put("R14", 640, 165); p.wire("b", (640, 130), "R14.0"); p.ground("R14.1")
p.wire("lp_core", (815, 130), (880, 130)); p.name("lp_core", (880, 130), "right")
# resonance: less of the band-pass comes back as the knob goes up
p.put("RV3", 120, 330); p.wire("0", "RV3.0", (90, 310)); p.ground((90, 310)); p.name("bp_core", "RV3.2", "down")
p.wire("w", "RV3.1", (175, 330), (175, 220), "R25.1"); p.put("RL", 260, 420); p.wire("w", (175, 330), (175, 460), (260, 460), "RL.1")
p.put("DL1", 330, 290, "tf"); p.put("DL2", 330, 340, "t"); p.wire("xd", "RL.0", (260, 290), "DL1.1"); p.wire("xd", (260, 340), "DL2.0")
p.wire("bp_core", "DL1.0", (395, 290), (395, 340), "DL2.1"); p.name("bp_core", (395, 290), "up")
# output
p.put("C6", 520, 340, "t"); p.name("lp_core", "C6.0", "left"); p.wire("o1", "C6.1", (620, 340)); p.put("R20", 580, 375); p.wire("o1", (580, 340), "R20.0"); p.ground("R20.1")
p.put("GO", 690, 340, "b"); p.put("U5", 840, 350); p.wire("og", (760, 340), "U5.0")
p.wire("lp", "U5.1", (795, 360), (795, 395), (885, 395), (885, 350)); p.wire("lp", "U5.2", (905, 350)); p.name("lp", (905, 350), "right")
p.zone("Op-amp U3 goes here", "blue", [415, 58], [[410, 85, 95, 90]],
       "From a to bp_core sits a whole op-amp; the next page opens it up. It has no capacitor around it: its own slowness is the filter.")
p.zone("Op-amp U4 goes here", "violet", [735, 58], [[725, 85, 90, 90]],
       "The same kind of op-amp again, from b to lp_core. Two slow op-amps after each other make 12 dB per octave.",
       tries=[("R13", 2, "less reaches the second op-amp: a lower cutoff")])
p.zone("Resonance", "amber", [16, 252], [[12, 200, 260, 190]],
       "The knob takes away what calms the filter: less of the band-pass comes back through R25, so it rings, and at the end it whistles.")
p.zone("Resonance limiter", "pink", [420, 245], [[245, 255, 170, 220]],
       "The two diodes let the calming signal through once the ringing is louder than about half a volt. The switch puts them in or out.")
p.zone("Output", "green", [560, 285], [[498, 280, 440, 130]],
       "C6 keeps steady voltage away, then the signal is made eleven times larger.",
       tries=[("C6", 0.02, "thinner bass")])
for n, x, y in (("ii", 100, 100), ("w", 180, 270), ("o1", 590, 308), ("og", 765, 308)):
    p.read(n, x, y)

p = Page("Inside the two op-amps", [480, 455, 460, 122], rail=[222, 50])
for u, k, into, out, y in (("U3", 3, "a", "bp_core", 130), ("U4", 4, "b", "lp_core", 360)):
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
       tries=[("U3_c U4_c", 2, "the whole filter an octave lower")])
p.zone("Output pair", "amber", [560, 224], [[655, 60, 285, 145], [655, 290, 285, 145]],
       "It gets weaker along with the set current, and with a low cutoff it can hardly push 47 k: part of the sound, not a fault.")

p = Page("Cutoff control", [480, 455, 460, 122], cutoff=[180, 215], wildness=[180, 425])
p.put("IS", 180, 150, "b"); p.wire("cv", (90, 150), (110, 150)); p.name("cv", (90, 150), "left")
p.wire("is", (250, 150), (430, 150)); p.wire("is", (340, 150), (340, 290), (430, 290)); p.wire("is", (340, 220), (430, 220)); p.name("is", (340, 150))
for ref, node, y in (("IM", "im", 150), ("IQ", "iq", 220), ("W2", "w2", 290)):
    p.put(ref, 500, y, "b"); p.wire(node, (570, y), (610, y)); p.name(node, (610, y), "right")
p.zone("One current sets everything", "violet", [95, 78], [[60, 100, 205, 155]],
       "Knob and control voltage are turned into a tiny current, doubling per volt, for both op-amps at once. It ends at 220 uA, so the filter never opens all the way.")
p.zone("What follows from it", "green", [425, 78], [[420, 100, 240, 215]],
       "The same current also decides how hard each op-amp can push, how smoothly it crosses zero, and how fast its second half is.")
p.read("is", 262, 142)
p.put("WL", 180, 360, "b"); p.wire("wl", (250, 360), (300, 360)); p.name("wl", (300, 360), "right")
p.zone("How soon they give up", "pink", [95, 300], [[60, 315, 250, 160]],
       "How large a wave the input pairs can follow. Turned up, they give up sooner and are slower too, so the cutoff stays and the breaking up begins earlier.")

save("growler_parts")
