#!/usr/bin/env python3
"""Lays out the studio delay with five chips on nine pages and writes rackdelay.json next to this file; see page.py."""
from page import PARTS, Page, save, start

start("rackdelay")
INSPECTOR = [480, 470, 460, 107]


def names(p, side, *list_):
    """(node, body x, body y): a short wire off a box, with the node's name at its end"""
    dx, dy = dict(up=(0, -15), down=(0, 15), left=(-15, 0), right=(15, 0))[side]
    for node, x, y in list_:
        p.wire(node, (x, y), (x + dx, y + dy)); p.name(node, (x + dx, y + dy), side)


def between(a, b, n=0):
    """The n-th part that joins these two nodes: the filters all look alike, only their numbers differ."""
    return [r for r, q in PARTS.items() if q["kind"] in ("res", "cap") and set(q["nodes"]) == {a, b}][n]


def low_pass(p, x, y, i, first, o1, second, o2):
    """Four stages from node i at (x, y) to node o2 at (x + 405, y + 20); first, second = what the inner nodes are called"""
    a, b, c, m = first + "a", first + "b", second + "a", second + "b"
    A, B = first.upper(), second.upper()
    p.put(between(i, a), x + 20, y, "t"); p.put(between(a, b), x + 80, y, "t"); p.wire(a, (x + 40, y), (x + 60, y))
    p.put(A, x + 170, y + 10); p.wire(b, (x + 100, y), (x + 140, y)); p.put(between(b, "0"), x + 115, y + 40); p.wire(b, (x + 115, y), (x + 115, y + 20)); p.ground(between(b, "0") + ".1")
    p.put(between(a, o1), x + 120, y - 40, "t"); p.wire(a, (x + 50, y), (x + 50, y - 40), (x + 100, y - 40)); p.wire(o1, (x + 140, y - 40), (x + 205, y - 40), (x + 205, y + 10))
    p.wire(o1, (x + 140, y + 20), (x + 140, y + 45), (x + 205, y + 45), (x + 205, y + 10)); p.wire(o1, (x + 200, y + 10), (x + 215, y + 10))
    y += 10
    p.put(between(o1, c), x + 235, y, "t"); p.put(between(c, "0"), x + 265, y + 40); p.wire(c, (x + 265, y), (x + 265, y + 20)); p.ground(between(c, "0") + ".1")
    p.wire(c, (x + 255, y), (x + 275, y)); p.put(between(c, m), x + 295, y, "t"); p.put(B, x + 365, y + 10, "u"); p.wire(m, (x + 315, y), (x + 335, y)); p.ground(B + ".0")
    p.put(between(m, o2), x + 360, y - 45, "t"); p.wire(m, (x + 325, y), (x + 325, y - 45), (x + 340, y - 45)); p.wire(o2, (x + 380, y - 45), (x + 405, y - 45), (x + 405, y + 10))
    p.put(between(c, o2), x + 330, y - 88, "t"); p.wire(c, (x + 265, y), (x + 265, y - 88), (x + 310, y - 88)); p.wire(o2, (x + 350, y - 88), (x + 405, y - 88), (x + 405, y - 45))
    p.wire(o2, (x + 395, y + 10), (x + 405, y + 10))


