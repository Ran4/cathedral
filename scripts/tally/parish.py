"""Round the small church in the north east, which has no saint and no name yet (`lore/places/03`). It is there for the
people by the wall, for carters and small smiths. What it is to live by nobody has settled. Here it has bees: each parish
is a wick of the one flame, and wax is what a wick needs. Clemence Skep, who sells honey in the Wickmarket, wants room for
a second stand of hives before winter, and her family, who have their name from the straw hive, live across the way.

A low wall goes round what is the church's own ground, with a roofed gate where the ways meet. Within it is the wall with
the hives, that looks south, and an old apple tree on crutches. Towards the south the wall ends in a long shed where the
poor may keep wood: twelve bays, and most of them are empty. And beside the way two walls stand a step apart, for the two
who own the ground there have never agreed on whose the step is. An elder has grown up in it.

All places are on the map. The ground of the city that climbs comes from `ground/parish_close.json`.
"""
import json
import sys
from functools import cache
from math import atan2, cos, degrees, hypot, pi, radians, sin
from pathlib import Path

import numpy as np

sys.path.append(str(Path(__file__).resolve().parents[1] / "green"))

import far  # noqa: E402
import wares  # noqa: E402
from approach import HEMP, STRAW, hook  # noqa: E402
from frame import OLD  # noqa: E402
from kit import UP, Arch, Frame, Mason, Side, noise, soiled, stains, unit, vec  # noqa: E402

PLASTER = vec(0.378, 0.306, 0.182)
STONE, MOSSY = vec(1.52, 1.42, 1.24), vec(1.15, 1.20, 0.80)
CUT = vec(0.66, 0.58, 0.46)
TILES = vec(0.86, 0.84, 0.82)
BARK, SPLIT = vec(0.34, 0.30, 0.25), vec(1.0, 0.74, 0.48)
GREY = OLD * 0.46
HIVE = vec(0.300, 0.212, 0.098)
APPLE, ELDER, GRASS, NETTLE = vec(0.068, 0.078, 0.030), vec(0.050, 0.072, 0.034), vec(0.098, 0.102, 0.042), vec(0.052, 0.078, 0.034)

# The wall with the hives, from the church to the gate, and how thick and high it is. It goes down in steps with the ground.
HIVES = ((242.22, -228.0), (241.3, -243.4))
THICK, TALL, STEPS = 0.80, 2.02, 4
# On level ground it goes down in steps as well, though smaller ones, and so does the roof of the shed. Where two lengths
# of a roof lap over each other they would be in one plane otherwise.
STAIR = 0.12
# The gate: its middle, which way one goes in through it, how wide it is, and where the low walls beside it begin and end.
# The way of the wall goes on to the church through it.
GATE, GATE_IN, GATE_WIDE = (237.35, -249.75), (-0.143, 0.990), 2.75
LOW_NORTH = [(241.25, -243.6), (241.0, -246.6), (240.1, -248.7)]
LOW_EAST = [(234.0, -250.9), (231.6, -252.2), (225.2, -254.5), (220.4, -253.9), (216.9, -250.6), (214.6, -245.6), (213.2, -239.0), (212.0, -231.0), (211.1, -223.3)]
# A gap in it with a stone on edge at either side. Grigor Pike, who measures, begins his day under the tree, and would have
# to go all the way round by the gate.
GAP = (213.94, -242.47)
GAP_ENDS = (214.125, -243.42), (213.725, -241.53)
LOW_SOUTH = [GAP_ENDS[1], *LOW_EAST[6:]]
LOW_EASTERN = [*LOW_EAST[:6], GAP_ENDS[0]]
LOW_WEST = [(208.4, -200.2), (210.6, -196.4), (213.6, -193.6), (217.6, -192.52)]
TREE = (229.2, -241.2)
# The shed: the foot of its back wall from end to end, how deep it is, and how full each bay is.
# It lies along the wall of the house that it is told of, so that the rain knows its roof.
SHED = ((210.95, -222.83), (208.15, -203.47))
DEEP, BAYS = 2.25, (1.0, 0.92, 0.0, 0.42, 0.0, 1.0, 0.0, 0.0, 0.78, 0.16, 0.0, 1.0)
# The old well where the ways meet, under a lid.
WELL = (252.0, -245.6)
PAILS = (1.72, -0.55), (1.86, 0.32)
# The two walls beside the way.
MINE, YOURS = ((221.5, -265.0), (209.9, -266.9)), ((221.27, -266.45), (209.67, -268.35))


# Where this is no street but open ground, for the stone of the street ends there: `scripts/gator/plots.tsv`, under `tally`.

# How high `build_city` lays the cobbles, the flags and the bare ground (`src/city/gator.rs`).
COBBLES, FLAGS, EARTH = 0.024, 0.012, -0.035


@cache
def plan():
    return json.loads((Path(__file__).resolve().parents[2] / "lore/places/ombreval_buildings.json").read_text())


@cache
def laid(x, z):
    """The height of what covers the ground at a place of the plan."""
    at = np.array((x, z))
    for road in plan()["roads"]:
        line = np.array(road["points"], float)
        for a, b in zip(line, line[1:]):
            t = min(max((at - a) @ (b - a) / ((b - a) @ (b - a)), 0.0), 1.0)
            if np.hypot(*(at - a - (b - a) * t)) < road["width_m"] / 2:
                return COBBLES
    for site in plan()["sites"]:
        ring, found = site["polygon"], False
        for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
            if (b > z) != (d > z) and x < (c - a) * (z - b) / (d - b) + a:
                found = not found
        if found:
            return FLAGS
    return EARTH


class Land:
    """The ground of a city, by the floor of the house that all this is told of."""

    def __init__(self, h, city):
        self.middle, self.flat, self.bank, self.lift = h.street.middle, city == 1, h.street.bank, h.under["lift"]
        self.site = h.street.ground["site"]
        self.high = np.array(self.site["h"])

    def y(self, x, z):
        if self.flat:
            return self.bank
        u, v = x - self.site["x0"], z - self.site["z0"]
        i, j = min(max(int(u), 0), self.high.shape[0] - 2), min(max(int(v), 0), self.high.shape[1] - 2)
        a, b, q = u - i, v - j, self.high
        return float((q[i, j] * (1 - a) + q[i + 1, j] * a) * (1 - b) + (q[i, j + 1] * (1 - a) + q[i + 1, j + 1] * a) * b) + self.bank - self.lift

    def skin(self, x, z):
        """What one sees of the ground here: the cobbles of a street, the flags of a site or the bare earth, by the
        heights that the game lays them at. Close to an edge it is the lower one, so that nothing hangs in the air."""
        return self.y(x, z) - self.bank + min(laid(x + a, z + b) for a in (-0.5, 0.0, 0.5) for b in (-0.5, 0.0, 0.5))

    def on(self, x, z, up=0.0):
        return vec(x - self.middle[0], self.skin(x, z) + up, z - self.middle[1])

    def at(self, x, z, up=0.0):
        return vec(x - self.middle[0], self.y(x, z) + up, z - self.middle[1])

    def under(self, p):
        """The ground under a corner of a mesh."""
        return self.y(p[0] + self.middle[0], p[2] + self.middle[1])

    def side(self, a, b, toward=None):
        """The upright plane from one place to another. Its heights are those of the floor. It looks towards a place."""
        along = unit(vec(b[0] - a[0], 0, b[1] - a[1]))
        out = vec(-along[2], 0, along[0])
        if toward is not None and out @ vec(toward[0] - a[0], 0, toward[1] - a[1]) < 0:
            out = -out
        return Side(vec(a[0] - self.middle[0], 0, a[1] - self.middle[1]), along, out)

    def frame(self, x, z, turn=0.0, up=0.0):
        f = Frame(turn=turn)
        f.o = self.at(x, z, up)
        return f


def stop(k, land, ring, low, high):
    """What stops a body, by its corners on the map."""
    k.told.append(("thing", low, high, *(e for x, z in ring for e in (x - land.middle[0], z - land.middle[1]))))


def strip(a, b, thick, more=0.0):
    """The corners of a piece of a wall, and so much more at both ends."""
    a, b = np.array(a, float), np.array(b, float)
    way = (b - a) / np.linalg.norm(b - a)
    a, b = a - way * more, b + way * more
    side = np.array((-way[1], way[0])) * thick / 2
    return [a + side, b + side, b - side, a - side]


def on_map(land, *points):
    return [(q[0] + land.middle[0], q[2] + land.middle[1]) for q in points]


def around(x, z, size, n=8):
    """The corners of something round. A circle of `size` lies in them."""
    far_ = size / cos(pi / n)
    return [(x + far_ * cos(2 * pi * (i + 0.5) / n), z + far_ * sin(2 * pi * (i + 0.5) / n)) for i in range(n)]


def along(line, step):
    """Places along a line on the map, no farther apart than `step`, with how far it is to each."""
    out, run = [], 0.0
    for a, b in zip(line, line[1:]):
        a, b = np.array(a, float), np.array(b, float)
        long = np.linalg.norm(b - a)
        n = max(1, round(long / step))
        out += [(a + (b - a) * i / n, run + long * i / n) for i in range(n)]
        run += long
    return out + [(np.array(line[-1], float), run)]


def close_stone(k, m, f, x, y, z, tone):
    """A stone that stands close against others. Its corners are in its neighbours, and there it would be black: its light is
    taken before the middle of each face."""
    k.tint(m, tone, 0.10)
    c = lambda a, b, d: f.at(x[a], y[b], z[d])
    for way, q in (((-1, 0, 0), ((0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 1, 0))), ((1, 0, 0), ((1, 0, 0), (1, 0, 1), (1, 1, 1), (1, 1, 0))), ((0, 1, 0), ((0, 1, 0), (1, 1, 0), (1, 1, 1), (0, 1, 1))),
                   ((0, 0, -1), ((0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0))), ((0, 0, 1), ((0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)))):
        ring, out = [c(*e) for e in q], f.way(*way)
        middle = sum(ring) / 4
        m.quad(*ring, normal=out, probes=[middle + (e - middle) * 0.5 + out * 0.09 + UP * 0.03 for e in ring])


