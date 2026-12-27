#!/usr/bin/env python3
"""Lays out the tape machine and writes tapedeck.json next to this file; see page.py. The pages it shares with the echo with free heads are functions."""
from page import Page, save, start

INSPECTOR = [480, 470, 460, 107]


def names(p, side, *all):
    """(node, body x, body y): a short wire off a box, with the node's name at its end"""
    dx, dy = dict(up=(0, -15), down=(0, 15), left=(-15, 0), right=(15, 0))[side]
    for node, x, y in all:
        p.wire(node, (x, y), (x + dx, y + dy)); p.name(node, (x + dx, y + dy), side)


def onto(places, echo):
    p = Page("Onto the tape", INSPECTOR, drive=[110, 175], treble=[280, 225], bias=[760, 385])
    p.put("INPUT", 110, 110, "b"); names(p, "left", ("in", 40, 110))
    if echo:
        names(p, "down", ("hc", 60, 130))
    p.wire("x", (180, 110), (210, 110)); p.put("SHELF", 280, 110, "b"); p.wire("x", (195, 110), (195, 170), (350, 170))
    p.wire("lp", (350, 110), (420, 110), (420, 150)); p.put("C1", 460, 80); p.wire("lp", (420, 110), (440, 110), (440, 60), (460, 60)); p.ground("C1.1"); p.put("REC", 420, 170, "b")
    p.wire("r", (490, 170), (510, 170)); p.put("R1", 530, 170, "t"); p.wire("rh", (550, 170), (600, 170)); p.put("TAPE", 710, 170); p.ground("TAPE.4"); p.name("his", "TAPE.9", "left")
    names(p, "right", ("h1", 820, 140), ("h2", 820, 170), ("h3", 820, 200))
    names(p, "up", ("stk", 630, 110), *((n, 660 + 30 * i, 110) for i, n in enumerate(places)), ("rgh", 750, 110), ("drp", 780, 110))
    names(p, "down", ("spd", 630, 230), ("unst", 670, 230), ("bdb", 750, 230), ("far", 790, 230))
    p.put("BIAS", 760, 320, "b"); names(p, "up", ("bdb", 760, 300))
    p.read("x", 200, 185); p.read("rh", 495, 205)
    p.zone("Treble first", "violet", [210, 45], [[204, 55, 290, 145]], "Tape loses high notes, the more the slower it runs. So they are recorded stronger, up to four times. The knob treble shifts that; in its middle, what comes back is as bright as what went in, "
           "for every tape at its usual speeds. The price: treble is the first thing to be too loud for the tape.", tries=[("C1", 0.3, "duller at slow speed")])
    p.zone("The tape", "amber", [590, 50], [[588, 105, 245, 130]], "Not a part to solder but a model of one: magnetic particles that turn over or do not, five layers deep. Loud notes round off. High notes have a second limit: "
           "on tape they are short magnets side by side with their poles against each other, and beyond some strength these wipe each other out. Then louder in means quieter out, and an attack loses its edge.")
    p.zone("Bias", "pink", [600, 318], [[688, 296, 144, 48]], "A tone far above hearing that shakes the particles while the sound decides which way they fall. Without it tape distorts badly. Too little: brighter, gritty. Too much: it wipes the treble it has just recorded.")
    return p


