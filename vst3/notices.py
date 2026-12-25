"""Licence texts of everything that ends up in the plugin: the Rust crates it uses, clap-wrapper, CLAP and the VST3 SDK. Stops if a crate is only to be had
under a licence that asks for more than its notice. Run by release.sh."""
import json, pathlib, subprocess, sys
crate, work = sys.argv[1], pathlib.Path(sys.argv[2])
meta = {}
for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-gnu"):
    m = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target], cwd=crate))
    nodes, todo, seen = {n["id"]: n for n in m["resolve"]["nodes"]}, [m["resolve"]["root"]], set()
    while todo:
        i = todo.pop()
        if i in seen: continue
        seen.add(i)
        # what only tests or the build itself use is not in the plugin
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    meta.update({p["id"]: p for p in m["packages"] if p["id"] in seen})
def texts(folder):
    return [f.read_text(errors="replace").strip() for f in sorted(folder.iterdir()) if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE", "OFL"))]
parts = [("clap-wrapper", "MIT", texts(work / "clap-wrapper")), ("CLAP", "MIT", texts(work / "clap")), ("Steinberg VST3 SDK 3.8.0", "MIT", texts(work / "vst3sdk"))]
for p in sorted(meta.values(), key=lambda p: p["name"]):
    if p["name"] in ("circuit_clap", "circuit_engine"): continue
    folder = pathlib.Path(p["manifest_path"]).parent
    ways = (p["license"] or "?").replace("/", " OR ").split(" OR ")
    if all("GPL" in w or w == "?" for w in ways): sys.exit(f"{p['name']}: licence {p['license']}")
    parts.append((f"{p['name']} {p['version']}", p["license"], texts(folder) or texts(folder.parent)))
print("Circuit Patcher contains the following works of others.\n")
for n, l, _ in parts: print(f"  {n}: {l}")
shown = {}
for n, _, t in parts:
    for x in t: shown.setdefault(x, []).append(n)
for x, names in shown.items(): print("\n" + "=" * 100 + "\n" + ", ".join(names) + "\n" + "-" * 100 + "\n" + x)
