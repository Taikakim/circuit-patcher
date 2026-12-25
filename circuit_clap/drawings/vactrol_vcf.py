#!/usr/bin/env python3
"""Lays out the vactrol filter on three pages and writes vactrol_vcf.json next to this file; see page.py and acid_bassline.py."""
from page import Page, save, start

start("vactrol_vcf")
INSPECTOR = [480, 470, 460, 107]

p = Page("Filter", INSPECTOR, resonance=[165, 320])
p.put("R4", 60, 150, "t"); p.name("in", "R4.0"); p.wire("ia", "R4.1", (150, 150)); p.put("R1", 110, 190); p.wire("ia", (110, 150), "R1.0"); p.ground("R1.1")
p.put("U3_ldr", 220, 150, "b"); p.put("U4_ldr", 450, 150, "b"); p.wire("fa", (290, 150), (380, 150)); p.wire("fb", (520, 150), (580, 150))
for n, x in (("l1", 220), ("l2", 450)):
    p.wire(n, (x, 170), (x, 190)); p.name(n, (x, 190), "down")
p.put("C6", 545, 190); p.wire("fb", (545, 150), "C6.0"); p.ground("C6.1"); p.put("C5", 335, 190); p.wire("fa", (335, 150), "C5.0")
p.put("RV_res", 240, 320); p.name("fo", "RV_res.0"); p.ground("RV_res.2"); p.wire("rw", "RV_res.1", (335, 320), "C5.1")
p.put("U1b", 610, 160); p.wire("fo", "U1b.2", (740, 160)); p.wire("fm", "U1b.1", (572, 170), (572, 335))
for ref, how, y in (("D2", "tf", 220), ("D3", "t", 265), ("R2", "tf", 310)):
    p.put(ref, 630, y, how); left, right = ("1", "0") if how == "tf" else ("0", "1")
    p.wire("fm", (572, y), f"{ref}.{left}"); p.wire("fo", f"{ref}.{right}", (690, y))
p.wire("fo", (690, 160), (690, 310)); p.name("fo", (690, 160)); p.put("R7", 572, 360); p.wire("fm", (572, 335), "R7.0"); p.ground("R7.1")
p.put("U1a", 770, 170); p.wire("om", "U1a.1", (725, 180), (725, 270)); p.put("R8", 770, 240, "tf"); p.wire("om", (725, 240), "R8.1"); p.wire("oo", "R8.0", (820, 240), (820, 170)); p.put("R6", 725, 290); p.ground("R6.1")
p.put("R12", 860, 170, "t"); p.wire("oo", "U1a.2", "R12.0"); p.wire("out", "R12.1", (900, 170)); p.name("out", (900, 170), "right")
p.zone("Two resistors made of light", "blue", [150, 100], [[145, 122, 425, 95]],
       "Each box is a resistor that sees an LED. More light, less resistance, a higher cutoff. With the two capacitors that makes 12 dB per octave.",
       tries=[("C5 C6", 2, "an octave lower")])
p.zone("Resonance", "pink", [215, 255], [[205, 270, 150, 85]],
       "Part of the amplified wave goes back through C5. At the end of the knob the filter whistles, but only up to about 3 kHz.")
p.zone("Gain, held in by two LEDs", "amber", [560, 100], [[558, 122, 145, 265]],
       "The filter needs to amplify a little more than three times to whistle. If the wave gets too big, the LEDs start to conduct (and light up) and hold it. Even dark they swallow some of the highest notes, and with them the whistle.",
       tries=[("R7", 1.5, "too little gain: no whistle at all"), ("R2 R7", 0.2, "it whistles past 10 kHz")])
p.zone("Output", "green", [800, 128], [[712, 145, 210, 180]],
       "Makes up for the input, where R4 and R1 shrink the wave 19 times. Light-dependent resistors distort when they see much more than that.")
for n, x, y in (("fa", 340, 138), ("fb", 525, 205), ("oo", 825, 205)):
    p.read(n, x, y)

p = Page("Control", INSPECTOR, cutoff=[40, 100], cv_amount=[40, 210], range=[390, 215], offset=[390, 320])
for pot, top, r, wiper, y in (("RV_cut", "vp", "R14", "cw", 100), ("RV_cv", "cv", "R16", "vw", 210)):
    p.put(pot, 120, y); p.name(top, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 210, y, "t"); p.wire(wiper, f"{pot}.1", f"{r}.0"); p.wire("cm", f"{r}.1", (270, y))
