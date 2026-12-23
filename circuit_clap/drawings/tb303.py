#!/usr/bin/env python3
"""Lays out the TB-303 sound board on four pages and writes tb303.json next to this file. Positions are chosen by hand; pins come
from the parts list, so a wire can start at "Q12A.0" (first node of that part). The Rust test
`a_drawing_connects_exactly_what_the_parts_list_connects` checks the result."""
import json, pathlib

HERE = pathlib.Path(__file__).parent
PARTS = {p["ref"]: p for p in json.loads((HERE / "../../circuit_engine/circuits/tb303.json").read_text())["parts"]}
PINS = {"npn": [(10, -20), (-20, 0), (10, 20)], "pot": [(0, -20), (20, 0), (0, 20)]}
PINS["pnp"] = PINS["npn"]
pages = []


class Page:
    def __init__(self, name, inspector, **knobs):
        self.d = dict(name=name, size=[960, 585], inspector=inspector, knobs=knobs, parts={}, wires=[], flags=[], readings=[])
        pages.append(self.d)

    def put(self, ref, x, y, how=""):
        """how: t = quarter turn, f = mirrored left-right, u = upside down, b = box"""
        names = dict(t="turn", f="flip", u="up", b="boxed")
        self.d["parts"][ref] = {"at": [x, y], **{names[c]: True for c in how}}

    def at(self, p):
        if not isinstance(p, str):
            return list(p)
        ref, n = p.split(".")
        place, part = self.d["parts"][ref], PARTS[ref]
        x, y = PINS.get(part["kind"], [(0, -20), (0, 20)])[int(n)]
        if place.get("turn"):
            x, y = y, -x
        return [place["at"][0] + (-x if place.get("flip") else x), place["at"][1] + (-y if place.get("up") else y)]

    def wire(self, node, *points):
        """Points are pins or positions; a slanted step gets a corner (sideways first)."""
        path = [self.at(points[0])]
        for p in map(self.at, points[1:]):
            if p[0] != path[-1][0] and p[1] != path[-1][1]:
                path.append([p[0], path[-1][1]])
            path.append(p)
        self.d["wires"].append(dict(node=node, path=path))

    def name(self, node, p, side="up"):
        self.d["flags"].append(dict(node=node, at=self.at(p), side=side))

    def ground(self, *pins):
        for p in pins:
            self.name("0", p, "down")

    def read(self, node, x, y, side="right"):
        self.d["readings"].append(dict(node=node, at=[x, y], side=side))


