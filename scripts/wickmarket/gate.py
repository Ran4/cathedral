"""The Wax Gate: a house over the street from the Wool Gate, where it comes into the square, and the corner
beside it where a chandler dips.
"""
from math import cos, pi, sin

import numpy as np

from houses import ASH, BROWN, CREAM, MOSS, UMBER, gables, goods
from works import BLACK, BOARD, GREY, HEMP, HONEY, IRON, OAK, STONE, TALLOW, UP, WAX, at, vec

# From the wall of one house to that of the next, and from the square into the street.
WEST, EAST, NORTH, SOUTH = -22.7, -12.3, 278.05, 284.5
PIER = -21.35
FLOOR = 3.75


def arch(x):
    """How high the way is under the great braces, by the plan."""
    mid, half = (PIER + 0.4 + EAST) / 2, (EAST - PIER - 0.4) / 2
    return 2.62 + 0.98 * max(0.0, 1 - ((x - mid) / half) ** 2) ** 0.5


def build(k):
    r = k.r
    f = at(WEST, NORTH, 180)  # Its front looks north, over the square. X runs west from here.
    g = at(0, 0)
    p = lambda x, y, z: g.at(x, y, z)
    # Two piers on the edge of the street, and between them a beam that bears the rest.
    for z0, z1 in ((277.75, 278.45), (283.6, 284.35)):
        y = -1.5
        while y < 3.2:
            h = min(r.uniform(0.32, 0.46), 3.22 - y)
            k.block(at(PIER, (z0 + z1) / 2), (-0.42, 0.42), (y, y + h - 0.006), (-(z1 - z0) / 2, (z1 - z0) / 2), STONE * 0.40, 0.03, spread=0.16)
            y += h
        k.solid(at(PIER, (z0 + z1) / 2), (-0.42, 0.42), (-(z1 - z0) / 2, (z1 - z0) / 2), (-1.5, 3.2))
    k.beam(p(PIER, 3.36, 277.8), p(PIER, 3.36, 284.45), 0.4, 0.34, OAK, chip=0.03, cut=1.6)
    # Corbels in the wall across the street, and a beam on them.
    for z in (278.4, 280.4, 282.4, 284.1):
        k.block(at(EAST, z), (-0.42, 0.05), (2.95, 3.22), (-0.17, 0.17), STONE * 0.8, 0.03)
    k.beam(p(EAST - 0.2, 3.36, 277.8), p(EAST - 0.2, 3.36, 284.45), 0.3, 0.32, OAK, chip=0.03, cut=1.6)
    for z in (278.25, 280.35, 282.4, 284.25):
        k.beam(p(WEST, 3.68, z), p(EAST, 3.68, z), 0.36, 0.38, BLACK * 1.2, chip=0.035, cut=1.5)
        for x, s in ((PIER, 1), (EAST - 0.2, -1)):
            k.knee(p(x + s * 0.12, 2.45, z), p(x + s * 1.75, 3.52, z), BLACK * 1.2, 0.22, 0.26, bow=0.22, parts=5)
    for x in np.arange(WEST + 0.3, EAST, 0.62):
        k.beam(p(x, 3.96, 278.0), p(x, 3.96, 284.5), 0.15, 0.19, BLACK, chip=0.01, ends=False, cut=2.2)
    k.tint(k.oak, BLACK * 0.7, 0.05)
    k.oak.quad(p(WEST, 4.06, 278), p(EAST, 4.06, 278), p(EAST, 4.06, 284.5), p(WEST, 4.06, 284.5), normal=-UP)
    # The vault that is seen against the light: a face of old plaster cut to the curve, over the mouth.
    for z, way, tone in ((278.02, -1, CREAM * 0.62), (278.40, 1, UMBER * 0.34), (284.12, -1, UMBER * 0.34), (284.48, 1, CREAM * 0.6)):
        xs = np.linspace(PIER + 0.4, EAST, 29)
        for a, b in zip(xs, xs[1:]):
            k.plaster.brush = np.asarray(tone) * r.uniform(0.95, 1.05)
            k.plaster.shift = np.zeros(2)
            k.plaster.quad(p(a, arch(a), z), p(b, arch(b), z), p(b, 3.55, z), p(a, 3.55, z), normal=vec(0, 0, way))
    for z0, z1 in ((278.02, 278.40), (284.12, 284.48)):
        n = 26
        xs = np.linspace(PIER + 0.4, EAST, n + 1)
        for i, (a, b) in enumerate(zip(xs, xs[1:])):
            # Rough voussoirs of brick and stone line it.
            grow = 0.06
            k.tint(k.stone, STONE * 0.42 * r.uniform(0.75, 1.15), 0.08)
            q = [(a, arch(a) - grow), (b, arch(b) - grow)]
            k.stone.quad(p(*q[0], z0 - 0.03), p(*q[1], z0 - 0.03), p(*q[1], z1 + 0.03), p(*q[0], z1 + 0.03), normal=-UP)
            for z, way in ((z0 - 0.03, -1), (z1 + 0.03, 1)):
                k.stone.quad(p(*q[0], z), p(*q[1], z), p(b, arch(b) + 0.24, z), p(a, arch(a) + 0.24, z), normal=vec(0, 0, way))
    # The room above the street, and its roof along the square with a gable to it.
    wide, deep = EAST - WEST, SOUTH - NORTH
    n = at(EAST, NORTH - 0.55, 180)
    south = at(WEST, SOUTH + 0.3)
    high = 2.6
    y = 4.12
    k.joists(n.on(0, 0, 0), (0.1, wide - 0.1), 0.0, y - 0.1, 0.55)
    k.frame_wall(n.on(0, y, 0), wide, high, [(1.5, 1.3, 0.9, 2.0), (4.0, 1.6, 0.8, 2.05), (6.4, 1.6, 0.8, 2.05), (8.9, 1.3, 0.9, 2.0)], OAK, UMBER * 1.05, stud=0.95, lit=0.75, shutters=0.3)
    k.frame_wall(south.on(0, y, 0), wide, high, [(2.0, 1.3, 0.9, 2.0), (5.2, 1.5, 0.9, 2.0), (8.4, 1.3, 0.9, 2.0)], OAK, UMBER, stud=0.95, lit=0.6)
    eave, rise = y + high, 3.3
    z0, z1 = NORTH - 0.55, SOUTH + 0.3
    side = at(WEST, z1, 90)  # Its X runs from the street towards the square, its Z along the ridge.
    span = z1 - z0
    k.gable_roof(side.on(0, 0, wide), (0, span), (-wide, 0), eave, rise, 0.42, 0.10, MOSS, barge=False)
    top = lambda x: max(0.0, rise * (1 - abs(x - span / 2) / (span / 2)))
    k.panel(side.on(0, eave, wide), span, rise, (), UMBER * 0.95, top)
    k.panel(side.on(span, eave, 0, turn=180), span, rise, (), UMBER * 0.95, top)
    # The gable over the arch, with the great candle of the guild.
    c = n.on(wide / 2 - 2.2, eave, 0.02)
    k.frame_wall(c, 4.4, 1.5, [(2.2, 1.7, 0.3, 1.3)], OAK, CREAM * 0.9, lit=1.0, shutters=0)
    peak = lambda x: max(0.0, 2.9 * (1 - abs(x - 2.2) / 2.2))
    k.frame_wall(c.on(0, 1.5, 0), 4.4, 2.9, [(2.2, 0.7, 0.5, 1.2)], OAK, CREAM * 0.86, top=peak, lit=0, shutters=0, rail=0.3, sill=False)
    for s, way in ((0.0, -1), (4.4, 1)):
        k.tint(k.plaster, UMBER, 0.03)
        k.plaster.quad(c.at(s, 0, 0), c.at(s, 1.5, 0), c.at(s, 1.5, -2.6), c.at(s, 0, -0.1), normal=c.x * way)
    k.gable_roof(c, (0, 4.4), (-4.2, 0), 1.5, 2.9, 0.35, 0.4, BROWN, back=False, sag=0.03)
    k.chimney(at(-20.6, 282.6), 0, 0, (eave + 1.0, eave + rise + 0.8))
    k.solid(at(WEST, SOUTH), (0, wide), (-deep - 0.5, 0.3), (3.6, eave + 1.2))
    # Lanterns: two under the vault and one on a long iron arm at the corner, with its ladder.
    k.lamp(at(-20.0, 280.3, y=3.45), 0.24)
    k.lamp(at(-13.7, 282.4, y=3.45), 0.24)
    arm = at(-12.75, 277.9)
    k.pole(arm.at(0, 4.6, 0.1), arm.at(0, 4.75, -1.35), 0.026, IRON, k.iron, 6, 1.0)
    k.pole(arm.at(0, 3.8, 0.1), arm.at(0, 4.68, -0.9), 0.018, IRON, k.iron, 6, 1.0)
    for t in np.linspace(0, 1.5 * pi, 9)[:-1]:
        a, b = t, t + 1.5 * pi / 8
        q = lambda v: arm.at(0, 4.42 + (0.24 - 0.03 * v) * sin(v), -0.42 + (0.24 - 0.03 * v) * cos(v))
        k.pole(q(a), q(b), 0.014, IRON, k.iron, 5, 1.0, ends=False)
    k.lamp(arm.on(0, 4.74, -1.3), 0.34)
    k.ladder(at(-13.45, 276.75).o - UP * 0.15, at(-12.5, 277.75).o + UP * 4.75, 0.46, OAK * 1.35, 0.3, 0.034)
    k.solid(at(-13.2, 277.0, 45), (-0.27, 0.27), (-0.28, 0.42), (-0.2, 2.5))
    corner(k)
    bench(k)


