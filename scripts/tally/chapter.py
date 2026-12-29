"""What makes the houses by the cathedral finer than those of the other streets.

The old picture of the Gradine has them in dark oak: knobs on the gables, windows with pointed heads, rows of
small arches carved under them, a bay with a spire of its own, and the banners of the processions.
`streets.py` says which street has `carved` houses, and where the spires, the banners and the slate are.
"""
from math import cos, pi, sin

import numpy as np

import glaziers
import yard
from kit import UP, Frame, vec
from square import OLD

# The banners: madder, woad, weld and bleached linen, and the gold of their sun.
DYES = dict(red=vec(0.150, 0.036, 0.030), blue=vec(0.032, 0.044, 0.092), gold=vec(0.270, 0.175, 0.055), white=vec(0.340, 0.320, 0.280))
GOLD = vec(0.330, 0.220, 0.070)
# What the picture of the oak gives back of the light, on average.
OAK_PICTURE = vec(0.098, 0.070, 0.048)
# How high a knob is over the point of its gable, and a spire over the eaves of its bay.
KNOB, SPIRE = 0.52, 1.75


def knob(k, at, tone, high=KNOB, down=0.22):
    """A post that is turned to a knob and a point."""
    f = Frame()
    f.o = np.asarray(at, float)
    k.tint(k.oak, tone, 0.06)
    k.lathe(k.oak, f, [(0.055, -down), (0.055, high * 0.16), (0.098, high * 0.27), (0.045, high * 0.42), (0.062, high * 0.58), (0.0, high)], n=6)


def head(k, s, c, f, w, h, tone):
    """The upper corners of a window, cut so that it ends in a point."""
    a, m = w / 2, k.oak
    rise = min(w * 0.72, h * 0.45)
    # Either side is an arc whose middle is on the line that it springs from.
    far = (rise * rise - a * a) / (2 * a)
    turn = np.linspace(0, np.arctan2(rise, far), 4)
    k.tint(m, tone * 0.9, 0.05)
    for way in (-1, 1):
        arc = [((far + a) * cos(t) - far, f + h - rise + (far + a) * sin(t)) for t in turn]
        corner = (a, f + h)
        for p, q in zip(arc, arc[1:]):
            ring = [(c + way * u, y) for u, y in (corner, p, q)]
            m.face([s.at(u, y, 0.012) for u, y in ring], s.out, [(u, -y) for u, y in ring])


def arcade(k, s, u, y, tone):
    """A board with a row of small blind arches, along the foot of a storey."""
    high = y[1] - y[0]
    k.plain(k.oak, s.frame(0, 0, 0), u, y, (0.02, 0.115), tone, skip="b", spread=0.05)
    # They throw no shadow, so they need not be in the shadow map.
    m = k.dark
    n = max(1, round((u[1] - u[0]) / 0.33))
    wide = (u[1] - u[0]) / n
    m.brush, m.shift = glaziers.colour(tone * OAK_PICTURE * 0.24), np.zeros(2)
    a, foot, spring, top = wide * 0.33, y[0] + high * 0.16, y[0] + high * 0.55, y[1] - high * 0.12
    for i in range(n):
        c = u[0] + wide * (i + 0.5)
        ring = [(c - a, foot), (c + a, foot), (c + a, spring), (c, top), (c - a, spring)]
        m.face([s.at(*p, 0.118) for p in ring], s.out, [(p[0], -p[1]) for p in ring])


def spire(k, wood, face, c, half, deep, foot, high, tiles, tone, rolls):
    """The roof of a bay that climbs to a point before the gable."""
    e, out = half + 0.16, deep + 0.22
    corner = [face.at(c - e, foot, -0.05), face.at(c - e, foot, out), face.at(c + e, foot, out), face.at(c + e, foot, -0.05)]
    peak = face.at(c, foot + high, deep * 0.42)
    keep, k.r = k.r, np.random.default_rng(31)
    for a, b in zip(corner, corner[1:]):
        # At the point it is a hair wide, the same way as below, or its last faces would be turned.
        nudge = (b - a) / np.linalg.norm(b - a) * 0.01
        wood.slope(a, b, peak + nudge, peak - nudge, sag=0.0, step=2.0, rolls=9.0, base=tiles, seed=31)
    for p in corner[1:3]:
        k.pole(p + UP * 0.02, peak + UP * 0.02, 0.05, tiles * 0.9, k.tile, 5, 0.8, ends=False)
    k.r = keep
    knob(k, peak, tone, 0.42, 0.10)