p = Page("Waveform and filter", [15, 455, 440, 122], square=[530, 245])
p.put("Q28", 90, 75); p.wire("saw", (90, 30), (90, 55)); p.name("saw", (90, 30))
p.put("C10", 235, 150, "t"); p.put("R34", 295, 150, "t"); p.put("R35", 265, 195, "t"); p.put("Q8", 360, 150, "u")
p.wire("vs", (160, 75), (200, 75), (200, 290), (410, 290)); p.wire("vs", (200, 150), "C10.0"); p.wire("vs", (200, 195), "R35.0")
p.wire("n34", "C10.1", "R34.0"); p.wire("b8", "R34.1", "Q8.1"); p.wire("b8", "R35.1", (325, 195), (325, 150))
p.put("R45", 370, 80); p.name("vp", "R45.0"); p.wire("e8", "R45.1", "Q8.2"); p.put("C11", 430, 130); p.wire("e8", (370, 110), "C11.0"); p.ground("C11.1")
p.put("R36", 370, 235); p.wire("sq", "Q8.0", "R36.0"); p.name("ref", "R36.1", "down")
p.put("S1b", 430, 200, "t"); p.wire("sq", (370, 200), "S1b.0"); p.put("S1a", 430, 290, "t")
p.put("R62", 480, 330); p.wire("osc", "S1b.1", (480, 200), "R62.0"); p.wire("osc", "S1a.1", (480, 290))
p.put("Q12A", 600, 370); p.put("Q12B", 820, 370, "f"); p.put("C17", 520, 370, "t")
p.wire("n62", "R62.1", (480, 370), "C17.0"); p.wire("bl", "C17.1", "Q12A.1")
p.put("R70", 560, 410); p.wire("bl", (560, 370), "R70.0"); p.put("R98", 860, 410)
p.wire("br", "Q12B.1", (885, 370)); p.wire("br", (860, 370), "R98.0"); p.name("br", (885, 370), "right")
p.wire("vb", "R70.1", "R98.1"); p.put("R68", 500, 430, "t"); p.name("ref", "R68.0", "left"); p.wire("vb", "R68.1", (560, 430))
p.put("C16", 540, 470); p.wire("vb", (540, 430), "C16.0"); p.ground("C16.1")
p.wire("e12", "Q12A.2", (610, 400), (810, 400), "Q12B.2"); p.wire("e12", (710, 400), (710, 410)); p.name("e12", (710, 410), "down")
p.put("PS", 90, 380); p.wire("ref", (160, 380), (185, 380)); p.name("ref", (185, 380), "right")
p.put("R95", 260, 350); p.name("vp", "R95.0"); p.put("C28", 260, 405); p.wire("vf", "R95.1", "C28.0"); p.wire("vf", (260, 378), (300, 378)); p.name("vf", (300, 378), "right"); p.ground("C28.1")
p.put("Q22A", 600, 90); p.put("Q22B", 820, 90, "f"); p.put("R115", 540, 65); p.put("C30", 540, 110)
p.wire("vf", (500, 40), (810, 40), "Q22B.0"); p.wire("vf", (610, 40), "Q22A.0"); p.wire("vf", (540, 40), "R115.0"); p.name("vf", (500, 40), "left")
p.wire("bt", "R115.1", "C30.0"); p.wire("bt", (540, 90), "Q22A.1"); p.ground("C30.1"); p.name("bt", (540, 90), "left")
p.wire("bt", "Q22B.1", (860, 90)); p.name("bt", (860, 90), "right")
above = ("Q22A", "Q22B")
for i, (a, b, c, lvl) in enumerate((("Q16", "Q23", "C26", 3), ("Q14", "Q17", "C24", 2), ("Q13", "Q15", "C19", 1), ("Q12A", "Q12B", "C18", 0))):
    y = 125 + 70 * i
    p.put(c, 735, y, "t")
    for q, up, side, x, pin in ((a, above[0], "l", 610, 0), (b, above[1], "r", 810, 1)):
        if lvl:
            p.put(q, 600 if side == "l" else 820, y + 35, "" if side == "l" else "f")
            p.wire(f"{side}{lvl}", f"{q}.1", (580 if side == "l" else 840, y), (x, y))
        p.wire(f"{side}{lvl}", f"{up}.2", f"{q}.0"); p.wire(f"{side}{lvl}", (x, y), f"{c}.{pin}")
    above = (a, b)
p.name("l3", (580, 150), "left"); p.name("r3", (840, 125), "right")
for n, x, y, s in (("vs", 205, 66, "right"), ("sq", 384, 262, "right"), ("e8", 440, 104, "right"), ("bl", 622, 384, "right"), ("l3", 615, 108, "right"), ("l2", 615, 178, "right"), ("l1", 615, 248, "right"), ("l0", 615, 318, "right"), ("vb", 640, 442, "right")):
    p.read(n, x, y, s)

p = Page("Cutoff and resonance", [480, 455, 460, 122], cutoff=[35, 450], resonance=[620, 265])
for q, x, how, r, c in (("Q21A", 180, "", "R111", "c21a"), ("Q21B", 300, "f", "R110", "c21b")):
    p.put(q, x, 170, how); p.put(r, 190 if x == 180 else 290, 90); p.wire(c, f"{r}.1", f"{q}.0")
