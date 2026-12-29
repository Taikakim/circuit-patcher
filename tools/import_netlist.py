#!/usr/bin/env python3
# Owner: SENDAI (created 2026-12-29). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
"""A schematic as a parts list for circuit_engine.

    python3 tools/import_netlist.py board.net --in IN_L=audio --in CTRL=cv --out LP_L [-o my_filter.json] [--what "..."]

Reads KiCad's own netlist (File > Export > Netlist, .net) and simple SPICE netlists (.cir, .sp: R C D Q J V X lines). A name after --in or --out is a net
of the drawing. The rest is told in a report: parts that were replaced by a similar model, parts that are not known ("black boxes", left out), nets that were left
hanging by that and are tied to ground through 1 G, and pots, each of which becomes a knob. Nothing is guessed silently. Unfinished drawings are fine.
Play it: add --install, then in the plugin + block > Your circuits.
Try the result:  cargo run --release --example circuit_run -- my_filter.json in.f64 out.f64 96000
                 cargo run --release --example matter -- my_filter.json

The idea of black boxes and unfinished drawings is from sindr's `import` (S. Dybvik, MIT/Apache-2.0); no code of it is used."""
import argparse, json, os, re, sys
from pathlib import Path

NPN = {"2N3904": "2N3904", "MMBT3904": "2N3904", "2N5088": "2N5088", "2N5089": "2N5088", "BC847": "BC547C", "BCM847": "BC547C", "BC547": "BC547C", "BC548": "BC547C", "BC549": "BC547C", "BC550": "BC547C", "BC547C": "BC547C", "BC549C": "BC547C", "BC550C": "BC547C", "2SC1623": "2SC1623", "CA3046": "CA3046"}
PNP = {"2N3906": "2N3906", "MMBT3906": "2N3906", "BC857": "BC557C", "BCM857": "BC557C", "BC556": "BC557C", "BC557": "BC557C", "BC558": "BC557C", "BC559": "BC557C", "BC560": "BC557C", "BC557C": "BC557C", "BC559C": "BC557C", "BC560C": "BC557C"}
DIODE = {"1N4148": "1N4148", "1N914": "1N4148", "1N4148W": "1N4148", "LL4148": "1N4148", "1N270": "1N270", "BAT85": "BAT85"}
# chip: how many op-amps, model at +-12 V, model at +-15 V, is it the chip itself
OPAMP = {"TL071": (1, "TL072", "TL074 +-15V", True), "TL072": (2, "TL072", "TL074 +-15V", True), "TL074": (4, "TL072", "TL074 +-15V", True), "TL08": (0, "TL072", "TL074 +-15V", True),
         "NE5532": (2, "NE5532", "NE5532", True), "LM358": (2, "LM358", "LM358", True), "LM324": (4, "LM358", "LM358", False), "4558": (2, "4558 +-15 V", "4558 +-15 V", True),
         "1458": (2, "1458 +-15 V", "1458 +-15 V", True), "741": (1, "UA741", "UA741", True), "LM301": (1, "LM301 30 pF", "LM301 30 pF", True)}
UNITS = {1: [(3, 2, 6)], 2: [(3, 2, 1), (5, 6, 7)], 4: [(3, 2, 1), (5, 6, 7), (10, 9, 8), (12, 13, 14)]}  # +, -, out: the usual pins


def tree(text):
    "s-expressions -> nested lists"
    stack = [[]]
    for quoted, word, mark in re.findall(r'"((?:[^"\\]|\\.)*)"|([^\s()"]+)|([()])', text):
        if mark == "(":
            stack.append([])
        elif mark == ")":
            done = stack.pop()
            stack[-1].append(done)
        else:
            stack[-1].append(word or quoted)
    return stack[0][0]


def sub(t, name): return [x for x in t if isinstance(x, list) and x and x[0] == name]
def one(t, name, default=""): return next((x[1] for x in sub(t, name) if len(x) > 1 and isinstance(x[1], str)), default)


