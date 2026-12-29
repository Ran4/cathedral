"""The tenter loft, over the fifth hall and the sixth.

One goes up from the gallery by a few steps along its wall, through a door in the stone, and on in the dark between two
walls of boards. The loft lies in the storey with the louvres and is open to the ridge. Wet cloth hangs there from poles:
long lengths under the ridge, short ones by the louvres, and between the great posts it is stretched on tenters. A bridge
over the lane joins the two. The light of the lamp by the louvres of the sixth is seen from Coswald's Yard.

Everything here is seen by those alone who are in it, but for the way up, which is seen from its door. `halls.py` has what
the street sees. A place is (s, y, d), as in `reach.py`.

Whoever plays is a box of 0.70 by 0.70 by 1.80 m that never turns. The halls stand askew, so it needs a metre between two
walls, and on a stair its head is half a metre behind its feet.
"""
from math import hypot, pi, sin

import numpy as np

from kit import UP, noise, unit, vec
from tools import BLUE, BOARD, BRICK, CREAM, GOLD, GREY, HEMP, IRON, MADDER, NAVY, OAK, OAT, OCHRE, PLUM, RUSSET, SAFFRON, STONE, WINE, WOAD

# The floor of the loft, and the eaves over it.
FLOOR, EAVE = 6.46, 9.75
# The landing before the door in the stone wall, how high the door is, and half of how long the one and the other are.
LAND, HEAD = 1.20, 3.16
HALF, DOOR = 0.60, 0.56
OUT, IN = (6, 0.26), (25, 0.25)
# How far the ceiling is over the steps within, and how far up them the floor of the loft ends.
OVER, HEADROOM = 3.20, 2.30
# How broad the stair within is, and where its walls stand from the front of the house.
SHAFT = (0.12, 1.42)
# All that is up there is so many times lighter than its shade. No light comes from one thing to another in the game, and
# by day one has to read the floor and the cloth without a lamp.
LIGHT = 1.35
# The roof of the house sinks between its ends, and has boards of its own on its under side. The one that is seen from
# within hangs so far below its line.
SINK = 0.20
LIME = vec(0.92, 0.86, 0.74)
DUSTY, BOARDS = OAK * 1.02, BOARD * 0.62


class Loft:
    def __init__(self, n, front, rise, way, land, bays):
        """`way` is 1 if one climbs away from the Wickmarket, and `land` the middle of the landing."""
        self.n, self.front, self.rise, self.way, self.land, self.bays = n, front, rise, way, land, bays
        self.door = (land - DOOR, land + DOOR)
        self.start, self.edge = land - way * HALF, land + way * HALF
        self.top = self.edge + way * IN[0] * IN[1]
        # From where on nobody hits their head on the floor.
        self.hole = tuple(sorted((self.edge + way * HEADROOM, self.top)))

    def louvres(self, long):
        return [(long * i / self.bays + 0.22, long * (i + 1) / self.bays - 0.22) for i in range(self.bays)]

    def behind(self, long):
        """Every other bay of the back wall has them too, for cloth dries where the air goes through."""
        return self.louvres(long)[1::2]


LOFTS = {5: Loft(5, -3.0, 4.9, 1, 2.92, 10), 6: Loft(6, -4.4, 4.6, -1, 20.22, 9)}
# Where the bridge comes in, from the front wall of the plan.
BRIDGE = {5: -5.6, 6: -6.3}
WIDE, HIGH = 1.24, 2.06
# Along the sixth hall, the lamp by the louvres that is seen from Coswald's Yard.
LAMP = 8.9
# So far in from the faces of the house its inner walls stand: behind the panes of the windows that the street sees.
SKIN = 0.18
# Louvres in both gables let the light in under the ridge: how broad they are, and from where to where over the eaves.
PEAK = (1.3, 0.70, 2.05)


def ways(n, long, deep):
    """The holes in the timbered walls of a house, by wall and storey, in the way of `houses.sides`."""
    loft = LOFTS[n]
    out = {("front", 1): [(a, b, 0.75, 2.55) for a, b in loft.louvres(long)], ("back", 1): [(a, b, 0.75, 2.55) for a, b in loft.behind(long)]}
    if n == 5:
        x = BRIDGE[5] + deep - loft.front
        out["left", 1] = [(x - WIDE / 2, x + WIDE / 2, 0.0, HIGH)]
    else:
        x = loft.front - BRIDGE[6]
        out["right", 1] = [(x - WIDE / 2, x + WIDE / 2, 0.0, HIGH)]
    return out


# What one sees from the gallery.


