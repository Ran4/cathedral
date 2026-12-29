"""Across from the smokehouses of Maren's Green: the store that they have by the Cut, and the house of the bencher who
keeps the books of a cooperage. And by the Ilvane Chapel the gallery of a wick-priest with an infant.

As in `approach.py`, each piece is made once for the house and once for the ground of each city, and then the same for
one who sees it from far away. The city builds the houses as ever.
"""
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.path.append(str(Path(__file__).resolve().parents[1] / "green"))

import far  # noqa: E402
import wares  # noqa: E402
from approach import CANVAS, HEMP, chamber, hook, rail, stops  # noqa: E402
from frame import OLD  # noqa: E402
from kit import UP, Mason, Side, unit, vec  # noqa: E402

# Alder is orange where it is cut, and turns grey.
ALDER, BARK = vec(1.05, 0.72, 0.46), vec(0.30, 0.27, 0.23)
WITHY = vec(0.62, 0.48, 0.31)
LINEN, COVER = vec(0.400, 0.368, 0.300), vec(0.135, 0.165, 0.200)
# The lofts on the long roof of the store: the middle, half the breadth, how far out they stand, their foot, the top of
# their wall, and that of their gable.
LOFTS = (-4.15, 3.55)
HALF, OUT, FOOT, TOP, PEAK = 1.22, 0.60, 3.16, 5.40, 6.55
HATCH = (0.66, 3.74, 5.16)
# The stacks: from where to where along the wall, and how high. They end below the sills of the windows.
STACKS = ((-7.15, -5.55, 1.75), (-5.48, -1.5, 1.38), (2.45, 4.0, 1.30))
DEEP = 0.46


def roof_of(h):
    """Where the lofts meet the old roof: how steep it is, and how far back their eaves and their ridge go."""
    slope = h.rise / (h.deep / 2)
    low = TOP - 0.24 * (PEAK - TOP) / HALF
    return slope, low, (low - h.eave) / slope + 0.12, (PEAK - h.eave) / slope + 0.12


