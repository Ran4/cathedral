"""What shows from the street what the people of a house live by.

It hangs under the first storey that goes out over the wall, between two of its knees, from a pole along the
joists. `streets.py` says who hangs out what. Who lives where is in `assets/world/homes.json`, and their
trades in the sheets under `lore/characters`. Everybody walks under it, so it ends over their heads.
"""
from math import cos, pi, sin

import numpy as np

import yard
from kit import UP, vec
from square import OLD

HEMP, STRAW, BIRCH = vec(0.62, 0.47, 0.30), vec(0.80, 0.62, 0.34), vec(0.34, 0.25, 0.17)
# How much of the wall each of them takes.
WIDE = dict(hoops=1.75, tools=1.5, ropes=1.2, brooms=1.1, lamps=1.3, planks=2.5, shield=1.9, food=1.6, lenses=1.5, packs=1.7, baskets=1.5)
# The least that they need under the joists.
LEAST, SMALL = 0.42, dict(lenses=0.30, baskets=0.30)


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
            clear = min((abs(u - v) - half - wide / 2 for v, half in busy), default=1.0)
            if clear > 0 and h.free((u - wide / 2, u + wide / 2), (2.6, 3.9)) and (best is None or min(clear, 0.3) > best[0] + 0.01):
                best = min(clear, 0.3), p, float(u)
    return best and best[1:]


def hang(k, h, what, clear, r):
    """Hang it out. Gives whether there was room."""
    if what == "banner":
        return banner(k, h, r)
    found = spot(h, WIDE[what])
    if found is None:
        return False
    p, u = found
    if h.levels > 1:
        top, d = p.feet[1] - 0.05, p.outs[1] * 0.55
    else:
        # Under the loft, or under the eaves, where the ends of the rafters come lower.
        top, d = (h.eave - 0.25, p.front * 0.55) if p.front > 0.3 else (h.eave - 0.45, 0.27)
    room = top - clear
    if room < SMALL.get(what, LEAST):
        return False
    wide = WIDE[what]
    if what not in ("planks", "shield"):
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
        for a, b in (((-0.26, 0.05), (-0.26, -0.36)), ((-0.26, -0.36), (0.26, -0.36)), ((0.26, -0.36), (0.26, 0.05))):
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


def lenses(k, f, room, r):
    """Round glasses in rings of brass, from a burning glass down to those for the eyes, two and two."""
    brass, glass = dull((0.170, 0.110, 0.034)), dull((0.150, 0.205, 0.200))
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


def banner(k, h, r):
    """The long cloth of an office, down the front from the sill of the highest storey."""
    p = max(h.parts, key=lambda p: p.wide)
    storey = max(p.outs)
    y, d = p.feet[storey] + 0.30, p.outs[storey] + 0.16
    middle = next((u for u in sorted(np.linspace(p.a + 0.7, p.b - 0.7, 60), key=lambda u: abs(u - p.mid)) if all(abs(u - v) > w / 2 + 0.52 or f > y + 0.05 for v, f, w, *_ in h.panes) and all(abs(u - v) > 0.55 for _, v, *_ in h.hooks) and all(abs(u - v) > 0.55 for v, *_ in h.long)), None)
    if middle is None:
        return False
    s, half = h.side, 0.40
    k.pole(s.at(middle - half - 0.10, y, d), s.at(middle + half + 0.10, y, d), 0.026, OLD * 0.6, n=5)
    for way in (-1, 1):
        k.pole(s.at(middle + way * (half + 0.05), y, d - 0.20), s.at(middle + way * (half + 0.05), y, d), 0.018, OLD * 0.5, n=4, ends=False)
    line = lambda a, b: lambda t: s.at(middle + a + (b - a) * t, y - 0.01, d + 0.02)
    for a, b, deep, dye in ((-half, -half + 0.13, 1.55, vec(0.26, 0.20, 0.09)), (-half + 0.13, half - 0.13, 1.72, vec(0.165, 0.040, 0.034)), (half - 0.13, half, 1.55, vec(0.26, 0.20, 0.09))):
        yard.piece(k, line(a, b), (0.0, 1.0), deep, dye, np.random.default_rng(5))
    return True


MADE = dict(hoops=hoops, tools=tools, ropes=ropes, brooms=brooms, lamps=lamps, planks=planks, shield=shield, food=food, lenses=lenses, packs=packs, baskets=baskets)