def chip(p, n, ic, filt, y, came):
    """One chip with its resting voltage, filter and level trimmer, on the line y"""
    i, w, a, b, j, z, h, tap = (f"{k}{n}" for k in ("i", "w", "qa", "qb", "js", "z", "h", "tap")); a, b = f"q{n}a", f"q{n}b"
    c = between(came, i); p.put(c, 60, y, "t"); p.name(came, c + ".0", "left"); p.put(ic, 200, y); p.wire(i, (80, y), (130, y))
    r = between(i, w); p.put(r, 100, y + 40); p.wire(i, (100, y), (100, y + 20)); p.wire(w, (100, y + 60), (100, y + 110))
    if n:
        p.put(f"VR{n + 3}", 60, y + 110); r = between(f"by{n}", "neg"); p.put(r, 60, y + 50, "u"); p.wire(f"by{n}", (60, y + 70), (60, y + 90)); p.name("neg", (60, y + 30))
        r = between(f"u{n}", "0"); p.put(r, 60, y + 160, "u"); p.wire(f"u{n}", (60, y + 130), (60, y + 140)); p.ground(r + ".0"); p.wire(w, (80, y + 110), (130, y + 110))
    else:
        r = between(w, "neg"); p.put(r, 60, y + 70, "u"); p.name("neg", (60, y + 50)); p.wire(w, (60, y + 90), (60, y + 130)); r = between(w, "0"); p.put(r, 60, y + 150, "u"); p.ground(r + ".0"); p.wire(w, (60, y + 110), (130, y + 110))
    c = [r for r, q in PARTS.items() if q["kind"] == "cap" and q["nodes"] == [w, "0"]][0]; p.put(c, 130, y + 130); p.ground(c + ".1")
    p.ground(ic + ".3")
    for m, dx in (("khz", -30), ("unst", 30)):
        p.wire(m, (200 + dx, y + 50), (200 + dx, y + 65)); p.name(m, (200 + dx, y + 65), "down")
    p.put(between(a, j), 330, y - 20, "t"); p.put(between(b, j), 330, y + 20, "t"); p.wire(a, (270, y - 20), (310, y - 20)); p.wire(b, (270, y + 20), (310, y + 20))
    r = between(a, "0"); p.put(r, 290, y - 40, "u"); p.name("0", r + ".1", "up"); r = between(b, "0"); p.put(r, 290, y + 40); p.ground(r + ".1")
    c = between(j, z); p.put(c, 390, y, "t"); p.wire(j, (350, y - 20), (360, y - 20), (360, y + 20)); p.wire(j, (350, y + 20), (360, y + 20)); p.wire(j, (360, y), (370, y))
    r = between(z, "0"); p.put(r, 420, y + 40); p.wire(z, (410, y), (430, y)); p.wire(z, (420, y), (420, y + 20)); p.ground(r + ".1")
    low_pass(p, 430, y, z, filt + "a", f"f{n}", filt + "b", h)
    p.put(f"VR{n + 8}", 870, y + 40); p.wire(h, (835, y + 20), (870, y + 20)); p.ground(f"VR{n + 8}.2"); p.wire(tap, (890, y + 40), (920, y + 40)); p.name(tap, (920, y + 40), "right")
    if 0 < n < 4:
        r = between(tap, "0"); p.put(r, 910, y + 80); p.wire(tap, (910, y + 40), (910, y + 60)); p.ground(r + ".1")
    p.read(f"i{n}", 95, y - 12); p.read(h, 800, y + 60)


p = Page("Input", INSPECTOR, input=[480, 285])
p.put("C1", 70, 150, "t"); p.name("in", "C1.0", "left"); p.put("R1", 120, 150, "t"); p.wire("x0", "C1.1", "R1.0"); p.wire("g1", "R1.1", (190, 150)); p.put("R2", 155, 190); p.wire("g1", (155, 150), "R2.0"); p.ground("R2.1")
p.put("Tr17", 260, 150, "b"); names(p, "up", ("pa", 260, 130)); p.put("Tr18", 370, 230, "u"); p.wire("s1", (260, 170), (260, 230), "Tr18.1"); p.put("R3", 260, 270); p.wire("s1", (260, 230), "R3.0"); p.name("na", "R3.1", "down"); p.name("na", "Tr18.0", "down")
p.put("R4", 380, 170); p.name("pa", "R4.0"); p.wire("e1", "R4.1", "Tr18.2"); p.put("C4", 430, 200, "t"); p.wire("e1", (380, 200), "C4.0"); p.put("P1", 480, 220); p.wire("v1", "C4.1", "P1.0"); p.ground("P1.2")
p.put("R7", 540, 220, "t"); p.wire("v2", "P1.1", "R7.0"); p.put("IC3A", 610, 230); p.wire("p3", "R7.1", "IC3A.0"); p.put("R8", 610, 285, "t"); p.put("C5", 610, 335, "t"); p.wire("m3", "IC3A.1", (580, 285), "R8.0"); p.wire("m3", (580, 285), (580, 335), "C5.0"); p.wire("m3", (580, 335), (580, 345))
p.put("C6", 580, 365); p.put("R9", 580, 415); p.wire("c3", "C6.1", "R9.0"); p.ground("R9.1"); p.wire("o3", "R8.1", (660, 285), (660, 230)); p.wire("o3", "C5.1", (660, 335), (660, 285)); p.wire("o3", "IC3A.2", (700, 230)); p.name("o3", (700, 230), "right")
p.put("C88", 740, 100, "t"); p.name("o3", "C88.0", "left"); p.put("Tr20", 800, 100, "t"); p.wire("oy3", "C88.1", "Tr20.0"); p.put("C89", 860, 100, "t"); p.wire("oy4", "Tr20.1", "C89.0"); p.wire("dir", "C89.1", (900, 100)); p.name("dir", (900, 100), "right"); p.put("R132", 890, 140); p.wire("dir", (890, 100), "R132.0"); p.ground("R132.1")
for r, c, s, n, y in (("R5", "C2", "pos", "pa", 360), ("R6", "C3", "neg", "na", 480)):
    p.put(r, 60, y); p.name(s, r + ".0"); p.put(c, 100, y + 40); p.wire(n, r + ".1", (130, y + 20)); p.name(n, (130, y + 20), "right"); p.wire(n, (100, y + 20), c + ".0"); p.ground(c + ".1")