def flight(k, h, loft):
    """The steps in the gallery, up to the landing, and the door in the wall."""
    count, run = OUT
    rise, way = LAND / count, loft.way
    # Z runs back down the steps, and `side` is where the gallery is.
    foot = loft.land - way * (HALF + count * run)
    f = h.g.on(loft.front + 0.60, 0, foot, turn=0 if way < 0 else 180)
    side = 1 if way < 0 else -1
    wood, long = BOARD * 0.62, 2 * HALF
    with k.between(loft.land, loft.front + 0.6, LAND):
        up = k.rise(vec(0, 0, 0))

        def stop(x, z, high, over=0.0):
            """A solid whose top goes up with what it is drawn as."""
            k.solid(f, tuple(sorted(x)), z, (0.0, high + over))
            ring, low, top, _ = k.solids[-1]
            k.solids[-1] = (ring, low, top, up * (1 - high / LAND))

        for j in range(count):
            y, z = rise * (j + 1), -run * j
            k.plain(k.oak, f, (-0.58, 0.56), (y - 0.05, y), (z - run, z + 0.025), wood)
            k.plain(k.oak, f, (-0.56, 0.54), (y - rise, y - 0.05), (z - 0.03, z - 0.01), wood * 0.55, skip="lrud")
            stop((-0.60, 0.60), (z - run, z), y)
            stop((side * 0.55, side * 0.65), (z - run, z), y, 1.0)
        for x in (-0.57, 0.57):
            k.beam(f.at(x, 0.0, 0.08), f.at(x, LAND - 0.06, -run * count), 0.07, 0.30, OAK * 0.85, chip=0.01)
        rail = side * 0.60
        k.beam(f.at(rail, 0.0, 0.05), f.at(rail, 1.08, 0.05), 0.10, 0.10, OAK * 0.9, up=f.z, chip=0.012)
        k.beam(f.at(rail, 1.02, 0.05), f.at(rail, LAND + 0.98, -run * count), 0.08, 0.09, OAK * 0.95, chip=0.012)
        k.beam(f.at(rail, 0.55, 0.05), f.at(rail, LAND + 0.50, -run * count), 0.045, 0.07, OAK * 0.85, chip=0)
        end = f.on(0, LAND, -run * count)
        for i in range(5):
            k.plain(k.oak, end, (-0.60, 0.62), (-0.06, 0.0), (-long * (i + 1) / 5 + 0.006, -long * i / 5), wood * k.r.uniform(0.85, 1.15))
        for z in (-0.06, -long + 0.06):
            k.beam(end.at(rail, -LAND - 0.1, z), end.at(rail, 1.02, z), 0.11, 0.11, OAK * 0.9, up=f.z, chip=0.012)
        k.beam(end.at(rail, 0.98, 0.02), end.at(rail, 0.98, -long - 0.02), 0.08, 0.09, OAK * 0.95, chip=0.012)
        k.beam(end.at(rail, 0.50, 0.02), end.at(rail, 0.50, -long - 0.02), 0.045, 0.07, OAK * 0.85, chip=0)
        for y in (0.50, 0.98):
            k.beam(end.at(-0.58, y, -long + 0.03), end.at(rail, y, -long + 0.03), 0.06, 0.08, OAK * 0.92, chip=0.01)
        low = -run * count
        stop((-0.60, 0.65), (low - long, low), LAND)
        stop((side * 0.55, side * 0.65), (low - long, low), LAND, 1.05)
        stop((-0.60, 0.60), (low - long - 0.04, low - long + 0.08), LAND, 1.05)
    # The frame of the door.
    g = h.g
    for s in loft.door:
        e = 0.08 if s > loft.land else -0.08
        k.beam(g.at(loft.front + 0.03, LAND, s + e), g.at(loft.front + 0.03, HEAD, s + e), 0.16, 0.14, OAK * 0.8, up=g.z, chip=0.012)
    k.beam(g.at(loft.front + 0.04, HEAD + 0.07, loft.door[0] - 0.18), g.at(loft.front + 0.04, HEAD + 0.07, loft.door[1] + 0.18), 0.18, 0.20, OAK * 0.8, chip=0.015)


def way_up(k, h, loft):
    """All of it that is seen from the gallery and through the door."""
    flight(k, h, loft)
    with k.remote():
        stairwell(k, h.g, h, loft)


def below(k, h, loft):
    """The house under the loft and round the way up, for whoever would walk there. It is as solid as before, but for the
    way."""
    g, count, run = h.g, *IN
    back, front, inner, face = -h.W, loft.front, loft.front - SHAFT[1], loft.front - SHAFT[0]
    lo, hi = sorted((loft.start, loft.top))
    stop = lambda d, s, y: k.solid(g, d, tuple(sorted(s)), y) if abs(s[1] - s[0]) > 0.02 else None
    stop((back, inner), (0, h.L), (-1.0, FLOOR))
    stop((inner, front), (0, lo), (-1.0, FLOOR))
    stop((inner, front), (hi, h.L), (-1.0, FLOOR))
    a, b = loft.door
    stop((face, front), (lo, a), (-1.0, FLOOR))
    stop((face, front), (b, hi), (-1.0, FLOOR))
    stop((face, front), (a, b), (-1.0, LAND))
    stop((face, front), (a, b), (HEAD, FLOOR))
    stop((inner, face), (loft.start, loft.edge), (-1.0, LAND))
    for j in range(count):
        stop((inner, face), (loft.edge + loft.way * run * j, loft.edge + loft.way * run * (j + 1)), (-1.0, LAND + (FLOOR - LAND) * (j + 1) / count))
    # In pieces so short that none is a hand lower than what is drawn: with 0.46 m one hit one's head there.
    ts = [-2 * HALF, 0.0, *np.linspace(0, HEADROOM, 11)[1:]]
    for t0, t1 in zip(ts, ts[1:]):
        stop((inner, face), (loft.edge + loft.way * t0, loft.edge + loft.way * t1), (head(t0), FLOOR))


