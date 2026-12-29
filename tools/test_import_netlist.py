#!/usr/bin/env python3
"""python3 tools/test_import_netlist.py [target/release/examples/circuit_run]
One of our own circuits is written the way KiCad writes a netlist, imported again, and must be the same circuit: the same parts at the same nodes and, if the
program is given, the same sound. Then small drawings with something missing or wrong in them."""
import json, math, struct, subprocess, sys, tempfile
from pathlib import Path
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
import import_netlist as n

HERE = Path(__file__).resolve().parent.parent
PINS = {"res": "12", "cap": "12", "pot": "123", "npn": "CBE", "pnp": "CBE", "diode": "AK", "opamp": "321"}
SYMBOL = {"res": "R", "cap": "C", "pot": "R_Potentiometer", "npn": "Q_NPN_CBE", "pnp": "Q_PNP_CBE", "diode": "D", "opamp": "Opamp"}


def kicad(parts, net):
    comps, nets = [], {}
    for p in parts:
        value = {"TL074 +-15V": "TL071"}.get(p["value"], p["value"])
        comps.append(f'(comp (ref "{p["ref"]}") (value "{value}") (libsource (lib "Device") (part "{SYMBOL[p["kind"]]}") (description "")))')
        numbers = ("3", "2", "6") if p["kind"] == "opamp" else "123"
        for num, name, node in zip(numbers, PINS[p["kind"]], p["nodes"]):
            nets.setdefault(net(node), []).append(f'(node (ref "{p["ref"]}") (pin "{num}") (pinfunction "{name}") (pintype "passive"))')
    return '(export (version "E") (components ' + " ".join(comps) + ") (nets " + " ".join(f'(net (code "{i}") (name "{k}") {" ".join(v)})' for i, (k, v) in enumerate(nets.items())) + "))"


def same_circuit(run):
    was = json.loads((HERE / "circuit_engine/circuits/arp2600_vca.json").read_text())
    supply = {"0": "GND", "vp15": "+15V", "vn15": "-15V"}
    here = [p for p in was["parts"] if p["kind"] in PINS]
    got = n.Import(n.kicad(kicad(here, lambda x: supply.get(x, "/" + x))), [(i["id"], i["signal"]) for i in was["inputs"]], [o["id"] for o in was["outputs"]])
    assert not got.boxes, got.boxes
    back = {"p15v": "vp15", "m15v": "vn15"}
    new = {p["ref"]: p for p in got.parts}
    for p in here:
        q = new[p["ref"]]
        nodes = [back.get(x, x) for x in q["nodes"]]
        turned = nodes[::-1] if p["kind"] in ("res", "cap", "pot") else nodes
        assert q["kind"] == p["kind"] and p["nodes"] in (nodes, turned), (p, q)
        assert p["kind"] == "opamp" or n.number(q["value"], p["kind"] == "cap") == n.number(p["value"], p["kind"] == "cap") or q["value"] == p["value"], (p, q)
    other = [p for p in was["parts"] if p["kind"] not in PINS and p["ref"] not in new]
    print(f"{len(here)} parts there and back; not in a KiCad netlist: {', '.join(p['ref'] for p in other)}")
    if not run:
        return
    # the same sound: with the original's knobs, and the few parts that are formulas put back
    knob = {p["ref"].lower(): p for p in here if p["kind"] == "pot"}
    for p in got.parts:
        if p["ref"].lower() in knob and p["kind"] == "pot":
            old = knob[p["ref"].lower()]
            p.update({k: old[k] for k in ("nodes", "knob", "end", "taper") if k in old}, nodes=[{"vp15": "p15v", "vn15": "m15v"}.get(x, x) for x in old["nodes"]])
    renamed = lambda p: {**p, "nodes": [{"vp15": "p15v", "vn15": "m15v"}.get(x, x) for x in p["nodes"]]}
    parts = got.parts + [renamed(p) for p in other if p["kind"] != "volts" or p["nodes"][0] not in ("vp15", "vn15")]
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        (d / "back.json").write_text(json.dumps(dict(type="back", what="", inputs=got.inputs, outputs=got.outputs, knobs=was["knobs"], parts=parts)))
        rows = [[5 * math.sin(i * 0.02), 3 * math.sin(i * 0.031), 4 + 3 * math.sin(i * 0.001), 2.0] for i in range(9600)]
        (d / "in").write_bytes(b"".join(struct.pack("4d", *r) for r in rows))
        out = []
        for kind in ("arp2600_vca", str(d / "back.json")):
            r = subprocess.run([run, kind, d / "in", d / "out", "96000", "level2=1", "exp_amount=0.5"], capture_output=True, text=True)
            assert r.returncode == 0, r.stderr
            out.append(struct.unpack("9600d", (d / "out").read_bytes()))
        off, top = max(abs(a - b) for a, b in zip(*out)), max(map(abs, out[0]))
        print(f"loudest {top:.3f} V, largest difference {off:.2e} V")
        assert top > 0.5 and off < 1e-3 * top