def loft(k, wood, h, c, lading, r):
    """A loft that stands out from the roof over the wall, of grey boards, with an open hatch."""
    from fronts import BEHIND

    s, oak = h.side, OLD * 0.50
    face = Side(s.at(c, 0, OUT), s.along, s.out)
    slope, low, eaves, back = roof_of(h)
    rise = PEAK - TOP
    a, foot, head = HATCH
    # Its floor on knees, and the boards.
    wood.jetty(s, (c - HALF, c + HALF), FOOT - 0.16, OUT, 0.8, base=oak * 0.9, high=0.16, drop=0.24, every=1)
    wood.boards(face, (-HALF, HALF), (FOOT, TOP), [(-a, a, foot, head)], oak)
    n = 8
    for i in range(n):
        x, to = (-HALF + 2 * HALF * e / n for e in (i, i + 1))
        k.tint(k.oak, oak, 0.22)
        up = lambda u: TOP + rise * (1 - abs(u) / HALF)
        q = [(x + 0.005, TOP), (to - 0.005, TOP), (to - 0.005, up(to)), (x + 0.005, up(x))]
        k.oak.face([face.at(u, y, r.uniform(-0.02, 0.0)) for u, y in q], s.out, [(u, -y) for u, y in q])
    wood.rail(face, (-HALF, HALF), TOP, 0.17, 0.12, oak * 1.15, 0.02)
    for u in (-HALF + 0.07, HALF - 0.07, -a - 0.07, a + 0.07):
        wood.stud(face, u, (FOOT if abs(u) > a + 0.1 else foot - 0.1, TOP if abs(u) > a + 0.1 else head + 0.1), 0.14, 0.12, oak * 1.15, 0.02)
    wood.rail(face, (-a - 0.16, a + 0.16), foot - 0.06, 0.13, 0.18, oak * 1.3, 0.03)
    wood.rail(face, (-a - 0.16, a + 0.16), head + 0.06, 0.13, 0.12, oak * 1.3, 0.02)
    # Within it is dark, but not so dark that one does not see the floor.
    k.dark.brush = vec(0.20, 0.17, 0.14)
    k.dark.quad(face.at(-a, foot, -0.52), face.at(a, foot, -0.52), face.at(a, head, -0.52), face.at(-a, head, -0.52), normal=s.out)
    for way in (-1, 1):
        k.tint(k.oak, oak * 0.35, 0.05)
        k.oak.quad(face.at(way * a, foot, -0.52), face.at(way * a, foot, 0.0), face.at(way * a, head, 0.0), face.at(way * a, head, -0.52), normal=-s.along * way)
    for y, way, shade in ((foot, UP, 0.62), (head, -UP, 0.3)):
        k.tint(k.oak, oak * shade, 0.05)
        k.oak.quad(face.at(-a, y, -0.52), face.at(a, y, -0.52), face.at(a, y, 0.0), face.at(-a, y, 0.0), normal=way)
    # The leaves of the hatch stand open against the boards.
    for way in (-1, 1):
        u = sorted((way * (a + 0.03), way * (a + 0.50)))
        k.plain(k.oak, face.frame(0, foot, 0.06), u, (0.03, head - foot - 0.05), (0.0, 0.035), oak * 0.72, skip="b", spread=0.2)
        for t in (0.18, 0.80):
            k.plain(k.oak, face.frame(0, foot + (head - foot) * t, 0.095), u, (-0.05, 0.05), (0.0, 0.025), oak, skip="b", grain=0)
    # The sides go back until the old roof meets them.
    for way in (-1, 1):
        end = Side(s.at(c + way * HALF, 0, 0), s.out, s.along * way)
        cuts = np.linspace(-(TOP - h.eave) / slope - 0.05, OUT, 11)
        for x, to in zip(cuts, cuts[1:]):
            floor = lambda d: max(FOOT, h.eave - d * slope - 0.10)
            k.tint(k.oak, oak * 0.92, 0.22)
            q = [(x + 0.004, floor(x)), (to - 0.004, floor(to)), (to - 0.004, TOP + 0.02), (x + 0.004, TOP + 0.02)]
            k.oak.face([end.at(d, y, 0) for d, y in q], end.out, [(d, -y) for d, y in q])
    near, e = OUT + 0.36, HALF + 0.24
    tiles = vec(0.93, 0.92, 0.91)
    for way in (-1, 1):
        wood.slope(s.at(c + way * e, low, near), s.at(c + way * e, low, -eaves), s.at(c, PEAK + 0.05, -back), s.at(c, PEAK + 0.05, near), sag=0.02, step=1.6, rolls=0.6, base=tiles, seed=int(r.integers(90)), verge="l")
        wood.brace(face.moved(0.28), (way * e, low - 0.06), (0, PEAK - 0.05), 0.20, 0.06, oak * 0.9)
    wood.ridge(s.at(c, PEAK + 0.07, near), s.at(c, PEAK + 0.07, -back), sag=0.01, base=tiles, piece=(0.8, 0.95), sides=3)
    h.tents.append((c - e, c + e, c, BEHIND, near, PEAK + 0.10, rise / HALF))
    if not lading:
        # Nets that dry, and a basket on the floor.
        wares.net(k, face.at(-a + 0.04, head - 0.06, -0.14), face.at(a - 0.04, head - 0.04, -0.10), r, 1.0, 8, 4)
        wares.basket(k, face.frame(0.22, foot, -0.27), r, 0.25, 0.30, "net")
        return
    # Baskets for the eels, and the beam that they come up by.
    for u, d, wide in ((-0.34, -0.26, 0.27), (0.30, -0.30, 0.25)):
        wares.basket(k, face.frame(u, foot, d), r, wide, 0.32, "net")
    k.beam(face.at(0, TOP + 0.16, -0.4), face.at(0, TOP + 0.30, 1.35), 0.15, 0.17, oak * 1.1, chip=0.012)
    tip = face.at(0, TOP + 0.20, 1.18)
    k.pulley(face.frame(0, 0, 0).on(0, TOP + 0.16, 1.18, turn=90), 0.10, oak)
    at = face.frame(0, 3.62, 1.18)
    wares.basket(k, at, r, 0.33, 0.40, "fish")
    k.rope([tip - UP * 0.24, at.at(0, 0.95, 0)], 0.017, base=HEMP, n=4)
    for t in (0.5, 0.5 + 2 * pi / 3, 0.5 + 4 * pi / 3):
        k.rope([at.at(0, 0.95, 0), at.at(0.33 * cos(t), 0.40, 0.33 * sin(t))], 0.012, base=HEMP, n=3)


def trap(k, s, u, y, d, r):
    """A trap for eels, of withies: long and round, with a wide mouth and a narrow end. It hangs under the eaves."""
    way = 1 if r.random() < 0.5 else -1
    f = s.frame(u - way * 0.62, y, d).on(roll=-90 * way)
    rings = [(0.155, 0.0), (0.130, 0.06), (0.135, 0.30), (0.120, 0.62), (0.075, 1.0), (0.040, 1.20)]
    for i, (p, q) in enumerate(zip(rings, rings[1:])):
        k.tint(k.oak, WITHY * r.uniform(0.75, 1.0) * (1.1 if i % 2 else 0.85), 0.1)
        k.lathe(k.oak, f, [p, q], 9)
    # Its mouth goes in like a funnel.
    k.dark.brush = vec(0.14, 0.11, 0.09)
    k.lathe(k.dark, f, [(0.0, 0.16), (0.150, 0.004)], 9)
    for t in (0.22, 0.90):
        k.lashing(f.at(0, t, 0), f.y, 0.135 if t < 0.5 else 0.10, 0.04, HEMP)
        k.rope([f.at(0, t, 0) + UP * 0.10, f.at(0, t, 0) + UP * 0.42], 0.011, base=HEMP, n=3)


