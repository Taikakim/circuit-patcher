#!/usr/bin/env python3
"""Lays out the Jupiter-4's oscillator on five pages and writes jp4_vco.json next to this file; see page.py."""
from page import Page, save, start

start("jp4_vco")
INSPECTOR = [480, 470, 460, 107]

p = Page("What sets the pitch", INSPECTOR, tune=[140, 250], vibrato=[240, 250])
p.put("R1", 300, 100, "t"); p.name("voct", "R1.0", "left"); p.wire("z", "R1.1", (400, 100))
p.put("CV", 180, 170, "b"); p.wire("fm", (110, 170), (95, 170)); p.name("fm", (95, 170)); p.put("R2", 320, 170, "t"); p.wire("vc", (250, 170), "R2.0"); p.wire("z", "R2.1", (400, 170))
p.wire("z", (400, 100), (400, 380)); p.put("IC1a", 520, 200); p.wire("z", (400, 210), "IC1a.1"); p.wire("0", "IC1a.0", (470, 190), (470, 230)); p.ground((470, 230))
p.put("R5", 470, 330, "t"); p.wire("z", (400, 330), "R5.0"); p.put("VR2", 570, 330, "t"); p.wire("r5", "R5.1", "VR2.0"); p.wire("b", "VR2.1", (650, 330), (650, 200))
p.put("R6", 610, 200, "t"); p.wire("k", "IC1a.2", "R6.0"); p.wire("b", "R6.1", (720, 200)); p.put("R6b", 720, 250); p.wire("b", (720, 200), "R6b.0"); p.ground("R6b.1"); p.wire("b", (720, 200), (780, 200)); p.name("b", (780, 200), "right"); p.read("b", 730, 170)
p.put("R3", 320, 380, "tf"); p.wire("z", "R3.0", (400, 380)); p.put("R4", 240, 380, "tf"); p.wire("r4", "R3.1", "R4.0"); p.put("VR1", 150, 380, "tf"); p.wire("r4b", "R4.1", "VR1.0"); p.name("l", "VR1.1", "left")
p.put("HOT", 800, 380, "b"); p.wire("b", (730, 380), (715, 380)); p.name("b", (715, 380)); p.wire("bh", (870, 380), (890, 380)); p.name("bh", (890, 380), "right")
for ref, node, y in (("PS1", "vp15", 60), ("PS2", "vn15", 110)):
    p.put(ref, 800, y, "b"); p.wire(node, (870, y), (885, y)); p.name(node, (885, y), "right")
p.zone("Everything that moves the pitch", "amber", [440, 60], [[380, 80, 40, 320]], "Keys, tuning and vibrato meet on this wire, each as a current, and simply add up. The key bends the pitch by one octave per volt.", tries=[("R1", 2, "the keys move the pitch half as far")])
p.zone("Twenty thousandths of a volt per octave", "violet", [440, 380], [[445, 305, 150, 50]], "The feedback of the mixer: it sets how much an octave is here. The trimmer makes twelve keys exactly one octave.")