def shell(k, h, loft):
    """The walls and the roof of the loft, for the same."""
    g, back, front = h.g, -h.W, loft.front
    deep = front - back
    mid, half = front - deep / 2, deep / 2
    for d in ((front - 0.20, front), (back, back + 0.20)):
        k.solid(g, d, (0, h.L), (FLOOR, EAVE + 0.2))
    for s, way in (((0, 0.20), loft.n == 6), ((h.L - 0.20, h.L), loft.n == 5)):
        if not way:
            k.solid(g, (back, front), s, (FLOOR, EAVE + 0.2))
            continue
        a, b = BRIDGE[loft.n] - WIDE / 2, BRIDGE[loft.n] + WIDE / 2
        k.solid(g, (back, a), s, (FLOOR, EAVE + 0.2))
        k.solid(g, (b, front), s, (FLOOR, EAVE + 0.2))
        k.solid(g, (a, b), s, (FLOOR + HIGH, EAVE + 0.2))
    parts = np.linspace(0, half, 7)
    for t0, t1 in zip(parts, parts[1:]):
        low = EAVE - SINK + loft.rise * t0 / half - 0.15
        for d in ((front - t1, front - t0), (back + t0, back + t1)):
            k.solid(g, d, (0, h.L), (low, low + loft.rise / 6 + 0.60))
    # Nobody comes in between the slope and the ridge.
    k.solid(g, (mid - 0.6, mid + 0.6), (0, h.L), (EAVE + loft.rise - 0.25, EAVE + loft.rise))


def head(t):
    """How high the ceiling of the way up is, so far along from the first step."""
    return min(FLOOR - 0.03, LAND + OVER + max(0.0, t) * (FLOOR - LAND) / (IN[0] * IN[1]))


# What one sees up there.


def boards(k, g, h, loft, y, tone):
    """The floor, in planks along the house, but for the hole of the stair."""
    back, front = -h.W + 0.10, loft.front - 0.10
    n = round((front - back) / 0.31)
    ds = np.linspace(back, front, n + 1)
    edge = loft.front - SHAFT[1]
    ds[np.argmin(np.abs(ds - edge))] = edge
    a, b = loft.hole
    m = k.oak
    for d0, d1 in zip(ds, ds[1:]):
        over = d0 >= edge - 1e-6
        for s0, s1 in ((0.10, a), (b, h.L - 0.10)) if over else ((0.10, h.L - 0.10),):
            at = s0
            while at < s1 - 1e-6:
                end = min(s1, at + k.r.uniform(2.6, 4.6))
                end = s1 if s1 - end < 0.8 else end
                k.tint(m, tone, 0.16)
                parts = np.linspace(at, end, max(1, round((end - at) / 1.5)) + 1)
                for p, q in zip(parts, parts[1:]):
                    lo, hi = p + (0.004 if p == at else 0), q - (0.004 if q == end else 0)
                    m.quad(g.at(d0 + 0.003, y, lo), g.at(d1 - 0.003, y, lo), g.at(d1 - 0.003, y, hi), g.at(d0 + 0.003, y, hi), normal=UP, long=1)
                at = end
    # What is under the cracks.
    k.tint(m, OAK * 0.12, 0.0)
    for d0, d1, s0, s1 in ((back, edge, 0.1, h.L - 0.1), (edge, front, 0.1, a), (edge, front, b, h.L - 0.1)):
        m.quad(g.at(d0, y - 0.025, s0), g.at(d1, y - 0.025, s0), g.at(d1, y - 0.025, s1), g.at(d0, y - 0.025, s1), normal=UP)


def screen(k, wall, long, high, holes, top=None):
    """The back of an inner wall, which nobody sees. The windows of the street are painted on the wall before it, and without
    this the sun shines in by them."""
    with k.part("ware"):
        k.panel(wall.on(long, 0, -0.02, turn=180), long, high, [(long - b, long - a, c, d) for a, b, c, d in holes], OAK * 0.2, top=top and (lambda x: top(long - x)), m=k.oak, step=20.0, z=0.0)


