#!/usr/bin/env python3
"""Lays out the low-pass gate on four pages and writes lowpass_gate.json next to this file; see page.py."""
from page import Page, save, start

start("lowpass_gate")
INSPECTOR = [480, 470, 460, 107]

p = Page("Gate", INSPECTOR, mode=[290, 300], resonance=[520, 425])
p.put("C6", 100, 150, "t")
p.wire("in", (50, 150), "C6.0"); p.name("in", (50, 150), "left"); p.put("R9", 65, 190); p.wire("in", (65, 150), "R9.0"); p.ground("R9.1")
p.put("U1a", 190, 160); p.wire("ia", "C6.1", "U1a.0"); p.put("R10", 128, 190); p.wire("ia", (128, 150), "R10.0"); p.ground("R10.1")
p.put("R11", 190, 220, "tf"); p.wire("im", "U1a.1", (160, 240)); p.wire("im", (160, 220), "R11.1"); p.put("R12", 160, 260); p.put("S_gain", 160, 320); p.wire("s1", "R12.1", "S_gain.0"); p.ground("S_gain.1")
p.wire("io", "U1a.2", (270, 160)); p.wire("io", (232, 160), (232, 220), "R11.0")
p.put("V1_ldr", 340, 160, "b"); p.put("V2_ldr", 570, 160, "b"); p.wire("mid", (410, 160), (500, 160)); p.wire("fo", (640, 160), (800, 160))
for n, x in ((1, 340), (2, 570)):
    for node, dx in ((f"q{n}", -25), (f"h{n}", 25)):
        p.wire(node, (x + dx, 180), (x + dx, 200)); p.name(node, (x + dx, 200), "down")
p.put("C7", 418, 200); p.wire("mid", (418, 160), "C7.0"); p.ground("C7.1"); p.put("C8", 458, 200); p.wire("mid", (458, 160), "C8.0"); p.put("S_res", 458, 260); p.wire("s5", "C8.1", "S_res.0")
p.put("C9", 655, 200); p.wire("fo", (655, 160), "C9.0"); p.ground("C9.1"); p.put("R13", 692, 200); p.wire("fo", (692, 160), "R13.0"); p.ground("R13.1")
p.put("R16", 754, 200); p.wire("fo", (754, 160), "R16.0"); p.put("S_load", 754, 260); p.wire("s3", "R16.1", "S_load.0"); p.ground("S_load.1")
p.put("U1c", 830, 170); p.put("R14", 830, 230, "t"); p.wire("om", "U1c.1", (800, 230), "R14.0"); p.wire("oo", "U1c.2", (870, 170)); p.wire("oo", (866, 170), (866, 230), "R14.1")
p.put("R15", 890, 170, "t"); p.wire("out", "R15.1", (922, 170)); p.name("out", (922, 170))
p.put("U1d", 640, 340, "f"); p.wire("oo", (866, 230), (866, 330), "U1d.0"); p.wire("ro", "U1d.2", (458, 340), "S_res.1")
p.put("RV_res", 640, 395, "tf"); p.wire("rm", "U1d.1", (690, 350), (690, 375), "RV_res.1"); p.wire("ro", (590, 340), (590, 440)); p.wire("ro", "RV_res.2", (590, 395))
p.put("R18", 735, 425); p.wire("rb", "RV_res.0", (735, 395), "R18.0"); p.ground("R18.1"); p.put("C10", 640, 440, "tf"); p.wire("rm", (690, 375), (690, 440), "C10.0"); p.wire("ro", "C10.1", (590, 440))
p.zone("Input", "green", [90, 108], [[45, 128, 195, 225]], "Passes the wave on as it is. With the mode knob at 0, a switch adds R12: twice as loud, because the volume control later on costs some.",
       tries=[("R12", 0.5, "half as loud again, with the mode knob at 0")])
p.zone("Two resistors made of light", "blue", [330, 108], [[265, 130, 410, 95]], "Each box is a resistor that sees an LED: 10 megohms in the dark, a few kilohms in full light. Together with the capacitors they let less treble through the darker it gets, and at the very end also less of everything. "
       "Mode 0 is volume only, 1 both, 2 brightness only.", tries=[("C8 C9", 2, "an octave lower, with the mode knob at 2")])
p.zone("Volume control", "violet", [700, 108], [[736, 172, 55, 120]], "Only with the mode knob at 0: R16 pulls the wave down as soon as the light fades, long before the treble goes.", tries=[("R16", 3, "with the mode knob at 0, the tail stays three times louder")])
p.zone("Resonance", "pink", [560, 300], [[575, 312, 210, 145]], "Works with the mode knob at 2: the output goes back through C8, at most twice as large. From about two thirds of the knob on, it whistles by itself, and the pitch follows the light.",
       tries=[("R18", 3, "never whistles")])