p = Page("Volts into speed", INSPECTOR)
p.put("IC2a", 300, 250); p.put("IC2b", 420, 250, "f"); p.wire("bh", "IC2a.1", (280, 285)); p.name("bh", (280, 285), "down"); p.wire("0", "IC2b.1", (460, 250), (460, 270)); p.ground((460, 270))
p.put("R11", 310, 130); p.name("vp15", "R11.0"); p.wire("c1", "R11.1", "IC2a.0"); p.put("IC1b", 200, 200, "f"); p.wire("c1", (310, 210), "IC1b.1"); p.put("R9", 190, 150, "tf"); p.wire("g", "IC1b.0", (230, 150), "R9.0"); p.wire("0", "R9.1", (150, 150)); p.ground((150, 150))
p.put("C2", 200, 260, "t"); p.wire("y", "IC1b.2", (120, 200)); p.wire("y", (120, 200), (120, 390)); p.wire("y", (120, 260), "C2.0"); p.wire("c1", "C2.1", (250, 260), (250, 210))
p.put("R10", 250, 390, "t"); p.wire("y", (120, 390), "R10.0"); p.put("Q19", 350, 390, "u"); p.wire("q", "R10.1", "Q19.1"); p.put("RE", 410, 300); p.wire("e2", "IC2b.2", "RE.0"); p.wire("e", "IC2a.2", (310, 340)); p.wire("e", "RE.1", (410, 340)); p.wire("e", (310, 340), (410, 340)); p.wire("e", (360, 340), "Q19.2")
p.put("R7", 360, 460); p.wire("l", "Q19.0", "R7.0"); p.name("vn15", "R7.1", "down"); p.wire("l", (360, 430), (410, 430)); p.name("l", (410, 430), "right")
p.wire("s", "IC2b.0", (410, 170)); p.wire("s", (410, 170), (610, 170)); p.put("IC5b", 640, 180, "u"); p.ground("IC5b.0"); p.put("C1", 640, 110, "tf"); p.wire("s", (570, 170), (570, 110), "C1.1"); p.wire("w", "IC5b.2", (700, 180)); p.wire("w", (700, 180), (700, 110), "C1.0")
p.put("D1", 390, 60, "b"); p.wire("i", (320, 60), (290, 60)); p.name("i", (290, 60), "left"); p.wire("per", (400, 80), (400, 95)); p.name("per", (400, 95), "down"); p.put("R12b", 500, 60, "t"); p.wire("d1", (460, 60), "R12b.0"); p.wire("s", "R12b.1", (540, 60), (540, 170)); p.put("R12", 740, 180, "t"); p.wire("w", (700, 180), "R12.0"); p.wire("m", "R12.1", (790, 180)); p.put("Q1", 800, 260, "f"); p.wire("m", (790, 180), "Q1.0"); p.put("Q2", 870, 260); p.wire("m", "Q1.1", "Q2.1"); p.wire("m", (835, 260), (835, 210), (790, 210)); p.ground("Q1.2", "Q2.2"); p.wire("i", "Q2.0", (880, 200)); p.name("i", (880, 200)); p.read("w", 700, 210)
p.zone("Twice the current per octave", "blue", [130, 60], [[275, 225, 170, 90]], "The left transistor always draws the same current. A few thousandths of a volt between the two decide how much more or less the right one draws: every 20 of them double it. In the machine this chip heats itself, so that the weather can't put it out of tune.", tries=[("R7", 0.1, "high notes go flat: this resistor makes up for what the transistor loses at large currents")])
p.zone("Speeds up until it fits", "green", [520, 330], [[555, 90, 160, 115]], "The right transistor draws charge from this wire, and every pulse of the core brings some back. If too little comes back, the amplifier makes the core run faster. So the pitch depends on the length of a pulse, and on nothing else in the core.", tries=[("R12b", 2, "each pulse brings half as much, so there have to be twice as many: an octave up")])

p = Page("Pulses and counter", INSPECTOR, range=[80, 190], width=[80, 270], by_hand=[80, 360])
p.put("CORE", 500, 220); p.name("i", "CORE.0", "left"); p.name("ir", "CORE.4", "left"); p.put("RNG", 250, 190, "b"); p.wire("rg", (320, 190), "CORE.2"); p.put("PWC", 250, 250, "b"); p.wire("pw", (180, 250), (165, 250)); p.name("pw", (165, 250)); p.wire("pwc", (320, 250), "CORE.5")
p.put("C8", 370, 340); p.wire("c8", "CORE.6", (370, 280), "C8.0"); p.ground("C8.1"); p.put("C3", 470, 370); p.wire("c3", "CORE.10", "C3.0"); p.ground("C3.1", "CORE.3")
for n, k in (("per", 11), ("sq", 9), ("saw", 1), ("pu", 7), ("t", 8)): p.name(n, f"CORE.{k}", "right")
p.read("saw", 640, 215)
p.zone("One pulse per round", "blue", [560, 350], [[445, 345, 50, 50]], "This capacitor is emptied by the current from the page before and filled again at once. Each round starts one short pulse of always the same length. The pulses are far too fast for a note: 16 of them make one wave at 16', two at 2'.", tries=[("C3", 2, "nothing you can hear: the loop runs the core twice as hard and the pitch stays")])
p.zone("A sawtooth from a counter", "pink", [560, 60], [[345, 315, 50, 50]], "A counter divides the pulses. Its square is one output, exactly half up and half down. Whenever it falls, this capacitor is emptied, and then a current runs into it until the next time: a sawtooth.", tries=[("C8", 2, "the sawtooth half as tall")])

p = Page("How tall the sawtooth gets", INSPECTOR, range=[900, 70])
p.put("D3", 180, 130, "b"); p.wire("t", (110, 130), (90, 130)); p.name("t", (90, 130), "left"); p.wire("f", (180, 110), (180, 95)); p.name("f", (180, 95)); p.wire("v17", (180, 150), (180, 210)); p.wire("v17", (180, 210), (340, 210)); p.put("R17", 270, 270); p.wire("v17", (270, 210), "R17.0"); p.ground("R17.1"); p.put("R14", 360, 210, "t"); p.wire("f", "R14.1", (520, 210)); p.put("C6", 440, 270); p.wire("f", (440, 210), "C6.0"); p.ground("C6.1"); p.read("f", 440, 185)
p.wire("f", (520, 120), (520, 390)); p.name("f", (520, 120)); p.wire("ir", (860, 120), (860, 390)); p.wire("ir", (860, 250), (880, 250)); p.name("ir", (880, 250), "right")
for k, (y, rs) in enumerate(((120, ("R20", "R16")), (210, ("R19", "R15")), (300, ("R21",)), (390, ("R18",)))):
    sw = f"IC7{'abcd'[k]}"; p.put(sw, 800, y, "t"); p.put(rs[0], 590, y, "t"); p.wire("f", (520, y), rs[0] + ".0")
    if len(rs) == 2: p.put(rs[1], 690, y, "t"); p.wire(f"yy{k}", rs[0] + ".1", rs[1] + ".0")
    p.wire(f"y{k}", rs[-1] + ".1", sw + ".0"); p.wire("ir", sw + ".1", (860, y))