def walls(k, g, h, loft):
    """The insides of the four walls: limewash between the posts, and the holes for the light, the bridge and the hatch."""
    deep, high, wash = h.W + loft.front, EAVE - FLOOR, LIME * 0.92
    louvres = loft.louvres(h.L)
    front = g.on(loft.front - SKIN, FLOOR, 0, turn=-90)
    back = g.on(-h.W + SKIN, FLOOR, h.L, turn=90)
    # The way along the back wall runs against that along the front.
    behind = [(h.L - b, h.L - a) for a, b in loft.behind(h.L)]
    for wall, holes, step in ((front, louvres, 1.3), (back, behind, 1.5)):
        holes = [(a, b, 0.74, 2.54) for a, b in holes]
        k.panel(wall, h.L, high + 0.25, holes, wash, step=step, z=0.0)
        screen(k, wall, h.L, high + 0.25, holes)
    for front, a, b in (*((front, a, b) for a, b in louvres), *((back, a, b) for a, b in behind)):
        for s in (a - 0.07, b + 0.07):
            k.beam(front.at(s, 0, 0.03), front.at(s, high, 0.03), 0.14, 0.14, DUSTY, up=front.z, chip=0, cut=1.1)
        for y in (0.68, 2.60):
            k.beam(front.at(a, y, 0.02), front.at(b, y, 0.02), 0.16, 0.12, DUSTY, chip=0)
        # The sides of the hole.
        k.tint(k.oak, OAK * 0.7, 0.05)
        for p, q, look in (((a, 0.74), (a, 2.54), front.x), ((b, 0.74), (b, 2.54), -front.x), ((a, 0.74), (b, 0.74), UP), ((a, 2.54), (b, 2.54), -UP)):
            k.oak.quad(front.at(*p, -SKIN), front.at(*q, -SKIN), front.at(*q, 0.0), front.at(*p, 0.0), normal=look)
    top = lambda x: high + loft.rise * (1 - abs(x - deep / 2 + SKIN) / (deep / 2)) - 0.10
    for s, frame in ((SKIN, g.on(-h.W + SKIN, FLOOR, SKIN)), (h.L - SKIN, g.on(loft.front - SKIN, FLOOR, h.L - SKIN, turn=180))):
        far = s > 1
        holes = []
        if loft.n == 5 and far:
            x = loft.front - SKIN - BRIDGE[5]
            holes = [(x - WIDE / 2, x + WIDE / 2, 0.0, HIGH)]
        if loft.n == 6 and not far:
            x = BRIDGE[6] + h.W - SKIN
            holes = [(x - WIDE / 2, x + WIDE / 2, 0.0, HIGH)]
        long = deep - 2 * SKIN
        peak = (long / 2 - PEAK[0] / 2, long / 2 + PEAK[0] / 2, high + PEAK[1], high + PEAK[2])
        k.panel(frame, long, high + loft.rise, [*holes, peak], wash, top=top, step=1.4, z=0.0)
        screen(k, frame, long, high + loft.rise, [*holes, peak], top)
        for x in peak[:2]:
            k.beam(frame.at(x, peak[2] - 0.1, -0.06), frame.at(x, peak[3] + 0.1, -0.06), 0.12, 0.30, DUSTY * 0.9, up=frame.z, chip=0)
        for y in peak[2:]:
            k.beam(frame.at(peak[0], y, -0.06), frame.at(peak[1], y, -0.06), 0.30, 0.12, DUSTY * 0.9, chip=0)
        for x in np.linspace(0.1, long - 0.1, 8):
            if any(a - 0.2 < x < b + 0.2 for a, b, *_ in holes):
                continue
            k.beam(frame.at(x, 0, 0.03), frame.at(x, top(x) - 0.1, 0.03), 0.16, 0.12, DUSTY, up=frame.z, chip=0, cut=1.4)
        k.beam(frame.at(0, high, 0.04), frame.at(long, high, 0.04), 0.18, 0.22, DUSTY, chip=0, cut=1.6)
        for a, b, _, y1 in holes:
            for x in (a - 0.08, b + 0.08):
                k.beam(frame.at(x, 0, -0.02), frame.at(x, y1 + 0.16, -0.02), 0.16, 0.28, DUSTY * 0.95, up=frame.z, chip=0)
            k.beam(frame.at(a - 0.2, y1 + 0.09, -0.02), frame.at(b + 0.2, y1 + 0.09, -0.02), 0.28, 0.18, DUSTY * 0.95, chip=0)


