#!/usr/bin/env python3
"""Lays out the ARP 2600's amplifier on four pages and writes arp2600_vca.json next to this file; see page.py."""
from page import Page, save, start

start("arp2600_vca")
INSPECTOR = [480, 470, 460, 107]

p = Page("Straight-line control", INSPECTOR, lin_amount=[65, 110], gain=[65, 220])
for pot, res, y, top, w in (("R187", "R191", 110, "lin", "s3"), ("R198", "R197", 220, "vp15", "s5")):
    p.put(pot, 130, y); p.name(top, pot + ".0"); p.ground(pot + ".2"); p.put(res, 230, y, "t"); p.wire(w, pot + ".1", res + ".0"); p.wire("sum", res + ".1", (320, y))
p.wire("sum", (320, 110), (320, 360)); p.put("R7", 380, 160, "t"); p.wire("sum", (320, 160), "R7.0"); p.read("sum", 330, 250)
p.put("Q3", 500, 160, "u"); p.wire("b3", "R7.1", "Q3.1"); p.put("CR1", 440, 130, "u"); p.wire("b3", (440, 160), "CR1.0")
p.put("R8", 510, 70); p.name("vp15", "R8.0"); p.wire("e3", "R8.1", "Q3.2"); p.put("CR2", 580, 130); p.wire("e3", "CR1.1", (510, 110)); p.wire("e3", (510, 110), "CR2.0"); p.ground("CR2.1")
p.put("R12", 510, 290); p.wire("c3", "Q3.0", "R12.0"); p.name("vn15", "R12.1", "down"); p.put("Q4", 600, 230, "u"); p.wire("c3", (510, 230), "Q4.1"); p.name("vn15", "Q4.0", "down")
p.put("R13", 740, 190, "t"); p.wire("neg", "Q4.2", (610, 190), "R13.0"); p.put("R11", 680, 130); p.name("vp15", "R11.0"); p.wire("neg", "R11.1", (680, 190)); p.read("neg", 655, 215)
p.put("R9", 420, 360, "t"); p.wire("sum", (320, 360), "R9.0"); p.put("R196", 540, 360, "t"); p.wire("lg", "R9.1", "R196.0"); p.wire("neg", "R196.1", (640, 360), (640, 190))
p.put("Q5", 820, 150); p.ground("Q5.1"); p.name("top", "Q5.0"); p.wire("e5", "R13.1", (830, 190), "Q5.2")
p.zone("Two controls added", "blue", [60, 300], [[165, 90, 175, 150]], "The jack and the slider 'gain' each send a current to the point 'sum', which the two transistors to the right hold still. So the two add up and don't disturb each other.")
p.zone("Turned round and doubled up", "violet", [345, 415], [[345, 40, 310, 300], [385, 340, 190, 40]], "Q3 and Q4 are a small amplifier made of two transistors. 10 V at the jack leave it as -9.8 V. R196 is ARP's trimmer: it sets how strong the control is.")
p.zone("Volts to current", "amber", [700, 250], [[705, 120, 145, 90]], "Q5 turns the voltage into a current, half a milliamp at 10 V. It opens only after the first quarter of a volt, so a fading envelope closes the amplifier completely.", tries=[("R13", 2, "half as loud with this control")])

p = Page("Exponential control", INSPECTOR, exp_amount=[65, 150])
p.put("R188", 130, 150); p.name("exp", "R188.0"); p.ground("R188.2"); p.put("R192", 230, 150, "t"); p.wire("s4", "R188.1", "R192.0")
p.put("R5", 460, 150, "t"); p.wire("x", "R192.1", (320, 150)); p.wire("x", (320, 150), "R5.0"); p.put("R2", 320, 90); p.name("vp15", "R2.0"); p.put("R3", 320, 210); p.name("vn15", "R3.1", "down"); p.wire("x", "R2.1", "R3.0"); p.put("R4", 390, 210); p.wire("x", (390, 150), "R4.0"); p.ground("R4.1")
p.put("Q1", 560, 150, "u"); p.wire("b1", "R5.1", "Q1.1"); p.ground("Q1.0"); p.put("R6", 570, 80); p.name("vp15", "R6.0"); p.wire("e1", "R6.1", "Q1.2"); p.put("Q2", 690, 115); p.wire("e1", (570, 115), "Q2.1"); p.name("top", "Q2.0"); p.ground("Q2.2")
p.read("x", 330, 135); p.read("e1", 590, 100)
p.zone("Made small", "blue", [190, 290], [[205, 60, 210, 200]], "A transistor doubles its current with every 18 thousandths of a volt. This divider makes a third of a volt at the jack into that much, and pulls the point below zero so that the amplifier is shut at rest.", tries=[("R4", 0.5, "opens more slowly: at 4 volts less than half as loud")])
p.zone("From volts to decibels", "amber", [520, 215], [[525, 55, 195, 140]], "Q2 gives the current. Q1 sits before it because it drifts with warmth just as much, the other way round. 4 volts open the amplifier, and ARP's envelopes give 10: with those the slider belongs a little above the middle.")

