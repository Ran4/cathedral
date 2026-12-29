"""The tools that the masons' yard is built with. Plain numpy: no Blender and no pictures here.

Metres, Y up. A piece is made in a `Frame` of its own and lands in the plan of the city, counted
from the corner of the workshop. A face knows which way it looks and turns itself.
"""
from math import ceil, cos, hypot, pi, radians, sin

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


class Frame:
    """A place with three axes. `turn` is about Y, in degrees, as in the game."""

    def __init__(self, x=0.0, z=0.0, turn=0.0, y=0.0):
        a = radians(turn)
        self.o = vec(x, y, z)
        self.x, self.y, self.z = vec(cos(a), 0, -sin(a)), UP, vec(sin(a), 0, cos(a))

    def at(self, x, y, z):
        return self.o + self.x * x + self.y * y + self.z * z

    def way(self, x, y, z):
        return self.x * x + self.y * y + self.z * z

    def on(self, x=0.0, y=0.0, z=0.0, turn=0.0, pitch=0.0, roll=0.0):
        """A frame in this one: moved, turned about Y, then tipped about its own X and Z."""
        f = Frame()
        f.o = self.at(x, y, z)
        a, b, c = radians(turn), radians(pitch), radians(roll)
        x1, z1 = self.x * cos(a) - self.z * sin(a), self.x * sin(a) + self.z * cos(a)
        y2, z2 = self.y * cos(b) + z1 * sin(b), z1 * cos(b) - self.y * sin(b)
        f.x, f.y, f.z = x1 * cos(c) + y2 * sin(c), y2 * cos(c) - x1 * sin(c), z2
        return f


class Batch:
    """The mesh of one material. `tile` is how many metres its picture covers."""

    def __init__(self, tile):
        self.tile = tile
        self.p, self.n, self.uv, self.c, self.i = [], [], [], [], []
        self.brush = vec(1, 1, 1)
        self.shift = np.zeros(2)

    def face(self, points, normal, uv, normals=None, tones=None):
        """A flat piece with three corners or more. It turns the way `normal` points. `tones` makes
        each corner lighter or darker."""
        points = [np.asarray(q, float) for q in points]
        turn = sum((np.cross(a - points[0], b - points[0]) for a, b in zip(points[1:], points[2:])), np.zeros(3))
        if np.linalg.norm(turn) < 1e-7:
            return
        order = range(len(points)) if turn @ normal > 0 else range(len(points) - 1, -1, -1)
        first, normal = len(self.p), unit(np.asarray(normal, float))
        for k in order:
            self.p.append(points[k])
            self.n.append(normal if normals is None else unit(normals[k]))
            self.uv.append(self.shift + np.asarray(uv[k], float) / self.tile)
            self.c.append(self.brush if tones is None else self.brush * tones[k])
        self.i += [(first, first + k - 1, first + k) for k in range(2, len(points))]

    def quad(self, a, b, c, d, normal=None, normals=None, long=1):
        """Four corners in space. The grain of the picture runs up b-c, or along a-b."""
        a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
        x = unit(b - a)
        flat = [((q - a) @ x, -np.linalg.norm((q - a) - x * ((q - a) @ x))) for q in (a, b, c, d)]
        if long == 0:
            flat = [(v, -u) for u, v in flat]
        self.face([a, b, c, d], np.cross(b - a, d - a) if normal is None else normal, flat, normals)

    def arrays(self):
        p, i = np.array(self.p).reshape(-1, 3), np.array(self.i, int).reshape(-1, 3)
        a, b, c = (p[i[:, k]] for k in range(3))
        i = i[np.linalg.norm(np.cross(b - a, c - a), axis=1) > 1e-7]
        return dict(
            p=np.array(self.p, np.float32).reshape(-1, 3),
            n=np.array(self.n, np.float32).reshape(-1, 3),
            uv=np.array(self.uv, np.float32).reshape(-1, 2),
            c=np.array([(*c, 1.0)[:4] for c in self.c], np.float32).reshape(-1, 4),
            i=i.astype(np.uint32),
        )