def roof(k, g, h, loft):
    """The frames, the rafters and the boards under the tiles."""
    deep = h.W + loft.front
    mid, half = loft.front - deep / 2, deep / 2
    foot = EAVE - SINK
    under = lambda d: foot + loft.rise * (1 - abs(d - mid) / half)
    slope = loft.rise / half
    posts = (loft.front - deep / 3, loft.front - 2 * deep / 3)
    ties = [h.L * i / loft.bays for i in range(2, loft.bays - (0 if loft.bays % 2 else 1), 2)]
    for s in ties:
        wood = OAK * k.r.uniform(0.92, 1.10)
        y = EAVE - 0.08
        k.beam(g.at(-h.W + 0.1, y, s), g.at(loft.front - 0.1, y, s), 0.28, 0.32, wood, chip=0, cut=1.5)
        for d in posts:
            k.beam(g.at(d, FLOOR, s), g.at(d, y - 0.15, s), 0.27, 0.27, wood * 0.96, up=g.z, chip=0.025, cut=0.8)
            for side in (-1, 1):
                k.strut(g.at(d + side * 0.10, y - 1.25, s), g.at(d + side * 1.12, y - 0.12, s), 0.15, 0.20, wood * 0.9, bow=0.12, ends=(False, False), chip=0, parts=4)
                k.beam(g.at(d, y - 0.14, s), g.at(d, under(d) - 0.36, s), 0.20, 0.20, wood * 0.9, up=g.z, chip=0)
        # The collar between the queen posts, and the principals.
        d0, d1 = posts
        k.beam(g.at(d1, under(d1) - 0.42, s), g.at(d0, under(d0) - 0.42, s), 0.20, 0.24, wood * 0.92, chip=0)
        for side in (-1, 1):
            k.beam(g.at(mid + side * (half - 0.15), foot + 0.02, s), g.at(mid + side * 0.04, under(mid) - 0.38, s), 0.18, 0.22, wood * 0.88, chip=0, cut=1.6)
    for d in (*posts, mid + half * 0.02):
        y = under(d) - 0.30
        k.beam(g.at(d, y, 0.1), g.at(d, y, h.L - 0.1), 0.20, 0.22, OAK * 0.92, chip=0, cut=2.0)
    for d in (loft.front - 0.22, -h.W + 0.22):
        k.beam(g.at(d, foot - 0.02, 0.1), g.at(d, foot - 0.02, h.L - 0.1), 0.22, 0.22, OAK * 0.92, chip=0, cut=2.0)
    for s in np.arange(0.35, h.L - 0.2, 0.62):
        for side in (-1, 1):
            tone = OAK * k.r.uniform(0.66, 0.92)
            k.beam(g.at(mid + side * (half - 0.05), foot + 0.02 - 0.18, s), g.at(mid + side * 0.03, under(mid) - 0.20, s), 0.10, 0.13, tone, chip=0, ends=False, cut=2.4)
    for side in (-1, 1):
        s = 0.1
        while s < h.L - 0.12:
            e = min(h.L - 0.1, s + k.r.uniform(0.26, 0.36))
            k.tint(k.oak, OAK * 0.62, 0.2)
            line = [(mid + side * (half - 0.05) * (1 - t), under(mid + side * (half - 0.05) * (1 - t)) - 0.135) for t in np.linspace(0, 1, 5)]
            for (x0, y0), (x1, y1) in zip(line, line[1:]):
                k.oak.quad(g.at(x0, y0, s), g.at(x0, y0, e - 0.007), g.at(x1, y1, e - 0.007), g.at(x1, y1, s), normal=g.way(-side * slope, -1, 0))
            s = e
        # What is over the cracks: no sky is seen between two boards.
        k.tint(k.oak, OAK * 0.12, 0.0)
        low, top = (mid + side * half, under(mid + side * half) - 0.115), (mid, under(mid) - 0.115)
        k.oak.quad(g.at(*low, 0.05), g.at(*low, h.L - 0.05), g.at(*top, h.L - 0.05), g.at(*top, 0.05), normal=g.way(-side * slope, -1, 0))
    return posts, ties


