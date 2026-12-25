"""Merging a branch into vco555-local: every conflict so far was "both sides added a circuit to a list". Run while the merge is open, from the repo root."""
import re
import subprocess

E = '"echo3205", "echo3005", '  # what the other branch adds to lists of kinds
HOW = {  # file: one entry per conflict, a function of (ours, theirs)
    "README.md": [lambda a, b: a.rstrip("\n") + "\n" + b],
    "circuit_clap/README.md": [
        lambda a, b: a.replace("`wasp` (", re.search(r"`echo3205` \(.*?five pages\), ", b)[0] + "`wasp` (", 1).replace("`wasp.py`", "`wasp.py`, `echo3205.py`, `echo3005.py`", 1),
        lambda a, b: a + b],
    "circuit_clap/src/doc.rs": [lambda a, b: a.replace("40]", "44]")],
    "circuit_clap/src/editor_tests.rs": [lambda a, b: a.replace('"wasp", ', '"wasp", ' + E)],
    "circuit_clap/src/schematic.rs": [
        lambda a, b: a.replace("29] = [", "31] = [" + re.search(r'\("echo3005".*?echo3205\.json"\)\), ', b)[0]),
        lambda a, b: a + "        }\n" + b],
    "circuit_engine/src/circuit/bank/frozen/mod.rs": [lambda a, b: a.replace("table!(", "table!(echo3005 echo3205 ")],
    "circuit_engine/src/circuit/mod.rs": [lambda a, b: b.replace('"ota", ', '"ota", "inverter", ')],
    "circuit_engine/tests/circuit.rs": [lambda a, b: a.replace('"wasp", ', '"wasp", ' + E)] * 3,
    "circuit_engine/tests/voices.rs": [lambda a, b: a.replace('("wasp", 8', re.search(r'\("echo3005", 8.*?\("echo3205", 1, Level::Plain, false\), ', b)[0] + '("wasp", 8', 1)],
}
open_ = subprocess.run(["git", "diff", "--name-only", "--diff-filter=U"], capture_output=True, text=True, check=True).stdout.split()
assert set(open_) == set(HOW), set(open_) ^ set(HOW)
for f, how in HOW.items():
    parts = re.split(r"<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n", open(f).read(), flags=re.S)
    assert len(parts) == 3 * len(how) + 1, (f, len(parts))
    out = parts[0]
    for i, h in enumerate(how):
        a, b, rest = parts[3 * i + 1:3 * i + 4]
        new = h(a, b)
        assert new not in (a, b), (f, i)
        out += new + rest
    open(f, "w").write(out)