p.zone("Input buffer", "blue", [200, 80], [[185, 105, 150, 60], [345, 140, 55, 120]], "Hardly loads what you plug in: a field-effect transistor listens, an ordinary one does the work. About three quarters of a volt sits on its output; the capacitor behind it keeps that back.")
p.zone("Three times louder", "green", [600, 190], [[565, 205, 105, 235]], "The unit was made for microphones and guitars. Its meter showed 0 dB at less than a tenth of a volt here.", tries=[("R9", 3, "about half as loud")])
p.zone("Dry output", "amber", [740, 60], [[715, 75, 190, 95]], "A second output with the sound before the delay, for a mixing desk.")
p.read("e1", 405, 248); p.read("o3", 670, 215)

p = Page("Tone and repeats", INSPECTOR, bass=[310, 60], treble=[260, 355], feedback=[550, 340])
p.put("C7", 60, 180, "t"); p.name("o3", "C7.0", "left"); p.wire("t0", "C7.1", (130, 180)); p.put("R10", 95, 220); p.wire("t0", (95, 180), "R10.0"); p.ground("R10.1"); p.wire("t0", (130, 180), (130, 100), (140, 100)); p.wire("t0", (130, 180), (130, 300), (140, 300))
p.put("R11", 160, 100, "t"); p.put("P2", 260, 100, "tu"); p.wire("ba", "R11.1", "P2.0"); p.put("C8", 235, 140, "t"); p.wire("ba", (210, 100), (210, 140), "C8.0"); p.put("C9", 285, 140, "tf"); p.wire("bb", (310, 100), (310, 140), "C9.0"); p.wire("bw", "C8.1", (260, 140)); p.wire("bw", (260, 140), "C9.1"); p.put("R13", 260, 180); p.wire("bw", "P2.1", "R13.0")
p.put("R12", 350, 100, "t"); p.wire("bb", "P2.2", "R12.0"); p.wire("to", "R12.1", (530, 100), (530, 170)); p.wire("to", (400, 100), (400, 300), (370, 300))
p.put("R14", 160, 300, "t"); p.put("P3", 260, 300, "t"); p.wire("ta", "R14.1", "P3.0"); p.put("R15", 350, 300, "t"); p.wire("tb", "P3.2", "R15.0"); p.put("C10", 260, 250, "u"); p.wire("tw", "P3.1", "C10.0"); p.wire("m3b", "C10.1", "R13.1"); p.wire("m3b", (260, 215), (450, 215))
p.put("IC3B", 480, 225, "u"); p.ground("IC3B.0"); p.put("C11", 480, 170, "t"); p.wire("m3b", (430, 215), (430, 170), "C11.0"); p.wire("to", "C11.1", (530, 170), (530, 225)); p.wire("to", "IC3B.2", (560, 225))
p.put("C12", 580, 225, "t"); p.put("R16", 640, 225, "t"); p.wire("c4", "C12.1", "R16.0"); p.put("IC4A", 750, 235, "u"); p.wire("m4", "R16.1", "IC4A.1"); p.ground("IC4A.0")
p.put("R18", 750, 175, "t"); p.put("C13", 750, 130, "t"); p.wire("m4", (690, 225), (690, 175), "R18.0"); p.wire("m4", (690, 175), (690, 130), "C13.0"); p.wire("o4", "C13.1", (810, 130), (810, 175)); p.wire("o4", "R18.1", (810, 175), (810, 235)); p.wire("o4", "IC4A.2", (850, 235)); p.name("o4", (850, 235), "right")
p.put("P4", 600, 340); p.name("ret", "P4.0"); p.ground("P4.2"); p.put("R17", 650, 340, "t"); p.wire("fw", "P4.1", "R17.0"); p.wire("m4", "R17.1", (690, 340), (690, 225))
p.zone("Bass and treble", "green", [40, 60], [[138, 45, 240, 150], [138, 232, 240, 90]], "The classic tone control, 12 dB up or down at either end, straight in the middle. It sits before the delay but not in the loop: repeats do not get duller or brighter with it.", tries=[("C8 C9", 0.3, "the bass knob reaches further up")])
p.zone("Repeats", "amber", [600, 280], [[585, 300, 95, 75]], "Sends the echo round again. Past about four fifths of the knob the repeats grow until the chips are full.", tries=[("R17", 2, "the knob can no longer make it howl")])
p.read("to", 520, 262); p.read("o4", 790, 262)