def low_wall(k, land, line, high, thick, r, base=STONE, cap="cocks", seed=5, step=1.1, solid=True):
    """A wall of field stones that follows the ground, with a row of upright stones on it or flat ones."""
    m = k.stone
    places = along(line, step)
    p = np.array([q for q, _ in places])
    way = np.gradient(p, axis=0)
    way /= np.linalg.norm(way, axis=1)[:, None]
    side = np.stack([-way[:, 1], way[:, 0]], 1)
    top = [land.y(*q) + high + r.uniform(-0.04, 0.04) for q in p]
    foot = [land.y(*q) for q in p]
    body = lambda i, e, y: vec(p[i][0] + side[i][0] * e - land.middle[0], y, p[i][1] + side[i][1] * e - land.middle[1])
    m.shift = r.uniform(0, 1, 2)
    lean = 0.055
    for e in (1, -1):
        rows = [(-0.35, 0.0), (0.0, 0.0), (0.5, lean * 0.5), (1.0, lean)]
        grid = np.array([[body(i, e * (thick / 2 - inset), foot[i] + t if t <= 0 else foot[i] + (top[i] - foot[i]) * t) for t, inset in rows] for i in range(len(p))])
        tone = soiled(stains(grid.reshape(-1, 3), max(top), None, seed)).reshape(len(p), len(rows), 3)
        for i in range(len(p) - 1):
            out = vec(side[i][0] + side[i + 1][0], 0, side[i][1] + side[i + 1][1]) * e
            for j in range(len(rows) - 1):
                c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                m.brush = base
                m.face([grid[a, b] for a, b in c], out, [(places[a][1], -grid[a, b][1]) for a, b in c], tones=[tone[a, b] * (0.80 if b < 2 else 1.0) for a, b in c], probes=[grid[a, b] + unit(out) * 0.05 for a, b in c])
    for i, e in ((0, -1), (len(p) - 1, 1)):
        out = vec(way[i][0], 0, way[i][1]) * e
        m.brush = base * 0.95
        edge = [(-0.35, thick / 2), (0.0, thick / 2), (high, thick / 2 - lean)]
        ring = [(d, t) for t, d in edge] + [(-d, t) for t, d in edge[::-1]]
        m.face([body(i, d, foot[i] + t if t < high else top[i]) for d, t in ring], out, [(d, -t) for d, t in ring])
    # What lies on it.
    total, s = places[-1][1], 0.04
    ss = [q for _, q in places]
    if cap == "cocks":
        # The bed that they stand in, so that nothing shines through between their feet.
        m.brush, half = base * 0.52, thick / 2 - lean - 0.03
        for i in range(len(p) - 1):
            a, b, c, d = (body(j, e * half, top[j] + 0.13) for j, e in ((i, 1), (i + 1, 1), (i + 1, -1), (i, -1)))
            m.quad(a, b, c, d, normal=UP)
            for q, w, e in ((a, b, 1), (d, c, -1)):
                m.quad(q - UP * 0.16, w - UP * 0.16, w, q, normal=vec(side[i][0], 0, side[i][1]) * e)
    tall, lying = 0.22, 0
    while s < total - 0.05:
        long = r.uniform(0.10, 0.19) if cap == "cocks" else r.uniform(0.42, 0.85)
        if cap == "cocks":
            # Here and there some have fallen over, and lie.
            lying = lying - 1 if lying > 0 else int(r.integers(1, 3)) if r.random() < 0.02 else 0
            long = r.uniform(0.24, 0.34) if lying else long
        long = min(long, total - s)
        mid = s + long / 2
        x, z = np.interp(mid, ss, p[:, 0]), np.interp(mid, ss, p[:, 1])
        turn = degrees(atan2(-np.interp(mid, ss, way[:, 1]), np.interp(mid, ss, way[:, 0])))
        slope = degrees(atan2(np.interp(mid + 0.4, ss, top) - np.interp(mid - 0.4, ss, top), min(mid + 0.4, total) - max(mid - 0.4, 0)))
        f = land.frame(x, z, turn)
        f.o[1] = np.interp(mid, ss, top)
        tone = base * r.uniform(0.72, 1.06) if r.random() < 0.7 else MOSSY * r.uniform(0.7, 1.0)
        if cap == "cocks":
            # On edge and close together, all leaning the same way. None is a third higher than the one beside it.
            tall = float(np.clip(tall * r.uniform(0.84, 1.19), 0.17, 0.27))
            half = thick / 2 - lean + r.uniform(0.0, 0.035)
            high_, roll = (0.13, slope + r.uniform(-3, 3)) if lying else (tall, slope - 8 + r.uniform(-1.2, 1.2))
            close_stone(k, m, f.on(roll=roll, pitch=r.uniform(-2, 2)), (-long / 2 - 0.006, long / 2 + 0.006), (-0.06, high_), (-half, half), tone)
        else:
            half = thick / 2 + r.uniform(0.0, 0.05)
            k.plain(m, f.on(roll=slope + r.uniform(-1.5, 1.5), turn=r.uniform(-2, 2)), (-long / 2 + 0.006, long / 2 - 0.006), (-0.03, r.uniform(0.07, 0.11)), (-half, half), tone)
        s += long
    if solid:
        for a, b in zip(line, line[1:]):
            ends = [land.y(*a), land.y(*b)]
            # A little more, for it is mitred where it turns.
            stop(k, land, strip(a, b, thick + 0.08, 0.09), min(ends) - 0.5, max(ends) + high + (0.42 if cap == "cocks" else 0.16))


def low_wall_afar(k, land, line, high, thick, base=STONE):
    places = [q for q, _ in along(line, 5.0)]
    for a, b in zip(places, places[1:]):
        ring = strip(a, b, thick)
        up = lambda q, y: vec(q[0] - land.middle[0], y, q[1] - land.middle[1])
        ya, yb = land.y(*a), land.y(*b)
        for (p, q, yp, yq), e in (((ring[0], ring[1], ya, yb), 1), ((ring[3], ring[2], ya, yb), -1)):
            out = vec(*((ring[0] - ring[3]) * e).tolist()[:1], 0, ((ring[0] - ring[3]) * e)[1])
            k.stone.brush, k.stone.shift = base * 0.80, np.zeros(2)
            k.stone.quad(up(p, yp - 0.2), up(q, yq - 0.2), up(q, yq + high + 0.1), up(p, yp + high + 0.1), normal=out)
        for (p, q, y), at, on in (((ring[0], ring[3], ya), places[0], a), ((ring[1], ring[2], yb), places[-1], b)):
            # The two ends of the wall.
            if on is at:
                k.stone.brush = base * 0.76
                out = (a - b) if on is a else (b - a)
                k.stone.quad(up(p, y - 0.2), up(q, y - 0.2), up(q, y + high + 0.1), up(p, y + high + 0.1), normal=vec(out[0], 0, out[1]))
        k.stone.brush = base * 0.85
        k.stone.quad(up(ring[0], ya + high + 0.12), up(ring[1], yb + high + 0.12), up(ring[2], yb + high + 0.12), up(ring[3], ya + high + 0.12), normal=UP)


def leaves(m, centre, size, n, tone, r, big=(0.20, 0.34), flat=0.62):
    """A cloud of leaves round a place: each is a small folded piece, turned mostly outwards. Light gets in from outside."""
    way = r.normal(size=(n, 3))
    way /= np.linalg.norm(way, axis=1)[:, None]
    deep = r.uniform(0.50, 0.92, n) ** 0.6
    for w, t in zip(way, deep):
        p = centre + w * size * t
        out = unit(w * vec(1, 1, 1) + UP * 0.35 + r.normal(size=3) * 0.45)
        x = unit(np.cross(out, r.normal(size=3)))
        y = np.cross(out, x)
        a, b = r.uniform(*big) / 2, r.uniform(*big) / 2 * flat
        light = (0.45 + 0.55 * t) * (0.80 + 0.35 * max(0.0, w[1])) * r.uniform(0.75, 1.25)
        m.brush, m.shift = tone * light / PLASTER * vec(1 + r.uniform(-0.12, 0.28), 1, 1), r.uniform(0, 1, 2)
        ring = [p - x * a, p - y * b, p + x * a, p + y * b]
        m.face(ring, out, [(-a, 0), (0, b), (a, 0), (0, -b)], [unit(w + UP * 0.3)] * 4, probes=[centre + w * size * 1.15] * 4)


def limb(k, points, thick, base, n=6):
    """A branch through some places, thinner towards its end."""
    for i, (a, b) in enumerate(zip(points, points[1:])):
        t = i / (len(points) - 1)
        r0, r1 = thick[0] + (thick[1] - thick[0]) * t, thick[0] + (thick[1] - thick[0]) * (t + 1 / (len(points) - 1))
        k.pole(a, b + unit(b - a) * 0.02, r0, base, n=n, thin=r1 / r0, ends=i == len(points) - 2, spread=0.08)


# The masses of its leaves, how large they are, and from how far up its limb leaves the stem. It leans
# towards the way, and that is the heavy side: without the crutch it would have come down.
CROWN = [
    ((3.25, 3.15, 1.05), 1.40, 1.75), ((2.10, 3.75, 2.05), 1.35, 1.75), ((2.05, 4.35, -0.20), 1.50, 2.25), ((0.55, 3.85, 2.35), 1.15, 2.05),
    ((0.35, 5.05, 0.55), 1.45, 2.95), ((1.75, 3.45, -1.95), 1.10, 2.25), ((-0.75, 4.75, -1.00), 1.30, 2.95), ((-1.55, 3.95, 0.75), 1.10, 2.60),
    ((-2.60, 3.30, -0.70), 0.90, 2.05), ((-0.95, 3.65, -2.05), 0.85, 2.60),
]
# The stem, from its foot to its top.
STEM = ((-0.75, -0.15, 0.0), (-0.55, 0.60, 0.05), (-0.15, 1.30, 0.0), (0.05, 2.00, 0.05), (0.02, 2.55, 0.02), (0.12, 3.10, -0.08))
# Where the crutches stand by it, and where they hold it.
CRUTCHES = ((2.75, 1.35), (2.05, 2.95, 0.78)), ((-2.65, -1.0), (-1.95, 2.72, -0.52))


def spray(k, top, drop, r):
    """A twig that hangs down with its leaves. It is of the same as they are, for nobody is stopped by it."""
    m = k.plaster
    end = top - UP * drop + vec(r.uniform(-0.12, 0.12), 0, r.uniform(-0.12, 0.12))
    m.brush = BARK * vec(0.10, 0.09, 0.08) / PLASTER
    m.face([top - vec(0.012, 0, 0), top + vec(0.012, 0, 0), end], vec(0, 0, 1), [(0, 0), (0.02, 0), (0.01, drop)], probes=[top + UP * 0.6] * 3)
    for t in np.linspace(0.05, 1.0, 20):
        way = unit(r.normal(size=3) * vec(1, 0.35, 1))
        p = top + (end - top) * t + way * r.uniform(0.02, 0.17) * (1.15 - 0.6 * t)
        x, y = unit(np.cross(way, UP) + r.normal(size=3) * 0.2), unit(-UP + way * 0.45 + r.normal(size=3) * 0.15)
        a, b = r.uniform(0.055, 0.085), r.uniform(0.085, 0.14)
        m.brush, m.shift = APPLE * r.uniform(0.65, 1.15) / PLASTER * vec(1 + r.uniform(-0.1, 0.3), 1, 1), r.uniform(0, 1, 2)
        m.face([p - x * a, p + y * b, p + x * a, p - y * b], unit(way + UP * 0.2), [(-a, 0), (0, b), (a, 0), (0, -b)], [unit(way + UP * 0.4)] * 4, probes=[p + way * 0.7 + UP * 0.2] * 4)


