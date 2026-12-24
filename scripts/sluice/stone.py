"""A stonecutter's and a carpenter's tools for `form.py`. No Blender and no picture in here.

Metres. X runs to the right for whoever comes down the Cut, Y up, and Z towards them. A piece
is drawn on a `Wall`: `u` along it, `y` up and `d` out of it.
"""
from math import cos, floor, hypot, pi, sin

import numpy as np

UP = np.array([0.0, 1.0, 0.0])


def vec(*p):
    return np.array(p, float)


def unit(v):
    return v / max(np.linalg.norm(v), 1e-12)


def noise(p, seed=0):
    """Smooth noise in space, -1 to 1. `p` is points in rows, already scaled."""
    p = np.atleast_2d(np.asarray(p, float))
    cell = np.floor(p).astype(np.int64)
    t = p - cell
    t = t * t * (3 - 2 * t)
    out = np.zeros(len(p))
    for corner in range(8):
        step = np.array([corner & 1, corner >> 1 & 1, corner >> 2])
        k = cell + step
        h = (k[:, 0] * 374761393 + k[:, 1] * 668265263 + k[:, 2] * 1440662683 + seed * 974634777) & 0xFFFFFFFF
        h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
        value = ((h ^ (h >> 16)) & 0xFFFF) / 32767.5 - 1
        out += value * np.prod(np.where(step, t, 1 - t), axis=1)
    return out


class Wall:
    """The upright plane that a piece is drawn on."""

    def __init__(self, origin, out, up=UP):
        self.origin, self.out, self.up = vec(*origin), unit(vec(*out)), unit(vec(*up))
        self.along = np.cross(self.up, self.out)

    @staticmethod
    def between(a, b):
        """From one point of the plan to another, seen with the first to the left."""
        a, b = vec(a[0], 0, a[1]), vec(b[0], 0, b[1])
        wall = Wall(a, np.cross(unit(b - a), UP))
        wall.length = float(np.linalg.norm(b - a))
        return wall

    def at(self, u, y, d=0.0):
        return self.origin + self.along * u + self.up * y + self.out * d

    def moved(self, u=0.0, y=0.0, d=0.0):
        wall = Wall(self.at(u, y, d), self.out, self.up)
        wall.length = getattr(self, "length", 0) - u
        return wall


class Batch:
    """The mesh of one material."""

    def __init__(self, tile):
        self.tile = tile
        self.p, self.n, self.uv, self.c, self.i = [], [], [], [], []
        self.brush = vec(1, 1, 1)
        self.shift = np.zeros(2)

    def face(self, points, normal, uv):
        """A flat piece with three corners or more. It turns the way `normal` points."""
        points = [np.asarray(q, float) for q in points]
        turn = sum((np.cross(a - points[0], b - points[0]) for a, b in zip(points[1:], points[2:])), np.zeros(3))
        if np.linalg.norm(turn) < 1e-7:
            return
        order = range(len(points)) if turn @ normal > 0 else range(len(points) - 1, -1, -1)
        first = len(self.p)
        normal = unit(np.asarray(normal, float))
        for k in order:
            self.p.append(points[k])
            self.n.append(normal)
            self.uv.append(self.shift + np.asarray(uv[k], float) / self.tile)
            self.c.append(self.brush)
        self.i += [(first, first + k - 1, first + k) for k in range(2, len(points))]

    def flat(self, wall, corners, d=0.0):
        """Corners in the plane of a wall, as pairs of u and y."""
        self.face([wall.at(u, y, d) for u, y in corners], wall.out, [(u, -y) for u, y in corners])

    def quad(self, a, b, c, d, wide=None):
        """Four corners in space. The picture runs along a-b and up b-c."""
        a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
        x = unit(b - a)
        flat = [((q - a) @ x, -np.linalg.norm((q - a) - x * ((q - a) @ x))) for q in (a, b, c, d)]
        self.face([a, b, c, d], np.cross(b - a, d - a), flat)

    def arrays(self):
        p, i = np.array(self.p).reshape(-1, 3), np.array(self.i, int).reshape(-1, 3)
        # Pieces that a curve left without any area.
        a, b, c = (p[i[:, k]] for k in range(3))
        i = i[np.linalg.norm(np.cross(b - a, c - a), axis=1) > 1e-6]
        return dict(
            p=np.array(self.p, np.float32).reshape(-1, 3),
            n=np.array(self.n, np.float32).reshape(-1, 3),
            uv=np.array(self.uv, np.float32).reshape(-1, 2),
            c=np.array([(*c, 1.0)[:4] for c in self.c], np.float32).reshape(-1, 4),
            i=i.astype(np.uint32),
        )