p.wire("vf", (150, 40), (490, 40)); p.name("vf", (150, 40), "left"); p.wire("vf", (190, 40), "R111.0"); p.wire("vf", (290, 40), "R110.0")
p.put("Q20", 230, 250); p.wire("e21", "Q21A.2", (190, 205), (290, 205), "Q21B.2"); p.wire("e21", (240, 205), "Q20.0")
p.put("R108", 240, 295); p.wire("e20", "Q20.2", "R108.0"); p.ground("R108.1")
p.put("Q19", 480, 130); p.wire("c21b", (290, 130), "Q19.1"); p.wire("vf", (490, 40), "Q19.0")
p.put("R96", 490, 190); p.wire("e19", "Q19.2", "R96.0"); p.ground("R96.1"); p.put("C14", 540, 160, "t"); p.wire("e19", (490, 160), "C14.0")
p.put("VR4a", 620, 190); p.wire("flt", "C14.1", (620, 160), "VR4a.0"); p.name("flt", (590, 160)); p.ground("VR4a.2")
p.put("C27", 110, 170, "t"); p.name("r3", "C27.0", "left"); p.wire("b21a", "C27.1", "Q21A.1"); p.put("R113", 145, 210); p.wire("b21a", (145, 170), "R113.0")
p.put("C25", 390, 170, "tf"); p.name("l3", "C25.0", "right"); p.wire("b21b", "C25.1", "Q21B.1"); p.put("R114", 340, 210); p.wire("b21b", (340, 170), "R114.0")
p.put("R112", 145, 255); p.wire("n29", "R113.1", "R112.0"); p.name("n29", "R113.1", "left")
p.put("R109", 145, 305); p.wire("b20", "R112.1", "R109.0"); p.wire("b20", (145, 280), (195, 280), (195, 250), "Q20.1"); p.ground("R109.1")
p.put("C29", 340, 265); p.wire("n29", "R114.1", "C29.0"); p.ground("C29.1"); p.put("R116", 390, 240, "tf"); p.wire("n29", (340, 240), "R116.1"); p.name("ref", "R116.0", "right")
p.wire("n29", (325, 240), (340, 240)); p.name("n29", (325, 240), "left")
p.put("C15", 690, 190, "t"); p.wire("w", "VR4a.1", "C15.0"); p.name("w", (655, 190)); p.put("R67", 750, 190, "t"); p.wire("n67", "C15.1", "R67.0")
p.put("Q18", 810, 190); p.wire("b18", "R67.1", "Q18.1"); p.name("vp", "Q18.0"); p.put("R99", 780, 230); p.wire("b18", (780, 190), "R99.0")
p.put("C22b", 780, 290); p.wire("n66", "R99.1", "C22b.0"); p.ground("C22b.1"); p.put("R66", 730, 260, "t"); p.name("ref", "R66.0", "left"); p.wire("n66", "R66.1", (780, 260))
p.put("R94", 820, 250); p.wire("e18", "Q18.2", "R94.0"); p.ground("R94.1"); p.put("C23", 870, 220, "t"); p.wire("e18", (820, 220), "C23.0")
p.put("R97", 910, 260); p.wire("n97", "C23.1", (910, 220), "R97.0"); p.name("br", "R97.1", "down")
p.put("VR3", 80, 390); p.name("vp", "VR3.0"); p.put("R47", 80, 440); p.wire("n47", "VR3.2", "R47.0")
p.put("TM3", 150, 390, "tf"); p.wire("wcut", "VR3.1", "TM3.1"); p.put("R73", 210, 390, "tf"); p.wire("n73", "TM3.0", "R73.1")
p.put("Q11", 320, 390); p.wire("b11", "R73.0", "Q11.1"); p.put("R69", 330, 330); p.name("e12", "R69.0"); p.wire("c11", "R69.1", "Q11.0")
p.put("Q10", 270, 440, "u"); p.wire("b11", (280, 390), "Q10.2"); p.put("R71", 200, 490); p.wire("b10", "Q10.1", (200, 440), "R71.0"); p.name("b10", (200, 440), "left")
p.wire("bias", "R47.1", (80, 550), (330, 550), "Q11.2"); p.wire("bias", "R71.1", (200, 550)); p.wire("bias", "Q10.0", (280, 550)); p.name("bias", (140, 550), "down")
p.put("Q9", 400, 480, "u"); p.wire("bias", (330, 418), (410, 418), "Q9.2"); p.ground("Q9.0")
p.put("R65", 360, 455); p.name("ref", "R65.0", "left"); p.put("R64", 360, 505); p.wire("b9", "R65.1", "R64.0"); p.wire("b9", (360, 480), "Q9.1"); p.ground("R64.1")
for n, x, y, s in (("c21b", 295, 121, "right"), ("e19", 505, 232, "right"), ("e18", 838, 204, "right"), ("br", 905, 296, "left"), ("bias", 85, 540, "right"), ("e20", 250, 272, "right")):
    p.read(n, x, y, s)

