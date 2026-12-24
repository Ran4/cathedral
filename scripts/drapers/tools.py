"""The tools of the drapers: cloth in lengths, bolts and folds, bales, and roofs that one sees from below.
They build on those of the Wickmarket and of Coswald's Yard. Plain numpy: no Blender here.
"""
from contextlib import contextmanager
from math import ceil, cos, hypot, pi, sin

import numpy as np

import reach  # noqa: F401  (puts the other kits on the path)
from kit import UP, Batch, Frame, noise, unit, vec
from works import HEMP, IRON, STONE, Works

# The oak of the Reach is brown under its roof, and grey where the rain comes in.
OAK, GREYED, BOARD = vec(0.53, 0.445, 0.36), vec(0.55, 0.495, 0.43), vec(0.68, 0.585, 0.48)
DARK = vec(0.35, 0.295, 0.235)
# Tints over the picture of the cloth, which is a pale grey.
OCHRE, GOLD = vec(0.78, 0.41, 0.090), vec(0.92, 0.55, 0.15)
MADDER, WINE = vec(0.29, 0.092, 0.072), vec(0.205, 0.068, 0.076)
WOAD, NAVY = vec(0.088, 0.135, 0.235), vec(0.056, 0.078, 0.130)
CREAM, OAT, GREY = vec(0.96, 0.82, 0.58), vec(0.72, 0.56, 0.36), vec(0.50, 0.47, 0.42)
RUSSET, MOSS = vec(0.36, 0.20, 0.11), vec(0.150, 0.155, 0.085)
DYES = (OCHRE, MADDER, WOAD, CREAM, OAT, WINE, NAVY, GOLD, RUSSET, GREY, MOSS)


class Raised(Batch):
    """A mesh that knows how far each corner goes up with the street in the city that climbs."""

    def __init__(self, tile, owner):
        super().__init__(tile)
        self.h, self.owner = [], owner

    def face(self, *a, **more):
        first = len(self.p)
        super().face(*a, **more)
        self.h += [self.owner.rise(p) for p in self.p[first:]]

    def arrays(self):
        return super().arrays() | dict(h=np.array(self.h, np.float32))