class Mason:
    """Stone of two kinds: `rough` is laid in courses, `cut` is one block at a time."""

    def __init__(self, rough, cut, seed):
        self.rough, self.cut = rough, cut
        self.r = np.random.default_rng(seed)

    def tint(self, batch, base, spread=0.12):
        k = 1 + self.r.uniform(-spread, spread) * 0.6
        warm = self.r.uniform(-0.01, 0.015)
        batch.brush = np.asarray(base, float) * k * vec(1 + warm, 1, 1 - 1.5 * warm)
        batch.shift = self.r.uniform(0, 1, 2)

    def panel(self, wall, u, y, d=0.0, holes=(), base=(1, 1, 1), cell=0.42, uneven=0.016, batch=None, before=0.0):
        """Masonry with square holes. It bulges a little, but not at its edges. The courses go on
        from another wall in the same plane when that one is `before` metres long."""
        m = batch or self.rough
        m.brush = np.asarray(base, float)
        lines = []
        for (lo, hi), k in ((u, 0), (y, 2)):
            marks = sorted({lo, hi, *(v for hole in holes for v in hole[k:k + 2] if lo < v < hi)})
            row = [marks[0]]
            for a, b in zip(marks, marks[1:]):
                n = max(1, int(np.ceil((b - a) / cell - 1e-6)))
                row += [a + (b - a) * i / n for i in range(1, n + 1)]
            lines.append(np.array(row))
        us, ys = lines
        inside = lambda a, b: any(h[0] - 1e-6 < a < h[1] + 1e-6 and h[2] - 1e-6 < b < h[3] + 1e-6 for h in holes)
        points = {}
        for i, a in enumerate(us):
            for j, b in enumerate(ys):
                edge = min(a - u[0], u[1] - a, b - y[0], y[1] - b)
                for h in holes:
                    edge = min(edge, hypot(max(h[0] - a, a - h[1], 0), max(h[2] - b, b - h[3], 0)))
                at = wall.at(a, b, d)
                bulge = uneven * float(noise(at / 1.1, 5)[0] + 0.5 * noise(at / 0.45, 6)[0])
                points[i, j] = at + wall.out * bulge * min(1, max(edge, 0) / 0.4)
        first = {}
        # One normal for each corner, from the slope of the bulge, so that light rolls over it.
        for i in range(len(us)):
            for j in range(len(ys)):
                a = points[min(i + 1, len(us) - 1), j] - points[max(i - 1, 0), j]
                b = points[i, min(j + 1, len(ys) - 1)] - points[i, max(j - 1, 0)]
                normal = np.cross(a, b)
                first[i, j] = len(m.p)
                m.p.append(points[i, j])
                m.n.append(unit(normal if normal @ wall.out > 0 else -normal))
                m.uv.append(m.shift + vec(us[i] + before, -ys[j]) / m.tile)
                m.c.append(m.brush)
        for i in range(len(us) - 1):
            for j in range(len(ys) - 1):
                if inside((us[i] + us[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2):
                    continue
                a, b, c, e = first[i, j], first[i + 1, j], first[i + 1, j + 1], first[i, j + 1]
                m.i += [(a, b, c), (a, c, e)]

    def block(self, wall, u, y, d, base=(1, 1, 1), chip=0.02, spread=0.12, batch=None):
        """One worn stone from `d[0]` in the wall out to `d[1]`, its edges broken by `chip`."""
        m = batch or self.cut
        self.tint(m, base, spread)
        chip = min(chip, (u[1] - u[0]) / 3, (y[1] - y[0]) / 3, max(d[1] - d[0], 0.004) * 0.8)
        j = lambda: self.r.uniform(-0.35, 0.35) * chip
        back = [(u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1])]
        side = [wall.at(a, b, d[0]) for a, b in back]
        rim = [wall.at(a, b, d[1] - chip * 0.8) for a, b in back]
        inner = [(u[0] + chip + j(), y[0] + chip + j()), (u[1] - chip + j(), y[0] + chip + j()),
                 (u[1] - chip + j(), y[1] - chip + j()), (u[0] + chip + j(), y[1] - chip + j())]
        lean = self.r.uniform(-0.25, 0.25, 4) * chip
        front = [wall.at(a, b, d[1] + lean[k]) for k, (a, b) in enumerate(inner)]
        m.face(front, wall.out, [(a, -b) for a, b in inner])
        way = [-wall.up, wall.along, wall.up, -wall.along]
        for k in range(4):
            n = (k + 1) % 4
            run = [(back[k][0] + back[k][1], 0), (back[n][0] + back[n][1], 0)]
            m.face([rim[k], rim[n], front[n], front[k]], way[k] + wall.out, run + [(run[1][0], -chip), (run[0][0], -chip)])
            deep = d[1] - d[0]
            m.face([side[k], side[n], rim[n], rim[k]], way[k], run + [(run[1][0], -deep), (run[0][0], -deep)])

    def row(self, wall, u, y, d, long=(0.45, 0.95), base=(1, 1, 1), reach=0.03, missing=0.0, chip=0.03):
        """Stones side by side along a ledge. No two stand out equally far."""
        a = u[0]
        while a < u[1] - 1e-3:
            b = a + self.r.uniform(*long)
            if u[1] - b < long[0] * 0.6:
                b = u[1]
            if self.r.random() >= missing:
                out = d[1] + self.r.uniform(-reach, reach)
                top = y[1] + self.r.uniform(-0.4, 0.2) * reach
                self.block(wall, (a + 0.004, b - 0.004), (y[0], top), (d[0], out), base, chip)
            a = b

    def slope(self, wall, u, y, d, base=(1, 1, 1), long=(0.4, 0.85)):
        """A worn set-off: stones that lean from `d[1]` at the foot back to `d[0]` at the head."""
        a, m = u[0], self.cut
        while a < u[1] - 1e-3:
            b = a + self.r.uniform(*long)
            if u[1] - b < long[0] * 0.6:
                b = u[1]
            self.tint(m, base, 0.14)
            lip = self.r.uniform(0.0, 0.05)
            rise = self.r.uniform(-0.03, 0.03)
            low, top = (y[0] - 0.05, d[1] + lip), (y[1] + rise, d[0])
            mid = (y[0] + 0.04, d[1] + lip)
            a1, b1 = a + 0.003, b - 0.003
            run = hypot(top[0] - mid[0], mid[1] - top[1])
            m.face([wall.at(a1, *mid), wall.at(b1, *mid), wall.at(b1, *top), wall.at(a1, *top)],
                   wall.up * (mid[1] - top[1]) + wall.out * (top[0] - mid[0]),
                   [(a1, 0), (b1, 0), (b1, -run), (a1, -run)])
            m.flat(wall, [(a1, low[0]), (b1, low[0]), (b1, mid[0]), (a1, mid[0])], mid[1])
            m.face([wall.at(a1, low[0], d[1] - 0.05), wall.at(b1, low[0], d[1] - 0.05), wall.at(b1, *low), wall.at(a1, *low)],
                   -wall.up, [(a1, 0), (b1, 0), (b1, 0.1), (a1, 0.1)])
            for x, way in ((a1, -1), (b1, 1)):
                m.face([wall.at(x, *low), wall.at(x, *mid), wall.at(x, *top), wall.at(x, low[0], d[0])],
                       wall.along * way, [(0, 0), (0, -0.1), (0.4, -run), (0.4, 0)])
            a = b

    def lime(self, m, wall, u, y, d, holds, cell=0.3):
        """A thin coat before the wall. `holds` says from 0 to 1 how much of it is left at a point."""
        us, ys = (np.linspace(a, b, max(2, round((b - a) / cell)) + 1) for a, b in (u, y))
        first = len(m.p)
        for a in us:
            for b in ys:
                m.p.append(wall.at(a, b, d))
                m.n.append(wall.out)
                m.uv.append(m.shift + vec(a, -b) / m.tile)
                m.c.append((*m.brush, float(np.clip(holds(a, b), 0, 1))))
        n = len(ys)
        for i in range(len(us) - 1):
            for j in range(n - 1):
                k = first + i * n + j
                if max(m.c[v][3] for v in (k, k + 1, k + n, k + n + 1)) > 0:
                    m.i += [(k, k + n, k + n + 1), (k, k + n + 1, k + 1)]

    def quoins(self, left, right, y, d=(0.0, 0.0), base=(1, 1, 1), reach=(0.24, 0.55)):
        """The corner where the end of one wall meets the start of the next, bonded in long and
        short. The two walls keep their own planes, `d` out from the lines of the plan."""
        m, r = self.cut, self.r
        lo, long = y[0], r.random() < 0.5
        turn = np.cross(left.along, right.along) @ UP
        while lo < y[1] - 0.05:
            hi = min(lo + r.uniform(0.19, 0.33), y[1])
            if y[1] - hi < 0.12:
                hi = y[1]
            a = r.uniform(0.6, 1.0) * reach[1] if long else r.uniform(0.7, 1.4) * reach[0]
            b = r.uniform(0.7, 1.4) * reach[0] if long else r.uniform(0.6, 1.0) * reach[1]
            out = r.uniform(0.004, 0.03)
            self.tint(m, base, 0.07)
            corner = right.at(0, 0, 0)
            # Where the two faces meet, each moved out by its own share.
            e = [d[0] + out, d[1] + out]
            c = float(left.out @ right.out)
            s = np.linalg.solve([[1, c], [c, 1]], e)
            nose = corner + left.out * s[0] + right.out * s[1]
            wear = r.uniform(0.012, 0.04)
            tail = corner - left.along * a + left.out * e[0]
            head = corner + right.along * b + right.out * e[1]
            n1, n2 = nose - left.along * wear, nose + right.along * wear
            ring = [tail - left.out * (out + 0.03), tail, n1, n2, head, head - right.out * (out + 0.03)]
            ways = [-left.along, left.out, unit(left.out + right.out), right.out, right.along]
            run = 0.0
            for k in range(5):
                p, q = ring[k], ring[k + 1]
                w = float(np.linalg.norm(q - p))
                m.face([p + UP * (lo + 0.005), q + UP * (lo + 0.005), q + UP * (hi - 0.005), p + UP * (hi - 0.005)],
                       ways[k], [(run, -lo), (run + w, -lo), (run + w, -hi), (run, -hi)])
                run += w
            for h, way in ((hi - 0.005, UP), (lo + 0.005, -UP)):
                m.face([q + UP * h for q in ring], way, [(q[0], q[2]) for q in ring])
            lo, long = hi, r.random() < 0.5

    def arch(self, wall, middle, half, spring, rise, ring, d, n, base=(1, 1, 1), uneven=0.03, chip=0.015):
        """Voussoirs over an opening. A flat arch has a small `rise`; `rise` = `half` is round."""
        r = self.r
        radius = (half * half + rise * rise) / (2 * rise)
        centre = spring + rise - radius
        wide = np.arcsin(min(1, half / radius)) if rise <= half else pi / 2
        cuts = np.linspace(-wide, wide, n + 1)
        cuts[1:-1] += r.uniform(-0.12, 0.12, n - 1) * (cuts[1] - cuts[0])
        m = self.cut
        for a, b in zip(cuts, cuts[1:]):
            self.tint(m, base, 0.13)
            out = d[1] + r.uniform(-uneven, uneven)
            far = radius + ring * r.uniform(0.86, 1.12)
            gap = 0.006 / radius
            q = [(middle + k * sin(t), centre + k * cos(t)) for k, t in
                 ((radius, a + gap), (radius, b - gap), (far, b - gap), (far, a + gap))]
            m.flat(wall, q, out)
            for k in range(4):
                p, e = q[k], q[(k + 1) % 4]
                way = wall.along * (e[1] - p[1]) - wall.up * (e[0] - p[0])
                m.face([wall.at(*p, d[0]), wall.at(*e, d[0]), wall.at(*e, out), wall.at(*p, out)], way,
                       [(0, 0), (hypot(e[0] - p[0], e[1] - p[1]), 0), (hypot(e[0] - p[0], e[1] - p[1]), -0.3), (0, -0.3)])
        curve = [(middle + radius * sin(t), centre + radius * cos(t)) for t in np.linspace(-wide, wide, 2 * n + 1)]
        return curve

    def spandrel(self, wall, curve, top, d=0.0, base=(1, 1, 1)):
        """The masonry between an arch and the level line over its hole."""
        m = self.rough
        m.brush = np.asarray(base, float)
        for (a, y0), (b, y1) in zip(curve, curve[1:]):
            m.flat(wall, [(a, y0), (b, y1), (b, top), (a, top)], d)

    def reveal(self, wall, u, y, d, base=(1, 1, 1), sides="lrtb", batch=None, back=None):
        """The four sides of a square hole from the face at `d[1]` in to `d[0]`. `back` closes it."""
        m = batch or self.rough
        m.brush = np.asarray(base, float)
        (a, b), (lo, hi), (i, o) = u, y, d
        deep = o - i
        rows = max(1, round((hi - lo) / 0.6))
        for k in range(rows):
            p, q = lo + (hi - lo) * k / rows, lo + (hi - lo) * (k + 1) / rows
            for x, way, on in ((a, 1, "l"), (b, -1, "r")):
                if on in sides:
                    m.face([wall.at(x, p, i), wall.at(x, p, o), wall.at(x, q, o), wall.at(x, q, i)],
                           wall.along * way, [(0, -p), (deep, -p), (deep, -q), (0, -q)])
        for v, way, on in ((lo, 1, "b"), (hi, -1, "t")):
            if on in sides:
                m.face([wall.at(a, v, i), wall.at(b, v, i), wall.at(b, v, o), wall.at(a, v, o)],
                       wall.up * way, [(a, 0), (b, 0), (b, deep), (a, deep)])
        if back is not None:
            m.brush = np.asarray(back, float)
            m.flat(wall, [(a, lo), (b, lo), (b, hi), (a, hi)], i)


class Carpenter:
    def __init__(self, wood, seed):
        self.wood = wood
        self.r = np.random.default_rng(seed)

    def beam(self, a, b, wide, high, base=(1, 1, 1), up=UP, chip=0.012, batch=None, spread=0.16):
        """A squared length of oak from one end to the other. `wide` lies across `up`."""
        m = batch or self.wood
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis = unit(b - a)
        across = np.cross(axis, up)
        if np.linalg.norm(across) < 1e-3:
            across = np.cross(axis, vec(0, 0, 1))
        across = unit(across)
        over = np.cross(across, axis)
        m.brush = np.asarray(base, float) * (1 + self.r.uniform(-spread, spread))
        m.shift = self.r.uniform(0, 1, 2)
        long = float(np.linalg.norm(b - a))
        w, h, c = wide / 2, high / 2, min(chip, wide / 5, high / 5)
        ring = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)]
        run = 0.0
        for k in range(8):
            p, q = ring[k], ring[(k + 1) % 8]
            side = hypot(q[0] - p[0], q[1] - p[1])
            way = across * (p[1] - q[1]) * -1 + over * (p[0] - q[0]) * 1
            mid = across * (p[0] + q[0]) / 2 + over * (p[1] + q[1]) / 2
            if way @ mid < 0:
                way = -way
            at = lambda e, s: e + across * s[0] + over * s[1]
            m.face([at(a, p), at(a, q), at(b, q), at(b, p)], way, [(run, 0), (run + side, 0), (run + side, -long), (run, -long)])
            run += side
        for e, way in ((a, -axis), (b, axis)):
            m.face([e + across * s[0] + over * s[1] for s in ring], way, [(0.02 * s[0], 0.02 * s[1]) for s in ring])

    def round(self, a, b, r0, r1=None, n=8, base=(1, 1, 1), batch=None, ends=True):
        """A pole, a hoop or a rope between two points."""
        m = batch or self.wood
        a, b = np.asarray(a, float), np.asarray(b, float)
        r1 = r0 if r1 is None else r1
        axis = unit(b - a)
        x = unit(np.cross(axis, vec(0.31, 0.2, 0.93) if abs(axis[1]) > 0.9 else UP))
        y = np.cross(axis, x)
        long = float(np.linalg.norm(b - a))
        m.brush = np.asarray(base, float) * (1 + self.r.uniform(-0.1, 0.1))
        way = [x * cos(2 * pi * k / n) + y * sin(2 * pi * k / n) for k in range(n + 1)]
        first = len(m.p)
        for k in range(n + 1):
            for e, rr, v in ((a, r0, 0), (b, r1, -long)):
                m.p.append(e + way[k] * rr)
                m.n.append(way[k])
                m.uv.append(m.shift + vec(2 * pi * r0 * k / n, v) / m.tile)
                m.c.append(m.brush)
        for k in range(n):
            q = first + 2 * k
            m.i += [(q, q + 2, q + 1), (q + 1, q + 2, q + 3)]
        if ends:
            for e, rr, s in ((a, r0, -1), (b, r1, 1)):
                m.face([e + way[k] * rr for k in range(n)], axis * s, [(0.02 * cos(k), 0.02 * sin(k)) for k in range(n)])