def apple_tree(k, land, r):
    """An old apple tree that would have fallen long ago. Two forked poles hold up its limbs."""
    f = land.frame(*TREE, turn=20)
    at = lambda x, y, z: f.at(x, y, z)
    limb(k, [at(*q) for q in STEM], (0.27, 0.10), BARK, 8)
    for q in (0.0, 1.9, 3.7, 5.0):
        k.pole(at(-0.75 + 0.14 * cos(q), 0.12, 0.14 * sin(q)), at(-0.75 + 0.52 * cos(q), -0.10, 0.52 * sin(q)), 0.10, BARK * 0.9, n=5, thin=0.4)
    heights = [q[1] for q in STEM]
    for c, size, up in CROWN:
        c = np.array(c)
        root = vec(*(np.interp(up, heights, [q[i] for q in STEM]) for i in range(3)))
        # Out from the stem first and then up, more so the lower it begins.
        middle = root + (c - root) * vec(0.52, 0.66 if up < 2.2 else 0.50, 0.52)
        limb(k, [at(*root), at(*middle), at(*(c - UP * 0.15))], (0.135 if up < 2.2 else 0.10, 0.03), BARK * 1.05, 5)
        for _ in range(3):
            # It ends among the leaves.
            way = r.normal(size=3) * 0.45
            tip = c + way * min(1.0, 0.62 / np.linalg.norm(way)) * vec(size, size * 0.72, size)
            tip[1] = max(tip[1], 2.95)
            limb(k, [at(*(middle + (c - middle) * 0.6)), at(*tip)], (0.035, 0.012), BARK, 4)
        leaves(k.plaster, at(*c), vec(size, size * 0.72, size), int(300 * size**2), APPLE, r)
        # Its lower edge is broken: at the outside the twigs hang.
        far_out = hypot(c[0], c[2])
        for _ in range(int(round(size * (4.5 if far_out > 1.9 else 2.0)))):
            t = atan2(c[2], c[0]) + r.uniform(-1.5, 1.5)
            reach = size * r.uniform(0.55, 0.86)
            spray(k, at(*(c + vec(cos(t) * reach, -size * 0.72 * (1 - (reach / size) ** 2) ** 0.5 * 0.75, sin(t) * reach))), r.uniform(0.40, 0.66), r)
        for _ in range(int(3 + 3 * size)):
            w = unit(r.normal(size=3) * vec(1, 0.6, 1) - UP * 0.35)
            q = at(*c) + w * size * vec(0.90, 0.66, 0.90)
            k.plaster.brush = (vec(0.200, 0.070, 0.030) if r.random() < 0.6 else vec(0.200, 0.150, 0.045)) * r.uniform(0.8, 1.2) / PLASTER
            ball(k.plaster, q, 0.042)
    # The crutches.
    for (x, z), (tx, ty, tz) in CRUTCHES:
        foot, head = at(x, 0, z), at(tx, ty, tz)
        foot[1] = land.under(foot) - 0.1
        k.pole(foot, head, 0.055, GREY * 1.5, n=6, thin=0.85)
        side = unit(np.cross(head - foot, UP)) * 0.16
        for e in (-1, 1):
            k.pole(head - unit(head - foot) * 0.10, head + side * e + unit(head - foot) * 0.20, 0.036, GREY * 1.5, n=5)
        a, b = on_map(land, foot, head)
        stop(k, land, strip(a, b, 0.16, 0.10), foot[1] - 0.3, foot[1] + 3.0)
    # What has come down.
    for _ in range(16):
        a, d = r.uniform(0, 2 * pi), r.uniform(0.7, 3.2)
        x, z = TREE[0] + d * cos(a), TREE[1] + d * sin(a)
        k.plaster.brush = vec(0.150, 0.070, 0.028) * r.uniform(0.6, 1.2) / PLASTER
        ball(k.plaster, land.on(x, z, 0.034), 0.040)
    # The stem leans, and its limbs begin over the heads of all but the tallest.
    stem = f.o[1]
    (a, _), (b, _) = ((q, 0) for q in on_map(land, at(-0.75, 0, 0), at(0.05, 0, 0.05)))
    stop(k, land, strip(a, b, 0.62, 0.36), stem - 0.4, stem + 2.3)
    stop(k, land, around(*b, 1.70), stem + 1.85, stem + 3.2)


def ball(m, p, size, n=5):
    """A small round thing."""
    rows = [(0.0, -1.0), (0.85, -0.45), (0.95, 0.30), (0.0, 0.92)]
    turn = [(cos(2 * pi * k / n), sin(2 * pi * k / n)) for k in range(n)]
    for (r0, y0), (r1, y1) in zip(rows, rows[1:]):
        for k in range(n):
            (a, b), (c, d) = turn[k], turn[(k + 1) % n]
            q = [vec(a * r0, y0, b * r0), vec(c * r0, y0, d * r0), vec(c * r1, y1, d * r1), vec(a * r1, y1, b * r1)]
            q = [e for i, e in enumerate(q) if not any(np.allclose(e, o) for o in q[:i])]
            m.face([p + e * size for e in q], sum(q), [(0, 0)] * len(q), [unit(e) for e in q], probes=[p + UP * size * 2] * len(q))


def tuft(k, land, x, z, tall, r, tone=GRASS, blades=9, wide=0.016):
    """A tuft of long grass. The plaster of the city is seen from both sides, so each blade is one face."""
    p, m = land.on(x, z, -0.03), k.plaster
    for _ in range(blades):
        a, lean = r.uniform(0, 2 * pi), r.uniform(0.15, 0.65)
        out, high = vec(cos(a), 0, sin(a)), tall * r.uniform(0.6, 1.15)
        foot = p + out * r.uniform(0.0, 0.09)
        x_ = vec(-sin(a), 0, cos(a)) * wide * r.uniform(0.7, 1.4)
        tip = foot + UP * high + out * high * lean
        light = r.uniform(0.7, 1.35)
        m.brush = tone * light / PLASTER * vec(1 + r.uniform(0, 0.5), 1, 1)
        m.face([foot - x_, foot + x_, tip], unit(out + UP * 0.9), [(0, 0), (0.02, 0), (0.01, -high)], tones=[0.55, 0.55, 1.15], probes=[foot + UP * 0.45] * 3)


def nettle(k, land, x, z, tall, r):
    """A nettle: a stalk with leaves in pairs."""
    p = land.on(x, z, -0.03)
    top = p + UP * tall + vec(r.uniform(-0.1, 0.1), 0, r.uniform(-0.1, 0.1))
    m = k.plaster
    m.brush = NETTLE * vec(1.5, 1.1, 0.9) / PLASTER
    for x_ in (vec(0.009, 0, 0), vec(0, 0, 0.009)):
        m.face([p - x_, p + x_, top], unit(vec(x_[2], 0, x_[0])), [(0, 0), (0.02, 0), (0.01, -tall)], probes=[p + UP * 0.5] * 3)
    for i in range(int(tall / 0.10)):
        t = (i + 1.5) / (tall / 0.10 + 1)
        q, a = p + (top - p) * t, i * 1.6 + r.uniform(-0.2, 0.2)
        for e in (0, pi):
            out = vec(cos(a + e), -0.35, sin(a + e))
            side = vec(-sin(a + e), 0, cos(a + e)) * 0.030 * (1.15 - t * 0.5)
            m.brush = NETTLE * r.uniform(0.7, 1.35) / PLASTER
            tip = q + out * 0.125 * (1.15 - t * 0.6)
            m.face([q, (q + tip) / 2 - side, tip, (q + tip) / 2 + side], UP + out * 0.4, [(0, 0), (0.05, 0.03), (0.1, 0), (0.05, -0.03)], probes=[q + UP * 0.5 + out * 0.2] * 4)


def skep(k, f, r, wide=0.235, high=0.40, tone=1.0, hackle=False):
    """A hive of coiled straw, with its small door at the foot."""
    m, n, coils = k.rope_batch, 12, 9
    # As light as the plain material goes, for it stands in a hole and one has to see it from the way.
    base = HIVE * tone / far.ALBEDO["rope"]
    for i in range(coils):
        t0, t1 = i / coils, (i + 1) / coils
        round_ = lambda t: wide * (1 - max(0.0, (t - 0.42) / 0.58) ** 2.3) ** 0.5
        a, b, mid = round_(t0), round_(min(t1, 0.995)), round_((t0 + t1) / 2)
        k.tint(m, base * r.uniform(0.82, 1.08), 0.05)
        k.lathe(m, f, [(max(a - 0.004, 0.0), high * t0), (mid + 0.012, high * (t0 + t1) / 2), (max(b - 0.004, 0.0), high * t1)], n)
    k.dark.brush = vec(0.20, 0.16, 0.12)
    out = lambda x, y, d=0.018: f.at(x, y, wide + d - 0.35 * x * x / wide)
    k.dark.face([out(-0.045, 0.0), out(0.045, 0.0), out(0.045, 0.030), out(0.0, 0.052), out(-0.045, 0.030)], f.z, [(0, 0)] * 5)
    if hackle:
        # A hood of straw against the rain, tied at the top.
        k.tint(m, base * 0.86, 0.06)
        k.lathe(m, f, [(wide + 0.085, high * 0.42), (wide + 0.02, high * 0.80), (0.075, high * 1.27), (0.048, high * 1.34), (0.080, high * 1.47), (0.0, high * 1.45)], 10)
        k.lashing(f.at(0, high * 1.33, 0), f.y, 0.054, 0.035, HEMP)
        for i in range(18):
            t = 2 * pi * i / 18 + r.uniform(-0.1, 0.1)
            way = f.way(cos(t), 0, sin(t))
            p = f.at(0, high * 0.42, 0) + way * (wide + 0.08)
            k.tint(m, base * r.uniform(0.7, 1.0), 0.05)
            m.face([p + f.way(-sin(t), 0, cos(t)) * 0.035, p - f.way(-sin(t), 0, cos(t)) * 0.035, p + way * 0.03 - UP * r.uniform(0.05, 0.12)], way, [(0, 0), (0.07, 0), (0.03, 0.1)])


# Where the hives stand in the steps of their wall, along each of them, and which of them have a hood, no hive or an old one.
NICHES = ((1.02, 2.86), (1.16, 3.00), (1.02, 2.86), (1.10,))
HOODED, EMPTY, WORN = {1, 4}, {2}, {5}
HOLE = (0.33, 0.62, 0.30)


def hive_steps(land):
    """The pieces of the wall: its side, that looks into the garth, how long it is, its foot and its top."""
    a, b = (np.array(q) for q in HIVES)
    for n in range(STEPS):
        p, q = a + (b - a) * n / STEPS, a + (b - a) * (n + 1) / STEPS
        ys = [land.y(*(p + (q - p) * t)) for t in (0, 0.5, 1)]
        yield n, land.side(p, q, (230.0, -238.0)), float(np.linalg.norm(q - p)), min(ys), max(ys) + land.flat * STAIR * (STEPS - 1 - n), p, q


