"""The Tally Bridge between the bonded warehouse and the toll-house, with the tower at its north end
and the lofts on the face of the warehouse. From the square, the way of the old pictures, the tower
is to the left and the warehouse to the right.

Where stone may stand on the ground is settled by the ways of people and wagons: see
`features/implemented/vertikalitet/M7A_tallage_tally_cut.md`.
"""
from math import cos, pi, sin

import numpy as np

from frame import DARK, LIME, OAK, OLD, Carpenter
from kit import UP, Arch, Frame, Mason, Side, spread, unit, vec

# The faces of the two houses, and the two faces of the wall with the arches in it.
WAREHOUSE, TOLL = -19.0, 20.5
SOUTH, NORTH = -3.6, -0.05
# The pier, and the west side of the tower. The stones of an arch start a little out from both.
PIER = (-7.6, -4.2)
TOWER = 8.5
SPRING, RISE = 3.5, 5.75
WEST = Arch(-13.15, SPRING, 5.55, RISE)
MIDDLE = Arch(1.675, SPRING, 5.875, RISE)
STONE_TOP = 10.42
FLOOR = 10.68
PLATE = 14.6
JETTY = 0.95
RIDGE = 17.7
# The stone of the walls and of what is cut, against their pictures.
WALL = vec(1.10, 0.96, 0.76)
CUT = vec(0.72, 0.63, 0.54)
PALE = vec(0.64, 0.565, 0.48)
RED = vec(0.62, 0.27, 0.17)
RIDGE_TILES = vec(0.95, 0.90, 0.86)

S = Side((0, 0, SOUTH), (1, 0, 0), (0, 0, -1))
N = Side((0, 0, NORTH), (1, 0, 0), (0, 0, 1))


def build(k, hung):
    """`hung` gets what goes with the warehouse: in the city that climbs its floor lies 0.68 m under the square."""
    mason = Mason(k)
    wood = Carpenter(k, mason)
    arches(k, mason)
    # Cut stones lie against a wall that throws their shadow. The pier has none behind it.
    cut, k.batches["cut"] = k.cut, k.pier
    pier(k, mason)
    k.batches["cut"] = cut
    storey(k, wood)
    roof(k, wood)
    tower(k, mason, wood)
    lofts(k, mason, wood)
    passage(k, mason)
    gable(k, hung)


def arches(k, mason):
    for s, seed in ((S, 3), (N, 5)):
        for arch in (WEST, MIDDLE):
            mason.over_arch(k.wall, s, arch, STONE_TOP, 0.55, base=WALL, seed=seed)
            # Three orders of cut stones, each farther back in the wall, and a thin hood over them.
            mason.ring(s, arch, (0.42, 0.80), (-0.30, 0.07), 45, CUT, spread=0.17)
            mason.ring(s, arch, (0.20, 0.46), (-0.45, -0.07), 45, CUT * 0.88, spread=0.15)
            mason.ring(s, arch, (0.0, 0.24), (-0.75, -0.21), 41, CUT * 0.76, spread=0.15, back=True)
            mason.ring(s, arch, (0.80, 0.93), (-0.05, 0.15), 31, CUT * 0.86, uneven=0.006, spread=0.1)
        # Between the arches, over the pier, and in the corners at both ends.
        left, right = WEST.u + WEST.a + 0.55, MIDDLE.u - MIDDLE.a - 0.55
        mason.wall(k.wall, s, (left, right), (SPRING - 0.4, STONE_TOP), base=WALL, top=STONE_TOP, seed=seed)
        mason.wall(k.wall, s, (WAREHOUSE - 0.1, WEST.u - WEST.a - 0.55), (SPRING - 0.4, STONE_TOP), base=WALL, top=STONE_TOP, seed=seed)
        mason.wall(k.wall, s, (MIDDLE.u + MIDDLE.a + 0.55, TOWER + 0.1), (SPRING - 0.4, STONE_TOP), base=WALL, top=STONE_TOP, seed=seed)
        # The string that the timber lies on, over a row of small brackets.
        mason.ledge(s, (WAREHOUSE - 0.1, TOWER), STONE_TOP - 0.20, 0.20, 0.17, CUT * 0.9)
        for u in np.arange(WAREHOUSE + 0.5, TOWER - 0.2, 0.92):
            k.block(s.frame(u, STONE_TOP - 0.46, 0), (-0.11, 0.11), (0, 0.26), (-0.04, 0.13), CUT * 0.84, 0.03, skip="bu")
        shields(k, s)
    for arch in (WEST, MIDDLE):
        mason.barrel(k.wall, S, arch, (0.0, SOUTH - NORTH), 26, 0.13, base=WALL * 0.48)
        for turn in (0, pi):
            # What the arch comes down on, at the houses: a flat pier, or stones that stand out of the wall.
            u, _ = arch.at(turn)
            if u < WAREHOUSE + 1:
                reach = (WAREHOUSE - 0.1, u + 0.02)
                k.solid(Frame(), (WAREHOUSE - 0.1, u + 0.02), (SOUTH, NORTH), (0, SPRING))
                y = 0.0
                while y < SPRING - 0.25:
                    h = min(k.r.uniform(0.34, 0.48), SPRING - 0.25 - y)
                    k.block(Frame(), reach, (y + 0.004, y + h - 0.004), (SOUTH - 0.05, NORTH + 0.05), CUT * (0.72 + 0.05 * y), 0.03, skip="l")
                    y += h
                k.block(Frame(), (WAREHOUSE - 0.1, u + 0.16), (SPRING - 0.25, SPRING), (SOUTH - 0.14, NORTH + 0.14), CUT * 0.95, 0.04, skip="l")
            elif u > TOWER - 1.5:
                steps = 4
                for i in range(steps):
                    t = (i + 1) / steps
                    out = TOWER - (TOWER - u) * sin(t * pi / 2) - 0.02
                    y0, y1 = SPRING - 1.15 + 1.15 * i / steps, SPRING - 1.15 + 1.15 * t
                    k.block(Frame(), (out - (0.1 if i == steps - 1 else 0), TOWER + 0.1), (y0 + 0.004, y1 - 0.004), (SOUTH - (0.1 if i == steps - 1 else 0.02), NORTH + (0.1 if i == steps - 1 else 0.02)), CUT * (0.78 + 0.05 * i), 0.04, skip="r")


