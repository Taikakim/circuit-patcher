#!/usr/bin/env python3
"""Lays out the one-tube band-pass filter on three pages and writes tube_vcf.json next to this file; see page.py."""
from page import Page, save, start

start("tube_vcf")
INSPECTOR = [480, 470, 460, 107]

p = Page("The tube", INSPECTOR, level=[45, 260], resonance=[830, 210])
p.name("in", (40, 200), "left"); p.put("VR1", 100, 220); p.wire("in", (40, 200), "VR1.0"); p.ground("VR1.2"); p.put("R1", 170, 220, "t"); p.wire("iw", "VR1.1", "R1.0"); p.put("V1", 360, 210); p.wire("g", "R1.1", "V1.1"); p.name("g", (290, 220))
p.put("R2", 230, 260); p.wire("g", (230, 220), "R2.0"); p.ground("R2.1"); p.put("R3", 360, 100); p.name("ht", "R3.0"); p.wire("pl", "R3.1", "V1.0"); p.put("C3", 560, 150, "t"); p.wire("pl", (360, 150), "C3.0"); p.wire("o", "C3.1", (640, 150)); p.name("o", (640, 150), "right")
p.put("R4", 360, 300); p.wire("k", "V1.3", "R4.0"); p.ground("R4.1"); p.put("C1", 420, 300); p.wire("k", (360, 260), (420, 260), "C1.0"); p.ground("C1.1")
p.put("VR2", 760, 210, "f"); p.wire("s", "V1.2", "VR2.1"); p.put("C2", 560, 260); p.wire("s", (560, 210), "C2.0"); p.ground("C2.1"); p.put("R5", 760, 130); p.name("ht", "R5.0"); p.wire("qt", "R5.1", "VR2.0"); p.put("R6", 760, 280); p.wire("qb", "VR2.2", "R6.0"); p.ground("R6.1")
p.put("HT", 110, 60, "b"); p.wire("ht", (180, 60), (220, 60)); p.name("ht", (220, 60), "right")
p.zone("Hardly awake", "blue", [30, 370], [[325, 165, 70, 160]], "A tube for microphones and tape heads, run far below its usual voltages. It makes the signal up to 85 times bigger and turns it over. What comes out goes back to its grid through the network on the next page.")
p.zone("Resonance", "green", [480, 330], [[735, 105, 55, 200]], "The second grid pulls the electrons up. The more volts it gets, the more the tube amplifies, and the narrower the band becomes. Between 16 and 18 V the filter starts to whistle by itself.")
p.read("s", 480, 195); p.read("k", 440, 262); p.read("pl", 380, 135)

p = Page("Twin T", [500, 475, 440, 100], range=[790, 110])
rows = [50, 105, 160, 215]
for cap, (left, right), x in (("C4", ("g", "x"), 130), ("C5", ("x", "o"), 490)):
    for n, y in enumerate(rows):
        r = f"{cap}{'abcd'[n]}"; p.put(r, x + 50, y, "t"); p.wire(left, (x, y), f"{r}.0")
        if n == 0:
            p.wire(right, f"{r}.1", (x + 170, y))
        else:
            s = f"S{cap[1]}{n}"; p.put(s, x + 120, y, "t"); p.wire(f"{cap.lower()}{n}", f"{r}.1", f"{s}.0"); p.wire(right, f"{s}.1", (x + 170, y))
p.wire("g", (130, 50), (130, 370)); p.wire("x", (300, 50), (300, 215)); p.wire("x", (490, 50), (490, 215)); p.wire("o", (660, 50), (660, 370)); p.wire("x", (300, 132), (490, 132))
p.wire("x", (395, 132), (395, 245)); p.wire("x", (350, 245), (470, 245)); p.put("R9", 350, 280); p.wire("x", (350, 245), "R9.0"); p.ground("R9.1"); p.put("V2_ldr", 470, 280, "b"); p.wire("x", (470, 245), (470, 260))
p.wire("q1", (540, 272), (560, 272)); p.name("q1", (560, 272), "right"); p.wire("h1", (540, 290), (560, 290)); p.name("h1", (560, 290), "right")
p.name("g", (130, 290), "left"); p.name("o", (660, 290), "right"); p.put("R8", 210, 370, "tf"); p.wire("g", (130, 370), "R8.1"); p.put("R7", 580, 370, "tf"); p.wire("o", "R7.0", (660, 370)); p.wire("r", "R8.0", "R7.1")
for n, x in enumerate((270, 330, 390, 450)):
    r = f"C6{'abcd'[n]}"; p.put(r, x, 405); p.wire("r", (x, 370), f"{r}.0")
    if n == 0:
        p.ground(f"{r}.1")
    else:
        s = f"S6{n}"; p.put(s, x, 455); p.wire(f"c6{n}", f"{r}.1", f"{s}.0"); p.ground(f"{s}.1")
p.zone("The one tone that does not come back", "violet", [690, 330], [[120, 30, 550, 480]], "Two ways back from the output to the grid: high tones go over the capacitors at the top, low ones over the resistors below. What comes back works against the input, so highs and lows cancel themselves. For one tone in between the two ways arrive exactly opposite, nothing comes back, and only this tone gets the tube's whole strength.",
       tries=[("C4a C4b C4c C4d C5a C5b C5c C5d C6a C6b C6c C6d", 2, "All of them twice as big: an octave lower")])
p.zone("Tuning", "amber", [690, 250], [[320, 255, 225, 60]], "Only this resistance to ground moves the tone. It is a light-dependent resistor, see the next page. From 30k down to almost nothing is less than one octave, and more is not in it: that is why there is a range switch.")
p.read("x", 405, 230)

p = Page("Light and output", INSPECTOR, cutoff=[150, 165], cv_amount=[55, 165])
p.name("cv", (40, 110), "left"); p.wire("cv", (40, 110), (80, 110)); p.put("LAMP", 150, 110, "b"); p.wire("lamp", (220, 110), (330, 110)); p.put("V2_on", 400, 110, "b"); p.put("V2_trap", 400, 230, "b"); p.wire("lamp", (300, 110), (300, 230), (330, 230))
p.wire("q1", (470, 110), (640, 110)); p.name("q1", (640, 110), "right"); p.put("V2_mem", 560, 150); p.wire("q1", (560, 110), "V2_mem.0"); p.ground("V2_mem.1")
p.wire("h1", (470, 230), (660, 230)); p.name("h1", (660, 230), "right"); p.put("V2_slow", 550, 270); p.wire("h1", (550, 230), "V2_slow.0"); p.ground("V2_slow.1"); p.put("V2_hold", 610, 270); p.wire("h1", (610, 230), "V2_hold.0"); p.ground("V2_hold.1"); p.wire("h1", (500, 230), (500, 170), (400, 170), (400, 130))
p.name("o", (60, 370), "left"); p.wire("o", (60, 370), (110, 370)); p.put("R10", 130, 370, "t"); p.wire("out", "R10.1", (320, 370)); p.name("out", (320, 370), "right"); p.put("R11", 230, 410); p.wire("out", (230, 370), "R11.0"); p.ground("R11.1")
p.zone("A lamp turns the knob", "pink", [700, 60], [[325, 85, 150, 165]], "Knob and jack only set how bright a tiny lamp glows. Next to it sits a resistor made of a material that conducts in the light. It answers within a few thousandths of a second when the light comes on, and takes longer to forget it: quick envelopes come out rounded.")
p.read("q1", 480, 95); p.read("lamp", 230, 95)
save("tube_vcf")
