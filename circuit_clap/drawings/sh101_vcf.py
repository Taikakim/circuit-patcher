#!/usr/bin/env python3
"""Lays out the SH-101's mixer, filter and volume, and the Nova mod's filter FM, on seven pages and writes sh101_vcf.json next to this file; see page.py."""
from page import Page, save, start

start("sh101_vcf")
INSPECTOR = [480, 470, 460, 107]


def source(p, box, jack, out, pot, y, turned=280):
    "a box that makes the machine's voltage from a jack, and the slider behind it"
    p.put(box, 100, y, "b"); p.wire(jack, (30, y), (15, y)); p.name(jack, (15, y)); p.put(pot, turned, y + 20); p.wire(out, (170, y), pot + ".0")


p = Page("Mixer", INSPECTOR, saw=[205, 115], pulse=[205, 215], sub=[205, 315], noise=[205, 415])
for y, n, box, pot, r in ((70, 1, "SRC_saw", "VR14", "R111"), (170, 2, "SRC_pulse", "VR13", "R110"), (270, 3, "SRC_sub", "VR15", "R112"), (370, 4, "SRC_noise", "VR16", "R109")):
    source(p, box, f"in{n}", f"w{n}", pot, y); p.name("r5", pot + ".2", "down"); p.put(r, 370, y + 20, "t"); p.wire(f"x{n}", pot + ".1", r + ".0"); p.wire("mx", r + ".1", (440, y + 20))
p.wire("mx", (440, 60), (440, 390)); p.name("mx", (440, 60)); p.put("C45", 510, 190, "t"); p.wire("mx", (440, 190), "C45.0"); p.wire("i1", "C45.1", (580, 190)); p.name("i1", (580, 190), "right"); p.read("i1", 545, 215)
for ref, node, y in (("IC1b", "v15", 330), ("TR3", "vpp", 385), ("IC2a", "r5", 440)):
    p.put(ref, 800, y, "b"); p.wire(node, (870, y), (885, y)); p.name(node, (885, y), "right")
p.zone("Four sounds on one wire", "blue", [640, 60], [[335, 75, 70, 330]], "Each slider sends a current through its resistor, and the currents add up. A smaller resistor makes its sound louder: the noise has the smallest because it starts out weakest.", tries=[("R112", 0.5, "the sub-oscillator twice as loud")])
p.zone("Rests on 5 volts", "violet", [640, 210], [[725, 415, 200, 50]], "Silence is 5 volts here, not 0, and the sound swings around that. So it never goes below zero, and the chips on its way need no negative supply.")


def stage(p, n, y, rg, rf, c, rin=None):
    if rin: p.put(rin, 130, y, "t"); p.name(f"o{n - 1}", rin + ".0", "left"); p.wire(f"i{n}", rin + ".1", (330, y))
    else: p.wire(f"i{n}", (150, y), (330, y)); p.name(f"i{n}", (150, y), "left")
    p.put(rg, 210, y + 40); p.wire(f"i{n}", (210, y), rg + ".0"); p.name("r5", rg + ".1", "down")
    p.put(f"IC14_g{n}", 400, y, "b"); p.wire("ica", (400, y + 20), (400, y + 40)); p.name("ica", (400, y + 40), "down"); p.wire("r5", (450, y + 20), (450, y + 40)); p.name("r5", (450, y + 40), "down")
    p.wire(f"s{n}", (470, y), (580, y)); p.put(c, 525, y + 40); p.wire(f"s{n}", (525, y), c + ".0"); p.name("r5", c + ".1", "down")
    p.put(f"IC14_b{n}", 650, y, "b"); p.wire(f"o{n}", (720, y), (820, y)); p.name(f"o{n}", (820, y), "right")
    p.put(rf, 500, y - 65, "t"); p.wire(f"i{n}", (270, y), (270, y - 65), rf + ".0"); p.wire(f"o{n}", rf + ".1", (770, y - 65), (770, y)); p.read(f"i{n}", 285, y + 22); p.read(f"o{n}", 780, y + 22)


p = Page("Stages 1 and 2", INSPECTOR)
stage(p, 1, 130, "R115", "R114", "C48"); stage(p, 2, 350, "R116", "R118", "C47", "R117")
p.zone("Made very small", "pink", [70, 235], [[190, 115, 45, 95]], "68 kiloohm against 560 ohm: only a hundredth of the sound reaches the amplifier in the chip, because it distorts above a few hundredths of a volt.", tries=[("R115 R116 R120 R123", 3, "more of the sound gets in: the cutoff rises by more than an octave, and it gets rough")])
p.zone("One stage", "blue", [560, 235], [[315, 105, 415, 105]], "The chip fills the capacitor until output and input agree. The cutoff sets how fast. Four of these in a row give 24 dB per octave.", tries=[("C48 C47 C50 C51", 2, "the whole filter an octave lower")])
p = Page("Stages 3 and 4", INSPECTOR)
stage(p, 3, 130, "R120", "R121", "C50", "R119"); stage(p, 4, 350, "R123", "R122", "C51", "R124")
p.zone("The way out", "green", [560, 235], [[760, 330, 90, 55]], "After four stages the sound goes two ways: to the volume, and to the resonance slider, which sends it back to the first stage.")