p = Page("Envelopes", [15, 455, 440, 122], decay=[570, 330], env_mod=[930, 300])
p.put("R146", 75, 180, "t"); p.name("gate", "R146.0", "left"); p.put("Q37", 140, 180); p.wire("b37", "R146.1", "Q37.1"); p.put("R144", 105, 220); p.wire("b37", (105, 180), "R144.0"); p.ground("R144.1", "Q37.2")
p.put("R143", 190, 130, "tf"); p.wire("trg", "Q37.0", (150, 130), "R143.1"); p.name("trg", (150, 145), "left")
p.put("Q36", 250, 130, "u"); p.wire("b36", "R143.0", "Q36.1"); p.put("R142", 215, 85); p.wire("b36", "R142.1", (215, 130)); p.put("C72", 175, 85); p.wire("b36", "C72.1", "R142.1")
p.wire("vp", "C72.0", "R142.0"); p.name("vp", (195, 65)); p.put("R147", 260, 85); p.name("vp", "R147.0"); p.wire("e36", "R147.1", "Q36.2")
p.put("R145", 260, 190); p.wire("gt", "Q36.0", "R145.0"); p.ground("R145.1"); p.wire("gt", (260, 160), (290, 160)); p.name("gt", (290, 160), "right")
p.put("Q38", 440, 130, "u"); p.put("R148", 375, 130, "tf"); p.wire("b38", "R148.0", "Q38.1"); p.put("R149", 405, 85); p.wire("b38", "R149.1", (405, 130))
p.put("C54", 325, 130, "tf"); p.wire("n54", "C54.0", "R148.1"); p.name("trg", "C54.1")
p.put("R150", 450, 85); p.wire("vp", "R149.0", "R150.0"); p.name("vp", (428, 65)); p.wire("e38", "R150.1", "Q38.2"); p.put("C55", 495, 128); p.wire("e38", (450, 108), "C55.0"); p.ground("C55.1")
p.put("R151", 450, 190); p.wire("trig", "Q38.0", "R151.0"); p.ground("R151.1"); p.put("D37", 570, 165, "t"); p.wire("trig", (450, 165), "D37.0"); p.name("trig", (530, 165))
p.put("R152", 630, 165, "t"); p.wire("n37", "D37.1", "R152.0"); p.put("Q41", 780, 165); p.wire("m62", "R152.1", "Q41.1"); p.put("C62", 680, 205); p.wire("m62", (680, 165), "C62.0"); p.ground("C62.1")
p.put("R138", 725, 205); p.wire("m62", (725, 165), "R138.0")
p.put("Q40", 850, 200); p.wire("b40", "Q41.2", (790, 200), "Q40.1"); p.name("vp", "Q41.0"); p.name("vp", "Q40.0")
p.put("Q39", 800, 440); p.wire("env", (860, 240), (800, 240), "Q39.0"); p.ground("Q39.1"); p.name("env", (800, 240), "left")
p.put("VR5", 860, 330); p.wire("env", "Q40.2", "VR5.0"); p.put("R61", 860, 385); p.wire("n61", "VR5.2", "R61.0"); p.name("bias", "R61.1", "down")
p.put("R63", 915, 375); p.wire("wenv", "VR5.1", (915, 330), "R63.0"); p.name("b10", "R63.1", "down")
p.put("VR6", 725, 330, "uf"); p.wire("dec", "R138.1", "VR6.2"); p.put("D28", 725, 400); p.wire("p4", "VR6.0", "D28.0"); p.wire("p4", "VR6.1", (705, 355), (725, 355))
p.put("IC12a", 620, 330); p.wire("dec", (725, 300), (620, 300), "IC12a.0"); p.wire("p4", "IC12a.1", (620, 365), (725, 365))
p.put("D27b", 725, 445); p.wire("d28", "D28.1", "D27b.0"); p.put("D26", 725, 490); p.wire("d27", "D27b.1", "D26.0"); p.ground("D26.1"); p.put("R117", 670, 468, "t"); p.wire("d27", "R117.1", (725, 468)); p.name("ref", "R117.0", "left")
p.put("D36", 70, 330, "t"); p.name("trig", "D36.0"); p.put("R134", 130, 330, "t"); p.wire("n134", "D36.1", "R134.0"); p.put("Q32", 210, 330); p.wire("b32", "R134.1", "Q32.1")
p.put("C41", 170, 375); p.wire("b32", (170, 330), "C41.0"); p.ground("C41.1"); p.put("R130", 220, 375); p.wire("e32", "Q32.2", "R130.0"); p.ground("R130.1")
p.put("R132", 270, 300, "t"); p.wire("c32", "Q32.0", (220, 300), "R132.0"); p.put("Q31", 440, 300, "u"); p.wire("m42", "R132.1", "Q31.1"); p.put("C42", 330, 340); p.wire("m42", (330, 300), "C42.0"); p.ground("C42.1")
p.put("R123", 370, 265); p.wire("m42", "R123.1", (370, 300)); p.name("vp", "R123.0"); p.wire("abc", "Q31.0", (450, 335)); p.name("abc", (450, 335), "down")
p.put("R131", 490, 265, "tf"); p.wire("e31", "Q31.2", (450, 265), "R131.1"); p.put("R133", 545, 265, "tf"); p.wire("n133", "R131.0", "R133.1"); p.put("D35", 600, 265, "tf"); p.wire("n35", "R133.0", "D35.1"); p.name("gt", "D35.0")
for n, x, y, s in (("gt", 285, 175, "right"), ("trig", 490, 196, "right"), ("m62", 655, 152, "right"), ("env", 866, 262, "right"), ("dec", 730, 290, "right"), ("d27", 640, 504, "right"), ("m42", 338, 314, "right"), ("abc", 455, 322, "right")):
    p.read(n, x, y, s)

