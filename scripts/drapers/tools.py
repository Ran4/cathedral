"""The tools of the drapers: cloth in lengths, bolts and folds, bales, and roofs that one sees from below.
They build on those of the Wickmarket and of Coswald's Yard. Plain numpy: no Blender here.
"""
from contextlib import contextmanager
from math import ceil, cos, hypot, pi, sin

import numpy as np

import reach  # noqa: F401  (puts the other kits on the path)
from kit import UP, Batch, Frame, noise, unit, vec
from works import HEMP, IRON, STONE, Works

# Tints over the picture of the oak, which is pale. It is black with smoke under the roofs, and has gone grey
# where the rain comes in.
OAK, GREYED, BOARD = vec(0.74, 0.585, 0.445), vec(0.95, 0.83, 0.70), vec(1.05, 0.855, 0.65)
DARK = vec(0.46, 0.37, 0.29)


def aged(r, g, b):
    """A dye that has hung in the dust and the light: some of it has gone to a grey brown."""
    return vec(r, g, b) * 0.70 + vec(0.27, 0.23, 0.18) * 0.30


# Tints over the picture of the cloth, which is a pale grey.
OCHRE, GOLD = aged(0.78, 0.42, 0.075), aged(0.90, 0.56, 0.14)
MADDER, WINE = aged(0.31, 0.070, 0.045), aged(0.18, 0.035, 0.045)
WOAD, NAVY = aged(0.045, 0.095, 0.24), aged(0.015, 0.045, 0.14)
CREAM, OAT, GREY = vec(0.94, 0.80, 0.58), vec(0.68, 0.545, 0.37), vec(0.48, 0.45, 0.40)
RUSSET, MOSS = aged(0.36, 0.17, 0.075), aged(0.10, 0.125, 0.03)
# Bolts lie out by the street, and show their dye.
PLUM, BLUE, SAFFRON, BRICK = vec(0.250, 0.062, 0.088), vec(0.075, 0.135, 0.285), vec(0.62, 0.36, 0.10), vec(0.36, 0.115, 0.070)
DYES = (OCHRE, MADDER, WOAD, CREAM, OAT, WINE, NAVY, GOLD, RUSSET, GREY, MOSS)


def ware(make):
    """What such a method makes of oak nobody misses from afar."""
    def made(self, *a, **more):
        with self.part("ware"):
            return make(self, *a, **more)
    return made


def clipped(over, points, *rows):
    """What is left of a flat piece where `over` is more than nothing, and of the numbers of its corners."""
    far = [over(p) for p in points]
    out = [[] for _ in range(len(rows) + 1)]
    for k, a in enumerate(far):
        j = (k + 1) % len(far)
        shares = ([0.0] if a >= 0 else []) + ([a / (a - far[j])] if (a >= 0) != (far[j] >= 0) else [])
        for t in shares:
            for row, new in zip((points, *rows), out):
                if row is not None:
                    new.append(np.asarray(row[k], float) * (1 - t) + np.asarray(row[j], float) * t)
    return out[0], *(None if row is None else new for row, new in zip(rows, out[1:]))


class Raised(Batch):
    """A mesh that knows how far each corner goes up with the street in the city that climbs."""

    def __init__(self, tile, owner):
        super().__init__(tile)
        self.h, self.owner = [], owner

    def face(self, points, normal, uv, normals=None, tones=None):
        first = len(self.p)
        if self.owner.over:
            points, uv, normals, tones = clipped(self.owner.over, points, uv, normals, tones)
            if len(points) < 3:
                return
        super().face(points, normal, uv, normals, tones)
        self.h += [self.owner.rise(p) for p in self.p[first:]]

    def arrays(self):
        return super().arrays() | dict(h=np.array(self.h, np.float32))