def pier(k, mason):
    """The thick pier in the street. Its shafts carry the inner orders of both arches."""
    r, f = k.r, Frame()
    x0, x1 = PIER
    k.solid(f, (x0 - 0.16, x1 + 0.16), (SOUTH - 0.36, NORTH + 0.34), (-0.1, SPRING + 0.2))
    # Three courses of large worn stones at the foot, then courses that get smaller.
    y, i = -0.12, 0
    while y < SPRING - 0.42:
        h = 0.52 if i == 0 else r.uniform(0.32, 0.43)
        if SPRING - 0.42 - (y + h) < 0.16:
            h = SPRING - 0.42 - y
        out = (0.15, 0.11, 0.03, 0.0)[min(i, 3)]
        cuts = [x0 - out, x0 + (0.9 if i % 2 else 1.55), x1 - (1.4 if i % 2 else 0.8), x1 + out]
        deep = [SOUTH - out, SOUTH + (1.0 if i % 2 else 1.7), NORTH - (1.3 if i % 2 else 0.7), NORTH + out]
        tone = CUT * (0.66 + 0.10 * min(i, 3))
        for a, b in zip(cuts, cuts[1:]):
            for z, skip in (((deep[0], deep[1]), "f"), ((deep[2], deep[3]), "b")):
                k.block(f, (a + 0.005, b - 0.005), (y + 0.004, y + h - 0.004), (z[0] + r.uniform(-0.01, 0.01), z[1]), tone, 0.03 if i > 1 else 0.05, spread=0.15, worn=0.15)
        for a, b, side in ((cuts[0], cuts[1], "r"), (cuts[2], cuts[3], "l")):
            k.block(f, (a, b), (y + 0.004, y + h - 0.004), (deep[1] + 0.005, deep[2] - 0.005), tone, 0.03, spread=0.15, skip=side)
        y += h
        i += 1
    # A round shaft with a thinner one on either side, on both faces, up to a carved capital.
    for s in (S, N):
        c = sum(PIER) / 2
        for u, rad, d in ((c, 0.44, -0.06), (c - 0.72, 0.21, 0.0), (c + 0.72, 0.21, 0.0)):
            g = s.frame(u, 0, d)
            at = 0.42
            while at < SPRING - 0.5:
                h = min(r.uniform(0.45, 0.62), SPRING - 0.46 - at)
                k.tint(k.cut, CUT * 0.96, 0.13)
                k.lathe(k.cut, g, [(rad - 0.012, at + 0.004), (rad, at + 0.02), (rad, at + h - 0.02), (rad - 0.012, at + h - 0.004)], 14)
                at += h
            k.tint(k.cut, CUT * 0.9, 0.06)
            k.lathe(k.cut, g, [(rad + 0.10, 0.30), (rad + 0.10, 0.36), (rad + 0.05, 0.40), (rad + 0.045, 0.45), (rad, 0.47)], 14)
            bell = [(rad + 0.03, SPRING - 0.52), (rad + 0.04, SPRING - 0.48), (rad + 0.005, SPRING - 0.45), (rad + 0.01, SPRING - 0.36), (rad + 0.11, SPRING - 0.22), (rad + 0.12, SPRING - 0.18)]
            k.tint(k.cut, CUT * 1.02, 0.05)
            k.lathe(k.cut, g, bell, 14)
        k.block(s.frame(c, 0, 0), (-1.02, 1.02), (0, 0.42), (-0.1, 0.33), CUT * 0.62, 0.05, worn=0.3)
        # A flat strip goes on up between the arches to the string.
        at = SPRING + 0.02
        while at < STONE_TOP - 0.5:
            h = min(r.uniform(0.32, 0.46), STONE_TOP - 0.46 - at)
            w = 0.46 if at > SPRING + 1.0 else 0.60
            k.block(s.frame(c, 0, 0), (-w, w), (at + 0.003, at + h - 0.003), (-0.05, 0.10 + r.uniform(0, 0.012)), CUT * 0.94, 0.016, spread=0.16, skip="b")
            at += h
    k.block(f, (x0 - 0.13, x1 + 0.13), (SPRING - 0.42, SPRING - 0.18), (SOUTH - 0.10, NORTH + 0.10), CUT * 0.9, 0.04)
    k.block(f, (x0 - 0.20, x1 + 0.20), (SPRING - 0.18, SPRING + 0.02), (SOUTH - 0.33, NORTH + 0.31), CUT * 0.98, 0.05)


def shield(k, s, u, y, size, charge, base=CUT):
    """Arms cut in a stone of their own."""
    w, h = size * 0.42, size * 0.52
    k.block(s.frame(u, y, 0), (-w - 0.09, w + 0.09), (-h - 0.10, h + 0.09), (-0.04, 0.05), base * 0.86, 0.02, skip="b")
    ring = [(-w, h), (w, h), (w, 0.05 * size), (w * 0.72, -h * 0.55), (0, -h), (-w * 0.72, -h * 0.55), (-w, 0.05 * size)]
    k.tint(k.cut, base * 1.02, 0.05)
    face = [s.at(u + a * 0.9, y + b * 0.93, 0.115) for a, b in ring]
    k.cut.face(face, s.out, [(a, -b) for a, b in ring])
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        k.cut.face([s.at(u + a, y + b, 0.05), s.at(u + c, y + d, 0.05), s.at(u + c * 0.9, y + d * 0.93, 0.115), s.at(u + a * 0.9, y + b * 0.93, 0.115)],
                   s.way((a + c) / 2, (b + d) / 2, size * 0.15), [(0, 0), (0.2, 0), (0.2, 0.08), (0, 0.08)])
    for part in charge:
        k.block(s.frame(u, y, 0.11), *part, (0, 0.03), base * 0.95, 0.008, skip="b")


def shields(k, s):
    c = sum(PIER) / 2
    w = 0.10
    shield(k, s, c, 8.55, 0.92, [((-0.04, 0.04), (-0.3, 0.36)), ((-0.26, 0.26), (0.16, 0.24)), ((-0.3, -0.16), (-0.02, 0.14)), ((0.16, 0.3), (-0.02, 0.14))], PALE)
    shield(k, s, c + 2.45, 9.25, 0.68, [((-w, w), (-0.24, 0.26)), ((-0.24, 0.24), (-0.02, 0.10))])
    shield(k, s, c - 2.55, 9.25, 0.68, [((-0.22, 0.22), (0.10, 0.18)), ((-0.18, 0.18), (-0.06, 0.02))])


def storey(k, wood):
    """The room over the arches, where the clerks go between the two houses."""
    ends = (WAREHOUSE - 0.6, TOWER + 0.05)
    big = lambda u, kind: (u, 11.82, 1.75, 1.65, kind)
    little = lambda u, kind="lattice": (u, 12.45, 0.72, 0.78, kind)
    south = [big(5.9, "open"), little(2.75), little(-0.35, "bars"), big(-3.0, "half"), big(-11.9, "open"), little(-16.3)]
    north = [big(-15.2, "open"), little(-11.0), big(-5.9, "half"), little(-2.2, "bars"), big(3.6, "open"), little(6.9)]
    for s, windows, seed, pairs in ((S, south, 21, ((-8.6, -7.3), (-14.9, -13.6), (0.5, 1.8))), (N, north, 25, ((-9.5, -8.2), (-0.6, 0.7), (-18.4, -17.1)))):
        wood.jetty(s, ends, STONE_TOP, JETTY, 0.92, base=OLD * 0.9, drop=0.70)
        face = s.moved(JETTY)
        braces = [(ends[0] + 0.35, FLOOR + 0.2, ends[0] + 1.5, PLATE - 0.2), (ends[1] - 0.35, FLOOR + 0.2, ends[1] - 1.3, PLATE - 0.2)]
        braces += [(a, FLOOR + 1.0, a + 1.1, PLATE - 0.2) for a in ((-10.4, 3.7) if s is S else (-13.2, 1.2))]
        # A saltire in some of the panels, over the boards.
        braces += [b for u0, u1 in pairs for b in ((u0, FLOOR + 1.05, u1, PLATE - 0.2), (u1, FLOOR + 1.05, u0, PLATE - 0.2))]
        # What closes the floor over the wall, where the joists go in.
        k.plain(k.oak, s.frame(), ends, (STONE_TOP - 0.02, FLOOR + 0.2), (-0.30, -0.06), DARK * 0.7, skip="lrbu", grain=0)
        wood.framed(face, ends, (FLOOR, PLATE), windows, 1.02, mid=FLOOR + 0.96, braces=braces, seed=seed, lime=LIME)
        # A low band of boards along the foot, that the old pictures have, and a rail to lean on. It is dark
        # between them, not white from the plaster behind.
        k.oak.brush, k.oak.shift = DARK * 0.12, np.zeros(2)
        k.oak.quad(*(face.at(u, FLOOR + y, 0.03) for u, y in ((ends[0], 0.1), (ends[1], 0.1), (ends[1], 0.95), (ends[0], 0.95))), normal=s.out)
        wood.rail(face, ends, FLOOR + 0.02, 0.26, 0.20, OLD * 0.92, 0.12)
        for u in np.arange(ends[0] + 0.12, ends[1] - 0.1, 0.235):
            k.plain(k.oak, face.frame(u, FLOOR + 0.12, 0), (-0.112, 0.112), (0, 0.80), (0.0, 0.06 + k.r.uniform(0, 0.02)), OLD * 0.88, spread=0.26, skip="bud")
        wood.rail(face, ends, FLOOR + 0.97, 0.13, 0.20, OLD, 0.09)