p = Page("Into the chips", INSPECTOR)
p.put("C14", 60, 150, "t"); p.name("o4", "C14.0", "left"); p.put("R19", 120, 150, "t"); p.wire("j1", "C14.1", "R19.0"); p.put("R20", 150, 190); p.wire("j2", "R19.1", (160, 150)); p.wire("j2", (150, 150), "R20.0"); p.ground("R20.1"); p.put("C15", 180, 150, "t"); p.put("R21", 210, 190); p.wire("j3", "C15.1", (220, 150)); p.wire("j3", (210, 150), "R21.0"); p.ground("R21.1")
low_pass(p, 220, 150, "j3", "ic5b", "o5b", "ic6a", "o6a")
p.put("C20", 670, 140, "t"); p.put("R27", 720, 140, "t"); p.wire("k1", "C20.1", "R27.0"); p.put("C21", 670, 200, "t"); p.put("R28", 720, 200, "t"); p.wire("k2", "C21.1", "R28.0"); p.wire("o6a", (625, 170), (640, 170), (640, 140), (650, 140)); p.wire("o6a", (640, 170), (640, 200), (650, 200))
p.put("IC6B", 820, 180, "u"); p.ground("IC6B.0"); p.wire("m6", "IC6B.1", (760, 170)); p.wire("m6", "R28.1", (760, 200), (760, 140)); p.wire("m6", "R27.1", (760, 140), (760, 115)); p.put("R29", 820, 115, "t"); p.put("C22", 820, 75, "t"); p.put("R30", 795, 35, "t"); p.put("C23", 850, 35, "t"); p.wire("k3", "R30.1", "C23.0")
p.wire("m6", (760, 115), "R29.0"); p.wire("m6", (760, 115), (760, 75), "C22.0"); p.wire("m6", (760, 75), (760, 35), "R30.0"); p.wire("o6", "C23.1", (885, 35), (885, 75)); p.wire("o6", "C22.1", (885, 75), (885, 115)); p.wire("o6", "R29.1", (885, 115), (885, 180)); p.wire("o6", "IC6B.2", (900, 180)); p.name("o6", (900, 180), "right")
p.put("R31", 60, 330, "t"); p.name("o6", "R31.0", "left"); p.put("C24", 120, 330, "t"); p.wire("d1", "R31.1", "C24.0"); p.put("IC7A_R3", 180, 330, "t"); p.wire("d2", "C24.1", "IC7A_R3.0"); p.put("IC7A", 370, 340, "u"); p.wire("i7", "IC7A_R3.1", "IC7A.1"); p.name("vr", "IC7A.0", "down"); p.put("IC7A_R4", 230, 370); p.wire("i7", (230, 330), "IC7A_R4.0"); p.ground("IC7A_R4.1")
p.put("IC7A_dG", 370, 280, "b"); p.wire("i7", (270, 330), (270, 280), (300, 280)); names(p, "up", ("vr", 330, 260), ("gg", 370, 260), ("kc", 410, 260))
p.put("R33", 330, 410, "tf"); p.put("R32", 400, 410, "tf"); p.wire("i7", (290, 330), (290, 410), "R33.1"); p.wire("tt", "R33.0", "R32.1"); p.put("C28", 365, 445); p.wire("tt", (365, 410), "C28.0"); p.ground("C28.1"); p.wire("co", "R32.0", (450, 410), (450, 340)); p.wire("co", "IC7A.2", (500, 340))
p.put("C29", 520, 340, "t"); p.put("R34", 580, 340, "t"); p.wire("cc", "C29.1", "R34.0"); p.wire("bi", "R34.1", (630, 340)); p.name("bi", (630, 340), "right"); p.put("R35", 615, 380); p.wire("bi", (615, 340), "R35.0"); p.ground("R35.1")
p.wire("co", (470, 340), (470, 280), (680, 280)); p.put("C25", 700, 280, "t"); p.put("IC7A_R1", 740, 320); p.wire("rr", "C25.1", (780, 280)); p.wire("rr", (740, 280), "IC7A_R1.0"); p.name("vr", "IC7A_R1.1", "down"); p.put("C26", 650, 370); p.wire("co", (650, 280), "C26.0"); p.wire("gg", "C26.1", (690, 390)); p.name("gg", (690, 390), "right"); p.put("IC7A_R2", 675, 415); p.wire("gg", (675, 390), "IC7A_R2.0"); p.name("vr", "IC7A_R2.1", "down")
p.put("IC7A_rect", 850, 280, "b"); names(p, "up", ("vr", 850, 260)); p.wire("kc", (850, 300), (850, 350)); p.wire("kc", (820, 350), (910, 350)); p.name("kc", (910, 350), "right"); p.put("IC7A_R5", 820, 390); p.put("C27", 880, 390); p.wire("kc", (820, 350), "IC7A_R5.0"); p.wire("kc", (880, 350), "C27.0"); p.ground("IC7A_R5.1", "C27.1")
p.zone("Low-pass", "violet", [300, 48], [[222, 58, 408, 175]], "Lets through what the chips can carry, up to 13 kHz. The same filter follows after every chip, so a long delay goes through it six times.")
p.zone("More treble", "pink", [690, 85], [[645, 20, 245, 190]], "Lifts the treble up to four times before the hiss of the chips is added. The mirror image after the chips takes it down again, and the hiss with it.")
p.zone("Compressor", "blue", [90, 270], [[160, 250, 275, 215]], "Twice as loud in is only 1.4 times as loud out, so quiet notes pass the chips well above their hiss.")
p.zone("How loud is it?", "amber", [700, 235], [[685, 248, 240, 170]], "Measures the compressor's own output and remembers it on C27 for some thousandths of a second: quick enough for drums, but low notes make it breathe with every wave.", tries=[("C27", 10, "slower: attacks jump out before it reacts")])
p.read("o6", 895, 155); p.read("co", 455, 430)