class Drapers(Works):
    # What is drawn from afar, and throws the shadows, is plain: `core` is its oak and `curb` its dressed stone,
    # with the walls, the tiles and the flags. Within some sixty metres `oak` and `stone` stand round it with
    # their edges broken, and `ware` is the oak that nobody misses even before that. A `veil` hangs only afar,
    # where a length of cloth hangs near.
    # The picture of the plaster is large, so that the same stain is not in bay after bay.
    TILES = dict(Works.TILES, plaster=6.7, oak=2.6, ware=2.6, core=2.6, slats=2.6, curb=Works.TILES["stone"], flags=1.0, wool=1.1, veil=1.1, roll=1.0)

    def __init__(self, seed, hall):
        super().__init__(seed)
        self.hall = hall
        self.rise = lambda p: 0.0
        # The timbers that the other kits make are as dark as the rest.
        self.wood = 0.60
        self.distant = self.leaded = False
        self.plain_too = True
        self.open_doors = False
        self.over = None
        self.batches = {name: Raised(tile, self) for name, tile in self.TILES.items()}

    # How much work goes into a thing.

    @contextmanager
    def remote(self):
        """What nobody comes near: no edge is taken off a timber, and a wall has fewer corners."""
        old, self.distant = self.distant, True
        yield
        self.distant = old

    @contextmanager
    def only_over(self, over):
        """What is made here ends where `over` a place is less than nothing."""
        old, self.over = self.over, over
        yield
        self.over = old

    @contextmanager
    def part(self, name):
        """What is made of oak here goes to another batch."""
        old = self.batches["oak"]
        self.batches["oak"] = self.batches[name]
        yield
        self.batches["oak"] = old

    @contextmanager
    def near_only(self):
        """What is not in the plain form."""
        old, self.plain_too = self.plain_too, False
        yield
        self.plain_too = old

    def cored(self):
        return self.plain_too and self.oak is not self.ware and self.oak is not self.core

    def box(self, rows, long, m=None):
        """The sides of a plain timber, from its corners in rows, in the tint of the last thing made of oak."""
        m = m or self.core
        m.brush, m.shift = self.oak.brush, self.oak.shift
        wide = [float(np.linalg.norm(rows[0][(k + 1) % 4] - rows[0][k])) for k in range(4)]
        for (a, b), (s, t) in zip(zip(rows, rows[1:]), zip(long, long[1:])):
            heart = (sum(a) + sum(b)) / 8
            for k in range(4):
                q = [a[k], a[(k + 1) % 4], b[(k + 1) % 4], b[k]]
                u = sum(wide[:k])
                m.face(q, sum(q) / 4 - heart, [(u, -s), (u + wide[k], -s), (u + wide[k], -t), (u, -t)])

    def batten(self, w, a, b, wide, base, z=0.012, thick=0.13, cut=0.0, spread=0.14):
        """Its face is in the plain form, and its sides are not."""
        m = self.oak
        self.tint(m, base, spread)
        # Slighter ones are too fine for the eye from where only the plain form is drawn.
        front = self.core if self.cored() and wide >= 0.13 else m
        front.brush, front.shift = m.brush, m.shift
        a, b = np.array(a, float), np.array(b, float)
        long = float(np.linalg.norm(b - a))
        way = (b - a) / long
        side = np.array([-way[1], way[0]]) * wide / 2
        out = z + thick / 2
        front.face([w.at(*(a - side), out), w.at(*(a + side), out), w.at(*(b + side), out), w.at(*(b - side), out)], w.z, [(0, 0), (wide, 0), (wide, -long), (0, -long)])
        for e in (-1, 1):
            m.face([w.at(*(a + e * side), -0.03), w.at(*(a + e * side), out), w.at(*(b + e * side), out), w.at(*(b + e * side), -0.03)], w.way(*(e * side), 0),
                   [(wide, 0), (wide + thick, 0), (wide + thick, -long), (wide, -long)])

    def ridge(self, f, x, y, z, base=(0.95, 0.95, 0.95), sag=0.07):
        """Three sides of a round tile, for nobody sees under it."""
        n = max(1, round(abs(z[1] - z[0]) / 2.2))
        spot = lambda s: f.at(x, y + 0.02 - sag * 4 * s * (1 - s), z[0] + (z[1] - z[0]) * s)
        ring = [f.way(u, v, 0) for u, v in ((0.15, -0.14), (0.075, 0.08), (-0.075, 0.08), (-0.15, -0.14))]
        for k in range(n):
            self.tint(self.tile, base, 0.10)
            a, b, long = spot(k / n), spot((k + 1) / n), abs(z[1] - z[0]) / n
            for p, q in zip(ring, ring[1:]):
                self.tile.face([a + p, a + q, b + q, b + p], p + q, [(0, 0), (0.12, 0), (0.12, -long), (0, -long)], [p, q, q, p])

    def chimney(self, f, x, z, y, wide=0.75, deep=0.6, base=STONE * 0.72):
        r = self.r
        step = y[0]
        while step < y[1]:
            h = min(0.36, y[1] - step)
            self.block(f, (x - wide / 2, x + wide / 2), (step, step + h), (z - deep / 2, z + deep / 2), base, 0.02, spread=0.12, skip="ud")
            step += h
        self.block(f, (x - wide / 2 - 0.08, x + wide / 2 + 0.08), (y[1], y[1] + 0.14), (z - deep / 2 - 0.08, z + deep / 2 + 0.08), base * 0.9, 0.02)
        self.plain(self.curb, f, (x - wide / 2 + 0.03, x + wide / 2 - 0.03), (y[0], y[1] + 0.11), (z - deep / 2 + 0.03, z + deep / 2 - 0.03), base * 0.95, skip="d")
        for s in (-0.18, 0.18):
            self.tint(self.tile, (0.7, 0.62, 0.6), 0.1)
            self.lathe(self.tile, f.on(x + s, y[1] + 0.14, z), [(0.12, 0.0), (0.095, 0.34), (0.0, 0.30)], 5)
        self.flue(f.at(x, y[1] + 0.45, z))

    def window(self, w, x0, x1, y0, y1, lit=False, deep=0.10, shutters=False, base=OAK, lead=True):
        if not self.distant:
            super().window(w, x0, x1, y0, y1, lit, deep, shutters, base, lead)
            return
        # Up there one sees a frame, a sill, and the dark behind.
        r, m = self.r, self.oak
        b, deep = 0.10, deep if self.plain_too else -0.005
        self.tint(m, base, 0.12)
        flat = lambda x, y, z: m.quad(w.at(x[0], y[0], z), w.at(x[1], y[0], z), w.at(x[1], y[1], z), w.at(x[0], y[1], z), normal=w.z, long=int(x[1] - x[0] < y[1] - y[0]))
        for x in ((x0 - b, x0), (x1, x1 + b)):
            flat(x, (y0, y1), 0.075)
        flat((x0 - b, x1 + b), (y1, y1 + b), 0.075)
        parts = max(1, round((x1 - x0) / 0.5))
        for k in range(1, parts):
            x = x0 + (x1 - x0) * k / parts
            flat((x - 0.028, x + 0.028), (y0, y1), -deep + 0.03)
        flat((x0, x1), ((y0 + 2 * y1) / 3 - 0.02, (y0 + 2 * y1) / 3 + 0.02), -deep + 0.03)
        m.brush = m.brush * 0.6
        for a, c, way in (((x0, y0), (x0, y1), w.x), ((x1, y0), (x1, y1), -w.x), ((x0, y0), (x1, y0), w.y), ((x0, y1), (x1, y1), -w.y)) if self.plain_too else ():
            m.quad(w.at(*a, -deep), w.at(*c, -deep), w.at(*c, 0.075), w.at(*a, 0.075), normal=way)
        self.beam(w.at(x0 - 0.14, y0 - 0.045, 0.05), w.at(x1 + 0.14, y0 - 0.045, 0.05), 0.2, 0.09, base, chip=0)
        glass = self.lit if lit else self.pane
        self.tint(glass, (1, 1, 1), 0.10)
        glass.quad(w.at(x0, y0, -deep), w.at(x1, y0, -deep), w.at(x1, y1, -deep), w.at(x0, y1, -deep), normal=w.z)
        if lead and self.leaded:
            self.tint(self.iron, (0.9, 0.85, 0.8), 0.05)
            for y in np.arange(y0 + 0.27, y1 - 0.05, 0.27):
                self.iron.quad(w.at(x0, y - 0.008, -deep + 0.012), w.at(x1, y - 0.008, -deep + 0.012), w.at(x1, y + 0.008, -deep + 0.012), w.at(x0, y + 0.008, -deep + 0.012), normal=w.z)
            for x in np.arange(x0 + 0.21, x1 - 0.05, 0.21):
                self.iron.quad(w.at(x - 0.008, y0, -deep + 0.012), w.at(x + 0.008, y0, -deep + 0.012), w.at(x + 0.008, y1, -deep + 0.012), w.at(x - 0.008, y1, -deep + 0.012), normal=w.z)
        if shutters:
            wide = (x1 - x0) / 2
            for s, hinge in ((-1, x0 - 0.05), (1, x1 + 0.05)):
                h = w.on(hinge, 0, 0.09, turn=-s * r.uniform(4, 18))
                self.plain(m, h, (min(0, s * wide), max(0, s * wide)), (y0, y1), (0, 0.035), BOARD * 0.8, grain=1, spread=0.2)

    def panel(self, w, long, high, holes=(), base=(1, 1, 1), top=None, m=None, z=-0.03, step=1.0, grime=1.0, foot=0.0):
        # In the back wall the windows lie flat on the plaster.
        super().panel(w, long, high, holes if self.plain_too else (), base, top, m, z, max(step, 2.7) if self.distant else step, grime, foot)

    def frame_wall(self, w, long, high, windows=(), base=OAK, wash=(1, 1, 1), sill=True, inner=(), **more):
        """In a door that one walks through there is no sill to climb over."""
        doors = sorted(hole[:2] for hole in inner if hole[2] <= 0.0) if self.open_doors else []
        if sill and doors:
            for a, b in zip([-0.02, *(x1 + 0.03 for _, x1 in doors)], [*(x0 - 0.03 for x0, _ in doors), long + 0.02]):
                self.beam(w.at(a, 0.11, 0.012), w.at(b, 0.11, 0.012), 0.20, 0.22, base, cut=2.2)
        super().frame_wall(w, long, high, windows, base, wash, sill=sill and not doors, inner=inner, **more)

    def slope(self, f, eave, ridge, z, base=(1, 1, 1), sag=0.07, step=1.1, thick=0.09, seed=None, boards=0.45):
        super().slope(f, eave, ridge, z, base, sag, max(step, 2.9) if self.distant else step, thick, seed, boards)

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

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, m=None, ends=True, **more):
        """As theirs, but a cut end does not show the grain of the side. A stout one stands in the plain form
        too: as it is, if its edges are whole, and else as a box just within."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        long = float(np.linalg.norm(b - a))
        if self.distant or min(a[1], b[1]) >= 3.3:
            chip = 0
        if self.distant:
            more = {key: v for key, v in more.items() if key != "cut"}
        stout = m is None and self.cored() and (min(wide, high) >= (0.17 if self.distant else 0.21)) and long >= (3.0 if self.distant else 1.0)
        m = m or self.oak
        if stout and chip == 0:
            # The tint is asked for once, and the core has the wood of the oak.
            keep = self.batches["oak"]
            self.batches["oak"] = self.core
            super().beam(a, b, wide, high, base, up, 0, m=self.core, ends=False, **more)
            self.batches["oak"] = keep
            m.brush, m.shift = self.core.brush, self.core.shift
        else:
            super().beam(a, b, wide, high, base, up, chip, m=m, ends=False, **more)
        axis = unit(b - a)
        across = np.cross(axis, up)
        across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(0, 0, 1)))
        over = np.cross(across, axis)
        w, h = wide / 2, high / 2
        c = min(chip, wide / 5, high / 5)
        if stout and c > 0:
            x, y = w - c / 2 - 0.004, h - c / 2 - 0.004
            self.box([[e + across * i * x + over * j * y for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for e in (a, b)], (0.0, long))
        if not ends:
            return
        ring = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)] if c > 0 else [(-w, -h), (w, -h), (w, h), (-w, h)]
        old = m.brush
        m.brush = old * 0.8
        for e, way in ((a, -axis), (b, axis)):
            m.face([e + across * x + over * y for x, y in ring], way, [(0.10 * x, 0.10 * y) for x, y in ring])
        m.brush = old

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

    def hanging(self, f, wide, top, foot, base, kind="hooks", rows=6, fine=4.4):
        """A length of cloth that hangs from a pole along f.x, both sides seen. From hooks its folds begin
        close together and open on the way down. One that is thrown over the pole has a tail behind it,
        and a rag is short, with a hem worn uneven: no finer than its corners, or it ends in steps."""
        r = self.r
        self.dye(base, 0.08)
        self.wool.shift = r.uniform(0, 1, 2)
        seed = int(r.integers(1 << 30))
        folds = wide / r.uniform(0.15, 0.24) if kind != "thrown" else wide / r.uniform(0.24, 0.34)
        hooks = max(1, round(wide / 0.34))
        deep = dict(hooks=0.062, thrown=0.044, rag=0.045)[kind] * r.uniform(0.85, 1.25)
        n = max(6, ceil(folds * fine))
        phase, lean, tilt = r.uniform(0, 6), r.uniform(-0.07, 0.07), r.uniform(-0.13, 0.13)
        wander = lambda *p, s=0: float(noise([p], seed + s)[0])
        us, ts = np.linspace(0, 1, n + 1), np.linspace(0, 1, rows + 1) ** 1.15
        for tail in (False, True) if kind == "thrown" else (False,):
            end = foot if not tail else top - (top - foot) * r.uniform(0.35, 0.8)
            grid, uv, tone = [], [], []
            for u in us:
                line, flat, shade = [], [], []
                for t in ts:
                    bunch = (1 - t) ** 1.4 if kind == "hooks" else 0.0
                    bend = 2 * pi * folds * u + phase + 1.5 * bunch * sin(2 * pi * hooks * u) + 2.4 * wander(u * wide * 1.4, t * 0.8, 0.3)
                    size = deep * (0.30 + 0.90 * t ** 0.7) * (0.90 + 0.75 * wander(u * wide * 2.4, 5.0, t * 0.9, s=1))
                    # It draws in where the folds are deep, and no edge is straight.
                    x = wide * (0.5 + (u - 0.5) * (1 - 0.10 * t + 0.05 * wander(t * 2.1, 3.0, 0.0 if u < 0.5 else 8.0, s=2))) + lean * t ** 1.5 + 0.018 * sin(2 * bend) * t
                    y = top + (end - top) * t
                    if kind == "hooks":
                        y -= 0.085 * abs(sin(pi * hooks * u)) ** 0.8 * (1 - t) ** 3
                    if t == 1:
                        y += tilt * (u - 0.5) * 2 + (0.05 if kind != "rag" else 0.07) * wander(u * wide * (2.0 if kind != "rag" else 3.5), 9.0, 0.0)
                    z = size * sin(bend) + 0.04 * t * wander(u * 2, 1.0, 4.0, s=3)
                    if kind == "thrown":
                        z = z * min(1, 3 * t) + (0.045 if not tail else -0.045) * min(1, 6 * t)
                        y += 0.035 * (1 - min(1, 6 * t))
                    line.append(f.at(x, y, z))
                    flat.append((wide * u * 1.25, (top - end) * t))
                    # The dye has gone from the backs of the folds, and the hem has dragged in the dirt.
                    light = 0.50 + 0.58 * (0.5 + 0.5 * sin(bend)) ** 0.9 if kind != "thrown" else 0.60 + 0.48 * (0.5 + 0.5 * sin(bend)) ** 0.9
                    shade.append(light * (1.08 - 0.10 * t) * (1 - 0.34 * max(0.0, (t - 0.80) / 0.20) ** 1.5 * (kind != "rag")))
                grid.append(line), uv.append(flat), tone.append(shade)
            self.sheet(grid, uv, tone)
        if kind == "hooks":
            # An iron ring at every hook, round the pole.
            for k in range(hooks + 1):
                x = wide * k / hooks
                self.pole(f.at(x, top - 0.03, 0), f.at(x, top + 0.075, 0), 0.011, IRON * 1.6, self.iron, 3, 1.0, ends=False)
        if kind != "rag":
            v, tall = self.veil, top - foot
            v.brush, v.shift = self.wool.brush * 0.74, self.wool.shift
            v.face([f.at(0.02, foot, 0), f.at(wide * 0.96, foot, 0), f.at(wide * 0.96, top, 0), f.at(0.02, top, 0)], f.z, [(0, tall), (wide, tall), (wide, 0), (0, 0)])

    def rumple(self, f, wide, deep, high, base, over=0.0):
        """Cloth that was thrown down on a table, in f.x and f.z. With `over` it hangs that far down in front."""
        r = self.r
        self.dye(base, 0.08)
        seed = int(r.integers(1 << 30))
        us = np.linspace(-0.5, 0.5, max(6, ceil(wide / 0.10)) + 1)
        vs = np.linspace(-0.5, 0.5, max(5, ceil(deep / 0.10)) + 1)
        hang = [0.35, 0.7, 1.0] if over else []
        grid, uv, tone = [], [], []
        for u in us:
            line, flat, shade = [], [], []
            for v in [*vs, *(0.5 + q for q in hang)]:
                x, z = u * wide, min(v, 0.5) * deep
                edge = min(1.0, 4 * (0.5 - abs(u)), 4 * (min(v, 0.5) + 0.5), 1.0 if over else 4 * (0.5 - min(v, 0.5)))
                ridge = 1 - abs(float(noise([(x * 4.2, z * 5.0, 0.5)], seed)[0]))
                y = high * max(0.0, edge) * (0.25 + 0.75 * ridge ** 2) + 0.012
                fall = max(0.0, v - 0.5)
                if fall:
                    wave = float(noise([(x * 6.0, fall * 0.8, 2.0)], seed + 1)[0])
                    y, z = 0.012 - over * fall * (1 + 0.16 * float(noise([(x * 3, 0, 5)], seed)[0])), deep / 2 + 0.035 + 0.045 * wave * fall
                    ridge = 0.6 + 0.4 * wave
                x += 0.05 * float(noise([(x * 2.5, z * 2.5, 9.0)], seed + 2)[0])
                line.append(f.at(x, y, z))
                flat.append((x, z if not fall else deep / 2 + over * fall))
                shade.append(0.70 + 0.36 * ridge)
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
        flat, turn = rnd.uniform(0.88, 0.95), rnd.uniform(0, 2 * pi)
        ring = [(r * cos(2 * pi * k / n + turn), r * flat * (1 + sin(2 * pi * k / n + turn))) for k in range(n)]
        out = [f.way(0, sin(2 * pi * k / n + turn), cos(2 * pi * k / n + turn)) for k in range(n)]
        lengths = ((-long / 2, 0, 0.965, 1.0), (0, long / 2, 1.0, 0.965)) if long > 1.2 else ((-long / 2, long / 2, 0.985, 0.985),)
        slack = rnd.uniform(-0.01, 0.01, 2)
        for k in range(n):
            (z0, y0), (z1, y1) = ring[k], ring[(k + 1) % n]
            u0, u1 = 2 * pi * r * k / n, 2 * pi * r * (k + 1) / n
            a, b = out[k], out[(k + 1) % n]
            # It is thinner towards its ends, and sags a little.
            for x0, x1, s0, s1 in lengths:
                p = [f.at(x, y * s, z * s) for x, y, z, s in ((x0, y0, z0, s0), (x1, y0, z0, s1), (x1, y1, z1, s1), (x0, y1, z1, s0))]
                self.wool.face(p, a + b, [(x0, u0), (x1, u0), (x1, u1), (x0, u1)], [a, a, b, b])
        m = self.roll
        m.shift, m.brush = np.zeros(2), brush * rnd.uniform(0.55, 0.88)
        way = 1 if rnd.random() < 0.5 else -1
        for s in (-1, 1):
            at = [f.at(s * (long / 2 + slack[(s + 1) // 2] * 0.3), y * 0.965, z * 0.965) for z, y in ring]
            # Wound from another side each time, and never quite round the middle.
            a, off = rnd.uniform(0, 2 * pi), rnd.uniform(-0.05, 0.05, 2)
            spun = [((z * cos(a) - (y / flat - r) * sin(a)) / r, (z * sin(a) + (y / flat - r) * cos(a)) / r) for z, y in ring]
            m.face(at, f.x * s, [(0.5 + 0.45 * way * u + off[0], 0.5 - 0.45 * v + off[1]) for u, v in spun])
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
        rows = laid = 0
        for row in range(count):
            n = count - row
            for k in range(n):
                z = (k - (n - 1) / 2) * r * 2.06
                own = f.on(rnd.uniform(-0.12, 0.12), row * r * 1.70, z, turn=rnd.uniform(-0.8, 0.8))
                self.bolt(own, long * rnd.uniform(0.86, 1.06), r * rnd.uniform(0.95, 1.0), dyes[laid % len(dyes)])
                laid += 1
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
        n = 4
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
            # A rope sunk in the canvas shows no more than its back.
            self.tint(self.rope_batch, HEMP, 0.05)
            ts = np.linspace(0, 1, 9)
            ring = [skin(u, t) for t in ts]
            heart = f.at((u - 0.5) * long, high / 2, 0)
            outs = [unit((p - heart) - f.x * ((p - heart) @ f.x)) for p in ring]
            # The canvas is not cut so fine that it gives way here.
            ring = [p + o * 0.022 for p, o in zip(ring, outs)]
            for p, e, o, v in zip(ring, ring[1:], outs, outs[1:]):
                for s in (-1, 1):
                    side = f.x * 0.016 * s
                    self.rope_batch.face([p + side, p + o * 0.016, e + v * 0.016, e + side], o + v + f.x * s, [(0, 0), (0.02, 0), (0.02, 0.3), (0, 0.3)])

    # What they work at.

    @ware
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
        # Bright where hands and cloth have rubbed it for a hundred years.
        iron = vec(11.0, 10.4, 9.6)
        self.beam(f.at(-0.98, high + 0.050, 0.12), f.at(0.98, high + 0.050, 0.12), 0.040, 0.022, iron, m=self.iron, chip=0.005)
        for x in (-0.98, 0.98):
            # A small forged cleat on the beam at either end: here an ell begins, and there it ends.
            self.beam(f.at(x, high - 0.004, 0.12), f.at(x, high + 0.088, 0.12), 0.034, 0.055, iron, up=f.z, m=self.iron, chip=0.006)
            self.beam(f.at(x - 0.05, high + 0.004, 0.12), f.at(x + 0.05, high + 0.004, 0.12), 0.07, 0.012, iron, m=self.iron, chip=0)
        self.solid(f, (-long / 2, long / 2), (-0.4, 0.4), (0, high))

    @ware
    def board(self, f, wide, deep, high, base=None, solid=False, foot=0.0):
        """Planks on trestles, with the grain along them."""
        base = BOARD * 0.62 if base is None else base
        n = max(2, round(deep / 0.27))
        for k in range(n):
            z = -deep / 2 + deep * (k + 0.5) / n
            a, b = self.r.uniform(-0.05, 0.03), self.r.uniform(-0.03, 0.05)
            self.beam(f.at(-wide / 2 + a, high - 0.035, z), f.at(wide / 2 + b, high - 0.035 + self.r.uniform(-0.006, 0.004), z), deep / n - 0.008, 0.07, base, chip=0.010, spread=0.2)
        for x in (-wide / 2 + 0.24, wide / 2 - 0.24):
            for s in (-1, 1):
                self.beam(f.at(x, foot, s * deep * 0.46), f.at(x, high - 0.07, s * deep * 0.32), 0.09, 0.09, base * 0.85, chip=0.010, spread=0.1)
            self.beam(f.at(x, high * 0.42, -deep * 0.42), f.at(x, high * 0.42, deep * 0.42), 0.06, 0.09, base * 0.85, chip=0)
        if solid:
            self.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (foot, high))

    @ware
    def chest(self, f, wide=0.95, deep=0.5, high=0.5, solid=True):
        """An oak chest with iron bands."""
        base = OAK * 1.05
        for k in range(2):
            self.beam(f.at(-wide / 2, high * (0.25 + 0.42 * k), 0), f.at(wide / 2, high * (0.25 + 0.42 * k), 0), deep, high * 0.41, base, chip=0.012, spread=0.1)
        self.beam(f.at(-wide / 2 - 0.02, high * 0.93, 0), f.at(wide / 2 + 0.02, high * 0.93, 0), deep + 0.04, high * 0.13, base * 1.15, chip=0.018)
        for x in (-wide * 0.33, wide * 0.33):
            self.beam(f.at(x, 0.02, deep / 2 + 0.004), f.at(x, high * 0.98, deep / 2 + 0.026), 0.05, 0.012, IRON * 1.2, up=f.z, m=self.iron, chip=0)
            self.beam(f.at(x, high + 0.002, -deep / 2), f.at(x, high + 0.002, deep / 2 + 0.03), 0.05, 0.010, IRON * 1.2, m=self.iron, chip=0)
        if solid:
            self.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (0, high))

    def small_wheel(self, f, r, base, spokes=6):
        n = 14
        for k in range(n):
            a, b = 2 * pi * k / n, 2 * pi * (k + 1) / n
            self.beam(f.at(r * cos(a), r * sin(a), 0), f.at(r * cos(b), r * sin(b), 0), 0.07, 0.055, base, up=f.z, chip=0, spread=0.05, ends=False)
        for k in range(spokes):
            a = pi * k / spokes * 2
            self.beam(f.at(0.05 * cos(a), 0.05 * sin(a), 0), f.at(r * cos(a) * 0.95, r * sin(a) * 0.95, 0), 0.04, 0.035, base, up=f.z, chip=0, ends=False)
        self.pole(f.at(0, 0, -0.07), f.at(0, 0, 0.07), 0.065, np.asarray(base) * 0.8, n=7, thin=1.0)

    @ware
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

    @ware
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

    @contextmanager
    def aside(self):
        """What the dice make here is not laid out, so that they fall as before for what comes after it."""
        old, solids = self.batches, len(self.solids)
        self.batches = {name: Raised(tile, self) for name, tile in self.TILES.items()}
        if old["oak"] is old["ware"]:
            self.batches["oak"] = self.batches["ware"]
        yield
        self.batches = old
        del self.solids[solids:]

    def cap(self, f, base, r=0.115, slump=16.0):
        """A soft round cap of felt: a brim turned up, paler within, and a crown that sinks to one side with the stalk
        that they all have."""
        self.dye(base * 1.18, 0.05)
        self.lathe(self.wool, f, [(r * 0.90, 0.0), (r * 1.10, 0.006), (r * 1.16, 0.048), (r * 0.98, 0.040)], 11)
        self.dye(base, 0.07)
        crown = f.on(0.014, 0.022, 0, roll=slump)
        self.lathe(self.wool, crown, [(r * 0.96, 0.0), (r * 1.08, 0.050), (r * 0.98, 0.088), (r * 0.58, 0.112), (0.010, 0.114), (0.008, 0.140), (0.0, 0.141)], 11)

    def hose(self, f, long, over, base, foot=1):
        """One leg of a pair, flat on a table: the hip is at the back, and the foot hangs over the edge, which is where f.z
        is 0. `foot` is the side that its toes point to."""
        shape = ((0.0, 0.115, 0.0), (0.18, 0.105, 0.0), (0.42, 0.078, 0.0), (0.55, 0.070, 0.004), (0.70, 0.066, 0.006), (0.86, 0.044, 0.0), (0.93, 0.056, 0.018), (1.0, 0.040, 0.050))
        self.dye(base, 0.06)
        bend, grid, uv, tone = self.r.uniform(-0.03, 0.03), [], [], []
        for u in (-1.0, -0.55, 0.0, 0.55, 1.0):
            line, flat, shade = [], [], []
            for t, half, toe in shape:
                run = t * long - (long - over)
                x = u * half + toe * foot + bend * t
                thick = 0.006 + 0.020 * (1 - u * u)
                line.append(f.at(x, thick, run) if run < 0 else f.at(x, 0.004 - run, thick))
                flat.append((u * half, t * long)), shade.append(1.0 - 0.22 * u * u - (0.10 if run > 0 else 0))
            grid.append(line), uv.append(flat), tone.append(shade)
        self.sheet(grid, uv, tone)

    @ware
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

    def bent(self, points, wide, high, base, up=UP, chip=0.02, spread=0.08, ends=(True, True), thin=1.0, cuts=3):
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
        if self.cored() and min(wide, high) >= 0.17:
            # In three pieces, and so much thinner that no bend of them comes out of the timber.
            at = lambda t: np.array([np.interp(t * run[-1], run, p[:, j]) for j in range(3)])
            ts = np.linspace(0, 1, min(cuts + 1, len(p)))
            line = np.array([at(t) for t in ts])
            off = max(float(np.linalg.norm(q - np.array([np.interp(t, ts, line[:, j]) for j in range(3)]))) for q, t in zip(p, run / run[-1]))
            boxes = []
            for q, t in zip(line, ts):
                j = int(np.argmin(np.abs(run / run[-1] - t)))
                size = 1 + (thin - 1) * t
                x, y = (w - c / 2 - 0.005) * size, max(0.03, (h - c / 2 - 0.005) * size - off)
                across = unit(np.cross(way[j], up))
                over = np.cross(across, way[j])
                boxes.append([q + across * i * x + over * k * y for i, k in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
            self.box(boxes, ts * run[-1])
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
                m.face(rows[j], way[j] * sign, [(0.10 * x, 0.10 * y) for x, y in ring])
        m.brush = old

    def swelling(self, points, sizes, base, up, chip=0.035, spread=0.10):
        """A squared timber in one piece that is broader in some places than in others."""
        m = self.oak
        self.tint(m, base, spread)
        p = np.array(points, float)
        axis = unit(p[-1] - p[0])
        across = unit(np.cross(axis, up))
        over = np.cross(across, axis)
        rows = []
        for q, size in zip(p, sizes):
            w, c = size / 2, chip
            ring = [(-w + c, -w), (w - c, -w), (w, -w + c), (w, w - c), (w - c, w), (-w + c, w), (-w, w - c), (-w, -w + c)]
            rows.append([q + across * x + over * y for x, y in ring])
        run = [float(np.linalg.norm(q - p[0])) for q in p]
        if self.cored():
            half = min(sizes) / 2 - chip / 2 - 0.004
            self.box([[q + across * i * half + over * j * half for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for q in (p[0], p[-1])], (0.0, run[-1]))
        side = 0.0
        for k in range(8):
            step = float(np.linalg.norm(rows[0][(k + 1) % 8] - rows[0][k]))
            mean = unit((rows[0][k] + rows[0][(k + 1) % 8]) / 2 - p[0])
            for j in range(len(p) - 1):
                m.face([rows[j][k], rows[j][(k + 1) % 8], rows[j + 1][(k + 1) % 8], rows[j + 1][k]], mean,
                       [(side, -run[j]), (side + step, -run[j]), (side + step, -run[j + 1]), (side, -run[j + 1])])
            side += step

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