def roof(k, wood):
    ends = (WAREHOUSE - 0.75, TOWER + 0.05)
    mid = (SOUTH + NORTH) / 2
    out = (NORTH - SOUTH) / 2 + JETTY + 0.72
    low, roofs = PLATE - 0.12, {}
    for s, way in ((S, -1), (N, 1)):
        z = mid + way * out
        a, b = vec(ends[0], low, z), vec(ends[1], low, z)
        c, d = vec(ends[1], RIDGE, mid), vec(ends[0], RIDGE, mid)
        roofs[way] = wood.slope(a, b, c, d, sag=0.13, seed=31 + way, base=vec(1.0, 0.98, 0.95))
        wood.rafters(a, b, d - a, 0.85, 0.62)
    wood.seated_ridge(Side((0, 0, 0), (0, 0, 1), (1, 0, 0)), mid, roofs, ends, RIDGE_TILES)
    k.solid(Frame(), (WAREHOUSE - 0.1, TOWER + 0.1), (SOUTH - JETTY, NORTH + JETTY), (STONE_TOP - 0.1, PLATE))
    k.solid(Frame(), (WAREHOUSE - 0.1, TOWER + 0.1), (mid - 1.4, mid + 1.4), (PLATE, RIDGE - 1.2))
    # The gable against the warehouse stands on its wall and keeps a fire from going over.
    g = Side((WAREHOUSE - 0.75, 0, 0), (0, 0, 1), (1, 0, 0))
    reach = (NORTH - SOUTH) / 2 + JETTY + 0.16
    peak = lambda z: RIDGE + 0.45 - (RIDGE - low) / out * abs(z - mid)
    for way in (1, -1):
        s = Side((WAREHOUSE - 0.45 + 0.27 * way, 0, 0), (0, 0, 1), (way, 0, 0))
        zs = np.linspace(mid - reach, mid + reach, 13)
        for a, b in zip(zs, zs[1:]):
            k.wall.brush, k.wall.shift = WALL * 0.95, np.zeros(2)
            k.wall.face([s.at(a, 11.5), s.at(b, 11.5), s.at(b, peak(b)), s.at(a, peak(a))], s.out, [(a, -11.5), (b, -11.5), (b, -peak(b)), (a, -peak(a))])
    for z, way in ((mid - reach, -1), (mid + reach, 1)):
        k.wall.quad((WAREHOUSE - 0.72, 11.5, z), (WAREHOUSE - 0.18, 11.5, z), (WAREHOUSE - 0.18, peak(z), z), (WAREHOUSE - 0.72, peak(z), z), normal=vec(0, 0, way))
    zs = spread(mid - reach - 0.06, mid + reach + 0.06, 0.8)
    for a, b in zip(zs, zs[1:]):
        k.beam((WAREHOUSE - 0.45, peak(a) + 0.05, a + 0.01), (WAREHOUSE - 0.45, peak(b) + 0.05, b - 0.01), 0.72, 0.14, CUT * 0.6, chip=0.02, m=k.cut, ends=True)
    # Two hearths.
    wood.chimney(-14.6, mid + 0.35, RIDGE - 0.7, RIDGE + 1.75, base=CUT * 1.15)
    wood.chimney(3.4, mid - 0.3, RIDGE - 0.7, RIDGE + 1.55, base=CUT * 1.05, pots=2)


# The tower: the part beside the bridge is stone to the eaves, and the part against the toll-house
# has a storey of oak on top. Under both is an open hall, on two thick walls.
T_Z = (-6.5, 5.8)
T_SPLIT = 14.2
HALL = (-3.2, 3.45)
PASSAGE = 14.8
HEAD = 3.75
STONE_EAVE = 18.9
OAK_FOOT, OAK_EAVE = 11.7, 15.5