def chain(smith, iron, a, b, link=0.13, bar=0.016, base=(1, 1, 1)):
    """Links from one point to another, every other one turned."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    axis = unit(b - a)
    x = unit(np.cross(axis, vec(0.2, 0.1, 1)))
    y = np.cross(axis, x)
    n = max(1, floor(np.linalg.norm(b - a) / (link * 0.78)))
    for k in range(n):
        mid = a + (b - a) * (k + 0.5) / n
        side = (x if k % 2 else y) * link * 0.27
        half = axis * link * 0.5
        ring = [mid - half, mid - half * 0.55 + side, mid + half * 0.55 + side,
                mid + half, mid + half * 0.55 - side, mid - half * 0.55 - side]
        for p, q in zip(ring, ring[1:] + ring[:1]):
            smith.round(p, q, bar, n=4, base=base, batch=iron, ends=False)


def broken(plaster, wall, u, y, d, keep, seed, cell=0.14, base=(1, 1, 1)):
    """What is left of a coat of plaster: `keep` says how much holds at a point, and the coat
    ends where that and some noise fall below nothing."""
    m = plaster
    m.brush = np.asarray(base, float)
    nu, ny = (max(2, round((b - a) / cell)) for a, b in (u, y))
    us, ys = np.linspace(*u, nu + 1), np.linspace(*y, ny + 1)
    grid = np.array([[(a, b) for b in ys] for a in us])
    at = np.array([wall.at(a, b, 0) for a, b in grid.reshape(-1, 2)])
    value = noise(at / 0.9, seed) * 0.6 + noise(at / 0.33, seed + 1) * 0.4 + noise(at / 0.13, seed + 2) * 0.2
    value = value.reshape(nu + 1, ny + 1) + np.array([[keep(a, b) for b in ys] for a in us])
    for i in range(nu):
        for j in range(ny):
            ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            out = []
            for k in range(4):
                p, q = ring[k], ring[(k + 1) % 4]
                a, b = value[p], value[q]
                if a > 0:
                    out.append(grid[p])
                if (a > 0) != (b > 0):
                    out.append(grid[p] + (grid[q] - grid[p]) * a / (a - b))
            if len(out) < 3:
                continue
            m.flat(wall, out, d)
            # The broken edge has a thickness of its own.
            for p, q in zip(out, out[1:] + out[:1]):
                on = [abs(p[k] - q[k]) < 1e-9 and min(abs(line - p[k]) for line in lines) < 1e-9
                      for k, lines in ((0, us), (1, ys))]
                if any(on):
                    continue
                way = wall.along * (q[1] - p[1]) - wall.up * (q[0] - p[0])
                m.face([wall.at(*p, d - 0.022), wall.at(*q, d - 0.022), wall.at(*q, d), wall.at(*p, d)], way,
                       [(0, 0), (0.1, 0), (0.1, 0.02), (0, 0.02)])
