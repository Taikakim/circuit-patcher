#!/usr/bin/env python3
"""Lays out the Jupiter-8's mixer, high-pass, filter and volume on eight pages and writes jp8_vcf.json next to this file; see page.py."""
from page import Page, save, start

start("jp8_vcf")
INSPECTOR = [480, 470, 460, 107]


def amp(p, ic, x, y, ctl, tr, e, cv, r, vr, box, bx):
    """A controlled amplifier at x, y with its supplies, and below it what sets its current: box, trimmer, resistor, transistor"""
    p.put(ic, x, y); p.name("vp15", ic + ".4"); p.name("vn15", ic + ".5", "down"); p.put(tr, x, y + 80); p.wire(ctl, ic + ".3", tr + ".0"); p.ground(tr + ".1")
    w = y + 125; p.put(r, x - 50, w, "t"); p.wire(e, tr + ".2", (x + 10, w), r + ".1"); p.put(vr, x - 130, w, "t"); p.wire(cv + "t", vr + ".1", r + ".0"); p.put(box, bx, w, "b"); p.wire(cv, (bx + 70, w), vr + ".0")


def down(p, ref, node, x, y):
    "a resistor or capacitor from the wire at x, y to ground"
    p.put(ref, x, y + 40); p.wire(node, (x, y), ref + ".0"); p.ground(ref + ".1")


p = Page("Mixer", INSPECTOR, mix=[90, 275])
for n, y, src, ra, rb, rc, ic, tr, r, vr, box in ((1, 90, "SRC1", "R36", "R37", "R38", "IC8", "TR5", "R43", "VR13", "IC2a"), (2, 330, "SRC2", "R85", "R91", "R90", "IC15", "TR12", "R92", "VR15", "IC2b")):
    p.put(src, 100, y + 10, "b"); p.wire(f"in{n}", (30, y + 10), (15, y + 10)); p.name(f"in{n}", (15, y + 10)); p.put(ra, 210, y + 10, "t"); p.wire(f"w{n}", (170, y + 10), ra + ".0"); p.wire(f"a{n}", ra + ".1", (300, y + 10)); down(p, rb, f"a{n}", 255, y + 10)
    p.put(rc, 240, y - 40, "tf"); p.wire(f"b{n}", rc + ".0", (280, y - 40), (280, y - 10), (300, y - 10)); p.ground(rc + ".1")
    amp(p, ic, 330, y, f"c{n}", tr, f"e{n}", f"m{n}", r, vr, box, 90); p.wire("ms", (360, y), (470, y))
p.wire("ms", (470, 90), (470, 330)); p.wire("ms", (470, 190), (610, 190)); p.put("IC24", 640, 200, "u"); p.ground("IC24.0"); p.put("R130", 640, 130, "t"); p.put("C43", 640, 80, "t")
p.wire("ms", (570, 190), (570, 80), (620, 80)); p.wire("ms", (570, 130), (620, 130)); p.wire("mo", (660, 80), (710, 80), (710, 200)); p.wire("mo", (660, 130), (710, 130)); p.wire("mo", (670, 200), (760, 200)); p.name("mo", (760, 200), "right"); p.read("mo", 720, 225)
p.zone("Bends the wave", "pink", [390, 20], [[190, 35, 180, 110]], "The oscillators give 0 to 10 V, never below zero. This amplifier flattens the upper part of the wave more than the lower, which adds even overtones.",
       tries=[("R36", 4, "a third of the level: quieter, and the wave stays straight")])
p.zone("How loud", "amber", [390, 420], [[165, 135, 190, 95], [165, 375, 190, 95]], "The knob makes a voltage, resistor and transistor turn it into a current, and the current sets how much the amplifier amplifies. The whole machine works like this.")

