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
        middle = (a + b) / 2
        nudge = peak - middle
        nudge[1] = 0.0
        nudge = -nudge / np.linalg.norm(nudge) * 0.02
        wood.slope(a, b, peak + nudge, peak, sag=0.0, step=2.0, rolls=9.0, base=tiles, seed=31)
    for p in corner[1:3]:
        k.pole(p + UP * 0.02, peak + UP * 0.02, 0.05, tiles * 0.9, k.tile, 5, 0.8, ends=False)
    k.r = keep
    knob(k, peak, tone, 0.42, 0.10)


def flag(k, h, where, dye, r, clear, feast=False, deep=2.05, long=0.98):
    """The banner of a procession, on a pole that comes out of the wall over the heads of the people. A sun is
    sewn on it. For a `feast` only the pole is there on other days: the game hides the cloth
    (`src/city/fronts.rs`). Gives whether there was room."""
    s, u = h.side, where * h.wide
    p = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    y = max(p.feet[min(p.feet)] + 2.35, h.under["cloth"] + clear + deep + 0.1, h.under["street"] + h.street.load + deep + 0.1)
    if y > h.eave - 0.35:
        return False
    d = p.outs[max(n for n in p.feet if p.feet[n] < y - 0.4)]
    tip = d + long + 0.32
    k.pole(s.at(u, y - 0.05, d - 0.1), s.at(u, y + 0.10, tip), 0.028, OLD * 0.55, n=5)
    line = lambda t: s.at(u, y - 0.02 + 0.13 * t, d + 0.24 + long * t)
    colour, cloth = DYES[dye], k.feast if feast else k.cloth
    edge = GOLD if dye != "gold" else DYES["red"]
    for a, b, tone, drop in ((0.0, 0.12, edge, deep - 0.12), (0.12, 0.88, colour, deep), (0.88, 1.0, edge, deep - 0.12)):
        yard.piece(k, lambda t, a=a, b=b: line(a + (b - a) * t), (0.0, 1.0), drop, tone, np.random.default_rng(7), cloth=cloth)
    # Eight rays.
    c = line(0.5) - UP * deep * 0.42
    for way in (-1, 1):
        cloth.brush, cloth.shift = (edge if dye != "gold" else colour * 0.3) / yard.CANVAS, np.zeros(2)
        for i in range(8):
            t = i * pi / 4
            ray, across = s.out * cos(t) + UP * sin(t), -s.out * sin(t) + UP * cos(t)
            reach = 0.36 if i % 2 == 0 else 0.23
            corners = [c + s.along * way * 0.035 + v for v in (across * 0.06, ray * reach, -across * 0.06)]
            cloth.face(corners, s.along * way, [(0, 0), (0.1, 0.1), (0, 0.1)])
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