p = Page("Cutoff", INSPECTOR, cutoff=[60, 130])
p.put("VR17", 130, 130); p.name("v15", "VR17.0"); p.ground("VR17.2"); p.put("R186", 230, 130, "t"); p.wire("fw", "VR17.1", "R186.0"); p.put("R187", 230, 200, "t"); p.name("v15", "R187.0", "left")
p.wire("fs", "R186.1", (300, 130)); p.wire("fs", (300, 90), (300, 200)); p.name("fs", (300, 90)); p.wire("fs", "R187.1", (380, 200)); p.put("IC18b", 410, 210, "u"); p.wire("r5", "IC18b.0", (360, 220), (360, 245)); p.name("r5", (360, 245), "down")
p.put("R192", 410, 130, "t"); p.wire("fs", (345, 200), (345, 130), "R192.0"); p.wire("fo", "R192.1", (460, 130), (460, 210)); p.put("R128", 520, 210, "t"); p.wire("fo", "IC18b.2", "R128.0"); p.read("fo", 400, 252)
p.wire("ft", "R128.1", (560, 210)); p.wire("ft", (560, 170), (560, 250)); p.put("R127", 640, 170, "t"); p.wire("ft", (560, 170), "R127.0"); p.put("R126", 600, 250, "t"); p.wire("ft", (560, 250), "R126.0"); p.put("TH1", 670, 250, "t"); p.wire("fh", "R126.1", "TH1.0")
p.wire("fc", "R127.1", (715, 170)); p.wire("fc", "TH1.1", (715, 250)); p.put("R125", 715, 290); p.wire("fc", (715, 170), "R125.0"); p.name("r5", "R125.1", "down"); p.put("IC14_ic", 830, 210, "b"); p.wire("fc", (715, 210), (760, 210)); p.wire("r5", (830, 190), (830, 170)); p.name("r5", (830, 170)); p.wire("ica", (830, 230), (830, 255)); p.name("ica", (830, 255), "down"); p.read("fc", 765, 285)
p.zone("Everything that moves the cutoff", "amber", [60, 330], [[285, 70, 75, 145]], "Slider, keys, envelope, LFO and FM all meet on this wire, each as a current. They simply add up.")
p.zone("18 thousandths of a volt", "violet", [560, 350], [[545, 150, 195, 175]], "One octave at the chip's pin. One of these resistors changes with the temperature, as the chip does, so the tuning stays.", tries=[("R125", 0.5, "slider, keys and envelope move the cutoff about half as far")])

p = Page("What moves the cutoff", INSPECTOR, follow=[205, 155], env_mod=[205, 270], mod=[205, 370], fm_amount=[205, 470])
p.put("CV", 100, 110, "b"); p.wire("voct", (30, 110), (15, 110)); p.name("voct", (15, 110)); p.put("VR8", 215, 110, "t"); p.wire("kv", (170, 110), "VR8.0"); p.put("VR21", 280, 130); p.wire("kt", "VR8.1", "VR21.0"); p.ground("VR21.2")
p.put("TR42", 360, 130, "u"); p.wire("kb", "VR21.1", "TR42.1"); p.ground("TR42.0"); p.put("R_TR42", 370, 70); p.name("vpp", "R_TR42.0"); p.wire("ke", "R_TR42.1", "TR42.2"); p.put("R193", 470, 110, "t"); p.wire("ke", "TR42.2", "R193.0"); p.wire("fs", "R193.1", (560, 110))
for y, box, jack, out, pot, mid, r in ((225, "ENV1", "env", "ev", "VR19", "ew", "R189"), (325, "LFO", "lfo", "lv", "VR20", "lw", "R191"), (425, "FM", "fm", "mv", "VR_FM", "mw", "R_FM")):
    source(p, box, jack, out, pot, y); p.name("r5", pot + ".2", "down"); p.put(r, 410, y + 20, "t"); p.wire(mid, pot + ".1", r + ".0"); p.wire("fs", r + ".1", (450, y + 20)) if y > 400 else p.wire("fs", r + ".1", (560, y + 20))
p.wire("fs", (450, 445), (450, 400), (560, 400)); p.wire("fs", (560, 110), (560, 400)); p.wire("fs", (560, 290), (620, 290)); p.name("fs", (620, 290), "right")
p.zone("Keyboard", "blue", [640, 60], [[190, 45, 310, 125]], "One volt per octave comes in, and the slider decides how much of it the filter hears. The trimmer makes a full slider exactly an octave per octave.", tries=[("R193", 2, "the keys move the cutoff half as far")])
p.zone("Envelope", "amber", [640, 180], [[265, 210, 170, 80]], "The envelope pulls the same wire as the slider does.", tries=[("R189", 2, "it opens the filter half as many octaves")])
p.zone("The Nova mod", "pink", [640, 340], [[190, 410, 245, 80]], "Not Roland's: a slider and a resistor that many owners add. A sound here shakes the cutoff hundreds of times a second, which adds rough, bell-like overtones.", tries=[("R_FM", 0.5, "shakes the cutoff a good deal farther")])