def hives(k, land, wood, r):
    """The wall with the hives. Each stands in a hole of its own, out of the rain and the north wind."""
    mason, count = Mason(k), 0
    half, rise, spring = HOLE
    for n, s, long, low, high, p, q in hive_steps(land):
        front, back, top, sill = s.moved(THICK / 2), Side(s.at(0, 0, -THICK / 2), s.along, -s.out), high + TALL, high + 0.66
        holes = [Arch(u, sill + spring, half, rise - spring) for u in NICHES[n]]
        us = sorted({*np.linspace(0, long, 7), *(e for hole in holes for t in np.linspace(pi, 0, 9) for e in (hole.at(t)[0],))})
        shift = r.uniform(0, 1, 2)
        tones = lambda pts: 0.55 + 0.60 * soiled(stains(np.array(pts), top, None, 3 + n))
        for u, v in zip(us, us[1:]):
            if v - u < 1e-4:
                continue
            hole = next((e for e in holes if e.u - half - 1e-6 <= u and v <= e.u + half + 1e-6), None)
            arc = lambda x: hole.y + hole.b * max(0.0, 1 - ((x - hole.u) / half) ** 2) ** 0.5
            under = ((low - 0.35,) * 2, (low + 0.15,) * 2), ((low + 0.15,) * 2, (sill - 0.28,) * 2)
            for lows, highs in (*under, ((sill - 0.28,) * 2, (sill,) * 2), ((arc(u), arc(v)), (top,) * 2)) if hole else (*under, ((sill - 0.28,) * 2, (sill + 0.4,) * 2), ((sill + 0.4,) * 2, (top,) * 2)):
                ring = [(u, lows[0]), (v, lows[1]), (v, highs[1]), (u, highs[0])]
                pts = [front.at(*e) for e in ring]
                k.stone.brush, k.stone.shift = STONE, shift
                k.stone.face(pts, s.out, [(a, -b) for a, b in ring], tones=list(tones(pts)), probes=[e + s.out * 0.17 - UP * 0.12 * (b > sill - 0.01) for e, (_, b) in zip(pts, ring)])
        mason.wall(k.stone, back, (0, long), (low - 0.35, top), step=1.0, base=STONE * 0.94, top=top, foot=low, seed=9 + n)
        for e, way in ((0, -1), (long, 1)):
            end = Side(s.at(e, 0, 0), s.out, s.along * way)
            mason.wall(k.stone, end, (-THICK / 2, THICK / 2), (low - 0.35, top), step=1.0, base=STONE * 0.94, top=top, foot=low, seed=19 + n)
        for hole in holes:
            # The hole itself, and the stones round it.
            line = [hole.at(t) for t in np.linspace(pi, 0, 9)]
            line = [(hole.u - half, sill)] + line + [(hole.u + half, sill)]
            deep = 0.56
            for (a, b), (c, d) in zip(line, line[1:]):
                k.stone.brush = STONE * 0.72
                mid = vec((a + c) / 2 - hole.u, (b + d) / 2 - (sill + 0.25), 0)
                k.stone.quad(front.at(a, b), front.at(c, d), front.at(c, d, -deep), front.at(a, b, -deep), normal=-(s.along * mid[0] + UP * mid[1]))
            k.stone.brush = STONE * 0.6
            k.stone.face([front.at(a, b, -deep) for a, b in line], s.out, [(a, -b) for a, b in line])
            mason.ring(front, hole, (0.0, 0.15), (-0.03, 0.035), 7, CUT, legs=spring - 0.02)
            k.block(front.frame(hole.u, sill, 0), (-half - 0.17, half + 0.17), (-0.14, 0.0), (-deep, 0.13), CUT * 1.05, 0.02, skip="b")
            f = front.frame(hole.u, sill + 0.002, -0.20)
            if count in EMPTY:
                # Only the ring that it stood in is left, and some straw.
                k.tint(k.rope_batch, STRAW * 0.6 / far.ALBEDO["rope"], 0.05)
                k.lathe(k.rope_batch, f, [(0.235, 0.0), (0.245, 0.022), (0.215, 0.040), (0.195, 0.01)], 12)
            else:
                skep(k, f.on(turn=r.uniform(-8, 8)), r, tone=0.62 if count in WORN else r.uniform(0.88, 1.0), hackle=count in HOODED)
            count += 1
        # A small roof of tiles, that hangs over on both sides.
        eave, ridge, wide, roofs = top - 0.02, top + 0.33, THICK / 2 + 0.17, []
        ends = (-0.07, long + 0.07)
        for way in (1, -1):
            t = Side(s.at(0, 0, 0), s.along, s.out * way)
            roofs.append(wood.slope(t.at(ends[0], eave, wide), t.at(ends[1], eave, wide), t.at(ends[1], ridge, 0), t.at(ends[0], ridge, 0), sag=0.02, step=1.3, rolls=0.42, base=TILES, seed=41 + n * 2 + way, verge="lr"))
        wood.ridge(s.at(ends[0], ridge + 0.02, 0), s.at(ends[1], ridge + 0.02, 0), r=0.12, base=TILES * 0.95, sag=0.02, roofs=roofs)
        for e, way in ((0.0, -1), (long, 1)):
            k.stone.brush = STONE * 0.8
            k.stone.face([s.at(e + 0.02 * way, top - 0.05, -THICK / 2), s.at(e + 0.02 * way, top - 0.05, THICK / 2), s.at(e + 0.02 * way, ridge - 0.03, 0)], s.along * way, [(0, 0), (THICK, 0), (THICK / 2, -0.35)])
        stop(k, land, strip(p, q, THICK + 0.58, 0.10), low - 0.5, ridge + 0.2)


def sheaf(k, f, base, r):
    """A bundle of long straw with a string round its middle. It is thinnest there, and its ends are ragged."""
    m, n = k.rope_batch, 21
    for way in (1, -1):
        for i in range(n):
            a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
            at = lambda t, x, size: f.at(x * way, sin(t) * size, cos(t) * size)
            long, size = r.uniform(0.36, 0.52), r.uniform(0.095, 0.130)
            k.tint(m, base * r.uniform(0.55, 1.45) * vec(1, r.uniform(0.94, 1.04), r.uniform(0.80, 1.05)), 0.04)
            ring = [at(a, 0.0, 0.066), at(b, 0.0, 0.066), at(b, long, size * 0.95), at(a, long + r.uniform(-0.05, 0.05), size)]
            m.quad(*ring, normal=ring[0] + ring[2] - 2 * f.o)
            # The straws in the end of it, a little further in.
            k.tint(m, base * r.uniform(0.35, 0.8), 0.04)
            m.face([f.at(0.33 * way, 0, 0), at(a, 0.36, 0.11), at(b, 0.36, 0.11)], f.x * way, [(0, 0), (0.1, 0), (0.1, 0.05)])
    k.lashing(f.at(0, 0, 0), f.x, 0.074, 0.05, HEMP * 0.8)


def maker(k, land, r):
    """A hive that is half made, on a stool before the wall, with the straw that it is coiled of."""
    f = land.frame(238.2, -236.4, 12)
    f.o = land.on(238.2, -236.4)
    for t in (0.4, 2.5, 4.6):
        k.pole(f.at(0.17 * cos(t), -0.03, 0.17 * sin(t)), f.at(0.11 * cos(t), 0.40, 0.11 * sin(t)), 0.022, GREY * 1.6, n=5)
    k.tint(k.oak, GREY * 1.9, 0.05)
    k.lathe(k.oak, f, [(0.0, 0.395), (0.19, 0.395), (0.19, 0.435), (0.0, 0.437)], 10)
    stop(k, land, strip(*on_map(land, f.at(0, 0, 0), f.at(0.40, 0, 0.17)), 0.80, 0.36), f.o[1] - 0.3, f.o[1] + 0.75)
    stop(k, land, strip((237.25, -235.45), (238.15, -235.65), 1.44, 0.22), f.o[1] - 0.4, f.o[1] + 0.6)
    g = f.on(0, 0.437, 0)
    m, base = k.rope_batch, HIVE * 0.96 / far.ALBEDO["rope"]
    for i in range(5):
        k.tint(m, base * r.uniform(0.92, 1.08), 0.04)
        k.lathe(m, g, [(0.222, 0.042 * i), (0.244, 0.042 * i + 0.021), (0.222, 0.042 * (i + 1))], 12)
        k.lathe(m, g, [(0.205, 0.042 * (i + 1)), (0.200, 0.042 * i)], 12)
    # The end of the coil hangs down to the straw on the ground.
    k.rope([g.at(0.225, 0.20, 0.03), g.at(0.36, 0.10, 0.10), g.at(0.40, -0.20, 0.16), g.at(0.52, -0.425, 0.22)], 0.018, base=base, n=5)
    for i in range(3):
        h = Frame(turn=30 + 25 * i)
        h.o = land.on(237.8 - 0.13 * i, -235.55 - 0.05 * i, 0.10 + 0.14 * (i == 2))
        sheaf(k, h, base * 0.62, r)


def beside_gate(land, s):
    """Where the low walls meet the posts of the gate, on the map: towards the hives, and away from them."""
    ends = (s.at(way * (GATE_WIDE / 2 + 0.36), 0, 0) for way in (-1, 1))
    return sorted(((q[0] + land.middle[0], q[2] + land.middle[1]) for q in ends), reverse=True)


def gate_leaf(land, s, base):
    """The leaf of the gate stands open into the garth, by the wall on its left. It has to pass over the ground there."""
    f = s.frame(-GATE_WIDE / 2 + 0.02, base + 0.10, -0.90).on(turn=112)
    f.o = f.o + UP * max(0.0, *(land.under(f.at(x, 0, 0)) - base for x in (0.0, 1.3, GATE_WIDE - 0.2)))
    return f