p = Page("High-pass", INSPECTOR, hpf=[100, 265])
p.put("IC26", 330, 200); p.name("vp15", "IC26.4"); p.name("vn15", "IC26.5", "down"); p.put("R143", 200, 190, "tf"); p.wire("hp", "R143.0", (300, 190)); p.ground("R143.1"); p.wire("hm", (260, 100), (260, 230)); p.wire("hm", (260, 210), (300, 210)); p.put("R142", 260, 250); p.ground("R142.1")
p.wire("hg", (360, 200), (530, 200)); p.put("C45", 420, 290, "u"); p.wire("hg", (420, 200), (420, 270)); p.name("mo", "C45.0", "down"); p.put("TR19", 600, 200, "b"); p.wire("vp15", (600, 180), (600, 160)); p.name("vp15", (600, 160)); p.wire("hs", (600, 220), (600, 310)); p.put("R144", 600, 330); p.name("vn15", "R144.1", "down")
p.wire("hs", (600, 260), (760, 260)); p.name("hs", (760, 260), "right"); p.wire("hs", (710, 260), (710, 100), (470, 100)); p.put("R141", 450, 100, "tf"); p.wire("hm", (260, 100), (430, 100))
p.put("TR18", 330, 280); p.wire("hc", "IC26.3", "TR18.0"); p.ground("TR18.1"); p.wire("he", "TR18.2", (340, 345)); p.put("R140", 280, 325, "t"); p.wire("he", (300, 325), (340, 325)); p.put("CV_HPF", 130, 325, "b"); p.wire("hv", (200, 325), (260, 325)); p.put("R132", 340, 365, "u"); p.name("vp15", "R132.0", "down")
for ref, node, y in (("PS1", "vp15", 340), ("PS2", "vn15", 400)):
    p.put(ref, 800, y, "b"); p.wire(node, (870, y), (885, y)); p.name(node, (885, y), "right")
p.zone("Takes the lows away", "blue", [350, 420], [[395, 180, 50, 155], [165, 165, 200, 70]], "Fast changes pass the capacitor, slow ones the amplifier pulls back to zero. The more current it gets, the higher the lows it still catches.", tries=[("C45", 2, "the edge an octave lower: more bass comes through")])
p.zone("Follower", "green", [640, 60], [[525, 150, 150, 95]], "A transistor that only copies the voltage, so that what follows does not load the capacitor.")

IN = {1: ("R145", "hs"), 2: ("R147", "o1"), 3: ("R150", "o2"), 4: ("R153", "o3")}
def stage(p, n, y, rg, rf, c):
    r, node = IN[n]; p.put(r, 130, y, "t"); p.name(node, r + ".0", "left"); p.wire(f"i{n}", r + ".1", (330, y)); down(p, rg, f"i{n}", 210, y); p.put(f"IC27_g{n}", 400, y, "b"); p.wire("ica", (400, y + 20), (400, y + 40)); p.name("ica", (400, y + 40), "down")
    p.wire(f"s{n}", (470, y), (580, y)); down(p, c, f"s{n}", 525, y); p.put(f"IC27_b{n}", 650, y, "b"); p.wire(f"o{n}", (720, y), (820, y)); p.name(f"o{n}", (820, y), "right")
    p.put(rf, 500, y - 65, "t"); p.wire(f"i{n}", (270, y), (270, y - 65), (480, y - 65)); p.wire(f"o{n}", (520, y - 65), (770, y - 65), (770, y)); p.read(f"i{n}", 285, y + 22); p.read(f"o{n}", 780, y + 22)
    if n == 1: p.name("i1", (175, y))
p = Page("Stages 1 and 2", INSPECTOR)
stage(p, 1, 130, "R139", "R146", "C47"); stage(p, 2, 350, "R148", "R149", "C48")
p.zone("Made very small", "pink", [70, 235], [[190, 115, 45, 95]], "68 kiloohm against 560 ohm: only a hundredth of the sound reaches the amplifier in the chip, because it distorts above a few hundredths of a volt.", tries=[("R139 R148 R155 R152", 3, "more of the sound gets in: the cutoff rises by more than an octave, and it gets rough")])
p.zone("One stage", "blue", [560, 235], [[315, 105, 415, 105]], "The chip fills the capacitor until output and input agree. How fast is what the cutoff sets. Four of these in a row give 24 dB per octave.", tries=[("C47 C48 C50 C49", 2, "the whole filter an octave lower")])
p = Page("Stages 3 and 4", INSPECTOR)
stage(p, 3, 130, "R155", "R154", "C50"); stage(p, 4, 350, "R152", "R151", "C49")
p.zone("Two ways out", "green", [560, 235], [[60, 100, 95, 50], [760, 330, 90, 55]], "After two stages the sound has lost 12 dB per octave, after four 24. The switch \"slope\" picks one of the two for the output; the resonance always runs around all four.")

p = Page("Resonance", INSPECTOR, resonance=[160, 325])
for y, node, c, r in ((90, "hs", "C46", "R137"), (210, "o4", "C44", "R135")):
    p.put(c, 90, y, "t"); p.name(node, c + ".0", "left"); p.put(r, 180, y, "t")
