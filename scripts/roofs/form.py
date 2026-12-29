"""The roofs of the houses, so that no two of them look alike from above.

`plan.py` says which form each house gets and writes it down, a line for every roof and for every thing on it, in
`assets/places/roofs.tsv`. `build(lines, ring, eave)` here makes the pieces of it: what they are of, their corners in space,
the way they face, their picture and their shade. `src/city/roofs.rs` builds the same out of the same lines for the game.

Nothing is higher than the straight ridge that all houses had, and nothing reaches further out than its eaves did, but for the
beam of a hoist.
"""
from math import cos, hypot, pi, sin

import numpy as np

U32 = 0xFFFFFFFF
EAVES, VERGE = 0.55, 0.32
TILE = 7.0
# The colour of a pane without a light behind it, times the timber that it is drawn with.
DARK = (0.50, 0.90, 1.90)
# The same for a pot of burnt clay, which is so small that it goes with the timber.
POT = (6.6, 4.4, 4.2)
# How far the timbers in a gable stand out.
PROUD = 0.05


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
    return ((v ^ (v >> 16)) & 0xFFFF) / 65536.0


def unit(v):
    return v / max(np.linalg.norm(v), 1e-9)


def rise_of(ring):
    """How high the ridge of a house stands over its eaves."""
    first, second = (np.hypot(*np.subtract(ring[k + 1], ring[k])) for k in (0, 1))
    return min(4.2, max(1.25, min(first, second) * 0.32 + 0.65))


def frame(ring):
    """The corners of a house from the first end of its ridge to the other, on the one side of it and on the other."""
    p = [np.array(q, float) for q in ring]
    if np.hypot(*(p[1] - p[0])) <= np.hypot(*(p[2] - p[1])):
        return (p[0], p[3]), (p[1], p[2])
    return (p[1], p[0]), (p[2], p[3])


def part(ring, u0, u1, v0, v1, turn):
    """The eaves of a roof over a part of a house, `u` along its ridge and `v` across it. A turned one has its ridge across."""
    (a, b), (c, d) = frame(ring)
    at = lambda u, v: (a + (b - a) * u) * (1 - v) + (c + (d - c) * u) * v
    if turn:
        return (at(u0, v0), at(u0, v1)), (at(u1, v0), at(u1, v1))
    return (at(u0, v0), at(u1, v0)), (at(u0, v1), at(u1, v1))


def upward(points):
    """A face of four corners that is not quite flat is cut along the diagonal that lies higher, so that nothing of it is lower than
    the beams beneath it. The cut goes from the first corner."""
    if len(points) != 4:
        return points
    a, b, c, d = points
    cross = lambda p, q: p[0] * q[2] - p[2] * q[0]
    area = cross(c - a, d - b)
    if abs(area) < 1e-6:
        return points
    s, t = cross(b - a, d - b) / area, cross(b - a, c - a) / area
    return points if a[1] + (c[1] - a[1]) * s >= b[1] + (d[1] - b[1]) * t else [b, c, d, a]