p = Page("Short chip, chip 1", INSPECTOR, gain0=[820, 195], bias1=[130, 535], gain1=[820, 425])
chip(p, 0, "IC19", "ic20", 120, "bi"); chip(p, 1, "IC11", "ic12", 350, "bi")
p.zone("The short chip", "green", [330, 40], [[125, 75, 150, 90]], "512 buckets instead of 4096: 3 to 10 thousandths of a second, for doubling and flanging. It has no trimmer for its resting voltage.")
p.zone("Four thousand buckets", "blue", [330, 280], [[125, 305, 150, 90]], "Hands the sound along 4096 tiny capacitors, two per clock beat: 75 thousandths of a second at the slowest clock. Four of these in a row make the longest delay.")
p.zone("Low-pass after the chip", "violet", [450, 243], [[432, 258, 408, 175]], "Turns the staircase back into a wave. At the slowest clock the chips look 27 300 times a second, and the filter only just closes in time: a trace of metal on high notes belongs to it.", tries=[("C40 C41 C42 C43", 0.4, "a metallic edge on high notes")])

p = Page("Chips 2 and 3", INSPECTOR, bias2=[130, 305], gain2=[820, 195], bias3=[130, 535], gain3=[820, 425])
chip(p, 2, "IC13", "ic14", 120, "tap1"); chip(p, 3, "IC15", "ic16", 350, "tap2")
p.zone("Resting voltage", "amber", [160, 268], [[40, 145, 112, 180]], "The chip can only carry voltages around minus 8 V. The trimmer puts the sound in the middle, so that both halves of a loud wave are cut at the same moment.", tries=[("R63", 3, "distorts early, one half of the wave first")])
p.zone("Level", "green", [900, 90], [[850, 135, 55, 55]], "Makes every chip hand on as much as it was given. The expander at the end doubles whatever error is left.")

p = Page("Chip 4 and range", INSPECTOR, bias4=[130, 305], gain4=[820, 195], range=[420, 400])
chip(p, 4, "IC17", "ic18", 120, "tap3")
for n in range(5):
    x = 120 + 60 * n; p.put(f"SW1_{n}", x, 390); p.name(f"tap{n}", f"SW1_{n}.0"); p.wire("bo", f"SW1_{n}.1", (x, 430))
p.wire("bo", (60, 430), (120, 430)); p.wire("bo", (120, 430), (440, 430)); p.name("bo", (440, 430), "right"); p.put("R104", 60, 470); p.wire("bo", (60, 430), "R104.0"); p.ground("R104.1")
p.zone("Range", "blue", [200, 322], [[100, 345, 285, 80]], "Five push-buttons choose after which chip the sound is taken: 10, 75, 150, 225 or 300 ms. The time knob then goes down to a third of that. The later chips keep running, unheard.")
p.zone("The fourth time round", "violet", [450, 14], [[432, 28, 408, 175]], "By now the sound has been through four chips and five of these filters, and a little of each stays on it.")