def kicad(text):
    "-> [(ref, value, symbol, {pin number: (pin name, net)})]"
    t = tree(text)
    names = {}  # what the library calls each pin
    for lib in sub(t, "libparts"):
        for p in sub(lib, "libpart"):
            names[one(p, "lib"), one(p, "part")] = {one(n, "num"): one(n, "name") for q in sub(p, "pins") for n in sub(q, "pin")}
    parts = {}
    for c in (c for cs in sub(t, "components") for c in sub(cs, "comp")):
        src = sub(c, "libsource")
        lib = (one(src[0], "lib"), one(src[0], "part")) if src else ("", "")
        off = any(one(p, "name") == "exclude_from_sim" for p in sub(c, "property"))
        parts[one(c, "ref")] = (one(c, "value"), "excluded" if off else lib[1], {}, names.get(lib, {}))
    for n in (n for ns in sub(t, "nets") for n in sub(ns, "net")):
        for x in sub(n, "node"):
            value, symbol, pins, known = parts.get(one(x, "ref"), (None,) * 4)
            if pins is not None:
                pin = one(x, "pin")
                pins[pin] = (one(x, "pinfunction") or known.get(pin, pin), one(n, "name"))
    return [(r, v, s, p) for r, (v, s, p, _) in parts.items()]


def spice(text):
    lines = re.sub(r"\n\s*\+", " ", text).splitlines()[1:]
    models = {m[1].upper(): m[2].upper() for l in lines if (m := re.match(r"\s*\.model\s+(\S+)\s+(\w+)", l, re.I))}
    out = []
    for l in lines:
        w = re.split(r"[\s,]+", re.split(r"[;$]", l)[0].strip())
        k = w[0][:1].upper()
        put = lambda value, symbol, names, w=w: out.append((w[0], value, symbol, {str(i + 1): (n, net) for i, (n, net) in enumerate(zip(names, w[1:]))}))
        if k in "RC" and len(w) > 3: put(w[3], k, "12")
        elif k == "D" and len(w) > 3: put(w[3], "D", "AK")
        elif k == "Q" and len(w) > 4: put(w[-1] if w[-1].upper() in models else w[4], "Q_" + models.get(w[-1].upper(), "?"), "CBE")
        elif k == "V" and len(w) > 3: put(next((x for x in w[3:] if re.match(r"[-+.\d]", x)), "0"), "V", "+-")
        elif k == "X": out.append((w[0], w[-1], "subcircuit", {str(i): (str(i), n) for i, n in enumerate(w[1:-1], 1)}))
        elif k.isalpha(): out.append((w[0], w[-1], "line " + k, {str(i): (str(i), n) for i, n in enumerate(w[1:3], 1)}))
    return out


def number(text, cap):
    "4k7, 0.1uF, 100nF/50V, 2.2M, B100k (a pot's taper) -> a value circuit_engine reads, or None"
    t = re.split(r"[/ ]", text.strip().replace("µ", "u").replace("μ", "u").replace("Ω", "R").replace("Ω", "R").replace(",", "."))[0]
    m = re.fullmatch(r"(\d*\.?\d+)(?:([Mm][Ee][Gg]|[pnumkMGRrK])?(\d*))?(?:F|f|ohms?)?", t)
    if not m:
        return None
    whole, unit, after = m[1], m[2] or "", m[3] or ""
    if after:
        whole += "." + after
    if float(whole) == 0:
        return "0"
    unit = {"R": "", "r": "", "K": "k", "meg": "M"}.get(unit if len(unit) < 3 else "meg", unit)
    if unit == "G" or (cap and unit in "kM" and unit) or (not cap and unit in "pnu" and unit):
        return None
    return f"{float(whole) * 1000:g}u" if cap and unit == "m" else f"{whole}{unit}"