def stack(k, h, city, u, v, high, r):
    """Alder for the smoke, split and stacked against the wall, with its ends to the lane."""
    s = h.side
    g = min(h.land(u, 0.3, city), h.land(v, 0.3, city)) - 0.03
    rise = lambda x: h.land(x, 0.3, city) - 0.02
    k.dark.brush = vec(0.13, 0.10, 0.08)
    k.dark.quad(s.at(u, g, DEEP - 0.07), s.at(v, g, DEEP - 0.07), s.at(v, rise(v) + high - 0.06, DEEP - 0.07), s.at(u, rise(u) + high - 0.06, DEEP - 0.07), normal=s.out)
    y, row = 0.07, 0
    while y < high:
        x = u + 0.07 + 0.07 * (row % 2)
        while x < v - 0.05:
            size, d = r.uniform(0.066, 0.086), DEEP + r.uniform(-0.05, 0.02)
            here, turn, sides = s.at(x, rise(x) + y + r.uniform(-0.012, 0.012), d), r.uniform(0, 6), 4 + int(r.integers(3))
            at = [here + (s.along * cos(turn + 2 * pi * j / sides) + UP * sin(turn + 2 * pi * j / sides)) * size * r.uniform(0.88, 1.08) for j in range(sides)]
            k.tint(k.oak, ALDER * r.uniform(0.55, 0.92), 0.08)
            k.oak.face(at, s.out, [((p - here) @ s.along, (p - here)[1]) for p in at])
            if y + 0.14 >= high:
                # Those on top are seen from above as well.
                k.tint(k.oak, BARK * r.uniform(0.7, 1.2), 0.1)
                for a, b, up in ((-size, 0.0, 0.0), (0.0, size, 0.0)):
                    k.oak.quad(*(here + s.along * e + UP * (size * 0.9 if e == 0 else up) - s.out * t for e, t in ((a, 0), (b, 0), (b, DEEP - 0.02), (a, DEEP - 0.02))), normal=UP + s.along * (a + b) / size)
            x += 0.150
        y += 0.128
        row += 1
    for x in (u - 0.02, v + 0.02):
        for d in (0.10, DEEP - 0.06):
            k.beam(s.at(x, rise(x) - 0.05, d), s.at(x, rise(x) + high + 0.16, d), 0.07, 0.07, OLD * r.uniform(0.40, 0.55), up=s.out, chip=0)
        way = -1 if x < u else 1
        for i in range(int(high / 0.128)):
            # The outermost logs from their side.
            k.tint(k.oak, BARK * r.uniform(0.7, 1.2), 0.1)
            y = rise(x) + 0.01 + 0.128 * i
            k.oak.quad(s.at(x - way * 0.03, y, 0.0), s.at(x - way * 0.03, y, DEEP), s.at(x - way * 0.03, y + 0.12, DEEP), s.at(x - way * 0.03, y + 0.12, 0.0), normal=s.along * way)
    stops(k, s, (u - 0.07, v + 0.07), (0.01, DEEP + 0.06), g - 0.3, max(rise(u), rise(v)) + high + 0.18)


def store(k, h, city, r):
    """The store of the smokehouses. Two lofts look out from its long roof, with the baskets and the nets, traps for eels
    hang under the eaves, and along the wall is the wood that the smoke is made of."""
    from fronts import Framer

    s, wood = h.side, Framer(k, Mason(k), True)
    if city:
        for u, v, high in STACKS:
            stack(k, h, city, u, v, high, r)
        # Where it is split.
        u, d = -0.55, 0.42
        f = s.frame(u, h.land(u, d, city) - 0.02, d)
        k.tint(k.oak, BARK, 0.1)
        k.lathe(k.oak, f, [(0.25, 0.0), (0.235, 0.46)], 10)
        k.tint(k.oak, ALDER * 0.75, 0.05)
        k.lathe(k.oak, f, [(0.235, 0.46), (0.0, 0.46)], 10)
        k.pole(f.at(0.03, 0.47, 0.02), f.at(-0.34, 0.98, 0.10), 0.018, OLD * 0.8, n=5)
        k.plain(k.dark, f.on(0.03, 0.45, 0.02, turn=20), (-0.03, 0.03), (0.0, 0.11), (-0.09, 0.10), far.plain("iron", vec(1.6, 1.5, 1.4)), skip="d")
        stops(k, s, (u - 0.36, u + 0.26), (d - 0.26, d + 0.26), f.o[1] - 0.3, f.o[1] + 1.0)
        return
    for c, lading in zip(LOFTS, (False, True)):
        loft(k, wood, h, c, lading, r)
    for u in (-6.75, -1.55, 0.10, 6.10):
        trap(k, s, u, 3.03, 0.24, r)
    # A lantern over the wood, on a short pole out of the floor of the first loft.
    u = LOFTS[0] + 0.95
    k.pole(s.at(u, 3.47, OUT - 0.05), s.at(u, 3.50, OUT + 0.55), 0.035, OLD * 0.5, n=5)
    hook(k, s.at(u, 3.45, OUT + 0.48), s.out)


