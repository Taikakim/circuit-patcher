"""Writes shared_fixture.json: the shared-current filter as first tried in Python (lab repo, boomstar_diff/spice/ideas). Run with numba:
    PYTHONPATH=<lab>/stable-audio-tools/scripts/synth_inversion/boomstar_diff/spice/ideas python make_shared_fixture.py"""
import json, os
import numpy as np
from shared_current import run
SR, N = 384000, 19200
t = np.arange(N) / SR
x = 4 * np.sin(2 * np.pi * 110 * t) + 2 * np.sin(2 * np.pi * 330 * t)
damp = lambda r: 1.4 * (1 - r) ** 1.5 - 0.4 * r ** 6
out = []
for name, r, kw in (("duck", .73, dict(greed=3, memory=.01)), ("growl", .73, dict(greed=1, memory=.003)), ("magic, tilted", .6, dict(greed=2, memory=.002, energy=2, tilt=.7)),
                    ("steep", .7, dict(greed=1.5, memory=.004, poles=4)), ("leash, vanishing, hot", .5, dict(greed=1.2, memory=.001, energy=-1.5, floor=.5, drive=2.5))):
    lp, bp, hp, share = run(x, 700 * 2 ** (8 * t), SR, sub=1, damp=damp(r), **kw)
    k = {"greed": 1, "memory": .003, "energy": 0, "tilt": 0, "floor": .02, "drive": 1, "poles": 2, **kw}
    out.append(dict(name=name, knobs=[700, r, k["greed"], k["memory"], k["energy"], k["tilt"], k["floor"], k["drive"], float(k["poles"] == 4)],
                    lp=[round(float(v), 9) for v in lp[::60]], share=[round(float(v), 9) for v in share[::60]]))
json.dump(dict(sr=SR, cases=out), open(os.path.dirname(os.path.abspath(__file__)) + "/shared_fixture.json", "w"), separators=(",", ":"))