class Import:
    def __init__(self, parts, ins, outs, joins=()):
        pins_of = {ref: pins for ref, _, _, pins in parts}
        for a, b in joins:  # a plug in its socket: equal pins meet
            if missing := [x for x in (a, b) if x not in pins_of]:
                sys.exit(f"no part called '{missing[0]}'")
            for p in pins_of[a].keys() & pins_of[b].keys():
                keep, gone = pins_of[a][p][1], pins_of[b][p][1]
                if self.volts(keep) is None and (self.volts(gone) is not None or keep.startswith("Net-(")):
                    keep, gone = gone, keep
                for pins in pins_of.values():
                    pins.update({q: (n, keep) for q, (n, net) in pins.items() if net == gone})
        self.parts, self.knobs, self.boxes, self.swaps, self.notes = [], [], [], [], []
        self.names, self.taken = {}, {"0", "vp", "vn"}
        nets = {net for _, _, _, pins in parts for _, net in pins.values()}
        self.inputs, self.outputs = [], []
        for name, signal in ins + [(o, None) for o in outs]:
            net = next((n for n in (name, "/" + name) if n in nets), None)
            if net is None:
                sys.exit(f"no net called '{name}'. There are: " + ", ".join(sorted(n for n in nets if not n.startswith(("unconnected", "Net-(")))))
            (self.outputs if signal is None else self.inputs).append(dict(id=self.node(net), signal=signal or "audio"))
        self.supply = 12.0
        for n in sorted(nets):
            if (v := self.volts(n)) not in (None, 0.0):
                self.supply = max(self.supply, abs(v))
                self.add("V_" + self.node(n), "volts", f"{v:g}" if v > 0 else f"0-{-v:g}", [self.node(n)], f"supply {n.lstrip('/')}")
        [self.part(*p) for p in parts]
        driven = {p["nodes"][2]: p["ref"] for p in self.parts if p["kind"] == "opamp"} | {p["nodes"][0]: p["ref"] for p in self.parts if p["kind"] == "volts"}
        for i in self.inputs:
            if i["id"] in driven:
                sys.exit(f"'{i['id']}' can't be an input: {driven[i['id']]} already sets its voltage. Take the net at the jack.")
        self.reach()
        self.tie()

    @staticmethod
    def volts(net):
        n = net.lstrip("/").upper()
        if n in ("0", "GND", "AGND", "DGND", "GNDA", "GNDD", "GNDREF", "EARTH", "VSS"):
            return 0.0
        m = re.fullmatch(r"([+-])?(\d+)(?:V(\d*)|\.(\d+)V)", n)  # +12V, -15V, 3V3
        return None if not m else (-1 if m[1] == "-" else 1) * float(f"{m[2]}.{m[3] or m[4] or 0}")

    def node(self, net):
        if self.volts(net) == 0.0:
            return "0"
        if net not in self.names:
            t = net.lstrip("/").replace("+", "p").replace("Net-(", "")
            t = re.sub(r"\W+", "_", "m" + t[1:] if t.startswith("-") else t).strip("_").lower()
            t = t if t[:1].isalpha() else "n" + t
            n, k = t, 2
            while n in self.taken:
                n, k = f"{t}_{k}", k + 1
            self.names[net] = n
            self.taken.add(n)
        return self.names[net]

    def add(self, ref, kind, value, nodes, role, status="OK", **more):
        self.parts.append(dict(ref=ref, kind=kind, value=value, nodes=nodes, role=role, status=status, **more))

    def model(self, ref, value, table, stand_in):
        v = value.upper()
        name = table.get(v) or next((m for k, m in table.items() if v.startswith(k)), None)
        if name is None or name != value:
            self.swaps.append(f"{ref}: {value or 'no type given'} plays as {name or stand_in}" + ("" if name else " (no such model: a stand-in)"))
        return name or stand_in, "OK" if name else "GENERIC"

    def part(self, ref, value, symbol, pins):
        s, prefix = symbol.upper(), re.match(r"[A-Za-z]*", ref)[0].upper()
        net = lambda p: self.node(pins[p][1])
        by = {}
        for name, n in pins.values():
            by.setdefault(name.upper(), self.node(n))
        role = f"{value}, from the netlist"
        box = lambda why: self.boxes.append((ref, value, why, {self.node(n) for _, n in pins.values()}))
        if symbol == "excluded":
            return box("the drawing says: not for simulation")
        if s == "V" and len(pins) == 2:
            v = re.sub(r"V$", "", value, flags=re.I)
            return self.add(ref, "volts", f"0-{v[1:]}" if v.startswith("-") else v.lstrip("+"), [net("1")], role) if net("2") == "0" else box("a voltage source that doesn't stand on ground")
        if len(pins) == 2 and (s in ("R", "C") or s.startswith(("R_", "C_", "CP")) or prefix in ("R", "C")):
            cap = s == "C" or s.startswith("C") or (not s.startswith("R") and prefix == "C")
            a, b = map(net, sorted(pins))
            v = number(value, cap)
            if v is None:
                return box(f"can't read the value '{value}'")
            if v == "0":  # a wire
                v = "0.1"
            if a != b:
                self.add(ref, "cap" if cap else "res", v, [a, b], role)
            return
        if (s.startswith(("R_POT", "R_TRIM", "POT")) or prefix in ("RV", "VR", "POT", "P", "TR")) and len(pins) in (3, 6):
            v = number(re.sub(r"^[A-CW](?=\d)", "", value), False) or number(re.sub(r"(?<=\d)[A-C]", lambda m: "", value), False)
            if v is None:
                return box(f"can't read the value '{value}'")
            knob = re.sub(r"\W+", "_", ref).lower()
            taper = {"taper": "audio"} if re.match(r"A\d", value) or re.search(r"\dA$|kA$", value) else {}
            self.knobs.append(dict(id=knob, about=f"{ref}, {value}.", min=0, max=1, default=0.5))
            order = sorted(pins, key=lambda p: (len(p), p))
            for n, three in zip("ab", (order[:3], order[3:])):  # the second one: a dual pot, on the same knob
                if three:
                    a, w, b = map(net, three)
                    if a == "0":
                        a, b = b, a  # up is louder
                    self.add(ref + (n if len(pins) == 6 else ""), "pot", v, [a, w, b], role, knob=knob, end=10, **taper)
            return
        led = "LED" in s or prefix in ("LD", "LED")
        if (s.startswith("D") or prefix == "D" or led) and len(pins) == 2:
            if {"A", "K"} - by.keys():
                by = dict(zip("KA", map(net, sorted(pins))))  # KiCad's diodes: pin 1 is the cathode
            if led:
                self.swaps.append(f"{ref}: {value} plays as a red LED")
                return self.add(ref, "diode", "red LED", [by["A"], by["K"]], role, "GENERIC")
            m, ok = self.model(ref, value, DIODE, "1N4148")
            return self.add(ref, "diode", m, [by["A"], by["K"]], role, ok)
        if prefix == "Q" or "NPN" in s or "PNP" in s:
            v = value.upper()
            kind = "pnp" if "PNP" in s or any(v.startswith(k) for k in PNP) or re.match(r"BC[38][025][6-9]|BC55|BC32|2N2907|2N4403|2SA|A1015", v) else "npn"
            sets = [q for q in ("CBE", *(["C" + n, "B" + n, "E" + n] for n in "12")) if not set(q) - by.keys()]  # one, or two in one package
            if not sets:
                return box("its pins are not called C, B and E")
            if not ("NPN" in s or "PNP" in s) and not any(v.startswith(k) for k in {**NPN, **PNP}):
                self.notes.append(f"{ref}: taken for a {kind.upper()} by its name")
            m, ok = self.model(ref, value, NPN if kind == "npn" else PNP, "2N3904" if kind == "npn" else "2N3906")
            for n, q in zip("ab", sets):
                self.add(ref + (n if len(sets) > 1 else ""), kind, m, [by[x] for x in q], role, ok)
            return
        hit = next((o for k, o in OPAMP.items() if k in value.upper() or k in s), None)
        if hit:
            n = hit[0] or {8: 2, 14: 4}.get(len(pins), 1)
            model = hit[1] if self.supply < 13.5 else hit[2]
            if "LM301" in model:
                model = "LM301 10 pF" if "10 pF" in value else model
                self.notes.append(f"{ref}: its capacitor ({model[6:]}) is part of the model: take the drawn one out")
            if not hit[3]:
                self.swaps.append(f"{ref}: {value} plays as {model}")
            for unit, trio in zip("abcd", UNITS[n]):
                if all(str(p) in pins for p in trio):
                    self.add(ref + (unit if n > 1 else ""), "opamp", model, [net(str(p)) for p in trio], role, "OK" if hit[3] else "GENERIC")
                else:
                    self.notes.append(f"{ref}{unit}: not wired, left out")
            return
        if ("13700" in value or "13600" in value) and len(pins) >= 14:
            g = lambda p: net(str(p))
            for unit, (plus, minus, out, ctl, i, o) in zip("ab", ((3, 4, 5, 1, 7, 8), (14, 13, 12, 16, 10, 9))):
                self.add(ref + unit, "ota", "LM13700", [g(plus), g(minus), g(out), g(ctl), g(11), g(6)], role)
                if str(i) in pins and str(o) in pins and not pins[str(o)][1].startswith("unconnected"):
                    mid = f"{ref.lower()}{unit}_buf"
                    self.add(f"{ref}{unit}_1", "npn", "LM13700", [g(11), g(i), mid], role + ": buffer")
                    self.add(f"{ref}{unit}_2", "npn", "LM13700", [g(11), mid, g(o)], role + ": buffer")
            if any(str(p) in pins and not pins[str(p)][1].startswith("unconnected") for p in (2, 15)):
                self.notes.append(f"{ref}: its linearising diodes are left out")
            return
        if "3080" in value and "CA" in value.upper():
            return self.add(ref, "ota", "CA3080", [net(p) for p in ("3", "2", "6", "5", "7", "4")], role)
        box("not a part this tool knows")

    def reach(self):
        "Does the sound get from the jacks to the outputs?"
        quiet = {"0"} | {p["nodes"][0] for p in self.parts if p["kind"] == "volts"}
        got = {i["id"] for i in self.inputs}
        while True:
            n = len(got)
            for p in self.parts:
                if set(p["nodes"]) & got - quiet:
                    got |= set(p["nodes"]) - quiet
            if len(got) == n:
                break
        if self.inputs:
            for o in self.outputs:
                if o["id"] not in got:
                    self.notes.insert(0, f"NOTHING REACHES '{o['id']}' from the inputs. Something was left out, or two boards are joined by a plug: see --join")

    def tie(self):
        "Ends left hanging by black boxes or an unfinished drawing"
        hold = {"0"} | {i["id"] for i in self.inputs} | {p["nodes"][0] for p in self.parts if p["kind"] == "volts"} | {p["nodes"][2] for p in self.parts if p["kind"] == "opamp"}
        while True:
            n = len(hold)
            for p in self.parts:
                if p["kind"] not in ("cap", "volts", "opamp") and hold & set(p["nodes"]):
                    hold |= set(p["nodes"])
            if len(hold) > n:
                continue
            loose = [n for p in self.parts for n in p["nodes"] if n not in hold] + [o["id"] for o in self.outputs if o["id"] not in hold]
            if not loose:
                return
            self.add(f"TIE{len([p for p in self.parts if p['ref'].startswith('TIE')]) + 1}", "res", "1000M", [loose[0], "0"], "not in the drawing: nothing else sets this voltage", "OPEN")
            hold.add(loose[0])

    def report(self):
        kinds = {}
        for p in self.parts:
            kinds[p["kind"]] = kinds.get(p["kind"], 0) + 1
        say = [f"{len(self.parts)} parts: " + ", ".join(f"{n} {k}" for k, n in sorted(kinds.items(), key=lambda x: -x[1]))]
        block = lambda title, lines: say.extend([f"\n{title}"] + [f"  {l}" for l in lines]) if lines else None
        block("Played by a similar model:", self.swaps)
        real = [b for b in self.boxes if len(b[3]) > 1 and not re.match(r"J|CN|H\d|P\d|PWR|TP|SW", b[0])]
        block("LEFT OUT, and the sound depends on them:", [f"{r} {v}: {why}. Between {', '.join(sorted(n))}" for r, v, why, n in real])
        block("Left out (connectors, switches, holes):", [", ".join(b[0] for b in self.boxes if b not in real)] if len(real) < len(self.boxes) else [])
        block("Tied to ground through 1 G, because nothing else sets their voltage:", [p["nodes"][0] for p in self.parts if p["ref"].startswith("TIE")])
        block("Good to know:", self.notes)
        block("Knobs:", [f"{k['id']}: {k['about']}" for k in self.knobs])
        return "\n".join(say)