p.read("mid", 425, 148); p.read("oo", 870, 285)

p = Page("LED driver", INSPECTOR, offset=[50, 330], glow=[400, 70], depth=[508, 185], deep=[508, 280])
p.put("R5", 130, 220, "t"); p.wire("co", (50, 220), "R5.0"); p.name("co", (50, 220), "left"); p.put("R4", 120, 170, "tf"); p.put("C5", 180, 170, "tf"); p.wire("co", (80, 220), (80, 170), "R4.1"); p.wire("c5", "R4.0", "C5.1")
p.wire("sum", "C5.0", (230, 170)); p.wire("sum", "R5.1", (230, 220)); p.wire("sum", (230, 220), (300, 220)); p.wire("sum", (230, 330), (230, 130), (310, 130))
p.put("RV_off", 120, 330); p.name("vp15", "RV_off.0"); p.ground("RV_off.2"); p.put("R3", 180, 330, "t"); p.wire("ow", "RV_off.1", "R3.0"); p.wire("sum", "R3.1", (230, 330))
p.put("U1b", 330, 230, "u"); p.put("R8", 300, 280); p.wire("pb", "U1b.0", "R8.0"); p.ground("R8.1")
p.put("TP1", 330, 130, "t"); p.wire("sum", (290, 130), (290, 110), "TP1.1"); p.put("R7", 410, 130, "t"); p.wire("t1", "TP1.2", "R7.0");
p.put("TP2", 330, 180, "t"); p.wire("sum", (262, 220), (262, 180), "TP2.0"); p.wire("sum", (290, 180), (290, 160), "TP2.1"); p.put("S1", 410, 180, "t"); p.wire("t2", "TP2.2", "S1.0"); p.wire("drv", "S1.1", (450, 180), (450, 390))
p.wire("drv", "U1b.2", (450, 230)); p.put("D1", 775, 175, "b"); p.put("R17", 665, 170); p.wire("z", "R7.1", (775, 130), (775, 155)); p.wire("z", (665, 130), "R17.0"); p.ground("R17.1")
for ref, y in (("V1_led", 170), ("V1_rs", 220), ("V2_led", 270), ("V2_rs", 320), ("R6", 370)):
    p.put(ref, 560, y)
p.wire("z", (560, 130), "V1_led.0")
for node, a, b in (("j1", "V1_led", "V1_rs"), ("led2", "V1_rs", "V2_led"), ("j2", "V2_led", "V2_rs"), ("led3", "V2_rs", "R6")):
    p.wire(node, a + ".1", b + ".0"); p.name(node, a + ".1", "left")
p.wire("drv", "R6.1", (450, 390))
p.zone("Offset", "green", [70, 385], [[85, 300, 130, 75]], "A standing voltage on top of the jacks. The resting light sets how closed the gate is, and how quickly it wakes up.")
p.zone("A small push", "violet", [95, 130], [[90, 150, 125, 45]], "A sharp edge gets through here a little stronger, for about a millisecond.")
p.zone("Late, then all at once", "amber", [650, 90], [[640, 118, 215, 90], [305, 100, 140, 48]], "The amplifier sends just enough current through the LEDs to hold their upper end in balance with the input. Until it reaches about -3.5 V that is a trickle: the LEDs hardly glow. "
       "Then the zener diode opens, the balance is lost, and the current shoots up. That is the snap. The first trimmer (glow) sets how early it comes.")
p.zone("The two LEDs", "blue", [645, 235], [[545, 145, 85, 200]], "The LEDs of both vactrols, one after the other, so they glow alike. LED current: 0.04 mA at rest as this opens, 11 mA at the most.")
p.zone("Limit", "pink", [610, 400], [[545, 347, 85, 48]], "Keeps the LEDs alive.", tries=[("R6", 2, "about half the light at most")])
p.zone("Deep", "green", [398, 212], [[305, 153, 140, 48]], "Lets the amplifier hold itself back: much less light for the same voltage, so softer and duller notes that never open all the way. The second trimmer (depth) sets how much.")
p.read("z", 600, 118); p.read("drv", 455, 330)