# The loft where the bencher writes: from where to where along the wall, its floor, how far out it goes, and its roof.
DESK = (-1.85, 1.75, 3.40, 1.45)
LINE = (6.38, 0.40)
# The hoops: where along the wall, and how large.
# Between them the city has a window, with a shutter on each side.
HOOPS = ((-2.95, 0.46), (-2.02, 0.39), (-1.24, 0.32), (1.36, 0.26), (1.90, 0.21))
RAILS = ((-3.3, -0.85), (1.08, 2.15))


def box(k, m, f, x, y, z, tone, **more):
    m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
    k.plain(m, f, x, y, z, tone, spread=0.05, **more)


def balcony(k, wood, h, where, line, oak, r, knees=3):
    """A floor on knees before a chamber, with a rail and a roof on two posts. `where` is from where to where along the
    wall it goes, its floor and how far out, and `line` how high the roof is there. Gives how far out the posts are."""
    from fronts import BEHIND

    s, (a, b, floor, out) = h.side, where
    tone = lambda: oak * r.uniform(0.85, 1.13)
    beam = lambda p, q, w, t, up=UP, **m: k.beam(p, q, w, t, tone(), up=up, chip=0.012, **m)
    # The floor, what carries it, and the edge of its boards.
    for y, way, shade in ((floor, UP, 0.9), (floor - 0.045, -UP, 0.5)):
        k.tint(k.oak, oak * shade, 0.08)
        k.oak.quad(s.at(a, y, 0), s.at(b, y, 0), s.at(b, y, out), s.at(a, y, out), normal=way)
    k.plain(k.oak, s.frame(0, floor, out), (a, b), (-0.05, 0.0), (0, 0.02), tone(), skip="b", grain=0)
    for u in np.linspace(a + 0.12, b - 0.12, 5):
        beam(s.at(u, floor - 0.13, 0), s.at(u, floor - 0.13, out + 0.12), 0.13, 0.16)
    beam(s.at(a - 0.08, floor - 0.30, out - 0.14), s.at(b + 0.08, floor - 0.30, out - 0.14), 0.18, 0.20)
    for u in np.linspace(a + 0.12, b - 0.12, knees):
        wood.knee(s, u, floor - 0.40, out * 0.84, 0.40, oak)
    front, posts = out - 0.10, (a + 0.10, b - 0.10)
    for u in posts:
        beam(s.at(u, floor, front), s.at(u, line(front) - 0.20, front), 0.16, 0.16, s.out)
        k.beam(s.at(u, line(front) - 0.10, front), s.at(u, line(0.0) - 0.10, 0.0), 0.12, 0.14, tone(), chip=0, ends=False)
        way = 1 if u == posts[0] else -1
        k.beam(s.at(u + way * 0.06, line(front) - 0.78, front), s.at(u + way * 0.52, line(front) - 0.24, front), 0.10, 0.12, tone(), up=s.out, chip=0, ends=False)
    beam(s.at(a - 0.1, line(front) - 0.17, front), s.at(b + 0.1, line(front) - 0.17, front), 0.16, 0.18)
    d = out + 0.42
    wood.slope(s.at(a - 0.32, line(d), d), s.at(b + 0.32, line(d), d), s.at(b + 0.32, line(0.0), 0.0), s.at(a - 0.32, line(0.0), 0.0), sag=0.04, step=1.6, rolls=0.45, base=vec(0.94, 0.93, 0.92), seed=int(r.integers(90)), verge="lr")
    h.tents.append((a - 0.32, b + 0.32, (a + b) / 2, BEHIND, d + 0.05, line(d / 2), 0.0))
    rail(k, wood, s.moved(front), (posts[0], posts[1]), floor, tone, 0.30)
    for u in posts:
        rail(k, wood, Side(s.at(u, 0, 0), s.out, s.along), (0.05, front), floor, tone, 0.30)
    return front