def plugin_folder():
    home = Path.home()
    if sys.platform == "win32":
        return Path(os.environ["APPDATA"]) / "aavepyora" / "circuit-patcher" / "data" / "circuits"
    if sys.platform == "darwin":
        return home / "Library" / "Application Support" / "online.aavepyora.circuit-patcher" / "circuits"
    return Path(os.environ.get("XDG_DATA_HOME") or home / ".local" / "share") / "circuit-patcher" / "circuits"


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("netlist", type=Path)
    a.add_argument("--in", dest="ins", action="append", default=[], metavar="NET=audio|cv|gate")
    a.add_argument("--out", dest="outs", action="append", required=True, metavar="NET")
    a.add_argument("--join", action="append", default=[], metavar="J1=J2", help="two connectors that are plugged into each other")
    a.add_argument("-o", type=Path)
    a.add_argument("--what", default="")
    a.add_argument("--install", action="store_true", help="put it where the plugin finds it: + block > Your circuits")
    a = a.parse_args()
    text = a.netlist.read_text(errors="replace")
    ins = [(n, s or "audio") for n, _, s in (i.partition("=") for i in a.ins)]
    if bad := [s for _, s in ins if s not in ("audio", "cv", "gate")]:
        sys.exit(f"a jack is audio, cv or gate, not '{bad[0]}'")
    got = Import(kicad(text) if text.lstrip().startswith("(export") else spice(text), ins, a.outs, [j.split("=", 1) for j in a.join])
    name = re.sub(r"\W+", "_", (a.o or a.netlist).stem).lower()
    out = a.o or Path(name + ".json")
    if a.install:
        out = plugin_folder() / (name + ".json")
        out.parent.mkdir(parents=True, exist_ok=True)
    if out.exists() and out.resolve() == a.netlist.resolve():
        sys.exit("that would overwrite the netlist")
    out.write_text(json.dumps(dict(type=name, what=a.what or f"Imported from {a.netlist.name}, not checked.", inputs=got.inputs, outputs=got.outputs, knobs=got.knobs, parts=got.parts), indent=1))
    print(got.report())
    print(f"\n-> {out}")


if __name__ == "__main__":
    main()