def flag(k, h, where, dye, r, clear, deep=2.05, long=0.98):
    """The banner of a procession, on a pole that comes out of the wall over the heads of the people. A sun is
    sewn on it. Gives whether there was room."""
    s, u = h.side, where * h.wide
    p = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    y = max(p.feet[min(p.feet)] + 2.35, h.under["cloth"] + clear + deep + 0.1, h.under["street"] + h.street.load + deep + 0.1)
    if y > h.eave - 0.35:
        return False
    d = p.outs[max(n for n in p.feet if p.feet[n] < y - 0.4)]
    tip = d + long + 0.32
    k.pole(s.at(u, y - 0.05, d - 0.1), s.at(u, y + 0.10, tip), 0.028, OLD * 0.55, n=5)
    line = lambda t: s.at(u, y - 0.02 + 0.13 * t, d + 0.24 + long * t)
    colour = DYES[dye]
    edge = GOLD if dye != "gold" else DYES["red"]
    for a, b, tone, drop in ((0.0, 0.12, edge, deep - 0.12), (0.12, 0.88, colour, deep), (0.88, 1.0, edge, deep - 0.12)):
        yard.piece(k, lambda t, a=a, b=b: line(a + (b - a) * t), (0.0, 1.0), drop, tone, np.random.default_rng(7))
    # Eight rays.
    c = line(0.5) - UP * deep * 0.42
    for way in (-1, 1):
        k.cloth.brush, k.cloth.shift = (edge if dye != "gold" else colour * 0.3) / yard.CANVAS, np.zeros(2)
        for i in range(8):
            t = i * pi / 4
            ray, across = s.out * cos(t) + UP * sin(t), -s.out * sin(t) + UP * cos(t)
            reach = 0.36 if i % 2 == 0 else 0.23
            corners = [c + s.along * way * 0.035 + v for v in (across * 0.06, ray * reach, -across * 0.06)]
            k.cloth.face(corners, s.along * way, [(0, 0), (0.1, 0.1), (0, 0.1)])
    return True


def slate(k, h, u):
    """The prices of the beds, chalked on a slate by the door."""
    s = h.side
    f = s.frame(u, 1.22, 0)
    k.plain(k.oak, f, (-0.30, 0.30), (0, 0.78), (0.0, 0.05), OLD * 0.55, skip="b")
    k.dark.brush = glaziers.colour((0.024, 0.026, 0.028))
    k.dark.face([f.at(x, y, 0.053) for x, y in ((-0.25, 0.05), (0.25, 0.05), (0.25, 0.73), (-0.25, 0.73))], s.out, [(0, 0)] * 4)
    r = np.random.default_rng(11)
    for i in range(6):
        y = 0.64 - 0.105 * i
        x = -0.20
        while x < 0.18:
            long = r.uniform(0.04, 0.13)
            k.dark.brush = glaziers.colour(vec(0.42, 0.41, 0.38) * r.uniform(0.6, 1.0))
            k.dark.face([f.at(*p, 0.056) for p in ((x, y), (min(x + long, 0.21), y + 0.004), (min(x + long, 0.21), y + 0.022), (x, y + 0.018))], s.out, [(0, 0)] * 4)
            x += long + 0.035


def lengths(k, h, u, r, clear):
    """New cloth of a weaver, in long lengths from a beam under the gable down over the front, to hang out its
    folds. Gives whether there was room."""
    s, p = h.side, next((p for p in h.parts if p.a <= u * h.wide <= p.b), h.parts[0])
    c, half, out = u * h.wide, 1.55, p.top + 0.42
    high, low = h.eave - 0.02, max(h.under["cloth"], h.street.bank) + clear + 0.35
    if high - low < 2.2:
        return False
    tone = p.oak * 0.95
    k.beam(s.at(c - half - 0.25, high, out), s.at(c + half + 0.25, high, out), 0.13, 0.13, tone, chip=0.02)
    for way in (-1, 1):
        k.beam(s.at(c + way * half, high + 0.02, p.top - 0.15), s.at(c + way * half, high + 0.02, out + 0.10), 0.12, 0.14, tone, chip=0.01)
        k.beam(s.at(c + way * half, high - 0.52, p.top - 0.02), s.at(c + way * half, high - 0.04, out - 0.04), 0.09, 0.09, tone * 0.9, chip=0, ends=False)
    for a, wide, share, dye in ((-1.45, 0.92, 1.0, (0.330, 0.290, 0.215)), (-0.42, 0.86, 0.86, (0.165, 0.110, 0.070)), (0.55, 0.90, 0.95, (0.200, 0.190, 0.165))):
        # Over an awning it ends on that.
        under = [top + 0.12 for u, half, top, *_ in h.sails if u - half - 0.1 < c + a + wide and c + a < u + half + 0.1]
        yard.piece(k, lambda t, a=a, wide=wide: s.at(c + a + wide * t, high - 0.07, out), (0.0, 1.0), min((high - low) * share, high - 0.07 - max([low, *under])), np.array(dye), r)
    return True