def desk(k, wood, h, oak, r):
    """A desk under a roof, with the book. From there one sees the bridge, the lane and whoever comes up it."""
    s, floor = h.side, DESK[2]
    tone = lambda: oak * r.uniform(0.85, 1.13)
    beam = lambda p, q, w, t, up=UP: k.beam(p, q, w, t, tone(), up=up, chip=0.012)
    line = lambda d: LINE[0] - LINE[1] * d
    # Under the middle of it is the window.
    front = balcony(k, wood, h, DESK, line, oak, r, knees=2)
    chamber(k, wood, s, 0.98, floor, tone, True)
    # The desk leans on the rail, with the book open on it. The next ones lie on a shelf by the door.
    c, half, near, far_ = -0.72, 0.50, front - 0.60, front + 0.02
    low, high = floor + 0.98, floor + 1.19
    k.tint(k.oak, oak * 1.25, 0.06)
    k.oak.quad(s.at(c - half, low, near), s.at(c + half, low, near), s.at(c + half, high, far_), s.at(c - half, high, far_), normal=UP - s.out * 0.3)
    k.oak.quad(s.at(c - half, low - 0.05, near), s.at(c + half, low - 0.05, near), s.at(c + half, high - 0.05, far_), s.at(c - half, high - 0.05, far_), normal=-UP)
    k.plain(k.oak, s.frame(c, high, far_), (-half, half), (-0.24, 0.03), (0.0, 0.03), oak * 1.2, skip="b")
    for way in (-1, 1):
        beam(s.at(c + way * (half - 0.06), floor, near + 0.05), s.at(c + way * (half - 0.06), low - 0.03, near + 0.05), 0.07, 0.07, s.out)
    up = lambda t: s.out * (far_ - near) * t + UP * (high - low) * t
    for way in (-1, 1):
        k.cut.brush, k.cut.shift = vec(0.52, 0.45, 0.32) * (1.0 if way > 0 else 0.9) / far.ALBEDO["cut"], np.zeros(2)
        q = [s.at(c + 0.004 * way, low + 0.02, near) + up(0.22), s.at(c + way * 0.27, low + 0.045, near) + up(0.22), s.at(c + way * 0.27, low + 0.045, near) + up(0.86), s.at(c + 0.004 * way, low + 0.02, near) + up(0.86)]
        k.cut.face(q, UP - s.out * 0.3, [(0, 0), (0.2, 0), (0.2, 0.3), (0, 0.3)])
    k.plain(k.oak, s.frame(-1.38, floor + 1.18, 0.02), (-0.20, 0.20), (-0.03, 0.0), (0.0, 0.26), oak, skip="b")
    for i, dye in enumerate((vec(0.105, 0.050, 0.030), vec(0.075, 0.062, 0.040), vec(0.120, 0.080, 0.045))):
        box(k, k.dark, s.frame(-1.38, floor + 1.18 + 0.065 * i, 0.03).on(turn=r.uniform(-9, 9)), (-0.15, 0.15), (0.0, 0.06), (0.0, 0.21), dye / far.DARK, skip="db")
    k.tint(k.oak, oak, 0.05)
    k.lathe(k.oak, s.frame(c + 0.1, floor, near - 0.42), [(0.13, 0.0), (0.15, 0.50), (0.0, 0.52)], 8)
    # Tallies: sticks of hazel that are notched for every cask and split, one half for each. They hang from the beam.
    for start, count in ((-0.05, 9), (0.95, 7)):
        k.rope([s.at(start - 0.04, line(front) - 0.36, front + 0.02), s.at(start + 0.075 * count, line(front) - 0.36, front + 0.02)], 0.009, base=HEMP, n=3)
        for i in range(count):
            u, long = start + 0.075 * i, r.uniform(0.27, 0.40)
            k.pole(s.at(u, line(front) - 0.36, front + 0.02), s.at(u + r.uniform(-0.03, 0.03), line(front) - 0.36 - long, front + 0.02 + r.uniform(-0.03, 0.03)), 0.014, WITHY * r.uniform(1.0, 1.35), n=3, ends=False)
    hook(k, s.at(c + 0.62, line(front) - 0.27, front - 0.22), s.out)


