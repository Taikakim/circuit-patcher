"""Merging main into vco555-local: take main's files and add the VCO-555 to them again. Run while the merge is open, from the repo root."""
import subprocess,re
NEW = "wasp"  # the branch being merged in
show=lambda ref,f: subprocess.run(["git","show",f"{ref}:{f}"],capture_output=True,text=True,check=True).stdout
def put(f,*ab):
    s=show(NEW,f)
    for a,b in ab:
        assert a in s,(f,a); s=s.replace(a,b)
    open(f,"w").write(s)
old=lambda f: show("vco555-local",f)
line=lambda s,k: next(l for l in s.split("\n") if k in l)+"\n"
kinds=lambda s: ('"folder259", "prism"','"folder259", "vco555", "prism"')
put("README.md",("The Bass++ drum is a design",line(old("README.md"),"The VCO-555 is a design")+"The Bass++ drum is a design"))
o=old("circuit_clap/README.md")
put("circuit_clap/README.md",("  | Prism oscillator",line(o,"| VCO-555 oscillator")+"  | Prism oscillator"),("`resonators.py` and","`resonators.py`, `wasp.py`, `vco555.py` and"),("`prism` (Prism","`vco555` (VCO-555 oscillator, four pages, NOT PUBLISHED), `prism` (Prism"))
s=show(NEW,"circuit_clap/src/schematic.rs"); n=int(re.search(r"const DRAWINGS: \[\(&str, &str\); (\d+)\]",s)[1])
put("circuit_clap/src/schematic.rs",(f"&str); {n}] = [",f'&str); {n+1}] = [("vco555", include_str!("../drawings/vco555.json")), '))
s=show(NEW,"circuit_clap/src/doc.rs"); n=int(re.search(r"const FACTORY: \[\(&str, &str\); (\d+)\]",s)[1])
put("circuit_clap/src/doc.rs",(f"FACTORY: [(&str, &str); {n}]",f"FACTORY: [(&str, &str); {n+1}]"),('    ("Oscillators", include_str!("../patches/prism.json")),\n','    ("Oscillators", include_str!("../patches/vco555.json")),\n    ("Oscillators", include_str!("../patches/prism.json")),\n'),('"digisound80", "prism", "trisine"]','"digisound80", "vco555", "prism", "trisine"]'))
put("circuit_engine/src/blocks/mod.rs",('    ("prism", ','    ("vco555", include_str!("../../circuits/vco555.json"), Parts),\n    ("prism", '))
put("circuit_engine/src/circuit/bank/frozen/mod.rs",("mod prism;","mod prism;\nmod vco555;"),("table!(","table!(vco555 "))
put("circuit_engine/src/circuit/mod.rs")
put("circuit_engine/tests/circuit.rs",kinds(0))
o=old("circuit_engine/tests/oscillator.rs"); sync="/// Sync resets the timer, which"
tail=o[o.index(sync):]; tail=tail[:tail.index("\n}\n")+3]
put("circuit_engine/tests/oscillator.rs",('&[("prism", 0, "C1")]','&[("prism", 0, "C1"), ("vco555", 1, "C4")]'))
open("circuit_engine/tests/oscillator.rs","a").write("\n"+tail)
put("circuit_engine/tests/voices.rs",('&[("prism", 0, 2)]','&[("prism", 0, 2), ("vco555", 1, 2)]'))
o=old("circuit_clap/src/editor_tests.rs"); a=o.index("    // Hz, highest and lowest of a node of the VCO-555"); b=o.index('    test("vco555"'); b=o.index("    ]);\n",b)+8
put("circuit_clap/src/editor_tests.rs",kinds(0),("    // Hz, highest and lowest of a node of the Prism",o[a:b]+"    // Hz, highest and lowest of a node of the Prism"),
    ('        ("Prism", "38_prism"',line(o,'"31_vco555"')+line(o,'"32_vco555"')+'        ("Prism", "38_prism"'))
