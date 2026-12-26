"""What the tanners make and use: hides that hang, lie and are stretched, bark in sacks and tubs, and a wall that
burned and was mended. Plain numpy: no Blender here. It builds on the kits of the other places.
"""
import sys
from contextlib import contextmanager
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[1:1] = [str(HERE.parent / "drapers")]
import tools  # noqa: E402
from tools import BOARD, HEMP, IRON, OAK, STONE, UP, Drapers, Works, noise, unit, vec, ware  # noqa: E402, F401


def lying(make):
    """What lies or hangs about is not there from afar."""
    def made(self, *a, **more):
        return None if self.afar else make(self, *a, **more)
    return made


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

    def __init__(self, seed, hall, afar=False):
        """With `afar` the same houses are made as one sees them from seventy metres and more: walls, roofs, and the
        stoutest timbers as flat faces, and nothing that lies about."""
        super().__init__(seed, hall)
        self.afar, self.stands = afar, False
        self.distant = afar

    @contextmanager
    def heavy(self):
        """Timbers that throw a shadow of their own near by: those that stand free in the open rooms."""
        old, self.stands = self.stands, True
        yield
        self.stands = old

    @contextmanager
    def on(self, s, d):
        """Things that stand on the ground at a place: at the lowest of it, for a tub that hangs over the slope is seen, and
        one that has sunk a little is not."""
        old, up = self.rise, min(self.hall.rise(self.hall.at(s + a, 0, d + b)) for a in (-0.6, 0.6) for b in (-0.6, 0.6))
        self.rise = lambda p: up
        yield
        self.rise = old

    def cored(self):
        return self.stands and super().cored()

    # The kits' tools, with less work where nobody comes close.

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, m=None, ends=True, **more):
        if self.afar:
            if m is None and self.oak is not self.ware and min(wide, high) >= 0.2 and hypot(*(np.asarray(b, float) - np.asarray(a, float))) >= 2.4:
                super(Works, self).beam(a, b, wide, high, base, up, 0, m=self.core, ends=False)
            return
        if "cut" in more:
            more["cut"] = max(more["cut"], 2.6)
        super().beam(a, b, wide, high, base, up, chip, m, ends, **more)

    def knee(self, a, b, base, wide=0.17, high=0.2, bow=0.16, up=UP, parts=3):
        super().knee(a, b, base, wide, high, bow, up, 2 if min(a[1], b[1]) > 4.0 else parts)

    def pulley(self, *a, **more):
        if not self.afar:
            super().pulley(*a, **more)

    def slab(self, a, b, wide, high, base, up=UP, ends=(False, True)):
        """A timber whose top and hidden ends nobody sees: a joist, or the foot of a rafter."""
        if self.afar:
            return
        a, b = np.asarray(a, float), np.asarray(b, float)
        m, long = self.oak, float(np.linalg.norm(b - a))
        self.tint(m, base, 0.14)
        axis = unit(b - a)
        across = unit(np.cross(axis, up))
        over = np.cross(across, axis)
        x, y = across * wide / 2, over * high / 2
        for p, q, way, side in ((-x + y, -x - y, -across, high), (-x - y, x - y, -over, wide), (x - y, x + y, across, high)):
            m.face([a + p, a + q, b + q, b + p], way, [(0, 0), (side, 0), (side, -long), (0, -long)])
        for e, way, wanted in ((a, -axis, ends[0]), (b, axis, ends[1])):
            if wanted:
                m.face([e - x - y, e + x - y, e + x + y, e - x + y], way, [(0, 0), (0.05, 0), (0.05, 0.05), (0, 0.05)], tones=[0.8] * 4)

    def joists(self, f, x, z, y, out, base=OAK, step=0.46, high=0.19, wide=0.15, under=True):
        n = max(1, round((x[1] - x[0]) / step))
        for k in range(n + 1):
            u = x[0] + (x[1] - x[0]) * k / n
            self.slab(f.at(u, y + self.r.uniform(-0.01, 0.01), z - out - 0.10), f.at(u, y, z + 0.05 + self.r.uniform(0, 0.05)), wide, high, base)
        if under:
            m = self.core if self.afar else self.oak
            self.tint(m, base * 0.55, 0.05)
            m.quad(f.at(x[0], y + high / 2, z - out - 0.1), f.at(x[1], y + high / 2, z - out - 0.1), f.at(x[1], y + high / 2, z), f.at(x[0], y + high / 2, z), normal=-UP)

    def rafters(self, f, eave, ridge, z, base=OAK, step=0.62, inner=0.9):
        (x0, y0), (x1, y1) = eave, ridge
        long = hypot(x1 - x0, y1 - y0)
        ux, uy = (x1 - x0) / long, (y1 - y0) / long
        for u in np.arange(min(z) + 0.12, max(z) - 0.05, step):
            self.slab(f.at(x0 + ux * inner, y0 + uy * inner - 0.17, u), f.at(x0 + ux * 0.06, y0 + uy * 0.06 - 0.17, u), 0.1, 0.13, base)

    def slope(self, f, eave, ridge, z, base=(1, 1, 1), sag=0.07, step=1.1, thick=0.09, seed=None, boards=0.45):
        if not self.afar:
            return super().slope(f, eave, ridge, z, base, sag, 2.1, thick, seed, boards)
        (x0, y0), (x1, y1) = eave, ridge
        long = hypot(x1 - x0, y1 - y0)
        way = f.way(-(y1 - y0) / long * np.sign(x1 - x0), abs(x1 - x0) / long, 0)
        q = [f.at(x0, y0, z[0]), f.at(x0, y0, z[1]), f.at(x1, y1, z[1]), f.at(x1, y1, z[0])]
        self.tint(self.tile, base, 0.04)
        self.tile.face(q, way, [(z[0], 0), (z[1], 0), (z[1], -long), (z[0], -long)], tones=[0.8, 0.8, 1.0, 1.0])
        self.tint(self.core, BOARD * boards, 0.04)
        self.core.face([p - way * 0.01 for p in q], -way, [(z[0], 0), (z[1], 0), (z[1], -long), (z[0], -long)])

    def panel(self, w, long, high, holes=(), base=(1, 1, 1), top=None, m=None, z=-0.03, step=1.0, grime=1.0, foot=0.0):
        super().panel(w, long, high, () if self.afar else holes, base, top, m, z, 99 if self.afar else step, grime, foot)

    def window(self, w, x0, x1, y0, y1, lit=False, deep=0.10, shutters=False, base=OAK, lead=True, behind=0.0):
        if self.afar:
            glass = self.lit if lit else self.pane
            self.tint(glass, (1, 1, 1), 0.10)
            glass.quad(w.at(x0, y0, 0.02), w.at(x1, y0, 0.02), w.at(x1, y1, 0.02), w.at(x0, y1, 0.02), normal=w.z)
            return
        # Only those by the first tables are made for an eye that comes close.
        if w.at(0, y0, 0)[1] > 2.0:
            with self.remote():
                old, self.leaded = self.leaded, True
                super().window(w, x0, x1, y0, y1, lit, deep, shutters, base, lead)
                self.leaded = old
        else:
            super().window(w, x0, x1, y0, y1, lit, deep, shutters, base, lead)

    def batten(self, w, a, b, wide, base, z=0.012, thick=0.13, cut=0.0, spread=0.14):
        if self.distant:
            long = hypot(b[0] - a[0], b[1] - a[1])
            if self.afar and (wide < 0.165 or long < 1.5):
                return
            side = np.array([-(b[1] - a[1]), b[0] - a[0]]) / long * wide / 2
            a, b = np.array(a, float), np.array(b, float)
            m = self.core if self.afar else self.oak
            self.tint(m, base, spread)
            m.face([w.at(*(a - side), 0.03), w.at(*(a + side), 0.03), w.at(*(b + side), 0.03), w.at(*(b - side), 0.03)], w.z, [(0, 0), (wide, 0), (wide, -long), (0, -long)])
            return
        super().batten(w, a, b, wide, base, z, thick, 0.0, spread)

    def lathe(self, m, f, rings, n=14, uv=1.0):
        if not self.afar:
            super().lathe(m, f, rings, min(n, 10), uv)

    def pole(self, *a, **more):
        if not self.afar:
            super().pole(*a, **more)

    def block(self, f, x, y, z, base=(1, 1, 1), chip=0.018, m=None, spread=0.10, worn=0.08, skip=""):
        if self.afar:
            return
        if f.at(0, y[0], 0)[1] > 3.0:
            self.plain(m or self.stone, f, x, y, z, base, skip, spread)
        else:
            super().block(f, x, y, z, base, chip, m, spread, worn, skip)

    def plain(self, m, f, x, y, z, base=(1, 1, 1), skip="", spread=0.1, grain=1):
        if not self.afar or m is self.curb or m is self.core:
            super().plain(m, f, x, y, z, base, skip, spread, grain)

    def ridge(self, *a, **more):
        if not self.afar:
            super().ridge(*a, **more)

    def shelves(self, f, long, high=2.35, deep=0.62, *a, **more):
        self.solid(f, (-0.05, long + 0.05), (0, deep), (0, high))
        if not self.afar:
            super().shelves(f, long, high, deep, *a, **more)

    def skin(self, base, spread=0.12):
        self.dye(base, spread)
        self.wool.shift = self.r.uniform(0, 1, 2)
        return int(self.r.integers(1 << 30))

    def outline(self, t, side, seed):
        """How far a hide reaches to one side at a share of its length. No two are cut alike."""
        half = float(np.interp(t, *SHAPE))
        return half * (1 + 0.16 * float(noise([(t * 5.5, side * 3.0, 1.0)], seed)[0])) + 0.012 * float(noise([(t * 26, side * 7.0, 4.0)], seed)[0])

    @lying
    def hide(self, f, wide, long, base=TANNED, over=0.0, parts=(5, 8), curl=0.05):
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

    @lying
    @ware
    def pole_of_hides(self, f, long, count, dyes=BROWNS, size=(0.95, 1.55), over=0.42):
        """A pole along f.x with hides thrown over it, close together."""
        self.pole(f.at(0, 0, 0), f.at(long, self.r.uniform(-0.02, 0.02), 0), 0.035, OAK * 0.8, n=6, thin=0.9)
        for k in range(count):
            x = long * (k + 0.5) / count + self.r.uniform(-0.08, 0.08)
            self.hide(f.on(x, 0.03, 0, turn=self.r.uniform(-5, 5)), size[0] * self.r.uniform(0.8, 1.15), size[1] * self.r.uniform(0.85, 1.25), dyes[int(self.r.integers(len(dyes)))], over * self.r.uniform(0.7, 1.1) if over else 0.0)

    @lying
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

    @lying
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

    @lying
    def pile_of_hides(self, f, wide=1.15, deep=1.0, count=9, dyes=PALE + BROWNS, foot=0.0, solid=True, light=False):
        """Hides folded and laid one upon the other on a pallet, with one spread over them. Each lies between two heights of
        its own, so that none goes through another. With `light` there are only pale ones, for a dark place."""
        with self.part("ware"):
            for z in np.linspace(-deep / 2 + 0.12, deep / 2 - 0.12, 3):
                self.beam(f.at(-wide / 2, foot + 0.06, z), f.at(wide / 2, foot + 0.06, z), 0.14, 0.12, OAK * 0.8, chip=0.012)
        # How high it is goes by a count of thin ones, and the dice fall for the next thing as they did for those: the net and
        # the bodies know this height.
        y = foot + 0.13
        for _ in range(count):
            seed = self.skin(dyes[int(self.r.integers(len(dyes)))])
            self.r.uniform(0, 1, 5)
            y += 0.038 * self.r.uniform(0.7, 1.5)
        r, low = np.random.default_rng(seed), foot + 0.13
        folded = min(6, max(3, round((y - low) / 0.115)))
        # Some are folded once and some twice.
        cuts = np.cumsum([0.0, *r.uniform(0.6, 1.4, folded)])
        cuts, last = low + cuts / cuts[-1] * (y - low), None
        choice = [RAW, LIMED, BUFF * 1.25] if light else [RAW, TANNED * 1.25, BUFF, RUST * 1.3, LIMED, OLD * 1.25]
        a, b = wide / 2 * 1.02, deep / 2 * 1.02
        turns = np.linspace(-pi, pi, 17)

        def place(t, share, k, turn, aside):
            """Along a rounded oblong, with bays and tongues that no two of them share."""
            c, s = cos(t), sin(t)
            wave = 1 + 0.030 * sin(3 * t + 2.1 * k) + 0.020 * sin(5 * t + 1.3 * k)
            x, z = (n * np.sign(e) * abs(e) ** 0.55 * share * wave for n, e in ((a, c), (b, s)))
            return x * cos(turn) - z * sin(turn) + aside[0], x * sin(turn) + z * cos(turn) + aside[1]

        def lay(rings, k, dye, turn, aside, hang=None):
            """Rings of (share of its breadth, height over the ground), from the middle out and down."""
            self.dye(dye * r.uniform(0.92, 1.08), 0.0)
            self.wool.shift = r.uniform(0, 1, 2)
            grid, uv, tone, run = [], [], [], 0.0
            for n, (share, high, dim) in enumerate(rings):
                line, flat, shade = [], [], []
                for t in turns:
                    x, z = place(t, share, k, turn, aside)
                    h = high - (hang(t) if hang and n == len(rings) - 1 else 0.0)
                    # The whole heap sinks towards its rim, the more the higher up.
                    h -= 0.055 * min(1.2, (x / a) ** 4 + (z / b) ** 4) * (high - low) / (y - low)
                    line.append(f.at(x, max(h, foot + 0.02), z))
                    flat.append((share * a * 1.2 * cos(t) + 0.03 * n * cos(t), share * a * 1.2 * sin(t) + 0.03 * n * sin(t)))
                    shade.append(dim * (0.94 + 0.10 * sin(2 * t + k)))
                grid.append(line), uv.append(flat), tone.append(shade)
            self.sheet(grid, uv, tone)

        for k in range(folded):
            dye = choice[(int(r.integers(len(choice) - 1)) + (0 if last is None else last + 1)) % len(choice)]
            last = next(n for n, c in enumerate(choice) if c is dye)
            turn, aside, at, thick = r.uniform(-0.025, 0.025), r.uniform(-0.02, 0.02, 2), cuts[k], cuts[k + 1] - cuts[k]
            if k < folded - 1:
                # A fold is thick and round at its edge.
                wide_ = r.uniform(0.90, 0.955)
                lay([(0.70, at + thick * 0.97, 0.72), (wide_ - 0.035, at + thick * 0.98, 0.95), (wide_, at + thick * 0.60, 1.0), (wide_ - 0.02, at + thick * 0.05, 0.60)], k, dye, turn, aside)
            else:
                # The one spread over them hangs down in tongues, outside all the others.
                lobe, deepest = r.uniform(0, 6), min(0.26, (y - low) * 0.55)
                hang = lambda t: deepest * (0.42 + 0.30 * sin(2 * t + lobe) + 0.28 * sin(3 * t - lobe))  # noqa: B023
                lay([(0.02, y, 1.0), (0.55, y + 0.010, 1.0), (0.96, y - 0.006, 1.0), (1.10, y - 0.034, 0.98), (1.16, y - 0.075, 0.86)], k, dye if not light else LIMED, turn, aside, hang)
        if solid:
            self.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (foot, y))
        return y

    @lying
    @ware
    def chips(self, f, r, count=18, base=BARK):
        """Bark as it was broken, lying in a round."""
        for _ in range(count):
            a, d = self.r.uniform(0, 2 * pi), r * self.r.uniform(0, 1) ** 0.6
            g = f.on(d * cos(a), 0.03 * (1 - d / r) + self.r.uniform(0, 0.015), d * sin(a), turn=self.r.uniform(0, 360), pitch=self.r.uniform(-24, 24))
            self.tint(self.ware, base * self.r.uniform(0.6, 1.2), 0.05)
            self.ware.quad(g.at(-0.05, 0.01, 0.016), g.at(0.05, 0.01, 0.016), g.at(0.05, 0.01, -0.016), g.at(-0.05, 0.01, -0.016), normal=UP)

    @lying
    def bark_sack(self, f, r=0.26, high=0.62, full=True, solid=True):
        """A sack of ground bark with its mouth rolled down."""
        self.dye(HEMP * vec(0.50, 0.49, 0.50), 0.14)
        seed = int(self.r.integers(1 << 30))
        rings = [(0.88, 0.0), (1.11, 0.12), (1.13, 0.38), (1.02, 0.68), (0.97, 0.88), (1.02, 0.98), (0.93, 1.02), (0.84, 0.90)]
        n, grid, uv, tone = 12, [], [], []
        for k in range(n + 1):
            a = -2 * pi * k / n
            line, flat, shade = [], [], []
            for j, (q, t) in enumerate(rings):
                bump = float(noise([(cos(a) * 1.6, t * 2.6, sin(a) * 1.6)], seed)[0])
                crease = float(noise([(cos(a) * 3.4, t * 5.5, sin(a) * 3.4)], seed + 1)[0])
                s = r * q * (1 + 0.20 * bump + 0.08 * crease * (t > 0.05)) * (1 + 0.05 * sin(a * 6 + 9 * bump) * (t > 0.55))
                line.append(f.at(s * cos(a), high * t * (1 + (0.12 * bump + 0.05 * crease) * (t > 0.7)), s * sin(a)))
                flat.append((k / n * 2 * pi * r, t * high)), shade.append(0.70 + 0.26 * min(1, t * 3) + 0.10 * bump + 0.34 * crease - 0.25 * (j > 6))
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)
        if full:
            with self.part("ware"):
                self.tint(self.ware, BARK * 0.55, 0.08)
                self.lathe(self.ware, f, [(r * 0.86, high * 0.91), (r * 0.5, high * 0.97), (0.0, high * 1.0)], 9)
            self.chips(f.on(0, high * 0.955, 0), r * 0.78, 16)
        if solid:
            self.drum(f, r * 1.1, (0, high), 6)

    @lying
    def tub_of_bark(self, f, r=0.42, high=0.62):
        self.barrel(f, r, high, BOARD * 0.72)
        with self.part("ware"):
            self.tint(self.ware, BARK * 0.5, 0.08)
            self.lathe(self.ware, f, [(r - 0.05, high * 0.88), (r * 0.5, high * 0.97), (0.0, high * 1.02)], 10)
        self.chips(f.on(0, high * 0.95, 0), r * 0.8, 26)

    @lying
    def cask(self, f, r=0.30, high=0.92):
        """A closed barrel."""
        self.barrel(f, r, high, BOARD * 0.62)
        with self.part("ware"):
            for k in range(3):
                x = r * 0.62 * (k - 1)
                half = (r * r * 0.80 - x * x) ** 0.5
                self.plain(self.ware, f, (x - r * 0.30, x + r * 0.30), (high - 0.05, high - 0.02), (-half, half), BOARD * 0.6, skip="d")

    @lying
    def vat(self, f, r=0.72, high=0.78, lid=True):
        """An empty vat with planks laid over it."""
        self.barrel(f, r, high, BOARD * 0.55)
        if lid:
            with self.part("ware"):
                for k in range(6):
                    x = -r * 0.95 + 1.9 * r * (k + 0.5) / 6
                    half = r * max(0.6, (1 - (x / r) ** 2) ** 0.5)
                    self.beam(f.at(x, high + 0.03, -half - self.r.uniform(0.0, 0.1)), f.at(x, high + 0.03, half + self.r.uniform(0.0, 0.1)), 1.9 * r / 6 - 0.012, 0.045, BOARD * 0.75, chip=0.006)

    @lying
    @ware
    def leaning(self, f, count=5, long=2.2, wide=0.24, lean=0.45):
        """Planks and poles that lean on a wall behind."""
        x = 0.0
        for _ in range(count):
            w, tall = wide * self.r.uniform(0.6, 1.1), long * self.r.uniform(0.7, 1.12)
            self.beam(f.at(x + w / 2, 0, lean * self.r.uniform(0.7, 1.0)), f.at(x + w / 2 + self.r.uniform(-0.12, 0.12), tall, 0.04), w, 0.035, BOARD * self.r.uniform(0.5, 0.85), up=f.z, chip=0)
            x += w * self.r.uniform(0.75, 1.1)
        return x

    # Walls.

    def planks(self, f, long, high, base=BOARD * 0.62, wide=0.25, foot=0.0, battens=(0.25, 0.78)):
        """Upright boards, with rails across them. The plain form has them as one face."""
        self.tint(self.core, base * 0.88, 0.04)
        self.core.quad(f.at(0, foot, -0.03), f.at(long, foot, -0.03), f.at(long, high, -0.03), f.at(0, high, -0.03), normal=f.z)
        if self.afar:
            return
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
        step = 2.6 if self.afar else step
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
        if self.afar:
            return self.panel(f, long, high, (), wash * 0.9, z=z, foot=foot)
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