def ledgers(k, h, city, r):
    """The gable of the bencher's house towards the bridge, with the loft where she writes. Below hang hoops of every size
    that a cask can have, for whoever asks what is owed, and the board that it is counted on, and there are two casks that
    nobody has paid for yet."""
    from fronts import Framer

    s, oak = h.side, OLD * 0.72
    if city:
        for u, d, wide, high in ((-3.05, 0.36, 0.30, 0.82), (-2.36, 0.33, 0.26, 0.68)):
            f = s.frame(u, h.land(u, d, city) - 0.03, d)
            k.barrel(f, wide, high, OLD * r.uniform(0.44, 0.56), n=12, solid=False)
            stops(k, s, (u - wide - 0.02, u + wide + 0.02), (d - wide - 0.02, d + wide + 0.02), f.o[1] - 0.3, f.o[1] + high + 0.03)
        return
    desk(k, Framer(k, Mason(k), True), h, oak, r)
    y = 2.50
    for a, b in RAILS:
        k.beam(s.at(a, y, 0.04), s.at(b, y, 0.04), 0.07, 0.10, oak * 0.9, chip=0)
    for u, wide in HOOPS:
        middle, n = s.at(u, y + 0.02 - wide, 0.10), 16
        for turn in range(2 if wide > 0.3 else 1):
            tone = WITHY * r.uniform(0.75, 1.05)
            at = [middle + (s.along * cos(t) + UP * sin(t)) * (wide - 0.018 * turn) + s.out * 0.022 * turn for t in np.linspace(0, 2 * pi, n + 1)]
            for a, b in zip(at, at[1:]):
                k.pole(a, b, 0.015, tone, k.oak, 4, 1.0, ends=False, spread=0.05)
        k.pole(s.at(u, y + 0.01, 0.05), s.at(u, y + 0.03, 0.15), 0.013, oak, n=4)
    # The board, black, with what she has counted in fives.
    f = s.frame(2.72, 1.42, 0.03)
    k.plain(k.oak, f, (-0.47, 0.47), (-0.05, 0.75), (0.0, 0.035), oak * 1.1, skip="b")
    k.dark.brush = vec(0.30, 0.29, 0.28)
    k.dark.quad(f.at(-0.42, 0.0, 0.037), f.at(0.42, 0.0, 0.037), f.at(0.42, 0.70, 0.037), f.at(-0.42, 0.70, 0.037), normal=s.out)
    k.dark.brush = np.minimum(vec(0.42, 0.41, 0.38) / far.DARK, far.BRIGHT)
    for row in range(4):
        v, x = 0.56 - 0.155 * row, -0.36
        for group in range(int(r.integers(2, 4))):
            n = 5 if group == 0 or r.random() < 0.6 else int(r.integers(1, 5))
            for i in range(min(n, 4)):
                a, b = x + 0.035 * i, 0.007
                k.dark.quad(f.at(a - b, v, 0.039), f.at(a + b, v, 0.039), f.at(a + b + 0.006, v + 0.105, 0.039), f.at(a - b + 0.006, v + 0.105, 0.039), normal=s.out)
            if n == 5:
                k.dark.quad(f.at(x - 0.025, v + 0.018, 0.040), f.at(x - 0.02, v + 0.004, 0.040), f.at(x + 0.135, v + 0.085, 0.040), f.at(x + 0.13, v + 0.10, 0.040), normal=s.out)
            x += 0.215


def band(k, at, wide, deep, dye, way, r):
    """A long strip of linen over a line, down on both sides of it."""
    swing, phase = r.uniform(-0.05, 0.05), r.uniform(0, 6)
    out = np.cross(way, UP)
    for side, long in ((1, deep), (-1, deep * r.uniform(0.6, 0.9))):
        point = lambda e, t: at + way * wide * e - UP * long * t + out * side * (0.012 + 0.02 * sin(phase + 3.5 * t)) + way * swing * t * t
        for a, b in zip(np.linspace(0, 1, 5), np.linspace(0, 1, 5)[1:]):
            for face in (1, -1):
                k.cloth.brush, k.cloth.shift = dye / CANVAS, np.zeros(2)
                q = [point(0, a), point(1, a), point(1, b), point(0, b)]
                k.cloth.face([p + out * 0.003 * face for p in q], out * face, [(0, -long * a), (wide, -long * a), (wide, -long * b), (0, -long * b)], tones=[1.0 - 0.10 * sin(phase + 5 * t) for t in (a, a, b, b)])


# The gallery of the wick-priest.
NURSERY = (-3.80, -0.80, 3.42, 1.10)


