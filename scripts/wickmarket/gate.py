"""The Wax Gate: a house over the street from the Wool Gate, where it comes into the square, and the corner
beside it where a chandler dips.
"""
from math import cos, pi, sin

import numpy as np

from houses import BROWN, CREAM, MOSS, UMBER, between_floors, brackets, gables, goods, sides, storey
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
    g = at(0, 0)
    p = lambda x, y, z: g.at(x, y, z)
    # Two piers on the edge of the street, and between them a beam that bears the rest.
    for z0, z1 in ((277.75, 278.45), (283.6, 284.35)):
        g_ = at(PIER, (z0 + z1) / 2)
        # The foot goes down past the terrace wall that the street has here in the city that climbs.
        k.pier(g_, 0.84, z1 - z0, (-2.4, 3.2), vec(0.95, 0.93, 0.90), soot=0.45)
        k.solid(g_, (-0.42, 0.42), (-(z1 - z0) / 2, (z1 - z0) / 2), (-2.4, 3.2))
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
    # And on either side a board from the ceiling up behind the foot of the wall, or the sky shines through.
    k.oak.brush = BOARD * 0.28
    for z, way in ((278.02, -1), (284.48, 1)):
        k.oak.quad(p(WEST, 3.95, z), p(EAST, 3.95, z), p(EAST, 4.22, z), p(WEST, 4.22, z), normal=vec(0, 0, way))
    # The vault that is seen against the light: a face of old plaster cut to the curve, over the mouth.
    for z, way, tone in ((278.02, -1, CREAM * 0.62), (278.40, 1, UMBER * 0.34), (284.12, -1, UMBER * 0.34), (284.48, 1, CREAM * 0.6)):
        xs = np.linspace(PIER + 0.4, EAST, 29)
        for a, b in zip(xs, xs[1:]):
            k.plaster.brush = np.asarray(tone) * r.uniform(0.95, 1.05)
            k.plaster.shift = np.zeros(2)
            k.plaster.quad(p(a, arch(a), z), p(b, arch(b), z), p(b, 3.55, z), p(a, 3.55, z), normal=vec(0, 0, way))
    for z0, z1 in ((278.02, 278.40), (284.12, 284.48)):
        n = 34
        xs = np.linspace(PIER + 0.4, EAST, n + 1)
        for i, (a, b) in enumerate(zip(xs, xs[1:])):
            # Its edge is of brick on end, black from the smoke that is drawn out under it.
            grow = 0.06
            q = [(a, arch(a) - grow), (b, arch(b) - grow)]
            k.tint(k.plaster, UMBER * 0.20, 0.10)
            k.plaster.quad(p(*q[0], z0 - 0.03), p(*q[1], z0 - 0.03), p(*q[1], z1 + 0.03), p(*q[0], z1 + 0.03), normal=-UP)
            for z, way in ((z0 - 0.03, -1), (z1 + 0.03, 1)):
                k.tint(k.stone, STONE * r.uniform(0.20, 0.34) * vec(1.12, 0.94, 0.8), 0.08)
                k.stone.quad(p(*q[0], z), p(*q[1], z), p(b, arch(b) + 0.22, z), p(a, arch(a) + 0.22, z), normal=vec(0, 0, way))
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
    for end in (side.on(0, 0, wide), side.on(span, 0, 0, turn=180)):
        k.panel(end.on(0, y, 0), span, high, (), UMBER * 0.95)
        k.panel(end.on(0, eave, 0), span, rise, (), UMBER * 0.95, top)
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
    # Those that hang high shine stronger. The low ones would bleach the faces beside them.
    k.lamp(at(-20.0, 280.3, y=3.45), 0.24, strong=1.5)
    k.lamp(at(-13.7, 282.4, y=3.45), 0.24, strong=1.5)
    arm = at(-12.75, 277.9)
    k.pole(arm.at(0, 4.6, 0.1), arm.at(0, 4.75, -1.35), 0.026, IRON, k.iron, 6, 1.0)
    k.pole(arm.at(0, 3.8, 0.1), arm.at(0, 4.68, -0.9), 0.018, IRON, k.iron, 6, 1.0)
    for t in np.linspace(0, 1.5 * pi, 9)[:-1]:
        a, b = t, t + 1.5 * pi / 8
        q = lambda v: arm.at(0, 4.42 + (0.24 - 0.03 * v) * sin(v), -0.42 + (0.24 - 0.03 * v) * cos(v))
        k.pole(q(a), q(b), 0.014, IRON, k.iron, 5, 1.0, ends=False)
    k.lamp(arm.on(0, 4.74, -1.3), 0.34, strong=2.0)
    k.ladder(at(-13.45, 276.75).o - UP * 0.15, at(-12.5, 277.75).o + UP * 4.75, 0.46, OAK * 1.35, 0.3, 0.034)
    k.solid(at(-13.2, 277.0, 45), (-0.27, 0.27), (-0.28, 0.42), (-0.2, 2.5))
    corner(k)
    k.wood = 0.5
    bench(k)
    k.wood = 1.0


