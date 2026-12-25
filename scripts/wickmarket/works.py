"""The tools of the carpenters, tilers and chandlers of the Wickmarket. Plain numpy: no Blender and no
pictures here. They build on the kit of Coswald's Yard, with its frames, timbers and stones.

Metres, Y up. The plan counts from the middle of the square, `PLACE`.
"""
import os
import sys
from functools import wraps
from math import acos, atan2, ceil, cos, degrees, hypot, pi, sin
from pathlib import Path

import numpy as np

YARD = Path(os.environ.get("COSWALD", Path(__file__).resolve().parents[1] / "coswald"))
sys.path.insert(0, str(YARD))
sys.dont_write_bytecode = True
from kit import UP, Batch, Frame, Kit, noise, unit, vec  # noqa: E402

PLACE = (-17.5, 248.5)

# Tints. The oak has seen eighty years of tallow smoke.
# The canvas of the city is yellow. Weather has bleached this to grey.
CANVAS = vec(0.74, 0.88, 1.45)
OAK = vec(0.56, 0.54, 0.51)
BLACK = vec(0.33, 0.31, 0.29)
GREY = vec(0.98, 0.93, 0.86)
BOARD = vec(0.74, 0.71, 0.66)
STONE = vec(0.98, 0.95, 0.89)
WAX = vec(0.62, 0.45, 0.20)
TALLOW = vec(0.66, 0.57, 0.38)
HONEY = vec(0.50, 0.25, 0.06)
HEMP = vec(0.74, 0.58, 0.38)
IRON = vec(1.3, 1.15, 1.05)
# How far a simple form may stand off from the fine one, where it is round. From twelve metres it is
# about a pixel.
COARSE = 0.018


def at(x, z, turn=0.0, y=0.0):
    """A frame at a place of the plan."""
    return Frame(x - PLACE[0], z - PLACE[1], turn, y)


def cut_under(points, top):
    """What is left of a flat piece below a line y = top(x), which is straight over the piece."""
    out = []
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
        a, b = top(x0) - y0, top(x1) - y1
        if a >= 0:
            out.append((x0, y0))
        if a * b < 0:
            t = a / (a - b)
            out.append((x0 + (x1 - x0) * t, y0 + (y1 - y0) * t))
    return out


class Marked(Batch):
    """It also knows which piece of ware each corner belongs to. That is 0 for the houses."""

    def __init__(self, tile, kit):
        super().__init__(tile)
        self.kit, self.w = kit, []

    def face(self, *a, **more):
        super().face(*a, **more)
        self.w += [self.kit.piece] * (len(self.p) - len(self.w))

    def cut(self, corners, faces):
        """Take back what has been made since there were so many."""
        for all_ in (self.p, self.n, self.uv, self.c, self.w):
            del all_[corners:]
        del self.i[faces:]

    def arrays(self):
        return dict(super().arrays(), w=np.array(self.w, np.int32))


def ware(make):
    """One piece of what is sold or used on the square. It is drawn in a simple form from afar. Where that
    is asked for the piece is made twice, so that the dice fall for the next one as they always did."""

    @wraps(make)
    def made(self, *a, **more):
        if self.piece:
            return make(self, *a, **more)
        self.pieces += 1
        self.piece = self.pieces
        before, had = self.r.bit_generator.state, {n: (len(b.p), len(b.i)) for n, b in self.batches.items()}
        make(self, *a, **more)
        if self.simple:
            after = self.r.bit_generator.state
            for n, b in self.batches.items():
                b.cut(*had[n])
            self.r.bit_generator.state, self.far = before, True
            make(self, *a, **more)
            self.r.bit_generator.state, self.far = after, False
        self.piece = 0

    return made