def nursery(k, h, city, r):
    """What a mother who has to be at the altar by dawn has before her chamber: a cradle that hangs from the beam, where
    the air is good and she hears it from within, and the long bands of linen that a child is wound in."""
    from fronts import Framer

    if city:
        return
    s, wood, oak, (a, b, floor, _) = h.side, Framer(k, Mason(k), True), OLD * 0.66, NURSERY
    line = lambda d: 6.30 - 0.42 * d
    front = balcony(k, wood, h, NURSERY, line, oak, r)
    chamber(k, wood, s, b - 0.62, floor, lambda: oak * r.uniform(0.85, 1.13))
    # Two lines with bands, one under the beam and one farther in.
    for d, u, v in ((front - 0.02, a + 0.22, b - 1.38), (0.45, a + 0.2, b - 1.5)):
        y = line(d) - 0.34
        k.pole(s.at(u, y, d), s.at(v, y - 0.03, d), 0.010, HEMP, k.rope_batch, 4, 1.0, ends=False)
        u += r.uniform(0.06, 0.12)
        while u < v - 0.12:
            band(k, s.at(u, y, d), r.uniform(0.10, 0.13), r.uniform(1.15, 1.75), LINEN * r.uniform(0.98, 1.12), s.along, r)
            u += r.uniform(0.17, 0.30)
    # The cradle, over the rail so that one sees it from the lane.
    f, half, tone = s.frame(b - 0.80, floor + 1.16, front - 0.26).on(turn=r.uniform(-5, 5)), 0.46, vec(1.15, 0.92, 0.64)
    form = [(-0.13, 0.0), (0.13, 0.0), (0.22, 0.33), (0.205, 0.33), (0.115, 0.03), (-0.115, 0.03), (-0.205, 0.33), (-0.22, 0.33)]
    for (z0, y0), (z1, y1) in zip(form, form[1:] + form[:1]):
        k.tint(k.oak, tone, 0.08)
        k.oak.quad(f.at(-half, y0, z0), f.at(half, y0, z0), f.at(half, y1, z1), f.at(-half, y1, z1), normal=f.way(0, z0 - z1, y1 - y0))
    head = [(-0.13, 0.0), (0.13, 0.0), (0.24, 0.42), (0.0, 0.52), (-0.24, 0.42)]
    for way in (-1, 1):
        for d, side in ((0.0, 1), (0.03, -1)):
            k.tint(k.oak, tone * 1.1, 0.05)
            k.oak.face([f.at(way * (half - d), y, z) for z, y in head], f.x * way * side, [(z, -y) for z, y in head])
        top = s.at(b - 0.80 + way * (half + 0.06), line(front - 0.26) - 0.14, front - 0.26)
        for z in (-0.21, 0.21):
            k.pole(f.at(way * (half - 0.01), 0.38, z), top, 0.012, HEMP, k.rope_batch, 4, 1.0, ends=False)
    # Its cover hangs over the side.
    for corners, up, dye in (
        ([(-half + 0.03, 0.27, -0.19), (half - 0.30, 0.27, -0.19), (half - 0.30, 0.27, 0.19), (-half + 0.03, 0.27, 0.19)], f.y, COVER),
        ([(half - 0.30, 0.26, -0.17), (half - 0.06, 0.29, -0.17), (half - 0.06, 0.29, 0.17), (half - 0.30, 0.26, 0.17)], f.y, LINEN),
        ([(-half + 0.06, 0.10, 0.238), (half - 0.34, 0.08, 0.238), (half - 0.34, 0.345, 0.232), (-half + 0.06, 0.345, 0.232)], f.z, COVER),
        ([(-half + 0.06, 0.10, 0.232), (half - 0.34, 0.08, 0.232), (half - 0.34, 0.345, 0.226), (-half + 0.06, 0.345, 0.226)], -f.z, COVER),
    ):
        k.cloth.brush, k.cloth.shift = dye / CANVAS, np.zeros(2)
        k.cloth.quad(*(f.at(*c) for c in corners), normal=up)
    hook(k, s.at(a + 0.55, line(front) - 0.27, front - 0.16), s.out)


def nursery_afar(k, h, city):
    """The gallery with its roof, and the linen as pale strips."""
    if city:
        return
    s, oak, (a, b, floor, out) = h.side, OLD * 0.45, NURSERY
    balcony_afar(k, s, NURSERY, lambda d: 6.30 - 0.42 * d, oak)
    for u in (a + 0.45, a + 0.85, a + 1.35):
        far.flat(k.dark, s, (u, u + 0.14), (floor + 1.05, floor + 2.05), out - 0.12, LINEN * 0.9 / far.DARK)


