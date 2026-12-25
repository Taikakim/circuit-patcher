"""Merging a branch into vco555-local: every conflict so far was "both sides added a circuit to a list". Run while the merge is open, from the repo root."""
import re
import subprocess

E = '"rackdelay", '  # what the other branch adds to lists of kinds
HOW = {  # file: one entry per conflict, a function of (ours, theirs)
    "circuit_clap/README.md": [lambda a, b: a.replace("`buzzy_filter` (", re.search(r"`rackdelay` \(.*?studio delay\"\), ", b)[0] + "`buzzy_filter` (", 1).replace("`buzzy_filter.py`", "`buzzy_filter.py`, `rackdelay.py`", 1)],
    "circuit_clap/src/editor_tests.rs": [lambda a, b: a.replace('"buzzy_filter", ', '"buzzy_filter", ' + E)],
    "circuit_clap/src/schematic.rs": [lambda a, b: a.replace("31] = [", "32] = [" + re.search(r'\("rackdelay".*?rackdelay\.json"\)\), ', b)[0])],
    "circuit_engine/src/circuit/bank/frozen/mod.rs": [lambda a, b: a.replace("table!(", "table!(rackdelay ")],
    "circuit_engine/tests/circuit.rs": [lambda a, b: a.replace('"buzzy_filter", ', '"buzzy_filter", ' + E)] * 3,
    "circuit_engine/tests/voices.rs": [lambda a, b: a.replace('("buzzy_filter", 8', re.search(r'\("rackdelay", 8.*?\("rackdelay", 1, Level::Plain, false\), ', b)[0] + '("buzzy_filter", 8', 1)],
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