def gate(k, land, wood, r):
    """A gate with a roof of its own, where those wait who bring something or want something. It stands open."""
    x, z = GATE
    into = unit(vec(GATE_IN[0], 0, GATE_IN[1]))
    s = Side(vec(x - land.middle[0], 0, z - land.middle[1]), vec(-into[2], 0, into[0]), -into)
    ground = lambda u, d: land.under(s.at(u, 0, d))
    base = max(ground(u, d) for u in (-1.2, 1.2) for d in (-0.75, 0.75))
    half, deep = GATE_WIDE / 2 + 0.11, 0.78
    head, oak = base + 2.62, GREY * 1.35
    tone = lambda: oak * r.uniform(0.86, 1.14)
    for u in (-half, half):
        for d in (-deep, deep):
            g = ground(u, d)
            k.block(s.frame(u, g, d), (-0.17, 0.17), (-0.25, 0.16), (-0.17, 0.17), CUT, 0.02, skip="d")
            k.beam(s.at(u, g + 0.14, d), s.at(u, head, d), 0.19, 0.19, tone(), up=s.out, chip=0.014)
            k.beam(s.at(u, head - 0.55, d * 0.96), s.at(u - np.sign(u) * 0.46, head - 0.04, d * 0.96), 0.09, 0.13, tone(), up=s.out, chip=0, ends=False)
        k.beam(s.at(u, head + 0.09, -deep - 0.24), s.at(u, head + 0.09, deep + 0.24), 0.18, 0.18, tone(), chip=0.012)
        # A board to sit on, on either side.
        k.plain(k.oak, s.frame(u - np.sign(u) * 0.24, base + 0.44, 0), (-0.15, 0.15), (-0.05, 0.0), (-deep + 0.05, deep - 0.05), tone() * 1.2, grain=0)
        k.beam(s.at(u - np.sign(u) * 0.22, ground(u, 0) - 0.05, 0), s.at(u - np.sign(u) * 0.22, base + 0.40, 0), 0.10, 0.22, tone(), up=s.out, chip=0, ends=False)
        # The posts with the board between them, and their knees.
        a, b = u + np.sign(u) * 0.19, u - np.sign(u) * 0.51
        stop(k, land, on_map(land, s.at(a, 0, -deep - 0.19), s.at(b, 0, -deep - 0.19), s.at(b, 0, deep + 0.19), s.at(a, 0, deep + 0.19)), base - 0.7, head + 0.4)
    for d in (-deep, deep):
        k.beam(s.at(-half - 0.30, head + 0.24, d), s.at(half + 0.30, head + 0.24, d), 0.17, 0.17, tone(), chip=0.012)
    eave, wide, ridge = head + 0.13, deep + 0.52, head + 1.22
    ends, roofs = (-half - 0.52, half + 0.52), []
    for way in (1, -1):
        t = Side(s.at(0, 0, 0), s.along, s.out * way)
        roofs.append(wood.slope(t.at(ends[0], eave, wide), t.at(ends[1], eave, wide), t.at(ends[1], ridge, 0), t.at(ends[0], ridge, 0), sag=0.05, step=0.9, rolls=0.40, base=TILES * 0.95, seed=61 + way, verge="lr"))
    wood.ridge(s.at(ends[0], ridge + 0.02, 0), s.at(ends[1], ridge + 0.02, 0), r=0.13, base=TILES * 0.9, sag=0.05, roofs=roofs)
    for e in (-1, 1):
        # Boards under the end of the ridge.
        u, n = e * (half + 0.10), 7
        for i in range(n):
            a, b = (-wide + 0.16 + (2 * wide - 0.32) * q / n for q in (i, i + 1))
            up = lambda d: ridge - 0.12 - (ridge - eave) * abs(d) / wide
            foot = head + 0.33
            q = [(d, y) for d, y in ((a + 0.005, foot), (b - 0.005, foot), (b - 0.005, max(up(b), foot)), (a + 0.005, max(up(a), foot)))]
            for way in (1, -1):
                k.tint(k.oak, oak * 0.9, 0.2)
                k.oak.face([s.at(u + 0.012 * way, y, d) for d, y in q], s.along * way, [(d, -y) for d, y in q])
    # The one light that this church has of its own hangs under the roof.
    k.beam(s.at(ends[0] + 0.1, ridge - 0.22, 0), s.at(ends[1] - 0.1, ridge - 0.22, 0), 0.14, 0.16, tone(), chip=0.01)
    k.rope([s.at(0, ridge - 0.30, 0), s.at(0, base + 3.28, 0)], 0.010, base=HEMP, n=4)
    hook(k, s.at(0, base + 3.26, 0), s.out)
    # The leaf, low and of pales, turned in against the wall.
    leaf = gate_leaf(land, s, base)
    for y in (0.18, 0.78):
        k.plain(k.oak, leaf, (0.0, GATE_WIDE - 0.2), (y, y + 0.10), (-0.025, 0.025), oak * 1.2, grain=0)
    for i in range(10):
        a = 0.03 + (GATE_WIDE - 0.33) * i / 9
        k.plain(k.oak, leaf, (a, a + 0.085), (0.0, 1.02 + 0.10 * sin(pi * i / 9)), (0.025, 0.047), oak * 1.25, spread=0.2)
    a, b = on_map(land, leaf.at(0, 0, 0), leaf.at(GATE_WIDE - 0.2, 0, 0))
    stop(k, land, strip(a, b, 0.14, 0.05), base - 0.4, leaf.o[1] + 1.3)
    return s, eave, ridge, ends, wide


def well(k, land, r):
    """A well that was given up and covered long ago, as there are more of in the city. It is two hundred steps to the one
    that has water, so whoever comes from there with a yoke sets the pails down here."""
    f = land.frame(*WELL)
    level = max(land.y(WELL[0] + 1.2 * cos(t), WELL[1] + 1.2 * sin(t)) for t in np.arange(8) * pi / 4)
    f.o[1] = level
    outer, inner = 1.12, 0.80
    for row, (y0, y1, out) in enumerate(((-0.55, 0.30, 0.04), (0.30, 0.56, 0.0))):
        n = 11
        for i in range(n):
            a = (i + 0.5 * row) * 2 * pi / n
            g = f.on((outer + out) * cos(a), 0, (outer + out) * sin(a), turn=90 - degrees(a))
            half = (outer + out) * sin(pi / n) * 1.0
            e = r.uniform(-0.012, 0.012)
            k.block(g, (-half + 0.006, half - 0.006), (y0 + e, y1 + e - 0.006), (-(outer - inner), 0.0), CUT * r.uniform(0.82, 1.08) * (vec(0.86, 0.92, 0.74) if row == 0 else 1.0), 0.03, spread=0.12, worn=0.25, skip="d")
    # The lid: planks in two leaves, dark at the edge and rubbed pale where people sit, with irons over them and a bar.
    n, lid = 9, 0.60
    for i in range(n):
        x0, x1 = -0.98 + 1.96 * i / n, -0.98 + 1.96 * (i + 1) / n
        long = min((0.99**2 - x * x) ** 0.5 for x in (x0 * 0.98, x1 * 0.98))
        e = r.uniform(-0.008, 0.008)
        k.plain(k.oak, f, (x0 + 0.006, x1 - 0.006), (lid - 0.07 + e, lid + e), (-long, long), GREY * (2.0 if abs(i - 4) < 3 else 1.5), spread=0.14)
    iron = far.plain("iron", vec(1.5, 1.35, 1.2))
    for z in (-0.52, 0.52):
        k.plain(k.dark, f, (-0.80, 0.80), (lid, lid + 0.014), (z - 0.035, z + 0.035), iron, skip="d")
        for x in np.linspace(-0.70, 0.70, 5):
            k.plain(k.dark, f, (x - 0.018, x + 0.018), (lid + 0.014, lid + 0.026), (z - 0.018, z + 0.018), iron, skip="d")
    k.beam(f.at(-1.16, lid + 0.05, 0.04), f.at(1.16, lid + 0.05, -0.04), 0.09, 0.09, GREY * 1.4, chip=0.01)
    for x in (-1.02, 1.02):
        k.plain(k.dark, f, (x - 0.025, x + 0.025), (0.30, lid + 0.11), (-0.075, 0.075), iron, skip="d")
    # Broad stones round it, sunk in the ground.
    pails = [(*place, turn) for place, turn in zip(PAILS, (10, 40))]
    for i in range(13):
        # The first two are those that the pails stand on.
        a = (i + (r.uniform(-0.15, 0.15) if i > 1 else 0.0)) * 2 * pi / 13 + atan2(pails[0][1], pails[0][0])
        d = r.uniform(1.52, 1.66) if i > 1 else hypot(*pails[i][:2])
        p = land.on(WELL[0] + d * cos(a), WELL[1] + d * sin(a))
        turn = np.arange(7) * 2 * pi / 7 + a + r.uniform(-0.28, 0.28, 7)
        ring = [p + vec(cos(t), 0, sin(t)) * r.uniform(0.25, 0.37) for t in turn]
        for q in ring:
            q[1] = land.on(q[0] + land.middle[0], q[2] + land.middle[1])[1] + 0.030
        k.cut.brush, k.cut.shift = CUT * r.uniform(0.70, 0.98), r.uniform(0, 1, 2)
        k.cut.face(ring, UP, [(q[0], q[2]) for q in ring])
        for q, w in zip(ring, ring[1:] + ring[:1]):
            k.cut.quad(q, w, w - UP * 0.08, q - UP * 0.08, normal=(q + w) / 2 - p)
    # The two pails and the yoke, that somebody has set down.
    for x, z, turn in pails:
        g = Frame(turn=turn)
        g.o = land.on(WELL[0] + x, WELL[1] + z, 0.026)
        for rows, m, tone in (([(0.145, 0.0), (0.175, 0.32), (0.160, 0.32), (0.132, 0.02)], k.oak, GREY * 1.9), ([(0.158, 0.22), (0.0, 0.22)], k.dark, vec(0.55, 0.75, 0.95))):
            k.tint(m, tone, 0.05)
            k.lathe(m, g, rows, 11)
        for y in (0.06, 0.25):
            k.tint(k.dark, iron, 0.02)
            k.lathe(k.dark, g, [(0.150 + 0.094 * y, y), (0.153 + 0.094 * y, y + 0.03)], 11)
        k.rope([g.at(0.17 * cos(t), 0.31 + 0.17 * sin(t), 0) for t in np.linspace(0, pi, 7)], 0.010, base=HEMP, n=4)
    k.pole(f.at(0.35, lid + 0.13, -0.62), f.at(1.62, 0.05 - level + land.on(WELL[0] + 1.62, WELL[1] - 0.10)[1], -0.10), 0.036, GREY * 2.0, n=6, thin=0.9)
    stop(k, land, around(*WELL, 1.20), level - 0.7, level + lid + 0.22)
    stop(k, land, strip((WELL[0] + 1.62, WELL[1] - 0.78), (WELL[0] + 1.98, WELL[1] + 0.56), 0.52), level - 0.6, level + 0.55)
    stop(k, land, strip((WELL[0] + 1.0, WELL[1] - 0.40), (WELL[0] + 1.66, WELL[1] - 0.09), 0.16), level - 0.6, level + 0.8)


# The signs over the bays, as lines in a square of two by two.
SIGNS = [
    [[(-0.8, -0.7), (0.0, 0.9), (0.8, -0.7)]], [[(-0.9, 0.0), (0.4, 0.5), (0.9, 0.0), (0.4, -0.5), (-0.9, 0.0)]], [[(0, -0.9), (0, 0.9)], [(-0.7, 0.5), (0.7, 0.5)]],
    [[(cos(t) * 0.8, sin(t) * 0.8) for t in np.linspace(0, 2 * pi, 9)], [(-0.8, 0), (0.8, 0)], [(0, -0.8), (0, 0.8)]], [[(-0.6, -0.9), (-0.6, 0.9)], [(0.6, -0.9), (0.6, 0.9)], [(-0.6, 0.4), (0.6, 0.4)], [(-0.6, -0.3), (0.6, -0.3)]],
    [[(-0.9, 0.3), (-0.45, -0.5), (0.45, -0.5), (0.9, 0.3)]], [[(-0.7, -0.8), (0.7, 0.8)], [(-0.7, 0.8), (0.7, -0.8)]], [[(-0.6, -0.8), (-0.6, 0.2), (0.0, 0.8), (0.6, 0.2), (0.6, -0.8), (-0.6, -0.8)]],
    [[(0, 0.9), (0, -0.2)], [(-0.5, -0.2), (0.5, -0.2), (0.5, -0.8), (-0.5, -0.8), (-0.5, -0.2)]], [[(-0.8, 0.5), (0.8, 0.5)], [(-0.8, 0.0), (0.8, 0.0)], [(-0.8, -0.5), (0.8, -0.5)]],
    [[(-0.8, -0.6), (0.8, -0.6), (0.8, 0.6), (-0.8, 0.6), (-0.8, -0.6)], [(-0.8, 0.0), (0.8, 0.0)]], [[(-0.9, -0.2), (-0.3, 0.5), (0.3, -0.2), (0.9, 0.5)]],
]


def shed_side(land):
    """The back wall of the shed, that looks out over the lane, and how long it is."""
    return land.side(*SHED, (200.0, -212.0)), hypot(SHED[1][0] - SHED[0][0], SHED[1][1] - SHED[0][1])