class Works(Kit):
    TILES = dict(oak=2.0, plaster=3.0, stone=1.6, rubble=5.0, tile=1.6, cloth=2.0, wicker=0.8, wax=1.0, rope=0.6, iron=1.0, pane=1.0, lit=1.0, glow=1.0, spill=1.0, field=3.5)

    def __init__(self, seed, simple=False):
        super().__init__(seed)
        # Whether the wares are wanted in their simple form, whether one is being made so just now,
        # and which one it is.
        self.simple, self.far, self.piece, self.pieces = simple, False, 0, 0
        self.batches = {name: Marked(batch.tile, self) for name, batch in self.batches.items()}
        self.lights = []
        self.flues = []
        self.wood = 1.0

    def tint(self, m, base, spread=0.12):
        """The oak of the houses is bleached. What is moved about and handled is darker: `wood` says how much."""
        super().tint(m, np.asarray(base, float) * (self.wood if m is self.oak else 1.0), spread)

    def sides(self, r, n):
        """How many sides something round has, that has `n` close by."""
        if not self.far:
            return n
        return min(n, 3 if r < 0.02 else max(4, ceil(pi / acos(max(0.2, 1 - COARSE / r)))))

    def lathe(self, m, f, rings, n=14, uv=1.0):
        super().lathe(m, f, rings, self.sides(max(r for r, _ in rings), n), uv)

    def pole(self, a, b, r, base, m=None, n=6, thin=0.85, ends=True, spread=0.14, seam=None):
        super().pole(a, b, r, base, m, self.sides(r, n), thin, ends and not (self.far and r < 0.025), spread, seam)

    def block(self, f, x, y, z, base=(1, 1, 1), chip=0.018, m=None, spread=0.10, worn=0.08, skip=""):
        if self.far:
            self.plain(m or self.stone, f, x, y, z, base, skip, spread)
            self.r.random(42)  # What the edges and corners below ask for, so that the next one is the same.
        else:
            super().block(f, x, y, z, base, chip, m, spread, worn, skip)

    @ware
    def barrel(self, f, r, high, base=(0.8, 0.72, 0.6), full=None, solid=True):
        """A tub with its hoops, `full` of something or empty. Those by the gate, where one stands close, are rounder."""
        near = self.wood == 1.0
        n, old, self.wood = 16 if near else 12, self.wood, 0.5
        belly = lambda t: r * (0.93 + 0.09 * sin(pi * t))
        self.tint(self.oak, base, 0.1)
        brim = belly(1)
        self.lathe(self.oak, f, [(belly(t), high * t) for t in np.linspace(0, 1, 3 if self.far else 6 if near else 4)] + [(brim - 0.035, high), (brim - 0.05, high * 0.8), (0.0, high * 0.8)], n)
        for t in (0.13, 0.36, 0.86):
            self.tint(self.iron, (1.6, 1.3, 1.1), 0.1)
            self.lathe(self.iron, f, [(belly(t) + 0.009, high * t - 0.02), (belly(t) + 0.009, high * t + 0.02)], n)
        if full is not None:
            self.tint(self.wax, full, 0.03)
            self.lathe(self.wax, f, [(r - 0.045, high * 0.86), (0.0, high * 0.87)], n)
        if solid:
            self.drum(f, r, (0, high))
        self.wood = old

    def light(self, p, reach, strong, fire=False):
        """Where it shines from, how far, how strongly, and whether it burns by day as well."""
        self.lights.append((*np.asarray(p, float), reach, strong, float(fire)))

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, cut=0.0, **more):
        """High over the street nobody sees whether an edge is broken, and the shade is even."""
        low = min(a[1], b[1])
        chip = 0 if self.far or low >= 3.3 else chip
        cut = 0 if self.far else cut if low < 5.0 else 2 * cut
        super().beam(a, b, wide, high, base, up, chip, cut=cut, **more)

    def flue(self, p, size=1.0):
        """Where smoke comes out. Over a kettle it is less, and only steam."""
        self.flues.append((*np.asarray(p, float), size))

    @property
    def lime(self):
        return self.batches["wax"]

    @property
    def fine(self):
        return self.batches["stone"]

    # Walls.

    def panel(self, w, long, high, holes=(), base=(1, 1, 1), top=None, m=None, z=-0.03, step=1.0, grime=1.0, foot=0.0):
        """A face of plaster or stone with holes in it. `holes` are (x0, x1, y0, y1). It darkens towards the
        foot, below the windows and up under the eaves."""
        m = m or self.plaster
        self.tint(m, base, 0.05)
        seed = int(self.r.integers(1 << 30))
        roof = top or (lambda x: high)
        xs, ys = {0.0, long}, {foot, high}
        if top:
            xs.add(long / 2)
        for a, b, c, d in holes:
            xs |= {a, b}
            ys |= {c, d}
        fill = lambda s: [v for a, b in zip(sorted(s), sorted(s)[1:]) for v in np.linspace(a, b, max(1, ceil((b - a) / step)) + 1)[:-1]] + [max(s)]
        xs, ys = fill(xs), fill(ys)

        def tone(x, y):
            t = 1 - 0.30 * grime * max(0, 1 - (y - foot) / 0.8) - 0.26 * grime * max(0, 1 - (roof(x) - y) / 0.5)
            for a, b, c, d in holes:
                if a - 0.15 < x < b + 0.15 and c - 1.1 < y <= c + 0.01:
                    t -= 0.16 * grime * (1 - (c - y) / 1.1)
            return t * (1 + 0.13 * float(noise([(x * 0.8, y * 0.8, 0.3)], seed)[0]))

        for x0, x1 in zip(xs, xs[1:]):
            for y0, y1 in zip(ys, ys[1:]):
                mx, my = (x0 + x1) / 2, (y0 + y1) / 2
                if x1 - x0 < 1e-6 or y1 - y0 < 1e-6 or any(a < mx < b and c < my < d for a, b, c, d in holes):
                    continue
                q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                if top:
                    q = cut_under(q, roof)
                    if len(q) < 3:
                        continue
                m.face([w.at(x, y, z) for x, y in q], w.z, [(x, -y) for x, y in q], tones=[tone(x, y) for x, y in q])

    def window(self, w, x0, x1, y0, y1, lit=False, deep=0.10, shutters=False, base=OAK, lead=True, behind=0.0):
        """A casement in its frame. Some have a candle behind them in the evening. The sides of the hole lie so far
        `behind` the faces of the frame, where a wall has sides of its own to show."""
        r = self.r
        b = 0.085
        for a, c in (((x0 - b / 2, y0), (x0 - b / 2, y1)), ((x1 + b / 2, y0), (x1 + b / 2, y1))):
            self.beam(w.at(*a, 0.0), w.at(*c, 0.0), b, 0.14, base, up=w.z, chip=0, ends=False)
        self.beam(w.at(x0 - 0.14, y0 - 0.045, 0.03), w.at(x1 + 0.14, y0 - 0.045, 0.03), 0.2, 0.09, base, chip=0.008)
        self.beam(w.at(x0 - 0.1, y1 + 0.045, 0.01), w.at(x1 + 0.1, y1 + 0.045, 0.01), 0.14, 0.09, base, chip=0)
        m = self.lit if lit else self.pane
        self.tint(m, (1, 1, 1), 0.10)
        m.quad(w.at(x0, y0, -deep), w.at(x1, y0, -deep), w.at(x1, y1, -deep), w.at(x0, y1, -deep), normal=w.z)
        e = behind
        for a, c, way in (((x0 - e, y0), (x0 - e, y1), w.x), ((x1 + e, y0), (x1 + e, y1), -w.x), ((x0, y0 - e), (x1, y0 - e), w.y), ((x0, y1 + e), (x1, y1 + e), -w.y)):
            self.tint(self.oak, base * 0.7, 0.05)
            self.oak.quad(w.at(*a, -deep), w.at(*c, -deep), w.at(*c, 0.0), w.at(*a, 0.0), normal=way)
        parts = max(1, round((x1 - x0) / 0.5))
        for k in range(1, parts):
            x = x0 + (x1 - x0) * k / parts
            self.beam(w.at(x, y0, -deep + 0.03), w.at(x, y1, -deep + 0.03), 0.055, 0.05, base, up=w.z, chip=0, ends=False)
        if lead:
            self.tint(self.iron, (0.9, 0.85, 0.8), 0.05)
            flat = lambda p, q, d: self.iron.quad(w.at(p[0] - d[0], p[1] - d[1], -deep + 0.012), w.at(q[0] - d[0], q[1] - d[1], -deep + 0.012),
                                                  w.at(q[0] + d[0], q[1] + d[1], -deep + 0.012), w.at(p[0] + d[0], p[1] + d[1], -deep + 0.012), normal=w.z)
            for y in np.arange(y0 + 0.22, y1 - 0.05, 0.22):
                flat((x0, y), (x1, y), (0, 0.007))
            for x in np.arange(x0 + 0.17, x1 - 0.05, 0.17):
                flat((x, y0), (x, y1), (0.007, 0))
        if shutters:
            wide = (x1 - x0) / 2
            for s, hinge in ((-1, x0 - 0.05), (1, x1 + 0.05)):
                turn = r.uniform(8, 50)
                h = w.on(hinge, 0, 0.05, turn=-s * turn)
                for k in range(3):
                    a, c = s * wide * k / 3, s * wide * (k + 1) / 3
                    self.plain(self.oak, h, (min(a, c) + 0.004, max(a, c) - 0.004), (y0, y1), (0, 0.03), BOARD * 0.8, grain=1, spread=0.2)

    def batten(self, w, a, b, wide, base, z=0.012, thick=0.13, cut=0.0, spread=0.14):
        """A timber in a wall of plaster, by its middle line in the plane of the wall. It has no back and no
        ends, for nobody sees those."""
        m = self.oak
        self.tint(m, base, spread)
        a, b = np.array(a, float), np.array(b, float)
        long = float(np.linalg.norm(b - a))
        way = (b - a) / long
        side = np.array([-way[1], way[0]]) * wide / 2
        out = z + thick / 2
        steps = np.linspace(0, 1, max(1, round(long / cut)) + 1) if cut else (0.0, 1.0)
        for s, t in zip(steps, steps[1:]):
            p, q = a + way * long * s, a + way * long * t
            u = (-s * long, -t * long)
            m.face([w.at(*(p - side), out), w.at(*(p + side), out), w.at(*(q + side), out), w.at(*(q - side), out)], w.z, [(0, u[0]), (wide, u[0]), (wide, u[1]), (0, u[1])])
            for e in (-1, 1):
                m.face([w.at(*(p + e * side), -0.03), w.at(*(p + e * side), out), w.at(*(q + e * side), out), w.at(*(q + e * side), -0.03)], w.way(*(e * side), 0),
                       [(wide, u[0]), (wide + thick, u[0]), (wide + thick, u[1]), (wide, u[1])])

    def frame_wall(self, w, long, high, windows=(), base=OAK, wash=(1, 1, 1), top=None, stud=1.05, braces=True, sill=True, m=None, grime=1.0, lit=0.4,
                   rail=0.5, shutters=0.25, inner=()):
        """One storey of oak and plaster. `windows` are (middle, breadth, foot, head)."""
        r = self.r
        holes = [(x - b / 2, x + b / 2, y0, y1) for x, b, y0, y1 in windows]
        self.panel(w, long, high, [*holes, *inner], wash, top, m, grime=grime)
        roof = top or (lambda x: high)
        out = 0.012
        if sill:
            self.beam(w.at(-0.02, 0.11, out), w.at(long + 0.02, 0.11 + r.uniform(-0.015, 0.015), out), 0.20, 0.22, base, cut=2.2)
        if not top:
            self.beam(w.at(-0.02, high - 0.1, out), w.at(long + 0.02, high - 0.1, out), 0.18, 0.2, base, chip=0.012, cut=2.2)
        # The posts: at the corners, beside the windows, and between.
        spots = {0.1, long - 0.1}
        for x0, x1, *_ in [*holes, *inner]:
            spots |= {x0 - 0.13, x1 + 0.13}
        spots = sorted(v for v in spots if 0.05 < v < long - 0.05)
        full = [spots[0]]
        for v in spots[1:]:
            if v - full[-1] < 0.2 and v != spots[-1]:
                continue
            gap = v - full[-1]
            if gap > stud * 1.35 and not any(x0 - 0.2 < (full[-1] + v) / 2 < x1 + 0.2 for x0, x1, *_ in [*holes, *inner]):
                n = round(gap / stud)
                full += [full[-1] + gap * k / n + r.uniform(-0.06, 0.06) for k in range(1, n)]
            full.append(v)
        for x in full:
            head = roof(x) - (0.05 if top else 0.16)
            if head < 0.5:
                continue
            thick = r.uniform(0.15, 0.2) if x not in (spots[0], spots[-1]) else 0.24
            tip = r.uniform(-0.02, 0.02)
            self.batten(w, (x, 0.18), (x + tip, head), thick, base, cut=1.6)
        for a, b in zip(full, full[1:]):
            if b - a < 0.35:
                continue
            inside = [h for h in [*holes, *inner] if h[0] - 0.05 < (a + b) / 2 < h[1] + 0.05]
            if inside:
                x0, x1, y0, y1 = inside[0]
                if y0 > 0.55:
                    self.batten(w, (a, y0 - 0.12), (b, y0 - 0.12), 0.12, base, z=0.004)
                    if braces and r.random() < 0.6:
                        cross = r.random() < 0.5
                        self.batten(w, (a, 0.2), (b, y0 - 0.16), 0.11, base, thick=0.1)
                        if cross:
                            self.batten(w, (b, 0.2), (a, y0 - 0.16), 0.11, base, thick=0.09)
                if min(roof(a), roof(b)) - y1 > 0.4:
                    self.batten(w, (a, y1 + 0.12), (b, y1 + 0.12), 0.12, base, z=0.004)
                continue
            y = high * rail * r.uniform(0.9, 1.1)
            if min(roof(a), roof(b)) > y + 0.2 and r.random() < 0.85:
                self.batten(w, (a, y), (b, y), 0.14, base, z=0.004)
            if braces and r.random() < 0.55:
                low, up = 0.2, min(roof(a), roof(b)) - 0.2
                if up < 1.0:
                    continue
                if r.random() < 0.5:
                    a, b = b, a
                self.brace(w, (a, low), (b, up), base)
        for (x, b, y0, y1) in windows:
            self.window(w, x - b / 2, x + b / 2, y0, y1, lit=r.random() < lit, shutters=r.random() < shutters, base=base)

    def brace(self, w, a, b, base, bow=0.12, wide=0.15):
        """A timber that grew crooked, across a bay."""
        a, b = np.array(a, float), np.array(b, float)
        way = b - a
        side = np.array([-way[1], way[0]]) / np.linalg.norm(way) * bow * self.r.choice([-1, 1])
        last = a
        for t in (0.34, 0.67, 1.0):
            p = a + way * t + side * 4 * t * (1 - t)
            self.batten(w, last, p, wide, base, z=0.0, thick=0.1)
            last = p

    def knee(self, a, b, base, wide=0.17, high=0.2, bow=0.16, up=UP, parts=3):
        """A curved strut between a post and what it bears."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        way = b - a
        side = unit(np.cross(np.cross(way, UP), way))
        last = a
        for k in range(1, parts + 1):
            t = k / parts
            p = a + way * t - side * bow * 4 * t * (1 - t)
            lap = unit(p - last) * high * 0.22
            self.beam(last - lap * (k > 1), p + lap * (k < parts), wide, high, base, chip=0.012, ends=k in (1, parts))
            last = p

    def joists(self, f, x, z, y, out, base=OAK, step=0.46, high=0.19, wide=0.15, under=True):
        """The ends of the floor beams below a wall that hangs out over the street, in the frame of that
        wall: from `x[0]` to `x[1]` along it, and from z = -out to 0."""
        n = max(1, round((x[1] - x[0]) / step))
        for k in range(n + 1):
            u = x[0] + (x[1] - x[0]) * k / n
            self.beam(f.at(u, y + self.r.uniform(-0.01, 0.01), z - out - 0.25), f.at(u, y, z + 0.05 + self.r.uniform(0, 0.05)), wide, high, base, chip=0.012)
        if under:
            self.tint(self.oak, base * 0.55, 0.05)
            self.oak.quad(f.at(x[0], y + high / 2, z - out - 0.1), f.at(x[1], y + high / 2, z - out - 0.1), f.at(x[1], y + high / 2, z), f.at(x[0], y + high / 2, z), normal=-UP)

    # Roofs.

    def slope(self, f, eave, ridge, z, base=(1, 1, 1), sag=0.07, step=1.1, thick=0.09, seed=None, boards=0.45):
        """One side of a tiled roof. `eave` and `ridge` are (distance, height) in the plane of f.x and Y, and
        `z` is from where to where it goes along f.z. The tiles have settled between the rafters."""
        m = self.tile
        self.tint(m, base, 0.06)
        seed = seed if seed is not None else int(self.r.integers(1 << 30))
        (x0, y0), (x1, y1) = eave, ridge
        long = hypot(x1 - x0, y1 - y0)
        up = np.linspace(0, 1, max(2, ceil(long / step)) + 1)
        run = np.linspace(z[0], z[1], max(2, ceil(abs(z[1] - z[0]) / step)) + 1)
        nx, ny = -(y1 - y0) / long * np.sign(x1 - x0), abs(x1 - x0) / long

        def spot(t, u):
            s = (u - z[0]) / (z[1] - z[0])
            d = -sag * 4 * s * (1 - s) * (0.35 + 0.65 * t) + 0.035 * float(noise([(u * 0.9, t * long * 0.9, 1.7)], seed)[0]) * sin(pi * min(1, t * 1.2))
            return f.at(x0 + (x1 - x0) * t + nx * d, y0 + (y1 - y0) * t + ny * d, u)

        g = [[spot(t, u) for u in run] for t in up]
        n = [[None] * len(run) for _ in up]
        for i in range(len(up)):
            for j in range(len(run)):
                a = g[min(i + 1, len(up) - 1)][j] - g[max(i - 1, 0)][j]
                b = g[i][min(j + 1, len(run) - 1)] - g[i][max(j - 1, 0)]
                c = np.cross(a, b)
                n[i][j] = unit(c if c @ (f.x * nx + f.y * ny) > 0 else -c)
        moss = lambda t, u: (1 - 0.26 * max(0, 1 - t * 4)) * (1 + 0.14 * float(noise([(u * 0.6, t * long * 0.6, 4.4)], seed + 1)[0]))
        for i in range(len(up) - 1):
            for j in range(len(run) - 1):
                c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
                m.face([g[a][b] for a, b in c], f.way(nx, ny, 0), [(run[b], -up[a] * long) for a, b in c], [n[a][b] for a, b in c],
                       [moss(up[a], run[b]) for a, b in c])
        # The edge that is seen from below, and the boards under it.
        down = f.way(nx, ny, 0) * -thick
        for j in range(len(run) - 1):
            a, b = g[0][j], g[0][j + 1]
            m.quad(a + down, b + down, b, a, normal=f.way(np.sign(x0 - x1), -0.2, 0))
        for j in (0, len(run) - 1):
            for i in range(len(up) - 1):
                a, b = g[i][j], g[i + 1][j]
                m.quad(a + down, b + down, b, a, normal=f.z * (1 if (j > 0) == (z[1] > z[0]) else -1))
        self.tint(self.oak, BOARD * boards, 0.05)
        for i in range(len(up) - 1):
            for j in range(len(run) - 1):
                q = [g[a][b] + down for a, b in ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))]
                self.oak.quad(*q, normal=-f.way(nx, ny, 0), long=0)

    def ridge(self, f, x, y, z, base=(0.95, 0.95, 0.95), sag=0.07):
        n = max(2, round(abs(z[1] - z[0]) / 0.42))
        spot = lambda s: f.at(x, y + 0.02 - sag * 4 * s * (1 - s), z[0] + (z[1] - z[0]) * s)
        for k in range(n):
            self.pole(spot(k / n), spot((k + 1) / n) + UP * 0.02, 0.105, base, self.tile, 6, 0.9, ends=k in (0, n - 1), spread=0.16)

    def rafters(self, f, eave, ridge, z, base=OAK, step=0.62, inner=0.9):
        """The feet of the rafters under the eaves."""
        (x0, y0), (x1, y1) = eave, ridge
        long = hypot(x1 - x0, y1 - y0)
        ux, uy = (x1 - x0) / long, (y1 - y0) / long
        for u in np.arange(min(z) + 0.12, max(z) - 0.05, step):
            low = -0.17
            self.beam(f.at(x0 + ux * 0.06 - uy * low * 0, y0 + uy * 0.06 + low, u), f.at(x0 + ux * inner, y0 + uy * inner + low, u), 0.1, 0.13, base, chip=0)

    def gable_roof(self, f, x, z, eave, rise, over=0.5, verge=0.55, base=(1, 1, 1), timber=OAK, back=True, sag=0.08, barge=True):
        """A steep roof with its ridge along f.z, over walls from x[0] to x[1] and z[0] to z[1]."""
        mid = (x[0] + x[1]) / 2
        k = rise / (mid - x[0])
        top = eave + rise
        z0, z1 = z[0] - (verge if back else 0.0), z[1] + verge
        for end in (x[0] - over, x[1] + over):
            low = (end, eave - over * k + 0.04)
            self.slope(f, low, (mid, top + 0.04), (z0, z1), base, sag)
            self.rafters(f, low, (mid, top), (z0 + 0.15, z1 - 0.15), timber)
        self.ridge(f, mid, top + 0.05, (z0 - 0.03, z1 + 0.03), sag=sag)
        if barge:
            for zz in ((z1 - 0.03, z0 + 0.03) if back else (z1 - 0.03,)):
                for end in (x[0] - over, x[1] + over):
                    foot = f.at(end, eave - over * k - 0.10, zz)
                    head = f.at(mid, top - 0.10, zz)
                    half = (foot + head) / 2 - UP * 0.05
                    self.beam(foot, half, 0.06, 0.24, timber, chip=0.008)
                    self.beam(half, head, 0.06, 0.24, timber, chip=0.008)
            # The purlins and the plates come out to carry the verge.
            for t in (0.0, 0.5, 0.96):
                for s in (-1, 1):
                    px, py = mid + s * (mid - x[0]) * (1 - t), eave + rise * t - 0.22
                    self.beam(f.at(px, py, z1 - verge - 0.3), f.at(px, py, z1 - 0.07), 0.16, 0.18, timber, chip=0.012)

    def dormer(self, f, slope_at, u, wide=1.5, high=1.25, deep=2.4, y=0.0, side=1, base=(1, 1, 1), wash=(1, 1, 1), lit=True):
        """A window in the roof. `slope_at(y)` is how far from the middle the tiles are at a height."""
        x0 = slope_at(y) * side
        d = f.on(x0 - side * 0.05, y, u, turn=90 * side)
        w = d.on(-wide / 2, 0, 0)
        self.frame_wall(w, wide, high, [(wide / 2, wide - 0.62, 0.36, high - 0.24)], wash=wash, braces=False, lit=1.0 if lit else 0.0, shutters=0)
        rise = wide * 0.46
        top = lambda x: max(0.0, rise * (1 - abs(x - wide / 2) / (wide / 2)))
        self.panel(w.on(0, high, 0), wide, rise, (), wash, top, step=2)
        # Its cheeks run back into the tiles.
        for s, way in ((0.0, -1), (wide, 1)):
            self.tint(self.plaster, wash, 0.03)
            back = abs(slope_at(y) - slope_at(y + high))
            q = [(0, 0), (0, high), (-back, high)]
            self.plaster.face([w.at(s, b, a) for a, b in q], w.x * way, [(a, -b) for a, b in q])
        reach = abs(slope_at(y) - slope_at(y + high + rise)) + 0.1
        for s in (-1, 1):
            self.slope(d, (s * (wide / 2 + 0.2), high - 0.2 * rise / (wide / 2)), (0, high + rise + 0.03), (-reach, 0.32), base, 0.0, step=0.9, thick=0.06)
        for s in (-1, 1):
            self.beam(d.at(s * (wide / 2 + 0.2), high - 0.26, 0.29), d.at(0, high + rise - 0.06, 0.29), 0.05, 0.15, OAK, chip=0)

    def chimney(self, f, x, z, y, wide=0.75, deep=0.6, base=STONE * 0.72):
        step = y[0]
        while step < y[1]:
            h = min(0.36, y[1] - step)
            self.block(f, (x - wide / 2, x + wide / 2), (step, step + h), (z - deep / 2, z + deep / 2), base, 0.02, spread=0.12)
            step += h
        self.block(f, (x - wide / 2 - 0.08, x + wide / 2 + 0.08), (y[1], y[1] + 0.14), (z - deep / 2 - 0.08, z + deep / 2 + 0.08), base * 0.9, 0.02)
        for s in (-0.18, 0.18):
            self.tint(self.tile, (0.7, 0.62, 0.6), 0.1)
            g = f.on(x + s, y[1] + 0.14, z)
            self.lathe(self.tile, g, [(0.12, 0.0), (0.10, 0.34), (0.075, 0.34), (0.075, 0.1), (0, 0.1)], 8)
        self.flue(f.at(x, y[1] + 0.45, z))

    def pier(self, f, wide, deep, y, base, soot=0.0):
        """A pier of the field stone that the houses stand on. Its faces are not quite flat, its corners are
        worn off, and it is black where hands and smoke have been."""
        m, seed = self.field, int(self.r.integers(1 << 30))
        m.shift = self.r.uniform(0, 1, 2)
        off = 0.04
        ring, run = [], 0.0  # Places round it, with the way out of the wall and how far round they are.
        for turn, long, back in ((0, wide, deep), (90, deep, wide), (180, wide, deep), (270, deep, wide)):
            g = f.on(0, 0, 0, turn=turn)
            n = max(2, round((long - 2 * off) / 0.2))
            for k in range(n + 1):
                ring.append((g, -long / 2 + off + (long - 2 * off) * k / n, back / 2, run + (long - 2 * off) * k / n))
            run += long - 2 * off + off * 1.4
        ring.append((*ring[0][:3], run))
        ys = [y[0], *np.arange(-0.4, y[1] - 0.1, 0.19), y[1]] if y[0] < -0.6 else [*np.arange(y[0], y[1] - 0.1, 0.19), y[1]]

        def spot(j, i):
            g, x, z, u = ring[j]
            p = g.at(x, ys[i], z)
            return p + g.z * 0.030 * float(noise([p * 3.1], seed)[0]) + g.z * 0.012 * float(noise([p * 9.0], seed + 1)[0])

        count = len(ring) - 1
        grid = [[spot(j, i) for j in range(count)] for i in range(len(ys))]
        at_ = lambda j, i: grid[min(max(i, 0), len(ys) - 1)][j % count]
        lean = lambda j, i: unit(np.cross(at_(j + 1, i) - at_(j - 1, i), at_(j, i + 1) - at_(j, i - 1)))
        dark = lambda i: 1 - soot * min(1.0, max(0.0, (ys[i] - 0.3) / 2.2))
        for i in range(len(ys) - 1):
            for j in range(count):
                c = ((j, i), (j + 1, i), (j + 1, i + 1), (j, i + 1))
                o = [lean(*q) for q in c]
                out = ring[j][0].z + ring[(j + 1) % count][0].z
                o = [q if q @ out > 0 else -q for q in o]
                m.brush = np.asarray(base, float) * np.ones(3)
                m.face([at_(*q) for q in c], out, [(ring[a][3], -ys[b]) for a, b in c], o, tones=[dark(b) for _, b in c])

    # Cloth.

    def awning(self, f, wide, deep, high, low, base=(1, 1, 1), sag=0.16, poles=True, torn=0.12, post=2.2, side=0.0, n=(9, 5), patch=True):
        """A sheet of canvas from a wall at `high` out to a spar at `low`. The rows between its ropes hang."""
        r = self.r
        self.tint(self.cloth, np.asarray(base) * CANVAS, 0.05)
        seed = int(r.integers(1 << 30))
        bays = max(1, round(wide / 1.7))

        def spot(s, t):
            hang = sag * 4 * t * (1 - t) * 0.6 + 0.07 * abs(sin(pi * s * bays)) * t
            fall = high + (low - high) * t - hang + 0.02 * float(noise([(s * wide * 2, t * deep * 2, 0.5)], seed)[0])
            out = deep * t
            if t == 1.0:
                fall -= torn * (0.5 + 0.5 * float(noise([(s * wide * 1.7, 0, 0)], seed + 3)[0])) * abs(sin(pi * s * bays)) ** 0.5
                out += 0.03
            return f.at(wide * s, fall, out)

        ss, ts = np.linspace(0, 1, n[0] * bays // 2 + 1), np.linspace(0, 1, n[1] + 1)
        g = [[spot(s, t) for t in ts] for s in ss]
        dirt = lambda s, t: (1 - 0.32 * t ** 3 - 0.2 * (1 - t) ** 4) * (1 + 0.16 * float(noise([(s * wide, t * deep, 2.0)], seed + 5)[0]))
        for i in range(len(ss) - 1):
            for j in range(len(ts) - 1):
                c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                p = [g[a][b] for a, b in c]
                way = unit(np.cross(p[1] - p[0], p[3] - p[0]))
                way = way if way[1] > 0 else -way
                uv = [(ss[a] * wide, ts[b] * deep) for a, b in c]
                self.cloth.face(p, way, uv, tones=[dirt(ss[a], ts[b]) for a, b in c])
        # A strip hangs down along the edge.
        for i in range(len(ss) - 1):
            a, b = g[i][-1], g[i + 1][-1]
            d = [0.10 + 0.07 * float(noise([(ss[q] * wide * 2.3, 7, 0)], seed)[0]) for q in (i, i + 1)]
            self.cloth.face([a, b, b - UP * d[1], a - UP * d[0]], f.z, [(ss[i] * wide, 0), (ss[i + 1] * wide, 0), (ss[i + 1] * wide, d[1]), (ss[i] * wide, d[0])], tones=[0.72] * 4)
        self.beam(f.at(-0.1, high + 0.03, 0.02), f.at(wide + 0.1, high + 0.03, 0.02), 0.07, 0.08, OAK, chip=0)
        self.pole(f.at(-0.12, low + 0.02, deep - 0.02), f.at(wide + 0.12, low + 0.02, deep - 0.02), 0.03, OAK, n=5, thin=1.0)
        for k in range(bays + 1):
            x = wide * k / bays
            if poles:
                self.pole(f.at(x, 0, deep - 0.05), f.at(x, low + 0.05, deep - 0.02), 0.04, OAK, n=6, thin=0.9)
            else:
                self.pole(f.at(x, low - 0.6, 0.0), f.at(x, low, deep - 0.04), 0.026, OAK, n=5, thin=1.0)

    # The trade.

    @ware
    def taper(self, p, long, r=0.013, base=WAX, n=4, fine=False):
        """A candle that hangs by its wick. Each time that it was dipped the wax ran down, so it is thickest
        just over its blunt end. A fine one is for where people stand beside it."""
        x = self.r
        if self.far:
            # Three sides look as broad as a round one that is a little thinner.
            n, fine, rings = 3, True, [(0.0, 0.45), (-long, 1.12)]
        elif fine:
            n = 7 if r > 0.026 else 6
            rings = [(0.0, 0.28), (-0.05, 0.50), (-long * 0.55, 0.80), (-long + 1.4 * r, 1.0), (-long + 0.35 * r, 0.76)]
            if x.random() < 0.4:  # The last drop has set on it.
                rings += [(-long, 0.34), (-long - 1.1 * r, 0.32), (-long - 1.7 * r, 0.0)]
            else:
                rings.append((-long, 0.0))
        else:
            n = 4 if r < 0.0185 else 5
            rings = [(0.0, 0.36), (-long + 1.2 * r, 1.0), (-long, 0.60)]
        m = self.wax
        m.brush = np.asarray(base, float)
        at_, turn = np.asarray(p, float), x.uniform(0, 2 * pi)
        way = [vec(cos(2 * pi * k / n + turn), 0, sin(2 * pi * k / n + turn)) for k in range(n + 1)]
        for (y0, a), (y1, b) in zip(rings, rings[1:]):
            lift = UP * (b - a) * r / max(y0 - y1, 1e-6)  # The slope of the side, for the light.
            for k in range(n):
                q = [at_ + way[k] * a * r + UP * y0, at_ + way[k + 1] * a * r + UP * y0, at_ + way[k + 1] * b * r + UP * y1, at_ + way[k] * b * r + UP * y1]
                o = [unit(way[k] + lift), unit(way[k + 1] + lift), unit(way[k + 1] + lift), unit(way[k] + lift)]
                m.face(q, o[0] + o[1], [(0, 0)] * 4, o)
        if not fine:
            end = rings[-1]
            m.face([at_ + way[k] * end[1] * r + UP * end[0] for k in range(n)], -UP, [(0, 0)] * n)
        elif not self.far and x.random() < 0.35:  # A run that set on its side.
            k, y = int(x.integers(n)), -long * x.uniform(0.25, 0.7)
            side = at_ + way[k] * r * 0.72
            self.pole(side + UP * y, side + UP * (y - x.uniform(0.05, 0.14)), r * 0.24, base, m, 5, 1.5, spread=0.03)

    def broach(self, a, b, count, long=0.42, r=0.014, base=None, fine=False):
        """A rod with candles on it."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        self.rod(a, b)
        tone = (WAX if self.r.random() < 0.6 else TALLOW) if base is None else np.asarray(base)
        for k in range(count):
            t = (k + 0.5) / count
            p = a + (b - a) * t
            self.taper(p - UP * 0.05, long * self.r.uniform(0.76, 1.1), r * self.r.uniform(0.82, 1.14), tone * self.r.uniform(0.86, 1.1), fine=fine)

    @ware
    def rod(self, a, b):
        self.pole(a, b, 0.013, OAK, n=5, thin=1.0, ends=False)

    @ware
    def bundle(self, f, x, high, deep, tone):
        """Nine tapers, tied and laid down on a counter."""
        r = self.r
        if self.far:
            self.plain(self.wax, f, (x - 0.081, x + 0.081), (high, high + 0.066), (-deep * 0.31, deep * 0.3), tone, "d", 0.05)
            return
        for j in range(9):
            a, y = (j % 5 - 2) * 0.032 + (0.016 if j > 4 else 0), 0.02 + 0.03 * (j > 4)
            self.pole(f.at(x + a, high + y, -deep * 0.33 + r.uniform(0, 0.04)), f.at(x + a, high + y, deep * 0.3), 0.017, tone, self.wax, 4, 0.85, spread=0.05)

    @ware
    def fruit(self, f, tone):
        """An apple or a root. It lies on `f`."""
        self.tint(self.wax, tone, 0.25)
        s = self.r.uniform(0.038, 0.05)
        self.lathe(self.wax, f, [(s * 0.5, 0), (s, s * 0.9), (0, s * 1.8)], 6)

    @ware
    def candle(self, f, r, high, lit=False, base=TALLOW, n=7, wick=True):
        """A thick candle that stands, with its runs of wax."""
        self.tint(self.wax, base, 0.06)
        self.lathe(self.wax, f, [(r, 0), (r, high), (0, high)] if self.far else [(r * 1.2, 0), (r, 0.03), (r * 0.96, high), (0, high - 0.012)], n)
        if wick and not self.far:
            self.pole(f.at(0, high - 0.02, 0), f.at(0, high + 0.025, 0), 0.003, (0.3, 0.3, 0.3), self.iron, 4, 1.0, ends=False)
        if lit:
            self.flame(f.on(0, high + 0.02, 0))

    def flame(self, f, high=0.055):
        self.glow.brush = vec(1.0, 1.0, 1.0)
        self.lathe(self.glow, f, [(0.0, 0.0), (high * 0.18, high * 0.3), (0.0, high)], 5)

    @ware
    def cake(self, f, r, high, base=WAX):
        """A round of wax as it left the pan."""
        self.tint(self.wax, base, 0.10)
        if self.far:
            self.lathe(self.wax, f, [(r, 0), (r, high * 0.92), (0, high)], 9)
        elif r > 0.15:
            self.lathe(self.wax, f, [(r * 0.98, 0), (r, high * 0.72), (r * 0.965, high * 0.90), (r * 0.86, high), (0, high * 0.985)], 14)
        else:
            self.lathe(self.wax, f, [(r * 0.98, 0), (r, high * 0.8), (r * 0.9, high), (0, high * 0.985)], 9 if r > 0.12 else 6)

    @ware
    def pan(self, f, r, high, full=WAX, n=18, soot=1.0):
        """A wide pan or a deep kettle with wax in it."""
        self.tint(self.iron, IRON * soot, 0.08)
        if self.far:
            self.lathe(self.iron, f, [(r * 0.45, 0), (r * 0.8, high * 0.25), (r * 1.05, high + 0.02), (r * 0.9, high * 0.72)], n)
        else:
            self.lathe(self.iron, f, [(r * 0.45, 0), (r * 0.8, high * 0.25), (r * 0.97, high * 0.7), (r, high), (r * 1.07, high + 0.01), (r * 1.05, high + 0.03), (r * 0.95, high + 0.02), (r * 0.9, high * 0.72)], n)
        if full is not None:
            self.tint(self.wax, full, 0.03)
            self.lathe(self.wax, f, [(r * 0.955, high * 0.80), (0, high * 0.80)], n)
        for s in () if self.far else (-1, 1):
            self.pole(f.at(s * r * 1.02, high * 0.75, -0.08), f.at(s * r * 1.22, high * 0.85, 0), 0.012, IRON, self.iron, 5, 1.0, ends=False)
            self.pole(f.at(s * r * 1.02, high * 0.75, 0.08), f.at(s * r * 1.22, high * 0.85, 0), 0.012, IRON, self.iron, 5, 1.0, ends=False)

    @ware
    def fire(self, f, wide, deep, high=0.16, n=26):
        """Embers with sticks in them."""
        r = self.r
        for _ in range(n):
            x, z = r.uniform(-wide / 2, wide / 2), r.uniform(-deep / 2, deep / 2)
            s = r.uniform(0.04, 0.10)
            hot = r.random() < 0.72
            m = self.glow if hot else self.iron
            if hot:
                m.brush = vec(1.0, r.uniform(0.35, 0.8), r.uniform(0.15, 0.5))
            else:
                self.tint(m, (0.5, 0.4, 0.35), 0.1)
            self.lathe(m, f.on(x, r.uniform(0, high * 0.6), z, turn=r.uniform(0, 90)), [(s, 0), (0, s * 1.3)] if self.far else [(s, 0), (s * 1.1, s * 0.6), (0, s * 1.3)], 5)
        for _ in range(5):
            a = r.uniform(0, 2 * pi)
            c, s = cos(a), sin(a)
            self.pole(f.at(c * wide * 0.6, 0.03, s * deep * 0.6), f.at(-c * wide * 0.1, high * 1.2, -s * deep * 0.1), 0.028, BLACK * 0.6, n=5)
        for _ in range(7):
            g = f.on(r.uniform(-wide, wide) * 0.32, high * 0.4, r.uniform(-deep, deep) * 0.32)
            h = r.uniform(0.14, 0.34)
            self.glow.brush = vec(1.0, 0.75, 0.45)
            self.lathe(self.glow, g, [(h * 0.16, h * 0.2), (0.0, h)] if self.far else [(0.0, 0.0), (h * 0.16, h * 0.25), (h * 0.1, h * 0.6), (0.0, h)], 5)

    @ware
    def hearth(self, f, wide=1.7, deep=1.2, high=0.62, pot=0.44, wax=WAX, base=STONE * 0.75, solid=True, strong=1.2, smoke=0.42):
        """An island of stone with a fire in it and a kettle over the fire."""
        r = self.r
        for row in range(2):
            y0, y1 = high * row / 2, high * (row + 1) / 2
            for (a, b, turn, long) in ((0, deep / 2, 0, wide), (wide / 2, 0, 90, deep), (0, -deep / 2, 180, wide), (-wide / 2, 0, -90, deep)):
                g = f.on(a, 0, b, turn=turn)
                x = -long / 2
                while x < long / 2 - 0.02:
                    step = min(r.uniform(0.28, 0.5), long / 2 - x)
                    if turn == 0 and row == 0 and abs(x + step / 2) < 0.24:
                        x += step
                        continue
                    self.block(g, (x + 0.004, x + step - 0.004), (y0 + 0.004, y1 - 0.004), (-0.2, 0.0), base * r.uniform(0.8, 1.05), 0.02)
                    x += step
        self.fire(f.on(0, high * 0.62, 0), wide * 0.6, deep * 0.6)
        self.tint(self.iron, (0.35, 0.3, 0.28), 0.0)
        self.iron.quad(f.at(-wide / 2 + 0.1, high * 0.6, -deep / 2 + 0.1), f.at(wide / 2 - 0.1, high * 0.6, -deep / 2 + 0.1), f.at(wide / 2 - 0.1, high * 0.6, deep / 2 - 0.1), f.at(-wide / 2 + 0.1, high * 0.6, deep / 2 - 0.1), normal=UP)
        for z in (-0.2, 0.2):
            self.beam(f.at(-wide / 2, high + 0.02, z), f.at(wide / 2, high + 0.02, z), 0.04, 0.03, IRON, chip=0, m=self.iron)
        self.pan(f.on(0, high + 0.03, 0), pot, pot * 0.85, wax)
        if strong:
            self.light(f.at(0, high + 0.5, deep / 2 + 0.25), 9.0, strong, True)
        self.flue(f.at(0, high + pot * 0.85, 0), smoke)
        if solid:
            self.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (0, high + 0.4))

    @ware
    def basket(self, f, r, high, base=(1, 1, 1), full=None, n=14):
        """Willow, with a rolled brim. `full` is what lies in it."""
        self.tint(self.wicker, base, 0.12)
        if self.far:
            self.lathe(self.wicker, f, [(r * 0.8, 0), (r * 1.03, high + 0.03), (r * 0.86, high * 0.5), (0, high * 0.45)], n)
        else:
            self.lathe(self.wicker, f, [(r * 0.78, 0), (r * 0.92, high * 0.4), (r, high), (r * 1.05, high + 0.02), (r * 1.0, high + 0.045), (r * 0.93, high + 0.01), (r * 0.86, high * 0.5), (0, high * 0.45)], n)
        if full is None:
            return
        if full == "rope":
            self.coil(f.on(0, high * 0.7, 0), r * 0.72, 4)
        elif full == "wax":
            for k in range(3):
                a = 2 * pi * k / 3 + 0.4
                self.cake(f.on(r * 0.36 * cos(a), high * 0.6, r * 0.36 * sin(a), roll=self.r.uniform(-24, 24), pitch=self.r.uniform(-24, 24)), r * 0.48, 0.13, HONEY * 1.15)
        elif full == "tapers":
            for _ in range(16):
                a, d = self.r.uniform(0, 2 * pi), r * 0.75 * self.r.random() ** 0.5
                p = f.at(d * cos(a), high * 0.5, d * sin(a))
                self.pole(p, p + f.way(cos(a) * 0.16, 0.5, sin(a) * 0.16), 0.016, WAX * self.r.uniform(0.85, 1.1), self.wax, 4, 0.8)

    def spilt(self, x, z, size, turn):
        """Grease, wax and straw on the paving round a place where they dip. The square is level there."""
        f, h, m = at(x, z, turn, 0.036), size / 2, self.spill
        m.brush, m.shift = np.ones(3), np.zeros(2)
        m.face([f.at(a, 0, b) for a, b in ((-h, -h), (h, -h), (h, h), (-h, h))], UP, [(0, 0), (1, 0), (1, 1), (0, 1)])

    @ware
    def coil(self, f, r, turns=4, thick=0.028, base=HEMP):
        """Wicking, laid up in rings."""
        if self.far:
            self.tint(self.rope_batch, base, 0.05)
            high = thick * (1.6 * turns - 0.6)
            self.lathe(self.rope_batch, f, [(r * 0.95 + thick, -thick), (r * 0.95 + thick, high), (r * 0.85 - thick, high), (r * 0.85 - thick, 0)], 14)
            return
        for k in range(turns):
            rr, y = r * (1 - 0.10 * (k % 3)), thick * 1.6 * k
            n = 14
            ring = [f.at(rr * cos(2 * pi * j / n), y + 0.01 * sin(3 * j + k), rr * sin(2 * pi * j / n)) for j in range(n + 1)]
            for a, b in zip(ring, ring[1:]):
                self.pole(a, b, thick, base, self.rope_batch, 5, 1.0, ends=False, spread=0.05)

    @ware
    def table(self, f, wide, deep, high, base=OAK, solid=True, drips=True, legs=True, foot=0.0, fine=False):
        """Heavy planks on trestles, with what has run over the edge for years."""
        r = self.r
        n = max(2, round(deep / 0.26))
        for k in range(n):
            z0, z1 = -deep / 2 + deep * k / n, -deep / 2 + deep * (k + 1) / n
            self.block(f, (-wide / 2 + r.uniform(-0.05, 0.03), wide / 2 + r.uniform(-0.03, 0.05)), (high - 0.075, high + r.uniform(-0.004, 0.006)), (z0 + 0.004, z1 - 0.004), base, 0.012, self.oak, skip="")
        if legs:
            for x in (-wide / 2 + 0.22, wide / 2 - 0.22):
                for s in (-1, 1):
                    self.beam(f.at(x, foot, s * deep * 0.46), f.at(x, high - 0.07, s * deep * 0.34), 0.1, 0.1, base, chip=0.01)
                self.beam(f.at(x, high * 0.42, -deep * 0.42), f.at(x, high * 0.42, deep * 0.42), 0.07, 0.09, base, chip=0)
        if drips:
            self.drips(f, wide, high, deep / 2 + 0.005, fine=fine)
        if solid:
            self.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (foot, high))

    @ware
    def drips(self, f, wide, high, z, base=TALLOW * 0.7, share=0.4, fine=False):
        """Runs of wax down a front edge. They end in a drop."""
        r = self.r
        m = self.wax
        x = -wide / 2
        while x < wide / 2:
            w = r.uniform(0.012, 0.035)
            if r.random() < share:
                long = 0.04 + 0.24 * r.random() ** 2.6
                m.brush = np.asarray(base) * r.uniform(0.78, 1.05)
                mid = x + w / 2
                if self.far:
                    m.face([f.at(x, high, z), f.at(x + w, high, z), f.at(mid, high - long, z + 0.018)], f.z, [(0, 0)] * 3)
                elif fine:
                    # Half round, by how far down and how thick.
                    rings = [(0.0, 0.62), (0.3, 0.42), (0.78, 0.27), (0.92, 0.36), (1.0, 0.0)]
                    ways = [(-1.0, 0.0), (-0.5, 0.87), (0.5, 0.87), (1.0, 0.0)]
                    spot = lambda t, a, c: f.at(mid + c[0] * a * w, high - t * long, z + c[1] * a * w)
                    for (s, a), (t, b) in zip(rings, rings[1:]):
                        for c, d in zip(ways, ways[1:]):
                            o = [f.way(c[0], 0.1, c[1] + 0.1), f.way(d[0], 0.1, d[1] + 0.1), f.way(d[0], -0.1, d[1] + 0.1), f.way(c[0], -0.1, c[1] + 0.1)]
                            m.face([spot(s, a, c), spot(s, a, d), spot(t, b, d), spot(t, b, c)], f.z, [(0, 0)] * 4, o)
                else:
                    o = 0.018
                    q = [(x + w * 0.24, long * 0.5, 0.7 * o), (mid - w * 0.17, long, o), (mid + w * 0.17, long, o), (x + w * 0.76, long * 0.5, 0.7 * o), (x + w, 0, 0), (x, 0, 0)]
                    m.face([f.at(a, high - b, z + c) for a, b, c in q], f.z, [(0, 0)] * 6,
                           [f.way(-0.7, 0, 1), f.way(-0.3, -0.5, 1), f.way(0.3, -0.5, 1), f.way(0.7, 0, 1), f.way(0.6, 0.1, 1), f.way(-0.6, 0.1, 1)])
            x += w * r.uniform(0.7, 1.2)

    @ware
    def cart(self, f, load="wax", solid=True, base=OAK * 1.1):
        """A two-wheeled cart that rests on its shafts. It is 1.3 m broad, and its bed 2.2 m long."""
        r = self.r
        for z in np.linspace(-0.55, 0.55, 5):
            self.beam(f.at(-1.1, 0.72, z), f.at(1.1, 0.72, z), 0.21, 0.05, base, chip=0.006)
        for z in (-0.5, 0.5):
            self.beam(f.at(-1.2, 0.64, z), f.at(2.5, 0.42, z), 0.09, 0.11, base, chip=0.012)
        for x in (-1.05, 0, 1.05):
            for z in (-0.68, 0.68):
                self.beam(f.at(x, 0.66, z), f.at(x, 1.18, z * 1.04), 0.06, 0.06, base, chip=0)
        for z in (-0.70, 0.70):
            for y in (0.86, 1.1):
                self.beam(f.at(-1.15, y, z), f.at(1.15, y, z * 1.01), 0.035, 0.15, base, chip=0.005)
        for x in (-1.12, 1.12):
            self.beam(f.at(x, 0.93, -0.66), f.at(x, 0.93, 0.66), 0.035, 0.2, base, chip=0.005)
        for z in (-0.86, 0.86):
            self.wheel(f.on(0, 0.62, z), 0.60, base, 10, 0.06)
        self.pole(f.at(0, 0.62, -0.95), f.at(0, 0.62, 0.95), 0.05, base, n=8, thin=1.0)
        self.beam(f.at(2.2, 0, 0.3), f.at(2.2, 0.44, 0.3), 0.06, 0.06, base, chip=0)
        self.beam(f.at(2.2, 0, -0.3), f.at(2.2, 0.44, -0.3), 0.06, 0.06, base, chip=0)
        if load == "wax":
            for i in range(5):
                for j in range(3):
                    for y in range(2 if (i + j) % 3 else 3):
                        self.block(f, (-1.02 + i * 0.41, -1.02 + i * 0.41 + 0.37), (0.75 + y * 0.2, 0.75 + y * 0.2 + 0.185), (-0.6 + j * 0.41, -0.6 + j * 0.41 + 0.37),
                                   (WAX if r.random() < 0.7 else TALLOW * vec(0.95, 0.88, 0.72)) * r.uniform(0.85, 1.05), 0.02, self.wax)
        elif load == "sacks":
            for i in range(4):
                for j in range(2):
                    self.sack(f.on(-0.75 + i * 0.5, 0.76 + 0.02, -0.3 + j * 0.6, turn=r.uniform(-20, 20)))
        if solid:
            self.solid(f, (-1.2, 1.2), (-0.92, 0.92), (0, 1.2))
            self.solid(f, (1.2, 2.55), (-0.58, 0.58), (0, 0.6))

    @ware
    def sack(self, f, base=(0.62, 0.52, 0.38), size=0.26):
        self.tint(self.cloth, base, 0.12)
        s = size
        self.lathe(self.cloth, f, [(s * 0.7, 0), (s * 1.05, s * 0.4), (s * 1.0, s * 1.2), (s * 0.55, s * 1.9), (s * 0.2, s * 2.05), (s * 0.34, s * 2.3), (0, s * 2.25)], 10)

    def sign(self, f, base=OAK):
        """A bunch of great candles of painted wood, hung out over a shop."""
        self.pole(f.at(0, 0, 0), f.at(0, 0.02, 1.0), 0.018, IRON, self.iron, 5, 1.0)
        self.pole(f.at(0, -0.45, 0), f.at(0, 0, 0.7), 0.012, IRON, self.iron, 5, 1.0)
        for k, z in enumerate((0.62, 0.76, 0.90)):
            self.taper(f.at(0, -0.06, z), 0.72, 0.042, TALLOW, 7)

    def lamp(self, f, size=0.26, reach=12.0, strong=1.0):
        """A street lantern of iron and horn that hangs by its ring."""
        s = size
        if strong:
            self.light(f.at(0, -0.33 - s, 0), reach, strong)
        self.pole(f.at(0, 0, 0), f.at(0, -0.12, 0), 0.012, IRON, self.iron, 5, 1.0, ends=False)
        self.tint(self.iron, IRON, 0.05)
        self.lathe(self.iron, f, [(s * 0.78, -0.33), (s * 0.80, -0.30), (s * 0.34, -0.17), (0.02, -0.12)], 6)
        self.lathe(self.iron, f, [(0.0, -0.40 - s * 1.5), (s * 0.46, -0.37 - s * 1.5), (s * 0.5, -0.33 - s * 1.5), (0.0, -0.33 - s * 1.5)], 6)
        for k in range(6):
            a = 2 * pi * k / 6
            self.pole(f.at(s * 0.68 * cos(a), -0.32, s * 0.68 * sin(a)), f.at(s * 0.44 * cos(a), -0.34 - s * 1.5, s * 0.44 * sin(a)), 0.011, IRON, self.iron, 4, 1.0, ends=False)
        self.lit.brush = vec(1.6, 1.5, 1.3)
        self.lathe(self.lit, f, [(s * 0.42, -0.34 - s * 1.5), (s * 0.65, -0.32)], 6)