p = Page("Expander", INSPECTOR)
p.put("R105", 60, 125, "t"); p.name("bo", "R105.0", "left"); p.wire("ei", "R105.1", (100, 125)); p.put("C65", 130, 80, "t"); p.put("C66", 130, 180, "t"); p.wire("ei", (100, 125), (100, 80), "C65.0"); p.wire("ei", (100, 125), (100, 180), "C66.0")
p.put("IC7B_R1", 180, 110); p.wire("r2", "C65.1", (230, 80)); p.wire("r2", (180, 80), "IC7B_R1.0"); p.name("vr", "IC7B_R1.1", "down"); p.put("IC7B_R2", 180, 210); p.wire("g2", "C66.1", (205, 180)); p.name("g2", (205, 180), "right"); p.wire("g2", (180, 180), "IC7B_R2.0"); p.name("vr", "IC7B_R2.1", "down")
p.put("IC7B_rect", 300, 80, "b"); names(p, "up", ("vr", 300, 60)); p.wire("ke", (370, 80), (480, 80)); p.name("ke", (480, 80), "right"); p.put("IC7B_R5", 400, 110); p.put("C67", 445, 110); p.wire("ke", (400, 80), "IC7B_R5.0"); p.wire("ke", (445, 80), "C67.0"); p.ground("IC7B_R5.1", "C67.1")
p.put("IC7B_dG", 330, 190, "b"); names(p, "up", ("vr", 290, 170), ("g2", 330, 170), ("ke", 370, 170)); p.put("IC7B", 580, 200, "u"); p.wire("ii", (400, 190), "IC7B.1"); p.name("vr", "IC7B.0", "down"); p.put("IC7B_R4", 430, 230); p.put("R106", 480, 230); p.wire("ii", (430, 190), "IC7B_R4.0"); p.wire("ii", (480, 190), "R106.0"); p.ground("IC7B_R4.1", "R106.1")
p.put("IC7B_R3", 580, 140, "t"); p.wire("ii", (520, 190), (520, 140), "IC7B_R3.0"); p.wire("ex", "IC7B_R3.1", (630, 140), (630, 200)); p.wire("ex", "IC7B.2", (660, 200)); p.name("ex", (660, 200), "right")
p.put("C68", 60, 360, "t"); p.name("ex", "C68.0", "left"); p.put("R107", 115, 360, "t"); p.wire("n1", "C68.1", "R107.0"); p.put("R108", 200, 360, "t"); p.wire("n2", "R107.1", "R108.0"); p.put("C69", 200, 320, "t"); p.wire("n2", (150, 360), (150, 320), "C69.0"); p.put("R109", 185, 410, "t"); p.put("C70", 235, 410, "t"); p.wire("n2", (150, 360), (150, 410), "R109.0"); p.wire("n3", "R109.1", "C70.0")
p.put("IC8A", 330, 370, "u"); p.ground("IC8A.0"); p.wire("m8", "R108.1", "IC8A.1"); p.wire("m8", "C70.1", (265, 410), (265, 360)); p.wire("m8", "C69.1", (265, 320), (265, 360))
p.put("R112", 305, 320, "t"); p.put("C72", 355, 320, "t"); p.wire("m8", (265, 320), "R112.0"); p.wire("n5", "R112.1", "C72.0"); p.put("R110", 305, 285, "t"); p.wire("m8", (265, 320), (265, 285), "R110.0"); p.put("R111", 355, 285, "t"); p.wire("n4", "R110.1", "R111.0"); p.put("C71", 355, 250, "t"); p.wire("n4", (330, 285), (330, 250), "C71.0")
p.wire("o8", "C71.1", (395, 250), (395, 285)); p.wire("o8", "R111.1", (395, 285), (395, 320)); p.wire("o8", "C72.1", (395, 320), (395, 370)); p.wire("o8", "IC8A.2", (410, 370))
low_pass(p, 410, 370, "o8", "ic8b", "o8b", "ic9a", "o9a")
p.put("C77", 850, 390, "t"); p.wire("o9a", (815, 390), "C77.0"); p.wire("ret", "C77.1", (900, 390)); p.name("ret", (900, 390), "right")
p.zone("Expander", "blue", [560, 80], [[255, 155, 400, 100]], "Undoes the compressor: twice as loud in becomes four times as loud out. In the pauses it closes, and the hiss of the chips is gone.", tries=[("R105", 20, "quieter echoes that die away sooner")])
p.zone("How loud is it?", "amber", [330, 30], [[160, 45, 330, 100]], "The other half of the same chip, listening to its input.", tries=[("C67", 0.1, "grittier low notes: it follows every single wave")])
p.zone("Less treble", "pink", [80, 290], [[142, 230, 260, 200]], "The mirror image of the boost before the chips. The service manual prints 47k for R112; with that the treble would never come down again, so here it is 4.7k.", tries=[("R112", 10, "as printed in the manual: much brighter")])
p.zone("The last filter", "violet", [430, 265], [[412, 278, 408, 175]], "Once more the same four-stage filter.")
p.read("ex", 640, 180); p.read("o8", 400, 235)