def shed(k, land, wood, r):
    """Where the poor may keep their wood: a long low roof of split boards over twelve bays, with a sign over each. Whoever
    has nobody left to cut for him has an empty one, and nobody takes it."""
    s, long = shed_side(land)
    n = len(BAYS)
    bay = long / n
    ground = lambda u, d: land.under(s.at(u, 0, d))
    # The ground falls along it, so the roof goes down in three lengths.
    parts = [(0, 4), (4, 8), (8, 12)]
    roofs = []
    for n, (first, last) in enumerate(parts):
        a, b = first * bay, last * bay
        top = max(ground(u, d) for u in np.linspace(a, b, 5) for d in (0.1, DEEP)) + land.flat * STAIR * (2 - n)
        front, back = top + 1.98, top + 2.82
        roofs.append((a, b, front, back))
        # Boards behind it, on both sides, on stones.
        low = lambda u: ground(u, 0.0)
        us = np.linspace(a, b, max(2, round((b - a) / 0.24)) + 1)
        for u, v in zip(us, us[1:]):
            for way, d in ((1, 0.015), (-1, -0.015)):
                k.tint(k.oak, GREY * 1.05, 0.24)
                ends = r.uniform(-0.03, 0.03)
                q = [(u + 0.005, low(u) + 0.22), (v - 0.005, low(v) + 0.22), (v - 0.005, back + 0.02), (u + 0.005, back + 0.02)]
                k.oak.face([s.at(x, y + (ends if y < back else 0), d) for x, y in q], s.out * way, [(x, -y) for x, y in q])
        for i in range(first, last + 1):
            u = i * bay + (0.07 if i == first else -0.07 if i == last else 0.0)
            for d, high in ((DEEP - 0.12, front), (0.08, back)):
                g = ground(u, d)
                k.beam(s.at(u, g - 0.1, d), s.at(u + r.uniform(-0.03, 0.03), high - 0.06, d), 0.14, 0.14, GREY * r.uniform(1.1, 1.5), up=s.out, chip=0.01)
            k.beam(s.at(u, back - 0.08, 0.0), s.at(u, front - 0.08, DEEP + 0.05), 0.10, 0.12, GREY * 1.1, chip=0, ends=False)
            if i > first and i < last or i == first:
                # What parts one bay from the next: two rails, and boards up to the knee.
                for y in (0.55, 1.15):
                    k.beam(s.at(u, ground(u, 0.2) + y, 0.05), s.at(u, ground(u, DEEP - 0.2) + y, DEEP - 0.12), 0.05, 0.13, GREY * r.uniform(1.0, 1.4), chip=0, ends=False)
        k.beam(s.at(a - 0.05, front - 0.10, DEEP - 0.12), s.at(b + 0.05, front - 0.10, DEEP - 0.12), 0.15, 0.17, GREY * 1.3, chip=0.012, cut=2.4)
        k.beam(s.at(a, back - 0.06, 0.09), s.at(b, back - 0.06, 0.09), 0.13, 0.14, GREY * 1.2, chip=0, cut=2.4)
        f = s.frame(0, 0, 0)
        wares.planks(k, f, (a - 0.12, b + 0.12), (-0.22, back + 0.06), (DEEP + 0.34, front - 0.03), r, GREY * vec(0.62, 0.67, 0.72))
        # Its eaves are lower than a tall man, so nobody goes in under them.
        stop(k, land, on_map(land, s.at(a - 0.18, 0, -0.30), s.at(b + 0.18, 0, -0.30), s.at(b + 0.18, 0, DEEP + 0.52), s.at(a - 0.18, 0, DEEP + 0.52)), top - 1.3, back + 0.2)
    for i, full in enumerate(BAYS):
        a, b, front, back = next(q for q, (x, y) in zip(roofs, parts) if x <= i < y)
        u, v = i * bay + 0.10, (i + 1) * bay - 0.10
        if full:
            logs(k, land, s, u, v, full * (front - ground((u + v) / 2, DEEP) - 0.30), r)
        else:
            for _ in range(int(r.integers(1, 4))):
                x, d, t = r.uniform(u + 0.3, v - 0.3), r.uniform(0.5, 1.6), r.uniform(0, pi)
                p = s.at(x, 0, d)
                p = land.on(p[0] + land.middle[0], p[2] + land.middle[1], 0.045)
                way = (s.along * cos(t) + s.out * sin(t)) * 0.24
                k.pole(p - way, p + way, 0.05, BARK, n=5, thin=0.9)
        # The board with the sign, on the beam.
        c, y = (u + v) / 2, front - 0.10
        g = s.frame(c, y, DEEP - 0.03).on(roll=r.uniform(-4, 4))
        k.plain(k.oak, g, (-0.17, 0.17), (-0.15, 0.17), (0.0, 0.03), GREY * r.uniform(1.7, 2.2), skip="b")
        for line in SIGNS[i]:
            for p, q in zip(line, line[1:]):
                p, q = np.array(p) * 0.115, np.array(q) * 0.115
                side = np.array((-(q - p)[1], (q - p)[0])) / np.linalg.norm(q - p) * 0.012
                k.dark.brush = vec(0.30, 0.22, 0.16)
                k.dark.quad(*(g.at(*e, 0.032) for e in (p - side, q - side, q + side, p + side)), normal=g.z)
    # Where it is split, at the end towards the church's gate.
    x, d = long + 0.75, 1.35
    skin = lambda p: land.on(p[0] + land.middle[0], p[2] + land.middle[1])[1]
    f = s.frame(x, skin(s.at(x, 0, d)) - 0.02, d)
    k.tint(k.oak, BARK, 0.1)
    k.lathe(k.oak, f, [(0.26, 0.0), (0.24, 0.48)], 10)
    k.tint(k.oak, SPLIT * 0.8, 0.05)
    k.lathe(k.oak, f, [(0.24, 0.48), (0.0, 0.48)], 10)
    k.pole(f.at(0.03, 0.49, 0.02), f.at(-0.36, 1.00, 0.10), 0.018, OLD * 0.8, n=5)
    k.plain(k.dark, f.on(0.03, 0.47, 0.02, turn=20), (-0.03, 0.03), (0.0, 0.11), (-0.09, 0.10), far.plain("iron", vec(1.6, 1.5, 1.4)), skip="d")
    for _ in range(26):
        t, e = r.uniform(0, 2 * pi), r.uniform(0.3, 1.0)
        p = f.at(e * cos(t), 0, e * sin(t))
        p[1] = skin(p) + 0.010
        w = vec(cos(t * 3), 0, sin(t * 3)) * r.uniform(0.03, 0.07)
        k.tint(k.oak, SPLIT * r.uniform(0.6, 1.0), 0.1)
        k.oak.quad(p - w, p + vec(w[2], 0, -w[0]) * 0.4, p + w, p - vec(w[2], 0, -w[0]) * 0.4, normal=UP)
    stop(k, land, on_map(land, s.at(x - 0.40, 0, d - 0.28), s.at(x + 0.28, 0, d - 0.28), s.at(x + 0.28, 0, d + 0.28), s.at(x - 0.40, 0, d + 0.28)), f.o[1] - 0.3, f.o[1] + 1.05)
    return s, roofs


def logs(k, land, s, u, v, high, r):
    """Split wood in a bay, with its ends to the lane. The topmost row is not full."""
    deep, near = 1.05, DEEP - 0.36
    ground = lambda x, d: land.on(*on_map(land, s.at(x, 0, d))[0])[1]
    k.dark.brush = vec(0.42, 0.33, 0.25)
    g = [ground(u, near), ground(v, near)]
    k.dark.quad(s.at(u, g[0] - 0.05, near - 0.07), s.at(v, g[1] - 0.05, near - 0.07), s.at(v, g[1] + high - 0.05, near - 0.07), s.at(u, g[0] + high - 0.05, near - 0.07), normal=s.out)
    y, row = 0.08, 0
    while y < high:
        x = u + 0.08 + 0.08 * (row % 2)
        while x < v - 0.05:
            if y + 0.15 >= high and r.random() < 0.35:
                x += 0.165
                continue
            size, d = r.uniform(0.094, 0.112), near + r.uniform(-0.07, 0.03)
            here, turn = s.at(x, ground(x, near) + y + r.uniform(-0.013, 0.013), d), r.uniform(0, 6)
            # A split log has a round back and two flat sides.
            ring = [(0.0, 0.62)] + [(e, 1.0) for e in np.linspace(2.0, 4.3, 4)] if r.random() < 0.7 else [(e, 0.92) for e in np.linspace(0, 2 * pi, 7)[:-1]]
            at = [here + (s.along * cos(turn + e) + UP * sin(turn + e)) * size * d_ * r.uniform(0.95, 1.10) for e, d_ in ring]
            k.tint(k.oak, SPLIT * r.uniform(0.42, 0.86), 0.08)
            k.oak.face(at, s.out, [((p - here) @ s.along, (p - here)[1]) for p in at])
            if y + 0.15 >= high:
                k.tint(k.oak, BARK * r.uniform(0.8, 1.3), 0.1)
                for a, b, up in ((-size, 0.0, 0.0), (0.0, size, 0.0)):
                    k.oak.quad(*(here + s.along * e + UP * (size * 0.9 if e == 0 else up) - s.out * t for e, t in ((a, 0), (b, 0), (b, deep), (a, deep))), normal=UP + s.along * (a + b) / size)
            x += 0.165
        y += 0.142
        row += 1


def within(x, z):
    """Whether a place is on the ground of the church, between its east wall and the low wall."""
    ring = [(221.4, -231.0), HIVES[0], *LOW_NORTH, *LOW_EAST[:6], (219.4, -231.0)]
    found = False
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        if (b > z) != (d > z) and x < (c - a) * (z - b) / (d - b) + a:
            found = not found
    return found


def grows(x, z):
    """How likely grass is at a place in the garth."""
    q = np.array((x, z))
    to = lambda line: min(np.hypot(*(q - a - (b - a) * min(max((q - a) @ (b - a) / ((b - a) @ (b - a)), 0.0), 1.0))) for a, b in zip(map(np.array, line), map(np.array, line[1:])))
    wall = to(LOW_EAST) - 0.25
    stem = hypot(x - TREE[0], z - TREE[1])
    walked = min(to(((236.6, -247.0), (234.6, -238.0), (239.4, -236.0))), to(((234.6, -240.0), (224.0, -233.4), (213.6, -227.0))), to((GAP, (224.0, -247.6), (236.0, -247.0))))
    if walked < 1.1:
        return 0.0
    thick = max(0.62 * np.exp(-((max(wall, 0.0) / 1.5) ** 2)), 0.60 * np.exp(-((stem / 1.7) ** 2)))
    return thick + 0.012


