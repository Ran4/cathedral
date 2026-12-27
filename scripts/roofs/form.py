"""The roofs of the ordinary houses, so that no two of them look alike from above.

`roof(house, ring, eave, ...)` gives the pieces of one: what they are of, their corners in space, the way they face, their
picture and their shade. What the house is for and who lives in it says which form it gets, and its number says the rest.
Nothing is higher than the straight ridge that all of them had, and nothing reaches further out than its eaves did, but for
the beam of a hoist. `src/city/roofs.rs` is to build the same for the game.
"""
from math import atan2, cos, hypot, pi, radians, sin, tan

import numpy as np

U32 = 0xFFFFFFFF
EAVES, VERGE = 0.55, 0.32
# So far in from a wall with a front the ridge is straight, and so far nothing stands on the roof.
STRAIGHT, CLEAR = 1.5, 2.0
TILE = 7.0

# Who wants light, who has a great fire, who dries things in the draught, who keeps a roof well and who cannot.
LIGHT = {"garment_worker", "cloth_worker", "draper", "glazier", "painter", "scholar", "scribe_and_clerk", "instrument_maker", "fine_metalworker", "shoemaker"}
FIRE = {"baker", "smith", "brewer", "cook", "chandler", "potter", "bellfounder", "butcher", "tavern_worker", "salt_worker", "water_and_bath_worker"}
DRAUGHT = {"leather_worker", "laundress", "fish_trader", "roper", "farmer", "healer"}
KEPT = {"mason", "carpenter_and_builder", "cartwright_and_wheelwright", "cooper", "merchant", "money_dealer", "bailiff_and_gaoler", "court_officer", "candor_cleric", "civic_officer"}
POOR = {"general_labourer", "scavenger", "sanitation_worker", "cargo_worker", "pilgrim", "funerary_worker"}


def stable(text):
    h = 2166136261
    for b in text.encode():
        h = ((h ^ b) * 16777619) & U32
    return h


def share(h, k):
    """A number from 0 to 1 that belongs to the house: another for each `k`."""
    v = (h ^ (k * 0x9E3779B9)) & U32
    v = ((v ^ (v >> 15)) * 0x85EBCA6B) & U32
    v = ((v ^ (v >> 13)) * 0xC2B2AE35) & U32
    return ((v ^ (v >> 16)) & 0xFFFF) / 65536


def unit(v):
    return v / max(np.linalg.norm(v), 1e-9)