def stairwell(k, g, h, loft):
    """The way up between two walls of boards, in the dark, with the light of the loft at its end."""
    count, run = IN
    rise, way = (FLOOR - LAND) / count, loft.way
    d0, d1 = loft.front - SHAFT[0], loft.front - SHAFT[1]
    start, long = loft.start, 2 * HALF
    spot = lambda t: loft.edge + way * t
    for i in range(5):
        s = sorted((start + way * long * i / 5, start + way * long * (i + 1) / 5))
        k.tint(k.oak, BOARDS, 0.15)
        k.oak.quad(g.at(d1, LAND, s[0]), g.at(loft.front + 0.02, LAND, s[0]), g.at(loft.front + 0.02, LAND, s[1] - 0.005), g.at(d1, LAND, s[1] - 0.005), normal=UP, long=0)
    # What is under its cracks, as in the loft.
    s = sorted((start, start + way * long))
    k.tint(k.oak, OAK * 0.12, 0.0)
    k.oak.quad(g.at(d1, LAND - 0.02, s[0]), g.at(loft.front, LAND - 0.02, s[0]), g.at(loft.front, LAND - 0.02, s[1]), g.at(d1, LAND - 0.02, s[1]), normal=UP)
    for j in range(count):
        y, a, b = LAND + rise * (j + 1), spot(run * j), spot(run * (j + 1))
        k.tint(k.oak, BOARDS * 1.1, 0.12)
        k.oak.quad(g.at(d1, y, a - way * 0.025), g.at(d0, y, a - way * 0.025), g.at(d0, y, b), g.at(d1, y, b), normal=UP, long=0)
        k.oak.quad(g.at(d1, y - 0.05, a - way * 0.025), g.at(d0, y - 0.05, a - way * 0.025), g.at(d0, y, a - way * 0.025), g.at(d1, y, a - way * 0.025), normal=-g.z * way, long=0)
        k.oak.brush = k.oak.brush * 0.6
        k.oak.quad(g.at(d1, y - 0.05, a - way * 0.025), g.at(d0, y - 0.05, a - way * 0.025), g.at(d0, y - 0.05, a + way * 0.01), g.at(d1, y - 0.05, a + way * 0.01), normal=-UP, long=0)
        k.oak.quad(g.at(d1, y - rise, a), g.at(d0, y - rise, a), g.at(d0, y - 0.05, a), g.at(d1, y - 0.05, a), normal=-g.z * way, long=0)
    # The walls, as high as the floor. The ceiling goes up with the steps.
    level = lambda t: LAND + max(0.0, t) * rise / run
    ts = [-long, 0.0, *np.linspace(0.70, HEADROOM, 5), *np.linspace(HEADROOM, count * run, 5)[1:]]
    for d, look, m, tone in ((d1, g.x, k.oak, BOARDS * 0.9), (d0, -g.x, k.plaster, LIME * 0.8)):
        k.tint(m, tone, 0.04)
        for t0, t1 in zip(ts, ts[1:]):
            q = [(t0, level(t0) - 0.02), (t1, level(t1) - 0.02), (t1, head(t1)), (t0, head(t0))]
            holes = []
            if m is k.plaster and t0 < 0:
                # Beside the door and over it.
                lo, hi = -HALF - DOOR, -HALF + DOOR
                parts = [((-long, lo), (LAND - 0.02, head(0))), ((hi, 0.0), (LAND - 0.02, head(0))), ((lo, hi), (HEAD, head(0)))]
                for (a, b), (y0, y1) in parts:
                    m.quad(g.at(d, y0, spot(a)), g.at(d, y0, spot(b)), g.at(d, y1, spot(b)), g.at(d, y1, spot(a)), normal=look)
                continue
            m.face([g.at(d, y, spot(t)) for t, y in q], look, [(t, -y) for t, y in q])
    k.tint(k.oak, BOARDS * 0.8, 0.05)
    k.oak.quad(g.at(d1, LAND, start), g.at(d0, LAND, start), g.at(d0, head(0), start), g.at(d1, head(0), start), normal=g.z * way, long=0)
    k.tint(k.oak, BOARDS * 0.55, 0.05)
    for t0, t1 in ((-long, 0.0), (0.0, HEADROOM / 2), (HEADROOM / 2, HEADROOM)):
        k.oak.quad(g.at(d1, head(t0), spot(t0)), g.at(d0, head(t0), spot(t0)), g.at(d0, head(t1), spot(t1)), g.at(d1, head(t1), spot(t1)), normal=-UP, long=0)
    # The sides of the door, and its leaf, which stands open against the wall of boards.
    k.tint(k.oak, OAK * 0.6, 0.05)
    for s, look in ((loft.door[0], g.z), (loft.door[1], -g.z)):
        k.oak.quad(g.at(d0, LAND, s), g.at(loft.front + 0.02, LAND, s), g.at(loft.front + 0.02, HEAD, s), g.at(d0, HEAD, s), normal=look)
    k.oak.quad(g.at(d0, HEAD, loft.door[0]), g.at(loft.front + 0.02, HEAD, loft.door[0]), g.at(loft.front + 0.02, HEAD, loft.door[1]), g.at(d0, HEAD, loft.door[1]), normal=-UP)
    leaf = g.on(d0 - 0.02, LAND, start + way * 0.035, turn=0)
    for i in range(3):
        k.plain(k.oak, leaf, (-0.36 * (i + 1) + 0.004, -0.36 * i), (0.02, HEAD - LAND - 0.04), (-0.022, 0.022), BOARD * 0.6 * k.r.uniform(0.85, 1.15))


def rails(k, g, loft):
    """What frames the hole in the floor, and the rail round it."""
    d0, d1 = loft.front - SHAFT[0], loft.front - SHAFT[1]
    a, b = loft.hole
    dark = a if loft.way > 0 else b
    for p, q in (((d1, a), (d1, b)), ((d1, dark), (d0, dark))):
        k.beam(g.at(p[0], FLOOR - 0.10, p[1]), g.at(q[0], FLOOR - 0.10, q[1]), 0.12, 0.24, DUSTY * 0.9, chip=0, cut=1.2)
    # The wall of the loft stands a little farther in than that of the stair below it.
    k.beam(g.at(loft.front - 0.15, FLOOR + 0.01, a), g.at(loft.front - 0.15, FLOOR + 0.01, b), 0.10, 0.10, DUSTY * 0.9, chip=0, cut=1.2)
    r0 = d1 - 0.05
    for s in np.linspace(a, b, 4):
        k.beam(g.at(r0, FLOOR, s), g.at(r0, FLOOR + 1.05, s), 0.09, 0.09, DUSTY, up=g.z, chip=0.01)
    k.beam(g.at(d0, FLOOR, dark), g.at(d0, FLOOR + 1.05, dark), 0.09, 0.09, DUSTY, up=g.z, chip=0.01)
    for y in (0.55, 1.02):
        k.beam(g.at(r0, FLOOR + y, a), g.at(r0, FLOOR + y, b), 0.06, 0.09, DUSTY, chip=0.01, cut=1.0)
        k.beam(g.at(r0, FLOOR + y, dark), g.at(d0, FLOOR + y, dark), 0.06, 0.09, DUSTY, chip=0.01)
    k.solid(g, (r0 - 0.06, r0 + 0.05), (a, b), (FLOOR, FLOOR + 1.07))
    k.solid(g, (r0 - 0.06, loft.front - 0.18), (dark - 0.05, dark + 0.05), (FLOOR, FLOOR + 1.07))


WET = (OCHRE * 1.25, CREAM, BRICK * 1.2, BLUE * 1.35, OAT, OCHRE * 1.1, WOAD * 1.7, CREAM, MADDER * 1.4, OAT, GOLD, PLUM * 1.35, CREAM, BLUE * 1.3, SAFFRON)