def machine(echo):
    p = Page("The machine", INSPECTOR, speed=[110, 165], tape=[420, 165], hiss=[580, 165], wear=[740, 165], wobble=[110, 355], age=[500, 355])
    p.put("MOTOR", 110, 100, "b"); names(p, "down", ("mod", 160, 120)); p.wire("tgt", (180, 100), (200, 100)); p.put("FLYWHEEL", 220, 100, "t"); p.wire("spd", (240, 100), (310, 100)); p.name("spd", (310, 100), "right")
    p.put("INERTIA", 270, 140); p.wire("spd", (270, 100), (270, 120)); p.ground("INERTIA.1")
    for ref, node, x, y in (("STOCK", "stk", 420, 100), ("HISS", "his", 580, 100), ("WEAR", "far", 740, 100), ("WOBBLE", "unst", 110, 290), ("COAT", "rgh", 420, 290), ("DIRT", "drp", 580, 290)):
        p.put(ref, x, y, "b"); names(p, "up", (node, x, y - 20))
    p.read("spd", 300, 125)
    p.zone("Motor", "green", [40, 30], [[38, 78, 262, 100]], "Sets the speed, each quarter of a turn doubles it. A motor is heavy: the pitch of what is on the tape glides after the knob. The input mod adds an octave per volt; far below zero the tape stops." if not echo else
           "Sets the speed and with it all echo times. A motor is heavy: the pitch of what is on the tape glides after the knob. The input mod adds an octave per volt.", tries=[("INERTIA", 0.1, "the speed follows ten times faster")])
    p.zone("Which tape", "amber", [350, 25], [[348, 70, 144, 54]], "Six tapes that differ in how hard they are to magnetise, how much they hold and how thick they are. A thick one takes more level, a hard one keeps more treble. The machine is adjusted to each. A new tape starts empty.")
    p.zone("Hiss and dirt", "blue", [510, 25], [[508, 70, 304, 54]], "Some particles point the wrong way by chance: hiss, set to the figures of the makers. Dirt lifts the tape off the playback heads by micrometres; that is nothing to a bass note and much to a cymbal, whose waves on slow tape are that short.")
    p.zone("Unsteady", "pink", [40, 218], [[38, 260, 144, 54]], "Three things at once: the motor's turn, slow friction, and the tape rubbing over the heads like a bow on a string, three thousand times a second. The last one puts a rough edge on loud high notes.")
    p.zone("An old tape", "violet", [350, 218], [[348, 260, 304, 54]], "The coating is not even: a noise that is only there together with sound. Turned further up, lumps lift the tape for a few milliseconds, and the treble drops out.")
    return p


def heads(all, echo):
    p = Page("Three heads" if echo else "Back from the tape", INSPECTOR, **({"level": [735, 225]} if not echo else {}))
    for n, y in all:
        n = str(n)
        p.name("h" + n, (100, y - 10), "left"); p.put("IC" + n, 200, y); p.wire("h" + n, (100, y - 10), f"IC{n}.0"); p.wire("f" + n, f"IC{n}.1", (105, y + 10))
        p.put(f"R{n}1", 105, y + 50); p.wire("f" + n, (105, y + 10), (105, y + 30)); p.ground(f"R{n}1.1")
        p.put(f"R{n}2", 255, y + 45, "b"); p.put(f"C{n}1", 365, y + 45, "t"); p.wire("f" + n, (160, y + 10), (160, y + 45), (185, y + 45)); p.wire("c" + n, (325, y + 45), (345, y + 45)); p.wire("a" + n, (385, y + 45), (410, y + 45), (410, y))
        p.put(f"R{n}3", 255, y + 85, "t"); p.wire("f" + n, (160, y + 45), (160, y + 85), (235, y + 85)); p.wire("a" + n, (275, y + 85), (410, y + 85), (410, y + 45))
        p.wire("a" + n, f"IC{n}.2", (440, y)); p.put(f"C{n}2", 460, y, "t"); p.wire("o" + n, (480, y), (540, y)); p.put(f"R{n}4", 510, y + 40); p.wire("o" + n, (510, y), (510, y + 20)); p.ground(f"R{n}4.1"); p.name("o" + n, (540, y), "up")
        p.read("a" + n, 300, y - 15)
    return p


CURVE = ("A head does not hear the magnetism but how fast it changes, so high notes come out far too loud and low ones too soft. This amplifier turns that round again: its gain halves with every octave, "
         "and flattens out at the top, where the tape is weak. Where, is a standard for each speed.")

if __name__ == "__main__":
    start("tapedeck")
    onto(["p1", "p1", "p1"], False)
    p = machine(False)
    p.put("GAP", 740, 290, "b"); names(p, "up", ("p1", 740, 270))
    p.zone("Place of the head", "green", [670, 218], [[668, 260, 144, 54]], "The playback head stands behind the record head, so the sound comes out late: 6 ms at the slowest speed, 0.4 at the fastest. On a real machine it is some centimetres and ten to a hundred times as long.")
    p = heads([(1, 160)], False)
    p.put("OUTPUT", 720, 160, "b"); p.wire("o1", (540, 160), (650, 160)); p.wire("out", (790, 160), (840, 160)); p.name("out", (840, 160), "right"); p.read("out", 795, 145)
    p.zone("Playback curve", "blue", [90, 60], [[85, 130, 340, 135]], CURVE, tries=[("C11", 0.5, "twice as loud, except in the highest notes")])
    p.zone("Same loudness", "green", [610, 80], [[648, 138, 144, 44]], "Undoes what the knob drive did, so that you hear what the tape does and not just more of it.")
    save("tapedeck")