def balcony_afar(k, s, where, line, oak):
    (a, b, floor, out), d = where, where[3] + 0.42
    far.tiles(k.tile, s.at(a - 0.32, line(d), d), s.at(b + 0.32, line(d), d), s.at(b + 0.32, line(0.0), 0.0), s.at(a - 0.32, line(0.0), 0.0), vec(0.86, 0.85, 0.84))
    far.under(k.oak, s, (a, b), floor - 0.2, (0.0, out), oak * 0.5)
    far.flat(k.oak, s, (a, b), (floor - 0.2, floor), out, oak, 0)
    far.flat(k.oak, s, (a, b), (floor + 0.86, floor + 1.04), out - 0.1, oak, 0)
    for way, u in ((-1, a), (1, b)):
        far.side(k.oak, s, u, (floor + 0.86, floor + 1.04), (0.0, out - 0.1), way, oak)
        e = u - way * 0.1
        k.beam(s.at(e, floor, out - 0.1), s.at(e, line(out) - 0.1, out - 0.1), 0.17, 0.17, oak, up=s.out, chip=0, ends=False)


def store_afar(k, h, city):
    """The lofts with their roofs, and the wood as a pale strip."""
    s, oak = h.side, OLD * 0.42
    if city:
        for u, v, high in STACKS:
            g = [h.land(e, 0.3, city) - 0.05 for e in (u, v)]
            k.oak.brush, k.oak.shift = ALDER * 0.62, np.zeros(2)
            k.oak.quad(s.at(u, g[0], DEEP), s.at(v, g[1], DEEP), s.at(v, g[1] + high, DEEP), s.at(u, g[0] + high, DEEP), normal=s.out)
            k.oak.brush = BARK
            k.oak.quad(s.at(u, g[0] + high, DEEP), s.at(v, g[1] + high, DEEP), s.at(v, g[1] + high, 0.0), s.at(u, g[0] + high, 0.0), normal=UP)
        return
    slope, low, eaves, back = roof_of(h)
    a, foot, head = HATCH
    near, e = OUT + 0.36, HALF + 0.24
    for c in LOFTS:
        far.flat(k.oak, s, (c - HALF, c + HALF), (FOOT - 0.1, TOP), OUT, oak)
        k.oak.brush, k.oak.shift = oak, np.zeros(2)
        k.oak.face([s.at(c - HALF, TOP, OUT), s.at(c + HALF, TOP, OUT), s.at(c, PEAK, OUT)], s.out, [(0, 0), (1, 0), (0.5, -1)])
        far.under(k.oak, s, (c - HALF, c + HALF), FOOT - 0.1, (0.0, OUT), oak * 0.5)
        k.dark.brush, k.dark.shift = vec(0.20, 0.17, 0.14), np.zeros(2)
        k.dark.quad(s.at(c - a, foot, OUT + 0.02), s.at(c + a, foot, OUT + 0.02), s.at(c + a, head, OUT + 0.02), s.at(c - a, head, OUT + 0.02), normal=s.out)
        for way in (-1, 1):
            k.oak.brush = oak * 0.9
            q = [(OUT, FOOT - 0.1), (OUT, TOP), (-(TOP - h.eave) / slope, TOP)]
            k.oak.face([s.at(c + way * HALF, y, d) for d, y in q], s.along * way, [(d, -y) for d, y in q])
            far.tiles(k.tile, s.at(c + way * e, low, near), s.at(c + way * e, low, -eaves), s.at(c, PEAK + 0.05, -back), s.at(c, PEAK + 0.05, near), vec(0.86, 0.85, 0.84))
    c = LOFTS[1]
    k.beam(s.at(c, TOP + 0.2, OUT), s.at(c, TOP + 0.3, OUT + 1.35), 0.16, 0.17, oak, chip=0, ends=False)
    k.plain(k.oak, s.frame(c, 3.62, OUT + 1.18), (-0.27, 0.27), (0.0, 0.42), (-0.27, 0.27), oak * 1.2, spread=0)


def ledgers_afar(k, h, city):
    """The loft with its roof and its posts, the casks, and the rail with the hoops."""
    s, oak = h.side, OLD * 0.45
    if city:
        for u, d, wide, high in ((-3.05, 0.36, 0.30, 0.82), (-2.36, 0.33, 0.26, 0.68)):
            k.plain(k.oak, s.frame(u, h.land(u, d, city) - 0.03, d), (-wide * 0.9, wide * 0.9), (0.0, high), (-wide * 0.9, wide * 0.9), oak, skip="db", spread=0)
        return
    for a, b in RAILS:
        far.flat(k.oak, s, (a, b), (2.45, 2.55), 0.09, oak, 0)
    far.flat(k.dark, s, (2.25, 3.19), (1.37, 2.17), 0.07, vec(0.36, 0.33, 0.30))
    balcony_afar(k, s, DESK, lambda e: LINE[0] - LINE[1] * e, oak)


PIECES = dict(store=store, ledgers=ledgers, nursery=nursery)
AFAR = dict(store=store_afar, ledgers=ledgers_afar, nursery=nursery_afar)
