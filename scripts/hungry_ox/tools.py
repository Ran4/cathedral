"""The tools of the Hungry Ox. They are those of the Wickmarket, in the frame of this house.

Metres, Y up. `HOUSE` stands at the first corner of the plan: X runs along the front with the painted ox, from 0
to 20, and Z into the house, from 0 to 28. Y is 0 on its floor.
"""
import sys
from contextlib import contextmanager
from math import ceil, cos, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "wickmarket"))
sys.dont_write_bytecode = True
from works import BLACK, BOARD, GREY, HEMP, HONEY, IRON, OAK, STONE, TALLOW, UP, WAX, Frame, Works, noise, unit, vec  # noqa: E402, F401

# The first corner of named_hungry_ox in ombreval_buildings.json, and how the house is turned.
CORNER = (-248.68212737938467, -351.6751683458078)
HOUSE = Frame(0, 0, 5.0)
WIDE, DEEP = 20.0, 28.0

# Eighty years of smoke. The plaster is the colour of a kipper, and the oak nearly black under the boards.
LIME = vec(0.86, 0.66, 0.42)
SMOKED = vec(0.33, 0.25, 0.175)
TIMBER = vec(0.44, 0.34, 0.24)
WORN = vec(0.62, 0.43, 0.27)
FLAG = vec(0.30, 0.27, 0.23)
CLAY = vec(0.30, 0.13, 0.055)
PEWTER = vec(0.20, 0.20, 0.19)
# What a tallow flame gives, in lumens. The camera is set for the street at noon.
CANDLE = 62_000