class Drapers(Works):
    TILES = dict(Works.TILES, flags=5.6, wool=1.1, roll=1.0)

    def __init__(self, seed, hall):
        super().__init__(seed)
        self.hall = hall
        self.rise = lambda p: 0.0
        self.batches = {name: Raised(tile, self) for name, tile in self.TILES.items()}

    # What goes with the street, and what with the house.

    @contextmanager
    def on(self, s, d):
        """Things that stand on the ground at a place, and go up with it as they are."""
        old, up = self.rise, self.hall.rise(self.hall.at(s, 0, d))
        self.rise = lambda p: up
        yield
        self.rise = old

    @contextmanager
    def draped(self):
        """What lies on the ground."""
        old, self.rise = self.rise, self.hall.rise
        yield
        self.rise = old

    @contextmanager
    def between(self, s, d, top):
        """What stands on the ground and bears something of the house at `top`."""
        old, up = self.rise, self.hall.rise(self.hall.at(s, 0, d))
        self.rise = lambda p: up * (1 - min(1.0, max(0.0, p[1] / top)))
        yield
        self.rise = old

    def solid(self, f, x, z, y):
        super().solid(f, x, z, y)
        ring, low, high = self.solids[-1]
        middle = np.mean(ring, 0)
        self.solids[-1] = (ring, low, high, self.rise(vec(middle[0], max(low, 0.0), middle[1])))

    def drum(self, f, r, y, n=8):
        super().drum(f, r, y, n)
        ring, low, high = self.solids[-1]
        middle = np.mean(ring, 0)
        self.solids[-1] = (ring, low, high, self.rise(vec(middle[0], max(low, 0.0), middle[1])))

    # Cloth.

    def dye(self, base, spread=0.10):
        self.tint(self.wool, base, spread)

    def sheet(self, grid, uv, tones=None):
        """A piece of cloth from its corners in rows, lit as it bends."""
        g = np.array(grid, float)
        du, dv = np.gradient(g, axis=0), np.gradient(g, axis=1)
        n = np.cross(du, dv)
        n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
        rows, cols = g.shape[:2]
        for i in range(rows - 1):
            for j in range(cols - 1):
                c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                nn = [n[k] for k in c]
                self.wool.face([g[k] for k in c], sum(nn), [uv[a][b] for a, b in c], nn, None if tones is None else [tones[a][b] for a, b in c])

    def hanging(self, f, wide, top, foot, base, fold=0.17, deep=0.055, rows=6):
        """A length of cloth that hangs in folds from a rail along f.x, both sides seen. The folds
        begin at the rail and run together on the way down."""
        r = self.r
        self.dye(base, 0.08)
        self.wool.shift = r.uniform(0, 1, 2)
        n = max(8, ceil(wide / fold * 5))
        seed = int(r.integers(1 << 30))
        phase, lean = r.uniform(0, 6), r.uniform(-0.05, 0.05)
        us, ts = np.linspace(0, 1, n + 1), np.linspace(0, 1, rows + 1)
        grid, uv, tone = [], [], []
        for u in us:
            line, flat, shade = [], [], []
            for t in ts:
                y = top + (foot - top) * t
                # Folds of all breadths, and none that goes straight down.
                bend = 2 * pi * wide * u / fold + phase + 3.4 * float(noise([(u * wide * 1.5, t * 0.9, 0.3)], seed)[0])
                size = deep * (0.30 + 0.95 * t) * (0.95 + 0.85 * float(noise([(u * wide * 2.6, 5.0, t * 0.8)], seed + 1)[0]))
                x = wide * (u + 0.018 * sin(2 * bend) * t) * (1 - 0.05 * t) + lean * t
                # It sags between the hooks, and its hem was never straight.
                edge = -0.05 * abs(sin(pi * u * wide / 0.31)) * (1 - t) ** 4 + 0.07 * t * float(noise([(u * wide * 1.3, 9.0, 0.0)], seed)[0])
                line.append(f.at(x, y + edge, size * sin(bend) + 0.03 * t * sin(3 * u + phase)))
                flat.append((wide * u * 1.25, (top - foot) * t))
                shade.append(0.80 + 0.26 * (0.5 + 0.5 * sin(bend)) - 0.10 * t ** 3)
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)

    def drape(self, f, wide, reach, front, base, back=0.25, thick=0.012, sag=0.02):
        """Cloth thrown over an edge or a table: from `back` behind the edge down `front` before it.
        f.x runs along the edge, and f.z out over it."""
        r = self.r
        self.dye(base, 0.08)
        seed = int(r.integers(1 << 30))
        way = [(-reach, thick), (-reach * 0.5, thick), (-0.03, thick), (0.02, 0.0), (0.035, -front * 0.35), (0.04, -front * 0.7), (0.03, -front)]
        us = np.linspace(0, 1, max(6, ceil(wide / 0.11)) + 1)
        grid, uv, tone = [], [], []
        for u in us:
            line, flat, shade, run = [], [], [], 0.0
            for k, (z, y) in enumerate(way):
                down = max(0, k - 3) / 3
                wave = 0.05 * down * sin(2 * pi * u * wide / 0.24 + 2.5 * float(noise([(u * wide * 2, 1, 0)], seed)[0]))
                lump = sag * float(noise([(u * wide * 5, k * 1.3, 3.0)], seed)[0]) * (0.4 if k < 3 else 0.2)
                cut = front * 0.10 * float(noise([(u * wide * 1.4, 0, 7)], seed)[0]) if k == len(way) - 1 else 0.0
                line.append(f.at(u * wide, y + max(lump, -0.004) + cut, z + wave))
                run += 0 if not k else hypot(z - way[k - 1][0], y - way[k - 1][1])
                flat.append((u * wide, run))
                shade.append(1.0 - 0.18 * down + 1.6 * wave)
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)

    def bolt(self, f, long, r, base, n=12, flap=True):
        """A roll of cloth along f.x, lying on y = 0. Its ends show how it is wound."""
        rnd = self.r
        self.dye(base, 0.10)
        brush = self.wool.brush.copy()
        flat, turn = rnd.uniform(0.90, 0.97), rnd.uniform(0, 2 * pi)
        ring = [(r * cos(2 * pi * k / n + turn), r * flat * (1 + sin(2 * pi * k / n + turn))) for k in range(n)]
        out = [f.way(0, sin(2 * pi * k / n + turn), cos(2 * pi * k / n + turn)) for k in range(n)]
        slack = rnd.uniform(-0.01, 0.01, 2)
        for k in range(n):
            (z0, y0), (z1, y1) = ring[k], ring[(k + 1) % n]
            u0, u1 = 2 * pi * r * k / n, 2 * pi * r * (k + 1) / n
            a, b = out[k], out[(k + 1) % n]
            mid = 1.03
            for x0, x1, s0, s1 in ((-long / 2, 0, 1.0, mid), (0, long / 2, mid, 1.0)):
                p = [f.at(x, y, z * s) for x, y, z, s in ((x0, y0, z0, s0), (x1, y0, z0, s1), (x1, y1, z1, s1), (x0, y1, z1, s0))]
                self.wool.face(p, a + b, [(x0, u0), (x1, u0), (x1, u1), (x0, u1)], [a, a, b, b])
        m = self.roll
        m.shift, m.brush = np.zeros(2), brush * rnd.uniform(0.85, 1.05)
        way = 1 if rnd.random() < 0.5 else -1
        for s in (-1, 1):
            at = [f.at(s * (long / 2 + slack[(s + 1) // 2] * 0.3), y, z) for z, y in ring]
            m.face(at, f.x * s, [(0.5 + 0.5 * way * z / r, 0.5 - 0.5 * (y / (r * flat) - 1)) for z, y in ring])
        if flap:
            # The end of the cloth is not wound in.
            k = int(rnd.integers(0, n))
            (z0, y0), a = ring[k], out[k]
            tip = f.at(0, y0, z0) + a * 0.006
            side = f.x * long / 2
            down = unit(np.cross(f.x, a)) * 0.07
            self.wool.brush = brush * 1.12
            self.wool.quad(tip - side, tip + side, tip + side + down + a * 0.004, tip - side + down + a * 0.004, normal=a)

    def pile(self, f, count, long, r, dyes, solid=True, wedge=True):
        """Bolts in rows, each row in the hollows of the one below. f.x runs along the bolts."""
        rnd = self.r
        rows = 0
        for row in range(count):
            n = count - row
            for k in range(n):
                z = (k - (n - 1) / 2) * r * 2.02
                own = f.on(rnd.uniform(-0.09, 0.09), row * r * 1.66, z + rnd.uniform(-0.01, 0.01), turn=rnd.uniform(-1.6, 1.6))
                self.bolt(own, long * rnd.uniform(0.94, 1.04), r * rnd.uniform(0.93, 1.03), dyes[int(rnd.integers(len(dyes)))])
            rows += 1
        if wedge:
            for s in (-1, 1):
                for x in (-long * 0.3, long * 0.3):
                    self.beam(f.at(x, 0.04, s * (count * r + 0.0)), f.at(x, 0.04, s * (count * r + 0.13)), 0.1, 0.08, OAK, chip=0)
        if solid:
            self.solid(f, (-long / 2, long / 2), (-count * r, count * r), (0, r * (2 + 1.66 * (count - 1))))

    def folded(self, f, wide, deep, high, base):
        """A folded cloth. Its round back looks out along f.z."""
        self.dye(base, 0.12)
        m = self.wool
        n = 5
        side = [(-deep, 0.0)] + [(high / 2 * (sin(a) - 1), high / 2 * (1 - cos(a))) for a in np.linspace(0, pi, n)] + [(-deep, high)]
        ways = [vec(0, -1, 0)] + [vec(0, -cos(a), sin(a)) for a in np.linspace(0, pi, n)] + [vec(0, 1, 0)]
        run = 0.0
        for (z0, y0), (z1, y1), a, b in zip(side, side[1:], ways, ways[1:]):
            step = hypot(z1 - z0, y1 - y0)
            m.face([f.at(-wide / 2, y0, z0), f.at(wide / 2, y0, z0), f.at(wide / 2, y1, z1), f.at(-wide / 2, y1, z1)], f.way(*(a + b)),
                   [(0, run), (wide, run), (wide, run + step), (0, run + step)], [f.way(*v) for v in (a, a, b, b)])
            run += step
        for s in (-1, 1):
            m.face([f.at(s * wide / 2, y, z) for z, y in side], f.x * s, [(z, y * 3) for z, y in side], tones=[0.72] * len(side))

    def stack(self, f, wide, deep, count, dyes=DYES, thick=0.075):
        rnd = self.r
        y = 0.0
        for _ in range(count):
            h = thick * rnd.uniform(0.75, 1.3)
            self.folded(f.on(rnd.uniform(-0.02, 0.02), y, rnd.uniform(-0.03, 0.02), turn=rnd.uniform(-2, 2)), wide * rnd.uniform(0.92, 1.03), deep, h, dyes[int(rnd.integers(len(dyes)))])
            y += h
        return y

    def bale(self, f, long, wide, high, base=OAT, ropes=3):
        """A pack of wool sewn in canvas, tight as a cushion, with its ropes."""
        self.dye(base, 0.10)
        a, b = 8, 10
        seed = int(self.r.integers(1 << 30))

        def skin(u, t):
            """Round the pack at `t`, along it at `u`, both from 0 to 1."""
            x = (2 * u - 1)
            g = 2 * pi * t
            c, s = cos(g), sin(g)
            box = (abs(c) ** 4 + abs(s) ** 4) ** -0.25
            full = (1 - abs(x) ** 6 * 0.42) * (1 + 0.035 * float(noise([(x * 3, c * 2, s * 2)], seed)[0]))
            tie = 1 - 0.05 * max(0, 1 - min(abs(x - q) for q in np.linspace(-0.62, 0.62, ropes)) / 0.12)
            return f.at(x * long / 2, high / 2 + high / 2 * box * s * full * tie, wide / 2 * box * c * full * tie)

        us, ts = np.linspace(0, 1, a + 1), np.linspace(0, 1, b + 1)
        self.sheet([[skin(u, t) for t in ts] for u in us], [[(u * long, t * 2 * (wide + high)) for t in ts] for u in us])
        for u, way in ((0, -1), (1, 1)):
            self.wool.face([skin(u, t) for t in ts[:-1]], f.x * way, [(cos(2 * pi * t) * wide / 2, sin(2 * pi * t) * high / 2) for t in ts[:-1]], tones=[0.8] * b)
        for q in np.linspace(-0.62, 0.62, ropes):
            u = (q + 1) / 2
            ring = [skin(u, t) for t in np.linspace(0, 1, 9)]
            for p, e in zip(ring, ring[1:]):
                self.pole(p, e, 0.013, HEMP, self.rope_batch, 4, 1.0, ends=False, spread=0.05)

    # What they work at.

    def ell(self, f, long=2.3, high=0.93):
        """The iron ell of Ombreval, let into the edge of a heavy bench, with its stops at the ends. f.z
        looks at whoever measures."""
        base = OAK * 0.95
        self.beam(f.at(-long / 2, high - 0.09, 0), f.at(long / 2, high - 0.09, 0), 0.34, 0.17, base, chip=0.02, cut=0.8)
        for x in (-long / 2 + 0.28, long / 2 - 0.28):
            for z in (-1, 1):
                self.beam(f.at(x, 0, z * 0.33), f.at(x, high - 0.17, z * 0.11), 0.13, 0.12, base, chip=0.014)
            self.beam(f.at(x, 0.24, -0.33), f.at(x, 0.24, 0.33), 0.09, 0.12, base, chip=0.01)
        self.beam(f.at(-long / 2 + 0.28, 0.42, 0), f.at(long / 2 - 0.28, 0.42, 0), 0.07, 0.13, base, chip=0.01)
        iron = vec(1.6, 1.5, 1.45)
        self.beam(f.at(-0.98, high + 0.012, 0.13), f.at(0.98, high + 0.012, 0.13), 0.055, 0.030, iron, m=self.iron, chip=0.006)
        for x in (-0.98, 0.98):
            self.beam(f.at(x, high - 0.05, 0.13), f.at(x, high + 0.085, 0.13), 0.05, 0.075, iron, up=f.z, m=self.iron, chip=0.008)
        for x in np.linspace(-0.98, 0.98, 9)[1:-1]:
            self.beam(f.at(x, high + 0.02, 0.13), f.at(x, high + 0.040, 0.13), 0.06, 0.008, iron, up=f.z, m=self.iron, chip=0, ends=True)
        self.solid(f, (-long / 2, long / 2), (-0.4, 0.4), (0, high))

    def small_wheel(self, f, r, base, spokes=6):
        n = 14
        for k in range(n):
            a, b = 2 * pi * k / n, 2 * pi * (k + 1) / n
            self.beam(f.at(r * cos(a), r * sin(a), 0), f.at(r * cos(b), r * sin(b), 0), 0.07, 0.055, base, up=f.z, chip=0, spread=0.05, ends=False)
        for k in range(spokes):
            a = pi * k / spokes * 2
            self.beam(f.at(0.05 * cos(a), 0.05 * sin(a), 0), f.at(r * cos(a) * 0.95, r * sin(a) * 0.95, 0), 0.04, 0.035, base, up=f.z, chip=0, ends=False)
        self.pole(f.at(0, 0, -0.07), f.at(0, 0, 0.07), 0.065, np.asarray(base) * 0.8, n=7, thin=1.0)

    def barrow(self, f, dyes, long=1.7, wide=0.78, load=3):
        """A low truck on four wheels, on which cloth goes from bench to bench."""
        base = OAK * 0.9
        for z in np.linspace(-wide / 2 + 0.1, wide / 2 - 0.1, 4):
            self.beam(f.at(-long / 2, 0.60, z), f.at(long / 2, 0.60, z), wide / 4 - 0.01, 0.05, base, chip=0.006)
        for z in (-wide / 2 + 0.04, wide / 2 - 0.04):
            self.beam(f.at(-long / 2 - 0.05, 0.52, z), f.at(long / 2 + 0.05, 0.52, z), 0.08, 0.12, base, chip=0.01)
        for x in (-long / 2 + 0.3, long / 2 - 0.3):
            self.pole(f.at(x, 0.29, -wide / 2 - 0.06), f.at(x, 0.29, wide / 2 + 0.06), 0.032, base, n=6, thin=1.0)
            for z in (-1, 1):
                self.small_wheel(f.on(x, 0.29, z * (wide / 2 + 0.03)), 0.28, base)
                self.beam(f.at(x, 0.30, z * (wide / 2 - 0.05)), f.at(x, 0.5, z * (wide / 2 - 0.05)), 0.08, 0.06, base, chip=0)
        for x in (-long / 2, long / 2):
            for z in (-wide / 2 + 0.05, wide / 2 - 0.05):
                self.beam(f.at(x, 0.55, z), f.at(x, 1.02, z), 0.055, 0.055, base, chip=0.006)
            self.beam(f.at(x, 0.98, -wide / 2 + 0.05), f.at(x, 0.98, wide / 2 - 0.05), 0.05, 0.05, base, chip=0.006)
        rnd = self.r
        r = (wide - 0.12) / (2 * load)
        for row in range(2):
            for k in range(load - row):
                z = (k - (load - row - 1) / 2) * 2.02 * r
                self.bolt(f.on(rnd.uniform(-0.05, 0.05), 0.63 + row * r * 1.66, z, turn=rnd.uniform(-2, 2)), long * 0.88, r, dyes[int(rnd.integers(len(dyes)))])
        self.solid(f, (-long / 2 - 0.05, long / 2 + 0.05), (-wide / 2 - 0.06, wide / 2 + 0.06), (0, 1.0))

    def shelves(self, f, long, high=2.35, deep=0.62, dyes=DYES, bays=None, full=0.9):
        """Folded cloth on boards against a wall. f.x runs along the wall and f.z out from it."""
        rnd = self.r
        bays = bays or max(1, round(long / 1.5))
        base = BOARD * 0.55
        for k in range(bays + 1):
            x = long * k / bays
            for z in (0.05, deep - 0.05):
                self.beam(f.at(x, 0, z), f.at(x, high, z), 0.08, 0.08, base, up=f.z, chip=0.008)
        levels = np.linspace(0.32, high - 0.42, 4)
        for y in (*levels, high):
            self.plain(self.oak, f, (-0.05, long + 0.05), (y - 0.035, y), (0.0, deep), base)
        for y, top in zip(levels, (*levels[1:], high)):
            x = 0.1
            while x < long - 0.3:
                w = rnd.uniform(0.42, 0.66)
                if any(abs(x + w / 2 - long * k / bays) < w / 2 + 0.05 for k in range(bays + 1)):
                    x += 0.07
                    continue
                if rnd.random() < full:
                    n = int(rnd.integers(2, max(3, int((top - y - 0.08) / 0.085) + 1)))
                    self.stack(f.on(x + w / 2, y, deep + 0.0), w, deep * 0.85, n, dyes, 0.07)
                x += w + 0.06

    def tally(self, f, count=3):
        """Notched boards on a string: what is owed to whom."""
        for k in range(count):
            g = f.on(k * 0.11 - 0.11 * (count - 1) / 2, -0.03 * k, 0.012 * k, roll=self.r.uniform(-6, 6))
            long = self.r.uniform(0.34, 0.5)
            self.plain(self.oak, g, (-0.045, 0.045), (-long, 0), (0, 0.016), BOARD * self.r.uniform(0.9, 1.25))
            for y in np.arange(-long + 0.06, -0.1, 0.045):
                if self.r.random() < 0.7:
                    self.plain(self.oak, g, (0.012, 0.046), (y, y + 0.012), (0.0165, 0.0175), DARK * 0.4, skip="ldrub")

    # Wood overhead.

    def bent(self, points, wide, high, base, up=UP, chip=0.02, spread=0.08, ends=(True, True), thin=1.0):
        """A timber that grew crooked, in one piece from the first point to the last. `up` lies in the plane
        that it is bent in, and it can grow thinner on the way."""
        m = self.oak
        self.tint(m, base, spread)
        p = np.array(points, float)
        way = np.gradient(p, axis=0)
        way /= np.linalg.norm(way, axis=1, keepdims=True)
        run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        w, h, c = wide / 2, high / 2, chip
        ring = [(-w, -h), (w, -h), (w, h), (-w, h)]
        if c > 0:
            ring = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)]
        rows, sides = [], []
        for k, (q, a) in enumerate(zip(p, way)):
            across = unit(np.cross(a, up))
            over = np.cross(across, a)
            size = 1 + (thin - 1) * run[k] / run[-1]
            rows.append([q + (across * x + over * y) * size for x, y in ring])
            sides.append((across, over))
        side, n = 0.0, len(ring)
        for k in range(n):
            e, f = ring[k], ring[(k + 1) % n]
            step = hypot(f[0] - e[0], f[1] - e[1])
            out = lambda j: sides[j][0] * (e[0] + f[0]) / wide + sides[j][1] * (e[1] + f[1]) / high
            for j in range(len(p) - 1):
                q = [rows[j][k], rows[j][(k + 1) % n], rows[j + 1][(k + 1) % n], rows[j + 1][k]]
                m.face(q, out(j) + out(j + 1), [(side, -run[j]), (side + step, -run[j]), (side + step, -run[j + 1]), (side, -run[j + 1])],
                       [unit(out(j)), unit(out(j)), unit(out(j + 1)), unit(out(j + 1))])
            side += step
        old = m.brush
        m.brush = old * 0.8
        for wanted, j, sign in ((ends[0], 0, -1), (ends[1], -1, 1)):
            if wanted:
                m.face(rows[j], way[j] * sign, ring)
        m.brush = old

    def strut(self, a, b, wide, high, base, bow=0.17, parts=5, **more):
        """A crooked brace from `a` up to `b`, with its belly towards the corner."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        way = b - a
        side = unit(np.cross(np.cross(way, UP), way))
        self.bent([a + way * t - side * bow * -4 * t * (1 - t) for t in np.linspace(0, 1, parts + 1)], wide, high, base, up=side, **more)

    def slats(self, f, x0, x1, y0, y1, top=None, step=0.19, lean=0.10, base=DARK, wide=0.15):
        """Louvres in the plane of f.x and Y, each board tipped outwards. `top(x)` cuts them under a roof."""
        for y in np.arange(y0, y1, step):
            a, b = x0, x1
            if top:
                xs = [x for x in np.linspace(x0, x1, 81) if top(x) > y + 0.10]
                if len(xs) < 4:
                    continue
                a, b = xs[0], xs[-1]
            self.tint(self.oak, base, 0.2)
            low, high = f.at(0, y, lean), f.at(0, y + wide * 0.75, 0)
            along = lambda p, x: p + f.x * x
            out = unit(np.cross(f.x, high - low))
            out = out if out @ f.z > 0 else -out
            for side in (1, -1):
                q = [along(low, a), along(low, b), along(high, b), along(high, a)]
                self.oak.quad(*(p + out * 0.011 * side for p in q), normal=out * side, long=0)
            self.oak.quad(along(low, a) - out * 0.011, along(low, b) - out * 0.011, along(low, b) + out * 0.011, along(low, a) + out * 0.011, normal=-UP, long=0)
