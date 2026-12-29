"""The street behind the workshops of the Stone Gate, where the warden of the masons lives.

Hamel Stott holds that stone doesn't lie, and has a plumb line as long as his house hanging from its ridge. Stone carries
his storeys, and not oak. His daughter Sibbe keeps the tallies of the lime carts, on sticks as tall as a man with notches as
broad as a hand: she says that it is for the carters. And an errand child of nine has drawn with coal on the wall of the house
where it lives, as high as it reaches.
"""
from math import cos, pi, sin

import numpy as np

from frame import OLD
from kit import Arch, unit, vec

PLASTER = vec(0.378, 0.306, 0.182)
STONE = vec(0.62, 0.57, 0.47)
LIME = vec(0.41, 0.395, 0.355)


def plumb(k, h, r):
    """A line from a beam under the ridge down over the whole front, with a bob of stone at its end. It hangs as
    high over the street as a load in a beam."""
    low = h.under["street"] + 3.56
    s, tiles = h.side, k.tile.arrays()["p"]
    u, d = (tiles - s.o) @ s.along, (tiles - s.o) @ s.out
    ridge, reach = float(tiles[np.abs(u) < 0.5, 1].max()), float(d.max())
    y, out = ridge - 0.42, reach + 0.34
    oak = OLD * 0.62
    k.beam(s.at(0, y, reach - 1.1), s.at(0, y, out + 0.14), 0.17, 0.20, oak)
    # A strut from the wall of the gable to the beam.
    k.beam(s.at(0, y - 0.85, reach - 0.62), s.at(0, y - 0.06, out - 0.12), 0.11, 0.12, oak * 0.95)
    top = low + 0.66
    k.rope([s.at(0, y + 0.12, out), s.at(0, top, out)], r=0.024, base=(0.60, 0.48, 0.34), n=5, parts=1)
    k.lathe(k.iron, s.frame(0, top - 0.09, out), [(0.0, 0.0), (0.05, 0.0), (0.05, 0.09), (0.0, 0.10)], n=7)
    k.cut.brush = STONE * 1.15
    k.lathe(k.cut, s.frame(0, low, out), [(0.0, 0.0), (0.04, 0.05), (0.16, 0.24), (0.23, 0.40), (0.215, 0.50), (0.10, 0.57), (0.0, 0.58)], n=12)


def corbels(k, h, foot, out, r, places):
    """Three stones over each other under the joists, each a hand farther out than the one below it."""
    for u in places:
        base = STONE * r.uniform(0.82, 1.02)
        wide = r.uniform(0.30, 0.36)
        for i, part in enumerate((0.86, 0.58, 0.30)):
            top = foot - 0.02 - 0.145 * i
            k.plain(k.cut, h.side.frame(u, 0, 0), (-wide / 2, wide / 2), (top - 0.14, top), (0.0, out * part), base * r.uniform(0.92, 1.06), skip="b")


def doorway(k, mason, h, r):
    """A flat arch of cut stones over the door of the house."""
    mason.ring(h.side, Arch(0.0, 2.74, 0.98, 0.20), (0.0, 0.32), (0.0, 0.10), 9, STONE)


def tallies(k, h, u, city, r):
    """Sticks as tall as a man, side by side on the wall. A notch is a cart of lime, and the fifth goes right across."""
    s, apart, long, wide = h.side, 0.40, 1.95, 0.24
    foot = max(h.foot(e, city) for e in np.linspace(u - 0.9, u + 0.9, 5)) + 0.42
    counts = (10, 10, 10, 6, 0)
    across = apart * (len(counts) - 1) / 2 + 0.22
    for y in (0.24, long - 0.20):
        k.plain(k.oak, s.frame(u, foot + y, 0), (-across, across), (-0.05, 0.05), (0.0, 0.05), OLD * 0.42, skip="b", grain=0)
    for i, count in enumerate(counts):
        x, d = u + apart * (i - (len(counts) - 1) / 2), 0.10
        up, turn = r.uniform(-0.04, 0.04), r.uniform(-0.012, 0.012)
        at = lambda e, y, off=0.0: s.at(x + e + turn * y, foot + up + y, d + off)
        # Fresh hazel: pale, or the notches would not be seen across the street.
        k.oak.brush = tone = vec(1.55, 1.42, 1.16) * r.uniform(0.82, 1.0)
        marks = [(0.0, wide / 2)]
        for n in range(count):
            y = 0.16 + n * 0.165
            marks += [(y, wide / 2), (y + 0.055, wide / 2 - 0.095), (y + 0.11, wide / 2)]
        marks.append((long, wide / 2))
        k.dark.brush = vec(0.10, 0.09, 0.08)
        k.dark.quad(at(-wide / 2, 0, -0.045), at(wide / 2, 0, -0.045), at(wide / 2, long, -0.045), at(-wide / 2, long, -0.045), normal=s.out)
        for (y0, e0), (y1, e1) in zip(marks, marks[1:]):
            k.oak.brush = tone
            k.oak.face([at(-wide / 2, y0), at(e0, y0), at(e1, y1), at(-wide / 2, y1)], s.out, [(0, y0), (wide / 2 + e0, y0), (wide / 2 + e1, y1), (0, y1)])
            k.oak.brush = tone * 0.55
            k.oak.face([at(e0, y0), at(e1, y1), at(e1, y1, -0.045), at(e0, y0, -0.045)], unit(s.along * (y1 - y0) + np.array((0, 1, 0)) * (e0 - e1)), [(0, 0), (0.1, 0), (0.1, 0.05), (0, 0.05)])
        for n in range(4, count, 5):
            y = 0.16 + n * 0.165 + 0.055
            k.dark.quad(at(-wide / 2, y - 0.018, 0.003), at(wide / 2 - 0.08, y - 0.018, 0.003), at(wide / 2 - 0.08, y + 0.018, 0.003), at(-wide / 2, y + 0.018, 0.003), normal=s.out)