def tower(k, mason, wood):
    r, f = k.r, Frame()
    walls = ((T_Z[0], HALL[0]), (HALL[1], T_Z[1]))
    south = Side((0, 0, T_Z[0]), (1, 0, 0), (0, 0, -1))
    north = Side((0, 0, T_Z[1]), (1, 0, 0), (0, 0, 1))
    west = Side((TOWER, 0, 0), (0, 0, 1), (-1, 0, 0))
    east = Side((TOLL + 0.4, 0, 0), (0, 0, 1), (1, 0, 0))
    for z in walls:
        k.solid(f, (TOWER, PASSAGE), z, (-0.1, HEAD))
    k.solid(f, (TOWER, TOLL + 0.4), T_Z, (HEAD, STONE_EAVE))
    foot = (-0.1, 0.42)
    # Outer faces, with the low arch of the passage at the toll-house and a few narrow windows.
    pass_arch = Arch((PASSAGE + TOLL) / 2, 2.55, (TOLL - PASSAGE) / 2, 1.0)
    hall_arch = Arch(sum(HALL) / 2, 2.35, (HALL[1] - HALL[0]) / 2, 0.85)
    slits = {
        "s": [(10.7, 16.5, 0.62, 0.95), (11.2, 8.0, 0.34, 1.05), (9.9, 12.6, 0.34, 0.95), (12.6, 14.3, 0.62, 0.95), (17.4, 5.2, 0.62, 0.9), (17.2, 8.5, 0.95, 1.2)],
        "n": [(12.3, 16.6, 0.62, 0.95), (11.0, 6.3, 0.62, 0.95), (12.7, 10.2, 0.34, 1.05), (10.2, 14.2, 0.62, 0.95), (17.3, 5.6, 0.62, 0.9), (16.4, 8.8, 0.34, 1.0), (18.6, 8.8, 0.34, 1.0)],
        "w": [(-5.0, 6.7, 0.34, 1.05), (2.9, 7.6, 0.62, 0.95), (3.9, 12.4, 0.34, 0.95), (-5.6, 13.2, 0.34, 0.9)],
    }
    for s, key, seed in ((south, "s", 41), (north, "n", 43)):
        holes = [(u - w / 2, u + w / 2, y, y + h) for u, y, w, h in slits[key]]
        blocked = [] if key == "n" else [(10.35, 12.95, -0.1, 3.0)]
        mason.wall(k.wall, s, (TOWER, PASSAGE), (-0.1, OAK_FOOT), [*holes, *blocked], base=WALL * 0.98, top=OAK_FOOT + 1, foot=0, seed=seed, drips=[(TOWER, PASSAGE, 4.5)])
        mason.over_arch(k.wall, s, pass_arch, OAK_FOOT, 0.30, base=WALL * 0.98, seed=seed, n=14) if False else None
        above(k, mason, s, pass_arch, (PASSAGE, TOLL + 0.4), OAK_FOOT, [h for h in holes if h[0] > PASSAGE], seed)
        mason.wall(k.wall, s, (TOWER, T_SPLIT), (OAK_FOOT, STONE_EAVE), holes, base=WALL * 0.98, top=STONE_EAVE, seed=seed)
        mason.ring(s, pass_arch, (0.0, 0.46), (-0.5, 0.05), 17, CUT * 0.95)
        for u, y, w, h in slits[key]:
            mason.slit(s, u, y, w, h, CUT * 0.98)
            if w > 0.5:
                bars(k, s, u, y, w, h)
        mason.quoins(s, TOWER, (0.0, STONE_EAVE - 0.3), 1, CUT * 0.98)
        mason.quoins(s, PASSAGE, (0.0, 2.55), -1, CUT * 0.86)
        mason.ledge(s, (TOWER - 0.10, T_SPLIT + 0.1), STONE_EAVE - 0.22, 0.22, 0.14, CUT * 0.86)
        mason.ledge(s, (TOWER - 0.06, TOLL + 0.3), 4.55, 0.16, 0.09, CUT * 0.84)
    # The side towards the arch. The bridge hides the middle of it.
    holes = [(u - w / 2, u + w / 2, y, y + h) for u, y, w, h in slits["w"]]
    mason.wall(k.wall, west, (T_Z[0], HALL[0]), (-0.1, 3.75), base=WALL * 0.92, foot=0, seed=45)
    mason.wall(k.wall, west, (HALL[1], T_Z[1]), (-0.1, 3.75), base=WALL * 0.92, foot=0, seed=45)
    above(k, mason, west, hall_arch, HALL, 3.75, [], 45)
    mason.wall(k.wall, west, T_Z, (3.75, STONE_EAVE), holes, base=WALL * 0.92, top=STONE_EAVE, seed=45)
    mason.ring(west, hall_arch, (0.0, 0.42), (-0.6, 0.04), 21, CUT * 0.95)
    for u, y, w, h in slits["w"]:
        mason.slit(west, u, y, w, h, CUT * 0.95)
        if w > 0.5:
            bars(k, west, u, y, w, h)
    mason.quoins(west, T_Z[0], (0.0, STONE_EAVE - 0.3), 1, CUT * 0.96, long=(0.32, 0.55))
    mason.quoins(west, T_Z[1], (0.0, STONE_EAVE - 0.3), -1, CUT * 0.96, long=(0.32, 0.55))
    mason.ledge(west, (T_Z[0] - 0.1, T_Z[1] + 0.1), STONE_EAVE - 0.22, 0.22, 0.14, CUT * 0.86)
    # The upper part of the stone half looks over the roof of the other.
    inner = Side((T_SPLIT, 0, 0), (0, 0, 1), (1, 0, 0))
    mason.wall(k.wall, inner, T_Z, (OAK_FOOT, STONE_EAVE), base=WALL * 0.95, top=STONE_EAVE, seed=46)
    mason.wall(k.wall, east, T_Z, (8.5, OAK_FOOT + 0.2), base=WALL * 0.95, top=OAK_FOOT, seed=47)
    hall(k, mason, wood, walls)
    water_door(k, mason, south)
    # The storey of oak, out over the street on three sides.
    out = 0.62
    for s, u, key in ((south, (T_SPLIT - 0.1, TOLL + 0.9), "s"), (north, (T_SPLIT - 0.1, TOLL + 0.9), "n")):
        wood.jetty(s, (u[0], TOLL + 0.38), OAK_FOOT, out, 0.95, base=OLD * 0.9, drop=1.05)
        face = s.moved(out)
        windows = [(16.5, 13.0, 1.15, 1.25, "half"), (19.3, 13.1, 0.72, 0.9, "lattice")] if key == "s" else [(17.6, 13.0, 1.3, 1.25, "open")]
        wood.framed(face, u, (OAK_FOOT + 0.24, OAK_EAVE), windows, 0.92, mid=12.85, braces=[(u[0] + 0.3, 12.95, u[0] + 1.3, 15.2), (u[1] - 0.3, 12.95, u[1] - 1.1, 15.2)], seed=51 if key == "s" else 53, lime=LIME * 0.95)
    side = Side((TOLL + 0.9, 0, 0), (0, 0, 1), (1, 0, 0))
    wood.framed(side, (T_Z[0] - out, T_Z[1] + out), (OAK_FOOT + 0.24, OAK_EAVE), [(-3.0, 13.0, 0.8, 0.95, "lattice"), (2.6, 13.0, 0.8, 0.95, "lattice")], 1.1, mid=12.85, seed=55, lime=LIME * 0.95)
    for x, z in ((T_SPLIT - 0.1, T_Z[0] - out), (T_SPLIT - 0.1, T_Z[1] + out)):
        w = Side((x, 0, 0), (0, 0, 1), (-1, 0, 0))
        u = tuple(sorted((z, z + (out if z < 0 else -out))))
        wood.framed(w, u, (OAK_FOOT + 0.24, OAK_EAVE), (), 1.0, seed=57)
    # Its roof leans on the stone half. The stone half has a small hipped one of its own.
    e = 0.62
    x0, x1, z0, z1 = T_SPLIT - 0.15, TOLL + 0.9 + e, T_Z[0] - out - e, T_Z[1] + out + e
    rise = 3.0
    top = OAK_EAVE - 0.1 + rise
    hip = 3.4
    a, b, c, d = vec(x0, OAK_EAVE - 0.1, z0), vec(x1, OAK_EAVE - 0.1, z0), vec(x1, OAK_EAVE - 0.1, z1), vec(x0, OAK_EAVE - 0.1, z1)
    p, q = vec(x0, top, z0 + hip), vec(x0, top, z1 - hip)
    slopes = [wood.slope(b, c, q, p, sag=0.08, seed=61), wood.slope(a, b, p, p, sag=0.05, seed=62), wood.slope(c, d, q, q, sag=0.05, seed=63)]
    wood.rafters(a, b, p - (a + b) / 2, 0.8, 0.55)
    wood.rafters(c, d, q - (c + d) / 2, 0.8, 0.55)
    wood.ridge(b, p, roofs=slopes)
    wood.ridge(c, q, roofs=slopes)
    hipped(k, wood, (TOWER - 0.6, T_SPLIT + 0.55), (T_Z[0] - 0.6, T_Z[1] + 0.6), STONE_EAVE, 2.9, 64)
    wood.chimney(T_SPLIT - 0.4, T_Z[1] - 2.0, STONE_EAVE + 0.6, STONE_EAVE + 4.1, base=CUT * 1.1, pots=2)


def bars(k, s, u, y, w, h):
    for i in range(1, 4):
        x = u - w / 2 + w * i / 4
        k.beam(s.at(x, y, -0.12), s.at(x, y + h, -0.12), 0.028, 0.028, (1.3, 1.2, 1.1), up=s.out, chip=0, m=k.iron, ends=False)
    for j in range(1, 4):
        k.beam(s.at(u - w / 2, y + h * j / 4, -0.12), s.at(u + w / 2, y + h * j / 4, -0.12), 0.024, 0.024, (1.3, 1.2, 1.1), chip=0, m=k.iron, ends=False)