p = Page("The pair", [700, 400, 240, 170], level=[915, 280], level2=[45, 370])
p.put("R15", 80, 60); p.name("vp15", "R15.0"); p.put("CR3", 80, 130); p.put("CR4", 80, 190); p.put("CR5", 80, 250); p.wire("rail", "R15.1", "CR3.0"); p.wire("d3", "CR3.1", "CR4.0"); p.wire("d4", "CR4.1", "CR5.0"); p.ground("CR5.1")
p.put("Q6", 340, 100, "uf"); p.put("Q7", 420, 100, "u"); p.put("Q8", 420, 170, "u"); p.wire("rail", (80, 95), (160, 95), (160, 50), (430, 50), "Q7.2"); p.wire("rail", (330, 50), "Q6.2")
p.wire("m", "Q6.1", "Q7.1"); p.wire("m", (380, 100), (380, 135), (430, 135)); p.wire("m", "Q7.0", "Q8.2"); p.wire("top", "Q6.0", (330, 170), "Q8.1"); p.wire("top", (330, 170), (280, 170)); p.name("top", (280, 170), "left")
p.wire("tail", "Q8.0", (430, 235)); p.wire("tail", (330, 235), (540, 235)); p.put("Q9", 380, 280, "u"); p.put("Q10", 490, 280, "uf"); p.wire("tail", (390, 235), "Q9.2"); p.wire("tail", (480, 235), "Q10.2")
p.put("CR6", 330, 255, "u"); p.put("CR7", 540, 255, "u")
p.put("R186", 110, 370); p.name("in2", "R186.0"); p.ground("R186.2"); p.put("R190", 175, 370, "t"); p.wire("s2", "R186.1", "R190.0"); p.put("R16", 260, 280, "t"); p.wire("a2", "R190.1", (215, 370)); p.wire("a2", "R16.0", (215, 280), (215, 390)); p.put("R17", 215, 410); p.ground("R17.1")
p.put("R18", 265, 370, "t"); p.wire("a2", (215, 370), "R18.0"); p.name("w14", "R18.1", "right"); p.wire("bm", "R16.1", "Q9.1"); p.wire("bm", (330, 280), "CR6.0")
p.put("R20", 610, 280, "tf"); p.wire("bp", "Q10.1", "R20.1"); p.wire("bp", (540, 280), "CR7.0"); p.put("R189", 760, 280, "tf"); p.wire("a1", "R20.0", "R189.1"); p.put("R21", 690, 330); p.wire("a1", (690, 280), "R21.0"); p.ground("R21.1"); p.name("a1", (690, 280))
p.put("R185", 850, 280, "f"); p.wire("s1", "R189.0", "R185.1"); p.name("in", "R185.0"); p.ground("R185.2")
p.put("CR10", 390, 370); p.wire("ca", "Q9.0", "CR10.0"); p.put("Q11", 470, 340); p.wire("ca", (390, 340), "Q11.1"); p.put("Q12", 400, 430, "f"); p.wire("c12", "CR10.1", "Q12.0"); p.put("Q13", 470, 430)
p.wire("n", "Q10.0", "Q11.0"); p.wire("n", (480, 310), (560, 310)); p.name("n", (560, 310), "right"); p.wire("m2", "Q11.2", "Q13.0"); p.wire("m2", "Q12.1", "Q13.1"); p.wire("m2", (435, 430), (435, 395), (480, 395))
p.wire("low", "Q12.2", (390, 475), (600, 475)); p.wire("low", "Q13.2", (480, 475)); p.put("CR9", 600, 440); p.wire("low", "CR9.1", (600, 475)); p.put("CR8", 600, 385); p.wire("d8", "CR8.1", "CR9.0"); p.name("0", "CR8.0", "up"); p.put("R19", 540, 510); p.wire("low", (540, 475), "R19.0"); p.name("vn15", "R19.1", "down")
p.read("tail", 445, 222); p.read("rail", 175, 80)
p.zone("Copies the current", "amber", [480, 80], [[270, 60, 180, 140]], "The currents of both controls meet at 'top'. This mirror turns them round and hands them to the pair below. The 2 V rail feeds it and gives no more than 1.3 milliamps: that is as open as the amplifier gets.")
p.zone("The amplifier itself", "green", [560, 195], [[355, 225, 160, 85]], "Two transistors share the current. The sound tips it from one to the other: much current, loud sound.")
p.zone("Small enough for the pair", "pink", [660, 235], [[590, 255, 290, 105]], "Above some hundredths of a volt the pair rounds a wave off. 5 V arrive here as 11 thousandths, so this amplifier stays clean, cleaner than a vintage chip.", tries=[("R189", 0.2, "five times as much into the pair: louder and much rounder")])
p.zone("Takes one half from the other", "violet", [110, 500], [[355, 325, 145, 160]], "This mirror subtracts the left half from the right. What the two have in common, the control itself, cancels out. A trace of it stays: the soft thump when it opens.")