class Roof:
    """One roof. A place on it is `s`, in metres along the ridge from its first end, and `t` from the ridge (0) down to the
    wall (1) on the side `w` (0 or 1)."""

    def __init__(self, eaves, eave, rise, ends, reach=(EAVES, EAVES), sag=0.0, lean=0.0, straight=(0.0, 0.0), parts=1, tiles=(None, None)):
        self.eaves, self.eave, self.rise, self.ends, self.reach = eaves, eave, rise, ends, reach
        self.a, self.b = (eaves[0][0] + eaves[1][0]) / 2, (eaves[0][1] + eaves[1][1]) / 2
        self.long = float(np.hypot(*(self.b - self.a)))
        self.along = (self.b - self.a) / self.long
        middle = (self.a + self.b) / 2
        self.half = [float(np.hypot(*((n + f) / 2 - middle))) for n, f in eaves]
        self.out = [((n + f) / 2 - middle) / h for (n, f), h in zip(eaves, self.half)]
        self.sag, self.lean, self.straight, self.parts, self.tiles = sag, lean, straight, parts, tiles
        self.notches = ([], [])
        self.over = []
        self.pieces = []

    # Where things are.

    def ridge(self, s):
        """How high the ridge is over the eaves. It is an old beam, and hangs between its ends. Where the gable of a front runs
        into it, it is as straight as it was."""
        first, last = self.straight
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

    def tips(self):
        """Where the ridge ends, and how far down from it a hip begins there."""
        tips = []
        for verge, cut, pitch in self.ends:
            tips.append((max(cut * self.rise / pitch - verge, 0.0) if cut else -verge if verge > 0 else 0.0, cut))
        (sa, fa), (sb, fb) = tips
        return (sa, fa), (self.long - sb, fb)

    def top(self, at):
        """How high the roof is over the eaves at a place in the plan. None where there is none."""
        at = np.asarray(at, float)
        x = 0.5
        for _ in range(4):
            top = self.a + (self.b - self.a) * x
            w = int((at - self.a) @ self.out[1] - self.along @ (at - self.a) * (self.along @ self.out[1]) > 0)
            n, f = self.eaves[w]
            low = n + (f - n) * x
            reach = low - top
            t = (at - top) @ reach / (reach @ reach)
            x += (at - (top + reach * t)) @ self.along / self.long
        s = x * self.long
        far = (at - low) @ self.out[w] if t > 1 else 0.0
        t = 1 + far / self.half[w] if t > 1 else t
        verges = [max(verge, 0.0) for verge, _, _ in self.ends]
        if not (-verges[0] <= s <= self.long + verges[1]) or t > 1 + self.reach[w] / self.half[w]:
            return None
        cut = t > 1 and any(p <= s <= q for p, q in self.notches[w])
        best = None if cut else self.height(s, t)
        for (tip, f), edge in zip(self.tips(), (-verges[0], self.long + verges[1])):
            if f and best is not None and abs(s - edge) < abs(tip - edge):
                foot, head = self.height(edge, f), self.ridge(tip)
                best = min(best, foot + (head - foot) * (s - edge) / (tip - edge))
        for side, s0, half, front, back, low, steep, y0 in self.over:
            if side == w and abs(s - s0) <= half and back <= t <= front:
                y = low - abs(s - s0) * steep if steep is not None else y0[0] + (y0[1] - y0[0]) * (t - back) / (front - back)
                best = y if best is None else max(best, y)
        return best

    # What it is made of.

    def add(self, of, points, way, uv, shade=1.0, small=False, side=None, clean=False):
        points, uv = [np.asarray(q, float) for q in points], list(uv)
        keep = [i for i in range(len(points)) if np.linalg.norm(points[i] - points[i - 1]) > 1e-4]
        points, uv = [points[i] for i in keep], [uv[i] for i in keep]
        if len(points) < 3:
            return
        turn = sum((np.cross(a - points[0], b - points[0]) for a, b in zip(points[1:], points[2:])), np.zeros(3))
        if np.linalg.norm(turn) < 1e-4:
            return
        way = unit(turn) if way is None else unit(np.asarray(way, float))
        if turn @ way < 0:
            points, uv = points[:1] + points[:0:-1], uv[:1] + uv[:0:-1]
        self.pieces.append(dict(of=of, points=points, normals=[way] * len(points), uv=uv, shade=shade, small=small, clean=clean, tile=self.tiles[side or 0]))

    def tile(self, w, points, shade=1.0, clean=False):
        """A piece of roof: the courses run level, and the lower edge of a tile has the higher v."""
        points = upward([np.asarray(q, float) for q in points])
        n = sum((np.cross(a - points[0], b - points[0]) for a, b in zip(points[1:], points[2:])), np.zeros(3))
        n = unit(n if n[1] > 0 else -n)
        level = unit(np.cross(n, (0, 1, 0)))
        down = np.cross(level, n)
        down = down if down[1] < 0 else -down
        o = self.at(0, 1, 1)
        self.add("roof", points, n, [((q - o) @ level / TILE, (q - o) @ down / TILE) for q in points], shade, side=w, clean=clean)

    def hung(self, w, points, way, shade):
        """Tiles hung on something upright that looks `way`, as those on the roof."""
        way = unit(np.asarray(way, float))
        level, o = np.cross(way, (0, 1, 0)), self.at(0, 1, 1)
        self.add("roof", points, way, [((q - o) @ level / TILE, (o[1] - q[1]) / TILE) for q in (np.asarray(q, float) for q in points)], shade, side=w)

    def wall(self, points, way, of="wall", shade=1.0, small=False):
        way = unit(np.asarray(way, float))
        level = unit(np.cross((0, 1, 0), way))
        self.add(of, points, way, [(q @ level / TILE, q[1] / TILE) for q in (np.asarray(q, float) for q in points)], shade, small=small)

    def board(self, a, b, wide, deep, way, small=True, shade=1.0, edges=False):
        """A squared timber with its face towards `way`. Nobody sees the back of it, and seldom its edges. A small one is not to be seen
        from far away."""
        a, b, way = np.asarray(a, float), np.asarray(b, float), unit(np.asarray(way, float))
        axis = unit(b - a)
        side = unit(np.cross(way, axis)) * wide / 2
        long = np.linalg.norm(b - a) / 3.5
        front = way * deep
        self.add("oak", [a - side + front, b - side + front, b + side + front, a + side + front], way, [(0, 0), (0, long), (wide / 3.5, long), (wide / 3.5, 0)], shade, small=small)
        for s in (-1, 1) if edges else ():
            self.add("oak", [a + side * s, b + side * s, b + side * s + front, a + side * s + front], side * s, [(0, 0), (0, long), (deep / 3.5, long), (deep / 3.5, 0)], shade * 0.8, small=small)

    def cap(self, w, points):
        """The round tiles along a ridge."""
        for p, q in zip(points, points[1:]):
            d = unit(q - p)
            side = unit(np.cross(d, (0, 1, 0))) * 0.20
            long = np.linalg.norm(q - p) / TILE
            for s in (-1, 1):
                corners = [p + (0, 0.09, 0), q + (0, 0.09, 0), q + side * s - (0, 0.05, 0), p + side * s - (0, 0.05, 0)]
                self.add("roof", corners, np.cross(d, np.cross((0, 1, 0), d)) + side * s * 2, [(0, 0), (long, 0), (long, 0.05), (0, 0.05)], side=w)

    # The large form.

    def slopes(self):
        (sa, fa), (sb, fb) = self.tips()
        verges = [max(verge, 0.0) for verge, _, _ in self.ends]
        first, last = self.straight[0], self.long - self.straight[1]
        bends = [sa, *(first + (last - first) * i / self.parts for i in range(self.parts + 1) if self.sag), sb]
        bends = [s for i, s in enumerate(bends) if s in (sa, sb) and i in (0, len(bends) - 1) or sa + 0.15 < s < sb - 0.15]
        if fa:
            bends = [-verges[0], *bends]
        if fb:
            bends = [*bends, self.long + verges[1]]
        # Under a hip there is a bend over the corner of the walls as well.
        corners = [s for s, f in ((0.0, fa), (self.long, fb)) if f]
        head = lambda s: fa if fa and s == -verges[0] else fb if fb and s == self.long + verges[1] else 0.0
        for w in (0, 1):
            low = 1 + self.reach[w] / self.half[w]
            cuts = corners + [s for notch in self.notches[w] for s in notch if bends[0] < s < bends[-1]]
            keep = [s for i, s in enumerate(bends) if i in (0, len(bends) - 1) or s in (sa, sb) or all(abs(s - c) > 0.25 for c in cuts)]
            for s0, s1 in zip(sorted(keep + cuts), sorted(keep + cuts)[1:]):
                foot = 1.0 if any(p <= (s0 + s1) / 2 <= q for p, q in self.notches[w]) else low
                # Under a hip the ridge falls evenly from its tip.
                over = [head(s) if s in keep else fa * (sa - s) / (sa + verges[0]) if s < sa else fb * (s - sb) / (self.long + verges[1] - sb) if s > sb else 0.0 for s in (s0, s1)]
                self.tile(w, [self.at(s0, w, foot), self.at(s1, w, foot), self.at(s1, w, over[1]), self.at(s0, w, over[0])])
        for e, (f, s) in enumerate(((fa, sa), (fb, sb))):
            if self.ends[e][0] < 0:
                continue
            edge = -verges[0] if e == 0 else self.long + verges[1]
            wall = 0.0 if e == 0 else self.long
            way = np.array((self.along[0], 0, self.along[1])) * (-1 if e == 0 else 1)
            foot = [self.at(wall, w, 1.0) for w in (0, 1)]
            if not f:
                self.wall([foot[0], foot[1], self.at(wall, 1, 0)], way)
                continue
            tip, sides = self.at(s, 1, 0), [self.at(edge, w, f) for w in (0, 1)]
            self.tile(e, [sides[0], sides[1], tip])
            # The wall goes up under the hip, and the hip is this high there.
            y = self.height(edge, f) + (self.ridge(s) - self.height(edge, f)) * verges[e] / abs(s - edge)
            if y > 0.05:
                self.board(sides[0] - (0, 0.07, 0), sides[1] - (0, 0.07, 0), 0.14, 0.03, way)
                t = 1 - y / self.ridge(wall)
                self.wall([foot[0], foot[1], self.at(wall, 1, t), self.at(wall, 0, t)], way)
        self.cap(0, [self.at(s, 1, 0) for s in bends if sa <= s <= sb])

    # What stands on it.

    def gabled(self, w, s, wide, t, walls, steep, over, face):
        """A small house that looks out of the roof: its front at `t`, `walls` high there, and a gable over it. At t = 1 it stands on
        the wall of the house, which goes on up into it, and is a gable across the long side."""
        base, half = self.height(s, t), wide / 2
        low, top = base + walls, base + walls + half * steep
        ridge = self.ridge(s)
        back = lambda y: max(1 - y / ridge - 0.02, 0.0)
        front = lambda x, y: self.at(s + x, w, t, y)
        way = np.array((self.out[w][0], 0, self.out[w][1]))
        level = np.array((self.along[0], 0, self.along[1]))
        foot = 0.0 if t >= 1 else base - 0.05
        self.wall([front(-half, foot), front(half, foot), front(half, low), front(0, top), front(-half, low)], way)
        # Its cheeks are boarded.
        if walls > 0.1:
            for x in (-1, 1):
                self.wall([front(half * x, foot), front(half * x, low), self.at(s + half * x, w, back(low), low)], level * x, "oak", 0.85)
        ahead, aside = t + over / self.half[w], 0.17
        droop = low - aside * steep
        for x in (-1, 1):
            rear = max(back(droop), 0.0)
            self.tile(w, [self.at(s + (half + aside) * x, w, ahead, droop), self.at(s, w, ahead, top), self.at(s, w, back(top), top), self.at(s + (half + aside) * x, w, min(rear, ahead), droop)])
            # The boards that cover the ends of the tiles.
            self.board(self.at(s + (half + aside) * x, w, ahead, droop - 0.05), self.at(s, w, ahead, top - 0.05), 0.15, 0.03, way)
        self.over.append((w, s, half + aside, ahead, back(top), top, steep, None))
        if face.startswith("great"):
            self.cap(w, [self.at(s, w, ahead, top), self.at(s, w, back(top), top)])
            self.great(front, way, half, walls, top, steep, face)
        else:
            self.face(front, way, half, base, low, top, face)

    def shed(self, w, s, wide, t, walls, end, face):
        """A long low light under a roof of its own that lies flatter than the rest."""
        base, half = self.height(s, t), wide / 2
        low, top = base + walls, self.height(s, end)
        front = lambda x, y: self.at(s + x, w, t, y)
        way = np.array((self.out[w][0], 0, self.out[w][1]))
        level = np.array((self.along[0], 0, self.along[1]))
        self.wall([front(-half, base - 0.05), front(half, base - 0.05), front(half, low), front(-half, low)], way)
        # Its cheeks are hung with tiles. Of boards they were paler than the roof, and from the side one saw nothing of it but them.
        for x in (-1, 1):
            self.hung(w, [front(half * x, base - 0.05), front(half * x, low), self.at(s + half * x, w, end, top)], level * x, 0.8)
        ahead = t + 0.26 / self.half[w]
        droop = low - (top - low) / (t - end) * (ahead - t)
        half += 0.16
        self.tile(w, [self.at(s - half, w, ahead, droop + 0.03), self.at(s + half, w, ahead, droop + 0.03), self.at(s + half, w, end, top + 0.03), self.at(s - half, w, end, top + 0.03)])
        edge = [self.at(s + x, w, ahead, droop + y) for x, y in ((-half, -0.09), (half, -0.09), (half, 0.03), (-half, 0.03))]
        self.hung(w, edge, way, 0.55)
        self.over.append((w, s, half, ahead, end, 0.0, None, (top + 0.03, droop + 0.03)))
        self.face(front, way, half - 0.16, base, low, low, face)

    def great(self, front, way, half, walls, top, steep, face):
        """The front of a gable as high as the roof: a row of panes, a hole for the loft over them, and in a house of timber its
        frame. Or it is the gable of a warehouse, with a hatch."""
        off = lambda q, far: q + way * far
        room = lambda y: half - max(0.0, y - walls) / steep
        tall = top > 2.6
        y0 = 0.62 if tall else 0.42
        y1 = y0 + (1.0 if tall else 0.72)
        if "hatch" in face:
            self.hatch(front, way, 0.75, 0.15, 1.95 if tall else 1.3, y1 + (0.55 if tall else 0.25))
            wide = 0.95
        else:
            n = max(1, min(4, int((room(y1) - 0.28) * 2 / 1.08)))
            for i in range(n):
                x = (i - (n - 1) / 2) * 1.08
                self.pane(front, way, x - 0.39, x + 0.39, y0, y1)
            wide = n * 0.54 + 0.05
            if top - y1 > 1.35:
                self.pane(front, way, -0.24, 0.24, y1 + 0.42, y1 + 0.95)
        if "oak" in face:
            tie = y1 + 0.17
            beams = [((-room(tie) + 0.06, tie), (room(tie) - 0.06, tie)), ((0, tie), (0, top - 0.12))]
            for x in (-1, 1):
                beams.append(((x * wide, 0.0), (x * wide, tie)))
                far = room(0.95) - 0.10
                if far - wide > 0.5:
                    beams.append(((x * far, 0.0), (x * wide, tie - 0.35)))
            for a, b in beams if "hatch" not in face else beams[2:]:
                self.board(off(front(*a), 0), off(front(*b), 0), 0.15, PROUD, way)

    def face(self, front, way, half, base, low, top, face):
        """What is in the wall that looks out: panes, a hatch with a beam for the rope, or slats that let the air in."""
        off = lambda q, far: q + way * far
        for x in (-half + 0.07, half - 0.07):
            self.board(front(x, base), front(x, low), 0.14, PROUD, way)
        if top > low:
            self.board(front(-half, low), front(half, low), 0.14, 0.06, way)
        if face == "hatch":
            self.hatch(front, way, min(half - 0.18, 0.75), base + 0.12, low - 0.10, low + (top - low) * 0.42)
        elif face == "slats":
            y0, y1 = base + 0.14, low - 0.10
            self.sheet(front, way, -half + 0.14, half - 0.14, y0, y1, 0.015, "dark")
            for i in range(4):
                y = y0 + 0.08 + (y1 - y0) * (i + 0.5) / 4
                self.board(off(front(-half + 0.12, y), 0.02), off(front(half - 0.12, y), 0.02), 0.13, 0.035, way, shade=0.8)
        else:
            # Panes no wider than those of the storeys below, with the wall to be seen round them, and one more under a high gable.
            if top - low > 1.25:
                self.pane(front, way, -0.29, 0.29, low + 0.20, low + 0.20 + min(0.72, (top - low) * 0.42))
            n = max(1, int((2 * half - 0.5) / 1.05 + 0.5))
            step = (2 * half - 0.36) / n
            wide = min(0.80, step - 0.22)
            for i in range(n):
                x = -half + 0.18 + step * (i + 0.5)
                self.pane(front, way, x - wide / 2, x + wide / 2, base + 0.34, low - 0.06)

    def sheet(self, front, way, x0, x1, y0, y1, far, of, shade=1.0):
        points = [front(x, y) + way * far for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
        self.wall(points, way, of, shade)

    def pane(self, front, way, x0, x1, y0, y1):
        self.sheet(front, way, x0, x1, y0, y1, 0.02, "dark")
        for a, b in (((x0, y0), (x0, y1)), ((x1, y0), (x1, y1)), ((x0 - 0.04, y0), (x1 + 0.04, y0)), ((x0, y1), (x1, y1)), (((x0 + x1) / 2, y0), ((x0 + x1) / 2, y1))):
            self.board(front(*a) + way * 0.02, front(*b) + way * 0.02, 0.07, 0.035, way)

    def hatch(self, front, way, wide, y0, y1, beam):
        """Two leaves with iron across them, and over them a beam with a rope."""
        for x in (-1, 1):
            self.sheet(front, way, *sorted((0.015 * x, wide * x)), y0, y1, 0.03, "oak", 0.55)
            self.board(front(0.06 * x, (y0 + y1) / 2) + way * 0.03, front(wide * x, (y0 + y1) / 2) + way * 0.03, 0.07, 0.015, way, shade=0.25)
        tip = front(0, beam) + way * 0.95
        self.board(front(0, beam), tip, 0.15, 0.08, (0, 1, 0), edges=True)
        self.board(front(0, beam), tip, 0.15, 0.08, (0, -1, 0), edges=True)
        rope = tip - way * 0.10
        self.board(rope, rope - (0, 0.75, 0), 0.03, 0.015, way)
        self.board(rope - (0, 0.72, 0), rope - (0, 0.92, 0), 0.10, 0.05, way, shade=0.3)

    def gable(self, end, walls, face):
        """What is in the wall under an end of the ridge, where it looks out over a street."""
        way = np.array((self.along[0], 0, self.along[1])) * (-1 if end == 0 else 1)
        s = 0.0 if end == 0 else self.long
        middle, half = self.at(s, 1, 0, 0.0), min(self.half)
        level = unit(self.at(s, 1, 1.0, 0.0) - self.at(s, 0, 1.0, 0.0))
        self.great(lambda x, y: middle + level * x + (0, y, 0), way, half, walls, self.ridge(s), self.ridge(s) / half, face)

    def stack(self, s, flues, wide):
        """A chimney on the ridge, with a course that stands out and a pot for every flue."""
        o = self.at(s, 1, 0)
        d = np.array((self.along[0], 0, self.along[1]))
        n = np.array((-d[2], 0, d[0]))
        long = wide * (1 + 0.62 * (flues - 1))
        def box(y0, y1, u, v, of="stone", at=0.0, lid=True):
            c = [o + d * (a * u + at) + n * b * v for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            for i in range(4):
                p, q = c[i], c[(i + 1) % 4]
                self.wall([p + (0, y0, 0), q + (0, y0, 0), q + (0, y1, 0), p + (0, y1, 0)], (p + q) / 2 - (o + d * at), of, small=of == "pot")
            if lid:
                self.add(of, [q + np.array((0, y1, 0)) for q in c], (0, 1, 0), [(0, 0), (u / 3.5, 0), (u / 3.5, v / 3.5), (0, v / 3.5)], 0.6 if of == "stone" else 0.15, small=of == "pot")
        box(-0.75, 0.94, long, wide, lid=False)
        box(0.94, 1.16, long + 0.07, wide + 0.07)
        for i in range(flues):
            box(1.16, 1.38, 0.13, 0.13, "pot", (i - (flues - 1) / 2) * wide * 1.24)

    def patch(self, w, s, t, wide, high, shade, clean):
        """Where the roof was mended: some courses of tiles of another firing, with ragged ends."""
        rows = max(2, int(high / 0.45 + 0.5))
        course = high / rows / hypot(self.half[w], self.rise)
        for i in range(rows):
            # Each reaches a little further to one side than the one over it, and then to the other.
            a, b = s - wide / 2 + 0.27 * (i * 2 % 3), s + wide / 2 - 0.27 * ((i + 1) * 2 % 3)
            t0, t1 = t + course * i, t + course * (i + 1)
            self.tile(w, [self.at(a, w, t1, self.height(a, t1) + 0.022), self.at(b, w, t1, self.height(b, t1) + 0.022), self.at(b, w, t0, self.height(b, t0) + 0.022), self.at(a, w, t0, self.height(a, t0) + 0.022)], shade, clean)


class Pieces:
    """The roofs of one house."""

    def __init__(self, roofs):
        self.roofs = roofs
        self.pieces = [p for k in roofs for p in k.pieces]

    def top(self, at):
        return max((y for y in ((k.eave - self.roofs[0].eave + (k.top(at) if k.top(at) is not None else -99)) for k in self.roofs) if y > -50), default=None)


def build(lines, ring, eave):
    """The roofs of a house out of its lines in `roofs.tsv`."""
    roofs = []
    for word, *rest in lines:
        if word == "roof":
            u0, u1, v0, v1, turn, low, rise, *n = map(float, rest)
            ends, (r0, r1, sag, lean, s0, s1, parts, *tiles) = (tuple(n[0:3]), tuple(n[3:6])), n[6:]
            tiles = [tuple(tiles[i:i + 3]) if tiles[i] > 0 else None for i in (0, 3)]
            k = Roof(part(ring, u0, u1, v0, v1, turn), eave + low, rise, ends, (r0, r1), sag, lean, (s0, s1), int(parts), tiles)
            roofs.append((k, []))
        elif word == "sunk":
            a, c, b, d, low, rise, sag, lean, parts = map(float, rest)
            eaves = [tuple(np.array((x, z)) for x in (a, b)) for z in (c, d)]
            roofs.append((Roof(eaves, eave + low, rise, ((0.0, 0.0, 1.0),) * 2, (0.0, 0.0), sag, lean, parts=int(parts)), []))
        elif word == "notch":
            roofs[-1][0].notches[int(rest[0])].append((float(rest[1]), float(rest[2])))
        else:
            roofs[-1][1].append((word, rest))
    for k, things in roofs:
        k.slopes()
        for word, rest in things:
            n = lambda i: float(rest[i])
            if word == "gabled":
                k.gabled(int(rest[0]), *(n(i) for i in range(1, 7)), rest[7])
            elif word == "shed":
                k.shed(int(rest[0]), *(n(i) for i in range(1, 6)), rest[6])
            elif word == "gable":
                k.gable(int(rest[0]), n(1), rest[2])
            elif word == "stack":
                k.stack(n(0), int(rest[1]), n(2))
            elif word == "patch":
                k.patch(int(rest[0]), *(n(i) for i in range(1, 6)), rest[6] == "1")
            else:
                raise ValueError(word)
    if lines[0][0] == "sunk":
        coping(roofs[0][0], ring, eave + HEAD)
    return Pieces([k for k, _ in roofs])


# How thick the head of the wall of the old Gaunt house is, and how far its top is over the eaves.
COPING = 0.42
HEAD = 0.08


def coping(k, ring, top):
    """The head of a wall that goes up past the roofs behind it, and its side towards them."""
    p = [np.array(q, float) for q in ring]
    turn = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(p, p[1:] + p[:1]))
    out = [unit(np.array((b - a)[::-1]) * (1, -1)) * (1 if turn > 0 else -1) for a, b in zip(p, p[1:] + p[:1])]
    inner = [q - (out[i - 1] + out[i]) * COPING for i, q in enumerate(p)]
    at = lambda q, y: np.array((q[0], y, q[1]))
    for i in range(len(p)):
        a, b, c, d = p[i], p[(i + 1) % len(p)], inner[(i + 1) % len(p)], inner[i]
        # It has tiles on it, like any wall that the rain falls on.
        k.add("roof", [at(q, top) for q in (a, b, c, d)], (0, 1, 0), [(q[0] / TILE, q[1] / TILE) for q in (a, b, c, d)])
        k.wall([at(a, top - HEAD), at(b, top - HEAD), at(b, top), at(a, top)], (out[i][0], 0, out[i][1]))
        k.wall([at(d, top - 4.3), at(c, top - 4.3), at(c, top), at(d, top)], -np.array((out[i][0], 0, out[i][1])), shade=0.8)


def before(house, ring, eave):
    """The roof that every house had: two planes, a cap and one chimney or two."""
    k = Roof(part(ring, 0, 1, 0, 1, False), eave, rise_of(ring), ((VERGE, 0.0, 1.0),) * 2)
    k.slopes()
    h = stable(house["id"])
    if k.long >= 2.5:
        two = k.long > 15.0 and h % 3 == 0
        for i in range(2 if two else 1):
            o = k.at(k.long * (0.26 + 0.48 * i if two else 0.28 + (h % 45) / 100), 1, 0)
            d = np.array((k.along[0], 0, k.along[1]))
            n = np.array((-d[2], 0, d[0]))
            for y0, y1, v in ((-0.75, 1.25, 0.36), (1.22, 1.38, 0.48)):
                c = [o + d * a * v + n * b * v for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
                for j in range(4):
                    p, q = c[j], c[(j + 1) % 4]
                    k.wall([p + (0, y0, 0), q + (0, y0, 0), q + (0, y1, 0), p + (0, y1, 0)], (p + q) / 2 - o, "stone")
                k.add("stone", [q + np.array((0, y1, 0)) for q in c], (0, 1, 0), [(0, 0), (v / 3.5, 0), (v / 3.5, v / 3.5), (0, v / 3.5)], 0.6)
    return Pieces([k])


# The old Gaunt house, whose walls go round two corners: from where to where each of its roofs goes in the plan.
GAUNT = (((-166.8, -121.8), (-15.9, -5.9)), ((-157.8, -121.8), (-5.9, 4.767)), ((-157.8, -121.8), (4.767, 15.433)), ((-157.8, -121.8), (15.433, 26.1)), ((-166.8, -121.8), (26.1, 32.1)))


def lid(ring, eave):
    """What the old Gaunt house had."""
    k = Roof(part([ring[0], ring[1], ring[2], ring[4]], 0, 1, 0, 1, False), eave, 1.0, ((VERGE, 0.0, 1.0),) * 2)
    for (x0, x1), (z0, z1) in GAUNT:
        q = [np.array((x, eave + 0.08, z)) for x, z in ((x0, z0), (x1, z0), (x1, z1), (x0, z1))]
        k.add("roof", q, (0, 1, 0), [(v[0] / TILE, v[2] / TILE) for v in q])
    return Pieces([k])