def row(k, g, ends, d, high, foot, wide, dyes, gaps=(), rows=6, slack=0.0, fine=3.4):
    """Lengths of cloth side by side on a pole along the house."""
    s, n = ends[0], 0
    while s < ends[1] - 0.45:
        w = min(k.r.uniform(*wide), ends[1] - s)
        if any(a < s + w and s < b for a, b in gaps):
            s = max(b for a, b in gaps if a < s + w and s < b)
            continue
        f = g.on(d + k.r.uniform(-slack, slack), FLOOR, s, turn=-90)
        k.hanging(f, w, high, k.r.uniform(*foot), dyes[n % len(dyes)] * k.r.uniform(0.94, 1.08), "hooks" if n % 4 != 3 else "thrown", rows=rows, fine=fine)
        s += w + k.r.uniform(0.02, 0.10)
        n += 1


def pole(k, g, s0, s1, d, y, ties, up):
    """A pole on ropes from the beams."""
    k.pole(g.at(d, FLOOR + y + 0.03, s0), g.at(d, FLOOR + y + 0.03, s1), 0.036, OAK * 0.95, n=6, thin=1.0)
    for s in ties:
        if s0 < s < s1:
            k.rope([g.at(d, FLOOR + y + 0.03, s), g.at(d, up(d), s)], 0.013, HEMP)


def tenter(k, g, s0, s1, d, dye, count, foot=0.34, head=2.10):
    """A web of cloth that is stretched to dry on two rails full of hooks. It is as flat as a wall, but between its hooks the
    edges draw in."""
    f = g.on(d, FLOOR, s0, turn=-90)
    long = s1 - s0
    for y in (foot - 0.10, head + 0.10):
        k.beam(f.at(0, y, 0), f.at(long, y, 0), 0.09, 0.13, DUSTY, chip=0.012, cut=1.2)
    for x in np.linspace(0, long, count + 1)[1:-1]:
        k.beam(f.at(x, 0, -0.07), f.at(x, head + 0.30, -0.07), 0.10, 0.10, DUSTY * 0.95, up=f.z, chip=0.01, cut=0.9)
    k.dye(dye, 0.05)
    k.wool.shift = k.r.uniform(0, 1, 2)
    seed = int(k.r.integers(1 << 30))
    n = max(4, round(long / 0.26))
    us, ts = np.linspace(0.05, long - 0.05, 2 * n + 1), np.linspace(0, 1, 6)
    grid, uv, tone = [], [], []
    for j, x in enumerate(us):
        draw = 0.035 * (j % 2)
        line = [(foot + draw) + (head - foot - 2 * draw) * t for t in ts]
        bulge = [0.035 * sin(pi * t) * float(noise([(x * 0.8, t * 1.5, 2.0)], seed)[0]) + 0.012 * float(noise([(x * 3.0, t * 4.0, 5.0)], seed)[0]) for t in ts]
        grid.append([f.at(x, y, 0.055 + z) for y, z in zip(line, bulge)])
        uv.append([(x, (head - foot) * (1 - t)) for t in ts])
        tone.append([(0.92 + 0.10 * float(noise([(x * 0.6, t * 1.2, 8.0)], seed)[0])) * (1 - 0.16 * (1 - t) ** 3) for t in ts])
    k.sheet(grid, uv, tone)
    k.tint(k.iron, IRON * 1.5, 0.05)
    for x in us[::4]:
        for y in (foot - 0.02, head + 0.02):
            k.iron.quad(f.at(x - 0.008, y - 0.035, 0.062), f.at(x + 0.008, y - 0.035, 0.062), f.at(x + 0.008, y + 0.035, 0.062), f.at(x - 0.008, y + 0.035, 0.062), normal=f.z)