p = Page("Accent and volume", [480, 455, 460, 122], accent=[38, 215], resonance=[395, 210])
p.put("IC12b", 80, 90); p.name("env", "IC12b.0"); p.put("VR7", 80, 150); p.wire("accs", "IC12b.1", "VR7.0"); p.ground("VR7.2")
p.put("D24", 200, 110, "t"); p.wire("wa", "VR7.1", (160, 150), (160, 110), "D24.0"); p.put("R46", 265, 110, "t"); p.wire("n46", "D24.1", "R46.0")
p.put("VR4b", 330, 150, "u"); p.wire("n4b", "R46.1", (330, 110), "VR4b.2"); p.put("C13", 330, 205); p.wire("c13", "VR4b.0", "C13.0"); p.ground("C13.1"); p.put("R72", 410, 150, "t"); p.wire("wacc", "VR4b.1", "R72.0"); p.name("b10", "R72.1", "right")
p.put("R119", 200, 275, "t"); p.wire("wa", (160, 150), (160, 275), "R119.0"); p.put("R120", 290, 275, "t"); p.wire("n36", "R119.1", "R120.0"); p.put("C36", 240, 320); p.wire("n36", (240, 275), "C36.0"); p.ground("C36.1")
p.put("D27", 350, 275, "t"); p.wire("n120", "R120.1", "D27.0"); p.put("IC15r", 460, 275, "t"); p.wire("abc", "D27.1", "IC15r.0"); p.name("abc", (405, 275))
p.put("IC15b", 520, 315); p.wire("abc2", "IC15r.1", (530, 275), "IC15b.0"); p.wire("abc2", "IC15b.1", (500, 275)); p.ground("IC15b.2"); p.name("abc2", (515, 275))
p.put("IC15", 760, 200, "b"); p.wire("abc", (720, 220), (720, 245)); p.name("abc", (720, 245), "down"); p.wire("abc2", (800, 220), (800, 245)); p.name("abc2", (800, 245), "down")
p.put("C21", 500, 60, "t"); p.name("flt", "C21.0", "left"); p.put("R121", 560, 60, "t"); p.wire("n21", "C21.1", "R121.0"); p.put("C22", 500, 120, "t"); p.name("w", "C22.0", "left"); p.put("R122", 560, 120, "t"); p.wire("n22", "C22.1", "R122.0")
p.put("R124", 620, 230); p.wire("vin", "R121.1", (620, 60), "R124.0"); p.wire("vin", "R122.1", (620, 120)); p.wire("vin", (620, 190), (690, 190))
p.put("C37", 620, 290); p.wire("n126", "R124.1", "C37.0"); p.ground("C37.1"); p.wire("n126", (620, 260), (670, 260), (670, 210), (690, 210)); p.put("R126", 670, 295, "u"); p.wire("n126", (670, 260), "R126.1"); p.name("ref", "R126.0", "down")
p.put("R127", 870, 240); p.wire("vo", (830, 200), (870, 200), "R127.0"); p.put("R129", 870, 285); p.wire("n127", "R127.1", "R129.0"); p.put("R128", 920, 262); p.wire("vo", (870, 200), (920, 200), "R128.0")
p.put("C40", 870, 350); p.wire("n40", "R129.1", "C40.0"); p.wire("n40", "R128.1", (920, 315), (870, 315)); p.ground("C40.1"); p.put("R162", 820, 315, "t"); p.wire("n40", "R162.1", (870, 315)); p.name("ref", "R162.0", "left")
p.put("IC15c", 780, 90); p.wire("vo", (840, 200), (840, 110)); p.put("C38", 885, 90, "t"); p.wire("vob", (850, 90), "C38.0"); p.put("VR8", 915, 130); p.wire("out", "C38.1", (915, 90), "VR8.0"); p.name("out", (915, 90)); p.ground("VR8.1")
for n, x, y, s in (("wa", 165, 162, "right"), ("c13", 325, 182, "left"), ("abc", 440, 250, "left"), ("vin", 615, 178, "left"), ("vo", 830, 150, "left"), ("out", 925, 60, "left")):
    p.read(n, x, y, s)

missing = PARTS.keys() - {r for d in pages for r in d["parts"]}
assert not missing, missing
line = lambda v: json.dumps(v)
text = "[\n" + ",\n".join(" {\n" + ",\n".join(
    f'  "{k}": ' + ("[\n   " + ",\n   ".join(map(line, v)) + "\n  ]" if isinstance(v, list) and v and isinstance(v[0], dict) else
                    "{\n   " + ",\n   ".join(f'"{a}": {line(b)}' for a, b in v.items()) + "\n  }" if k == "parts" else line(v)) for k, v in d.items()) + "\n }" for d in pages) + "\n]\n"
(HERE / "tb303.json").write_text(text)