def gone_over(k, land, r):
    """What grows on the ground of the church: long grass by the walls and under the tree."""
    for line, inset in ((LOW_NORTH, 0.45), (LOW_EAST, 0.45), (HIVES, 0.62), (LOW_WEST, 0.42)):
        for (a, _), (b, _) in zip(along(line, 0.26), along(line, 0.26)[1:]):
            way = (b - a) / np.linalg.norm(b - a)
            side = np.array((-way[1], way[0]))
            side = side if side @ (np.array((226.0, -225.0)) - a) > 0 else -side
            if r.random() < 0.85:
                q = a + (b - a) * r.random() + side * (inset + r.uniform(-0.12, 0.35))
                if laid(*q) != COBBLES and np.hypot(*(q - GAP)) > 1.2:
                    tuft(k, land, *q, r.uniform(0.16, 0.42), r)
    for _ in range(9000):
        # Nobody mows it. It stands where nobody walks: along the low wall, round the stem and the crutches, and by the shed.
        # Where one goes from the gate to the hives and to the shed the ground is bare.
        x, z = r.uniform(210.0, 242.0), r.uniform(-254.0, -222.0)
        if within(x, z) and laid(x, z) != COBBLES and r.random() < grows(x, z):
            tuft(k, land, x, z, r.uniform(0.16, 0.46), r)
    # The wall of the church and the back of the shed have it too.
    for a, b, n in (((220.0, -230.6), (243.2, -228.6), 34), ((216.9, -193.5), (219.9, -229.0), 46), ((211.0, -222.0), (209.3, -204.5), 26)):
        for _ in range(n):
            q = np.array(a) + (np.array(b) - np.array(a)) * r.random()
            tuft(k, land, q[0] + r.uniform(-0.1, 0.25) * (1 if a[0] < 212 else -1), q[1] - 0.15, r.uniform(0.14, 0.40), r)


def close(k, h, city, r):
    """All of it but the two walls."""
    from fronts import BEHIND, Framer

    if not city:
        return
    land, wood = Land(h, city), Framer(k, Mason(k), True)
    low_wall(k, land, LOW_EASTERN, 1.08, 0.50, r, seed=5)
    low_wall(k, land, LOW_SOUTH, 1.08, 0.50, r, seed=9)
    for q, w in (GAP_ENDS, GAP_ENDS[::-1]):
        # Whoever goes through holds on to these, and they are worn at the top.
        way = np.subtract(q, w) / np.linalg.norm(np.subtract(q, w))
        q = np.array(q) + way * 0.05
        f = land.frame(*q, turn=degrees(atan2(-way[1], way[0])))
        k.block(f, (-0.07, 0.07), (-0.3, 1.34), (-0.24, 0.24), CUT * r.uniform(0.80, 0.92), 0.03, spread=0.1, worn=0.25, skip="d")
        stop(k, land, strip(q - way * 0.10, q + way * 0.10, 0.52), f.o[1] - 0.4, f.o[1] + 1.45)
    low_wall(k, land, LOW_WEST, 1.05, 0.50, r, seed=6)
    hives(k, land, wood, r)
    maker(k, land, r)
    s, eave, ridge, ends, wide = gate(k, land, wood, r)
    # From the hives round to the gate, and on from it.
    a, b = beside_gate(land, s)
    low_wall(k, land, [*LOW_NORTH, a], 1.08, 0.50, r, seed=7, step=0.8)
    low_wall(k, land, [b, LOW_EAST[0]], 1.08, 0.50, r, seed=8, step=0.6)
    well(k, land, r)
    apple_tree(k, land, r)
    _, roofs = shed(k, land, wood, r)
    gone_over(k, land, r)
    # What the rain meets, by the wall of the house that all this is told of: the roof of the gate and that of the shed.
    onto = lambda q: ((q + vec(land.middle[0], 0, land.middle[1]))[[0, 2]] - h.middle)
    place = lambda q: (float(onto(q) @ h.side.along[[0, 2]]), float(onto(q) @ h.side.out[[0, 2]]))
    u, d = place(s.at(0, 0, 0))
    h.tents.append((u - wide, u + wide, u, d - ends[1], d + ends[1], (eave + ridge) / 2, 0.0))
    back, _ = shed_side(land)
    for a, b, front, behind in roofs:
        c = [place(back.at(x, 0, y)) for x in (a, b) for y in (0.0, DEEP)]
        h.tents.append((min(e[0] for e in c), max(e[0] for e in c), 0.0, min(e[1] for e in c), max(e[1] for e in c), (front + behind) / 2, 0.0))


def strip_walls(k, h, city, r):
    """The step of ground that nobody has. One wall is of squared stones and stands straight, the other was put up in a
    hurry. Between them are nettles, an elder that neither may cut, and what people have thrown in."""
    if not city:
        return
    land = Land(h, city)
    low_wall(k, land, list(MINE), 1.22, 0.42, r, base=STONE * vec(1.18, 1.14, 1.06), cap="flat", seed=31, solid=False)
    a, b = (np.array(q) for q in YOURS)
    c = a + (b - a) * 0.60
    low_wall(k, land, [a, c], 0.98, 0.48, r, base=STONE * vec(0.72, 0.70, 0.64), seed=32, solid=False)
    low_wall(k, land, [c, b], 0.86, 0.48, r, base=STONE * vec(0.72, 0.70, 0.64), seed=33, solid=False)
    m0, m1 = (np.array(q) for q in MINE)
    mid = lambda t, e=0.5: (m0 + (m1 - m0) * t) * (1 - e) + (a + (b - a) * t) * e
    for t in np.linspace(0.04, 0.96, 46):
        if r.random() < 0.8:
            nettle(k, land, *mid(t + r.uniform(-0.01, 0.01), r.uniform(0.38, 0.62)), r.uniform(0.55, 1.15), r)
    # The elder.
    p = mid(0.44)
    f = land.frame(*p, turn=9)
    for c_, size, bend in (((-0.9, 2.85, 0.30), 0.95, 0.4), ((0.2, 3.45, -0.1), 1.05, 0.2), ((1.25, 2.90, 0.40), 0.90, 0.4), ((0.35, 2.95, 0.90), 0.85, 0.7), ((-0.3, 3.00, -0.90), 0.80, 0.7), ((1.9, 2.50, -0.1), 0.62, 0.4)):
        c_ = np.array(c_)
        root = vec(0.10 * np.sign(c_[0]), -0.1, 0)
        limb(k, [f.at(*root), f.at(*(root + (c_ - root) * vec(0.25, 0.45, 0.25) + UP * bend)), f.at(*c_)], (0.075, 0.025), BARK * 1.25, 5)
        leaves(k.plaster, f.at(*c_), vec(size, size * 0.8, size), int(420 * size**2), ELDER, r, big=(0.16, 0.27), flat=0.55)
        for _ in range(4):
            # Its berries, in flat heads.
            w = unit(r.normal(size=3) * vec(1, 0.3, 1) + UP * 0.5)
            q = f.at(*c_) + w * size * vec(0.98, 0.8, 0.98)
            k.plaster.brush = vec(0.022, 0.011, 0.015) / PLASTER
            for _ in range(5):
                ball(k.plaster, q + vec(r.uniform(-0.07, 0.07), r.uniform(-0.02, 0.02), r.uniform(-0.07, 0.07)), 0.022, 4)
    # What lies there: a wheel that has sunk in to its nave, and a jug without its neck.
    wares.wheel(k, land.frame(*mid(0.76, 0.48), turn=100, up=-0.09).on(roll=14), 0.42, GREY * 1.3)
    q = land.frame(*mid(0.17), up=0.0)
    k.tint(k.clay, vec(0.85, 0.62, 0.45), 0.05)
    k.lathe(k.clay, q.on(0, 0.10, 0, roll=70), [(0.0, 0.0), (0.09, 0.0), (0.135, 0.12), (0.12, 0.22), (0.10, 0.25)], 9)
    # The line that they measure it with, from peg to peg along the way, and the stone at each end.
    out = unit(vec(*(m0 - a).tolist()[:1], 0, (m0 - a)[1]))
    pegs = [land.at(*(m0 + (m1 - m0) * t + np.array((out[0], out[2])) * 0.40)) for t in (0.03, 0.50, 0.98)]
    for q in pegs:
        # So low that one steps over it.
        k.pole(q - UP * 0.1, q + UP * 0.15, 0.018, OLD * 0.9, n=5)
    k.rope([q + UP * 0.12 for q in pegs], 0.007, base=HEMP * 1.3, n=3, slack=0.03, parts=5)
    for t in (-0.035, 1.03):
        f = land.frame(*mid(t), turn=9)
        k.block(f, (-0.13, 0.13), (-0.2, 0.62), (-0.10, 0.10), CUT * 0.9, 0.035, skip="d")
        stop(k, land, around(*mid(t), 0.19), f.o[1] - 0.3, f.o[1] + 0.68)
        k.dark.brush = vec(0.5, 0.42, 0.33)
        for d, way in ((0.102, f.z), (-0.102, -f.z)):
            k.dark.quad(f.at(-0.008, 0.18, d), f.at(0.008, 0.18, d), f.at(0.008, 0.56, d), f.at(-0.008, 0.56, d), normal=way)
    along_, across = (m1 - m0) / np.linalg.norm(m1 - m0) * 0.13, np.array((out[0], out[2]))
    corners = [m0 + across * 0.29 - along_, m1 + across * 0.29 + along_, b - across * 0.32 + along_, a - across * 0.32 - along_]
    g = [land.y(*q) for q in corners]
    stop(k, land, corners, min(g) - 0.5, max(g) + 2.7)


def cloud(k, p, size, tone):
    """A mass of leaves from far away."""
    k.plaster.brush, k.plaster.shift = tone / PLASTER, np.zeros(2)
    rows = [(0.0, -0.85), (0.80, -0.45), (1.0, 0.10), (0.72, 0.62), (0.0, 0.95)]
    n = 7
    for (r0, y0), (r1, y1) in zip(rows, rows[1:]):
        for i in range(n):
            a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
            q = [vec(cos(a) * r0, y0, sin(a) * r0), vec(cos(b) * r0, y0, sin(b) * r0), vec(cos(b) * r1, y1, sin(b) * r1), vec(cos(a) * r1, y1, sin(a) * r1)]
            q = [e for j, e in enumerate(q) if not any(np.allclose(e, o) for o in q[:j])]
            k.plaster.face([p + e * size for e in q], sum(q), [(e[0], e[1]) for e in q], [unit(e) for e in q], tones=[0.85 + 0.3 * e[1] for e in q], probes=[p + unit(e) * size * 1.3 for e in q])


def grass_afar(k, land):
    """Some of the tufts by the walls and under the tree, each as one face."""
    r, m = np.random.default_rng(16771), k.plaster
    places = []
    for line in (LOW_NORTH, LOW_EAST, HIVES):
        for q, _ in along(line, 1.3)[1:-1]:
            inward = np.array((228.0, -238.0)) - q
            places.append(q + inward / np.linalg.norm(inward) * (0.55 if line is not HIVES else 0.75))
    while len(places) < 95:
        q = np.array((r.uniform(210.0, 242.0), r.uniform(-254.0, -222.0)))
        if within(*q) and laid(*q) != COBBLES and r.random() < grows(*q):
            places.append(q)
    for q in places:
        t, tall, p = r.uniform(0, pi), r.uniform(0.18, 0.34), land.on(*q, -0.03)
        w = vec(cos(t), 0, sin(t)) * r.uniform(0.10, 0.17)
        m.brush, m.shift = GRASS * r.uniform(0.75, 1.1) / PLASTER, np.zeros(2)
        m.face([p - w, p + w, p + UP * tall], unit(vec(-w[2], 0, w[0]) + UP * 0.2), [(0, 0), (0.3, 0), (0.15, -tall)], tones=[0.7, 0.7, 1.1], probes=[p + UP * 0.45] * 3)