p.wire("k1", "C46.1", "R137.0"); p.wire("q1", "C44.1", "R135.0"); p.wire("k2", "R137.1", (290, 90)); down(p, "R138", "k2", 240, 90); p.put("R136", 310, 90, "t"); p.wire("qp", "R136.1", (430, 90), (430, 190), (490, 190)); down(p, "R134", "qp", 380, 90)
p.wire("qm", "R135.1", (490, 210)); down(p, "R133", "qm", 300, 210); amp(p, "IC25", 520, 200, "qc", "TR17", "qe", "qv", "R131", "VR14", "CV_RES", 260); p.wire("i1", (550, 200), (640, 200)); p.name("i1", (640, 200), "right")
p.zone("The way back", "pink", [60, 415], [[60, 185, 345, 90]], "The sound after four stages goes back to the first one, upside down. Around the cutoff it arrives in step and lifts it. The trimmer stops just short of whistling.", tries=[("R135", 0.7, "more comes back: now it whistles by itself")])
p.zone("Gives back bass", "green", [560, 60], [[60, 65, 355, 95]], "What comes back also cancels the lows. A little of the sound from before the filter is added here to make up for part of that.", tries=[("R137", 4, "without its help: the bass a quarter weaker at full resonance")])

p = Page("Cutoff", INSPECTOR, cutoff=[100, 50])
p.put("CV_CUT", 100, 100, "b"); p.put("VR19", 220, 100, "t"); p.put("R184", 310, 100, "t"); p.wire("fv", (170, 100), "VR19.0"); p.wire("fv1", "VR19.1", "R184.0"); p.put("R180", 310, 160, "tf"); p.name("vn15", "R180.1", "left"); p.put("VR20", 100, 220, "b"); p.put("R185", 310, 220, "t"); p.wire("VR20w", (170, 220), "R185.0")
for y in (100, 160, 220): p.wire("fs", (330, y), (400, y))
p.wire("fs", (400, 100), (400, 280)); p.name("fs", (400, 280), "down"); p.wire("fs", (400, 170), (510, 170)); p.put("IC33", 540, 180, "u"); p.ground("IC33.0"); p.put("R181", 540, 110, "t"); p.wire("fs", (460, 170), (460, 110), (520, 110)); p.wire("fo", (560, 110), (600, 110), (600, 180)); p.put("R157", 660, 180, "t"); p.wire("fo", (570, 180), "R157.0")
p.wire("fc", "R157.1", (750, 180)); down(p, "R156", "fc", 715, 180); p.put("IC27_ic", 820, 180, "b"); p.wire("ica", (820, 200), (820, 230)); p.name("ica", (820, 230), "down"); p.read("fo", 560, 212); p.read("fc", 640, 262)
p.zone("Everything that moves the cutoff", "amber", [160, 310], [[285, 78, 130, 165]], "Knob, trimmer, keys and envelope all meet on this wire, each as a current. They simply add up.")
p.zone("18 thousandths of a volt", "violet", [610, 300], [[635, 155, 110, 115]], "One octave at the chip's pin. The lower resistor is a special one that grows warm with the chip, so the tuning stays.", tries=[("R157", 2, "knob, keys and envelope move the cutoff half as far")])

p = Page("Keys and envelope", INSPECTOR, follow=[150, 225], env_mod=[150, 390])
p.put("R168", 180, 90, "t"); p.name("voct", "R168.0", "left"); p.wire("kp", "R168.1", (490, 90)); down(p, "R176", "kp", 280, 90); p.wire("km", (490, 110), (440, 110)); down(p, "R173", "km", 440, 110); amp(p, "IC31", 520, 100, "kc", "TR22", "ke", "kv", "R167", "VR16", "CV_KF", 260)
p.put("ENV1", 100, 310, "b"); p.wire("env", (30, 310), (15, 310)); p.name("env", (15, 310)); p.put("R178", 220, 310, "t"); p.wire("ev", (170, 310), "R178.0"); p.wire("ep", "R178.1", (490, 310)); down(p, "R177", "ep", 290, 310); down(p, "R175", "ep", 360, 310); p.wire("em", (490, 330), (440, 330)); down(p, "R174", "em", 440, 330); amp(p, "IC32", 520, 320, "ec", "TR23", "ee", "dv", "R182", "VR21", "CV_ENV", 260)
for y in (100, 320): p.wire("fs", (550, y), (660, y))
p.wire("fs", (660, 100), (660, 320)); p.wire("fs", (660, 210), (720, 210)); p.name("fs", (720, 210), "right")
p.zone("Bends the envelope a little", "pink", [690, 260], [[200, 285, 370, 85]], "The envelope is large for this amplifier, so its upper part gets flattened a little: with half the envelope the filter is already 54 % of the way open.", tries=[("R178", 3, "a smaller envelope: a straight line, but the filter opens only a third as far")])
p.zone("Keyboard", "blue", [690, 60], [[155, 65, 415, 80]], "One volt per octave comes in, and the slider decides how much of it the filter hears.", tries=[("R168", 2, "the keys move the cutoff half as far")])