class Inn(Works):
    TILES = dict(Works.TILES, clay=1.0, straw=1.0, apron=Works.TILES["stone"], flame=1.0, blaze=1.0)

    def __init__(self, seed):
        super().__init__(seed)
        # Where somebody can sit: x and z, and the way they look.
        self.seats = []
        # The fires that move in the game: where, half their width, and how high.
        self.fires = []

    def jug(self, f, r=0.09, high=0.24, base=CLAY, handle=True, n=9):
        """A jug of glazed clay with a wide belly and a lip."""
        m = self.clay
        self.tint(m, base, 0.12)
        self.lathe(m, f, [(r * 0.62, 0), (r * 0.98, high * 0.28), (r, high * 0.48), (r * 0.66, high * 0.80), (r * 0.72, high), (r * 0.62, high * 0.985), (r * 0.56, high * 0.80), (0, high * 0.62)], n)
        if handle:
            old = None
            for k in range(6):
                a = -pi / 2 + pi * k / 5
                p = f.at(r * 0.80 + r * 0.62 * cos(a), high * 0.62 + high * 0.24 * sin(a), 0)
                if old is not None:
                    self.pole(old, p, r * 0.11, base, m, 4, 1.0, ends=False)
                old = p

    def mug(self, f, r=0.042, high=0.11, base=PEWTER):
        self.tint(self.clay, base, 0.15)
        self.lathe(self.clay, f, [(r * 0.9, 0), (r, high * 0.1), (r * 0.94, high), (r * 0.82, high), (r * 0.8, high * 0.75), (0, high * 0.75)], 8)

    def bowl(self, f, r=0.11, high=0.06, base=CLAY * 0.9, full=None):
        self.tint(self.clay, base, 0.12)
        self.lathe(self.clay, f, [(r * 0.45, 0), (r * 0.9, high * 0.6), (r, high), (r * 0.92, high), (r * 0.75, high * 0.55), (0, high * 0.45)], 9)
        if full is not None:
            self.tint(self.clay, full, 0.05)
            self.lathe(self.clay, f, [(r * 0.85, high * 0.78), (0, high * 0.80)], 9)

    def coil(self, f, r, turns=4, thick=0.028, base=HEMP):
        """A line laid up in rings."""
        for k in range(turns):
            rr, y = r * (1 - 0.10 * (k % 3)), thick * 1.6 * k
            ring = [f.at(rr * cos(pi * j / 6), y, rr * sin(pi * j / 6)) for j in range(13)]
            for a, b in zip(ring, ring[1:]):
                self.pole(a, b, thick, base, self.rope_batch, 4, 1.0, ends=False, spread=0.05)

    def ribbons(self, m, f, wide, high, rows, turns, tone, bend=0.0):
        """A flame: upright ribbons that cross. Each has a bright spine and gives out towards its edges and its tip,
        for these are drawn on top of what is behind them (`src/city/hungry_ox/fire.rs` has the fire like this)."""
        for t in turns:
            a = vec(cos(t), 0, sin(t))
            old = None
            for k in range(rows + 1):
                u = k / rows
                c = vec(0, high * u, 0) + a * bend * high * u * u
                half = a * wide * (1 - u * u) ** 0.8 * (0.62 + 0.38 * sin(pi * min(1.0, u * 1.7)))
                new = [f.at(*(c - half)), f.at(*c), f.at(*(c + half))], tone(u)
                if old:
                    for j in (0, 1):
                        first = len(m.p)
                        for (row, light), s in ((old, j), (old, j + 1), (new, j + 1), (new, j)):
                            m.p.append(row[s])
                            m.n.append(f.z)
                            m.uv.append(np.zeros(2))
                            m.c.append(light if s == 1 else vec(0, 0, 0))
                        m.i += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
                old = new

    @contextmanager
    def undone(self):
        """What is drawn in here is taken away again. It has asked for its random numbers, so when a thing gets another
        form all that comes after it stays as it was."""
        was = {name: (len(m.p), len(m.i), m.brush, m.shift) for name, m in self.batches.items()}
        yield
        for name, (corner, face, brush, shift) in was.items():
            m = self.batches[name]
            for them in (m.p, m.n, m.uv, m.c):
                del them[corner:]
            del m.i[face:]
            m.brush, m.shift = brush, shift

    def knee(self, a, b, base, wide=0.17, high=0.2, bow=0.16, up=UP, parts=3):
        """A strut that grew crooked, in one piece. Its ends go into the post and into what it bears, so they do not
        show. Below, where one sees it from, its edges are broken."""
        m = self.oak
        with self.undone():
            super().knee(a, b, base, wide, high, bow, up, parts)
            brush, shift = m.brush, m.shift
        a, b = np.asarray(a, float), np.asarray(b, float)
        way = b - a
        across = unit(np.cross(way, UP))
        side = unit(np.cross(across, way))
        n = parts + 1
        ts = np.linspace(0, 1, n + 1)
        along = [unit(way - side * bow * 4 * (1 - 2 * t)) for t in ts]
        middle = [a + way * t - side * bow * 4 * t * (1 - t) for t in ts]
        middle[0], middle[-1] = middle[0] - along[0] * high * 0.55, middle[-1] + along[-1] * high * 0.55
        run = np.concatenate([[0], np.cumsum([np.linalg.norm(q - p) for p, q in zip(middle, middle[1:])])])
        w, h, c = wide / 2, high / 2, 0.018
        ring = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h), (-w, h), (-w, -h + c)]
        ways = [(0, -1), (0.7, -0.7), (1, 0), (0, 1), (-1, 0), (-0.7, -0.7)]
        at = lambda e, k: middle[k] + across * e[0] + np.cross(across, along[k]) * e[1]
        old = m.brush, m.shift
        m.brush, m.shift = brush, shift
        edge = 0.0
        for j, (x, y) in enumerate(ways):
            p, q = ring[j], ring[(j + 1) % len(ring)]
            broad = float(np.hypot(q[0] - p[0], q[1] - p[1]))
            for k in range(n):
                s, t = (across * x + np.cross(across, along[e]) * y for e in (k, k + 1))
                m.face([at(p, k), at(q, k), at(q, k + 1), at(p, k + 1)], s + t, [(edge, -run[k]), (edge + broad, -run[k]), (edge + broad, -run[k + 1]), (edge, -run[k + 1])], [s, s, t, t])
            edge += broad
        m.brush, m.shift = old

    def fire(self, f, wide, deep, high=0.16, n=26):
        """The embers of the Wickmarket, each red at its foot and grey with ash on its head. They have no flames of
        their own, for `blaze` has those."""
        m = self.glow
        corner, face = len(m.p), len(m.i)
        super().fire(f, wide, deep, high, n)
        whole = {}
        for k in range(corner, len(m.p)):
            whole.setdefault(id(m.c[k]), []).append(k)
        flames = [k for them in whole.values() for k in them if tuple(m.c[k]) == (1.0, 0.75, 0.45)]
        if flames:
            m.i[face:] = [t for t in m.i[face:] if t[0] < flames[0]]
            for them in (m.p, m.n, m.uv, m.c):
                del them[flames[0]:]
        for them in whole.values():
            if them[0] >= len(m.p):
                continue
            up = np.array([(m.p[k] - f.o) @ f.y for k in them])
            up = (up - up.min()) / max(up.max() - up.min(), 1e-6)
            hot = m.c[them[0]][1]
            for k, t in zip(them, up):
                # At the foot, where the air comes in, and then less and less.
                m.c[k] = vec(0.75, 0.20, 0.06) * hot * (1 - t) ** 2 + vec(0.16, 0.035, 0.008) * hot * 4 * t * (1 - t) + vec(0.020, 0.014, 0.022) * t

    def flame(self, f, high=0.055):
        self.ribbons(self.batches["flame"], f.on(0, -0.004, 0), 0.013, high * 1.25, 4, (0.3, 0.3 + pi / 2), lambda u: vec(2.4, 0.55 + 0.95 * (1 - u), 0.10 + 0.32 * (1 - u) ** 2) * (1 - u**3) * 0.9)
        self.light(f.at(0, high * 0.45, 0), 0.012, CANDLE, True)

    def blaze(self, at, wide, high, t=1.7):
        """A fire on its logs as it is at one moment. `blaze` in src/city/hungry_ox/fire.rs is the same, line by line."""
        m, rows, count = self.batches["blaze"], 10, max(5, round(wide * 26))
        lines = ((-1.0, 0.0), (-0.5, 0.42), (0.0, 1.0), (0.5, 0.42), (1.0, 0.0))
        side = lambda a: vec(cos(a), 0, -sin(a))
        smooth = lambda t: min(1.0, max(0.0, t)) ** 2 * (3 - 2 * min(1.0, max(0.0, t)))

        def ribbon(root, across, lean, tall, broad, strong, phase):
            first = len(m.p)
            for row in range(rows + 1):
                u = row / rows
                sway = 0.10 * u * sin(phase * 1.3 - u * 4.6) + 0.07 * u * u * sin(phase * 2.2 - u * 8.0)
                middle = root + UP * tall * u + lean * u * u + across * sway * tall
                half = broad * (0.60 + 0.50 * smooth(u / 0.35)) * (1 - u) ** 0.80
                much = smooth(u / 0.18) * (1 - u**3) * strong
                hue = vec(2.5, 0.16 + 1.15 * (1 - u) ** 2, 0.15 * (1 - u) ** 3) * much
                for out, part in lines:
                    m.p.append(middle + across * half * out)
                    m.n.append(UP)
                    m.uv.append(np.zeros(2))
                    cool = part * (0.55 + 0.45 * part)
                    m.c.append(hue * vec(part, cool, cool))
            for row in range(rows):
                for s in range(4):
                    a = first + row * 5 + s
                    m.i += [(a, a + 1, a + 6), (a, a + 6, a + 5)]

        broadest = 0.115 * high / 0.6 + 0.03
        for i in range(count):
            own = i * 2.4
            phase = t * (6.3 + 0.9 * sin(own)) + own * 3.1
            part, broad, strong = (0.62, 1.15, 0.40) if i % 3 == 1 else (1.0, 0.62, 0.80)
            along = 2 * (i + 0.5) / count - 1 + 0.10 * sin(own * 5.1)
            grown = 0.94 + 0.24 * sin(own * 7.7)
            leap = 0.78 + 0.12 * sin(phase) + 0.09 * sin(phase * 2.3 + own)
            tall = high * part * (1 - 0.50 * min(1.0, abs(along)) ** 1.6) * grown * leap
            root = at + vec(along * wide, 0, 0.16 * wide * sin(own * 1.7))
            lean = side(own) * 0.20 * tall * sin(phase * 0.6)
            for turn in (own, own + pi / 2):
                ribbon(root, side(turn), lean, tall, broadest * broad, strong, phase)
        for i in range(ceil(count / 3)):
            own = i * 3.7 + 1.0
            way = t * (3.6 + 0.8 * sin(own)) + own * 2.3
            gone = 0.5 - 0.5 * cos(way)
            root = at + vec(0.55 * wide * sin(own * 2.9), high * (0.46 + 0.34 * gone), 0)
            for turn in (own, own + pi / 2):
                ribbon(root, side(turn), vec(0, 0, 0), high * 0.24 * (1 - 0.45 * gone), broadest * 0.42 * (1 - 0.5 * gone), 0.50 * max(0.0, sin(way)), t * 7.0 + own)

    def dip(self, f, high=0.10, r=0.016, lit=True):
        """A tallow dip in its dish, in a pool of its own fat."""
        self.bowl(f, 0.075, 0.022, IRON * 0.12)
        self.candle(f.on(0, 0.012, 0), r, high, lit=lit, base=TALLOW * 1.1, n=7)

    def stool(self, f, high=0.46, r=0.17):
        self.tint(self.oak, WORN * 0.8, 0.12)
        self.lathe(self.oak, f, [(0.0, high - 0.045), (r * 0.97, high - 0.045), (r, high - 0.02), (r * 0.97, high), (0, high)], 12)
        for k in range(3):
            a = 2 * pi * k / 3 + 0.4
            self.pole(f.at(r * 1.18 * cos(a), 0, r * 1.18 * sin(a)), f.at(r * 0.55 * cos(a), high - 0.03, r * 0.55 * sin(a)), 0.02, WORN * 0.6, n=6, thin=0.9, ends=False)
        self.drum(f, r, (0, high))
        self.seats.append(f.at(0, high, 0))

    def bench(self, f, long, high=0.46, deep=0.27):
        self.board(f, (-long / 2, long / 2), (-deep / 2, deep / 2), high)
        for x in (-long / 2 + 0.28, long / 2 - 0.28):
            for z in (-1, 1):
                self.beam(f.at(x, 0, z * deep * 0.62), f.at(x, high - 0.05, z * deep * 0.25), 0.06, 0.05, WORN * 0.55, up=f.x, chip=0.006, ends=False)
        self.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))
        n = int(long / 0.55)
        self.seats += [f.at((k + 0.5) * long / n - long / 2, high, 0) for k in range(n)]

    def board(self, f, x, z, high, thick=0.05, planks=1, base=WORN):
        """A top of planks, scarred, with worn edges and gaps between them."""
        for k in range(planks):
            a, b = (z[0] + (z[1] - z[0]) * (k + e) / planks for e in (0, 1))
            self.beam(f.at(x[0] - self.r.uniform(0, 0.015), high - thick / 2, (a + b) / 2), f.at(x[1] + self.r.uniform(0, 0.015), high - thick / 2, (a + b) / 2), b - a - 0.006, thick, base * self.r.uniform(0.86, 1.1), chip=0.012, cut=0.9)

    def long_table(self, f, long, deep=0.82, high=0.76, planks=3):
        """A top on two trestles with a stretcher, as it stands in the middle of the picture."""
        self.board(f, (-long / 2, long / 2), (-deep / 2, deep / 2), high, 0.06, planks)
        n = max(2, round(long / 1.7))
        for k in range(n):
            x = -long / 2 + 0.35 + (long - 0.7) * k / (n - 1)
            for z in (-1, 1):
                self.beam(f.at(x, 0, z * deep * 0.40), f.at(x, high - 0.06, z * deep * 0.24), 0.09, 0.08, WORN * 0.5, up=f.x, chip=0.01, ends=False)
            self.beam(f.at(x, high - 0.10, -deep * 0.42), f.at(x, high - 0.10, deep * 0.42), 0.08, 0.08, WORN * 0.5, chip=0.008)
        self.beam(f.at(-long / 2 + 0.3, 0.2, 0), f.at(long / 2 - 0.3, 0.2, 0), 0.07, 0.09, WORN * 0.45, chip=0.008)
        self.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))

    def flags(self, f, x, z, y=0.0, size=0.62, base=FLAG, wet=()):
        """A floor of worn stones. `wet` are places (x, z, radius) where people bring in the rain."""
        m, r = self.stone, self.r
        rows = max(1, round((z[1] - z[0]) / size))
        for j in range(rows):
            z0, z1 = (z[0] + (z[1] - z[0]) * (j + e) / rows for e in (0, 1))
            cuts = [x[0]]
            while cuts[-1] < x[1] - 0.3:
                cuts.append(min(x[1], cuts[-1] + size * r.uniform(0.7, 1.7)))
            cuts[-1] = x[1]
            for a, b in zip(cuts, cuts[1:]):
                low = y - r.uniform(0.0, 0.012)
                g = 0.011
                self.tint(m, base * (0.62 if any((((a + b) / 2 - p) ** 2 + ((z0 + z1) / 2 - q) ** 2) ** 0.5 < s for p, q, s in wet) else 1.0), 0.22)
                m.shift = r.uniform(0, 1, 2)
                q = [(a + g, z0 + g), (b - g, z0 + g), (b - g, z1 - g), (a + g, z1 - g)]
                i = [(a + g + 0.03, z0 + g + 0.03), (b - g - 0.03, z0 + g + 0.03), (b - g - 0.03, z1 - g - 0.03), (a + g + 0.03, z1 - g - 0.03)]
                m.face([f.at(u, low, v) for u, v in i], UP, i)
                for k in range(4):
                    n = (k + 1) % 4
                    way = f.way((q[k][0] + q[n][0]) / 2 - (a + b) / 2, 0.12, (q[k][1] + q[n][1]) / 2 - (z0 + z1) / 2)
                    m.face([f.at(q[k][0], low - 0.012, q[k][1]), f.at(q[n][0], low - 0.012, q[n][1]), f.at(i[n][0], low, i[n][1]), f.at(i[k][0], low, i[k][1])], UP + 0.4 * unit(way), [q[k], q[n], i[n], i[k]])
        # The joints are black. That needs no light in many corners, so it is not of stone.
        m = self.clay
        self.tint(m, base * 0.1, 0.02)
        m.face([f.at(u, y - 0.024, v) for u, v in ((x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1]))], UP, [(0, 0), (1, 0), (1, 1), (0, 1)])

    def rushes(self, f, x, z, count, y=0.004):
        """Rushes strewn on the floor, trodden into heaps along the benches."""
        r, m = self.r, self.straw
        for _ in range(count):
            u, v, a, long = r.uniform(*x), r.uniform(*z), r.uniform(0, pi), r.uniform(0.18, 0.55)
            m.brush = vec(0.34, 0.26, 0.15) * r.uniform(0.25, 1.1)
            d, w, h = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * r.uniform(0.0025, 0.005), r.uniform(0.003, 0.03)
            c = vec(u, y + h, v)
            tip = r.uniform(-0.012, 0.02)
            m.face([f.at(*q) for q in (c - d - w, c - d + w, c + d + UP * tip)], UP, [(0, 0)] * 3)