def above(k, mason, s, arch, u, top, holes, seed):
    """The wall over a low arch: columns that follow it, and square work from there up."""
    level = arch.y + arch.b + 0.55
    m = k.wall
    mason.over_arch(m, s, arch, level, 0.22, base=WALL * 0.95, n=16, seed=seed)
    for a, b in ((u[0], arch.at(pi, 0.22)[0]), (arch.at(0, 0.22)[0], u[1])):
        if b - a > 0.02:
            mason.wall(m, s, (a, b), (arch.y - 0.1, level), base=WALL * 0.95, seed=seed)
    if top - level > 0.02:
        mason.wall(m, s, u, (level, top), holes, base=WALL * 0.98, top=top + 1, seed=seed)


def hall(k, mason, wood, walls):
    """Under the tower: where the toll is taken, and where people go through along the house."""
    f = Frame()
    for (z0, z1), way in zip(walls, (1, -1)):
        inner = Side((0, 0, z1 if way == 1 else z0), (1, 0, 0), (0, 0, way))
        mason.wall(k.wall, inner, (TOWER, PASSAGE), (-0.1, HEAD), base=WALL * 0.7, foot=0, seed=71)
        end = Side((PASSAGE, 0, 0), (0, 0, 1), (1, 0, 0))
        mason.wall(k.wall, end, (z0, z1), (-0.1, HEAD), base=WALL * 0.72, foot=0, seed=72)
        # The passage goes under the wall in a low vault.
        arch = Arch((PASSAGE + TOLL) / 2, 2.55, (TOLL - PASSAGE) / 2, 1.0)
        s = Side((0, 0, z0), (1, 0, 0), (0, 0, 1))
        mason.barrel(k.wall, s, arch, (0.0, z1 - z0), 14, 0.03, base=WALL * 0.62)
        over = Side((0, 0, z1 if way == 1 else z0), (1, 0, 0), (0, 0, way))
        above(k, mason, over, arch, (PASSAGE, TOLL + 0.1), HEAD + 0.35, [], 73)
    # Beams and boards. `close_the_hall` in `tally.rs` closes the gap between them and the walls, and
    # gives the wall over the arch to the west its inside.
    k.tint(k.oak, DARK * 0.55, 0.03)
    k.oak.quad(f.at(TOWER, HEAD + 0.02, HALL[0]), f.at(TOLL, HEAD + 0.02, HALL[0]), f.at(TOLL, HEAD + 0.02, HALL[1]), f.at(TOWER, HEAD + 0.02, HALL[1]), normal=-UP)
    for x in np.arange(TOWER + 0.7, TOLL, 1.15):
        k.beam((x, HEAD - 0.11, HALL[0] - 0.1), (x, HEAD - 0.11, HALL[1] + 0.1), 0.2, 0.24, OLD * 0.62, chip=0.02, ends=False, cut=2)
    # A lantern on a chain, and boards with the rates of toll on the wall beside the passage.
    lantern(k, vec(12.0, 2.75, 0.1), HEAD)
    s = Side((0, 0, walls[1][0]), (1, 0, 0), (0, 0, -1))
    k.plain(k.oak, s.frame(12.0, 1.35, 0.02), (-0.75, 0.75), (0, 0.95), (0, 0.05), OLD * 0.8)
    for i in range(3):
        k.plain(k.cloth, s.frame(11.55 + 0.45 * i, 1.45, 0.075), (-0.17, 0.17), (0, 0.3 + 0.12 * (i % 2) + 0.2), (0, 0.004), vec(0.72, 0.66, 0.52), spread=0.12)


def passage(k, mason):
    """The arches of the passage as the hall sees them. They close what is open between the vault and
    the wall over it."""
    keep, k.r = k.r, np.random.default_rng(1259)
    arch = Arch((PASSAGE + TOLL) / 2, 2.55, (TOLL - PASSAGE) / 2, 1.0)
    for z, way in zip(HALL, (1, -1)):
        mason.ring(Side((0, 0, z), (1, 0, 0), (0, 0, way)), arch, (0.0, 0.34), (-0.14, 0.045), 13, CUT * 0.8)
    k.r = keep


def lantern(k, at, top):
    k.pole(at + UP * 0.2, vec(at[0], top, at[2]), 0.012, (1.2, 1.1, 1.0), k.iron, 5, 1.0, ends=False)
    f = Frame(at[0], at[2], 0, at[1])
    k.lathe(k.iron, f, [(0.0, 0.26), (0.13, 0.15), (0.13, 0.13)], 6)
    k.lathe(k.iron, f, [(0.10, -0.15), (0.12, -0.13), (0.0, -0.17)], 6)
    for i in range(6):
        a = pi / 3 * i
        k.beam(at + vec(0.105 * cos(a), -0.14, 0.105 * sin(a)), at + vec(0.118 * cos(a), 0.14, 0.118 * sin(a)), 0.014, 0.014, (1, 1, 1), chip=0, m=k.iron, ends=False)
    k.glow.brush = vec(1, 1, 1)
    k.lathe(k.glow, f, [(0.085, -0.12), (0.10, 0.12)], 6)


def water_door(k, mason, s):
    """The stair that went down to the water when there was any. It is walled up, and a cloth hangs
    over the place."""
    arch = Arch(11.65, 1.95, 1.05, 0.95)
    lap = s.moved(-0.22)
    mason.wall(k.wall, lap, (10.35, 12.95), (-0.1, 3.0), base=WALL * vec(0.84, 0.80, 0.74), foot=0, seed=77, shift=(0.31, 0.17))
    mason.over_arch(k.wall, s, arch, 3.0, 0.2, base=WALL * 0.95, n=12, seed=41)
    mason.wall(k.wall, s, (10.35, arch.u - arch.a - 0.2), (-0.1, 3.0), base=WALL * 0.95, foot=0, seed=41)
    mason.wall(k.wall, s, (arch.u + arch.a + 0.2, 12.95), (-0.1, 3.0), base=WALL * 0.95, foot=0, seed=41)
    mason.ring(s, arch, (0.0, 0.36), (-0.25, 0.05), 13, CUT * 0.92, legs=1.95)
    # A cloth on poles that lean out of the wall, over the heads of the people.
    awning(k, s, 8.9, 14.0, 4.25, 2.72, 1.9)


def awning(k, s, u0, u1, top, low, out, base=RED, foot=3.0):
    for u in (u0 + 0.1, (u0 + u1) / 2, u1 - 0.1):
        k.pole(s.at(u, foot, 0.02), s.at(u, low - 0.06, out - 0.04), 0.035, OLD, n=6)
    k.pole(s.at(u0 - 0.15, low, out), s.at(u1 + 0.15, low, out), 0.04, OLD, n=6)
    us, ts = np.linspace(u0, u1, 11), np.linspace(0, 1, 6)
    grid = np.array([[s.at(u, top + (low + 0.03 - top) * t - 0.16 * sin(pi * t) * (0.6 + 0.4 * sin(i * 1.9)) - (0.05 * abs(sin(i * 1.57)) if t == 1 else 0), 0.03 + (out - 0.02) * t) for t in ts] for i, u in enumerate(us)])
    for way in (1, -1):
        k.cloth.brush, k.cloth.shift = base * (1.0 if way == 1 else 0.55), np.zeros(2)
        for i in range(len(us) - 1):
            for j in range(len(ts) - 1):
                q = [grid[i, j], grid[i + 1, j], grid[i + 1, j + 1], grid[i, j + 1]]
                up = np.cross(q[1] - q[0], q[3] - q[0])
                up = up if up[1] > 0 else -up
                tone = 0.85 + 0.25 * sin(i * 2.1) * 0.5
                k.cloth.face([p + UP * 0.006 * way for p in q], up * way, [(us[i], ts[j]), (us[i + 1], ts[j]), (us[i + 1], ts[j + 1]), (us[i], ts[j + 1])], tones=[tone] * 4)