def unfinished():
    net = lambda x: x
    draw = [dict(ref="R1", kind="res", value="4k7", nodes=["/in", "/a"]), dict(ref="R2", kind="res", value="10k", nodes=["/a", "/chip"]), dict(ref="C1", kind="cap", value="0.1uF", nodes=["/b", "/c"]),
            dict(ref="R3", kind="res", value="1M", nodes=["/c", "/out"]), dict(ref="Q1", kind="npn", value="BC337", nodes=["/out", "/a", "GND"]), dict(ref="R4", kind="res", value="?", nodes=["/a", "GND"])]
    got = n.Import(n.kicad(kicad(draw, net)), [("in", "audio")], ["out"])
    assert [p["value"] for p in got.parts if p["ref"] == "R1"] == ["4.7k"]
    assert [b[0] for b in got.boxes] == ["R4"] and "can't read" in got.report()
    assert "Q1: BC337 plays as 2N3904" in got.report()
    assert [p["nodes"][0] for p in got.parts if p["ref"].startswith("TIE")] == ["b"], got.report()
    got = n.Import(n.spice("a title\nV1 vcc 0 DC 12\nR1 vcc c 10k\nQ1 c b 0 mine\n.model mine NPN(BF=100)\nC1 in b 100n\nR2 b 0 1meg ; bias\nX1 c 0 thing\n"), [("in", "audio")], ["c"])
    kinds = {p["ref"]: (p["kind"], p["value"]) for p in got.parts}
    assert kinds == {"V1": ("volts", "12"), "R1": ("res", "10k"), "Q1": ("npn", "2N3904"), "C1": ("cap", "100n"), "R2": ("res", "1M")} and [b[0] for b in got.boxes] == ["X1"], (kinds, got.boxes)
    # two boards: the plug P9 and the socket J9
    plug = lambda ref, nets: (ref, "Conn_01x02", "Conn_01x02", {str(i + 1): (f"Pin_{i + 1}", x) for i, x in enumerate(nets)})
    boards = lambda: n.kicad(kicad([dict(ref="R1", kind="res", value="1k", nodes=["/in", "/a"]), dict(ref="R2", kind="res", value="2k", nodes=["/b", "/out"])], net)) + [plug("P9", ["/a", "GND"]), plug("J9", ["/b", "Net-(J9-Pad2)"])]
    assert "NOTHING REACHES 'out'" in n.Import(boards(), [("in", "audio")], ["out"]).report()
    got = n.Import(boards(), [("in", "audio")], ["out"], [("P9", "J9")])
    assert "NOTHING REACHES" not in got.report() and got.parts[0]["nodes"][1] == got.parts[1]["nodes"][0], got.parts
    print("unfinished drawings, SPICE, two boards: ok")


unfinished()
same_circuit(sys.argv[1] if len(sys.argv) > 1 else None)
