"""The 3320 filter chip and what always sits around it, shared by punchy_filter.py, chip_vcf.py and synthex_vcf.py."""


def stage(p, n, y, rf, cap, inputs=(), rn=None, low="vn15", foot=None):
    """One of the four stages: input diode, variable gain, capacitor, buffer; `inputs`: (resistor, its node, height); `foot`: the node below the capacitor, where a high-pass feeds in"""
    i, c, o = f"i{n}", f"s{n}", f"o{n}"
    for ref, node, dy in inputs:
        p.put(ref, 90, y + dy, "t"); p.name(node, f"{ref}.0", "left"); p.wire(i, f"{ref}.1", (125, y + dy), (125, y)) if dy else p.wire(i, f"{ref}.1", (125, y))
    if n == 1 and inputs:
        p.name(i, (170, y))  # the resonance comes back here
    if not inputs:
        p.name(i, (125, y), "left")
    p.wire(i, (125, y), (330, y)); p.put(f"IC_in{n}", 260, y + 62, "b"); p.wire(i, (260, y), (260, y + 42)); p.put(f"IC_cell{n}", 400, y, "b")
    p.wire("ica", (400, y + 20), (400, y + 36)); p.name("ica", (400, y + 36), "down")
    if rn:
        p.put(rn, 150, y + 45); p.wire(i, (150, y), f"{rn}.0"); p.name(low, f"{rn}.1", "down")
    p.wire(c, (470, y), (600, y)); p.put(cap, 535, y + 40); p.wire(c, (535, y), f"{cap}.0"); p.name(foot or "0", f"{cap}.1", "down")
    p.put(f"IC_buf{n}", 670, y, "b"); p.wire(o, (740, y), (810, y)); p.name(o, (810, y), "right")
    p.put(rf, 500, y - 50, "t"); p.wire(i, (260, y), (260, y - 50), f"{rf}.0"); p.wire(o, f"{rf}.1", (775, y - 50), (775, y))
    p.read(c, 525, y + 62, "left"); p.read(o, 785, y + 22)


def resonance(p, x, y, q, rc):
    """The amplifier that sends the output back to the first stage. Its box is at x, y; `q` and `rc` come from the left."""
    p.put("IC_res", x, y, "b"); p.wire("q", q, (x - 70, y)); p.wire("i1", (x + 70, y), (x + 120, y)); p.name("i1", (x + 120, y), "right")
    p.wire("rc", rc, (x, rc[1]), (x, y + 20)); p.put("IC_rc", x + 60, rc[1] + 40); p.wire("rc", (x, rc[1]), (x + 60, rc[1]), "IC_rc.0"); p.ground("IC_rc.1")


def rails(p, x, y, high="vp15", low="vn15"):
    for ref, node, dy in (("VP", high, 0), ("VN", low, 60)):
        p.put(ref, x, y + dy, "b"); p.wire(node, (x + 70, y + dy), (x + 85, y + dy)); p.name(node, (x + 85, y + dy), "right")


def control(p, pots, plain, ra, rb):
    """Everything that moves the cutoff. `pots`: (pot, its top, wiper, resistor, height), `plain`: (resistor, node, height)"""
    for pot, top, w, r, y in pots:
        p.put(pot, 120, y); p.name(top, f"{pot}.0"); p.ground(f"{pot}.2"); p.put(r, 230, y, "t"); p.wire(w, f"{pot}.1", f"{r}.0"); p.wire("cs", f"{r}.1", (300, y))
    for r, node, y in plain:
        p.put(r, 230, y, "t"); p.name(node, f"{r}.0", "left"); p.wire("cs", f"{r}.1", (300, y))
    ys = [q[4] for q in pots] + [q[2] for q in plain] + [150, 220]
    p.wire("cs", (300, min(ys)), (300, max(ys))); p.put("IC2b", 480, 230, "u"); p.wire("cs", (300, 220), "IC2b.1"); p.ground("IC2b.0")
    p.put("R13", 400, 150, "t"); p.wire("cs", (300, 150), "R13.0"); p.put("RV7", 500, 150, "tf"); p.wire("ct", "R13.1", "RV7.2"); p.wire("co", "RV7.0", (570, 150), (570, 230)); p.wire("co", "RV7.1", (545, 130), (545, 150))
    p.put(ra, 640, 230, "t"); p.wire("co", "IC2b.2", f"{ra}.0"); p.put(rb, 710, 270); p.wire("fc", f"{ra}.1", (750, 230)); p.wire("fc", (710, 230), f"{rb}.0"); p.ground(f"{rb}.1")
    p.put("IC_a", 820, 230, "b"); p.wire("ica", (820, 210), (820, 190)); p.name("ica", (820, 190))
    p.read("co", 480, 275); p.read("fc", 695, 290, "left")