def corner(k):
    """The dipping house in the corner of the square: two narrow storeys, black below, on posts over the
    fire of a chandler. The puppets play before it on Highmarkets."""
    r = k.r
    w, d = 4.6, 3.8
    f = at(-23.6, 270.0, 180)  # X runs west along its front, which looks north.
    for x in (0.0, w):
        for z in (0.0, -d):
            k.block(f, (x - 0.22, x + 0.22), (-0.3, 0.3), (z - 0.22, z + 0.22), STONE * 0.6, 0.03)
            k.post(f, x, z, (0.28, 3.1), 0.25, BLACK * 1.4, lean=0.02, chip=0.025, cut=1.2)
            k.solid(f, (x - 0.16, x + 0.16), (z - 0.16, z + 0.16), (-0.3, 3.1))
            for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if -0.1 < x + dx < w + 0.1 and -d - 0.1 < z + dz < 0.1:
                    k.knee(f.at(x + dx * 0.1, 2.3, z + dz * 0.1), f.at(x + dx * 0.85, 3.02, z + dz * 0.85), BLACK * 1.4, 0.14, 0.16, bow=0.10)
    for z in (0.0, -d):
        k.beam(f.at(-0.2, 3.15, z), f.at(w + 0.2, 3.15, z), 0.26, 0.28, BLACK * 1.4, chip=0.03, cut=1.5)
    for x in np.arange(0.0, w + 0.1, 0.575):
        k.beam(f.at(x, 3.36, -d), f.at(x, 3.36, 0.5), 0.14, 0.17, BLACK, chip=0.01, cut=2.0)
    between_floors(k, f, w, d, 3.3, 3.6, BOARD * 0.2)
    one, two = (0.55, 0.1, 0.0, 0.5), (0.85, 0.1, 0.0, 0.9)
    # The smoke of the kettle has blackened the lowest walls, and less of it reaches the upper ones.
    storey(k, f, w, d, 3.55, 2.55, one, (0, 0, 0, 0), UMBER * 0.62, BLACK * 1.3, lit=0.6, stud=0.9, grime=1.3)
    storey(k, f, w, d, 6.3, 2.45, two, one, UMBER * 0.85, OAK * 0.8, lit=0.5, stud=0.9)
    for out, y, back in ((one, 3.42, 0.45), (two, 6.18, 0.3)):
        for side in ("front", "left"):
            wall, long = sides(f, w, d, out)[side]
            brackets(k, wall, (0.25, long - 0.25), y, back, BLACK * 1.4, drop=0.75)
    eave, rise = 8.75, 4.4
    gables(k, f, w, d, two, eave, rise, UMBER * 1.05)
    k.gable_roof(f, (-two[0], w + two[1]), (-d - two[2], two[3]), eave, rise, 0.35, 0.5, MOSS)
    k.chimney(f, w / 2 + 0.6, -2.6, (eave + rise - 2.0, eave + rise + 0.9), 0.7, 0.6)
    k.solid(f, (-0.55, w + 0.1), (-d, 0.5), (3.3, 6.2))
    k.solid(f, (-0.8, w + 0.1), (-d, 0.9), (6.2, eave + 0.8))
    # Boards close it to the west.
    wall = f.on(w + 0.05, 0, 0, turn=90)
    x = 0.0
    while x < d:
        b = min(r.uniform(0.2, 0.3), d - x)
        for z, way in ((0.03, 1), (0.0, -1)):
            k.tint(k.oak, BOARD * (0.5 if way > 0 else 0.3), 0.2)
            k.oak.quad(wall.at(x + 0.004, 0.05, z), wall.at(x + b - 0.004, 0.05, z), wall.at(x + b - 0.004, 3.1, z), wall.at(x + 0.004, 3.1, z), normal=wall.z * way)
        x += b
    k.solid(wall, (0, d), (-0.06, 0.05), (0, 3))
    k.hearth(f.on(3.1, 0, -1.9), 1.7, 1.25, 0.62, 0.5, WAX, base=STONE * 0.5)
    k.broach(f.at(0.2, 2.86, 0.22), f.at(w - 0.2, 2.86, 0.22), 30, 0.78, 0.024, fine=True)
    k.broach(f.at(0.2, 2.9, -0.6), f.at(w - 0.2, 2.9, -0.6), 26, 0.6, 0.019, fine=True)
    k.broach(f.at(-0.18, 2.86, -0.3), f.at(-0.18, 2.86, -d + 0.4), 20, 0.78, 0.024, fine=True)
    table = f.on(0.55, 0, -2.75, turn=90)
    k.table(table, 1.6, 0.7, 0.84)
    goods(k, table, 1.6, 0.7, 0.84, "wax")
    k.barrel(f.on(w - 0.5, -0.05, -3.2), 0.36, 0.92, OAK * 1.05)
    k.barrel(f.on(w - 0.45, 0, -0.55), 0.3, 0.6, OAK, full=HONEY * 1.1)
    k.basket(f.on(1.2, 0, -0.75), 0.3, 0.42, full="rope")
    k.drum(f.on(1.2, 0, -0.75), 0.3, (0, 0.42))
    k.lamp(f.on(1.2, 2.95, 0.25), 0.2)


