"""The two houses on the eastern side of the Wickmarket. They stand on posts over the counters there, with
their gables to the gate, and shut the square to the right of the pound-house.

A draft: form.py takes it in only with WICKMARKET_EAST=1 in the environment.
"""
import numpy as np

from houses import ASH, BROWN, CREAM, MOSS, UMBER, between_floors, brackets, gables, goods, sides, storey
from works import BLACK, BOARD, HEMP, OAK, STONE, TALLOW, WAX, at, vec


def on_posts(k, f, w, d, xs, zs, base):
    """An open ground floor: posts on stones with their knees, and the beams of the floor above."""
    r = k.r
    for x in xs:
        for z in zs:
            k.block(f, (x - 0.25, x + 0.25), (-0.3, 0.3 + r.uniform(-0.05, 0.05)), (z - 0.25, z + 0.25), STONE * 0.72, 0.03)
            k.post(f, x, z, (0.28, 3.1), 0.27, base, lean=0.03, chip=0.03, cut=1.2)
            k.solid(f, (x - 0.19, x + 0.19), (z - 0.19, z + 0.19), (-0.3, 3.1))
            for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if 0 < x + dx < w and -d < z + dz < 0.3:
                    k.knee(f.at(x + dx * 0.12, 2.3, z + dz * 0.12), f.at(x + dx * 0.85, 3.02, z + dz * 0.85), base, 0.14, 0.16, bow=0.10)
    for z in zs:
        k.beam(f.at(-0.12, 3.14, z), f.at(w + 0.12, 3.14, z), 0.26, 0.28, base, chip=0.03, cut=1.6)
    for x in np.arange(0.25, w, 0.72):
        k.beam(f.at(x, 3.36, -d), f.at(x, 3.36, 0), 0.14, 0.17, base * 0.8, chip=0, ends=False, cut=2.5)
    between_floors(k, f, w, d, 3.27, 3.6)


def tall(k):
    """The nearer one: two storeys that lean out over the square, and a steep gable."""
    f = at(-8.6, 264.2)
    w, d = 4.7, 3.7
    on_posts(k, f, w, d, (0.2, w - 0.2), (-0.2, -d + 0.2), OAK)
    none, one, two = (0, 0, 0, 0), (0.45, 0.0, 0.35, 0.6), (0.7, 0.0, 0.6, 1.1)
    storey(k, f, w, d, 3.55, 2.6, one, none, UMBER * 1.05, lit=0.5, skip=("right",))
    storey(k, f, w, d, 6.35, 2.45, two, one, UMBER, lit=0.45)
    for out, y, back, drop in ((one, 3.44, 0.7, 0.95), (two, 6.24, 0.5, 0.8)):
        brackets(k, sides(f, w, d, out)["front"][0], (0.3, 2.5, 4.9), y, back, drop=drop)
        brackets(k, sides(f, w, d, out)["left"][0], (0.3, 2.2, 4.3), y, back * 0.75, drop=drop)
    eave, rise = 8.8, 4.9
    gables(k, f, w, d, two, eave, rise, UMBER * 1.04)
    k.gable_roof(f, (-two[0], w), (-d - two[2], two[3]), eave, rise, 0.4, 0.55, MOSS)
    half = (w + two[0]) / 2
    slope = lambda y: half * (1 - (y - eave) / rise)
    k.dormer(f.on((w - two[0]) / 2, 0, 0), slope, -1.6, 1.5, 1.2, y=eave + 0.8, side=-1, base=BROWN, wash=UMBER)
    k.chimney(f, (w - two[0]) / 2 + 0.9, -3.1, (eave + rise - 2.2, eave + rise + 0.9))
    k.solid(f, (-0.45, w), (-d - 0.35, 0.6), (3.45, 6.25))
    k.solid(f, (-0.7, w), (-d - 0.6, 1.1), (6.25, eave + 1.0))
    counter = f.on(2.35, 0, -0.62)
    k.table(counter, 2.6, 0.72, 0.88)
    goods(k, counter, 2.6, 0.72, 0.88, "tapers", lit=0.4)
    k.awning(f.on(0.45, 0, 0.05), 3.8, 1.5, 3.05, 2.66, vec(0.60, 0.60, 0.62), poles=False)
    k.broach(f.at(0.5, 2.9, -1.3), f.at(w - 0.5, 2.9, -1.3), 22, 0.5)
    k.lamp(f.on(0.6, 2.9, 0.25), 0.18, strong=0)


def low(k):
    """Its neighbour, a storey lower and wider, with its eaves to the gate and two dormers in the tiles."""
    f = at(-3.7, 264.0)
    w, d = 4.9, 3.5
    on_posts(k, f, w, d, (2.5, w - 0.2), (-0.2, -d + 0.2), OAK * 0.95)
    none, one = (0, 0, 0, 0), (0.0, 0.45, 0.3, 0.55)
    storey(k, f, w, d, 3.55, 2.55, one, none, ASH, lit=0.5, skip=("left",))
    brackets(k, sides(f, w, d, one)["front"][0], (0.5, 2.6, 5.0), 3.44, 0.65)
    brackets(k, sides(f, w, d, one)["right"][0], (0.3, 2.1, 4.0), 3.44, 0.5)
    eave, rise = 6.1, 3.9
    # Its ridge runs along the square.
    g = f.on(w + one[1], 0, one[3], turn=90)
    long, deep = w + one[1], d + one[2] + one[3]
    gables(k, g, deep, long, none, eave, rise, ASH * 1.04, back=False)
    k.gable_roof(g, (0, deep), (-long, 0), eave, rise, 0.4, 0.5, BROWN)
    slope = lambda y: deep / 2 * (1 - (y - eave) / rise)
    for z in (-1.5, -3.8):
        k.dormer(g.on(deep / 2, 0, 0), slope, z, 1.4, 1.1, y=eave + 0.6, side=-1, base=MOSS, wash=ASH)
    k.chimney(g, deep / 2 - 0.8, -2.6, (eave + rise - 1.8, eave + rise + 0.9))
    k.solid(f, (0, w + 0.45), (-d - 0.3, 0.55), (3.45, eave + 0.8))
    counter = f.on(3.6, 0, -0.62)
    k.table(counter, 1.7, 0.72, 0.88)
    goods(k, counter, 1.7, 0.72, 0.88, "wax", lit=0.4)
    k.awning(f.on(2.3, 0, 0.05), 2.7, 1.4, 3.0, 2.66, vec(0.52, 0.48, 0.43), poles=False)
    k.barrel(f.on(3.0, 0, -2.6), 0.33, 0.86, OAK * 1.1, full=TALLOW * 0.9)


def build(k):
    tall(k)
    low(k)