def hipped(k, wood, x, z, eave, rise, seed):
    a, b, c, d = vec(x[0], eave, z[0]), vec(x[1], eave, z[0]), vec(x[1], eave, z[1]), vec(x[0], eave, z[1])
    m, h = sum(x) / 2, (x[1] - x[0]) / 2 * 1.02
    p, q = vec(m, eave + rise, z[0] + h), vec(m, eave + rise, z[1] - h)
    first = wood.slope(a, b, p, p, sag=0.03, seed=seed)
    roofs = {1: wood.slope(b, c, q, p, sag=0.07, seed=seed + 1)}
    last = wood.slope(c, d, q, q, sag=0.03, seed=seed + 2)
    roofs[-1] = wood.slope(d, a, p, q, sag=0.07, seed=seed + 3)
    wood.seated_ridge(Side((0, 0, 0), (1, 0, 0), (0, 0, 1)), m, roofs, (p[2], q[2]), RIDGE_TILES)
    for e, t in ((a, p), (b, p), (c, q), (d, q)):
        wood.ridge(e, t, roofs=[first, last, *roofs.values()])
    wood.rafters(a, b, p - (a + b) / 2, 0.6, 0.6)
    wood.rafters(d, c, q - (d + c) / 2, 0.6, 0.6)
    wood.rafters(a, d, (p + q) / 2 - (a + d) / 2, 0.6, 0.6)


def lofts(k, mason, wood):
    """What the warehouse has hung on its face over the arcade: two galleries, a closed bay and a
    house for the hoist that goes up through the eaves. All of it is over the heads of the people."""
    r = k.r
    s = Side((WAREHOUSE, 0, 0), (0, 0, 1), (1, 0, 0))
    lower, upper, eave = 4.75, 7.95, 11.05
    a, b = -23.6, -5.0
    # Floors on brackets.
    for y, out, step, drop in ((lower, 1.45, 1.55, 0.8), (upper, 1.75, 1.3, 1.0)):
        wood.jetty(s, (a, b), y, out, step, base=OLD, high=0.24, drop=drop, plank=False)
        wood.rail(s, (a - 0.05, b + 0.05), y + 0.12, 0.26, 0.14, OLD, out)
        for q in range(7):
            d0, d1 = out * q / 7, out * (q + 1) / 7
            k.plain(k.oak, s.frame(0, y + 0.24, 0), (a, b), (0, 0.05), (d0 + 0.005, d1 - 0.005), OLD * 0.9, skip="lr", grain=0)
        k.solid(Frame(), (WAREHOUSE - 0.1, WAREHOUSE + out), (a, b), (y, y + 0.3))
    posts = np.linspace(a + 0.12, b - 0.12, 9)
    for i, u in enumerate(posts):
        wood.stud(s, u, (lower + 0.28, upper + 0.02), 0.17, 0.17, OLD, 1.36)
        if u < -15.4 or u > -9.2:
            wood.stud(s, u, (upper + 0.28, eave - 0.1), 0.17, 0.17, OLD, 1.62)
        for way in (-1, 1):
            if a < u + way * 0.7 < b:
                wood.brace(s, (u + way * 0.06, upper - 0.75), (u + way * 0.62, upper - 0.02), 0.11, 0.11, OLD, 1.36)
    wood.balustrade(s.moved(1.40), (a, b), lower + 0.28, 0.98, OLD * 0.95, 0.27)
    # Cloths for whoever trades under it, out beyond the hood of the arcade, and a lantern of iron.
    awning(k, s.moved(1.5), -22.6, -18.4, lower + 0.05, 3.05, 1.7, RED * vec(0.9, 0.8, 0.8))
    awning(k, s.moved(1.5), -11.4, -6.6, lower + 0.05, 2.95, 1.9)
    k.beam(s.at(-5.3, 4.62, 1.4), s.at(-5.3, 4.62, 2.65), 0.05, 0.05, (1.2, 1.1, 1.0), chip=0, m=k.iron)
    lantern(k, s.at(-5.3, 4.05, 2.55), 4.62)
    # The upper gallery: boards towards the square, then the hoist, and a closed bay next to the bridge.
    house = (-15.3, -9.6)
    wood.balustrade(s.moved(1.66), (a, house[0]), upper + 0.28, 1.05, OLD, 0.31, boards=True)
    wood.rail(s, (a, house[0]), eave - 0.1, 0.2, 0.18, OLD, 1.62)
    wood.framed(s.moved(1.78), (house[1], b), (upper + 0.24, eave), [(-7.3, upper + 1.25, 1.5, 1.2, "half")], 0.95, mid=upper + 1.12, braces=[(house[1] + 0.25, upper + 0.4, house[1] + 1.2, upper + 1.05)], seed=81)
    end = Side((WAREHOUSE, 0, b), (1, 0, 0), (0, 0, 1))
    wood.framed(end, (0, 1.78), (upper + 0.24, eave), (), 0.9, mid=upper + 1.12, seed=82)
    front = Side((WAREHOUSE, 0, a), (1, 0, 0), (0, 0, -1))
    wood.stud(front, 0.1, (lower, eave), 0.16, 0.16, OLD, 0.0)
    # Doors and light spots behind the galleries.
    for u, y, w, h in ((-21.5, lower + 0.3, 1.0, 1.9), (-17.0, lower + 0.3, 1.0, 1.9), (-8.0, lower + 0.3, 1.0, 1.9), (-20.0, upper + 0.3, 1.0, 1.9)):
        k.plain(k.oak, s.frame(u, y, 0.02), (-w / 2, w / 2), (0, h), (0, 0.05), OLD * 0.7)
        for e in (-w / 2 - 0.08, w / 2 + 0.08):
            wood.stud(s, u + e, (y, y + h + 0.1), 0.16, 0.14, OLD * 0.9, 0.04)
        wood.rail(s, (u - w / 2 - 0.2, u + w / 2 + 0.2), y + h + 0.08, 0.16, 0.14, OLD * 0.9, 0.05)
    # The sloping roof over the galleries.
    for u in ((a - 0.3, house[0] - 0.1), (house[1] + 0.1, b + 0.35)):
        p, q = s.at(u[0], eave - 0.02, 2.35), s.at(u[1], eave - 0.02, 2.35)
        wood.slope(p, q, s.at(u[1], eave + 1.25, 0.0), s.at(u[0], eave + 1.25, 0.0), sag=0.05, seed=83, verge="lr")
        wood.rafters(p, q, vec(-2.35, 1.27, 0), 0.7, 0.55)
    hoist(k, mason, wood, s, house, upper, 14.6)


# The side of the warehouse towards the square, and the windows that the game puts in it: (u, y).
GABLE_Z = -25.5
CORNERS = (-61.0, WAREHOUSE)
PANES = [(-52.44, 2.05), (-44.33, 2.05), (-35.93, 2.05), (-52.36, 5.2), (-35.5, 5.2), (-27.3, 5.2), (-52.34, 8.35), (-44.49, 8.35), (-35.54, 8.35), (-27.45, 8.35), (-44.28, 11.5), (-35.64, 11.5)]


