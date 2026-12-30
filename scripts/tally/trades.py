"""What shows from the street what the people of a house live by.

It hangs under the first storey that goes out over the wall, between two of its knees, from a pole along the
joists. `streets.py` says who hangs out what. Who lives where is in `assets/world/homes.json`, and their
trades in the sheets under `lore/characters`. Everybody walks under it, so it ends over their heads.
"""
from math import cos, pi, sin

import numpy as np

import bellside
import westway
import yard
from kit import UP, vec
from square import OLD

HEMP, BIRCH = vec(0.62, 0.47, 0.30), vec(0.34, 0.25, 0.17)
# How much of the wall each of them takes.
WIDE = dict(
    hoops=1.75, tools=1.5, ropes=1.2, brooms=1.1, lamps=1.3, planks=2.5, shield=1.9, food=1.6,
    skeins=1.5, oars=1.5, fish=1.1, tubs=1.3, kegs=1.5, pans=1.4, candles=1.1, shoes=1.2, pots=1.4, spices=1.3, wheel=1.0, keys=1.1, knives=1.2, eggs=1.1, pails=1.3, fruit=1.2, salt=0.82, hides=1.6, herbs=1.4, simples=2.8, reeds=1.7, badges=1.2, moulds=1.55, chisels=1.3, plumbs=1.4, cakes=1.2, irons=1.4,
    lenses=1.5, packs=1.7, baskets=1.5, fowl=1.7, kindling=1.6, cloaks=2.85, pawned=1.4,
)
# The least that they need under the joists. What is short needs less.
LEAST, SHORT = 0.42, 0.36
SHORTER = {"lenses": 0.30, "baskets": 0.30}
# From the foot of the joists up to the boards of the floor, where the ropes are made fast between two of them.
BOARDS = 0.27
SMALL = {"moulds", "chisels", "plumbs", "cakes", "irons", "hides", "herbs", "simples", "reeds", "badges", "skeins", "fish", "pans", "candles", "keys", "knives", "eggs", "pails", "fruit", "wheel", "pawned"}
# These lie in loops of rope, or have a line of their own.
NO_POLE = {"irons", "planks", "shield", "oars", "wheel"}


def dull(albedo):
    """A colour for the plain material."""
    import glaziers

    return glaziers.colour(albedo)


def spot(h, wide):
    """Where along the wall there is room: the part of the house and the place."""
    best = None
    for p in h.parts:
        for u in np.linspace(p.a + wide / 2 + 0.2, p.b - wide / 2 - 0.2, 40) if p.wide > wide + 0.4 else ():
            busy = [(v, half + 0.15) for v, half, *_ in h.sails] + [(v, 0.12) for _, v, *_ in h.hooks]
            if h.id in h.street.wash:
                # The washing hangs there, from the first of these to the other.
                start, knee = h.street.wash[h.id]
                ends = h.hooks[start][1] if type(start) is int else start, h.hooks[knee][1]
                busy.append((sum(ends) / 2, abs(ends[1] - ends[0]) / 2))
            clear = min((abs(u - v) - half - wide / 2 for v, half in busy), default=1.0)
            if clear > 0 and h.free((u - wide / 2, u + wide / 2), (2.6, 3.9)) and (best is None or min(clear, 0.3) > best[0] + 0.01):
                best = min(clear, 0.3), p, float(u)
    return best and best[1:]


def hang(k, h, what, clear, r):
    """Hang it out. Gives whether there was room."""
    if what in ("banner", "bench"):
        return banner(k, h, r) if what == "banner" else banner(k, h, r, 0.30, 1.25, clear)
    found = spot(h, WIDE[what])
    if found is None:
        return False
    p, u = found
    if h.levels > 1:
        first = min(p.feet)
        top, d = p.feet[first] - 0.05, p.outs[first] * 0.55
    else:
        # Under the loft, or under the eaves, where the ends of the rafters come lower.
        top, d = (h.eave - 0.25, p.front * 0.55) if p.front > 0.3 else (h.eave - 0.45, 0.27)
    room = top - clear
    if room < SHORTER.get(what, SHORT if what in SMALL else LEAST):
        return False
    wide = WIDE[what]
    if what in SMALL - NO_POLE and room > 0.75:
        # High up nobody would see it before the dark. The pole comes down on two ropes.
        for way in (-1, 1):
            k.pole(h.side.at(u + way * wide * 0.46, top + BOARDS, d), h.side.at(u + way * wide * 0.46, clear + 0.60, d), 0.010, HEMP * 0.7, k.sack, 4, 1.0, ends=False)
        top, room = clear + 0.60, 0.60
    if what not in NO_POLE:
        k.pole(h.side.at(u - wide / 2 - 0.08, top, d), h.side.at(u + wide / 2 + 0.08, top, d), 0.028, OLD * 0.5, n=5)
    MADE[what](k, h.side.frame(u, top, d), min(room, 0.85), r)
    return True


def ring(k, f, wide, thick, tone, m, n=10, share=1.0):
    """A hoop that hangs from its highest point, or a part of one that is open below."""
    at = lambda t: f.at(wide * sin(t), -wide + wide * cos(t), 0)
    ends = np.linspace(-pi * share, pi * share, n + 1)
    for a, b in zip(ends, ends[1:]):
        k.pole(at(a), at(b), thick, tone, m, 4, 1.0, ends=share < 1, spread=0.05)


def hoops(k, f, room, r):
    """Hoops of hazel for casks, from the largest to the least."""
    for i in range(6):
        wide = min(0.30 - 0.026 * i, room / 2 - 0.02)
        ring(k, f.on(-0.70 + 0.28 * i, -0.02, 0, turn=r.uniform(50, 82)), wide, 0.016, OLD * r.uniform(0.75, 1.0), k.oak, 11)


def tools(k, f, room, r):
    """What a smith has made: tongs, shoes for horses on a hook, a chain, a spade and a grate."""
    iron = dull((0.030, 0.029, 0.028))
    for x, turn in ((-0.62, 40), (0.10, 62)):
        g, long = f.on(x, 0, 0, turn=turn), min(room, 0.62)
        for way in (-1, 1):
            k.pole(g.at(way * 0.07, 0, 0), g.at(-way * 0.02, -long * 0.72, 0), 0.013, iron, k.dark, 4, 1.0, ends=False)
            k.pole(g.at(-way * 0.02, -long * 0.72, 0), g.at(way * 0.045, -long, 0), 0.016, iron, k.dark, 4, 0.8)
    for i in range(3):
        g = f.on(-0.30, -0.03 - 0.06 * i, 0, turn=60 + 9 * i)
        ring(k, g, 0.105, 0.017, iron, k.dark, 7, share=0.80)
    for i in range(int(min(room, 0.7) / 0.10)):
        ring(k, f.on(0.38, -0.10 * i, 0, turn=90 * (i % 2)), 0.055, 0.011, iron, k.dark, 5)
    g, high = f.on(0.64, 0, 0, turn=52), min(room, 0.60)
    k.plain(k.dark, g, (-0.13, 0.13), (-high, -high + 0.30), (-0.012, 0.012), iron, skip="")
    k.pole(g.at(0, -high + 0.28, 0), g.at(0, 0, 0), 0.018, OLD * 0.6, n=5, ends=False)


