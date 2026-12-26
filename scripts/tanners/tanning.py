"""What the tanners make and use: hides that hang, lie and are stretched, bark in sacks and tubs, and a wall that
burned and was mended. Plain numpy: no Blender here. It builds on the kits of the other places.
"""
import sys
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[1:1] = [str(HERE.parent / "drapers")]
import tools  # noqa: E402
from tools import BOARD, HEMP, IRON, OAK, STONE, UP, Drapers, noise, unit, vec, ware  # noqa: E402, F401

# Tints over the picture of the cloth, which is a pale grey: raw and limed hides, and tanned ones.
RAW, LIMED, BUFF = vec(0.56, 0.45, 0.31), vec(0.70, 0.62, 0.48), vec(0.40, 0.275, 0.16)
TANNED, RUST, DARKER, OLD = vec(0.235, 0.125, 0.065), vec(0.215, 0.090, 0.050), vec(0.125, 0.070, 0.042), vec(0.20, 0.135, 0.085)
BROWNS = (TANNED, BUFF, RUST, OLD, DARKER, TANNED)
PALE = (RAW, LIMED, BUFF, RAW)
BARK, SOOT = vec(0.62, 0.36, 0.20), vec(0.085, 0.078, 0.072)
# Half of the breadth of a hide from the neck to the tail, as a share of all of it.
SHAPE = ([0.0, 0.07, 0.15, 0.25, 0.42, 0.60, 0.72, 0.84, 0.93, 1.0], [0.20, 0.25, 0.46, 0.37, 0.40, 0.42, 0.39, 0.50, 0.43, 0.36])


