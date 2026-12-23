# Regenerates polivoks_v3_fixture.json from the SPICE-checked Python model (every 20th sample of the core low-pass).
# From scripts/synth_inversion/: PYTHONPATH=$PWD <venv>/python circuit_engine/tests/make_fixture.py
import json
from pathlib import Path

import numpy as np

from boomstar_diff.spice.polivoks_v3 import polivoks

cases = []
for name, sr, amp, cv, res, lim, rail in (("quiet", 384e3, 0.5, 0, 0.9, 0, 10.5), ("hot, starved", 384e3, 5, -3, 0.9, 0, 10.5),
                                          ("self-oscillating", 768e3, 0.2, 2.6, 1.0, 0, 13.5), ("diode limiter", 768e3, 1, 1, 1.0, 1, 10.5)):
    t = np.arange(8000) / sr
    lp = polivoks(10.5 * np.tanh(amp * np.sin(2 * np.pi * 220 * t) / 10.5), sr, cv, res, noise=False, limiter=bool(lim), rail=rail)
    cases.append(dict(name=name, sr=sr, amp=amp, cv=cv, res=res, limiter=lim, rail=rail, lp=lp[::20].tolist()))
(Path(__file__).parent / "polivoks_v3_fixture.json").write_text(json.dumps(cases))