def gable(square, k):
    """What the long side to the square has on its bare wall: strips of cut stone, a gate, hatches one
    over the other under a beam, frames round the windows and the irons that hold the floors. People
    stand along it, so what is lower than 2.5 m lies within 16 cm of the wall.

    The gate and its roof stand at the height of the `square`. All else counts from the floor of the
    warehouse, in `k`: its strips go down to the street behind, which lies 1.2 m lower there."""
    r = np.random.default_rng(1277)
    keep, square.r, k.r = square.r, r, r
    wood = Carpenter(square, Mason(square))
    mason = Mason(k)
    s = Side((0, 0, GABLE_Z), (1, 0, 0), (0, 0, -1))
    f = s.frame()
    c = -31.5
    tone = CUT * 0.62
    stone = lambda x, y, d, base=tone: k.plain(k.cut, f, x, y, (-0.02, d), base * r.uniform(0.82, 1.12), skip="b", spread=0.08)
    # Strips that carry the wall, stone by stone, between the windows.
    for u in (-59.9, -48.4, -40.0, -23.4):
        y = -1.35
        while y < 12.6:
            h = min(r.uniform(0.5, 0.72), 12.7 - y)
            w = (0.62 if len(k.cut.i) % 4 else 0.54) + r.uniform(-0.05, 0.05)
            stone((u - w, u + w), (y + 0.005, y + h - 0.005), 0.13 + r.uniform(-0.012, 0.012))
            y += h
        stone((u - 0.72, u + 0.72), (12.7, 12.98), 0.24, tone * 0.9)
    # Two strings of stone along the floors.
    for y, high, deep in ((3.72, 0.19, 0.13), (10.02, 0.17, 0.11)):
        x = CORNERS[0] + 0.1
        while x < CORNERS[1] - 0.2:
            to = min(x + r.uniform(1.2, 2.1), CORNERS[1] - 0.1)
            # The arch of the gate comes up through the lower one where the square lies higher.
            if y < 5 and x < c + 2.2 and to > c - 2.2:
                if x < c - 2.2 - 0.3:
                    to = c - 2.2
                else:
                    x = c + 2.2
                    continue
            stone((x + 0.004, to - 0.004), (y, y + high), deep + r.uniform(-0.01, 0.01), tone * 0.88)
            x = to
    for u, y in PANES:
        w, h = (0.39, 0.51) if y < 3 else (0.5, 0.675)
        stone((u - w - 0.26, u + w + 0.26), (y + h, y + h + 0.27), 0.10)
        stone((u - w - 0.2, u + w + 0.2), (y - h - 0.17, y - h), 0.14, tone * 0.9)
        for way in (-1, 1):
            for i in range(3):
                x = sorted((u + way * w, u + way * (w + (0.24 if i % 2 else 0.15))))
                stone(x, (y - h + 2 * h * i / 3 + 0.004, y - h + 2 * h * (i + 1) / 3 - 0.004), 0.07)
    # The gate, with a roof of tiles over it, and the hatches.
    gate(square, Mason(square), s, c, r, (1.45, 1.75, 1.35), tone)
    for x in (c - 2.0, c + 2.0):
        wood.knee(s, x, 4.12, 1.0, 0.72, OLD * 0.8)
    wood.rail(s, (c - 2.2, c + 2.2), 4.2, 0.16, 0.16, OLD * 0.8, 1.02)
    wood.slope(s.at(c - 2.4, 4.24, 1.3), s.at(c + 2.4, 4.24, 1.3), s.at(c + 2.4, 5.0, 0.0), s.at(c - 2.4, 5.0, 0.0), sag=0.03, seed=91, verge="lr")
    for y, h, shut in ((6.05, 1.6, True), (8.35, 1.38, False)):
        k.plain(k.dark, f, (c - 0.8, c + 0.8), (y, y + h), (0.0, 0.012), (0.25, 0.22, 0.19), skip="lrdub")
        for way in (-1, 1):
            leaf = f.on(c + way * 0.8, y, 0.02, turn=0 if shut else way * 128)
            for i in range(3):
                x = sorted((-way * 0.265 * i, -way * (0.265 * (i + 1) - 0.008)))
                k.plain(k.oak, leaf, x, (0.02, h - 0.02), (0.0, 0.045), OLD * 0.62, spread=0.2, skip="du")
            for t in (0.16, 0.78):
                k.plain(k.oak, leaf, sorted((0.0, -way * 0.77)), (h * t, h * t + 0.13), (0.045, 0.08), OLD * 0.5, skip="b", grain=0)
            for i in range(4):
                x = sorted((c + way * 0.82, c + way * (1.2 if i % 2 else 1.08)))
                stone(x, (y + h * i / 4 + 0.004, y + h * (i + 1) / 4 - 0.004), 0.09)
        stone((c - 1.28, c + 1.28), (y + h, y + h + 0.3), 0.12)
        stone((c - 1.15, c + 1.15), (y - 0.2, y), 0.2, tone * 0.9)
    k.beam(s.at(c, 11.55, -0.3), s.at(c, 11.75, 1.95), 0.24, 0.28, OLD * 0.8, chip=0.02)
    k.beam(s.at(c, 10.45, 0.02), s.at(c, 11.6, 1.2), 0.16, 0.18, OLD * 0.75, chip=0.015)
    k.pulley(s.frame(c, 11.6, 1.75), 0.15, OLD * 0.7)
    k.rope([s.at(c, 11.45, 1.75), s.at(c + 0.5, 6.5, 0.16)], 0.02, slack=0.35, parts=6)
    # A small arched light in the gable itself, shut, with a slit on either side.
    top = -40.0
    stone((top - 0.95, top + 0.95), (13.2, 13.42), 0.16, tone * 0.9)
    mason.ring(s, Arch(top, 14.4, 0.62, 0.6), (0.0, 0.26), (0.0, 0.1), 9, tone, legs=0.98)
    k.plain(k.oak, f, (top - 0.62, top + 0.62), (13.42, 14.9), (0, 0.03), OLD * 0.5, skip="b")
    for u in (top - 6.0, top + 6.0):
        k.plain(k.dark, f, (u - 0.12, u + 0.12), (13.3, 14.2), (0, 0.012), (0.2, 0.18, 0.16), skip="lrdub")
        for x in ((u - 0.3, u - 0.12), (u + 0.12, u + 0.3)):
            stone(x, (13.2, 14.3), 0.06)
    # Crossed irons at the ends of the beams inside.
    for y in (6.55, 9.72):
        for u in (-56.2, -46.4, -37.9, -29.3, -21.4):
            for way in (-1, 1):
                a, b = s.at(u - 0.15, y - 0.24 * way, 0.035), s.at(u + 0.15, y + 0.24 * way, 0.035)
                k.beam(a, b, 0.045, 0.03, (2.2, 1.5, 1.1), up=s.out, chip=0, m=k.iron, ends=False)
    square.r = keep