p = Page("Control voltages", INSPECTOR, cv1_amount=[50, 90], cv2_amount=[300, 310])
p.put("RV_cv1", 130, 90); p.name("cv1", "RV_cv1.0"); p.ground("RV_cv1.2"); p.put("R28", 200, 90, "t"); p.wire("w1", "RV_cv1.1", "R28.0");
p.put("R23", 110, 250, "t"); p.name("cv2", "R23.0", "left"); p.put("U2a", 200, 260, "u"); p.wire("vm", "R23.1", "U2a.1"); p.ground("U2a.0"); p.put("R20", 200, 200, "t"); p.wire("vm", (150, 250), (150, 200), "R20.0"); p.wire("vi", "R20.1", (245, 200), (245, 260), "U2a.2")
p.put("RV_cv2", 300, 220, "u"); p.wire("vi", (245, 200), "RV_cv2.2"); p.name("cv2", "RV_cv2.0", "down"); p.put("R27", 360, 220, "t"); p.wire("w2", "RV_cv2.1", "R27.0")
p.wire("sm", "R28.1", (410, 90), (410, 220), "R27.1"); p.put("U2d", 490, 160, "u"); p.wire("sm", (410, 150), "U2d.1"); p.ground("U2d.0"); p.put("R30", 490, 100, "t"); p.wire("sm", (410, 100), "R30.0"); p.wire("so", "R30.1", (540, 100), (540, 160)); p.wire("so", "U2d.2", (560, 160))
p.put("R31", 580, 160, "t"); p.put("U2c", 690, 170, "u"); p.wire("tm", "R31.1", "U2c.1"); p.ground("U2c.0"); p.put("R33", 690, 110, "t"); p.wire("tm", (630, 160), (630, 110), "R33.0"); p.wire("co", "R33.1", (740, 110), (740, 170)); p.wire("co", "U2c.2", (780, 170)); p.name("co", (780, 170), "right")
p.put("VP", 640, 320, "b"); p.wire("vp15", (640, 300), (640, 280)); p.name("vp15", (640, 280)); p.put("VN", 810, 320, "b"); p.wire("vn15", (810, 300), (810, 280)); p.name("vn15", (810, 280))
p.zone("CV 1", "green", [140, 40], [[90, 55, 135, 70]], "A plain volume knob for this voltage. An envelope of 5 to 8 V opens the gate all the way.", tries=[("R28", 2, "this jack counts half")])
p.zone("CV 2, either way up", "violet", [150, 160], [[85, 178, 300, 112]], "One end of the knob gets the voltage as it is, the other end upside down. In the middle they cancel; to the left a rising voltage closes the gate.")
p.zone("Adds up", "blue", [560, 60], [[420, 78, 335, 125]], "Adds both jacks. The sum comes out upside down, so the next amplifier turns it back.", tries=[("R30", 2, "both jacks count double")])
p.read("so", 545, 135); p.read("co", 745, 140)

p = Page("Inside the vactrols", INSPECTOR)
for n, y, hi, lo in ((1, 20, "j1", "led2"), (2, 240, "j2", "led3")):
    on, trap = f"V{n}_on", f"V{n}_trap"; q, h = f"q{n}", f"h{n}"
    p.put(on, 300, y + 40, "b"); p.put(trap, 300, y + 130, "b")
    p.wire(hi, (110, y + 30), (230, y + 30)); p.name(hi, (110, y + 30), "left"); p.wire(hi, (170, y + 30), (170, y + 120), (230, y + 120))
    p.wire(lo, (110, y + 50), (230, y + 50)); p.name(lo, (110, y + 50), "left"); p.wire(lo, (200, y + 50), (200, y + 140), (230, y + 140))
    p.wire(q, (370, y + 40), (560, y + 40)); p.name(q, (560, y + 40), "right"); p.put(f"V{n}_mem", 450, y + 65); p.wire(q, (450, y + 40), f"V{n}_mem.0"); p.ground(f"V{n}_mem.1")
    p.wire(h, (370, y + 130), (560, y + 130)); p.name(h, (560, y + 130), "right"); p.wire(h, (400, y + 130), (400, y + 95), (300, y + 95), (300, y + 60))
    p.put(f"V{n}_slow", 440, y + 160); p.wire(h, (440, y + 130), f"V{n}_slow.0"); p.ground(f"V{n}_slow.1"); p.put(f"V{n}_hold", 510, y + 160); p.wire(h, (510, y + 130), f"V{n}_hold.0"); p.ground(f"V{n}_hold.1")
    p.read(q, 510, y + 28); p.read(h, 460, y + 118)
p.zone("Not real parts", "pink", [700, 60], [[215, 35, 170, 135], [215, 255, 170, 135]], "This page is not on the board. The boxes and capacitors stand in for what light does inside the light-dependent resistor, set to match the curves in the data sheet of the VTL5C3. The light comes from the LEDs' current on the page before.")
p.zone("Free electrons", "blue", [640, 100], [[425, 50, 105, 65], [425, 270, 105, 65]], "Light knocks electrons loose, and they carry current: the resistance falls. In the dark they find their places again, but the fewer are left, the longer that takes. So a note first drops quickly and then lingers.", tries=[("V1_mem V2_mem", 0.33, "the tail is gone three times sooner")])
p.zone("Holes", "amber", [640, 160], [[425, 140, 135, 65], [425, 360, 135, 65]], "The empty places left behind. They also carry some current, and are gone within a few milliseconds: the quick first part of the fall.")
save("lowpass_gate")