def ropes(k, f, room, r):
    """New rope for a well, in two coils, and an old one beside them."""
    for x, wide, tone in ((-0.40, 0.25, HEMP), (0.08, 0.23, HEMP * 0.92), (0.46, 0.17, HEMP * 0.5)):
        g = f.on(x, -0.02, 0, turn=r.uniform(12, 30))
        wide = min(wide, room / 2 - 0.06)
        for shrink, side in ((0.0, 0.0), (0.045, 0.03), (0.02, -0.035)):
            ring(k, g.on(0, -shrink, side), wide - shrink, 0.030, tone * r.uniform(0.85, 1.05), k.sack, 11)


def brooms(k, f, room, r):
    """Besoms of birch, with their heads down."""
    long = min(room, 0.80)
    for x in (-0.40, 0.0, 0.40):
        g = f.on(x + r.uniform(-0.04, 0.04), 0, 0, turn=r.uniform(0, 90), roll=r.uniform(-5, 5))
        k.pole(g.at(0, 0.02, 0), g.at(0, -long + 0.30, 0), 0.016, OLD * 0.8, n=5, ends=False)
        k.tint(k.sack, BIRCH, 0.1)
        k.lathe(k.sack, g, [(0.0, -long), (0.115, -long + 0.02), (0.085, -long + 0.22), (0.035, -long + 0.36), (0.0, -long + 0.37)], n=7)
        k.tint(k.sack, HEMP * 0.7, 0.05)
        k.lathe(k.sack, g, [(0.060, -long + 0.27), (0.066, -long + 0.29), (0.056, -long + 0.32)], n=7)


def lamps(k, f, room, r):
    """Lanterns that wait to be hung out in the evening. None of them burns, for it is day when they are here."""
    iron = dull((0.016, 0.015, 0.014))
    for x, size in ((-0.46, 0.095), (0.0, 0.115), (0.44, 0.095)):
        high = min(0.34 * size / 0.115, room - 0.08 - size)
        g = f.on(x, -0.05 - high - size, 0, turn=r.uniform(15, 75))
        k.plain(k.dark, g, (-size, size), (0.0, 0.025), (-size, size), iron, skip="")
        for sx in (-1, 1):
            for sz in (-1, 1):
                k.plain(k.dark, g, sorted((sx * size, sx * (size - 0.016))), (0.02, high), sorted((sz * size, sz * (size - 0.016))), iron, skip="du")
        inner = size - 0.012
        k.plain(k.dark, g, (-inner, inner), (0.025, high), (-inner, inner), dull((0.110, 0.082, 0.038)), skip="du", spread=0.05)
        k.dark.brush = iron
        k.lathe(k.dark, g, [(size * 1.42, high), (size * 0.40, high + size * 0.75), (0.0, high + size * 0.85)], n=4)
        k.pole(g.at(0, high + size * 0.7, 0), g.at(0, high + size + 0.05, 0), 0.008, iron, k.dark, 4, 1.0, ends=False)