def close_afar(k, h, city):
    """The walls as bare strips, the roofs, the holes of the hives, and the tree as some clouds."""
    if not city:
        return
    land = Land(h, city)
    into = unit(vec(GATE_IN[0], 0, GATE_IN[1]))
    s = Side(vec(GATE[0] - land.middle[0], 0, GATE[1] - land.middle[1]), vec(-into[2], 0, into[0]), -into)
    a, b = beside_gate(land, s)
    for line in ([*LOW_NORTH, a], [b, *LOW_EASTERN], LOW_SOUTH, LOW_WEST):
        low_wall_afar(k, land, line, 1.08, 0.50)
    half, rise, _ = HOLE
    count = 0
    for n, s, long, low, high, p, q in hive_steps(land):
        top, sill = high + TALL, high + 0.66
        for way in (1, -1):
            t = Side(s.at(0, 0, 0), s.along, s.out * way)
            far.flat(k.stone, t, (0, long), (low - 0.3, top), THICK / 2, STONE * 0.78)
            far.tiles(k.tile, t.at(-0.05, top - 0.02, THICK / 2 + 0.17), t.at(long + 0.05, top - 0.02, THICK / 2 + 0.17), t.at(long + 0.05, top + 0.36, 0), t.at(-0.05, top + 0.36, 0), TILES)
        far.side(k.stone, s, 0 if n == 0 else long, (low - 0.3, top), (-THICK / 2, THICK / 2), -1 if n == 0 else 1, STONE * 0.75)
        for e, way in ((-0.05, -1), (long + 0.05, 1)):
            # What closes the small roof at its ends.
            k.stone.brush, k.stone.shift = STONE * 0.66, np.zeros(2)
            k.stone.face([s.at(e, top - 0.02, -THICK / 2 - 0.17), s.at(e, top - 0.02, THICK / 2 + 0.17), s.at(e, top + 0.36, 0)], s.along * way, [(0, 0), (1.1, 0), (0.55, -0.4)])
        for u in NICHES[n]:
            far.flat(k.dark, s, (u - half, u + half), (sill, sill + rise), THICK / 2 + 0.02, (0.9, 0.85, 0.75))
            if count not in EMPTY:
                far.flat(k.dark, s, (u - 0.21, u + 0.21), (sill, sill + 0.38), THICK / 2 + 0.04, STRAW * 0.42 / far.DARK)
            count += 1
    into = unit(vec(GATE_IN[0], 0, GATE_IN[1]))
    s = Side(vec(GATE[0] - land.middle[0], 0, GATE[1] - land.middle[1]), vec(-into[2], 0, into[0]), -into)
    base = land.y(*GATE)
    # The measures of `gate`.
    half, eave, ridge = GATE_WIDE / 2 + 0.11, base + 2.75, base + 3.84
    for u in (-half, half):
        for d in (-0.78, 0.78):
            k.beam(s.at(u, base - 0.2, d), s.at(u, base + 2.62, d), 0.2, 0.2, GREY * 1.1, up=s.out, chip=0, ends=False)
        k.oak.brush, k.oak.shift = GREY, np.zeros(2)
        for way in (1, -1):
            k.oak.face([s.at(u + np.sign(u) * 0.10, eave + 0.10, -1.1), s.at(u + np.sign(u) * 0.10, eave + 0.10, 1.1), s.at(u + np.sign(u) * 0.10, ridge - 0.10, 0)], s.along * way, [(0, 0), (2, 0), (1, -1)])
    for way in (1, -1):
        t = Side(s.at(0, 0, 0), s.along, s.out * way)
        e = half + 0.52
        far.tiles(k.tile, t.at(-e, eave, 1.30), t.at(e, eave, 1.30), t.at(e, ridge, 0), t.at(-e, ridge, 0), TILES)
        far.under(k.oak, t, (-e + 0.03, e - 0.03), eave - 0.05, (0.0, 1.28), GREY * 0.6)
    # Its boards to sit on, and its leaf: two rails with some broad pales.
    for u in (-1, 1):
        k.plain(k.oak, s.frame(u * (GATE_WIDE / 2 - 0.13), base + 0.44, 0), (-0.15, 0.15), (-0.05, 0.0), (-0.73, 0.73), GREY * 1.4, grain=0)
    leaf = gate_leaf(land, s, base)
    k.oak.brush, k.oak.shift = GREY * 1.3, np.zeros(2)
    for x, y in (((0.0, GATE_WIDE - 0.2), (0.18, 0.28)), ((0.0, GATE_WIDE - 0.2), (0.78, 0.88)), *(((q, q + 0.20), (0.0, 1.08)) for q in np.linspace(0.03, GATE_WIDE - 0.45, 5))):
        for way in (1, -1):
            k.oak.quad(*(leaf.at(a, b, 0.03) for a, b in ((x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1]))), normal=leaf.z * way)
    # What stands about: the stool with the hive, the block that wood is split on, and the pails.
    f = land.frame(238.2, -236.4, 12)
    k.plain(k.dark, f, (-0.21, 0.21), (0.40, 0.65), (-0.21, 0.21), STRAW * 0.42 / far.DARK)
    side, end = shed_side(land)
    f = side.frame(end + 0.75, land.under(side.at(end + 0.75, 0, 1.35)) - 0.05, 1.35)
    k.plain(k.oak, f, (-0.22, 0.22), (0.0, 0.50), (-0.22, 0.22), BARK * 1.3)
    for x, z in PAILS:
        k.plain(k.oak, land.frame(WELL[0] + x, WELL[1] + z), (-0.15, 0.15), (-0.05, 0.30), (-0.15, 0.15), GREY * 1.6)
    grass_afar(k, land)
    f = land.frame(*WELL)
    for i in range(8):
        a, b = (i * pi / 4, (i + 1) * pi / 4)
        p, q = (vec(1.12 * cos(t), 0, 1.12 * sin(t)) for t in (a, b))
        k.dark.brush, k.dark.shift = far.plain("cut", CUT * vec(0.74, 0.78, 0.62)), np.zeros(2)
        k.dark.quad(f.o + p - UP * 0.3, f.o + q - UP * 0.3, f.o + q + UP * 0.6, f.o + p + UP * 0.6, normal=p + q)
        k.oak.brush, k.oak.shift = GREY * 1.15, np.zeros(2)
        k.oak.face([f.o + UP * 0.61, f.o + p + UP * 0.61, f.o + q + UP * 0.61], UP, [(0, 0), (1, 0), (1, 1)])
    f = land.frame(*TREE, turn=20)
    for c, size, _ in CROWN:
        # Its middle is a little lower than close by, for the twigs that hang.
        cloud(k, f.at(*c) - UP * 0.10, vec(size, size * 0.85, size), APPLE * vec(1.0, 0.92, 0.86))
    k.beam(f.at(-0.7, -0.1, 0), f.at(0.05, 2.6, 0), 0.40, 0.40, BARK * 0.8, chip=0, ends=False)
    for (x, z), head in CRUTCHES:
        foot = f.at(x, 0, z)
        foot[1] = land.under(foot) - 0.1
        k.beam(foot, f.at(*head), 0.11, 0.11, GREY * 1.5, chip=0, ends=False)
    s, long = shed_side(land)
    bay = long / len(BAYS)
    for n, first in enumerate((0, 4, 8)):
        a, b = first * bay, (first + 4) * bay
        g = max(land.under(s.at(u, 0, d)) for u in np.linspace(a, b, 5) for d in (0.1, DEEP)) + land.flat * STAIR * (2 - n)
        low = min(land.under(s.at(u, 0, d)) for u in (a, b) for d in (0.1, DEEP))
        t = Side(s.at(0, 0, 0), s.along, -s.out)
        far.flat(k.oak, t, (a, b), (low, g + 2.84), 0.0, GREY * 0.75)
        far.flat(k.dark, s, (a, b), (low, g + 1.95), 0.25, (0.9, 0.8, 0.7))
        k.oak.brush, k.oak.shift = GREY * vec(0.55, 0.60, 0.65), np.zeros(2)
        k.oak.quad(s.at(a - 0.1, g + 1.95, DEEP + 0.34), s.at(b + 0.1, g + 1.95, DEEP + 0.34), s.at(b + 0.1, g + 2.90, -0.22), s.at(a - 0.1, g + 2.90, -0.22), normal=UP + s.out * 0.3)
        k.oak.brush = GREY * 0.4
        k.oak.quad(s.at(a - 0.1, g + 1.92, DEEP + 0.34), s.at(b + 0.1, g + 1.92, DEEP + 0.34), s.at(b + 0.1, g + 2.87, -0.22), s.at(a - 0.1, g + 2.87, -0.22), normal=-UP)
        far.flat(k.oak, s, (a, b), (g + 1.80, g + 1.97), DEEP - 0.05, GREY, 0)
        for i in range(first, first + 4):
            far.flat(k.oak, s, (i * bay - 0.07, i * bay + 0.07), (low, g + 1.9), DEEP - 0.06, GREY)
            # The board with the sign.
            far.flat(k.oak, s, ((i + 0.5) * bay - 0.17, (i + 0.5) * bay + 0.17), (g + 1.73, g + 2.05), DEEP + 0.02, GREY * 1.8, 0)
            if BAYS[i]:
                far.flat(k.oak, s, (i * bay + 0.1, (i + 1) * bay - 0.1), (low, low + (g + 1.7 - low) * BAYS[i]), DEEP - 0.34, SPLIT * 0.42)


def strip_afar(k, h, city):
    if not city:
        return
    land = Land(h, city)
    low_wall_afar(k, land, list(MINE), 1.16, 0.44, STONE * 1.1)
    low_wall_afar(k, land, list(YOURS), 0.90, 0.48, STONE * 0.72)
    (a, b), (c, d) = MINE, YOURS
    p = [(a[i] + (b[i] - a[i]) * 0.44 + c[i] + (d[i] - c[i]) * 0.44) / 2 for i in (0, 1)]
    f = land.frame(*p, turn=9)
    for q, size in (((-0.9, 2.5, 0.35), 0.98), ((0.2, 3.05, -0.1), 1.05), ((1.35, 2.5, 0.3), 0.95), ((0.1, 2.2, 0.0), 1.15)):
        cloud(k, f.at(*q), vec(size, size * 0.8, size), ELDER * 0.78)
    k.beam(f.at(0, -0.1, 0), f.at(0, 1.8, 0), 0.22, 0.22, BARK, up=f.z, chip=0, ends=False)
    for t in (-0.035, 1.03):
        # The stones at its ends.
        p = [(a[i] + (b[i] - a[i]) * t + c[i] + (d[i] - c[i]) * t) / 2 for i in (0, 1)]
        k.plain(k.dark, land.frame(*p, turn=9), (-0.13, 0.13), (-0.1, 0.62), (-0.10, 0.10), far.plain("cut", CUT * 0.85))


PIECES = dict(close=close, strip=strip_walls)
AFAR = dict(close=close_afar, strip=strip_afar)