def gate(k, mason, s, u, r, size=(1.05, 1.55, 1.02), base=CUT):
    """The gate of a warehouse, shut, under a round arch of cut stone. `size` is half its breadth, where
    the arch begins and how much it rises. It stands out 13 cm."""
    a, foot, rise = size
    mason.ring(s, Arch(u, foot, a, rise), (0.0, 0.29 * a / 1.05), (0.0, 0.12), 11, base, legs=foot)
    tone = vec(1.55, 1.42, 1.24) * r.uniform(0.4, 0.6)
    edge = np.linspace(-a, a, 10)
    high = lambda x: foot + rise * max(0.0, 1 - (x / a) ** 2) ** 0.5
    for x0, x1 in zip(edge, edge[1:]):
        k.tint(k.oak, tone, 0.2)
        ring = [(x0 + 0.006, 0.03), (x1 - 0.006, 0.03), (x1 - 0.006, high(x1)), ((x0 + x1) / 2, high((x0 + x1) / 2)), (x0 + 0.006, high(x0))]
        k.oak.face([s.at(u + x, y, 0.035) for x, y in ring], s.out, [(x, -y) for x, y in ring])
    f = s.frame(u, 0, 0)
    k.plain(k.dark, f, (-0.012, 0.012), (0.03, foot + rise * 0.98), (0.0, 0.04), (0.05, 0.045, 0.04), skip="b")
    for way in (-1, 1):
        for y in (0.42, foot - 0.05):
            k.plain(k.oak, f, sorted((way * 0.06, way * (a - 0.05))), (y, y + 0.17), (0.03, 0.075), tone * 0.85, skip="b", grain=0)
            k.plain(k.iron, f, sorted((way * a * 0.25, way * (a - 0.02))), (y + 0.22, y + 0.275), (0.03, 0.05), (1.0, 0.85, 0.75), skip="b", grain=0)


def hoist(k, mason, wood, s, u, foot, eave):
    out = 2.05
    face = s.moved(out)
    mid = sum(u) / 2
    door = (mid, 12.35, 1.5, 1.95, "bare")
    wood.jetty(s, u, foot, out, 1.0, base=OLD, high=0.24, drop=1.15, knees=False)
    for e in (u[0] + 0.12, mid, u[1] - 0.12):
        wood.knee(s, e, foot, out * 0.95, 1.9, OLD, 0.2)
    wood.framed(face, u, (foot + 0.24, 11.6), [(mid - 1.4, foot + 1.35, 1.05, 1.25, "lattice"), (mid + 1.4, foot + 1.35, 1.05, 1.25, "half")], 0.9, mid=foot + 1.2, seed=85)
    top = face.moved(0.30)
    wood.rail(face, u, 11.72, 0.26, 0.5, OLD, 0.1)
    wood.framed(top, u, (11.8, eave), [door], 0.9, seed=86, braces=[(u[0] + 0.25, 12.0, u[0] + 1.25, eave - 0.2), (u[1] - 0.25, 12.0, u[1] - 1.25, eave - 0.2)])
    # The gable over it.
    peak = eave + 2.35
    half = (u[1] - u[0]) / 2
    k.plaster.brush, k.plaster.shift = LIME * 0.9, vec(0.4, 0.2)
    k.plaster.face([top.at(u[0], eave, -0.05), top.at(u[1], eave, -0.05), top.at(mid, peak, -0.05)], s.out, [(u[0], -eave), (u[1], -eave), (mid, -peak)])
    wood.stud(top, mid, (eave, peak - 0.15), 0.16, 0.16, OLD)
    roofs = {}
    for way in (-1, 1):
        wood.brace(top, (mid + way * half * 0.96, eave + 0.05), (mid, peak - 0.06), 0.2, 0.16, OLD, 0.02)
        wood.brace(top, (mid + way * half * 0.5, eave), (mid + way * 0.1, eave + 1.1), 0.13, 0.12, OLD, 0.0)
        e = u[0] - 0.55 if way == -1 else u[1] + 0.55
        low = eave - 0.42
        p, q = s.at(e, low, out + 1.0), s.at(e, low, -4.5)
        roofs[way] = wood.slope(p, q, s.at(mid, peak + 0.12, -4.5), s.at(mid, peak + 0.12, out + 1.0), sag=0.04, seed=87 + way, verge="l")
        wood.brace(top.moved(0.62), (e, low - 0.12), (mid, peak - 0.02), 0.22, 0.06, OLD * 0.9)
    wood.seated_ridge(s, mid, roofs, (out + 1.0, -4.5), RIDGE_TILES)
    for way, e in ((-1, u[0]), (1, u[1])):
        side = Side(s.at(e, 0, 0), s.out, s.along * way)
        wood.framed(side, (-0.2, out), (foot + 0.24, 11.7), (), 1.0, mid=foot + 1.2, seed=88)
        wood.framed(side, (-3.6, out + 0.30), (11.7, eave), (), 1.0, seed=89)
    k.solid(Frame(), (WAREHOUSE - 0.1, WAREHOUSE + out + 0.3), u, (foot, eave))
    # The arm, with a brace, a wheel, and a bale on its way up.
    arm, reach = 14.75, 5.7
    k.beam(s.at(mid, arm - 0.02, -1.0), s.at(mid, arm + 0.10, reach), 0.24, 0.30, OAK * 0.9, chip=0.025, cut=1.5)
    k.beam(s.at(mid, 13.0, out + 0.3), s.at(mid, arm - 0.1, reach * 0.66), 0.17, 0.19, OAK * 0.85, chip=0.016)
    tip = s.frame(mid, arm - 0.12, reach - 0.35)
    k.pulley(tip, 0.2, OLD * 0.8)
    low = 8.0
    k.rope([tip.at(0, -0.25, 0), s.at(mid, low + 1.25, reach - 0.35)], 0.024)
    k.rope([tip.at(0, -0.1, -0.16), s.at(mid, 12.9, out + 0.1)], 0.02, slack=0.12)
    bale(k, s.frame(mid, low + 0.2, reach - 0.35), (0.72, 0.70, 0.60), (0.42, 0.30, 0.19))


def bale(k, f, size, base=(0.62, 0.52, 0.38), hang=True):
    """A bundle in sacking with cords round it."""
    from kit import noise

    w, h, d = size
    k.tint(k.sack, base, 0.08)
    n, m = 14, 8
    grid = {}
    for i in range(m + 1):
        t = i / m
        y = h * (0.5 - 0.5 * cos(pi * t))
        fat = sin(pi * min(max(t, 0.02), 0.98)) ** 0.42
        for j in range(n + 1):
            a = 2 * pi * (j % n) / n
            c, s_ = cos(a), sin(a)
            box = max(abs(c), abs(s_)) ** -0.62
            bump = 1 + 0.07 * float(noise([(c * 1.6 + w, t * 3, s_ * 1.6)], 9)[0])
            grid[i, j] = f.at(w / 2 * c * box * fat * bump, y, d / 2 * s_ * box * fat * bump)
    for i in range(m):
        for j in range(n):
            q = [grid[i, j], grid[i, j + 1], grid[i + 1, j + 1], grid[i + 1, j]]
            mid = sum(q) / 4
            k.sack.face(q, mid - f.at(0, h / 2, 0), [(j * 0.2, -i * 0.15), (j * 0.2 + 0.2, -i * 0.15), (j * 0.2 + 0.2, -i * 0.15 - 0.15), (j * 0.2, -i * 0.15 - 0.15)], [p - f.at(0, h / 2, 0) for p in q])
    if hang:
        knot = f.at(0, h + 0.55, 0)
        for j in range(0, n, 2):
            k.rope([knot, *(grid[i, j] + unit(grid[i, j] - f.at(0, h / 2, 0)) * 0.015 for i in range(m, -1, -1))], 0.014)
        for i in (3, 5):
            k.rope([grid[i, j] + unit(grid[i, j] - f.at(0, h / 2, 0)) * 0.015 for j in range(n + 1)], 0.014)
        k.rope([knot, knot + UP * 0.8], 0.03)