def planks(k, f, room, r):
    """Boards and a ladder that lie in two loops of rope under the joists, out of the rain."""
    half = WIDE["planks"] / 2
    for x in (-0.72, 0.72):
        for a, b in (((-0.26, BOARDS), (-0.26, -0.36)), ((-0.26, -0.36), (0.26, -0.36)), ((0.26, -0.36), (0.26, BOARDS))):
            k.pole(f.at(x, a[1], a[0]), f.at(x, b[1], b[0]), 0.016, HEMP * 0.6, k.sack, 4, 1.0, ends=False)
    for i in range(4):
        side = -0.13 + 0.24 * (i % 2)
        y = -0.315 + 0.052 * (i // 2)
        shift = r.uniform(-0.12, 0.12)
        k.beam(f.at(-half + 0.14 + shift, y, side), f.at(half - 0.14 + shift, y, side), 0.225, 0.042, OLD * r.uniform(0.7, 1.05), chip=0, spread=0.1)
    for z in (-0.17, 0.17):
        k.pole(f.at(-half + 0.1, -0.20, z), f.at(half - 0.1, -0.20, z), 0.026, OLD * 0.62, n=5)
    for x in np.linspace(-half + 0.3, half - 0.3, 7):
        k.pole(f.at(x, -0.20, -0.17), f.at(x, -0.20, 0.17), 0.016, OLD * 0.7, n=4, ends=False)


def shield(k, f, room, r):
    """The spear of a man of the watch, laid up under the joists, and his shield."""
    # Its point ends short of the next joist.
    k.pole(f.at(-1.17, -0.05, 0.05), f.at(0.47, -0.05, 0.05), 0.019, OLD * 0.8, n=5)
    k.dark.brush = dull((0.060, 0.060, 0.058))
    k.pole(f.at(0.47, -0.05, 0.05), f.at(0.70, -0.05, 0.05), 0.030, dull((0.060, 0.060, 0.058)), k.dark, 4, 0.1)
    wide = min(0.29, room / 2 - 0.05)
    g = f.on(-0.22, -0.08 - wide, 0, turn=58).on(pitch=90)
    k.tint(k.oak, OLD * vec(0.75, 0.30, 0.22), 0.05)
    k.lathe(k.oak, g, [(wide, 0.0), (wide * 0.55, 0.035), (0.0, 0.055)], n=14)
    k.lathe(k.oak, g, [(0.0, -0.005), (wide, -0.005), (wide, 0.0)], n=14)
    k.dark.brush = dull((0.045, 0.044, 0.042))
    k.lathe(k.dark, g, [(wide + 0.012, -0.012), (wide + 0.012, 0.012), (wide - 0.02, 0.016)], n=14)
    k.lathe(k.dark, g, [(0.075, 0.045), (0.055, 0.085), (0.0, 0.10)], n=8)


def food(k, f, room, r):
    """Hams, strings of onions and herbs that dry."""
    for x in (-0.60, 0.22):
        g, long = f.on(x, -0.08, 0, roll=r.uniform(-4, 4)), min(room - 0.08, 0.40)
        k.pole(g.at(0, 0.08, 0), g.at(0, -0.02, 0), 0.010, HEMP * 0.6, k.sack, 4, 1.0, ends=False)
        k.dark.brush = dull((0.085, 0.034, 0.022))
        k.lathe(k.dark, g, [(0.0, -long), (0.075, -long * 0.93), (0.105, -long * 0.68), (0.065, -long * 0.32), (0.022, -long * 0.08), (0.0, 0.0)], n=8)
    for x in (-0.24, 0.62):
        g, long = f.on(x, 0, 0), min(room, 0.55)
        for i in range(int(long / 0.085)):
            a = 2.4 * i
            ball = g.on(0.030 * cos(a), -0.05 - 0.085 * i, 0.030 * sin(a))
            k.dark.brush = dull(vec(0.150, 0.082, 0.034) * r.uniform(0.7, 1.2))
            k.lathe(k.dark, ball, [(0.0, -0.045), (0.044, -0.015), (0.036, 0.025), (0.0, 0.045)], n=6)
    for x in (-0.02, 0.44):
        long = min(room, 0.42)
        k.dark.brush = dull(vec(0.050, 0.045, 0.026) * r.uniform(0.7, 1.1))
        k.lathe(k.dark, f.on(x, 0, 0), [(0.0, -long), (0.090, -long * 0.90), (0.055, -long * 0.40), (0.018, -0.06), (0.0, 0.0)], n=6)


def skeins(k, f, room, r):
    """Hanks of yarn from the dye-house, blue from woad and red from madder, hung up to drip."""
    blue, red = vec(0.044, 0.055, 0.082), vec(0.115, 0.042, 0.032)
    for i, dye in enumerate((blue, blue * 1.5, red, blue * 0.75, blue * 1.25, red * 0.7, blue)):
        long = min(room, 0.62) * r.uniform(0.86, 1.0)
        g = f.on(-0.60 + 0.20 * i, 0.02, 0, turn=r.uniform(0, 90), roll=r.uniform(-3, 3))
        k.dark.brush = dull(dye)
        k.lathe(k.dark, g, [(0.0, -long), (0.052, -long + 0.03), (0.062, -long * 0.62), (0.040, -0.10), (0.030, 0.0)], n=6)


def loops(k, f, xs, low, half):
    """Loops of rope that come down from the boards and go in under what lies in them."""
    for x in xs:
        corners = ((-half, BOARDS), (-half, low), (half, low), (half, BOARDS))
        for a, b in zip(corners, corners[1:]):
            k.pole(f.at(x, a[1], a[0]), f.at(x, b[1], b[0]), 0.013, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def oars(k, f, room, r):
    """The oars of an old waterman and his boathook, laid up under the joists."""
    loops(k, f, (-0.45, 0.40), -0.24, 0.17)
    for z, way, y in ((-0.09, 1, -0.205), (0.07, -1, -0.195)):
        k.pole(f.at(-0.72 * way, y, z), f.at(0.32 * way, y, z), 0.024, OLD * 1.05, n=6, thin=0.9)
        k.beam(f.at(0.29 * way, y, z), f.at(0.74 * way, y, z), 0.135, 0.022, OLD * 1.1, chip=0, spread=0.05)
    k.pole(f.at(-0.66, -0.16, 0.0), f.at(0.60, -0.16, 0.0), 0.017, OLD * 0.7, n=5)
    iron = dull((0.045, 0.044, 0.042))
    k.pole(f.at(0.60, -0.16, 0.0), f.at(0.74, -0.16, 0.0), 0.020, iron, k.dark, 4, 0.2)
    k.pole(f.at(0.62, -0.16, 0.0), f.at(0.58, -0.25, 0.0), 0.012, iron, k.dark, 4, 0.5)


def fish(k, f, room, r):
    """Fish that dry, split and hung up by their tails."""
    for i in range(6):
        long = min(room, 0.44) * r.uniform(0.84, 1.0)
        g = f.on(-0.45 + 0.18 * i, 0.0, 0, turn=r.uniform(-25, 25), roll=r.uniform(-4, 4))
        # They are flat.
        g.z = g.z * 0.35
        k.dark.brush = dull(vec(0.225, 0.205, 0.165) * r.uniform(0.75, 1.1))
        k.lathe(k.dark, g, [(0.0, -long), (0.048, -long * 0.86), (0.066, -long * 0.62), (0.018, -long * 0.13), (0.050, 0.02)], n=6)


def pail(k, f, wide, high, tone, r):
    """A small vessel of staves with a hoop, seen from below."""
    k.tint(k.oak, tone, 0.08)
    k.lathe(k.oak, f, [(0.0, 0.0), (wide * 0.82, 0.0), (wide, high), (wide - 0.018, high), (wide - 0.03, high * 0.5)], n=8)
    k.dark.brush = dull((0.030, 0.029, 0.028))
    k.lathe(k.dark, f, [(wide * 0.88 + 0.004, high * 0.24), (wide * 0.91 + 0.004, high * 0.40)], n=8)


def tubs(k, f, room, r):
    """What a maker of tubs has ready: three pails by their ropes."""
    for x, wide in ((-0.44, 0.135), (0.0, 0.165), (0.45, 0.14)):
        high = min(0.30, room - 0.20) * wide / 0.165
        hang = min(0.34, room - high - 0.02) * r.uniform(0.8, 1.0)
        g = f.on(x, -hang - high, 0, turn=r.uniform(0, 90))
        pail(k, g, wide, high, OLD * r.uniform(0.95, 1.25), r)
        for way in (-1, 1):
            k.pole(g.at(way * wide * 0.96, high - 0.02, 0), g.at(0, high + hang, 0), 0.009, HEMP * 0.7, k.sack, 4, 1.0, ends=False)


def kegs(k, f, room, r):
    """Kegs that lie in slings, each with its two hoops."""
    wide = min(0.135, room / 2 - 0.09)
    for x in (-0.50, 0.0, 0.50):
        g = f.on(x, -0.09 - wide, -0.19, turn=r.uniform(-9, 9)).on(pitch=90)
        k.tint(k.oak, OLD * r.uniform(0.85, 1.15), 0.08)
        k.lathe(k.oak, g, [(0.0, 0.02), (wide * 0.74, 0.02), (wide * 0.78, 0.0), (wide, 0.19), (wide * 0.78, 0.38), (wide * 0.74, 0.36), (0.0, 0.36)], n=9)
        for y in (0.06, 0.30):
            k.dark.brush = dull((0.030, 0.029, 0.028))
            k.lathe(k.dark, g, [(wide * 0.875 + 0.004, y - 0.013), (wide * 0.875 + 0.006, y + 0.013)], n=9)
            for way in (-1, 1):
                k.pole(g.at(way * wide * 0.86, y + 0.03, wide * 0.40), f.at(x, 0.0, 0), 0.009, HEMP * 0.7, k.sack, 4, 1.0, ends=False)


def pans(k, f, room, r, pot=True):
    """The ladles of a cook, his pan and his pot."""
    iron, copper = dull((0.034, 0.033, 0.032)), dull((0.150, 0.070, 0.040))
    long = min(room, 0.46)
    for x, tone in ((-0.60, copper), (-0.44, iron)):
        g = f.on(x, 0, 0, turn=r.uniform(-20, 20))
        k.pole(g.at(0, 0, 0), g.at(0, -long + 0.05, 0), 0.010, tone, k.dark, 4, 1.0, ends=False)
        k.dark.brush = tone
        k.lathe(k.dark, g.on(0, -long, 0.035), [(0.0, 0.0), (0.050, 0.022), (0.060, 0.055), (0.0, 0.030)], n=6)
    g = f.on(-0.12, 0, 0, turn=28)
    k.pole(g.at(0, 0, 0), g.at(0, -long + 0.26, 0), 0.013, iron, k.dark, 4, 1.0, ends=False)
    k.dark.brush = iron
    k.lathe(k.dark, g.on(0, -long + 0.13, -0.02, pitch=90), [(0.0, 0.0), (0.115, 0.0), (0.135, 0.045), (0.120, 0.045), (0.105, 0.012), (0.0, 0.012)], n=10)
    if not pot:
        return
    g, wide = f.on(0.36, -long, 0), 0.135
    k.dark.brush = copper
    k.lathe(k.dark, g, [(0.0, 0.0), (wide * 0.80, 0.02), (wide, 0.09), (wide * 0.92, 0.19), (wide * 1.04, 0.21), (wide * 0.88, 0.20)], n=9)
    for way in (-1, 1):
        k.pole(g.at(way * wide, 0.19, 0), g.at(0, long, 0), 0.008, iron, k.dark, 4, 1.0, ends=False)


def moulds(k, f, room, r):
    """The boards that stones are cut by, each with the edge of another moulding."""
    long = min(room, 0.74)
    for i, edge in enumerate((
        ((0.00, 0.17), (0.18, 0.17), (0.30, 0.09), (0.44, 0.13), (0.58, 0.05), (1.00, 0.05)),
        ((0.00, 0.12), (0.22, 0.12), (0.34, 0.19), (0.50, 0.19), (0.62, 0.08), (0.80, 0.08), (1.00, 0.15)),
        ((0.00, 0.06), (0.30, 0.06), (0.42, 0.16), (0.70, 0.16), (0.82, 0.05), (1.00, 0.05)),
        ((0.00, 0.18), (0.35, 0.18), (0.50, 0.05), (0.72, 0.05), (0.84, 0.14), (1.00, 0.14)),
    )):
        g = f.on(-0.62 + 0.40 * i, -0.02, 0, turn=r.uniform(-24, 24), roll=r.uniform(-3, 3))
        tone = OLD * r.uniform(1.0, 1.35)
        for (a, w), (b, v) in zip(edge, edge[1:]):
            if b > a:
                for side in (-1, 1):
                    k.tint(k.oak, tone, 0.02)
                    k.oak.face([g.at(*p, side * 0.011) for p in ((-0.10, -a * long), (-0.10, -b * long), (v - 0.04, -b * long), (w - 0.04, -a * long))], g.z * side, [(0, a), (0, b), (0.2, b), (0.2, a)])
                k.oak.face([g.at(w - 0.04, -a * long, -0.011), g.at(w - 0.04, -a * long, 0.011), g.at(v - 0.04, -b * long, 0.011), g.at(v - 0.04, -b * long, -0.011)], g.x, [(0, a), (0.02, a), (0.02, b), (0, b)])
        k.pole(g.at(-0.03, 0.0, 0), g.at(-0.03, 0.03, 0), 0.006, HEMP, k.sack, 3, 1.0, ends=False)


def chisels(k, f, room, r):
    """Mallets of beech and a row of chisels, as a stonecutter hangs them up for the night."""
    iron = dull((0.045, 0.044, 0.043))
    for i in range(6):
        g, long = f.on(-0.50 + 0.115 * i, 0, 0, roll=r.uniform(-4, 4)), min(room - 0.12, r.uniform(0.24, 0.34))
        k.pole(g.at(0, 0.02, 0), g.at(0, -0.10, 0), 0.004, HEMP, k.sack, 3, 1.0, ends=False)
        k.pole(g.at(0, -0.10, 0), g.at(0, -0.10 - long, 0), 0.013, iron, k.dark, 5, 0.8)
    for x in (0.24, 0.50):
        g = f.on(x, 0, 0, turn=r.uniform(0, 60), roll=r.uniform(-5, 5))
        low = -min(room, 0.54)
        k.pole(g.at(0, 0.02, 0), g.at(0, low + 0.18, 0), 0.017, OLD * 1.1, n=5)
        k.tint(k.oak, OLD * 1.25, 0.05)
        k.lathe(k.oak, g, [(0.0, low), (0.062, low + 0.01), (0.082, low + 0.18), (0.0, low + 0.19)], n=8)


def plumbs(k, f, room, r):
    """Levels of wood with their plumb lines, and a square."""
    lead = dull((0.090, 0.092, 0.096))
    for x in (-0.38, 0.14):
        wide, high = 0.25, min(room - 0.06, 0.40)
        for way in (-1, 1):
            k.beam(f.at(x, -0.02, 0), f.at(x + way * wide, -high, 0), 0.05, 0.022, OLD * 1.1, chip=0, spread=0.04)
        k.beam(f.at(x - wide * 0.62, -high * 0.62, 0.0), f.at(x + wide * 0.62, -high * 0.62, 0.0), 0.05, 0.022, OLD * 1.05, chip=0, spread=0.04)
        k.pole(f.at(x, -0.03, 0.022), f.at(x, -high * 0.80, 0.022), 0.004, HEMP, k.sack, 3, 1.0, ends=False)
        k.dark.brush = lead
        k.lathe(k.dark, f.on(x, -high * 0.80, 0.022), [(0.0, -0.09), (0.022, -0.045), (0.018, 0.0), (0.0, 0.012)], n=6)
    long = min(room, 0.52)
    k.beam(f.at(0.52, 0.0, 0), f.at(0.52, -long, 0), 0.05, 0.02, OLD * 1.15, chip=0, spread=0.04)
    k.beam(f.at(0.50, -long + 0.025, 0), f.at(0.76, -long + 0.025, 0), 0.05, 0.02, OLD * 1.15, chip=0, spread=0.04)


def cakes(k, f, room, r):
    """Cakes of wax on strings, yellow from the comb and white from the bleaching ground."""
    for i in range(5):
        drop = min(room - 0.12, 0.40) * r.uniform(0.55, 1.0)
        g = f.on(-0.46 + 0.23 * i, -drop, 0, turn=r.uniform(-30, 30))
        k.pole(g.at(0, 0, 0), g.at(0, drop, 0), 0.004, HEMP, k.sack, 3, 1.0, ends=False)
        k.dark.brush = dull((0.300, 0.190, 0.060) if i % 2 else (0.390, 0.335, 0.225))
        tipped = g.on(0, 0.03, 0, pitch=90)
        k.lathe(k.dark, tipped, [(0.0, -0.03), (0.085, -0.03), (0.095, 0.0), (0.085, 0.03), (0.0, 0.03)], n=9)


def irons(k, f, room, r):
    """The rods and pokers of a furnace, laid up under the joists."""
    loops(k, f, (-0.42, 0.44), -0.20, 0.13)
    for i in range(5):
        z, y = -0.09 + 0.045 * i, -0.175 + 0.012 * (i % 2)
        shift = r.uniform(-0.08, 0.08)
        k.pole(f.at(-0.66 + shift, y, z), f.at(0.66 + shift, y, z), 0.014, dull((0.034, 0.030, 0.028)), k.dark, 5, 0.95)


def hides(k, f, room, r):
    """Hides over the pole, wet from the shambles."""
    for i in range(4):
        x, wide = -0.60 + 0.40 * i, r.uniform(0.26, 0.33)
        tone = (vec(0.150, 0.085, 0.052), vec(0.210, 0.170, 0.125), vec(0.095, 0.058, 0.040), vec(0.185, 0.120, 0.080))[i]
        for side in (-1, 1):
            line = lambda t, x=x, wide=wide, side=side: f.at(x - wide / 2 + wide * t, 0.03, side * 0.03)
            yard.piece(k, line, (0.0, 1.0), min(room, 0.62) * r.uniform(0.75, 1.0), tone, np.random.default_rng(int(r.integers(99))))


def herbs(k, f, room, r):
    """Bunches of simples that dry with their heads down: yarrow, wormwood, lavender and tansy."""
    heads = ((0.205, 0.195, 0.150), (0.105, 0.125, 0.085), (0.110, 0.095, 0.135), (0.215, 0.165, 0.060))
    for i in range(7):
        g = f.on(-0.57 + 0.19 * i, 0, 0, turn=r.uniform(0, 60), roll=r.uniform(-4, 4))
        long = min(room - 0.04, r.uniform(0.30, 0.44))
        k.pole(g.at(0, 0.03, 0), g.at(0, -0.08, 0), 0.005, HEMP, k.sack, 3, 1.0, ends=False)
        k.dark.brush = dull((0.095, 0.100, 0.060))
        k.lathe(k.dark, g, [(0.0, -long * 0.62), (0.058, -long * 0.60), (0.022, -0.09), (0.034, -0.03), (0.0, -0.02)], n=6)
        k.dark.brush = dull(heads[(i * 3) % 4])
        k.lathe(k.dark, g, [(0.0, -long), (0.050, -long * 0.94), (0.082, -long * 0.74), (0.050, -long * 0.58)], n=6)


# What the heads of a great bunch look like when they are dry: yarrow, wormwood, lavender and tansy.
DRIED = ((0.175, 0.160, 0.115), (0.100, 0.115, 0.075), (0.105, 0.092, 0.118), (0.165, 0.128, 0.058))


def sheaf(k, g, long, wide, head, r):
    """A great bunch with its heads down: a dark heart, and round that the stalks, of which no two end together."""
    k.pole(g.at(0, 0.04, 0), g.at(0, -0.10, 0), 0.010, HEMP, k.sack, 4, 1.0, ends=False)
    k.dark.brush = dull((0.050, 0.052, 0.032))
    k.lathe(k.dark, g, [(0.0, -long * 0.84), (wide * 0.60, -long * 0.70), (0.030, -0.10), (0.0, -0.05)], n=5)
    count = 9
    for i in range(count):
        t = 2 * pi * (i + r.uniform(-0.2, 0.2)) / count
        at = lambda out, y, across: g.at(sin(t) * out + cos(t) * across, y, cos(t) * out - sin(t) * across)
        belly, tip, spread = -long * r.uniform(0.52, 0.64), -long * r.uniform(0.82, 1.04), wide * r.uniform(0.72, 1.12)
        look = g.way(sin(t), 0.25, cos(t))
        k.dark.brush = dull(vec(0.092, 0.092, 0.054) * r.uniform(0.75, 1.15))
        k.dark.quad(at(0.034, -0.07, -0.012), at(wide * 0.74, belly, -wide * 0.20), at(wide * 0.74, belly, wide * 0.20), at(0.034, -0.07, 0.012), normal=look)
        k.dark.brush = dull(vec(*DRIED[head % 4]) * r.uniform(0.72, 1.15))
        k.dark.face([at(wide * 0.74, belly, -wide * 0.20), at(spread, (belly + tip) / 2, -wide * 0.27), at(spread * 0.92, tip, 0.0), at(spread, (belly + tip) / 2, wide * 0.27), at(wide * 0.74, belly, wide * 0.20)], look, [(0, 0)] * 5)


def simples(k, f, room, r):
    """All that an old seller of herbs has cut on the south wall, as long as there is room for. The longest hang
    higher up (`chapter.dried`)."""
    for i in range(7):
        g = f.on(-1.17 + 0.39 * i, 0, 0, turn=r.uniform(0, 60), roll=r.uniform(-4, 4))
        sheaf(k, g, min(room - 0.04, r.uniform(0.50, 0.62)), r.uniform(0.135, 0.165), i * 3, r)


def reeds(k, f, room, r):
    """Eels threaded on two split reeds, on their way to the smoke-hall."""
    import slip

    for z, long in ((0.09, 0.54), (-0.09, 0.46)):
        slip.eels(k, f.at(-0.78, 0.0, z), f.at(0.78, 0.0, z), min(room - 0.04, long), r, f.z, gap=0.15)


def badges(k, f, room, r):
    """Badges of tin and lead for the pilgrims, sewn in rows on dark cloth."""
    long = min(room, 0.62)
    yard.piece(k, lambda t: f.at(-0.52 + 1.04 * t, 0.0, 0.0), (0.0, 1.0), long, vec(0.050, 0.030, 0.045), np.random.default_rng(3))
    for row in range(int(long / 0.13)):
        for i in range(7):
            x, y = -0.45 + 0.15 * i + 0.075 * (row % 2) * (i < 6), -0.09 - 0.13 * row
            wide = r.uniform(0.028, 0.042)
            k.dark.brush = dull(vec(0.36, 0.355, 0.34) * r.uniform(0.6, 1.0) if r.random() < 0.75 else (0.34, 0.24, 0.09))
            for side in (-1, 1):
                k.dark.face([f.at(x + a, y + b, side * 0.045) for a, b in ((wide, 0), (0, wide), (-wide, 0), (0, -wide))], f.z * side, [(0, 0)] * 4)


def candles(k, f, room, r):
    """Candles for the church, dipped and hung up in pairs by their wicks."""
    for i in range(7):
        for way in (-1, 1):
            long = min(room - 0.05, 0.34) * r.uniform(0.92, 1.0)
            at = f.on(-0.42 + 0.14 * i, 0, way * 0.042)
            k.pole(at.at(0, 0.0, 0), at.at(0, -0.055, 0), 0.004, HEMP, k.sack, 3, 1.0, ends=False)
            k.pole(at.at(0, -long, 0), at.at(0, -0.05, 0), 0.019, dull(vec(0.420, 0.345, 0.205) * r.uniform(0.9, 1.05)), k.dark, 5, 0.6)


def shoe(k, g, leg, tone):
    """A shoe with a round toe, its heel at the back, and a leg over it that is open at the top."""
    # From the heel to the toe: how far along, half as broad, and how high.
    last = [(-0.098, 0.020, 0.052), (-0.070, 0.036, 0.078), (0.000, 0.034, 0.074), (0.060, 0.041, 0.050), (0.112, 0.035, 0.036), (0.142, 0.014, 0.022)]
    rings = [[(-h, 0.0), (-h * 0.86, t * 0.72), (0.0, t), (h * 0.86, t * 0.72), (h, 0.0)] for _, h, t in last]
    k.dark.brush, k.dark.shift = dull(tone), np.zeros(2)
    for (z0, *_), (z1, *_), a, b in zip(last, last[1:], rings, rings[1:]):
        for j in range(4):
            q = [g.at(*a[j], z0), g.at(*a[j + 1], z0), g.at(*b[j + 1], z1), g.at(*b[j], z1)]
            look = np.cross(q[2] - q[0], q[3] - q[1])
            k.dark.face(q, look * np.sign(look @ (sum(q) / 4 - g.at(0, 0.01, (z0 + z1) / 2))) / np.linalg.norm(look), [(0, 0)] * 4)
    for ring_, z, way in ((rings[0], last[0][0], -1), (rings[-1], last[-1][0], 1)):
        k.dark.face([g.at(*q, z) for q in ring_], g.way(0, 0, way), [(0, 0)] * 5)
    # The sole, which one sees from below, and the thread round it.
    k.dark.brush = dull(tone * 0.55)
    k.dark.face([g.at(-h, 0.0, z) for z, h, _ in last] + [g.at(h, 0.0, z) for z, h, _ in last[::-1]], -g.y, [(0, 0)] * 12)
    k.dark.brush = dull(tone * 0.92)
    high = 0.075 + leg
    at = lambda e, y, t: g.at(e * 0.92 * sin(t), y, -0.045 + e * cos(t))
    turn = np.linspace(0, 2 * pi, 8)
    for a, b in zip(turn, turn[1:]):
        look = g.way(sin((a + b) / 2), 0, cos((a + b) / 2))
        k.dark.face([at(0.037, 0.03, a), at(0.037, 0.03, b), at(0.046, high, b), at(0.046, high, a)], look, [(0, 0)] * 4)
    # What is within it is dark, and its edge is turned over and lighter.
    k.dark.brush = dull(tone * 0.12)
    k.dark.face([at(0.044, high - 0.006, t) for t in turn[:-1]], g.y, [(0, 0)] * 7)
    k.dark.brush = dull(tone * 1.5)
    for a, b in zip(turn, turn[1:]):
        look = g.way(sin((a + b) / 2), 0.15, cos((a + b) / 2))
        k.dark.face([at(0.049, high - 0.022, a), at(0.049, high - 0.022, b), at(0.049, high + 0.004, b), at(0.049, high + 0.004, a)], look, [(0, 0)] * 4)


def shoes(k, f, room, r):
    """Shoes and boots in pairs, by their laces."""
    for i, (x, leg, tone) in enumerate(((-0.42, 0.20, (0.105, 0.052, 0.026)), (-0.14, 0.07, (0.060, 0.036, 0.024)), (0.14, 0.24, (0.070, 0.036, 0.022)), (0.42, 0.07, (0.125, 0.070, 0.034)))):
        # Low enough to be seen before the wall, and not among the joists.
        drop = max(0.06, room - leg - 0.10 - 0.06 * (i % 2))
        # They hang with their sides to the street, so that one sees what they are.
        pair = f.on(x, -drop - leg - 0.07, 0, turn=(52 if i % 2 else -48) + r.uniform(-8, 8))
        for way in (-1, 1):
            g = pair.on(way * 0.050, 0.012 * way, 0.02 * way, turn=r.uniform(-7, 7), pitch=r.uniform(8, 20))
            shoe(k, g, leg, np.array(tone) * r.uniform(0.92, 1.08))
            k.pole(g.at(0, 0.075 + leg, -0.045), f.at(x, 0, 0), 0.005, HEMP * 0.6, k.sack, 3, 1.0, ends=False)


def pots(k, f, room, r):
    """Jugs from the potter's kiln, by their handles."""
    red, buff, green = vec(0.155, 0.070, 0.042), vec(0.230, 0.170, 0.105), vec(0.062, 0.070, 0.042)
    for x, tone, size in ((-0.52, red, 1.0), (-0.18, green, 0.86), (0.17, buff, 1.05), (0.52, red * 0.8, 0.9)):
        size = size * min(1.0, (room - 0.14) / 0.34)
        g = f.on(x, -0.13 - 0.29 * size, 0, turn=r.uniform(-40, 40), roll=r.uniform(8, 16))
        k.dark.brush = dull(tone * r.uniform(0.9, 1.1))
        rings = [(0.0, 0.0), (0.065, 0.0), (0.108, 0.10), (0.092, 0.18), (0.047, 0.235), (0.060, 0.29), (0.044, 0.28)]
        k.lathe(k.dark, g, [(a * size, y * size) for a, y in rings], n=8)
        grip = [(0.050, 0.265), (0.125, 0.235), (0.098, 0.140)]
        for a, b in zip(grip, grip[1:]):
            k.pole(g.at(a[0] * size, a[1] * size, 0), g.at(b[0] * size, b[1] * size, 0), 0.011, dull(tone), k.dark, 4, 1.0, ends=False)
        k.pole(g.at(0.118 * size, 0.240 * size, 0), f.at(x + 0.03, 0, 0), 0.007, HEMP * 0.7, k.sack, 4, 1.0, ends=False)


def spices(k, f, room, r):
    """Small bags of spice, a string of peppers and one of garlic."""
    for x, tone in ((-0.46, (0.300, 0.150, 0.030)), (-0.24, (0.290, 0.250, 0.175)), (0.16, (0.150, 0.066, 0.030)), (0.40, (0.290, 0.250, 0.175))):
        long = min(room, 0.44) * r.uniform(0.78, 1.0)
        g = f.on(x, -long, 0, turn=r.uniform(0, 90))
        k.dark.brush = dull(vec(*tone) * r.uniform(0.9, 1.1))
        k.lathe(k.dark, g, [(0.0, 0.0), (0.068, 0.022), (0.080, 0.085), (0.024, 0.175), (0.046, 0.215)], n=6)
        k.pole(g.at(0, 0.175, 0), g.at(0, long, 0), 0.006, HEMP * 0.7, k.sack, 3, 1.0, ends=False)
    for x, tone, size in ((-0.04, vec(0.240, 0.030, 0.018), 0.028), (0.57, vec(0.330, 0.290, 0.225), 0.036)):
        beads(k, f.on(x, 0, 0), min(room, 0.46), tone, size, r)


def salt(k, f, room, r):
    """Bags of fine salt, as white as linen gets, tied at the neck."""
    for x, size in ((-0.21, 1.0), (0.23, 0.88)):
        size = size * min(1.0, (room - 0.03) / 0.42)
        long = min(room, 0.44 * size + 0.10)
        g = f.on(x, -long, 0, turn=r.uniform(0, 90))
        k.tint(k.sack, vec(0.92, 0.90, 0.84), 0.04)
        rings = [(0.0, 0.0), (0.105, 0.02), (0.145, 0.10), (0.125, 0.22), (0.040, 0.32), (0.034, 0.34), (0.066, 0.41)]
        k.lathe(k.sack, g, [(a * size, y * size) for a, y in rings], n=8)
        k.pole(g.at(0, 0.32 * size, 0), g.at(0, long, 0), 0.010, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def beads(k, f, long, tone, size, r, apart=1.9, round=False):
    """What is threaded on a string and hangs close, one thing over the other."""
    shape = [(0.0, -1.0), (0.80, -0.62), (0.98, 0.18), (0.45, 0.86), (0.0, 0.80)] if round else [(0.0, -1.0), (1.0, -0.1), (0.0, 1.0)]
    for i in range(int(long / (size * apart))):
        a = 2.4 * i
        k.dark.brush = dull(tone * r.uniform(0.7, 1.15))
        k.lathe(k.dark, f.on(size * 0.55 * cos(a), -size * (1 + apart * i), size * 0.55 * sin(a)), [(x * size, y * size) for x, y in shape], n=7 if round else 5)


def wheel(k, f, room, r):
    """A wheel that waits for its cart. It lies in two loops, so one sees all of it from below."""
    import glaziers

    loops(k, f, (-0.21, 0.21), -0.22, 0.33)
    glaziers.wheel(k, f.on(0, -0.165, 0, pitch=90), 0.36, OLD * 0.95, n=12, spokes=8)


def keys(k, f, room, r):
    """The great key of a locksmith, and three locks."""
    brass, iron = dull((0.148, 0.103, 0.046)), dull((0.050, 0.049, 0.047))
    long = min(room, 0.62)
    g = f.on(-0.26, -0.02, 0, turn=18)
    ring(k, g, 0.075, 0.016, brass, k.dark, 8)
    k.pole(g.at(0, -0.15, 0), g.at(0, -long + 0.02, 0), 0.017, brass, k.dark, 5, 1.0)
    for y, wide in ((-long + 0.045, 0.105), (-long + 0.115, 0.080)):
        k.plain(k.dark, g, (0.01, wide), (y - 0.022, y + 0.022), (-0.010, 0.010), brass, skip="l")
    for x, size in ((0.06, 1.0), (0.25, 0.8), (0.42, 0.9)):
        g = f.on(x, -0.06 * size, 0, turn=r.uniform(-30, 30))
        k.pole(f.at(x, 0, 0), g.at(0, 0, 0), 0.005, iron, k.dark, 3, 1.0, ends=False)
        ring(k, g, 0.040 * size, 0.009, iron, k.dark, 6)
        k.plain(k.dark, g, (-0.058 * size, 0.058 * size), (-0.175 * size, -0.060 * size), (-0.022, 0.022), iron, skip="")


def knives(k, f, room, r):
    """Blades of every length, with their points down, and a pair of shears."""
    steel = vec(0.270, 0.275, 0.280)
    for i, long in enumerate((0.26, 0.36, 0.31, 0.22, 0.38, 0.28)):
        long = long * min(1.0, room / 0.40)
        g = f.on(-0.52 + 0.145 * i, -0.02, 0, turn=r.uniform(-12, 12))
        k.pole(g.at(0, 0.0, 0), g.at(0, -0.10, 0), 0.014, dull((0.070, 0.038, 0.022)), k.dark, 4, 1.0)
        wide = 0.024 + 0.008 * (i % 3)
        k.dark.brush = dull(steel * r.uniform(0.8, 1.1))
        for out in (-1, 1):
            q = [(-wide, -0.10), (wide, -0.10), (wide, -long * 0.72), (-wide, -long)]
            k.dark.face([g.at(x, y, 0.003 * out) for x, y in q], g.z * out, q)
    g, long = f.on(0.45, 0, 0, turn=8), min(room, 0.40)
    ring(k, g.on(0, -0.01, 0), 0.050, 0.010, dull((0.050, 0.049, 0.047)), k.dark, 7)
    for way in (-1, 1):
        k.pole(g.at(way * 0.045, -0.07, 0), g.at(way * 0.030, -long * 0.45, 0), 0.010, dull((0.050, 0.049, 0.047)), k.dark, 4, 1.0, ends=False)
        k.pole(g.at(way * 0.030, -long * 0.45, 0), g.at(-way * 0.012, -long, 0), 0.020, dull(steel), k.dark, 4, 0.3)


def eggs(k, f, room, r):
    """Eggs that are blown and threaded, for all to see what is sold here, and a basket."""
    for x in (-0.42, -0.20, 0.44):
        long = min(room, 0.52)
        k.pole(f.at(x, 0, 0), f.at(x, -long, 0), 0.005, HEMP * 0.8, k.sack, 3, 1.0, ends=False)
        for i in range(int((long - 0.02) / 0.105)):
            k.dark.brush = dull(vec(0.420, 0.335, 0.235) * r.uniform(0.72, 1.1))
            k.lathe(k.dark, f.on(x, -0.075 - 0.105 * i, 0), [(0.0, -0.052), (0.034, -0.026), (0.030, 0.018), (0.0, 0.046)], n=6)
    high = min(0.13, room * 0.35)
    g = f.on(0.12, -min(room, 0.42), 0)
    k.tint(k.oak, OLD * vec(1.1, 0.9, 0.62), 0.05)
    k.lathe(k.oak, g, [(0.0, 0.0), (0.105, 0.0), (0.155, high), (0.135, high)], n=9)
    for i in range(3):
        a = 2 * pi * i / 3 + 0.5
        k.pole(g.at(0.145 * cos(a), high, 0.145 * sin(a)), f.at(0.12, 0, 0), 0.006, HEMP * 0.7, k.sack, 3, 1.0, ends=False)


def pails(k, f, room, r):
    """The yoke that a seller of milk has over the shoulders, with a scrubbed pail at each end."""
    for way in (-1, 1):
        k.beam(f.at(0, -0.035, 0), f.at(way * 0.52, -0.075, 0), 0.075, 0.045, OLD * 1.1, chip=0, spread=0.05)
        high = min(0.24, room - 0.17)
        g = f.on(way * 0.48, -min(room, 0.56), 0, turn=r.uniform(0, 90))
        pail(k, g, 0.125, high, OLD * vec(1.75, 1.7, 1.6), r)
        for side in (-1, 1):
            k.pole(g.at(side * 0.12, high - 0.01, 0), f.at(way * 0.48, -0.08, 0), 0.007, HEMP * 0.7, k.sack, 4, 1.0, ends=False)
    for x in (-0.12, 0.12):
        k.pole(f.at(x, 0.03, 0), f.at(x, -0.05, 0), 0.012, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def fruit(k, f, room, r):
    """Strings of apples and of pears that dry, red and yellow."""
    apple, pear = vec(0.170, 0.050, 0.030), vec(0.200, 0.145, 0.055)
    for x, tone in ((-0.46, apple), (-0.23, pear), (0.0, apple * 0.85), (0.23, apple), (0.46, pear)):
        beads(k, f.on(x, 0, 0), min(room, 0.50) * r.uniform(0.86, 1.0), tone, 0.046, r, 1.75, round=True)


def lenses(k, f, room, r):
    """Round glasses in rings of brass, from a burning glass down to those for the eyes, two and two."""
    brass, glass = dull((0.170, 0.110, 0.034)), dull((0.085, 0.118, 0.124))
    for x, wide in ((-0.58, 0.125), (-0.22, 0.100), (0.10, 0.135), (0.42, 0.062), (0.56, 0.062)):
        wide = min(wide, (room - 0.06) / 2)
        g = f.on(x, -0.05 - wide, 0, turn=r.uniform(-32, 32))
        ring(k, g.on(0, wide, 0), wide, 0.014, brass, k.dark, 12)
        k.dark.brush = glass
        for way in (1, -1):
            k.dark.face([g.at(wide * cos(t), wide * sin(t), 0.002 * way) for t in np.linspace(0, 2 * pi, 13)[:-1]], g.z * way, [(0, 0)] * 12, tones=[1.0 + 0.75 * max(0.0, cos(t - 2.2)) for t in np.linspace(0, 2 * pi, 13)[:-1]])
        k.pole(g.at(0, wide + 0.05, 0), g.at(0, wide, 0), 0.006, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def packs(k, f, room, r):
    """The frames that porters carry on their backs, with their straps, and a coil of rope."""
    long = min(room - 0.04, 0.74)
    for x, turn in ((-0.50, 14), (0.10, -10)):
        g = f.on(x, -0.02, 0, turn=turn)
        for way in (-1, 1):
            k.pole(g.at(way * 0.17, 0, 0), g.at(way * 0.21, -long, 0), 0.020, OLD * 0.72, n=5)
            k.pole(g.at(way * 0.21, -long, 0), g.at(way * 0.20, -long + 0.02, 0.24), 0.018, OLD * 0.72, n=5)
        for v in (0.12, 0.42, 0.72):
            k.pole(g.at(-0.19, -long * v, 0), g.at(0.19, -long * v, 0), 0.014, OLD * 0.62, n=4, ends=False)
        k.dark.brush = dull((0.060, 0.036, 0.022))
        for way in (-1, 1):
            k.dark.quad(g.at(way * 0.10 - 0.025, -0.06, -0.03), g.at(way * 0.10 + 0.025, -0.06, -0.03), g.at(way * 0.13 + 0.025, -long * 0.9, -0.09), g.at(way * 0.13 - 0.025, -long * 0.9, -0.09), normal=-g.z)
    g = f.on(0.62, -0.02, 0, turn=24)
    wide = min(0.21, room / 2 - 0.06)
    for shrink, side in ((0.0, 0.0), (0.040, 0.03)):
        ring(k, g.on(0, -shrink, side), wide - shrink, 0.026, HEMP * r.uniform(0.7, 0.9), k.sack, 10)


def baskets(k, f, room, r):
    """What one who has run errands all her life still has by the door."""
    wicker = OLD * vec(0.52, 0.42, 0.29)
    for x, wide, deep in ((-0.50, 0.20, 0.24), (-0.02, 0.16, 0.20), (0.44, 0.19, 0.16)):
        deep = min(deep, room - 0.13)
        g = f.on(x, -0.12 - deep, 0, turn=r.uniform(-30, 30), roll=r.uniform(-6, 6))
        k.tint(k.oak, wicker * r.uniform(0.8, 1.1), 0.05)
        k.lathe(k.oak, g, [(0.0, 0.0), (wide * 0.74, 0.004), (wide, deep), (wide * 0.90, deep), (wide * 0.70, 0.06)], n=9)
        for a, b in zip(np.linspace(0, pi, 6), np.linspace(0, pi, 6)[1:]):
            k.pole(g.at(wide * 0.95 * cos(a), deep + 0.12 * sin(a), 0), g.at(wide * 0.95 * cos(b), deep + 0.12 * sin(b), 0), 0.011, wicker, n=4, ends=False)


def banner(k, h, r, half=0.40, long=1.72, clear=0.0):
    """The long cloth of an office, down the front from the sill of the highest storey. That of a
    bencher is smaller."""
    p = max(h.parts, key=lambda p: p.wide)
    storey = max(p.outs)
    y, d = p.feet[storey] + 0.30, p.outs[storey] + 0.16
    middle = next((u for u in sorted(np.linspace(p.a + 0.7, p.b - 0.7, 60), key=lambda u: abs(u - p.mid)) if all(abs(u - v) > w / 2 + 0.52 or f > y + 0.05 for v, f, w, *_ in h.panes) and all(abs(u - v) > 0.55 for _, v, *_ in h.hooks) and all(abs(u - v) > 0.55 for v, *_ in h.long) and h.free((u - half, u + half), (clear, y))), None)
    if middle is None:
        return False
    s, long = h.side, min(long, y - clear - 0.05)
    k.pole(s.at(middle - half - 0.10, y, d), s.at(middle + half + 0.10, y, d), 0.026, OLD * 0.6, n=5)
    for way in (-1, 1):
        k.pole(s.at(middle + way * (half + 0.05), y, d - 0.20), s.at(middle + way * (half + 0.05), y, d), 0.018, OLD * 0.5, n=4, ends=False)
    line = lambda a, b: lambda t: s.at(middle + a + (b - a) * t, y - 0.01, d + 0.02)
    for a, b, deep, dye in ((-half, -half + 0.13, long - 0.17, vec(0.26, 0.20, 0.09)), (-half + 0.13, half - 0.13, long, vec(0.165, 0.040, 0.034)), (half - 0.13, half, long - 0.17, vec(0.26, 0.20, 0.09))):
        yard.piece(k, line(a, b), (0.0, 1.0), deep, dye, np.random.default_rng(5))
    return True


def kindling(k, f, room, r):
    """Sticks for the morning's fires in bundles, each tied with a cord that somebody has dyed blue. They hang out of the
    rain."""
    blue = vec(0.062, 0.095, 0.160)
    for x in (-0.62, -0.21, 0.21, 0.62):
        long, wide = min(room - 0.10, r.uniform(0.50, 0.60)), r.uniform(0.115, 0.135)
        g = f.on(x + r.uniform(-0.03, 0.03), -0.10, r.uniform(-0.05, 0.05), turn=r.uniform(0, 90))
        for i in range(11):
            a, d = 2 * pi * i / 8 + 0.3, wide if i < 8 else wide * 0.45
            top, low = (g.at(cos(a) * d * e, y + r.uniform(-0.03, 0.03), sin(a) * d * e) for e, y in ((1.05, 0.0), (0.95, -long)))
            k.pole(top, low, r.uniform(0.017, 0.026), OLD * vec(0.95, 0.80, 0.62) * r.uniform(0.6, 1.15), n=4, thin=0.8)
        for y in (-long * 0.25, -long * 0.72):
            k.dark.brush, k.dark.shift = dull(blue), np.zeros(2)
            k.lathe(k.dark, g.on(0, y, 0), [(wide * 1.22, -0.022), (wide * 1.24, 0.022)], 8)
        k.dark.brush = dull(blue)
        k.pole(g.at(0, -long * 0.2, 0), f.at(x, 0.0, 0), 0.010, dull(blue), k.dark, 3, 1.0, ends=False)


def cloaks(k, f, room, r):
    """The cloaks of those who have walked here to see the light, from the longest to the least. The last belongs to
    somebody of two years, and it has lost a button."""
    x = -1.36
    for wide, deep, dye in ((0.58, 1.0, vec(0.105, 0.080, 0.055)), (0.54, 0.96, vec(0.150, 0.140, 0.120)), (0.52, 0.90, vec(0.062, 0.078, 0.098)), (0.44, 0.80, vec(0.125, 0.098, 0.060)), (0.27, 0.48, vec(0.210, 0.046, 0.036))):
        line = lambda t, x=x, wide=wide: f.at(x + wide * t, -0.02, 0.0)
        yard.piece(k, line, (0.0, 1.0), min(room, 0.85) * deep, dye * 1.35, r)
        x += wide + 0.09
    # Three buttons of wood, and nothing where the fourth was.
    for i in range(4):
        at = f.at(x - 0.09 - 0.135, -0.10 - 0.075 * i, 0.045)
        if i != 2:
            k.pole(at, at + f.z * 0.014, 0.017, OLD * 1.6, n=6, thin=1.0)


MADE = {made.__name__: made for made in (
    hoops, tools, ropes, brooms, lamps, planks, shield, food,
    moulds, chisels, plumbs, cakes, irons, hides, herbs, simples, reeds, badges, skeins, oars, fish, tubs, kegs, pans, candles, shoes, pots, spices, wheel, keys, knives, eggs, pails, fruit, salt,
    lenses, packs, baskets, bellside.fowl, kindling, cloaks, westway.pawned,
)}