p = Page("Mix", INSPECTOR, mix=[210, 200])
p.put("R118", 70, 100, "t"); p.name("o3", "R118.0", "left"); p.put("IC5A", 160, 110, "u"); p.wire("m5", "R118.1", "IC5A.1"); p.ground("IC5A.0"); p.put("R119", 160, 72, "t"); p.put("C78", 160, 28, "t"); p.wire("m5", (110, 100), (110, 72), "R119.0"); p.wire("m5", (110, 72), (110, 28), "C78.0"); p.wire("o5", "C78.1", (205, 28), (205, 72)); p.wire("o5", "R119.1", (205, 72), (205, 110))
p.put("P5A", 270, 130, "u"); p.wire("o5", "IC5A.2", "P5A.2"); p.ground("P5A.0"); p.put("R120", 340, 130, "t"); p.wire("dw", "P5A.1", "R120.0"); p.wire("m9", "R120.1", (610, 130))
p.put("P5B", 270, 270); p.name("ret", "P5B.0"); p.ground("P5B.2"); p.put("R121", 340, 270, "t"); p.wire("ew", "P5B.1", "R121.0"); p.put("R122", 410, 270, "t"); p.wire("fa", "R121.1", "R122.0"); p.put("R123", 500, 270, "t"); p.wire("fb", "R122.1", "R123.0"); p.wire("m9", "R123.1", (570, 270), (570, 130))
p.wire("fa", (375, 270), (375, 330), (70, 330)); p.wire("fb", (450, 270), (450, 330), (650, 330))
for k, x, n, c, r in (("a", 70, "fa", 79, 124), ("a", 170, "fa", 81, 126), ("a", 270, "fa", 83, 128), ("b", 470, "fb", 80, 125), ("b", 560, "fb", 82, 127), ("b", 650, "fb", 84, 129)):
    m = PARTS[f"C{c}"]["nodes"][1]; s = f"SW1_{m[1]}{k}"
    p.put(f"C{c}", x, 360); p.wire(n, (x, 330), (x, 340)); p.put(f"R{r}", x, 410); p.put(s, x + 45, 410); p.wire(m, f"C{c}.1", f"R{r}.0"); p.wire(m, (x, 385), (x + 45, 385), s + ".0"); p.ground(f"R{r}.1", s + ".1")
p.put("IC9B", 640, 140, "u"); p.ground("IC9B.0"); p.put("R130", 640, 90, "t"); p.put("C85", 640, 42, "t"); p.wire("m9", (590, 130), (590, 90), "R130.0"); p.wire("m9", (590, 90), (590, 42), "C85.0"); p.wire("o9", "C85.1", (690, 42), (690, 90)); p.wire("o9", "R130.1", (690, 90), (690, 140)); p.wire("o9", "IC9B.2", (710, 140))
p.put("C86", 730, 140, "t"); p.put("Tr22", 790, 140, "t"); p.wire("oy1", "C86.1", "Tr22.0"); p.put("C87", 850, 140, "t"); p.wire("oy2", "Tr22.1", "C87.0"); p.wire("out", "C87.1", (900, 140)); p.name("out", (900, 140), "right"); p.put("R131", 885, 180); p.wire("out", (885, 140), "R131.0"); p.ground("R131.1")
p.zone("Blend", "green", [320, 80], [[245, 95, 120, 75], [245, 235, 120, 70]], "Two tracks on one knob: only the dry sound at one end, only the echo at the other. How they meet in the middle is our guess: a little quieter than either alone.")
p.zone("Duller on long delays", "violet", [500, 225], [[318, 245, 170, 45], [45, 335, 660, 110]], "The range buttons also switch in two capacitors from 150 ms on, against the whistling the sampling leaves behind. A darker echo for a longer time, as from tape. The big resistors keep the buttons from clicking.", tries=[("C83 C84", 0.1, "a little brighter at 300 ms")])
p.read("o9", 700, 120)