class Kit:
    """Everything that is made, by material, with the solids that stop a body."""

    TILES = dict(oak=2.0, stone=1.6, fine=1.6, tile=2.4, rope=0.6, iron=1.0, glow=1.0, cloth=2.0, lime=1.6)

    def __init__(self, seed):
        self.r = np.random.default_rng(seed)
        self.batches = {name: Batch(tile) for name, tile in self.TILES.items()}
        self.solids = []

    def __getattr__(self, name):
        try:
            return self.__dict__["batches"][name]
        except KeyError:
            raise AttributeError(name) from None

    def tint(self, m, base, spread=0.12):
        k = 1 + self.r.uniform(-spread, spread)
        warm = self.r.uniform(-0.02, 0.025)
        m.brush = np.asarray(base, float) * k * vec(1 + warm, 1, 1 - 1.4 * warm)
        m.shift = self.r.uniform(0, 1, 2)

    # What stops a body.

    def solid(self, f, x, z, y):
        """An upright box: from `x[0]` to `x[1]` and so on, in the frame."""
        ring = [f.at(a, 0, b)[[0, 2]] for a, b in ((x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1]))]
        self.solids.append((ring, f.o[1] + y[0], f.o[1] + y[1]))

    def drum(self, f, r, y, n=8):
        ring = [f.at(r * cos(2 * pi * (k + 0.5) / n), 0, r * sin(2 * pi * (k + 0.5) / n))[[0, 2]] for k in range(n)]
        self.solids.append((ring, f.o[1] + y[0], f.o[1] + y[1]))

    # Wood.

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, m=None, spread=0.14, ends=True, cut=0.0):
        """A squared timber from one end to the other. `wide` lies across `up`. With `chip` its
        edges are broken. A long one is cut in lengths of `cut`, so that its shade can change."""
        m = m or self.oak
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis = unit(b - a)
        across = np.cross(axis, up)
        across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(0, 0, 1)))
        over = np.cross(across, axis)
        self.tint(m, base, spread)
        long = float(np.linalg.norm(b - a))
        w, h, c = wide / 2, high / 2, min(chip, wide / 5, high / 5)
        ring = [(-w, -h), (w, -h), (w, h), (-w, h)]
        if c > 0:
            ring = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)]
        steps = np.linspace(0, 1, max(1, ceil(long / cut)) + 1) if cut else (0.0, 1.0)
        run, n = 0.0, len(ring)
        for k in range(n):
            p, q = ring[k], ring[(k + 1) % n]
            side = hypot(q[0] - p[0], q[1] - p[1])
            way = across * (p[0] + q[0]) + over * (p[1] + q[1])
            if c > 0 and k % 2 == 0:
                way = across * round((p[0] + q[0]) / (2 * w)) + over * round((p[1] + q[1]) / (2 * h))
            for s, t in zip(steps, steps[1:]):
                at = lambda e, u: a + (b - a) * u + across * e[0] + over * e[1]
                m.face([at(p, s), at(q, s), at(q, t), at(p, t)], way,
                       [(run, -s * long), (run + side, -s * long), (run + side, -t * long), (run, -t * long)])
            run += side
        if ends:
            old = m.brush
            m.brush = old * 0.8
            for e, way in ((a, -axis), (b, axis)):
                m.face([e + across * x + over * y for x, y in ring], way, [(x, y) for x, y in ring])
            m.brush = old

    def post(self, f, x, z, y, wide, base, lean=0.0, **more):
        """An upright timber."""
        tip = self.r.uniform(-lean, lean, 2)
        self.beam(f.at(x, y[0], z), f.at(x + tip[0], y[1], z + tip[1]), wide, wide, base, up=f.z, **more)

    def pole(self, a, b, r, base, m=None, n=6, thin=0.85, ends=True, spread=0.14, seam=None):
        """A round piece, a little thinner at its far end."""
        m = m or self.oak
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis, long = unit(b - a), float(np.linalg.norm(b - a))
        x = unit(np.cross(axis, UP if abs(axis[1]) < 0.9 else vec(1, 0, 0)))
        z = np.cross(axis, x)
        self.tint(m, base, spread)
        out = [x * cos(2 * pi * k / n) + z * sin(2 * pi * k / n) for k in range(n)]
        far = r * thin
        wide = 2 * pi * r / n
        for k in range(n):
            o, p = out[k], out[(k + 1) % n]
            m.face([a + o * r, a + p * r, b + p * far, b + o * far], o + p,
                   [(k * wide, 0), (k * wide + wide, 0), (k * wide + wide, -long), (k * wide, -long)], [o, p, p, o])
        if ends:
            for e, way, s in ((a, -axis, r), (b, axis, far)):
                m.face([e + o * s for o in out], way, [(o @ x * s, o @ z * s) for o in out])

    def lathe(self, m, f, rings, n=14, uv=1.0):
        """Rings of (radius, height) about the Y of a frame, from the outside in or up."""
        way = [(cos(2 * pi * k / n), sin(2 * pi * k / n)) for k in range(n + 1)]
        run = 0.0
        for (r0, y0), (r1, y1) in zip(rings, rings[1:]):
            step = hypot(r1 - r0, y1 - y0)
            if step < 1e-6:
                continue
            rise = (y1 - y0) / step, -(r1 - r0) / step
            for k in range(n):
                (c0, s0), (c1, s1) = way[k], way[k + 1]
                q = [f.at(r0 * c0, y0, r0 * s0), f.at(r0 * c1, y0, r0 * s1), f.at(r1 * c1, y1, r1 * s1), f.at(r1 * c0, y1, r1 * s0)]
                nn = [f.way(c * rise[0], rise[1], s * rise[0]) for c, s in ((c0, s0), (c1, s1), (c1, s1), (c0, s0))]
                wide = 2 * pi * max(r0, r1) / n * uv
                m.face(q, sum(nn), [(k * wide, -run), (k * wide + wide, -run), (k * wide + wide, -run - step), (k * wide, -run - step)], nn)
            run += step

    def rope(self, points, r=0.018, base=(0.46, 0.39, 0.30), n=5, slack=0.0, parts=8):
        """Hemp from point to point. With `slack` it hangs down that far between two of them."""
        way = [np.asarray(points[0], float)]
        for a, b in zip(points, points[1:]):
            a, b = np.asarray(a, float), np.asarray(b, float)
            for k in range(1, parts + 1 if slack else 2):
                t = k / (parts if slack else 1)
                way.append(a + (b - a) * t - UP * slack * 4 * t * (1 - t))
        for k, (a, b) in enumerate(zip(way, way[1:])):
            self.pole(a, b, r, base, self.rope_batch, n, 1.0, ends=False, spread=0.03)

    @property
    def rope_batch(self):
        return self.batches["rope"]

    def lashing(self, at, axis, r, wide=0.1, base=(0.40, 0.34, 0.27)):
        axis = unit(np.asarray(axis, float))
        self.pole(at - axis * wide / 2, at + axis * wide / 2, r, base, self.rope_batch, 6, 1.0, ends=False, spread=0.1)

    def ladder(self, a, b, wide, base, step=0.31, r=0.032):
        """From the foot to the head. The rungs lie level."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        long = np.linalg.norm(b - a)
        side = unit(np.cross(b - a, UP)) * wide / 2
        for s in (-1, 1):
            self.pole(a + side * s, b + side * s * 0.86, r, base, n=6)
        for k in range(1, int(long / step)):
            p = a + (b - a) * k * step / long
            tight = 1 - 0.14 * k * step / long
            self.pole(p - side * tight * 1.12, p + side * tight * 1.12, 0.019, np.asarray(base) * 0.95, n=5, thin=1.0)

    # Stone.

    def block(self, f, x, y, z, base=(1, 1, 1), chip=0.018, m=None, spread=0.10, worn=0.08, skip=""):
        """A dressed stone with broken edges. Now and then a corner has gone. `skip` leaves out sides
        that nobody can see, by the letters of `plain`."""
        m = m or self.stone
        r = self.r
        self.tint(m, base, spread)
        lo, hi = vec(x[0], y[0], z[0]), vec(x[1], y[1], z[1])
        size = hi - lo
        chip = min(chip, size.min() / 4)
        sign = [(i & 1, i >> 1 & 1, i >> 2) for i in range(8)]
        cut = chip * r.uniform(0.55, 1.6, 8) * np.where(r.random(8) < worn, 3.2, 1.0)
        cut = np.minimum(cut, size.min() / 3)
        jig = r.uniform(-0.35, 0.35, (8, 3)) * chip
        shift = r.uniform(0, 1, 2)
        corner = [lo + size * s + j for s, j in zip(sign, jig)]

        def at(i, axis):
            """Corner i as the face across `axis` has it: drawn in along the other two."""
            p = corner[i].copy()
            for k in range(3):
                if k != axis:
                    p[k] += cut[i] * (1 if sign[i][k] == 0 else -1)
            return p

        def flat(p, axis):
            u, v = [(2, 1), (0, 2), (0, 1)][axis]
            return (p[u], -p[v])

        m.shift = shift
        out = lambda p: f.at(*p)
        gone = {("ldb" "ruf").index(c) for c in skip}
        gone = {(i % 3, i // 3) for i in gone}
        for axis in range(3):
            u, v = [k for k in range(3) if k != axis]
            for end in (0, 1):
                if (axis, end) in gone:
                    continue
                ring = []
                for a, b in ((0, 0), (1, 0), (1, 1), (0, 1)):
                    s = [0, 0, 0]
                    s[axis], s[u], s[v] = end, a, b
                    ring.append(s[0] | s[1] << 1 | s[2] << 2)
                p = [at(i, axis) for i in ring]
                way = [0, 0, 0]
                way[axis] = 1 if end else -1
                m.face([out(q) for q in p], f.way(*way), [flat(q, axis) for q in p])
        for axis in range(3):
            u, v = [k for k in range(3) if k != axis]
            for a in (0, 1):
                for b in (0, 1):
                    if (u, a) in gone or (v, b) in gone:
                        continue
                    ends = []
                    for e in (0, 1):
                        s = [0, 0, 0]
                        s[axis], s[u], s[v] = e, a, b
                        ends.append(s[0] | s[1] << 1 | s[2] << 2)
                    way = [0, 0, 0]
                    way[u], way[v] = (1 if a else -1), (1 if b else -1)
                    p = [at(ends[0], u), at(ends[1], u), at(ends[1], v), at(ends[0], v)]
                    m.face([out(q) for q in p], f.way(*way), [flat(q, u) for q in p])
        for i in range(8):
            if any((k, sign[i][k]) in gone for k in range(3)):
                continue
            p = [at(i, k) for k in range(3)]
            m.face([out(q) for q in p], f.way(*(1 if s else -1 for s in sign[i])), [flat(q, 0) for q in p])

    def plain(self, m, f, x, y, z, base=(1, 1, 1), skip="", spread=0.1, grain=1):
        """A box without broken edges, for what nobody sees well. `skip` leaves out sides."""
        self.tint(m, base, spread)
        c = lambda a, b, d: f.at(x[a], y[b], z[d])
        for name, way, q in (
            ("l", (-1, 0, 0), ((0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 1, 0))), ("r", (1, 0, 0), ((1, 0, 0), (1, 0, 1), (1, 1, 1), (1, 1, 0))),
            ("d", (0, -1, 0), ((0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1))), ("u", (0, 1, 0), ((0, 1, 0), (1, 1, 0), (1, 1, 1), (0, 1, 1))),
            ("b", (0, 0, -1), ((0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0))), ("f", (0, 0, 1), ((0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1))),
        ):
            if name not in skip:
                m.quad(*(c(*k) for k in q), normal=f.way(*way), long=grain)

    def heap(self, m, f, wide, high, base, n=14, rings=5, rough=0.12, seed=1):
        """A mound of lime, chips or sand on the ground."""
        self.tint(m, base, 0.05)
        point = {}
        for i in range(rings + 1):
            t = i / rings
            for k in range(n):
                a = 2 * pi * k / n
                r = (1 - t) * (1 + rough * float(noise([(cos(a) * 1.7, t * 2, sin(a) * 1.7)], seed)[0]))
                y = high * (1 - (1 - t) ** 1.7) * (1 + rough * float(noise([(cos(a) * 2.9, t * 3, sin(a) * 2.9)], seed + 1)[0]))
                point[i, k] = vec(wide[0] * r * cos(a), max(y, 0) - (0.03 if i == 0 else 0), wide[1] * r * sin(a))
        for i in range(rings):
            for k in range(n):
                q = [point[i, k], point[i, (k + 1) % n], point[i + 1, (k + 1) % n], point[i + 1, k]]
                flat = unit(np.cross(q[2] - q[0], q[3] - q[1]))
                flat = flat if flat[1] > 0 else -flat
                nn = [unit(vec(p[0] / wide[0] ** 2, 0.55 / max(wide) + p[1], p[2] / wide[1] ** 2)) + flat for p in q]
                # Trodden in to the ground at its edge, and with runs where it has slid.
                tones = [min(1, 0.62 + 0.55 * max(p[1], 0) / high) * (1 + 0.10 * float(noise([(p[0] * 9, p[1] * 5, p[2] * 9)], seed + 2)[0])) for p in q]
                m.face([f.at(*p) for p in q], f.way(*flat), [(p[0], p[2]) for p in q], [f.way(*v) for v in nn], tones)

    def carved(self, f, size, count, high, holds=lambda u, v: True, deep=0.1, base=(1, 1, 1), m=None):
        """A face cut in relief: `high(u, v)` is its height over the plane z = 0 of the frame, `u` and
        `v` from the middle. Where `holds` says no there is no stone, and the edge goes back `deep`."""
        m = m or self.fine
        self.tint(m, base, 0.03)
        us, vs = (np.linspace(-s / 2, s / 2, n + 1) for s, n in zip(size, count))
        h = np.array([[high(u, v) for v in vs] for u in us])
        du, dv = np.gradient(h, us, vs)
        # Dust lies in what is cut deep.
        dust = 0.42 + 0.58 * np.clip((h - h.min()) / max(np.ptp(h), 1e-6), 0, 1)
        full = np.array([[holds((a + b) / 2, (c + d) / 2) for c, d in zip(vs, vs[1:])] for a, b in zip(us, us[1:])])
        for i in range(count[0]):
            for j in range(count[1]):
                if not full[i, j]:
                    continue
                k = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                m.face([f.at(us[a], vs[b], h[a, b]) for a, b in k], f.z, [(us[a], -vs[b]) for a, b in k],
                       [f.way(-du[a, b], -dv[a, b], 1) for a, b in k], [dust[a, b] for a, b in k])
                for (a, b), step, way in (((0, 1), (0, -1), -f.y), ((1, 2), (1, 0), f.x), ((2, 3), (0, 1), f.y), ((3, 0), (-1, 0), -f.x)):
                    x, y = i + step[0], j + step[1]
                    if 0 <= x < count[0] and 0 <= y < count[1] and full[x, y]:
                        continue
                    p, q = k[a], k[b]
                    ends = [f.at(us[c], vs[d], h[c, d]) for c, d in (p, q)] + [f.at(us[c], vs[d], -deep) for c, d in (q, p)]
                    m.quad(*ends, normal=way)

    def carved_round(self, f, edge, high, rings, spokes, deep, base=(1, 1, 1), m=None):
        """The same on a round piece. `edge(a)` is how far it reaches at an angle, and `high(u, v)` the
        height of its face."""
        m = m or self.fine
        self.tint(m, base, 0.02)
        way = [2 * pi * k / spokes for k in range(spokes + 1)]
        share = np.linspace(0, 1, rings + 1)
        at = [[(edge(a) * t * cos(a), edge(a) * t * sin(a)) for a in way] for t in share]
        h = [[high(u, v) for u, v in ring] for ring in at]
        # Dust lies in what is cut deep.
        low, top = min(map(min, h)), max(map(max, h))
        dust = [[0.40 + 0.60 * (v - low) / (top - low) for v in ring] for ring in h]
        e = 0.004
        slope = lambda u, v: f.way((high(u - e, v) - high(u + e, v)) / (2 * e), (high(u, v - e) - high(u, v + e)) / (2 * e), 1)
        n = [[slope(u, v) for u, v in ring] for ring in at]
        for i in range(rings):
            for k in range(spokes):
                c = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] if i else [(0, 0), (1, k), (1, k + 1)]
                m.face([f.at(*at[a][b], h[a][b]) for a, b in c], f.z, [(at[a][b][0], -at[a][b][1]) for a, b in c], [n[a][b] for a, b in c],
                       [dust[a][b] for a, b in c])
        run = 0.0
        for k in range(spokes):
            p, q = at[rings][k], at[rings][k + 1]
            out, step = f.way(p[0] + q[0], p[1] + q[1], 0), hypot(q[0] - p[0], q[1] - p[1])
            # The picture runs on round the edge. When each piece began it anew the stone had the tread of a tyre.
            ends = [(run, -h[rings][k]), (run + step, -h[rings][k + 1]), (run + step, deep), (run, deep)]
            m.face([f.at(*p, h[rings][k]), f.at(*q, h[rings][k + 1]), f.at(*q, -deep), f.at(*p, -deep)], out, ends)
            run += step
        m.face([f.at(*p, -deep) for p in at[rings][:-1]], -f.z, at[rings][:-1])

    # Things.

    def barrel(self, f, r, high, base=(0.8, 0.72, 0.6), full=None, n=16, solid=True):
        """A tub or a cask with its hoops. `full` is the colour of what is in it, near the brim."""
        self.tint(self.oak, base, 0.1)
        belly = [(r * (0.93 + 0.09 * sin(pi * t)), high * t) for t in np.linspace(0, 1, 6)]
        self.lathe(self.oak, f, belly + [(belly[-1][0] - 0.035, high), (belly[-1][0] - 0.05, high * 0.8), (0.0, high * 0.8)], n)
        for t in (0.13, 0.36, 0.86):
            self.tint(self.iron, (1.6, 1.3, 1.1), 0.1)
            at = r * (0.93 + 0.09 * sin(pi * t)) + 0.006
            self.lathe(self.iron, f, [(at, high * t - 0.02), (at + 0.004, high * t), (at, high * t + 0.02)], n)
        if full is not None:
            self.tint(self.lime, full, 0.03)
            self.lathe(self.lime, f, [(r - 0.045, high * 0.86), (0.0, high * 0.87)], n)
        if solid:
            self.drum(f, r, (0, high))

    def wheel(self, f, r, base, spokes=10, thick=0.07):
        """A cart wheel in the plane z = 0 of a frame."""
        n = 20
        for k in range(n):
            a, b = 2 * pi * k / n, 2 * pi * (k + 1) / n
            p, q = f.at(r * cos(a), r * sin(a), 0), f.at(r * cos(b), r * sin(b), 0)
            self.beam(p, q, 0.10, thick, base, up=f.z, chip=0, spread=0.05, ends=False)
            tyre = 1 + 0.056 / r
            self.beam(p * tyre + f.o * (1 - tyre), q * tyre + f.o * (1 - tyre), 0.014, thick, (1.5, 1.2, 1.0), up=f.z, chip=0, m=self.iron, ends=False)
        for k in range(spokes):
            a = 2 * pi * (k + 0.3) / spokes
            self.beam(f.at(0.08 * cos(a), 0.08 * sin(a), 0), f.at((r - 0.04) * cos(a), (r - 0.04) * sin(a), 0), 0.055, 0.045, base, up=f.z, chip=0, ends=False)
        self.pole(f.at(0, 0, -0.16), f.at(0, 0, 0.16), 0.105, np.asarray(base) * 0.9, n=10, thin=1.0)

    def pulley(self, f, r, base=(0.62, 0.55, 0.47)):
        """A wooden block with its wheel, hanging by the top of a frame. The rope runs in the plane of X."""
        for z in (-0.055, 0.055):
            cheek = [(r * 0.55 * cos(a), -r - 0.05 + (r + 0.05) * sin(a)) for a in np.linspace(0, 2 * pi, 13)[:-1]]
            self.tint(self.oak, base, 0.06)
            for d in (-0.018, 0.018):
                self.oak.face([f.at(x * 1.25, y, z + d) for x, y in cheek], f.z * np.sign(d), cheek)
            for (x0, y0), (x1, y1) in zip(cheek, cheek[1:] + cheek[:1]):
                self.oak.quad(f.at(x0 * 1.25, y0, z - 0.018), f.at(x1 * 1.25, y1, z - 0.018), f.at(x1 * 1.25, y1, z + 0.018), f.at(x0 * 1.25, y0, z + 0.018),
                              normal=f.way(x0 + x1, y0 + y1 + 2 * r + 0.1, 0))
        self.pole(f.at(0, -r - 0.05, -0.036), f.at(0, -r - 0.05, 0.036), r * 0.82, (1.5, 1.3, 1.1), self.iron, 14, 1.0)
        self.pole(f.at(0, -r - 0.05, -0.1), f.at(0, -r - 0.05, 0.1), 0.02, (1.5, 1.3, 1.1), self.iron, 6, 1.0)
        for z in (-0.06, 0.06):
            self.pole(f.at(0, 0.10, 0), f.at(0, -0.03, z), 0.014, (1.4, 1.2, 1.0), self.iron, 5, 1.0)

    def lantern(self, f, size=0.13):
        """A horn lantern that hangs by the top of its frame."""
        s = size / 2
        self.pole(f.at(0, 0, 0), f.at(0, -0.22, 0), 0.008, (1.3, 1.1, 1.0), self.iron, 4, 1.0, ends=False)
        self.lathe(self.iron, f, [(0.0, -0.20), (s * 1.6, -0.29), (0.0, -0.30)], 8)
        self.lathe(self.iron, f, [(0.0, -0.34 - size * 1.7), (s * 1.6, -0.34 - size * 1.7), (0.0, -0.30 - size * 1.7)], 8)
        for k in range(4):
            a = pi / 4 + k * pi / 2
            self.pole(f.at(s * 1.4 * cos(a), -0.30, s * 1.4 * sin(a)), f.at(s * 1.4 * cos(a), -0.32 - size * 1.7, s * 1.4 * sin(a)), 0.009, (1.3, 1.1, 1.0), self.iron, 4, 1.0, ends=False)
        self.tint(self.glow, (1, 1, 1), 0.0)
        self.lathe(self.glow, f, [(s * 1.05, -0.32 - size * 1.65), (s * 1.12, -0.31)], 8)