p = Page("Volume", INSPECTOR, slope=[30, 120], level=[90, 335])
for y, node, sw, c, r, i in ((70, "o4", "TR21", "C52", "R161", "4"), (170, "o2", "TR20", "C51", "R160", "2")):
    p.put(sw, 90, y, "t"); p.name(node, sw + ".0", "left"); p.put(c, 170, y, "t"); p.put(r, 250, y, "t"); p.wire("x" + i, sw + ".1", c + ".0"); p.wire("y" + i, c + ".1", r + ".0"); p.wire("vam", r + ".1", (320, y))
p.wire("vam", (320, 70), (320, 210), (450, 210)); down(p, "R162", "vam", 360, 210); p.put("IC28", 480, 200); p.name("vp15", "IC28.4"); p.name("vn15", "IC28.5", "down"); p.put("R163", 400, 150, "u"); p.wire("vap", (450, 190), (400, 190), (400, 170)); p.wire("0", (400, 130), (430, 130)); p.ground((430, 130))
p.wire("va", (510, 200), (610, 200)); p.put("IC29", 640, 210, "u"); p.ground("IC29.0"); p.put("R165", 640, 140, "t"); p.put("C53", 640, 90, "t"); p.wire("va", (570, 200), (570, 90), (620, 90)); p.wire("va", (570, 140), (620, 140)); p.wire("vo", (660, 90), (700, 90), (700, 210)); p.wire("vo", (660, 140), (700, 140)); p.put("R166", 760, 210, "t"); p.wire("vo", (670, 210), "R166.0")
p.wire("out", "R166.1", (860, 210)); p.name("out", (860, 210), "right"); down(p, "R_load", "out", 820, 210)
p.put("TR30", 480, 280); p.wire("vc", "IC28.3", "TR30.0"); p.ground("TR30.1"); p.put("IC34", 330, 400); p.name("vp15", "IC34.4"); p.name("vn15", "IC34.5", "down"); p.wire("lx", "TR30.2", (490, 400), (360, 400)); p.put("IC12", 90, 390, "b"); p.put("R188", 200, 390, "t"); p.wire("lv", (160, 390), "R188.0"); p.wire("lp", "R188.1", (300, 390))
p.put("R187", 250, 350, "u"); p.wire("lp", (250, 390), "R187.0"); p.wire("0", (250, 330), (275, 330)); p.ground((275, 330)); p.wire("lm", (300, 410), (270, 410), (270, 430)); p.put("R186", 270, 450); p.ground("R186.1")
p.put("TR25", 330, 480); p.wire("lc", "IC34.3", "TR25.0"); p.ground("TR25.1"); p.put("R189", 280, 540, "t"); p.wire("ae", "TR25.2", (340, 540), "R189.1"); p.put("VR18", 210, 540, "t"); p.wire("avt", "VR18.1", "R189.0"); p.put("ENV2", 90, 500, "b"); p.wire("amp", (20, 500), (12, 500)); p.name("amp", (12, 500), "up"); p.wire("av", (160, 500), (175, 500), (175, 540), "VR18.0")
p.zone("Envelope times level", "amber", [505, 330], [[175, 325, 185, 240]], "One amplifier multiplies the envelope with the level knob, and its current drives the next one, which holds the sound.", tries=[("R189 VR18", 2, "half the current: half as loud")])
p.zone("The volume itself", "blue", [715, 60], [[375, 120, 145, 150], [560, 70, 150, 165]], "The current from below sets how much of the sound comes through; the second amplifier turns it back into a voltage.", tries=[("R165", 2, "twice as loud")])
save("jp8_vcf")