p = Page("Volts again", INSPECTOR)
p.put("R194a", 130, 110); p.name("a1", "R194a.0"); p.put("R194b", 130, 180); p.ground("R194b.1"); p.wire("w22", "R194a.1", "R194b.0"); p.put("R23", 210, 145, "t"); p.wire("w22", (130, 145), "R23.0"); p.put("C3", 290, 145, "t"); p.wire("h", "R23.1", "C3.0")
p.put("A1", 530, 155); p.wire("p", "C3.1", "A1.0"); p.put("R24", 350, 205); p.put("C6", 400, 205); p.put("C7", 450, 205); p.wire("p", (350, 145), "R24.0"); p.wire("p", (400, 145), "C6.0"); p.wire("p", (450, 145), "C7.0"); p.ground("R24.1", "C6.1")
p.wire("n", "A1.1", (480, 165), (480, 330)); p.wire("n", "C7.1", (450, 280), (480, 280)); p.wire("n", (410, 280), (450, 280)); p.name("n", (410, 280), "left"); p.put("R26", 550, 280, "t"); p.wire("n", (480, 280), "R26.0"); p.put("C5", 550, 330, "t"); p.wire("n", (480, 330), "C5.0")
p.put("R199", 710, 155, "t"); p.wire("o", "A1.2", "R199.0"); p.wire("o", "R26.1", (640, 280), (640, 155)); p.wire("o", "C5.1", (640, 330), (640, 280)); p.put("RL", 800, 205); p.wire("out", "R199.1", (800, 155), "RL.0"); p.name("out", (800, 155), "right"); p.ground("RL.1"); p.read("o", 655, 200)
for ref, node, y in (("VP", "vp15", 330), ("VN", "vn15", 385), ("R14", "w14", 440)):
    p.put(ref, 130, y, "b"); p.wire(node, (200, y), (215, y)); p.name(node, (215, y), "right")
p.zone("Volts again", "violet", [560, 385], [[495, 125, 160, 230]], "The pair leaves a current of up to a milliamp. R26 turns it into volts, and C5 takes the edge off far above what one hears.", tries=[("C5", 10, "a dull amplifier: everything above 3 kHz fades")])
p.zone("Stops the hiss through the back door", "blue", [90, 60], [[105, 85, 220, 125]], "A shut amplifier still lets a little of the highest tones slip past the transistors. ARP sends in the same amount upside down, so they cancel. The trimmer sets how much; we leave it in the middle.")
save("arp2600_vca")