p = Page("Resonance", INSPECTOR, resonance=[50, 170])
p.put("VR18", 120, 170); p.name("o4", "VR18.0"); p.ground("VR18.2"); p.put("TR26", 210, 170); p.wire("rw", "VR18.1", "TR26.1"); p.put("R131", 220, 260); p.wire("re", "TR26.2", "R131.0"); p.ground("R131.1"); p.wire("re", (220, 215), (265, 215)); p.name("re", (265, 215), "right")
p.put("R136", 220, 100, "u"); p.wire("rc", "TR26.0", "R136.0"); p.wire("rp", "R136.1", (220, 60), (430, 60)); p.put("R135", 480, 60, "tf"); p.wire("rp", (430, 60), "R135.1"); p.name("vpp", "R135.0", "right"); p.put("C54", 420, 100); p.wire("rp", (420, 60), "C54.0"); p.ground("C54.1")
p.put("TR27", 330, 135); p.wire("rc", (220, 135), "TR27.1"); p.wire("rp", "TR27.0", (340, 60)); p.put("R_TR27", 340, 260); p.wire("rf", "TR27.2", "R_TR27.0"); p.ground("R_TR27.1")
p.put("C52", 470, 180, "t"); p.wire("rf", (340, 180), "C52.0"); p.put("R129", 550, 180, "t"); p.wire("rg", "C52.1", "R129.0"); p.put("R113", 790, 180, "t"); p.wire("rd", "R129.1", "R113.0"); p.wire("mx", "R113.1", (850, 180)); p.name("mx", (850, 180), "right")
p.put("D30", 640, 230, "u"); p.put("D31", 700, 230); p.wire("rd", (640, 180), "D30.1"); p.wire("rd", (700, 180), "D31.0"); p.wire("r5", "D30.0", (640, 275), (700, 275), "D31.1"); p.name("r5", (670, 275), "down"); p.read("rd", 590, 158)
p.zone("The way back", "blue", [60, 370], [[185, 80, 170, 205]], "Two transistors make the sound louder and turn it upside down. Around the cutoff it arrives in step with what comes in and lifts it.", tries=[("R113", 2, "too little comes back: it no longer whistles by itself")])
p.zone("Two diodes hold it", "pink", [560, 340], [[615, 195, 115, 75]], "Above about half a volt they let the rest through, so the whistle cannot grow and loud notes ring less than soft ones. Much of this filter's rubbery sound is made here.", tries=[("R129", 0.3, "harder into the diodes: it whistles from about 0.7 already")])

p = Page("Volume", INSPECTOR)
p.put("R130", 120, 100, "t"); p.name("o4", "R130.0", "left"); p.put("R132", 120, 160, "t"); p.name("re", "R132.0", "left"); p.wire("vsum", "R130.1", (180, 100), (180, 160)); p.wire("vsum", "R132.1", (180, 160)); p.put("C53", 240, 130, "t"); p.wire("vsum", (180, 130), "C53.0")
p.put("IC15", 420, 140); p.wire("vp1", "C53.1", "IC15.0"); p.name("vpp", "IC15.4"); p.ground("IC15.5"); p.put("R139", 310, 190); p.wire("vp1", (310, 130), "R139.0"); p.put("R138", 360, 190); p.wire("vm1", "IC15.1", (360, 150), "R138.0"); p.wire("r5", "R139.1", (310, 230), (360, 230), "R138.1"); p.name("r5", (335, 230), "down")
p.put("IC15_b", 720, 140, "b"); p.wire("va", "IC15.2", (650, 140)); p.put("R140", 560, 190); p.wire("va", (560, 140), "R140.0"); p.name("r5", "R140.1", "down"); p.wire("r5", (720, 120), (720, 100)); p.name("r5", (720, 100)); p.wire("out", (790, 140), (850, 140)); p.name("out", (850, 140), "right"); p.read("out", 805, 165)
p.put("TR28", 420, 290); p.wire("vc", "IC15.3", "TR28.0"); p.name("r5", "TR28.1", "left"); p.put("ENV2", 100, 390, "b"); p.wire("amp", (30, 390), (15, 390)); p.name("amp", (15, 390)); p.put("R197", 220, 390, "t"); p.wire("av", (170, 390), "R197.0"); p.put("R133", 350, 390, "t"); p.wire("ac", "R197.1", "R133.0"); p.wire("ae", "R133.1", (430, 390), "TR28.2")
p.put("R196", 285, 340); p.name("vpp", "R196.0"); p.wire("ac", "R196.1", (285, 390))
p.zone("Gives back level", "green", [60, 220], [[70, 140, 95, 40]], "Resonance makes the rest of the sound quieter. This resistor adds some of what the resonance slider sends back, so the note keeps its weight.", tries=[("R132", 10, "without its help: quieter at high resonance")])
p.zone("Envelope sets the volume", "amber", [500, 290], [[200, 260, 260, 150]], "Resistor and transistor turn the envelope's voltage into a current, and the current sets how much of the sound the chip lets through.", tries=[("R133", 2, "nearly half the current: nearly half as loud")])
save("sh101_vcf")