SHIRT, RUSSET, GREY, BROWN = (0.330, 0.300, 0.235), (0.200, 0.105, 0.070), (0.120, 0.118, 0.112), (0.130, 0.090, 0.060)
# What hangs on the pole: from and to along it, how far it comes down, its colour, and whether it is a shirt.
AIRED = dict(
    # What a seamstress has sewn, and one shirt so small that it is for somebody not yet born.
    shirts=((0.0, 0.30, 0.86, SHIRT, True), (0.40, 0.68, 0.80, RUSSET, True), (0.82, 0.92, 0.27, SHIRT, True)),
    # A blanket with two stripes, that has to be dry before the curfew.
    blanket=tuple((a, b, 1.20, dye, False) for a, b, dye in ((0.05, 0.24, (0.190, 0.165, 0.125)), (0.24, 0.31, RUSSET), (0.31, 0.63, (0.190, 0.165, 0.125)), (0.63, 0.70, RUSSET), (0.70, 0.89, (0.190, 0.165, 0.125)))),
    # Hose in pairs, by their waists.
    hose=tuple((a + leg, a + leg + 0.08, deep, dye, False) for a, deep, dye in ((0.02, 0.98, GREY), (0.36, 0.92, BROWN), (0.70, 0.84, GREY)) for leg in (0.0, 0.095)),
)


def airing(k, h, where, what, r, clear):
    """A pole out of the first storey with what those who live there have washed or sewn. Gives whether there was
    room."""
    s, u = h.side, where * h.wide
    p = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    first = min(p.feet)
    y, d, long = p.feet[first] + 1.85, p.outs[first], 1.75
    room = y - 0.05 - max(h.under["cloth"], h.street.bank) - clear - 0.06
    if room < 1.2:
        return False
    k.pole(s.at(u, y - 0.05, d - 0.1), s.at(u, y + 0.12, d + long + 0.40), 0.024, OLD * 0.55, n=5)
    line = lambda t: s.at(u, y - 0.03 + 0.12 * t, d + 0.20 + long * t)
    for a, b, deep, dye, shirt in AIRED[what]:
        # The sleeves of a shirt come down under its hem.
        yard.piece(k, lambda t, a=a, b=b: line(a + (b - a) * t), (0.0, 1.0), min(deep, room - (0.32 if shirt else 0.0)), np.array(dye), np.random.default_rng(7), shirt)
    return True


def dried(k, h, r):
    """Great bunches of herbs under the foot of the gable, on the plaster between the windows, where one sees them
    from down the street. Gives how many."""
    import trades

    s, many = h.side, 0
    for p in h.parts:
        y, d = h.eave - 0.34, p.top + 0.24
        panes = sorted((u - w / 2, u + w / 2) for u, foot, w, high, *_ in h.panes if p.a < u < p.b and foot + high > h.eave - 1.6)
        ends = [(p.a + 0.12, p.a + 0.12), *panes, (p.b - 0.12, p.b - 0.12)]
        for (_, a), (b, _) in zip(ends, ends[1:]):
            n = int((b - a - 0.26) / 0.35)
            if n < 1:
                continue
            c, half = (a + b) / 2, 0.175 * n
            k.pole(s.at(c - half - 0.04, y, d), s.at(c + half + 0.04, y, d), 0.026, OLD * 0.5, n=5)
            for i in range(n):
                g = s.frame(c - half + 0.35 * (i + 0.5), y, d).on(turn=r.uniform(0, 60), roll=r.uniform(-3, 3))
                trades.sheaf(k, g, r.uniform(0.95, 1.25), r.uniform(0.165, 0.195), many * 3, r)
                many += 1
    return many
