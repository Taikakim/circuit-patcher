"""What the drawing scripts share: `start` reads the parts of a circuit, `Page` lays them out, `save` writes <kind>.json here."""
import json, pathlib

HERE = pathlib.Path(__file__).parent
PARTS = {}
PINS = {"npn": [(10, -20), (-20, 0), (10, 20)], "pot": [(0, -20), (20, 0), (0, 20)]}
PINS["pnp"] = PINS["npn"]
PINS["opamp"] = [(-30, -10), (-30, 10), (30, 0)]
PINS["norton"] = [(-30, 10), (-30, -10), (30, 0), (0, -20), (0, 20)]
# in+, in-, out, control, supply, low supply
PINS["ota"] = [(-30, -10), (-30, 10), (30, 0), (10, 20), (-10, -20), (-10, 20)]
# in, out, supply, low supply
PINS["inverter"] = [(-30, 0), (30, 0), (0, -20), (0, 20)]
# plate, grid, cathode; plate, grid, screen, cathode
PINS["triode"] = [(0, -30), (-30, 0), (0, 30)]
PINS["pentode"] = [(0, -30), (-30, 10), (30, 0), (0, 30)]
PINS["vco"] = [(-70, 30), (-70, 60), (30, 90), (70, 0), (70, 30), (-30, -90), (70, 60), (70, -30),
               (30, -90), (70, -60), (-30, 90), (0, 90), (-70, -60), (-70, 0), (-70, -30), (0, -90)]
# input, outputs, ground, clock, unsteadiness, and in the tape echo how calm it is
PINS["bbd"] = [(-70, 0), (70, -20), (70, 20), (0, 50), (-30, 50), (30, 50), (60, 50)]
# record head, playback heads 1 to 3, ground, speed, unsteadiness, bias, wear, hiss; with free heads also: which tape, places of the heads, coating, dropouts
PINS["tape"] = [(-110, 0), (110, -30), (110, 0), (110, 30), (0, 60), (-80, 60), (-40, 60), (40, 60), (80, 60), (-110, 30),
                (-80, -60), (-50, -60), (-20, -60), (10, -60), (40, -60), (70, -60)]
# current, sawtooth, threshold, ground, sync, pulse width, threshold of the square, pulse, square, fold, capacitor
# clock, one octave down, two octaves down, supply, ground
PINS["flipflops"] = [(-70, 0), (70, -20), (70, 20), (0, -50), (0, 50)]
# output, ground, clock (the noise transistor has none)
PINS["chance"] = [(70, 0), (0, 40), (-70, 0)]
PINS["sawcore"] = [(-70, 0), (70, 0), (-70, -30), (30, 90), (-70, -60), (-70, 30), (-70, 60), (70, 30), (70, 60), (70, -30), (-30, 90), (70, -60)]
pages = []


class Page:
    def __init__(self, name, inspector, **knobs):
        self.d = dict(name=name, size=[960, 585], inspector=inspector, knobs=knobs, parts={}, wires=[], flags=[], readings=[], zones=[])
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


    def zone(self, name, color, title, areas, hint, times=(), tries=()):
        """times: (label, seconds formula); tries: (parts, factor, what it does) - each needs a line in the Rust test
        `what_the_hints_promise_is_true`"""
        self.d["zones"].append(dict(name=name, color=COLORS[color], title=title, areas=areas, hint=hint,
                                    times=[dict(label=a, seconds=b) for a, b in times],
                                    tries=[dict(parts=a.split(), times=b, says=c) for a, b, c in tries]))


COLORS = dict(blue=[110, 165, 235], green=[125, 200, 130], amber=[230, 175, 90], pink=[230, 130, 165], violet=[175, 145, 235])


def start(kind):
    PARTS.update({p["ref"]: p for p in json.loads((HERE / f"../../circuit_engine/circuits/{kind}.json").read_text())["parts"]})


def save(kind):
    missing = PARTS.keys() - {r for d in pages for r in d["parts"]}
    assert not missing, missing
    line = lambda v: json.dumps(v)
    text = "[\n" + ",\n".join(" {\n" + ",\n".join(
        f'  "{k}": ' + ("[\n   " + ",\n   ".join(map(line, v)) + "\n  ]" if isinstance(v, list) and v and isinstance(v[0], dict) else
                        "{\n   " + ",\n   ".join(f'"{a}": {line(b)}' for a, b in v.items()) + "\n  }" if k == "parts" else line(v)) for k, v in d.items()) + "\n }" for d in pages) + "\n]\n"
    (HERE / f"{kind}.json").write_text(text)
