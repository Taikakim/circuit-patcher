#!/usr/bin/env python3
"""Lays out the SH-101's oscillator and sub-oscillator on five pages and writes sh101_vco.json next to this file; see page.py."""
from page import Page, save, start

start("sh101_vco")
INSPECTOR = [480, 470, 460, 107]


def down(p, ref, node, x, y, to="0"):
    "a part from the wire at x, y down to ground or another name"
    p.put(ref, x, y + 40); p.wire(node, (x, y), ref + ".0"); p.name(to, ref + ".1", "down")


def box(p, ref, jack, out, x, y, to):
    "a box that makes the machine's voltage, from a jack or a knob"
    p.put(ref, x, y, "b")
    if jack: p.wire(jack, (x - 70, y), (x - 85, y)); p.name(jack, (x - 85, y))
    p.wire(out, (x + 70, y), to)


p = Page("What sets the pitch", INSPECTOR, range=[50, 215], tune=[60, 330], vibrato=[205, 465])
bus = 620
p.put("R104", 430, 80, "t"); box(p, "IC9b", "voct", "kv", 100, 80, "R104.0")
p.wire("ex", "R104.1", (bus, 80)); p.put("VR5", 280, 150, "t"); box(p, "IC11b", None, "rv", 150, 150, "VR5.0"); p.put("R99", 430, 150, "t"); p.wire("r1", "VR5.1", "R99.0"); p.wire("ex", "R99.1", (bus, 150))
p.put("VR9", 130, 330); p.ground("VR9.0"); p.name("r5", "VR9.2", "down"); p.put("R90", 240, 330, "t"); p.wire("tw", "VR9.1", "R90.0"); p.wire("em", "R90.1", (330, 330))
box(p, "LFO", "lfo", "lv", 100, 420, (280, 420)); p.name("lv", (200, 420)); p.put("VR11", 280, 440); p.wire("lv", (280, 420), "VR11.0"); p.name("r5", "VR11.2", "down"); p.put("R91", 370, 440, "t"); p.wire("mw", "VR11.1", "R91.0"); p.wire("em", "R91.1", (410, 440), (410, 330))
p.wire("em", (330, 330), (450, 330)); p.put("IC12b", 480, 340, "u"); p.wire("r5", "IC12b.0", (440, 350), (440, 375)); p.name("r5", (440, 375), "down"); p.put("R89", 480, 270, "t"); p.put("C35", 480, 220, "t"); p.wire("em", (430, 330), (430, 220), "C35.0"); p.wire("em", (430, 270), "R89.0")
p.wire("eo", "C35.1", (530, 220), (530, 340)); p.wire("eo", "R89.1", (530, 270)); p.wire("eo", "IC12b.2", (530, 340)); p.put("R103", 580, 340, "t"); p.wire("eo", (530, 340), "R103.0"); p.wire("ex", "R103.1", (bus, 340)); p.read("eo", 540, 365)
p.wire("ex", (bus, 60), (bus, 420)); p.name("ex", (bus, 60)); p.put("R108", 680, 240, "tf"); p.wire("ex", (bus, 240), "R108.1"); p.put("VR7", 750, 200); p.put("VR7b", 750, 280); p.wire("tn", "VR7.1", "VR7b.0"); p.wire("tn", "R108.0", (750, 240)); p.ground("VR7.0"); p.name("v5n", "VR7b.1", "down")
p.wire("ex", (bus, 420), (680, 420)); p.put("R107", 700, 420, "t"); p.wire("c44", "R107.1", (750, 420)); p.put("C44", 770, 420, "t"); p.wire("c44", (750, 420), "C44.0"); p.ground("C44.1")
p.zone("Everything that moves the pitch", "amber", [660, 60], [[600, 45, 40, 390]], "Keys, octave switch, tuning and vibrato meet on this wire, each as a current, and simply add up.", tries=[("R104", 2, "the keys move the pitch half as far"), ("R90", 0.2, "the tuning knob reaches five times as far")])
p.zone("Turned upside down", "violet", [240, 215], [[395, 205, 150, 185]], "Vibrato and tuning pass an amplifier that turns them over. So a rising voltage at \"lfo\" lowers the pitch, as in the machine.")