class Tanners(Drapers):
    # The picture of the plaster is large here, so that the same stain is not in bay after bay.
    TILES = dict(Drapers.TILES, plaster=6.7)

    def skin(self, base, spread=0.12):
        self.dye(base, spread)
        self.wool.shift = self.r.uniform(0, 1, 2)
        return int(self.r.integers(1 << 30))

    def outline(self, t, side, seed):
        """How far a hide reaches to one side at a share of its length. No two are cut alike."""
        half = float(np.interp(t, *SHAPE))
        return half * (1 + 0.16 * float(noise([(t * 5.5, side * 3.0, 1.0)], seed)[0])) + 0.012 * float(noise([(t * 26, side * 7.0, 4.0)], seed)[0])

    def hide(self, f, wide, long, base=TANNED, over=0.0, parts=(6, 11), curl=0.05):
        """A hide that hangs by its tail end from f.x at y = 0, or that is thrown `over` a pole there, with so much of
        its length behind it."""
        seed = self.skin(base)
        cols, rows = parts
        grid, uv, tone = [], [], []
        lean = self.r.uniform(-0.05, 0.05)
        for i in range(cols + 1):
            u = 2 * i / cols - 1
            line, flat, shade = [], [], []
            for j in range(rows + 1):
                t = j / rows
                x = u * self.outline(1 - t, np.sign(u), seed) * wide
                run = (t - over) * long
                bend = float(noise([(x * 3.1, t * 2.2, 0.5)], seed + 1)[0])
                fold = sin(x * 11 + 3 * bend)
                y = -abs(run) * (1 - 0.05 * float(noise([(u * 1.3, 4.0, t)], seed + 2)[0])) + (0.03 if over else 0.0) * max(0.0, 1 - abs(run) * 9)
                z = (0.05 if run >= 0 else -0.05) * min(1.0, abs(run) * 14) if over else 0.02
                z += (1.6 * curl * bend + 0.030 * fold) * min(1.0, abs(run) * 4 + 0.15) + 0.06 * abs(u) ** 3 * min(1.0, abs(run) * 2) * (1 if run >= 0 else -1)
                line.append(f.at(x + lean * abs(run), y, z))
                flat.append((x, t * long))
                shade.append((0.80 + 0.20 * fold + 0.20 * bend) * (0.86 + 0.14 * (1 - abs(u))))
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)
        v = self.veil
        v.brush, v.shift = self.wool.brush * 0.72, self.wool.shift
        down = (1 - over) * long
        v.face([f.at(-0.32 * wide, -down * 0.92, 0), f.at(0.32 * wide, -down * 0.92, 0), f.at(0.36 * wide, 0, 0), f.at(-0.36 * wide, 0, 0)], f.z, [(0, down), (wide, down), (wide, 0), (0, 0)])

    @ware
    def pole_of_hides(self, f, long, count, dyes=BROWNS, size=(0.95, 1.55), over=0.42):
        """A pole along f.x with hides thrown over it, close together."""
        self.pole(f.at(0, 0, 0), f.at(long, self.r.uniform(-0.02, 0.02), 0), 0.035, OAK * 0.8, n=6, thin=0.9)
        for k in range(count):
            x = long * (k + 0.5) / count + self.r.uniform(-0.08, 0.08)
            self.hide(f.on(x, 0.03, 0, turn=self.r.uniform(-5, 5)), size[0] * self.r.uniform(0.8, 1.15), size[1] * self.r.uniform(0.85, 1.25), dyes[int(self.r.integers(len(dyes)))], over * self.r.uniform(0.7, 1.1) if over else 0.0)

    @ware
    def beam_and_hide(self, f, base=RAW, solid=True, bare=False):
        """The tanner's beam: half a log that slopes from the belly of whoever scrapes down to the ground away from
        them, with a hide over it. They stand at +z and look along -z."""
        high, r = 0.98, 0.17
        a, b = f.at(0, high, 0.42), f.at(0, 0.30, -0.92)
        self.pole(a, b, r, BOARD * 0.75, n=10, thin=0.95)
        for s in (-1, 1):
            self.beam(f.at(s * 0.10, high - 0.18, 0.22), f.at(s * 0.36, 0, 0.42), 0.075, 0.085, OAK * 0.85, chip=0.01)
        self.beam(f.at(-0.27, 0.45, 0.35), f.at(0.27, 0.45, 0.35), 0.05, 0.07, OAK * 0.8, chip=0)
        self.beam(f.at(0, 0.36, -0.80), f.at(0, 0, -0.86), 0.10, 0.10, OAK * 0.85, chip=0.01)
        if not bare:
            seed = self.skin(base)
            axis, long = unit(b - a), float(np.linalg.norm(b - a))
            over = unit(np.cross(f.x, axis) * (1 if np.cross(f.x, axis)[1] > 0 else -1))
            grid, uv, tone = [], [], []
            for i in range(11):
                u = 2 * i / 10 - 1
                line, flat, shade = [], [], []
                for j in range(9):
                    t = j / 8
                    x = u * self.outline(t, np.sign(u), seed) * 1.75
                    turn = min(abs(x) / (r + 0.015), pi / 2) * np.sign(x)
                    drop = max(0.0, abs(x) - (r + 0.015) * pi / 2)
                    wave = float(noise([(x * 4, t * 5, 0.0)], seed)[0])
                    p = a + axis * (long * (1.06 * t - 0.03)) + f.x * ((r + 0.02) * sin(turn) + 0.035 * wave * (drop > 0)) + over * ((r + 0.02) * cos(turn)) - UP * drop
                    p[1] = max(p[1], f.o[1] + 0.02)
                    line.append(p), flat.append((x, t * long)), shade.append(0.94 + 0.14 * wave - 0.10 * min(1, drop * 2))
                grid.append(line), uv.append(flat), tone.append(shade)
            self.sheet(grid, uv, tone)
        if solid:
            self.solid(f, (-0.38, 0.38), (-1.0, 0.5), (0, 1.0))

    @ware
    def stretcher(self, f, wide=1.25, high=1.9, lean=0.42, base=LIMED, solid=True):
        """A frame that leans on a wall behind it, with a hide laced into it. It stands on f.x and looks along f.z."""
        g = f.on(0, 0, lean, pitch=0)
        up = unit(vec(0, high, 0) - f.z * lean)
        at = lambda x, y, z=0.0: g.at(x, 0, z) + up * y
        w = wide / 2
        for s in (-1, 1):
            self.beam(at(s * w, 0), at(s * w, high), 0.075, 0.085, OAK * 0.95, up=f.z, chip=0.01)
        for y in (0.16, high - 0.12):
            self.beam(at(-w - 0.08, y, 0.01), at(w + 0.08, y, 0.01), 0.075, 0.08, OAK * 0.95, up=f.z, chip=0.01)
        seed = self.skin(base, 0.06)
        rows, grid, uv, tone, rim = 9, [], [], [], []
        low, tall = 0.30, high - 0.56
        for i in range(7):
            u = 2 * i / 6 - 1
            line, flat, shade = [], [], []
            for j in range(rows + 1):
                t = j / rows
                x = u * min(self.outline(t, np.sign(u), seed) * 1.02, 0.47) * (wide - 0.22) * 1.9 / 1.7
                bulge = 0.02 * float(noise([(x * 4, t * 4, 2.0)], seed)[0])
                line.append(at(x, low + tall * t, bulge)), flat.append((x, t * tall)), shade.append(0.95 + 2.2 * bulge - 0.10 * abs(u))
                if i in (0, 6) and j % 2 == 1:
                    rim.append((np.sign(u), low + tall * t, line[-1]))
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)
        for s, y, p in rim:
            self.rope([p, at(s * w, y + self.r.uniform(-0.06, 0.06), 0.02)], 0.006, HEMP, n=3)
        for x in (-0.05, 0.05):
            for y, e in ((low, 0.2), (low + tall, high - 0.12)):
                self.rope([at(x, y), at(x * 2, e, 0.03)], 0.006, HEMP, n=3)
        if solid:
            self.solid(f, (-w - 0.05, w + 0.05), (0, lean + 0.08), (0, high))

    def pile_of_hides(self, f, wide=1.15, deep=1.0, count=9, dyes=PALE + BROWNS, foot=0.0, solid=True):
        """Hides laid one upon the other on a pallet. Their edges hang and curl."""
        with self.part("ware"):
            for z in np.linspace(-deep / 2 + 0.12, deep / 2 - 0.12, 3):
                self.beam(f.at(-wide / 2, foot + 0.06, z), f.at(wide / 2, foot + 0.06, z), 0.14, 0.12, OAK * 0.8, chip=0.012)
        y = foot + 0.13
        for k in range(count):
            seed = self.skin(dyes[int(self.r.integers(len(dyes)))])
            g = f.on(self.r.uniform(-0.06, 0.06), y, self.r.uniform(-0.05, 0.05), turn=self.r.uniform(-14, 14))
            w, d = wide * self.r.uniform(1.0, 1.25), deep * self.r.uniform(1.0, 1.25)
            grid, uv, tone = [], [], []
            us = (-0.5, -0.43, -0.30, -0.10, 0.10, 0.30, 0.43, 0.5)
            for u in us:
                line, flat, shade = [], [], []
                for v in us:
                    n = float(noise([(u * 4, v * 4, 0.7)], seed)[0])
                    x, z = u * w * (1 + 0.08 * n), v * d * (1 - 0.08 * n)
                    past = max(0.0, abs(x) - wide / 2 + 0.04) + max(0.0, abs(z) - deep / 2 + 0.04)
                    line.append(g.at(x * (1 - 0.18 * past), 0.018 * n - 1.05 * past * (1 + 0.5 * n), z * (1 - 0.18 * past)))
                    flat.append((x, z)), shade.append(0.92 + 0.12 * n - 0.55 * past)
                grid.append(line), uv.append(flat), tone.append(shade)
            self.sheet(grid, uv, tone)
            y += 0.038 * self.r.uniform(0.7, 1.5)
        if solid:
            self.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (foot, y))
        return y

    @ware
    def chips(self, f, r, count=18, base=BARK):
        """Bark as it was broken, lying in a round."""
        for _ in range(count):
            a, d = self.r.uniform(0, 2 * pi), r * self.r.uniform(0, 1) ** 0.6
            g = f.on(d * cos(a), 0.03 * (1 - d / r) + self.r.uniform(0, 0.015), d * sin(a), turn=self.r.uniform(0, 360), pitch=self.r.uniform(-24, 24))
            self.plain(self.ware, g, (-0.045, 0.045), (0, 0.010), (-0.014, 0.014), base * self.r.uniform(0.6, 1.2), skip="d", spread=0.05)

    def bark_sack(self, f, r=0.26, high=0.62, full=True, solid=True):
        """A sack of ground bark with its mouth rolled down."""
        self.dye(HEMP * vec(0.50, 0.49, 0.50), 0.14)
        seed = int(self.r.integers(1 << 30))
        rings = [(0.86, 0.0), (1.10, 0.10), (1.14, 0.34), (1.06, 0.60), (0.98, 0.80), (0.97, 0.90), (1.02, 0.97), (0.98, 1.02), (0.90, 1.00), (0.84, 0.90)]
        n, grid, uv, tone = 16, [], [], []
        for k in range(n + 1):
            a = -2 * pi * k / n
            line, flat, shade = [], [], []
            for j, (q, t) in enumerate(rings):
                bump = float(noise([(cos(a) * 1.6, t * 2.6, sin(a) * 1.6)], seed)[0])
                crease = float(noise([(cos(a) * 3.4, t * 5.5, sin(a) * 3.4)], seed + 1)[0])
                s = r * q * (1 + 0.20 * bump + 0.08 * crease * (t > 0.05)) * (1 + 0.05 * sin(a * 6 + 9 * bump) * (t > 0.55))
                line.append(f.at(s * cos(a), high * t * (1 + (0.12 * bump + 0.05 * crease) * (t > 0.7)), s * sin(a)))
                flat.append((k / n * 2 * pi * r, t * high)), shade.append(0.70 + 0.26 * min(1, t * 3) + 0.10 * bump + 0.34 * crease - 0.25 * (j > 7))
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)
        if full:
            with self.part("ware"):
                self.tint(self.ware, BARK * 0.55, 0.08)
                self.lathe(self.ware, f, [(r * 0.86, high * 0.91), (r * 0.5, high * 0.97), (0.0, high * 1.0)], 9)
            self.chips(f.on(0, high * 0.955, 0), r * 0.78, 16)
        if solid:
            self.drum(f, r * 1.1, (0, high), 6)

    def tub_of_bark(self, f, r=0.42, high=0.62):
        self.barrel(f, r, high, BOARD * 0.72)
        with self.part("ware"):
            self.tint(self.ware, BARK * 0.5, 0.08)
            self.lathe(self.ware, f, [(r - 0.05, high * 0.88), (r * 0.5, high * 0.97), (0.0, high * 1.02)], 10)
        self.chips(f.on(0, high * 0.95, 0), r * 0.8, 26)

    def cask(self, f, r=0.30, high=0.92):
        """A closed barrel."""
        self.barrel(f, r, high, BOARD * 0.62)
        with self.part("ware"):
            for k in range(3):
                x = r * 0.62 * (k - 1)
                half = (r * r * 0.80 - x * x) ** 0.5
                self.plain(self.ware, f, (x - r * 0.30, x + r * 0.30), (high - 0.05, high - 0.02), (-half, half), BOARD * 0.6, skip="d")

    def vat(self, f, r=0.72, high=0.78, lid=True):
        """An empty vat with planks laid over it."""
        self.barrel(f, r, high, BOARD * 0.55)
        if lid:
            with self.part("ware"):
                for k in range(6):
                    x = -r * 0.95 + 1.9 * r * (k + 0.5) / 6
                    self.beam(f.at(x, high + 0.03, -r * self.r.uniform(0.92, 1.1)), f.at(x, high + 0.03, r * self.r.uniform(0.92, 1.1)), 1.9 * r / 6 - 0.012, 0.045, BOARD * 0.75, chip=0.006)

    @ware
    def leaning(self, f, count=5, long=2.2, wide=0.24, lean=0.45):
        """Planks and poles that lean on a wall behind."""
        x = 0.0
        for _ in range(count):
            w, tall = wide * self.r.uniform(0.6, 1.1), long * self.r.uniform(0.7, 1.12)
            self.beam(f.at(x + w / 2, 0, lean * self.r.uniform(0.7, 1.0)), f.at(x + w / 2 + self.r.uniform(-0.12, 0.12), tall, 0.04), w, 0.035, BOARD * self.r.uniform(0.5, 0.85), up=f.z, chip=0.006)
            x += w * self.r.uniform(0.75, 1.1)
        return x

    # Walls.

    def planks(self, f, long, high, base=BOARD * 0.62, wide=0.25, foot=0.0, battens=(0.25, 0.78)):
        """Upright boards, with rails across them. The plain form has them as one face."""
        self.tint(self.core, base * 0.88, 0.04)
        self.core.quad(f.at(0, foot, -0.03), f.at(long, foot, -0.03), f.at(long, high, -0.03), f.at(0, high, -0.03), normal=f.z)
        n = max(2, round(long / wide))
        for k in range(n):
            a, b = long * k / n, long * (k + 1) / n
            low = foot + (self.r.uniform(0, 0.05) if foot == 0 else 0)
            z = self.r.uniform(0.0, 0.018)
            self.plain(self.oak, f, (a + 0.005, b - 0.005), (low, high), (-0.03, z), base * self.r.uniform(0.78, 1.2), skip="bud", spread=0.05)
        for t in battens:
            self.beam(f.at(0.02, foot + (high - foot) * t, 0.05), f.at(long - 0.02, foot + (high - foot) * t, 0.05), 0.06, 0.15, base * 0.9, up=UP, chip=0.008)

    def burnt(self, f, long, high, foot=0.0, seed=7, patch=((0.62, 0.30, 0.42, 0.24),), step=0.34, black=1.0, base=STONE * 0.80):
        """A face of masonry that a fire went over. The soot is thickest where the flames licked up, and some of it
        has been mended with stone that has not burned: `patch` has middles and halves, as shares of the face."""
        m = self.stone_of_walls
        self.tint(m, vec(1, 1, 1), 0.0)
        nx, ny = max(2, round(long / step)), max(2, round((high - foot) / step))

        def tone(x, y):
            t = (y - foot) / (high - foot)
            n = float(noise([(x * 0.9 + seed, y * 0.45, 0.3)], seed)[0]) + 0.5 * float(noise([(x * 2.6, y * 1.5, 2.3)], seed + 1)[0])
            k = 0.86 + 0.8 * n + 0.5 * min(1.0, t * 4) - 0.25 * max(0.0, t - 0.8) * 5
            for a, b, c, d in patch:
                k -= 3.2 * max(0.0, 1.0 - hypot((x / long - a) / c, (t - b) / d) + 0.7 * n)
            return min(1.0, max(0.0, k)) * black

        for i in range(nx):
            for j in range(ny):
                q = [(long * a / nx, foot + (high - foot) * b / ny) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))]
                share = [tone(*p) for p in q]
                mean = sum(share) / 4
                m.brush = base * (1 - mean) + SOOT * mean
                rest = [(1.25 * (1 - s) + 0.75 * s) / (1.25 * (1 - mean) + 0.75 * mean) for s in share]
                m.face([f.at(x, y, 0) for x, y in q], f.z, [(x, -y) for x, y in q], tones=rest)

    def flaking(self, f, long, high, wash, foot=0.0, step=0.32, bare=0.42, base=STONE * 0.80, z=0.05):
        """Plaster over field stone, that has come off: most of all by the ground, and in patches above."""
        seed = int(self.r.integers(1 << 30))
        nx, ny = max(2, round(long / step)), max(2, round((high - max(foot, 0.0)) / step))
        self.panel(f, long, high, (), base, m=self.rubble, z=z - 0.025, foot=foot, step=1.2)
        self.tint(self.plaster, wash, 0.05)
        low = max(foot, 0.0)
        at = lambda i, j: (long * i / nx + (0.13 * float(noise([(i * 1.7, j * 1.3, 5.0)], seed)[0]) if 0 < i < nx else 0.0), low + (high - low) * j / ny + (0.13 * float(noise([(i * 1.7, j * 1.3, 9.0)], seed)[0]) if 0 < j < ny else 0.0))
        y_of = lambda j: low + (high - low) * j / ny
        for i in range(nx):
            for j in range(ny):
                t = (j + 0.5) / ny
                n = float(noise([((i + 0.5) * step * 1.1, (j + 0.5) * step * 1.1, 1.0)], seed + 1)[0]) + 0.35 * float(noise([(i * 0.9, j * 0.9, 3.0)], seed + 2)[0])
                if n * 1.1 + 0.5 * t < bare - 0.25 or (y_of(j) < 0.35 and n < 0.25):
                    continue
                q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
                self.plaster.face([f.at(x, y, z) for x, y in q], f.z, [(x, -y) for x, y in q], tones=[0.80 + 0.22 * min(1.0, y / 1.4) - 0.22 * max(0.0, 1 - (high - y) / 0.6) for x, y in q])

    @property
    def stone_of_walls(self):
        return self.batches["rubble"]