p.zone("More pulses, more current", "amber", [100, 350], [[415, 245, 50, 50]], "A higher note leaves less time for the sawtooth, so it needs more current to get as tall. The pulses are smoothed to a voltage that grows with the pitch, but not quite smooth: every pulse is a small bump in the sawtooth. Two of them per wave at 2' is what gives this machine's high octave its colour.", tries=[("C6", 10, "the sawtooth at 2' becomes nearly straight, but it takes longer to follow a new note")])
p.zone("One resistor per octave", "violet", [560, 40], [[570, 100, 140, 310]], "Each octave of the range switch gets its own resistor, because the counter gives it half as many pulses per wave.")

p = Page("Waves and sub-oscillator", INSPECTOR, wave=[430, 50], sub=[570, 400])
p.put("R25", 160, 110, "t"); p.name("saw", "R25.0", "left"); p.wire("x0", "R25.1", (270, 110)); p.put("R26", 270, 70, "u"); p.wire("x0", (270, 110), "R26.0"); p.name("vp15", "R26.1"); p.put("IC8a", 350, 110, "t"); p.wire("x0", (270, 110), "IC8a.0"); p.wire("mix", "IC8a.1", (500, 110))
p.put("R34", 160, 210, "t"); p.name("pu", "R34.0", "left"); p.wire("x1", "R34.1", (270, 210)); p.put("R33", 270, 175, "u"); p.wire("x1", (270, 210), "R33.0"); p.name("vp15", "R33.1"); p.put("IC8b", 350, 210, "t"); p.wire("x1", (270, 210), "IC8b.0"); p.put("R31", 440, 210, "t"); p.wire("x1b", "IC8b.1", "R31.0"); p.wire("mix", "R31.1", (500, 210))
p.put("IC8c", 350, 285, "t"); p.name("sq", "IC8c.0", "left"); p.put("R30", 440, 285, "t"); p.wire("x2", "IC8c.1", "R30.0"); p.wire("mix", "R30.1", (500, 285))
p.put("R35", 160, 350, "t"); p.name("su", "R35.0", "left"); p.wire("sf", "R35.1", (240, 350)); p.put("C9", 240, 390); p.wire("sf", (240, 350), "C9.0"); p.ground("C9.1"); p.put("IC8d", 350, 350, "t"); p.wire("sf", (240, 350), "IC8d.0"); p.put("R32", 440, 350, "t"); p.wire("x3", "IC8d.1", "R32.0"); p.wire("mix", "R32.1", (500, 350))
p.put("R36", 440, 420, "t"); p.name("noise", "R36.0", "left"); p.wire("mix", "R36.1", (500, 420)); p.wire("mix", (500, 110), (500, 420))
p.put("IC10", 150, 500); p.name("sq", "IC10.0", "left"); p.name("su", "IC10.1", "right"); p.name("vp15", "IC10.3"); p.ground("IC10.4"); p.put("R_nc", 320, 520, "t"); p.wire("nc", "IC10.2", "R_nc.0"); p.ground("R_nc.1")
p.put("C10", 560, 230, "t"); p.wire("mix", (500, 230), "C10.0"); p.put("IC9b", 700, 240, "u"); p.wire("n9", "C10.1", "IC9b.1"); p.ground("IC9b.0"); p.put("R28", 700, 150, "t"); p.wire("n9", (630, 230), (630, 150), "R28.0"); p.wire("out", "R28.1", (770, 150), (770, 240)); p.wire("out", "IC9b.2", (840, 240)); p.name("out", (840, 240), "right"); p.read("out", 780, 215)
p.zone("Which wave", "amber", [560, 60], [[330, 90, 40, 215]], "Switches let one of the three waves through to the mixer. The resistors behind them set how loud each is: the square is the quietest.", tries=[("R30", 0.5, "the square twice as loud")])
p.zone("One octave below", "green", [560, 320], [[215, 335, 50, 80]], "Half of this chip halves the square once more. Resistor and capacitor dull it, so it is full in the bass and fades on high notes.", tries=[("C9", 10, "it fades much earlier: under A 880 Hz it is only half as tall")])
save("jp4_vco")