def bench(k):
    """Where the chandler dips, first of all that one meets: a fire with its kettle, the bench, and candles
    over both, below a roof that leans on the gate. In the city that climbs the edge of the street has a
    rail here, and `wickmarket.rs` moves what stands on the ground a metre in."""
    r = k.r
    pentice(k)
    b = at(-21.5, 276.68, 90)  # Its X runs north, its front looks east.
    k.table(b, 1.84, 1.02, 0.9, OAK * 0.9, foot=-0.15, fine=True)
    k.solid(b, (-0.9, 0.9), (-0.5, 0.35), (0.9, 1.6))
    k.pan(b.on(-0.32, 0.9, 0.06), 0.42, 0.17, WAX * 1.04, n=22)
    # The tapers of the last dip hang from their rods over the pan.
    for z in (-0.14, 0.04, 0.22):
        k.broach(b.at(-0.76, 1.47, z), b.at(0.12, 1.47, z), 8, 0.40, 0.018, WAX * r.uniform(0.9, 1.1), fine=True)
    for x in (-0.8, 0.16):
        k.beam(b.at(x, 0.9, -0.34), b.at(x, 1.5, -0.34), 0.05, 0.05, OAK, chip=0)
        k.beam(b.at(x, 1.47, -0.36), b.at(x, 1.47, 0.30), 0.04, 0.05, OAK, chip=0)
    for x, z, rr, h in ((0.40, 0.24, 0.15, 0.20), (0.70, 0.06, 0.16, 0.26), (0.42, -0.14, 0.13, 0.15), (0.80, 0.34, 0.09, 0.12), (0.78, -0.30, 0.13, 0.30)):
        k.cake(b.on(x, 0.9, z), rr, h, TALLOW * 0.98 if rr > 0.13 else WAX)
    k.coil(b.on(0.52, 0.91, -0.38), 0.12, 4, 0.02)
    k.candle(b.on(0.16, 0.9, 0.42), 0.03, 0.13, lit=True)
    for x, z in ((-0.55, 0.3), (0.3, 0.28)):
        k.basket(b.on(x, 0.0, z - 0.1), 0.26, 0.36, full="rope" if x < 0 else "wax")
    # The fire is so near the street that its light falls on everybody who comes in.
    fire = at(-21.5, 274.95, 90)
    k.hearth(fire, 1.2, 1.02, 0.66, 0.46, WAX * 1.05, base=STONE * 0.42, strong=1.0)  # People pass within an arm of it.
    # Under the gate, iron hooks with the finished ware.
    bar = [at(-20.86, 278.6, y=2.42), at(-20.86, 283.5, y=2.42)]
    k.pole(bar[0].o, bar[1].o, 0.018, IRON, k.iron, 6, 1.0)
    along = bar[1].o - bar[0].o
    for t in (0.03, 0.5, 0.97):
        q = bar[0].o + along * t
        k.pole(q, q + vec(-0.35, 0.75, 0), 0.013, IRON, k.iron, 5, 1.0, ends=False)
    for t in (*np.arange(0.05, 0.34, 0.026), *np.arange(0.62, 0.86, 0.03)):
        q = bar[0].o + along * (t + r.uniform(-0.006, 0.006))
        k.pole(q, q - UP * 0.10, 0.006, IRON, k.iron, 4, 1.0, ends=False)
        k.taper(q - UP * 0.08, r.uniform(0.58, 0.8), r.uniform(0.026, 0.036), WAX * r.uniform(0.75, 1.0), fine=True)