def lime(k, h, u, city, r, hatch):
    """A shut hatch that the lime goes in by, and what has run down and blown from it over the wall."""
    s = h.side
    ground = h.foot(u, city)
    sill, high = ground + 1.0, 1.25
    # From one foot of it up over the hatch and down to the other. Below the sill it has run in streaks.
    left = [(-1.38, -0.25), (-1.22, 0.20), (-1.30, 0.42), (-1.02, 0.80), (-1.08, 1.20), (-0.92, 1.70), (-0.95, 2.15), (-0.62, 2.42)]
    ring = [(u + x * r.uniform(0.93, 1.07), ground + y + r.uniform(-0.05, 0.05) * (y > 0)) for x, y in left + [(0.1, 2.52)] + [(-x, y) for x, y in reversed(left)]]
    k.plaster.brush, k.plaster.shift = LIME / PLASTER, r.uniform(0, 1, 2)
    for p, q in zip(ring, ring[1:] + ring[:1]):
        tri = [(u, sill + 0.4), p, q]
        k.plaster.face([s.at(*e, 0.012) for e in tri], s.out, [(e[0], -e[1]) for e in tri], tones=[1.0, 0.72, 0.72], probes=[s.at(*e, 0.2) for e in tri])
    hatch(k, s, u, sill, 1.35, high, r)


def stroke(k, s, points, wide=0.03):
    """A line of coal through these places on the wall."""
    k.dark.brush = vec(0.095, 0.088, 0.080)
    for p, q in zip(points, points[1:]):
        p, q = np.array(p, float), np.array(q, float)
        way = (q - p) / max(1e-6, np.linalg.norm(q - p))
        side = np.array((-way[1], way[0])) * wide / 2
        p, q = p - way * wide * 0.3, q + way * wide * 0.3
        k.dark.face([s.at(*e, 0.012) for e in (p - side, q - side, q + side, p + side)], s.out, [(0, 0)] * 4)


def drawings(k, h, u, r):
    """The crane of Coswald's Yard with the man in its wheel, a horse with its cart, and a key."""
    s, base = h.side, 1.16
    circle = lambda x, y, a, n=11: [(x + a * cos(t), y + a * sin(t)) for t in np.linspace(0, 2 * pi, n + 1)]
    draw = lambda *points: stroke(k, s, [(u + x + r.uniform(-0.008, 0.008), base + y + r.uniform(-0.008, 0.008)) for x, y in points])
    # The crane, its braces and a stone on the rope.
    draw((-0.95, 0.0), (-0.94, 0.62))
    draw((-1.24, 0.55), (-0.62, 0.60))
    draw((-0.94, 0.38), (-1.12, 0.56))
    draw((-0.94, 0.38), (-0.76, 0.58))
    draw((-1.21, 0.55), (-1.20, 0.24))
    draw((-1.27, 0.24), (-1.13, 0.24), (-1.13, 0.12), (-1.27, 0.12), (-1.27, 0.24))
    # The wheel is larger than the crane, and so is the man.
    draw(*circle(-0.36, 0.27, 0.27))
    draw((-0.64, 0.58), (-0.40, 0.53))
    draw((-0.36, 0.05), (-0.36, 0.28))
    draw(*circle(-0.36, 0.34, 0.06, 7))
    draw((-0.46, 0.20), (-0.26, 0.22))
    draw((-0.44, 0.02), (-0.36, 0.11), (-0.27, 0.02))
    # A horse with too many legs, and the cart.
    draw((0.12, 0.22), (0.46, 0.22), (0.56, 0.38), (0.66, 0.34))
    for x in (0.14, 0.22, 0.32, 0.41, 0.46):
        draw((x, 0.21), (x + 0.01, 0.02))
    draw((0.10, 0.22), (0.05, 0.10))
    draw((0.80, 0.14), (1.24, 0.14), (1.28, 0.30))
    draw((0.80, 0.14), (0.77, 0.29))
    draw((0.48, 0.18), (0.80, 0.18))
    draw(*circle(1.02, 0.08, 0.08, 8))
    # The key to the chest, which it is looking for.
    draw(*circle(0.72, 0.52, 0.06, 7))
    draw((0.78, 0.52), (1.08, 0.53), (1.08, 0.45))
    draw((1.00, 0.53), (1.00, 0.46))


def shed(k, h, city, r):
    """The long low house: Sibbe Stott's tallies between its windows, and the hatch for the lime at its far end."""
    from fronts import hatch

    if city:
        tallies(k, h, 0.33, city, r)
        lime(k, h, 5.0, city, r, hatch)


def drawn(k, h, city, r):
    """The house of the errand child, which has nothing but its drawings."""
    if not city:
        drawings(k, h, 0.2, r)


def shed_afar(k, h, city):
    if not city:
        return
    s, foot = h.side, h.foot(0.33, city) + 0.42
    k.oak.brush = vec(1.55, 1.42, 1.16) * 0.8
    for i in range(5):
        x = 0.33 + 0.40 * (i - 2)
        k.oak.quad(s.at(x - 0.11, foot, 0.1), s.at(x + 0.07, foot, 0.1), s.at(x + 0.07, foot + 1.95, 0.1), s.at(x - 0.11, foot + 1.95, 0.1), normal=s.out)


def drawn_afar(k, h, city):
    """Nobody sees lines of coal from there."""


PIECES, AFAR = dict(shed=shed, drawn=drawn), dict(shed=shed_afar, drawn=drawn_afar)