p = Page("Sway, clock, supply", INSPECTOR, rate=[500, 50], depth=[770, 400], time=[225, 350], jitter=[430, 350])
p.put("IC10A_q", 150, 100, "b"); names(p, "up", ("neg", 150, 80)); p.put("IC10A", 350, 100, "b"); names(p, "up", ("neg", 350, 80)); p.wire("tq", (220, 100), (280, 100)); p.wire("pl", (80, 100), (50, 100), (50, 170))
p.put("R134", 250, 170, "tf"); p.wire("pl", "R134.1", (50, 170), (50, 220)); p.put("VR4f", 250, 220, "tf"); p.wire("pl", "VR4f.1", (50, 220)); p.put("R133", 50, 260); p.wire("pl", (50, 220), "R133.0"); p.ground("R133.1"); p.wire("sq", (420, 100), (480, 100)); p.wire("sq", (450, 100), (450, 170), "R134.0")
p.put("P6", 500, 100, "t"); p.wire("lf", "P6.1", (525, 80), (525, 100)); p.put("R135", 560, 100, "t"); p.wire("lf", "P6.2", "R135.0"); p.put("IC10B", 660, 110, "u"); p.wire("m10", "R135.1", "IC10B.1"); p.ground("IC10B.0"); p.put("C90", 660, 50, "t"); p.wire("m10", (600, 100), (600, 50), "C90.0"); p.wire("tri", "C90.1", (705, 50), (705, 110)); p.wire("tri", "IC10B.2", (740, 110)); p.wire("tri", (705, 110), (705, 220), "VR4f.0")
p.put("R136", 740, 140); p.wire("tri", (740, 110), "R136.0"); p.wire("tri", (740, 110), (880, 110), (880, 120)); p.put("D5", 790, 140, "u"); p.wire("tri", (790, 110), "D5.1"); p.wire("lg", (740, 160), (740, 190)); p.wire("lg", (740, 175), (790, 175)); p.wire("lg", (790, 175), (830, 175)); p.name("lg", (830, 175), "right"); p.wire("lg", (790, 160), (790, 190)); p.put("R137", 740, 210); p.put("D6", 790, 210); p.ground("R137.1", "D6.1")
p.put("R138", 880, 140); p.wire("ld", "R138.1", (880, 260)); p.put("Tr23", 850, 280, "b"); names(p, "left", ("lg", 780, 280)); p.wire("ls", (850, 300), (850, 320)); p.put("R139", 850, 350); p.wire("ls", (850, 320), "R139.0"); p.ground("R139.1"); p.put("P7", 790, 350, "f"); p.wire("ls", (850, 320), (790, 320), "P7.0"); p.ground("P7.2"); p.wire("md", "P7.1", (680, 350)); p.name("md", (680, 350), "left"); p.put("R140", 710, 390); p.wire("md", (710, 350), "R140.0"); p.ground("R140.1")
p.put("IC21", 130, 350, "b"); names(p, "up", ("khz", 130, 330)); names(p, "down", ("mod", 100, 370), ("md", 160, 370)); p.put("IC21_j", 330, 350, "b"); names(p, "up", ("unst", 330, 330))
p.put("PS1", 100, 460, "b"); names(p, "down", ("neg", 100, 480)); p.put("PS2", 250, 460, "b"); names(p, "down", ("pos", 250, 480)); p.put("IC7_ref", 400, 460, "b"); names(p, "down", ("vr", 400, 480))
p.zone("Up and down by itself", "green", [180, 30], [[60, 70, 380, 60], [545, 30, 145, 100]], "One amplifier ramps up until the other one turns it round, then down again: once in three seconds up to 15 times a second.", tries=[("C90", 2, "sways half as fast")])
p.zone("Round corners", "blue", [820, 60], [[725, 118, 90, 115], [775, 255, 150, 50]], "Diodes and a field-effect transistor hold back the tips of the ramp, so the pitch does not flip so suddenly.")
p.zone("Clock", "amber", [40, 300], [[55, 325, 350, 50]], "Not parts but what the clock does: 27 300 to 82 000 beats a second. The sway shifts it by a fixed amount, so it is deepest on long delays. The unsteadiness is our guess.")
p.zone("How far it sways", "pink", [640, 310], [[668, 325, 140, 55]], "A little makes a chorus. All of it is seasick on purpose: the pitch moves by several notes.", tries=[("R138", 4, "sways about half as far")])
p.read("tri", 715, 95)
save("rackdelay")