p = Page("Oscillator chip", INSPECTOR)
p.put("IC13", 480, 250)
p.name("ex", "IC13.14", "left"); p.name("v15", "IC13.15"); p.name("pw", "IC13.4", "right"); p.name("hf", "IC13.6", "right"); p.name("pq", "IC13.3", "right"); p.name("w1", "IC13.7", "right"); p.name("tri", "IC13.9", "right")
p.put("C38", 380, 90, "tf"); p.wire("hs", "IC13.5", (450, 90), "C38.0"); p.ground("C38.1"); p.put("C42", 600, 90, "t"); p.wire("ss", "IC13.8", (510, 90), "C42.0"); p.ground("C42.1")
p.put("R101", 260, 190, "t"); p.name("v15", "R101.0", "left"); p.wire("li", "R101.1", "IC13.12"); p.put("R105", 330, 140, "u"); p.wire("li", (330, 190), "R105.0"); p.put("C43", 270, 120, "tf"); p.wire("c43", "R105.1", "C43.0"); p.ground("C43.1")
p.put("R106", 210, 250, "tf"); p.wire("mu", "IC13.13", "R106.0"); p.put("VR6", 130, 250, "tf"); p.wire("mt", "R106.1", "VR6.0"); p.ground("VR6.1"); p.read("mu", 330, 238)
p.put("R98", 290, 280, "tf"); p.wire("p1", "IC13.0", "R98.0"); p.put("R97", 290, 330, "tf"); p.wire("p2", "IC13.1", (400, 310), (400, 330), "R97.0"); p.wire("v5n", "R98.1", (240, 280), (240, 330)); p.wire("v5n", "R97.1", (240, 330)); p.wire("v5n", (240, 330), (240, 380), (510, 380), "IC13.2"); p.name("v5n", (300, 380), "down")
p.put("C41", 450, 420); p.wire("ct", "IC13.10", "C41.0"); p.ground("C41.1", "IC13.11")
p.put("R99b", 700, 380); p.name("hf", "R99b.0"); p.ground("R99b.1"); p.put("R100", 780, 380); p.name("hf", "R100.0"); p.name("ex", "R100.1", "down")
for ref, node, y in (("IC1b", "v15", 80), ("TR3", "vpp", 130), ("IC2a", "r5", 180), ("IC2b", "v5n", 230)):
    p.put(ref, 800, y, "b"); p.wire(node, (870, y), (885, y)); p.name(node, (885, y), "right")
p.zone("18 thousandths of a volt per octave", "violet", [40, 200], [[105, 230, 130, 40]], "The chip makes this voltage from the added currents. The trimmer sets it so that twelve keys are exactly one octave.", tries=[("R106", 1.1, "twelve keys become thirteen semitones: out of tune")])
p.zone("Fills and empties", "blue", [40, 440], [[425, 395, 50, 50]], "The current that belongs to the pitch fills this capacitor up to 5 volts and empties it again: a triangle. The chip makes sawtooth and pulse out of it.", tries=[("C41", 2, "an octave lower")])
p.zone("The highest notes", "green", [645, 300], [[675, 345, 140, 70]], "High notes come out a little flat, because the chip needs a moment to turn round. A bit of the current comes back here and makes up for it.")

p = Page("Pulse width", INSPECTOR, width=[620, 260], width_from=[470, 335])
p.put("R176", 180, 80, "t"); p.name("lv", "R176.0", "left"); p.wire("sl", "R176.1", (400, 80)); p.put("R177", 180, 140, "t"); p.name("vpp", "R177.0", "left"); p.wire("sl", "R177.1", (300, 140), (300, 80))
p.put("R178", 180, 210, "t"); p.name("vpp", "R178.0", "left"); p.wire("sm", "R178.1", (400, 210)); p.put("R190", 260, 280, "t"); box(p, "ENV", "env", "ev", 100, 280, "R190.0"); p.wire("se", "R190.1", (400, 280))
for k, (n, y) in enumerate((("sl", 80), ("sm", 210), ("se", 280))): p.put(f"S4_{k + 1}", 420, y, "t"); p.wire(n, (400, y), f"S4_{k + 1}.0"); p.wire("pt", f"S4_{k + 1}.1", (480, y))
p.wire("pt", (480, 80), (480, 280)); p.put("VR12", 560, 190); p.wire("pt", (480, 170), "VR12.0"); p.name("r5", "VR12.2", "down"); p.put("TR25", 640, 190); p.wire("pp", "VR12.1", "TR25.1"); p.name("vpp", "TR25.0"); p.put("R96", 720, 210, "t"); p.wire("pe", "TR25.2", "R96.0")
p.wire("pw", "R96.1", (880, 210)); p.name("pw", (880, 210), "right"); p.put("R94", 780, 270); p.wire("pw", (780, 210), "R94.0"); p.put("VR4", 780, 350); p.wire("p4", "R94.1", "VR4.0"); p.ground("VR4.1"); down(p, "C37", "pw", 840, 210); p.read("pw", 890, 190)
p.zone("Who moves it", "amber", [100, 350], [[395, 60, 50, 235]], "The slow oscillator, your hand, or the envelope. The slider then sets how far. Fully down the pulse is a square, whoever moves it.")
p.zone("Half of it", "green", [560, 110], [[695, 190, 110, 185]], "The trimmer makes the width exactly 50 % with the slider down.", tries=[("R94", 0.8, "the pulse stays wider: no exact square, and fully up it no longer closes to a needle")])