class Roof:
    """One roof over four corners. A place on it is `s`, in metres along the ridge from its first end, and `t` from the
    ridge (0) down to the wall (1) on the side `w` (-1 or 1)."""

    def __init__(self, ring, eave, rise=None, reach=(EAVES, EAVES), verge=VERGE):
        p = [np.array(q, float) for q in ring]
        first, second = np.hypot(*(p[1] - p[0])), np.hypot(*(p[2] - p[1]))
        self.rise = min(4.2, max(1.25, min(first, second) * 0.32 + 0.65))
        if first <= second:
            self.a, self.b, self.eaves = (p[0] + p[1]) / 2, (p[2] + p[3]) / 2, {-1: (p[0], p[3]), 1: (p[1], p[2])}
        else:
            self.a, self.b, self.eaves = (p[1] + p[2]) / 2, (p[3] + p[0]) / 2, {-1: (p[1], p[0]), 1: (p[2], p[3])}
        self.rise = rise or self.rise
        self.reach, self.verge = {-1: reach[0], 1: reach[1]}, verge
        self.eave, self.long = eave, float(np.hypot(*(self.b - self.a)))
        self.along = (self.b - self.a) / self.long
        self.half = {w: float(np.hypot(*((n + f) / 2 - (self.a + self.b) / 2))) for w, (n, f) in self.eaves.items()}
        self.out = {w: ((n + f) / 2 - (self.a + self.b) / 2) / self.half[w] for w, (n, f) in self.eaves.items()}
        self.sag, self.lean = 0.0, 0.0
        self.hips = [0.0, 0.0]
        # The ends and the sides that carry a front (`scripts/tally`), which has a roof of its own that runs into this one.
        self.fronted_ends, self.fronted_sides = set(), set()
        self.pieces = []

    # Where things are.

    def ridge(self, s):
        """How high the ridge is over the eaves. It is an old beam, and hangs a little between its ends. Where the gable of a
        front runs into it, it is as straight as it was."""
        first, last = (STRAIGHT if e in self.fronted_ends else 0.0 for e in (0, 1))
        x = min(1.0, max(0.0, (s - first) / max(self.long - first - last, 1e-6)))
        return self.rise - self.sag * sin(pi * x) * (1 + self.lean * cos(pi * x))

    def height(self, s, t):
        return self.ridge(s) * (1 - t)

    def at(self, s, w, t, y=None):
        x = s / self.long
        top = self.a + (self.b - self.a) * x
        n, f = self.eaves[w]
        # Past the walls it goes on the way it went, as far as the eaves reach.
        low = n + (f - n) * x
        flat = top + (low - top) * min(t, 1.0) + self.out[w] * max(t - 1.0, 0.0) * self.half[w]
        return np.array((flat[0], self.eave + (self.height(s, t) if y is None else y), flat[1]))

    # What it is made of.

    def add(self, of, points, way, uv, shade=1.0, normals=None, small=False, second=None, clean=False):
        points = [np.asarray(q, float) for q in points]
        turn = sum((np.cross(a - points[0], b - points[0]) for a, b in zip(points[1:], points[2:])), np.zeros(3))
        if np.linalg.norm(turn) < 1e-6:
            return
        way = unit(turn) if way is None else unit(np.asarray(way, float))
        if turn @ way < 0:
            points, uv = points[::-1], list(uv)[::-1]
            normals = normals and normals[::-1]
        self.pieces.append(dict(of=of, points=points, normals=normals or [way] * len(points), uv=list(uv), shade=shade, small=small, clean=clean))

    def tiles(self, points, way=None, across=None, shade=1.0, small=False, clean=False):
        """A piece of roof: the courses run level, and the lower edge of a tile has the higher v."""
        points = [np.asarray(q, float) for q in points]
        n = unit(np.cross(points[1] - points[0], points[2] - points[0]))
        n = n if n[1] > 0 else -n
        level = unit(np.cross(n, (0, 1, 0))) if across is None else across
        down = np.cross(level, n)
        down = down if down[1] < 0 else -down
        o = self.at(0, 1, 1)
        self.add("roof", points, n, [((q - o) @ level / TILE, (q - o) @ down / TILE) for q in points], shade, small=small, clean=clean)

    def wall(self, points, way, of="wall", shade=1.0, small=False):
        way = unit(np.asarray(way, float))
        level = unit(np.cross((0, 1, 0), way))
        self.add(of, points, way, [(q @ level / TILE, q[1] / TILE) for q in (np.asarray(q, float) for q in points)], shade, small=small)

    def board(self, a, b, wide, deep, way, small=True, shade=1.0, of="oak"):
        """A squared timber with its face towards `way`. Nobody sees the back of it."""
        a, b, way = np.asarray(a, float), np.asarray(b, float), unit(np.asarray(way, float))
        axis = unit(b - a)
        side = unit(np.cross(way, axis)) * wide / 2
        long = np.linalg.norm(b - a) / 3.5
        front = way * deep
        self.add(of, [a - side + front, b - side + front, b + side + front, a + side + front], way, [(0, 0), (0, long), (wide / 3.5, long), (wide / 3.5, 0)], shade, small=small)
        # Of what nobody sees from afar its edge is not seen from near by either: it stands out a hand's breadth at most.
        for s in () if small else (-1, 1):
            self.add(of, [a + side * s, b + side * s, b + side * s + front, a + side * s + front], side * s, [(0, 0), (0, long), (deep / 3.5, long), (deep / 3.5, 0)], shade * 0.8, small=small)

    def cap(self, points, small=False):
        """The round tiles along a ridge."""
        for p, q in zip(points, points[1:]):
            d = unit(q - p)
            side = unit(np.cross(d, (0, 1, 0))) * 0.20
            for s in (-1, 1):
                corners = [p + (0, 0.09, 0), q + (0, 0.09, 0), q + side * s - (0, 0.05, 0), p + side * s - (0, 0.05, 0)]
                self.add("roof", corners, np.cross(d, np.cross((0, 1, 0), d)) + side * s * 2, [(0, 0), (np.linalg.norm(q - p) / TILE, 0), (np.linalg.norm(q - p) / TILE, 0.05), (0, 0.05)], small=small)

    # The large form.

    def slopes(self, parts):
        ends = []
        for e in (0, 1):
            f = self.hips[e]
            # A half hip leans at 56 degrees, so it takes this much of the ridge.
            ends.append((f, f * self.rise / tan(radians(56)) - self.verge if f else -self.verge))
        (fa, sa), (fb, sb) = ends
        sb = self.long - sb
        first, last = (STRAIGHT if 0 in self.fronted_ends and self.sag else sa), (self.long - STRAIGHT if 1 in self.fronted_ends and self.sag else sb)
        top = [(sa, 0.0)] + [(first + (last - first) * i / parts, 0.0) for i in range(1 if first == sa else 0, parts if last == sb else parts + 1)] + [(sb, 0.0)]
        if fa:
            top = [(-self.verge, fa)] + top
        if fb:
            top = top + [(self.long + self.verge, fb)]
        for w in (-1, 1):
            low = 1 + self.reach[w] / self.half[w]
            for (s0, t0), (s1, t1) in zip(top, top[1:]):
                self.tiles([self.at(s0, w, low), self.at(s1, w, low), self.at(s1, w, t1), self.at(s0, w, t0)])
        for e, (f, s) in enumerate(((fa, sa), (fb, sb))):
            edge = -self.verge if e == 0 else self.long + self.verge
            wall = 0.0 if e == 0 else self.long
            way = np.array((self.along[0], 0, self.along[1])) * (-1 if e == 0 else 1)
            foot = [self.at(wall, w, 1.0) for w in (-1, 1)]
            if f:
                tip, sides = self.at(s, 1, 0), [self.at(edge, w, f) for w in (-1, 1)]
                self.tiles([sides[0], sides[1], tip])
                for q in sides:
                    self.cap([q, tip], small=True)
                self.board(sides[0] - (0, 0.07, 0), sides[1] - (0, 0.07, 0), 0.14, 0.03, way)
                # The wall goes up under the hip, and the hip is this high there.
                part = self.verge / abs(s - edge)
                y = self.height(edge, f) + (self.ridge(s) - self.height(edge, f)) * part
                t = 1 - y / self.ridge(wall)
                self.wall([foot[0], foot[1], self.at(wall, 1, t), self.at(wall, -1, t)], way)
            else:
                self.wall([foot[0], foot[1], self.at(wall, 1, 0)], way)
        self.cap([self.at(s, 1, 0) for s, t in top if t == 0.0])
        inside = [CLEAR if e in self.fronted_ends else 0.25 for e in (0, 1)]
        self.span = (max(sa, 0) + inside[0], min(sb, self.long) - inside[1])

    # What stands on it.

    def gabled(self, w, s, wide, t, walls, steep, face, over=0.24):
        """A small house that looks out of the roof: its front at `t`, `walls` high there, and a gable over it. At t = 1 it
        stands on the wall of the house, and is a gable across the long side."""
        base, half = self.height(s, t), wide / 2
        low, top = base + walls, base + walls + half * steep
        ridge = self.ridge(s)
        back = lambda y: 1 - y / ridge - 0.02
        front = lambda x, y: self.at(s + x, w, t, y)
        way = np.array((self.out[w][0], 0, self.out[w][1]))
        level = np.array((self.along[0], 0, self.along[1]))
        self.wall([front(-half, base - 0.05), front(half, base - 0.05), front(half, low), front(0, top), front(-half, low)], way)
        # Its cheeks are boarded.
        for x in (-1, 1):
            self.wall([front(half * x, base - 0.05), front(half * x, low), self.at(s + half * x, w, back(low), low)], level * x, "oak", 0.85)
        ahead, aside = t + over / self.half[w], 0.17
        droop = low - aside * steep
        for x in (-1, 1):
            self.tiles([self.at(s + (half + aside) * x, w, ahead, droop), self.at(s, w, ahead, top), self.at(s, w, back(top), top), self.at(s + (half + aside) * x, w, back(droop), droop)])
            # The boards that cover the ends of the tiles.
            self.board(self.at(s + (half + aside) * x, w, ahead, droop - 0.05), self.at(s, w, ahead, top - 0.05), 0.15, 0.03, way, small=False)
        self.cap([self.at(s, w, ahead, top), self.at(s, w, back(top), top)], small=True)
        self.front(front, way, half, base, low, top, face)
        return top

    def shed(self, w, s, wide, t, walls, end, face):
        """A long low light under a roof of its own that lies flatter than the rest."""
        base, half = self.height(s, t), wide / 2
        low, top = base + walls, self.height(s, end)
        front = lambda x, y: self.at(s + x, w, t, y)
        way = np.array((self.out[w][0], 0, self.out[w][1]))
        level = np.array((self.along[0], 0, self.along[1]))
        self.wall([front(-half, base - 0.05), front(half, base - 0.05), front(half, low), front(-half, low)], way)
        for x in (-1, 1):
            self.wall([front(half * x, base - 0.05), front(half * x, low), self.at(s + half * x, w, end, top)], level * x, "oak", 0.85)
        ahead = t + 0.26 / self.half[w]
        droop = low - (top - low) / (t - end) * (ahead - t)
        self.tiles([self.at(s - half - 0.16, w, ahead, droop + 0.03), self.at(s + half + 0.16, w, ahead, droop + 0.03), self.at(s + half + 0.16, w, end, top + 0.03), self.at(s - half - 0.16, w, end, top + 0.03)])
        self.board(self.at(s - half - 0.16, w, ahead, droop - 0.03), self.at(s + half + 0.16, w, ahead, droop - 0.03), 0.13, 0.03, way, small=False)
        self.front(front, way, half, base, low, low, face)

    def front(self, front, way, half, base, low, top, face):
        """What is in the wall that looks out: panes, a hatch with a beam for the rope, or slats that let the air in."""
        off = lambda q, far: q + way * far
        flat = lambda x0, x1, y0, y1, far: [off(front(x, y), far) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
        for x in (-half + 0.07, half - 0.07):
            self.board(front(x, base), front(x, low), 0.14, 0.05, way)
        if top > low:
            self.board(front(-half, low), front(half, low), 0.14, 0.06, way)
        if face == "hatch":
            wide, high = min(half - 0.18, 0.75), low - base - 0.22
            for x in (-1, 1):
                self.wall(flat(*sorted((0.015 * x, wide * x)), base + 0.12, base + 0.12 + high, 0.03), way, "oak", 0.55)
                self.board(off(front(0.06 * x, base + 0.45), 0.03), off(front(wide * x, base + 0.45), 0.03), 0.07, 0.015, way, shade=0.25)
            y = low + (top - low) * 0.42
            tip = off(front(0, y), 0.95)
            self.board(front(0, y), tip, 0.15, 0.08, (0, 1, 0), small=False)
            self.board(front(0, y), tip, 0.15, 0.08, (0, -1, 0), small=False)
            self.board(tip - way * 0.10, tip - way * 0.10 - np.array((0, 0.75, 0)), 0.03, 0.015, way)
            self.board(tip - way * 0.10 + np.array((0, -0.72, 0)), tip - way * 0.10 - np.array((0, 0.92, 0)), 0.10, 0.05, way, shade=0.3)
            return
        if face == "slats":
            y0, y1 = base + 0.14, low - 0.10
            self.wall(flat(-half + 0.14, half - 0.14, y0, y1, 0.015), way, "oak", 0.12)
            for i in range(4):
                y = y0 + 0.08 + (y1 - y0) * (i + 0.5) / 4
                self.board(off(front(-half + 0.12, y), 0.02), off(front(half - 0.12, y), 0.02), 0.13, 0.035, way, shade=0.8)
            return
        # Panes no wider than those of the storeys below, with the wall to be seen round them, and one more under a high gable.
        if top - low > 1.25:
            self.pane(front, off, flat, way, -0.29, 0.29, low + 0.20, low + 0.20 + min(0.72, (top - low) * 0.42))
        n = max(1, round((2 * half - 0.5) / 1.05))
        step, y0, y1 = (2 * half - 0.36) / n, base + 0.34, low - 0.06
        for i in range(n):
            pane = min(0.80, step - 0.22)
            x0 = -half + 0.18 + step * (i + 0.5) - pane / 2
            x1 = x0 + pane
            self.pane(front, off, flat, way, x0, x1, y0, y1)

    def pane(self, front, off, flat, way, x0, x1, y0, y1):
        self.add("glass", flat(x0, x1, y0, y1, 0.02), way, [(0, 0.3), (0.3, 0.3), (0.3, 0), (0, 0)])
        for a, b in (((x0, y0), (x0, y1)), ((x1, y0), (x1, y1)), ((x0 - 0.04, y0), (x1 + 0.04, y0)), ((x0, y1), (x1, y1)), (((x0 + x1) / 2, y0), ((x0 + x1) / 2, y1))):
            self.board(off(front(*a), 0.02), off(front(*b), 0.02), 0.07, 0.035, way)

    def stack(self, s, count, wide=0.36):
        """A chimney on the ridge, with a course that stands out and a pot for every flue."""
        o = self.at(s, 1, 0)
        d = np.array((self.along[0], 0, self.along[1]))
        n = np.array((-d[2], 0, d[0]))
        long = wide * (1 + 0.62 * (count - 1))
        def box(y0, y1, u, v, of="stone", shade=1.0, small=False, lid=True, at=0.0):
            c = [o + d * (a * u + at) + n * b * v for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            for i in range(4):
                p, q = c[i], c[(i + 1) % 4]
                self.wall([p + (0, y0, 0), q + (0, y0, 0), q + (0, y1, 0), p + (0, y1, 0)], (p + q) / 2 - (o + d * at), of, shade, small)
            if lid:
                self.add(of, [q + np.array((0, y1, 0)) for q in c], (0, 1, 0), [(0, 0), (u / 3.5, 0), (u / 3.5, v / 3.5), (0, v / 3.5)], shade * 0.6, small=small)
        box(-0.75, 1.02, long, wide)
        box(0.88, 1.02, long + 0.08, wide + 0.08, small=True)
        box(1.02, 1.16, long + 0.03, wide + 0.03)
        for i in range(count):
            box(1.16, 1.38, 0.13, 0.13, "roof", 1.1, at=(i - (count - 1) / 2) * wide * 1.24)
        return o + np.array((0, 1.5, 0))

    def patch(self, w, s, t, wide, high, shade, clean=True):
        """Where the roof was mended: some courses of tiles of another firing, with ragged ends."""
        course = 0.34 / hypot(self.half[w], self.rise)
        rows = max(2, round(high / 0.34))
        r = [share(stable(f"{s:.2f}{w}"), 50 + i) for i in range(2 * rows)]
        run = 0
        for i in range(rows):
            a, b = s - wide / 2 + 0.55 * r[2 * i], s + wide / 2 - 0.55 * r[2 * i + 1]
            t0, t1 = t + course * i, t + course * (i + 1)
            self.tiles([self.at(a, w, t1, self.height(a, t1) + 0.022), self.at(b, w, t1, self.height(b, t1) + 0.022), self.at(b, w, t0, self.height(b, t0) + 0.022), self.at(a, w, t0, self.height(a, t0) + 0.022)], shade=shade, small=True, clean=clean)


def before(house, ring, eave):
    """The roof that every house had: two planes, a cap and one chimney or two."""
    k = Roof(ring, eave)
    k.slopes(1)
    h = stable(house["id"])
    if k.long >= 2.5:
        two = k.long > 15.0 and h % 3 == 0
        for i in range(2 if two else 1):
            s = k.long * (0.26 + 0.48 * i if two else 0.28 + (h % 45) / 100)
            o, d = k.at(s, 1, 0), np.array((k.along[0], 0, k.along[1]))
            n = np.array((-d[2], 0, d[0]))
            for y0, y1, u in ((-0.75, 1.25, 0.36), (1.22, 1.38, 0.48)):
                c = [o + d * a * u + n * b * u for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
                for j in range(4):
                    p, q = c[j], c[(j + 1) % 4]
                    k.wall([p + (0, y0, 0), q + (0, y0, 0), q + (0, y1, 0), p + (0, y1, 0)], (p + q) / 2 - o, "stone")
                for y, up in ((y0, -1), (y1, 1)):
                    k.add("stone", [q + np.array((0, y, 0)) for q in c], (0, up, 0), [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
    return k


class Pieces:
    """What several roofs beside each other are made of."""

    def __init__(self, roofs):
        self.pieces, self.hips, self.sag = [p for k in roofs for p in k.pieces], [0.0, 0.0], max(k.sag for k in roofs)


def rows(house, ring, eave, n):
    """A house so wide that one roof over it lay as flat as a floor: `n` of them side by side, with a gutter between, each
    as high as the one that was there."""
    h = stable(house["id"])
    p = [np.array(q, float) for q in ring]
    if np.hypot(*(p[1] - p[0])) > np.hypot(*(p[2] - p[1])):
        p = p[1:] + p[:1]
    roofs = []
    for i in range(n):
        a, b = i / n, (i + 1) / n
        near, far = lambda x: p[0] + (p[1] - p[0]) * x, lambda x: p[3] + (p[2] - p[3]) * x
        k = Roof([near(a), near(b), far(b), far(a)], eave, 4.2, (EAVES if i == 0 else 0.0, EAVES if i == n - 1 else 0.0))
        k.sag, k.lean = 0.12 + 0.14 * share(h, 60 + i), 0.7 * (share(h, 63 + i) - 0.5)
        k.slopes(6)
        # Hatches with a beam over the two long sides, and slats that let the draught through the lofts.
        for w in (-1, 1):
            outer = (w == -1 and i == 0) or (w == 1 and i == n - 1)
            for j in range(3):
                s = k.long * (j + 0.5 + 0.24 * (share(h, 66 + 8 * i + 3 * w + j) - 0.5)) / 3
                if outer:
                    k.gabled(w, s, 2.3, 0.82, 1.35, 0.9, "hatch")
                elif (i + j + (w > 0)) % 2 == 0:
                    k.shed(w, s, 2.6, 0.62, 0.55, 0.16, "slats")
        for j in range(2):
            w = 1 if share(h, 90 + 2 * i + j) < 0.5 else -1
            k.patch(w, k.long * (0.14 + 0.72 * share(h, 96 + 2 * i + j)), 0.12 + 0.2 * share(h, 102 + 2 * i + j), 2.0 + 2.2 * share(h, 108 + 2 * i + j), 1.0 + share(h, 114 + 2 * i + j), (1.28, 0.74)[j])
        roofs.append(k)
    roofs[0].stack(roofs[0].long * 0.34, 2)
    roofs[-1].stack(roofs[-1].long * 0.70, 1)
    return Pieces(roofs)


# The old Gaunt house, whose walls go round two corners: from where to where each of its roofs goes in the plan.
GAUNT = (((-166.8, -121.8), (-15.9, -5.9)), ((-157.8, -121.8), (-5.9, 4.767)), ((-157.8, -121.8), (4.767, 15.433)), ((-157.8, -121.8), (15.433, 26.1)), ((-166.8, -121.8), (26.1, 32.1)))
# How thick the head of its wall is.
COPING = 0.42


def sunk(house, ring, eave):
    """The old Gaunt house had a lid. Its walls stay as high as they are, and five roofs lie side by side behind the head
    of them, with their ridges no higher than the lid was."""
    h = stable(house["id"])
    top, roofs = eave + 0.08, []
    for i, ((x0, x1), (z0, z1)) in enumerate(GAUNT):
        a, b = x0 + COPING, x1 - COPING
        c, d = z0 + (COPING if i == 0 else 0), z1 - (COPING if i == len(GAUNT) - 1 else 0)
        rise = min(4.2, max(1.25, (d - c) * 0.32 + 0.65))
        k = Roof([(a, c), (a, d), (b, d), (b, c)], top - 0.09 - rise, rise, (0.0, 0.0), 0.0)
        k.sag, k.lean = 0.10 + 0.16 * share(h, 60 + i), 0.7 * (share(h, 66 + i) - 0.5)
        k.slopes(6)
        for w in (-1, 1):
            for j in range(3):
                s = k.long * (j + 0.5 + 0.3 * (share(h, 72 + 8 * i + 3 * w + j) - 0.5)) / 3
                if rise > 3 and (i + 2 * j + (w > 0)) % 3 == 0:
                    k.shed(w, s, 2.4 + 1.2 * share(h, 120 + i + j), 0.60, 0.55, 0.16, "slats" if (i + j) % 2 else "panes")
        for j in range(2):
            w = 1 if share(h, 90 + 2 * i + j) < 0.5 else -1
            k.patch(w, k.long * (0.12 + 0.76 * share(h, 100 + 2 * i + j)), 0.14 + 0.2 * share(h, 110 + 2 * i + j), 1.6 + 2.0 * share(h, 130 + 2 * i + j), 0.9 + share(h, 140 + 2 * i + j), (1.28, 0.74)[j])
        roofs.append(k)
    # No chimney stands higher than the others of the city do over their ridges.
    roofs[1].stack(roofs[1].long * 0.30, 3)
    roofs[3].stack(roofs[3].long * 0.72, 2)
    # The head of the wall, and its side towards the roofs.
    k = roofs[0]
    p = [np.array(q, float) for q in ring]
    turn = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(p, p[1:] + p[:1]))
    out = [unit(np.array((b - a)[::-1]) * (1, -1)) * (1 if turn > 0 else -1) for a, b in zip(p, p[1:] + p[:1])]
    inner = [q - (out[i - 1] + out[i]) * COPING for i, q in enumerate(p)]
    for i in range(len(p)):
        a, b, c, d = p[i], p[(i + 1) % len(p)], inner[(i + 1) % len(p)], inner[i]
        at = lambda q, y: np.array((q[0], y, q[1]))
        k.add("wall", [at(q, top) for q in (a, b, c, d)], (0, 1, 0), [(q[0] / TILE, q[1] / TILE) for q in (a, b, c, d)])
        k.wall([at(d, top - 4.3), at(c, top - 4.3), at(c, top), at(d, top)], -np.array((out[i][0], 0, out[i][1])), shade=0.8)
    return Pieces(roofs)


def lid(ring, eave):
    """What the old Gaunt house had."""
    k = Roof([ring[0], ring[1], ring[2], ring[4]], eave)
    for (x0, x1), (z0, z1) in GAUNT:
        q = [np.array((x, eave + 0.08, z)) for x, z in ((x0, z0), (x1, z0), (x1, z1), (x0, z1))]
        k.add("roof", q, (0, 1, 0), [(v[0] / TILE, v[2] / TILE) for v in q])
    return k


def plan(house, k, trades=(), street=0, free=lambda ring: True, plain=False, ends=(), sides=()):
    """What goes on the roof of a house. `street` is the side that looks out, if one of the long ones does, and `free` says
    whether a piece of the plan is clear of the neighbours. `plain` is for those that are built by another. `ends` and
    `sides` are the walls that carry a front."""
    k.fronted_ends, k.fronted_sides = set(ends), set(sides)
    h, use, floors = stable(house["id"]), house["use"], house["levels"]
    of = lambda n: share(h, 100 + n)
    trades = set(trades)
    kept, poor = bool(trades & KEPT) or of(1) < 0.18, bool(trades & POOR) or (floors == 1 and of(1) > 0.6)
    long, half = k.long, min(k.half.values())
    busy = {-1: [], 1: []}

    def room(w, s, wide, t0, t1, reach=0.0):
        a, b = s - wide / 2, s + wide / 2
        if a < k.span[0] or b > k.span[1] or w in sides and t1 > 1 - (CLEAR - 0.24) / k.half[w] or any(a < y + 0.45 and b > x - 0.45 for x, y in busy[w]):
            return False
        ring = [k.at(x, w, t)[[0, 2]] for x, t in ((a, t1), (b, t1), (b, t1 + (0.3 + reach) / k.half[w]), (a, t1 + (0.3 + reach) / k.half[w]))]
        return free(ring)

    def put(w, s, wide):
        busy[w].append((s - wide / 2, s + wide / 2))

    # A roof that is kept hangs least. A long one hangs more than a short one.
    # The lean-to of a front lies on the foot of the roof, which has to keep its slope there.
    if not plain and not sides:
        k.sag = min(0.26, long * (0.004 if kept else 0.0085 + 0.008 * of(2) + (0.004 if poor else 0)))
        k.lean = 0.7 * (of(3) - 0.5)
    stone = house["material"] in ("fieldstone", "limestone")
    hip = {"residential": 0.42, "workshop": 0.40, "tavern": 0.55, "lodging": 0.55, "trade": 0.22, "storage": 0.12, "industrial": 0.25}.get(use, 0.2)
    if not plain and k.rise > 1.9 and long > 2.0 * half * 0.9 and of(4) < hip * (0.6 if stone else 1):
        cut = 0.34 + 0.16 * of(5)
        both = of(6) < 0.6 and long > 9
        k.hips = [cut if (both or of(7) < 0.5) and 0 not in ends else 0.0, cut if (both or of(7) >= 0.5) and 1 not in ends else 0.0]
    k.slopes(1 if long < 6 or k.sag == 0 else 3 if long < 11 else 4)
    if k.span[1] - k.span[0] < 1.0:
        middle = long / 2
        k.span = (middle - 0.5, middle + 0.5)
    faces = [street, -street] if street else ([1, -1] if of(8) < 0.5 else [-1, 1])
    middle = (k.span[0] + k.span[1]) / 2
    high = 0.90 * k.rise - k.sag

    def across(w, s, wide, walls, face):
        """A gable on the wall itself, no higher than nine tenths of the roof."""
        steep = min(1.15, (high - walls) / (wide / 2))
        reach = 0.75 if face == "hatch" else 0
        if steep >= 0.7 and room(w, s, wide + 0.4, 0, 1, reach):
            k.gabled(w, s, wide, 1.0, walls, steep, face)
            put(w, s, wide + 0.4)
            return True
        return False

    def dormer(w, s, wide, t, walls, face="panes"):
        t = min(t, 1 - CLEAR / k.half[w]) if w in sides else t
        base = k.height(s, t)
        steep = min(1.05, (high - base - walls) / (wide / 2))
        if steep >= 0.6 and room(w, s, wide + 0.4, 0, t):
            k.gabled(w, s, wide, t, walls, steep, face)
            put(w, s, wide + 0.4)
            return True
        return False

    def light(w, s, wide, t, walls, face="panes"):
        t = min(t, 1 - CLEAR / k.half[w]) if w in sides else t
        wide = min(wide, k.span[1] - k.span[0] - 0.6)
        end = max(0.10, 1 - high / k.ridge(s))
        if wide >= 1.3 and k.height(s, t) + walls < k.height(s, end) - 0.35 and room(w, s, wide + 0.3, 0, t):
            k.shed(w, s, wide, t, walls, end, face)
            put(w, s, wide + 0.3)
            return True
        return False

    # A window that somebody stands at is as large as one of the storeys below, and a long roof has more of them.
    window = lambda n: 1.75 + 0.40 * of(n)
    many = lambda every: max(1, int((k.span[1] - k.span[0]) / every))
    row = lambda n: [k.span[0] + (k.span[1] - k.span[0]) * (i + 0.5) / n for i in range(n)]
    a, b = faces
    if not plain:
        if use in ("storage", "industrial") and k.rise > 1.8:
            walls = 1.55 if k.rise > 2.9 else 1.25 if k.rise > 2.3 else 0.9
            for s in row(many(10)) if long > 15 else [middle + (of(9) - 0.5) * 0.25 * long]:
                across(a, s, 2.5, walls, "hatch") or across(b, s, 2.5, walls, "hatch") or dormer(a, s, 2.0, 0.80, 1.1, "hatch")
            for s in row(many(11)) if long > 9 and of(10) < 0.8 else ():
                light(b, s + (of(11) - 0.5) * 1.6, 2.4 + 1.6 * of(12), 0.62, 0.55, "slats")
        elif trades & DRAUGHT:
            light(b, middle, 0.45 * long, 0.66, 0.60, "slats")
            dormer(a, middle + (of(9) - 0.5) * 0.3 * long, window(13), 0.76, 1.12)
        elif trades & LIGHT:
            light(a, middle, min(5.4, 0.55 * long), 0.78, 1.05)
            dormer(b, middle + (of(9) - 0.5) * 0.4 * long, window(13), 0.76, 1.12)
        elif use in ("trade", "tavern", "lodging"):
            # Whoever sells shows a gable to the street, and a large house two.
            done, wide = False, min(4.6, max(2.8, 0.38 * long))
            for s in row(2) if long > 16 else [middle + (of(10) - 0.5) * 0.18 * long]:
                done |= floors >= 2 and of(9) < 0.82 and across(a, s, wide, 1.2 if k.rise > 3.1 else 1.0 if k.rise > 2.7 else 0.7, "panes")
            if done:
                for s in (k.span[0] + 1.35, k.span[1] - 1.35):
                    dormer(a, s, 1.6, 0.74, 1.05)
            else:
                for s in row(max(2, many(5.5))):
                    dormer(a, s, window(13), 0.76, 1.12)
            if of(11) < 0.7:
                for s in row(many(6.5)):
                    dormer(b, s, window(14), 0.76, 1.12)
        elif use == "workshop":
            light(a, middle, min(4.8, 0.5 * long), 0.78, 1.0) if of(9) < 0.6 else across(a, middle, 2.4, 1.3 if k.rise > 2.7 else 0.9, "hatch")
            if of(10) < 0.5:
                dormer(b, middle + (of(11) - 0.5) * 0.4 * long, window(13), 0.76, 1.12)
        elif floors >= 2 and not poor:
            n = 0 if of(9) < 0.18 else 1 if of(9) < 0.60 or long < 10 else 2
            if not (floors >= 3 and of(15) < 0.28 and across(a, middle, min(3.8, max(2.6, 0.32 * long)), 0.8, "panes")):
                for s in row(n):
                    dormer(a, s + (of(12) - 0.5) * 0.8, window(13), 0.76, 1.12)
            if of(10) < 0.5:
                dormer(b, middle + (of(11) - 0.5) * 0.4 * long, window(14), 0.76, 1.12)
    # The fires stay where they were, for the smoke comes from there.
    if long >= 2.5:
        two = long > 15.0 and h % 3 == 0
        for i in range(2 if two else 1):
            s = long * (0.26 + 0.48 * i if two else 0.28 + (h % 45) / 100)
            s = min(max(s, k.span[0] + 0.3), k.span[1] - 0.3)
            flues = 3 if trades & FIRE or use == "tavern" else 2 if floors >= 3 or use in ("trade", "lodging") or of(14 + i) < 0.3 else 1
            k.stack(s, 1 if use == "storage" else flues)
    for i in range(0 if kept else 1 + (of(16) < 0.45) + 2 * poor):
        w = 1 if of(20 + i) < 0.5 else -1
        wide, tall = 1.1 + 1.5 * of(24 + i), 0.7 + 0.9 * of(28 + i)
        s, t = k.span[0] + wide / 2 + (k.span[1] - k.span[0] - wide) * of(32 + i), 0.18 + 0.5 * of(36 + i)
        if all(s + wide / 2 < x or s - wide / 2 > y for x, y in busy[w]):
            k.patch(w, s, t, wide, tall, (1.28, 0.74, 1.45)[int(3 * of(40 + i))], clean=of(44 + i) < 0.7)
            put(w, s, wide)
    return k