p.wire("cm", (270, 100), (270, 210)); p.put("U2b", 340, 160, "u"); p.wire("cm", (270, 150), "U2b.1"); p.ground("U2b.0")
p.put("R13", 340, 100, "t"); p.wire("cm", (270, 100), "R13.0"); p.wire("co", "R13.1", (400, 100), (400, 160)); p.wire("co", "U2b.2", (470, 160), (470, 195))
p.put("RV2", 470, 215); p.ground("RV2.2"); p.put("RV1", 470, 320); p.name("vn", "RV1.0"); p.ground("RV1.2")
for pot, r, wiper, y in (("RV2", "R11", "rgw", 215), ("RV1", "R10", "ofw", 320)):
    p.put(r, 550, y, "t"); p.wire(wiper, f"{pot}.1", f"{r}.0"); p.wire("lm", f"{r}.1", (610, y))
p.wire("lm", (610, 160), (610, 320)); p.put("U2a", 690, 225, "u"); p.wire("lm", (610, 215), "U2a.1"); p.ground("U2a.0")
p.put("R9", 690, 160, "t"); p.wire("lm", (610, 160), "R9.0"); p.wire("led", "R9.1", (750, 160), (750, 225)); p.wire("led", "U2a.2", (800, 225)); p.name("led", (800, 225), "right")
p.zone("Knob plus modulation", "amber", [80, 40], [[75, 58, 345, 185]],
       "Both are added up as currents. The sum comes out upside down, and the next amplifier turns it back.",
       tries=[("R16", 2, "modulation counts half")])
p.zone("Matching it to your LEDs", "violet", [440, 118], [[425, 130, 140, 235]],
       "No two home-made vactrols are alike. Offset sets how much the LEDs glow at the lowest cutoff, range how far the knob goes.")
p.zone("LED driver", "blue", [625, 118], [[598, 132, 235, 130]],
       "Below about 2 V the LEDs are dark and the filter is shut. All the sweeping happens between 2 and 5 V here.")
for n, x, y in (("co", 405, 148), ("led", 755, 190), ("rgw", 495, 240)):
    p.read(n, x, y)

p = Page("Inside the vactrols", INSPECTOR)
for u, r, k, y in (("U3", "R3", 1, 55), ("U4", "R5", 2, 250)):
    p.put(f"{u}_led", 100, y + 30); p.name("led", f"{u}_led.0"); p.put(f"{u}_rs", 100, y + 80); p.put(r, 100, y + 130); p.ground(f"{r}.1")
    p.wire(f"d{k}", f"{u}_led.1", f"{u}_rs.0"); p.wire(f"k{k}", f"{u}_rs.1", f"{r}.0")
    p.put(f"{u}_lag", 290, y + 80, "b"); p.wire(f"d{k}", (100, y + 55), (250, y + 55), (250, y + 60)); p.wire(f"k{k}", (100, y + 105), (250, y + 105), (250, y + 100))
    p.wire(f"l{k}", (360, y + 80), (470, y + 80)); p.name(f"l{k}", (470, y + 80), "right"); p.put(f"{u}_mem", 420, y + 115); p.wire(f"l{k}", (420, y + 80), f"{u}_mem.0"); p.ground(f"{u}_mem.1")
    p.read(f"k{k}", 110, y + 170); p.read(f"l{k}", 425, y + 68)
p.zone("LED", "amber", [560, 90], [[70, 60, 100, 155], [70, 255, 100, 155]],
       "The brightness follows the current: 1 V across R3 is 1 mA.")
p.zone("A resistor with a memory", "blue", [560, 130], [[212, 100, 285, 120], [212, 295, 285, 120]],
       "A light-dependent resistor needs time to notice: here 20 ms for more light, 30 ms for less. So a sharp envelope comes out soft, which is why vactrols "
       "sound like something being struck. The box is a stand-in for that, not a part you can buy.",
       tries=[("U3_mem U4_mem", 0.1, "ten times quicker: the softness is gone")])

save("vactrol_vcf")