def pentice(k):
    """The roof over the bench. It hangs by irons from the gate, and candles hang from it."""
    r = k.r
    x0, x1, z0, z1 = -22.75, -19.55, 273.75, 277.5
    f = at(0, 0)
    turn = f.on(0, 0, 0, turn=90)  # X runs north here, towards which the tiles fall, and Z to the right.
    low, high = 2.98, 3.72
    k.slope(turn, (-z0, low), (-z1, high), (x0, x1), MOSS * 0.9, 0.04, step=0.9, boards=0.22)
    for x in np.linspace(x0 + 0.12, x1 - 0.12, 6):
        k.beam(f.at(x, low - 0.16, z0 + 0.05), f.at(x, high - 0.16, z1 + 0.1), 0.1, 0.13, BLACK, chip=0.008)
    k.beam(f.at(x0, low - 0.14, z0 + 0.2), f.at(x1, low - 0.14, z0 + 0.2), 0.14, 0.17, BLACK * 1.2, chip=0.012, cut=1.2)
    k.beam(f.at(x0, 3.1, 275.8), f.at(x1, 3.1, 275.8), 0.13, 0.15, BLACK * 1.2, chip=0.012, cut=1.2)
    for x in (x0 + 0.3, x1 - 0.3):
        k.pole(f.at(x, 4.6, z1 - 0.05), f.at(x, low + 0.1, z0 + 0.35), 0.016, IRON, k.iron, 5, 1.0, ends=False)
    k.solid(f, (x0, x1), (z0, z1), (low - 0.2, high))
    # They end where people walk, for they hang lower than heads.
    for z, y, n, long, thick in ((274.25, 2.72, 17, 0.62, 0.024), (274.95, 2.78, 16, 0.5, 0.019), (275.75, 2.9, 17, 0.66, 0.026), (276.5, 3.0, 16, 0.6, 0.02)):
        k.broach(f.at(x0 + 0.15, y, z), f.at(-20.97, y, z), n, long, thick, WAX * r.uniform(0.85, 1.1), fine=True)