def corner(k):
    """A shed on posts in the corner of the square. The puppets play before it on Highmarkets."""
    r = k.r
    f = at(-28.2, 270.2)
    w, d = 4.6, 3.6  # It goes back to the south.
    for x in (0.0, w):
        for z in (0.0, d):
            k.post(f, x, z, (-0.05, 2.9 if z == 0 else 4.3), 0.2, OAK, lean=0.03, chip=0.02, cut=1.4)
            k.solid(f, (x - 0.13, x + 0.13), (z - 0.13, z + 0.13), (0, 3))
    k.beam(f.at(-0.35, 2.95, 0), f.at(w + 0.35, 2.95, 0), 0.2, 0.22, OAK, chip=0.02, cut=1.5)
    k.beam(f.at(-0.35, 4.3, d), f.at(w + 0.35, 4.3, d), 0.2, 0.22, OAK, chip=0.02, cut=1.5)
    for x in np.linspace(0, w, 7):
        k.beam(f.at(x, 2.98, -0.45), f.at(x, 4.42, d + 0.1), 0.11, 0.14, OAK, chip=0, ends=False)
    t = f.on(w / 2, 0, 0)
    turn = t.on(0, 0, 0, turn=90)
    k.slope(turn, None, (0.62, 2.92), (-d - 0.2, 4.62), (-w / 2 - 0.45, w / 2 + 0.45), MOSS * 0.95, 0.05, step=0.9)
    # Boards close it to the west, black with smoke.
    side = f.on(-0.05, 0, 0, turn=-90)
    x = 0.0
    while x < d:
        b = min(r.uniform(0.2, 0.3), d - x)
        k.plain(k.oak, side, (x + 0.004, x + b - 0.004), (0.05, 2.95 + 1.35 * (x + b / 2) / d), (-0.03, 0.0), BOARD * 0.55, spread=0.25)
        x += b
    k.solid(side, (0, d), (-0.06, 0.03), (0, 3))
    k.hearth(f.on(1.4, 0, 1.75), 1.7, 1.25, 0.62, 0.5, WAX)
    # A hood of iron and clay takes the smoke.
    k.broach(f.at(0.2, 2.75, 0.02), f.at(w - 0.2, 2.75, 0.02), 34, 0.72, 0.021)
    k.broach(f.at(0.2, 2.9, 0.75), f.at(w - 0.2, 2.9, 0.75), 30, 0.6, 0.018)
    k.table(f.on(3.75, 0, 2.6, turn=90), 1.6, 0.7, 0.84)
    goods(k, f.on(3.75, 0, 2.6, turn=90), 1.6, 0.7, 0.84, "wax")
    k.barrel(f.on(0.5, 0, 3.0), 0.36, 0.92, OAK * 1.05)
    k.barrel(f.on(0.55, 0, 0.55), 0.3, 0.6, OAK, full=HONEY * 1.1)
    for i in range(9):
        k.pole(f.at(1.5 + 0.13 * (i % 5), 0.09 + 0.13 * (i // 5), 3.0), f.at(1.52 + 0.13 * (i % 5), 0.09 + 0.13 * (i // 5), 3.5), 0.066, BOARD * 0.6, n=7, thin=0.95)
    k.basket(f.on(3.4, 0, 0.75), 0.3, 0.42, full="rope")
    k.drum(f.on(3.4, 0, 0.75), 0.3, (0, 0.42))
    k.lamp(f.on(3.4, 2.85, 0.25), 0.2)


def bench(k):
    """The chandler's bench under the vault, first of all that one meets. In the city that climbs the edge of
    the street has a rail where it stands, and `wickmarket.rs` moves it a metre in."""
    r = k.r
    b = at(-21.42, 276.15, 90)  # Its X runs north, its front looks east.
    k.table(b, 2.3, 0.92, 0.9, OAK * 0.9)
    k.solid(b, (-1.0, 0.3), (-0.46, 0.3), (0.9, 1.6))
    k.pan(b.on(-0.35, 0.9, 0.04), 0.40, 0.17, WAX * 1.04, n=22)
    # The tapers of the last dip hang from their rod over the pan.
    for z in (-0.12, 0.1):
        k.broach(b.at(-0.8, 1.47, z), b.at(0.1, 1.47, z), 8, 0.42, 0.017, WAX)
    for x in (-0.82, 0.12):
        k.beam(b.at(x, 0.9, -0.32), b.at(x, 1.5, -0.32), 0.05, 0.05, OAK, chip=0)
        k.beam(b.at(x, 1.47, -0.34), b.at(x, 1.47, 0.2), 0.04, 0.05, OAK, chip=0)
    for x, z, rr, h in ((0.42, 0.18, 0.15, 0.20), (0.75, -0.02, 0.16, 0.26), (0.48, -0.24, 0.13, 0.15), (0.98, 0.24, 0.10, 0.12)):
        k.cake(b.on(x, 0.9, z), rr, h, TALLOW * 0.98 if rr > 0.13 else WAX)
    k.coil(b.on(1.0, 0.91, -0.18), 0.15, 4, 0.022)
    k.candle(b.on(0.12, 0.9, 0.34), 0.03, 0.13, lit=True)
    # On the wall and from the beam: iron hooks with the finished ware.
    bar = [at(-20.86, 277.65, y=2.42), at(-20.86, 284.0, y=2.42)]
    k.pole(bar[0].o, bar[1].o, 0.018, IRON, k.iron, 6, 1.0)
    for t in (0.06, 0.35, 0.65, 0.94):
        q = bar[0].o + (bar[1].o - bar[0].o) * t
        k.pole(q, q + vec(-0.35, 0.75, 0), 0.013, IRON, k.iron, 5, 1.0, ends=False)
    for t in (0.03, 0.05, 0.07, 0.09, 0.115, 0.14, 0.75, 0.77, 0.79, 0.86, 0.885, 0.91):
        q = bar[0].o + (bar[1].o - bar[0].o) * t
        k.pole(q, q - UP * 0.10, 0.006, IRON, k.iron, 4, 1.0, ends=False)
        k.taper(q - UP * 0.08, r.uniform(0.62, 0.8), 0.036, WAX * r.uniform(0.8, 1.0), 7)