p = Page("Pulse and sawtooth", INSPECTOR)
p.put("R95", 180, 180, "t"); p.name("pq", "R95.0", "left"); p.put("TR24", 320, 180); p.wire("pb", "R95.1", "TR24.1"); down(p, "R93", "pb", 250, 180); p.ground("TR24.2"); p.put("R92", 330, 90); p.name("vpp", "R92.0"); p.wire("w2", "R92.1", "TR24.0"); p.wire("w2", (330, 140), (630, 140)); p.put("VR13", 480, 180); p.wire("w2", (480, 140), "VR13.0"); p.name("r5", "VR13.1", "down")
p.put("OUT_pulse", 700, 140, "b"); p.wire("pulse", (770, 140), (850, 140)); p.name("pulse", (850, 140), "right"); p.name("w2", (560, 140))
p.wire("w1", (160, 330), (630, 330)); p.name("w1", (160, 330), "left"); down(p, "VR14", "w1", 480, 330, "r5"); p.put("OUT_saw", 700, 330, "b"); p.wire("saw", (770, 330), (850, 330)); p.name("saw", (850, 330), "right"); p.read("w1", 560, 350)
p.zone("Turns it over", "pink", [120, 45], [[225, 65, 125, 195]], "The chip's pulse only switches this transistor. What you hear is the resistor pulling up whenever the transistor lets go, so the edges upwards come from here.", tries=[("R92", 2, "the pulse a sixth smaller: its upper end comes down")])

p = Page("Sub-oscillator", INSPECTOR, sub_wave=[650, 420])
p.put("R179", 110, 180, "t"); p.name("w1", "R179.0", "left"); p.put("TR41", 230, 180); p.wire("sb", "R179.1", "TR41.1"); down(p, "R180", "sb", 165, 180); p.ground("TR41.2"); p.put("R183", 240, 90); p.name("vpp", "R183.0"); p.wire("ck", "R183.1", "TR41.0"); p.put("IC17", 390, 140); p.wire("ck", (240, 140), "IC17.0"); p.name("vpp", "IC17.3"); p.ground("IC17.4")
p.put("R181", 500, 120, "t"); p.wire("q1", "IC17.1", "R181.0"); p.put("R182", 500, 280, "t"); p.wire("q2", "IC17.2", (470, 160), (470, 280), "R182.0"); p.wire("u1", "R181.1", (700, 120)); p.wire("u2", "R182.1", (700, 280)); p.put("D38", 600, 160); p.put("D39", 600, 240, "u"); p.wire("u1", (600, 120), "D38.0"); p.wire("u2", (600, 280), "D39.0"); p.wire("u3", "D38.1", "D39.1"); p.wire("u3", (600, 200), (700, 200))
for k, y in ((1, 120), (3, 200), (2, 280)): p.put(f"S5_{k}", 720, y, "t"); p.wire("w3", f"S5_{k}.1", (780, y))
p.wire("w3", (780, 120), (780, 390)); p.put("VR15", 860, 240); p.wire("w3", (780, 220), "VR15.0"); p.name("r5", "VR15.1", "down"); p.put("OUT_sub", 780, 410, "b"); p.wire("sub", (850, 410), (880, 410)); p.name("sub", (880, 410), "right"); p.read("w3", 795, 150)
p.zone("Every second time", "blue", [300, 330], [[325, 95, 130, 90]], "Whenever the sawtooth falls back, the first half of this chip changes over: a square one octave down. That one drives the second half, two octaves down. So they are always in tune.")
p.zone("The wide pulse", "green", [380, 390], [[575, 140, 50, 120]], "Two diodes pass on whichever of the two squares is up. Up three quarters of the time, down one quarter: two octaves down, but thinner and brighter than the square.")
p.zone("Listens to the sawtooth", "pink", [60, 330], [[95, 160, 160, 100]], "The transistor conducts while the sawtooth is above some 4.6 volts. When the wave falls back, it lets go, and that edge counts.")
save("sh101_vco")