def furnish(k, h):
    """All that is within, in a kit of its own."""
    loft, g = LOFTS[h.n], h.g
    boards(k, g, h, loft, FLOOR, BOARD * 0.72)
    walls(k, g, h, loft)
    posts, ties = roof(k, g, h, loft)
    rails(k, g, loft)
    # The cloth stops nobody: one goes through it as through a curtain. What stands on the floor does.
    stop = lambda f, x, z, y: k.solid(f, (-x, x), (-z, z), (0, y))
    for s in ties:
        for d in posts:
            k.solid(g, (d - 0.14, d + 0.14), (s - 0.14, s + 0.14), (FLOOR, EAVE))
    deep = h.W + loft.front
    mid, half = loft.front - deep / 2, deep / 2
    under = lambda d: EAVE - SINK + loft.rise * (1 - abs(d - mid) / half) - 0.42
    tied = lambda d: EAVE - 0.24
    with k.part("ware"):
        # By the louvres: short lengths, with ways through between them.
        if loft.n == 5:
            short, long_, frames = [(0.8, 5.9), (10.6, 15.6), (16.8, 21.2), (22.2, 25.6)], [(6.0, 10.2), (11.4, 15.6), (17.0, 20.9)], [(5.4, 10.8, OCHRE * 1.35), (16.2, 21.6, CREAM)]
        else:
            short, long_, frames = [(2.2, 6.4), (7.6, 12.4)], [(3.0, 9.6), (10.9, 14.7)], [(5.11, 10.22, BRICK * 1.25), (15.33, 20.44, OAT)]
        d = loft.front - 2.15
        for n, (s0, s1) in enumerate(short):
            pole(k, g, s0 - 0.15, s1 + 0.15, d, 2.66, [s0 + 0.2, *ties, s1 - 0.2], tied)
            row(k, g, (s0, s1), d, 2.66, (0.22, 0.55), (0.75, 1.25), WET[3 * n + h.n:] + WET, slack=0.05)
        # Under the ridge: the whole length of a web, folded over a pole high up.
        for n, (s0, s1) in enumerate(long_):
            for side in (-0.75, 0.80):
                d, y = mid + side, 5.35
                pole(k, g, s0 - 0.2, s1 + 0.2, d, y, [s0 + 0.2, *ties, s1 - 0.2], under)
                row(k, g, (s0, s1), d, y, (0.35, 1.3), (0.8, 1.5), WET[5 * n + (4 if side > 0 else 9):] + WET, rows=9, slack=0.10, fine=2.8)
        for s0, s1, dye in frames:
            tenter(k, g, s0 + 0.14, s1 - 0.14, posts[0], dye, 4)
            k.solid(g, (posts[0] - 0.12, posts[0] + 0.12), (s0 + 0.14, s1 - 0.14), (FLOOR, FLOOR + 2.40))
        # Along the back: what is dry, and what is still to go up.
        back = -h.W + 0.10
        for s in ((3.0, 12.6, 20.4) if loft.n == 5 else (4.2, 13.0)):
            for j in range(2):
                k.bale(g.on(back + 0.75, FLOOR, s + j * 1.35, turn=90 + k.r.uniform(-5, 5)), 1.25, 0.90, 0.70)
            k.bale(g.on(back + 0.72, FLOOR + 0.68, s + 0.65, turn=90 + k.r.uniform(-6, 6)), 1.2, 0.86, 0.66)
            stop(g.on(back + 0.75, FLOOR, s + 0.67), 0.52, 1.32, 1.34)
        for s in ((7.6, 16.6) if loft.n == 5 else (8.4, 18.2)):
            k.pile(g.on(back + 0.62, FLOOR, s, turn=90), 3, 1.9, 0.13, (OAT, BLUE, CREAM, BRICK, SAFFRON, OAT))
            k.basket(g.on(back + 0.6, FLOOR, s + 1.5), 0.30, 0.42)
            stop(g.on(back + 0.6, FLOOR, s + 1.5), 0.27, 0.27, 0.46)
        # A table by the louvres where the lengths are looked over.
        s = 12.9 if loft.n == 5 else 3.6
        t = g.on(loft.front - 0.62, FLOOR, s, turn=-90)
        k.board(t, 1.9, 0.72, 0.82)
        stop(t, 0.95, 0.36, 1.1)
        k.rumple(t.on(0.2, 0.82, 0.0), 1.0, 0.66, 0.10, CREAM, over=0.4)
        k.stack(t.on(-0.62, 0.82, 0.28), 0.5, 0.5, 4, (OAT, BRICK, BLUE, CREAM))
    if loft.n == 6:
        # At the end where the stair turns its back: a bench and two bales round a chest, where a few can sit and see both ways out.
        k.chest(g.on(-10.9, FLOOR, 20.6, turn=84), 0.95, 0.50, 0.46)
        for f, x, z, y in ((g.on(-9.75, FLOOR, 20.7, turn=88), 0.85, 0.17, 0.45), (g.on(-10.9, FLOOR, 22.05, turn=4), 0.57, 0.40, 0.58), (g.on(-12.15, FLOOR, 20.4, turn=95), 0.57, 0.40, 0.58)):
            if y < 0.5:
                k.board(f, 2 * x, 2 * z, y)
            else:
                k.bale(f, 2 * x + 0.01, 2 * z, y)
            stop(f, x, z, y)
    # The chimney of the counting room goes up through it.
    c = g.on(mid - 1.4, FLOOR, h.L * 0.7)
    for turn, w, off in ((0, 0.95, 0.40), (180, 0.95, 0.40), (90, 0.80, 0.475), (-90, 0.80, 0.475)):
        k.panel(c.on(0, 0, 0, turn=turn).on(-w / 2, 0, off), w, 7.2, (), LIME * 0.85, step=1.4, z=0.0)
    stop(c, 0.475, 0.40, 7.2)
    for s, d in (((loft.top + loft.way * 0.3), loft.front - 1.66), ((h.L - 1.6) if loft.n == 5 else 1.7, BRIDGE[h.n] + 0.9)):
        k.rope([g.at(d, FLOOR + 2.45, s), g.at(d, EAVE - 0.2, s)], 0.012, HEMP)
        k.lamp(g.on(d, FLOOR + 2.45, s), 0.16, 8.0, 0.8)
    if loft.n == 6:
        # The one that is seen from the yard.
        k.rope([g.at(loft.front - 0.95, FLOOR + 2.40, LAMP), g.at(loft.front - 0.95, EAVE + 0.4, LAMP)], 0.012, HEMP)
        k.lamp(g.on(loft.front - 0.95, FLOOR + 2.40, LAMP), 0.17, 8.0, 0.9)
