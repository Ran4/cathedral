"""The houses of Maren's Green that the plan does not have: the fish hall with the lofts of the boat-families over
it, the smoke sheds behind it, and the open gate of the warehouse on the other side of the lane.

Metres, Y up over the floor of the warehouse, which is that of the square. (0, 0) is (-214, -255) in the plan.
"""
from math import cos, pi, sin

import numpy as np

import far
import wares
from fronts import LIMES, NIGHT, PLASTER, Framer, flake, hatch
from glaziers import WARM, Room, lantern
from kit import UP, Arch, Frame, Kit, Mason, Side, unit, vec
from square import OLD, SACKING
from wares import colour

PLACE = (-214.0, -255.0)
STONE = vec(0.62, 0.55, 0.45)
OAK = vec(1.55, 1.42, 1.24)
TAR = vec(0.42, 0.36, 0.31)


def face(way, at):
    """An upright plane at `at` that looks north (-Z), south, east (+X) or west. Along it one counts X or Z."""
    if way in "ns":
        return Side((0, 0, at), (1, 0, 0), (0, 0, -1 if way == "n" else 1))
    return Side((at, 0, 0), (0, 0, 1), (1 if way == "e" else -1, 0, 0))


def evening(k, root, tip, drop, strong):
    """A lantern on an arm of oak, which hangs `drop` under its tip. It burns with those of the Wickmarket, from when
    the sun leaves the street until it is back, and `lit` is their glass."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    k.beam(root, tip, 0.07, 0.10, OLD * 0.3, chip=0)
    f = Frame()
    f.o = tip + (root - tip) * 0.08 / np.linalg.norm(tip - root) - UP * drop
    iron, half, high = (1.3, 1.1, 1.0), 0.085, 0.27
    k.pole(f.at(0, high / 2 + 0.05, 0), f.at(0, drop - 0.04, 0), 0.010, iron, k.iron, 3, 1.0, ends=False)
    k.lathe(k.iron, f, [(half * 1.55, high / 2), (0.0, high / 2 + 0.12)], 6)
    k.lathe(k.iron, f, [(0.0, -high / 2 - 0.03), (half * 1.45, -high / 2 - 0.03), (half * 1.45, -high / 2)], 6)
    for i in range(4):
        x, z = half * 1.05 * cos(pi / 4 + pi / 2 * i), half * 1.05 * sin(pi / 4 + pi / 2 * i)
        k.pole(f.at(x, -high / 2, z), f.at(x, high / 2, z), 0.009, iron, k.iron, 3, 1.0, ends=False)
    k.lathe(k.batches["lit"], f, [(half * 0.86, -high / 2), (half * 0.92, high / 2)], 6)
    k.told.append(("evening", *f.o, 7.5, strong))


class Hall(Room):
    """A room with more than one fire or lamp in it, from `x[0]` to `x[1]` along the wall."""

    def __init__(self, k, s, x, top, deep, wall, lamps, r):
        self.k, self.s, self.u, self.r = k, s, 0.0, r
        self.x, self.top, self.deep, self.wall, self.lamps, self.solids = x, top, deep, wall, lamps, []

    def light(self, p, n):
        p, shut, sum_ = np.asarray(p, float), 1.0, 0.0
        for axis, wall in ((0, self.x[0]), (0, self.x[1]), (1, 0.0), (1, self.top), (2, self.deep)):
            if abs(n[axis]) < 0.7:
                shut *= 1 - 0.45 * np.exp(-abs(p[axis] - wall) / 0.35)
        for at, power in self.lamps:
            to = at - p
            sum_ += power * 1.3 * (max(0.0, float(unit(to) @ n)) * 0.92 + 0.08) / (0.2 + float(to @ to)) ** 1.25
        return sum_ * shut + 0.010 * shut

    def paint(self, p, n):
        """The same for a thing in the room, by its place and its way in the world."""
        q = p - self.s.o
        at = vec(q @ self.s.along, q[1], -(q @ self.s.out))
        way = vec(n @ self.s.along, n[1], -(n @ self.s.out))
        # It glows a little on the side away from the fire as well, thin and full of oil as it is.
        return WARM * (self.light(at, way) + 0.6 * self.light(at, -way) + 0.01) * 12.0

    def shell(self, holes, step=0.55, beams=0.9, open_=()):
        """Floor, walls, ceiling and beams, and the inside of the front wall round its `holes`, as (u0, u1, y0, y1).
        `open_` are those in the wall at the right end, by how far in they are."""
        (a, b), t, d, w = self.x, self.top, self.deep, self.wall
        self.quad(((a, 0, d), (b, 0, d), (b, t, d), (a, t, d)), (0, 0, -1), 0.95, step)
        self.quad(((a, 0, w), (a, 0, d), (a, t, d), (a, t, w)), (1, 0, 0), 0.85, step)
        ds, hs = sorted({w, d, *(e for h in open_ for e in h[:2])}), sorted({0.0, t, *(e for h in open_ for e in h[2:])})
        for d0, d1 in zip(ds, ds[1:]):
            for y0, y1 in zip(hs, hs[1:]):
                if not any(h[0] < (d0 + d1) / 2 < h[1] and h[2] < (y0 + y1) / 2 < h[3] for h in open_):
                    self.quad(((b, y0, d0), (b, y0, d1), (b, y1, d1), (b, y1, d0)), (-1, 0, 0), 0.85, step)
        for d0, d1, y0, y1 in open_:
            for y, way in ((y0, 1), (y1, -1)):
                self.quad(((b, y, d0), (b + 0.40, y, d0), (b + 0.40, y, d1), (b, y, d1)), (0, way, 0), 0.7, 0.7)
            for e, way in ((d0, 1), (d1, -1)):
                self.quad(((b, y0, e), (b + 0.40, y0, e), (b + 0.40, y1, e), (b, y1, e)), (0, 0, way), 0.7, 0.7)
        self.quad(((a, 0, 0.0), (b, 0, 0.0), (b, 0, d), (a, 0, d)), (0, 1, 0), 0.55, step)
        self.quad(((a, t, w), (b, t, w), (b, t, d), (a, t, d)), (0, -1, 0), 0.32, step)
        us, ys = sorted({a, b, *(e for h in holes for e in h[:2])}), sorted({0.0, t, *(min(e, t) for h in holes for e in h[2:])})
        for u0, u1 in zip(us, us[1:]):
            for y0, y1 in zip(ys, ys[1:]):
                if u1 - u0 > 1e-3 and y1 - y0 > 1e-3 and not any(h[0] < (u0 + u1) / 2 < h[1] and h[2] < (y0 + y1) / 2 < h[3] for h in holes):
                    self.quad(((u0, y0, w), (u1, y0, w), (u1, y1, w), (u0, y1, w)), (0, 0, 1), 0.7, 0.7)
        for u0, u1, y0, y1 in holes:
            y1 = min(y1, t)
            for x, way in ((u0, 1), (u1, -1)):
                self.quad(((x, y0, 0.05), (x, y0, w), (x, y1, w), (x, y1, 0.05)), (way, 0, 0), 0.8, 0.7)
            self.quad(((u0, y1, 0.05), (u1, y1, 0.05), (u1, y1, w), (u0, y1, w)), (0, -1, 0), 0.5, 0.7)
        for e in np.arange(a + 0.5, b - 0.2, beams):
            self.box((e, e + 0.16), (t - 0.2, t), (w, d), 0.36, skip="ubf", step=1.3)


class Home:
    """A house of its own: a box in the plan, with storeys that go out over the one below on the sides that
    are seen. `feet` are the feet of the storeys, `outs` how far each goes out by side."""

    def __init__(self, k, r, x, z, feet, eave, rise, outs, seen, lime, oak, tiles=(1, 1, 1), boarded=(), back=0.0):
        self.k, self.r, self.x, self.z, self.feet, self.eave, self.rise = k, r, x, z, feet, eave, rise
        self.outs, self.seen, self.lime, self.oak, self.tiles, self.boarded = outs, seen, lime, oak, np.asarray(tiles, float), boarded
        self.wood = Framer(k, Mason(k), True)
        self.wood.grid = 1.7
        self.back = back

    def box(self, n):
        """The walls of a storey: x0, x1, z0, z1. Below the first is the ground floor."""
        out = lambda way: self.outs[way][n] if n >= 0 and way in self.outs else 0.0
        return self.x[0] - out("w"), self.x[1] + out("e"), self.z[0] - out("n"), self.z[1] + out("s")

    def side(self, way, n):
        x0, x1, z0, z1 = self.box(n)
        s = face(way, dict(n=z0, s=z1, e=x1, w=x0)[way])
        return s, (x0, x1) if way in "ns" else (z0, z1)

    def storeys(self, windows):
        """`windows` gives those of a storey on a side, as (middle, foot over the floor, breadth, height, kind)."""
        k, r, wood = self.k, self.r, self.wood
        for n, foot in enumerate(self.feet):
            head = self.feet[n + 1] if n + 1 < len(self.feet) else self.eave - 0.1
            for way in self.seen:
                s, u = self.side(way, n)
                before, _ = self.side(way, n - 1)
                step = float((s.o - before.o) @ s.out)
                sill = foot
                if step > 0.05:
                    sill = foot + 0.22
                    wood.jetty(before, u, foot, step, 1.15, base=self.oak * 0.9, drop=0.75 if n else 0.62, every=2)
                    if n:
                        self.under(before, u, foot, step)
                holes = [(c, sill + f, w, h, kind) for c, f, w, h, kind in windows.get((way, n), ())]
                if n in self.boarded:
                    wood.boards(s, u, (sill - 0.1, head), [(c - w / 2, c + w / 2, f, f + h) for c, f, w, h, _ in holes], self.oak * r.uniform(0.75, 0.95))
                    for c, f, w, h, kind in holes:
                        wood.window(s, c, f, w, h, kind, self.oak)
                else:
                    braces = []
                    for e, to in ((u[0] + 0.2, 1), (u[1] - 0.2, -1)):
                        if not any(abs(e + to * 0.5 - c) < w / 2 + 0.62 for c, _, w, _, _ in holes):
                            braces.append((e + to * 0.95, sill + 0.2, e, sill + 1.25) if r.random() < 0.6 else (e, head - 1.0, e + to * 0.9, head - 0.18))
                    wood.framed(s, u, (sill, head), holes, 0.92, joined=True, mid=sill + 0.62 if r.random() < 0.45 else None, braces=braces, base=self.oak, lime=self.lime * r.uniform(0.92, 1.05), seed=int(r.integers(90)))
                for c, f, w, h, kind in holes:
                    self.glass(s, c, f, w, h, kind)

    def under(self, s, u, y, step):
        self.wood.dark(s, u, (y - 0.02, y + 0.22), 0.02)

    def glass(self, s, c, f, w, h, kind):
        """Old glass is nearly black by day. A bar of oak down and one across."""
        k = self.k
        if kind == "open":
            return
        k.dark.brush = colour((0.020, 0.024, 0.026))
        k.dark.quad(s.at(c - w / 2, f, -0.085), s.at(c + w / 2, f, -0.085), s.at(c + w / 2, f + h, -0.085), s.at(c - w / 2, f + h, -0.085), normal=s.out)
        k.plain(k.oak, s.frame(c, f, 0), (-0.022, 0.022), (0, h), (-0.085, -0.045), self.oak * 0.8, skip="bdu")
        k.plain(k.oak, s.frame(c, f, 0), (-w / 2, w / 2), (h * 0.62, h * 0.62 + 0.045), (-0.085, -0.05), self.oak * 0.8, skip="blr", grain=0)

    def roof(self, brow=0.28, over=(0.42, 0.42), ends="ns", hung=None):
        """A ridge from north to south, with a gable at each of `ends`. `over` is how far the tiles go past the
        walls to the west and the east."""
        k, r, wood = self.k, self.r, self.wood
        x0, x1, z0, z1 = self.box(len(self.feet) - 1)
        mid, half, peak = (x0 + x1) / 2, (x1 - x0) / 2, self.eave + self.rise
        slope = self.rise / half
        z0, z1 = z0 - brow * ("n" in ends), z1 + brow * ("s" in ends)
        for way, at in (("n", z0), ("s", z1)):
            if way in ends:
                s = face(way, at)
                if brow:
                    before, u = self.side(way, len(self.feet) - 1)
                    wood.jetty(before, u, self.eave - 0.2, brow, 1.2, base=self.oak * 0.9, high=0.2, drop=0.4, knees=False)
                self.gable(s, mid, half, peak, len(self.feet) in self.boarded)
        near, far_, roofs = z0 - 0.40 * ("n" in ends), z1 + 0.36 * ("s" in ends), {}
        for way, more in ((-1, over[0]), (1, over[1])):
            e = mid + way * (half + more)
            low = self.eave - more * slope + 0.05
            roofs[way] = wood.slope(vec(e, low, near), vec(e, low, far_), vec(mid, peak + 0.06, far_), vec(mid, peak + 0.06, near), sag=0.09, step=1.5, rolls=0.6, base=self.tiles, seed=int(r.integers(90)), verge="lr")
            for end, at in (("n", z0), ("s", z1)):
                if end in ends:
                    wood.brace(face(end, at).moved(0.30), (e, low - 0.10), (mid, peak - 0.04), 0.24, 0.06, self.oak * 0.85)
        # From the north to the south: the way out of a wall that looks south.
        wood.seated_ridge(Side((0, 0, 0), (1, 0, 0), (0, 0, 1)), mid, roofs, (near, far_), self.tiles, (0.7, 0.85), 3)
        return mid, peak

    def gable(self, s, mid, half, peak, boards):
        k, r, wood, eave = self.k, self.r, self.wood, self.eave
        up = lambda u: eave + (peak - eave) * (1 - abs(u - mid) / half)
        if boards:
            k.dark.brush = NIGHT * 0.5
            k.dark.face([s.at(mid - half, eave, -0.045), s.at(mid + half, eave, -0.045), s.at(mid, peak, -0.045)], s.out, [(0, 0)] * 3)
            at = mid - half
            while at < mid + half - 0.02:
                to = min(at + r.uniform(0.2, 0.33), mid + half)
                k.tint(k.oak, self.oak * 0.8, 0.22)
                d = r.uniform(-0.03, 0.0)
                q = [(at + 0.005, eave), (to - 0.005, eave), (to - 0.005, up(to)), (at + 0.005, up(at))]
                k.oak.face([s.at(*e, d) for e in q], s.out, [(e[0], -e[1]) for e in q])
                at = to
        else:
            k.plaster.brush, k.plaster.shift = self.lime * 0.95, r.uniform(0, 1, 2)
            k.plaster.face([s.at(mid - half, eave, -0.055), s.at(mid + half, eave, -0.055), s.at(mid, peak, -0.055)], s.out, [(mid - half, -eave), (mid + half, -eave), (mid, -peak)], tones=[0.85, 0.85, 1.0])
            for t in (0.0, -0.34, 0.34, -0.66, 0.66):
                wood.stud(s, mid + half * t, (eave, up(mid + half * t) + 0.05), 0.17, 0.15, self.oak)
            y = eave + (peak - eave) * 0.45
            wood.rail(s, (mid - half * 0.55, mid + half * 0.55), y, 0.15, 0.14, self.oak, -0.004)
        wood.rail(s, (mid - half, mid + half), eave + 0.08, 0.2, 0.2, self.oak, 0.015)


def stone_wall(k, s, u, y, holes=(), base=(1, 1, 1), seed=3):
    """A wall of the city's fieldstone, black with damp at its foot."""
    k.stone.shift = np.zeros(2)
    Mason(k).wall(k.stone, s, u, y, holes, 1.5, base=np.asarray(base, float), foot=y[0], seed=seed)


def steps(k, f, wide, rises, r):
    """Worn steps up to a floor. The highest lies against the wall behind the frame."""
    n = len(rises)
    for i, top in enumerate(rises):
        z = 0.34 * (n - i)
        at = -wide / 2
        while at < wide / 2 - 0.05:
            to = min(at + r.uniform(0.75, 1.2), wide / 2)
            to = wide / 2 if wide / 2 - to < 0.4 else to
            k.block(f, (at + 0.004, to - 0.004), (-0.2, top + r.uniform(-0.012, 0.006)), (z - 0.34 if i == n - 1 else z - 0.36, z), STONE * r.uniform(0.85, 1.15), 0.03, skip="db")
            at = to
        k.solid(f, (-wide / 2, wide / 2), (0, z), (-0.3, top))


def seams(k, a, b, way, tone, r):
    """The wall of a higher house over the roof of a lower one beside it."""


def stack(k, x, z, foot, top, size, base, pots, r):
    """A chimney of coursed stone with a broad cap and pots of clay."""
    f, y, n = Frame(x, z, 0), foot, 0
    k.cut.shift = np.zeros(2)
    while y < top - 0.45:
        to = min(y + r.uniform(0.26, 0.40), top - 0.40)
        w, d = size[0] / 2 + 0.018 * (n % 2), size[1] / 2 + 0.018 * (n % 2)
        k.plain(k.cut, f, (-w, w), (y, to), (-d, d), base * r.uniform(0.78, 1.12), skip="d" if n % 2 else "du")
        y, n = to, n + 1
    w, d = size[0] / 2, size[1] / 2
    k.plain(k.cut, f, (-w - 0.09, w + 0.09), (top - 0.40, top - 0.24), (-d - 0.09, d + 0.09), base * 0.95)
    k.plain(k.cut, f, (-w - 0.02, w + 0.02), (top - 0.24, top), (-d - 0.02, d + 0.02), base * 0.8, skip="d")
    for i in range(pots):
        k.tint(k.tile, vec(0.95, 0.80, 0.66), 0.08)
        k.lathe(k.tile, f.on((i - (pots - 1) / 2) * 0.38, top - 0.02, 0), [(0.15, 0), (0.12, 0.32), (0.145, 0.42), (0.10, 0.42), (0.09, 0.2)], 8)


def lofts(k, r):
    """The row along the lane to the bridge. The first house is the corner, tall and narrow."""
    lime = lambda i, t: LIMES[i] / PLASTER * t
    oak = OLD * 0.70 * vec(0.95, 0.97, 0.98)
    ochre = vec(0.47, 0.385, 0.26) / PLASTER
    lattice = lambda *rows: [(c, 0.80, w, h, "lattice") for c, w, h in rows]
    one = Home(k, r, (-13.6, -8.0), (14.0, 24.0), [3.45, 6.15, 8.75], 11.4, 3.7, dict(n=(0.85, 1.30, 1.62), e=(0.80, 1.20, 1.45)), "nes", ochre, oak * 0.95, (0.95, 0.90, 0.82), (3,))
    one.storeys({
        ("s", 1): lattice((-11.8, 0.70, 1.0), (-8.6, 0.66, 1.0)),
        ("s", 2): lattice((-11.2, 0.66, 1.0), (-10.4, 0.66, 1.0)),
        ("n", 0): lattice((-11.85, 0.72, 1.15), (-11.0, 0.72, 1.15), (-9.0, 0.72, 1.15)),
        ("n", 1): lattice((-12.2, 0.70, 1.1), (-9.9, 0.70, 1.1), (-9.05, 0.70, 1.1)),
        ("n", 2): lattice((-10.7, 0.70, 1.1), (-9.85, 0.70, 1.1)) + [(-12.4, 0.8, 0.62, 1.0, "lattice")],
        ("e", 0): lattice((15.6, 0.70, 1.1), (16.45, 0.70, 1.1), (21.6, 0.70, 1.1)),
        ("e", 1): lattice((15.2, 0.70, 1.1), (18.8, 0.70, 1.1), (19.65, 0.70, 1.1), (22.6, 0.62, 1.0)),
        ("e", 2): lattice((16.0, 0.68, 1.05), (16.85, 0.68, 1.05), (21.2, 0.68, 1.05)),
    })
    one.roof(0.26, (0.10, 0.42), "ns")
    # Under the corner that leans out over the square, for what is sold at its foot.
    evening(k, (-8.05, 3.22, 14.05), (-7.22, 3.22, 13.22), 0.42, 0.9)
    two = Home(k, r, (-18.8, -13.6), (14.0, 24.0), [3.60, 6.30], 9.0, 3.1, dict(n=(0.62, 1.02)), "ns", lime(1, 1.25), oak * 1.1, (0.86, 0.90, 0.80), (1,))
    two.storeys({
        ("n", 0): lattice((-17.3, 0.70, 1.05), (-16.45, 0.70, 1.05), (-14.7, 0.70, 1.05)),
        ("n", 1): [(-16.2, 0.30, 1.35, 1.65, "open")] + lattice((-14.5, 0.62, 0.95)),
    })
    two.roof(0.42, (0.0, 0.0), "ns")
    three = Home(k, r, (-24.0, -18.8), (14.0, 20.4), [3.25, 5.95, 8.45], 10.9, 3.4, dict(n=(0.90, 1.32, 1.60), w=(0.55, 0.95, 1.25)), "nws", lime(0, 1.25), oak, (1.0, 0.92, 0.86), (0,))
    three.storeys({
        ("n", 0): lattice((-22.9, 0.70, 1.1), (-20.9, 0.70, 1.1), (-20.05, 0.70, 1.1)),
        ("n", 1): lattice((-23.2, 0.70, 1.1), (-22.35, 0.70, 1.1), (-20.1, 0.70, 1.1)),
        ("n", 2): lattice((-22.6, 0.70, 1.05), (-21.75, 0.70, 1.05), (-20.0, 0.62, 1.0)),
        ("w", 0): lattice((15.6, 0.70, 1.1), (18.6, 0.70, 1.1)),
        ("w", 1): lattice((15.4, 0.70, 1.1), (16.25, 0.70, 1.1), (18.9, 0.70, 1.1)),
        ("w", 2): lattice((16.4, 0.70, 1.05), (17.25, 0.70, 1.05)),
    })
    three.roof(0.24, (0.40, 0.08), "ns")
    # What stands over the lower roof in the middle, and the wall to the yard behind them.
    side = lambda way, at, u, y, tone: Mason(k).wall(k.plaster, face(way, at), u, y, (), 1.8, base=tone, top=y[1], seed=5)
    side("w", -13.62, (14.0 - 1.6, 24.0), (8.3, 11.4), one.lime * 0.8)
    side("e", -18.78, (14.0 - 1.6, 20.4), (8.3, 10.9), three.lime * 0.8)
    for x, z1, home in (((-13.6, -8.0), 24.0, one), ((-18.8, -13.6), 24.0, two)):
        side("s", z1 - 0.06, x, (0.0, home.feet[0] + 0.3), home.lime * 0.72)
    # The third is shorter than the one beside it. Its back stands on stone, and so does what one sees of the other's side.
    wood, bare = two.wood, face("w", -18.8)
    stone_wall(k, face("s", 20.4), (-24.0, -18.8), (-0.9, three.feet[0]), (), vec(0.88, 0.86, 0.82), 15)
    hatch(k, face("s", 20.4), -21.6, 1.15, 1.1, 1.0, r)
    stone_wall(k, bare, (20.4, 24.0), (-0.9, two.feet[0]), (), vec(0.88, 0.86, 0.82), 16)
    for y in ((two.feet[0], two.feet[1]), (two.feet[1], two.eave)):
        wood.framed(bare, (20.4, 24.0), y, [], 0.92, joined=True, mid=None, braces=[(20.65, y[0] + 1.2, 21.55, y[0] + 0.2)], base=two.oak, lime=two.lime * 0.92, seed=23)
    # A balcony under the upper hatch of the first, as wide as one man, with washing over its rail.
    s = face("n", 14.0 - 1.30)
    wood = one.wood
    wood.jetty(s, (-13.7, -10.3), 6.62, 0.95, 1.0, base=oak, high=0.16, drop=0.6)
    out = s.moved(0.92)
    wood.balustrade(out, (-13.7, -10.3), 6.80, 0.92, oak * 1.05, 0.26, boards=True)
    for x in (-13.7, -10.3):
        end = Side((x, 0, s.o[2]), s.out, (-1 if x < -12 else 1, 0, 0))
        wood.balustrade(end, (0.0, 0.92), 6.80, 0.92, oak * 1.05, 0.26, boards=True)
        wood.stud(out, x, (6.75, 8.45), 0.11, 0.11, oak)
    wood.rail(out, (-13.75, -10.25), 8.50, 0.12, 0.12, oak)
    # Stacks with smoke in them, tall enough to draw over the roofs.
    for x, z, foot, top, pots in ((-9.1, 19.2, 12.3, 17.0, 2), (-22.4, 18.2, 11.4, 15.9, 1), (-15.9, 21.6, 10.6, 13.9, 1)):
        stack(k, x, z, foot, top, (0.85, 0.7), STONE * 1.1, pots, r)
        k.told.append(("chimney", x, top + 0.6, z))
    return one, two, three


FLOOR = 0.50
# How far along the wall of the warehouse the middle of its gate is.
GATE_AT = 24.0


def fish_hall(k, r):
    """Under the first two lofts: one floor of stone half a metre over the lane, open between its piers, with a
    fire at either end and eels under all of the ceiling."""
    s = face("n", 14.0)
    f = Side((0, FLOOR, 14.0), (1, 0, 0), (0, 0, -1))
    (a, b), top = (-18.3, -8.45), 2.82
    lamps = [(vec(-16.6, 0.55, 5.1), 2.6), (vec(-10.0, 0.55, 4.6), 2.2), (vec(-13.4, 1.9, 1.6), 0.55)]
    room = Hall(k, f, (a, b), top, 6.0, 0.42, lamps, r)
    counter, door = (-13.05, -8.65, 0.92, 2.70), (-18.0, -14.2, 0.0, 2.70)
    room.shell([counter, door], 0.7, 1.1, open_=((1.1, 4.7, 0.92, 2.45),))
    k.glow.shift = np.zeros(2)
    for x, d in ((-16.6, 5.1), (-10.0, 4.6)):
        room.box((x - 0.95, x + 0.95), (0, 0.24), (d - 0.34, d + 0.34), 0.7, skip="d", step=0.4)
        for _ in range(18):
            heat, size = r.uniform(0.6, 1.7), r.uniform(0.03, 0.07)
            k.plain(k.glow, f.frame(x + r.uniform(-0.8, 0.8), 0.24, -(d + r.uniform(-0.24, 0.24))).on(turn=r.uniform(0, 90)), (-size, size), (-0.02, size), (-size, size), (heat, 0.17 * heat * heat, 0.012 * heat), skip="d", spread=0)
        k.told.append(("fire", *f.at(x, 0.24, -d), 0.55, 0.30))
        room.solids.append(((x - 0.95, x + 0.95), (d - 0.34, d + 0.34), (0, 0.5)))
        for z in (-0.42, 0.0, 0.42):
            wares.pole_of_fish(k, f.at(x - 1.5, 2.36, -(d + z)), f.at(x + 1.5, 2.36, -(d + z)), r, "both", 0.19, room.paint, k.hearth, look=f.out)
            room.box((x - 1.55, x + 1.55), (2.34, 2.39), (d + z - 0.025, d + z + 0.025), 0.3, skip="lrb", step=0.9)
    # The gutting boards down the middle, a post, tubs and what has been brought in.
    room.box((-13.0, -11.2), (0.80, 0.87), (2.6, 3.5), 0.7, step=0.45)
    for x in (-12.85, -11.45):
        room.box((x, x + 0.1), (0, 0.8), (2.75, 3.35), 0.45, skip="ud", step=0.8)
    room.solids.append(((-13.0, -11.2), (2.6, 3.5), (0, 0.9)))
    for x, d, w, h in ((-13.95, 5.45, 0.42, 0.75), (-13.35, 5.2, 0.34, 0.55), (-8.95, 1.5, 0.36, 0.6), (-17.9, 2.0, 0.34, 0.8), (-17.85, 2.75, 0.34, 0.5)):
        room.box((x - w, x + w), (0, h), (d - w, d + w), 0.6, skip="d", step=0.4)
        room.solids.append(((x - w, x + w), (d - w, d + w), (0, h)))
    # Outside: the foot of stone, the piers, a beam over all of it, and the counter.
    stone_wall(k, s, (-13.6, -8.0), (-0.9, 3.45), [(counter[0], counter[1], FLOOR + counter[2], FLOOR + counter[3])], vec(1.0, 0.97, 0.92))
    stone_wall(k, s, (-18.8, -13.6), (-0.9, 3.60), [(door[0], door[1], FLOOR, FLOOR + door[3])], vec(0.92, 0.90, 0.86))
    east = face("e", -8.0)
    stone_wall(k, east, (14.0, 24.0), (-0.9, 3.45), [(15.1, 18.7, FLOOR + 0.92, FLOOR + 2.45)], vec(1.0, 0.97, 0.92), 6)
    tone = OAK * 0.30
    for s_, u0, u1, y0, y1 in ((s, *counter), (s, *door), (east, 15.1, 18.7, 0.92, 2.45)):
        y0, y1, g = y0 + FLOOR, y1 + FLOOR, s_.frame(0, 0, 0)
        n = 2 if u1 - u0 > 4 else 1
        for x in np.linspace(u0 + 0.1, u1 - 0.1, n + 1):
            k.plain(k.oak, g, (x - 0.12, x + 0.12), (y0, y1), (-0.16, 0.10), tone, skip="bdu")
        for x, way in ((u0 + 0.2, 1), (u1 - 0.2, -1)):
            k.beam(s_.at(x, y1 - 0.75, 0.0), s_.at(x + way * 0.7, y1 - 0.05, 0.0), 0.13, 0.15, tone, up=s_.out, chip=0, ends=False)
        k.plain(k.oak, g, (u0 - 0.25, u1 + 0.25), (y1, y1 + 0.26), (-0.2, 0.14), tone * 1.1, skip="b", grain=0)
    k.plain(k.oak, s.frame(0, 0, 0), (counter[0] - 0.1, counter[1] + 0.1), (FLOOR + 0.85, FLOOR + 0.93), (-0.42, 0.34), OLD * 0.30, grain=0)
    k.plain(k.oak, east.frame(0, 0, 0), (15.0, 18.8), (FLOOR + 0.85, FLOOR + 0.93), (-0.42, 0.14), OLD * 0.30, grain=0)
    for x in np.arange(counter[0] + 0.3, counter[1] - 0.2, 0.115):
        for d in (0.18, -0.10):
            wares.herring(k, s.at(x + r.uniform(-0.02, 0.02), FLOOR + 0.93, d), s.way(r.uniform(-0.2, 0.2), 0, 1), r.uniform(0.24, 0.31), r, r.uniform(0.75, 1.1))
    steps(k, Frame(-16.1, 14.0, 180), 3.4, (0.17, 0.335, FLOOR), r)
    # What stops a body.
    solid = lambda x, z, y: k.solid(Frame(), x, z, y)
    solid((-18.8, -8.0), (14.0, 24.0), (-9.0, FLOOR))
    solid((-18.8, -8.0), (20.0, 24.0), (FLOOR, 9.0))
    solid((-18.8, a), (14.0, 20.0), (FLOOR, 9.0))
    solid((b, -8.0), (14.0, 20.0), (FLOOR, 11.4))
    solid((a, b), (14.0, 20.0), (FLOOR + top, 9.0))
    solid((a, door[0]), (14.0, 14.42), (FLOOR, 4.0))
    solid((door[1], counter[0]), (14.0, 14.42), (FLOOR, 4.0))
    solid((counter[0], b), (13.66, 14.42), (0.0, FLOOR + 0.95))
    solid((counter[1], b), (14.0, 14.42), (FLOOR, 4.0))
    for (x0, x1), (d0, d1), (y0, y1) in room.solids:
        solid((x0, x1), (14.0 + d0, 14.0 + d1), (FLOOR + y0, FLOOR + y1))
    # Smoke finds its way out under the beams.
    for x in (-16.4, -10.6):
        k.told.append(("smoke", x, FLOOR + 2.3, 13.0, 0.6))
        k.told.append(("light", x, 1.9, 13.2, 420_000.0))


def third(k, r):
    """The ground floor of the third loft: tar and stone, a gate and a hatch."""
    s, mason = face("n", 14.0), Mason(k)
    stone_wall(k, s, (-24.0, -18.8), (-0.9, 3.25), (), vec(0.95, 0.92, 0.86), 7)
    stone_wall(k, face("w", -24.0), (14.0, 20.4), (-0.9, 3.25), (), vec(0.90, 0.88, 0.84), 8)
    from bridge import gate

    gate(k, mason, Side((0, 0, 14.0), (1, 0, 0), (0, 0, -1)), -22.3, r, (0.95, 1.55, 0.88), STONE * 1.1)
    hatch(k, s, -19.95, 1.15, 1.1, 1.0, r)
    hatch(k, face("w", -24.0), 17.6, 1.2, 1.2, 1.1, r)
    k.solid(Frame(), (-24.0, -18.8), (14.0, 20.4), (-9.0, 10.9))


def sheds(k, r):
    """The smoke sheds behind the hall: tarred boards on a foot of stone, a louvre on the ridge that never stops
    smoking, and three open bays towards the Cut with fish hung close over slow fires."""
    x, z, eave, peak = (-19.4, -8.0), (24.0, 34.0), 4.7, 8.3
    oak = OLD * TAR
    wood = Framer(k, Mason(k), True)
    e = face("e", x[1])
    bays = [(24.55, 27.35), (27.95, 30.75), (31.35, 33.55)]
    stone_wall(k, e, z, (-0.9, 0.62), [], vec(0.8, 0.78, 0.74), 11)
    for n, (z0, z1) in enumerate(bays):
        f = Side((x[1], 0.62, 0), (0, 0, 1), (1, 0, 0))
        mid = (z0 + z1) / 2
        room = Hall(k, f, (z0, z1), 2.55, 1.9, 0.10, [(vec(mid, 0.12, 1.0), 1.25 if n != 1 else 0.9)], r)
        room.shell([(z0, z1, 0.0, 2.55)], 0.5, 0.8)
        for d in (0.45, 0.95, 1.45):
            wares.pole_of_fish(k, f.at(z0 + 0.05, 2.18, -d), f.at(z1 - 0.05, 2.18, -d), r, "both", 0.17, room.paint, k.hearth, look=f.out)
            room.box((z0, z1), (2.16, 2.21), (d - 0.025, d + 0.025), 0.35, skip="lrb", step=0.9)
        k.glow.shift = np.zeros(2)
        for _ in range(12):
            heat, size = r.uniform(0.5, 1.5), r.uniform(0.03, 0.06)
            k.plain(k.glow, f.frame(mid + r.uniform(-0.75, 0.75), 0.0, -1.0 + r.uniform(-0.2, 0.2)).on(turn=r.uniform(0, 90)), (-size, size), (0.0, size * 1.5), (-size, size), (heat, 0.17 * heat * heat, 0.012 * heat), skip="d", spread=0)
        k.told.append(("smoke", x[1] + 0.35, 2.7, mid, 0.55))
        g = e.frame(0, 0, 0)
        for u in (z0 - 0.08, z1 + 0.08):
            k.plain(k.oak, g, (u - 0.13, u + 0.13), (0.62, 3.3), (-0.1, 0.10), oak, skip="bd")
        k.plain(k.oak, g, (z0 - 0.3, z1 + 0.3), (3.17, 3.42), (-0.1, 0.13), oak * 1.15, skip="b", grain=0)
        k.plain(k.cut, g, (z0, z1), (0.55, 0.68), (-0.25, 0.10), STONE * 0.7, skip="bd")
    edges = [z[0], *(v for bay in bays for v in bay), z[1]]
    for a, b in zip(edges[::2], edges[1::2]):
        wood.boards(e, (a, b), (0.62, 3.42), (), oak)
    wood.boards(e, z, (3.40, eave + 0.05), (), oak * 1.1)
    k.told.append(("light", x[1] + 0.7, 1.9, 29.0, 420_000.0))
    # Beside the first bay, for the lane between the racks.
    evening(k, e.at(24.28, 3.62, 0.0), e.at(24.28, 3.62, 0.86), 0.55, 0.8)
    s, w = face("s", z[1]), face("w", x[0])
    stone_wall(k, s, x, (-0.9, 0.62), [], vec(0.8, 0.78, 0.74), 12)
    stone_wall(k, w, z, (-0.9, 0.62), [], vec(0.8, 0.78, 0.74), 13)
    # It is broader than the houses it stands behind.
    n = face("n", z[0] + 0.02)
    stone_wall(k, n, (x[0], -18.8), (-0.9, 0.62), [], vec(0.8, 0.78, 0.74), 14)
    wood.boards(n, (x[0], -18.8), (0.62, eave + 0.35), (), oak * 0.95)
    door = (-12.4, -10.6, 0.62, 2.75)
    loft = (-14.45, -12.95, 4.95, 6.55)
    wood.boards(s, x, (0.62, eave), [door], oak * 1.05)
    wood.boards(w, z, (0.62, eave), (), oak * 0.95)
    hatch(k, s, sum(door[:2]) / 2, 0.02, 1.7, 2.68, r)
    shed = Home(k, r, x, z, [0.62], eave, peak - eave, {}, "", vec(1, 1, 1), oak * 1.25, (0.62, 0.62, 0.60), (1,))
    mid, top = shed.roof(0.0, (0.40, 0.55), "s")
    hatch(k, s, mid + 0.35, 5.0, 1.3, 1.45, r)
    k.beam(vec(mid + 0.35, 7.05, z[1] - 0.4), vec(mid + 0.35, 7.12, z[1] + 1.9), 0.2, 0.22, oak, chip=0.02)
    k.pulley(Side((mid + 0.35, 6.98, z[1] + 1.65), (1, 0, 0), (0, 0, 1)).frame(), 0.16, OLD * 0.35)
    k.rope([vec(mid + 0.35, 6.7, z[1] + 1.65), vec(mid + 0.35, 4.4, z[1] + 1.65)], 0.018, base=(0.30, 0.22, 0.145), n=4)
    # The louvre: a little house on the ridge with slats and no glass.
    for z0, z1 in ((26.0, 28.4), (30.0, 32.0)):
        for way in (-1, 1):
            side = face("e" if way > 0 else "w", mid + way * 0.62)
            wood.dark(side, (z0, z1), (top - 0.5, top + 0.75), -0.12)
            for y in np.arange(top - 0.35, top + 0.62, 0.2):
                k.plain(k.oak, side.frame(0, y, 0).on(0, 0, 0), (z0, z1), (0, 0.13), (-0.06, 0.02), oak * 1.3, skip="b", grain=0)
            for v in (z0, z1):
                k.plain(k.oak, side.frame(0, 0, 0), (v - 0.07, v + 0.07), (top - 0.6, top + 0.8), (-0.05, 0.05), oak * 1.2, skip="d")
            wood.slope(vec(mid + way * 0.95, top + 0.62, z0 - 0.25), vec(mid + way * 0.95, top + 0.62, z1 + 0.25), vec(mid, top + 1.25, z1 + 0.25), vec(mid, top + 1.25, z0 - 0.25), sag=0.0, step=1.6, rolls=0.7, base=vec(0.62, 0.62, 0.60), seed=4, verge="lr")
        for way, at in (("n", z0), ("s", z1)):
            side = face(way, at)
            k.oak.brush = oak
            k.oak.face([side.at(mid - 0.62, top - 0.6), side.at(mid + 0.62, top - 0.6), side.at(mid + 0.62, top + 0.8), side.at(mid, top + 1.2), side.at(mid - 0.62, top + 0.8)], side.out, [(-0.6, 0), (0.6, 0), (0.6, -1.4), (0, -1.8), (-0.6, -1.4)])
        k.told.append(("smoke", mid, top + 0.9, (z0 + z1) / 2, 1.1))
    k.solid(Frame(), x, z, (-9.0, eave))


class Barn(Hall):
    """A room that has only what light comes in through its gate."""

    def __init__(self, k, s, x, top, deep, wall, r):
        super().__init__(k, s, x, top, deep, wall, [], r)
        self.m = k.stone

    def lift(self, d):
        """How many times as light a thing is painted, by how far in it is."""
        return min(3.2, 1.3 + 0.32 * d)

    def quad(self, corners, normal, tone, step=1.2):
        a, b, c, d = (np.asarray(q, float) for q in corners)
        nu, nv = (max(1, int(np.ceil(np.linalg.norm(q - a) / step))) for q in (b, d))
        lu, lv, m = np.linalg.norm(b - a), np.linalg.norm(d - a), self.m
        m.shift = self.r.uniform(0, 1, 2)
        for i in range(nu):
            for j in range(nv):
                ring = [(i / nu, j / nv), ((i + 1) / nu, j / nv), ((i + 1) / nu, (j + 1) / nv), (i / nu, (j + 1) / nv)]
                p = [a + (b - a) * e + (d - a) * f for e, f in ring]
                m.brush = np.asarray(tone, float)
                m.face([self.at(*q) for q in p], self.s.way(normal[0], normal[1], -normal[2]), [(e * lu, -f * lv) for e, f in ring], tones=[vec(1, 1, 1) * self.lift(q[2]) for q in p])

    def inside(self, hole):
        """Walls of fieldstone, a floor of flags, and boards on beams overhead."""
        (a, b), t, d, w, (u0, u1, _, high) = self.x, self.top, self.deep, self.wall, hole
        stone = vec(0.80, 0.77, 0.72)
        self.quad(((a, 0, d), (b, 0, d), (b, t, d), (a, t, d)), (0, 0, -1), stone)
        self.quad(((a, 0, w), (a, 0, d), (a, t, d), (a, t, w)), (1, 0, 0), stone * 0.95)
        self.quad(((b, 0, w), (b, 0, d), (b, t, d), (b, t, w)), (-1, 0, 0), stone * 0.95)
        for x0, x1, y0 in ((a, u0, 0), (u1, b, 0), (u0, u1, high)):
            self.quad(((x0, y0, w), (x1, y0, w), (x1, t, w), (x0, t, w)), (0, 0, 1), stone * 0.8)
        self.m = self.k.cut
        self.quad(((a, 0.05, 0.0), (b, 0.05, 0.0), (b, 0.05, d), (a, 0.05, d)), (0, 1, 0), STONE * 0.62)
        self.m = self.k.oak
        self.quad(((a, t, w), (b, t, w), (b, t, d), (a, t, d)), (0, -1, 0), OLD * 0.22, 1.7)
        for z in np.arange(w + 0.7, d - 0.2, 1.3):
            self.k.plain(self.k.oak, self.s.frame(0, 0, 0), (a, b), (t - 0.26, t), (-z - 0.2, -z), OLD * 0.28 * self.lift(z), skip="ulr", grain=0)


def put(k, f, what, w, r, light):
    """A thing in the warehouse, painted so many times as light."""
    first = {name: len(b.c) for name, b in k.batches.items()}
    if what == "sack":
        wares.sack(k, f, (w, 0.58, 0.78), SACKING * r.uniform(0.6, 0.95), r, 9, 4)
    elif what == "cask":
        wares.cask(k, f, r)
    else:
        wares.crate(k, f, (w, 0.52, 0.72), r, "lid")
    for name, b in k.batches.items():
        for i in range(first.get(name, 0), len(b.c)):
            b.c[i] = np.minimum(np.asarray(b.c[i], float) * light, far.BRIGHT)


def gate(k, more, r, deep=8.4):
    """The warehouse beside the bridge stands open to the square, under a loft with a gable of its own: what comes in
    from the wharves is weighed and stacked here. The wall leans two degrees from the square."""
    a, b = vec(-23.0, 0, -30.74), vec(-24.01, 0, -1.76)
    along = unit(b - a)
    out = vec(along[2], 0, -along[0])
    s = Side(a + along * GATE_AT, along, out)
    half, high = 2.35, 4.30
    tone = OAK * 0.27
    g = s.frame(0, 0, 0)
    # The sky comes in through the gate, and at night a lantern burns. Nothing here has light of its own, so the
    # shade that pack.py lays over it has to leave enough: what lies deeper in is painted lighter.
    room = Barn(k, s, (-4.1, 4.1), 5.0, deep, 0.5, r)
    room.inside((-half, half, 0.0, high))
    # The sides of the gate and what is over one's head in it, from the wall of the room out to the frame. Without
    # them one looks past the frame, into the open.
    keep, room.r, room.m = (room.r, room.m), np.random.default_rng(6263), k.stone
    dull = vec(0.80, 0.77, 0.72) * 0.8
    for way in (-1, 1):
        a_, b_ = way * (half + 0.002), way * (half - 0.004)
        room.quad(((a_, 0, 0.5), (b_, 0, 0.27), (b_, high, 0.27), (a_, high, 0.5)), (-way, 0, 0), dull)
    room.quad(((-half, high + 0.002, 0.5), (half, high + 0.002, 0.5), (half, high - 0.004, 0.27), (-half, high - 0.004, 0.27)), (0, -1, 0), dull)
    room.r, room.m = keep
    # A gallery across the back, with a rail and a ladder to it.
    beam = lambda x, y, d, t, **m: k.plain(k.oak, g, x, y, (-d[1], -d[0]), OLD * t * room.lift(d[0]), **m)
    beam((-4.1, 4.1), (2.72, 2.90), (6.0, deep), 0.30, skip="lrb", grain=0)
    beam((-4.1, 4.1), (3.72, 3.82), (6.02, 6.14), 0.42, skip="lrb", grain=0)
    for x in np.arange(-3.9, 4.1, 0.52):
        beam((x, x + 0.07), (2.90, 3.72), (6.05, 6.11), 0.38, skip="udb")
    for x in (-2.6, 0.2, 2.9):
        beam((x - 0.12, x + 0.12), (0, 2.72), (6.1, 6.34), 0.36, skip="udb")
        room.solids.append(((x - 0.12, x + 0.12), (6.1, 6.34), (0, 2.72)))
    for x in (0.92, 1.45):
        k.beam(s.at(x, 0, -5.25), s.at(x, 3.35, -6.0), 0.06, 0.07, OLD * 0.40 * room.lift(5), chip=0)
    for i in range(9):
        t = (0.3 + 0.3 * i) / 3.35
        k.beam(s.at(0.92, 3.35 * t, -5.25 - 0.75 * t), s.at(1.45, 3.35 * t, -5.25 - 0.75 * t), 0.035, 0.045, OLD * 0.40 * room.lift(5), chip=0, ends=False)
    room.solids.append(((0.88, 1.50), (5.2, 6.05), (0, 2.72)))
    for x, y, d, what, w in (
        (-3.35, 0, 1.75, "crate", 1.1), (-3.3, 0.55, 1.8, "crate", 0.9), (-3.45, 0, 3.0, "cask", 0), (-3.3, 0, 3.7, "cask", 0), (-3.1, 0, 5.0, "sack", 1.1), (-3.3, 0.55, 5.05, "sack", 0.95),
        (3.45, 0, 1.45, "cask", 0), (3.3, 0, 2.5, "sack", 1.05), (3.2, 0, 3.4, "sack", 1.1), (3.3, 0.55, 2.95, "sack", 1.0), (3.25, 0, 4.7, "crate", 1.15), (3.2, 0.55, 4.7, "crate", 1.0), (3.25, 1.05, 4.65, "sack", 0.8),
        (-1.2, 0, 7.2, "sack", 1.1), (-0.2, 0, 7.3, "sack", 1.05), (-0.7, 0.55, 7.25, "sack", 1.0), (2.1, 0, 7.4, "crate", 1.1),
        (-3.2, 2.9, 7.0, "cask", 0), (-2.0, 2.9, 7.1, "sack", 1.0), (-0.9, 2.9, 7.0, "sack", 0.95), (2.4, 2.9, 7.0, "crate", 1.0), (3.4, 2.9, 7.2, "sack", 0.9),
    ):
        put(more, s.frame(x, y, -d).on(turn=r.uniform(-9, 9)), what, w, r, room.lift(d))
        half_ = 0.30 if what == "cask" else w / 2
        if y == 0:
            room.solids.append(((x - half_, x + half_), (d - 0.45, d + 0.45), (0, 0.80 if what == "cask" else 1.60)))
    for x, y, d in ((-1.5, 2.45, 2.6), (2.2, 3.05, 5.7)):
        lantern(more, s.frame(x, y, -d), 0.10, 0.36)
        more.pole(s.at(x, y + 0.48, -d), s.at(x, 5.0, -d), 0.010, (1, 1, 1), more.iron, 3, 1.0, ends=False)
    # The frame of the gate, with braces, and its leaves folded back against the wall.
    for way in (-1, 1):
        # A little into the way: the wall of the house ends at `half`, and its edge would shine through in dots.
        k.plain(k.oak, g, sorted((way * (half - 0.012), way * (half + 0.34))), (-0.3, high), (-0.3, 0.13), tone, skip="bd")
        crook(k, s, way, half, high, tone)
        n = 6
        for i in range(n):
            u = sorted((way * (half + 0.36 + 2.15 * (i + 0.02) / n), way * (half + 0.36 + 2.15 * (i + 0.97) / n)))
            k.plain(k.oak, g, u, (0.08, high - 0.12 + r.uniform(-0.03, 0.03)), (0.04, 0.085 + r.uniform(0, 0.008)), tone * 0.95, skip="bd", spread=0.2)
        for y in (0.55, 2.15, 3.65):
            k.plain(k.oak, g, sorted((way * (half + 0.36), way * (half + 2.48))), (y - 0.1, y + 0.1), (0.085, 0.13), tone * 1.1, skip="b", grain=0)
            k.plain(k.dark, g, sorted((way * (half + 0.30), way * (half + 1.7))), (y - 0.035, y + 0.035), (0.13, 0.142), colour(wares.IRON), skip="b", grain=0)
        k.beam(s.at(way * (half + 0.5), 0.65, 0.107), s.at(way * (half + 2.35), 2.05, 0.107), 0.14, 0.045, tone * 1.05, up=s.out, chip=0, ends=False)
    k.plain(k.oak, g, (-half - 0.62, half + 0.62), (high - 0.012, high + 0.36), (-0.3, 0.17), tone * 1.1, skip="b", grain=0)
    k.plain(k.cut, g, (-half, half), (-0.4, 0.055), (-0.5, 0.10), STONE * 0.8, skip="bd")
    # The loft over it, boarded, on long knees. Its roof goes back into that of the warehouse.
    wood = Framer(k, Mason(k), True)
    oak = OLD * 0.40
    w, foot, eave, peak, far_ = 3.55, 5.15, 8.6, 12.05, 1.25
    wood.jetty(s, (-w, w), foot, far_, 1.0, base=oak, drop=1.05, avoid=[(-half + 0.1, half - 0.1)], every=1)
    front = s.moved(far_)
    door = (-0.85, 0.85, foot + 0.35, foot + 2.45)
    wood.boards(front, (-w, w), (foot + 0.15, eave), [door], oak)
    wood.window(front, 0.0, door[2], 1.7, 2.1, "open", oak)
    k.dark.brush = NIGHT * 0.35
    k.dark.quad(front.at(door[0], door[2], -0.5), front.at(door[1], door[2], -0.5), front.at(door[1], door[3], -0.5), front.at(door[0], door[3], -0.5), normal=s.out)
    for way in (-1, 1):
        end = Side(s.at(way * w, 0, 0), s.out, s.along * way)
        wood.boards(end, (0.0, far_), (foot + 0.1, eave), (), oak * 0.9)
    top = front.moved(0.22)
    k.dark.brush = NIGHT * 0.5
    k.dark.face([top.at(-w, eave, -0.05), top.at(w, eave, -0.05), top.at(0, peak, -0.05)], s.out, [(0, 0)] * 3)
    at = -w
    while at < w - 0.02:
        to = min(at + r.uniform(0.2, 0.32), w)
        k.tint(k.oak, oak * 0.95, 0.22)
        up = lambda u: eave + (peak - eave) * (1 - abs(u) / w)
        q = [(at + 0.005, eave - 0.1), (to - 0.005, eave - 0.1), (to - 0.005, up(to)), (at + 0.005, up(at))]
        k.oak.face([top.at(*e, r.uniform(-0.03, 0)) for e in q], s.out, [(e[0], -e[1]) for e in q])
        at = to
    wood.rail(top, (-w, w), eave - 0.02, 0.22, 0.2, oak * 1.2, 0.02)
    slope, tiles, roofs = (peak - eave) / w, vec(0.86, 0.80, 0.72), {}
    for way in (-1, 1):
        e, low = way * (w + 0.5), eave - 0.5 * slope
        roofs[way] = wood.slope(s.at(e, low, far_ + 0.7), s.at(e, low, -1.2), s.at(0, peak + 0.06, -7.0), s.at(0, peak + 0.06, far_ + 0.7), sag=0.05, step=1.5, rolls=0.6, base=tiles, seed=9 + way, verge="l")
        wood.brace(top.moved(0.38), (e, low - 0.1), (0, peak - 0.04), 0.25, 0.06, oak)
    wood.seated_ridge(s, 0.0, roofs, (far_ + 0.7, -7.0), tiles, (0.7, 0.85), 3)
    # The beam, and a net with bales on its way up.
    k.beam(s.at(0, 10.0, far_ - 0.4), s.at(0, 10.15, 3.6), 0.24, 0.28, tone, chip=0.02)
    k.beam(s.at(0, 8.75, far_ + 0.2), s.at(0, 9.95, 2.7), 0.16, 0.18, tone, chip=0)
    tip = s.frame(0, 9.98, 3.35)
    k.pulley(tip, 0.2, OLD * 0.4)
    k.rope([tip.at(0, -0.3, 0), s.at(0, 7.0, 3.35)], 0.024, base=(0.30, 0.22, 0.145), n=4)
    bundle_in_net(k, s.frame(0, 5.55, 3.35), r)
    # The house is open there. The walls of the room are in write.py, for they come in the place of the whole house.
    k.told.append(("hole", GATE_AT - half, GATE_AT + half, 0.0, high))
    k.told.append(("room", *room.x, room.wall, deep, room.top))
    k.told.append(("lamp", *s.at(0.2, 3.2, -3.2), 900_000.0))
    # On the beam over the gate, on the side of the stall.
    evening(k, s.at(-2.88, 4.44, 0.10), s.at(-2.88, 4.44, 0.98), 1.05, 0.8)
    for (x0, x1), (d0, d1), y in room.solids:
        ring = [s.at(x, 0, -d)[[0, 2]] for x, d in ((x0, d0), (x1, d0), (x1, d1), (x0, d1))]
        k.solids.append((ring, y[0], y[1]))
    return s


def crook(k, s, way, half, high, tone):
    """The brace in a corner of the gate: one timber that grew bent, let into the post and into the beam over it, with
    boards behind it up to the corner."""
    a, b, c = np.array((half + 0.08, high - 1.36)), np.array((half - 0.20, high - 0.20)), np.array((half - 1.36, high + 0.08))
    n = 7
    ts = np.linspace(0, 1, n + 1)
    line = [a * (1 - t) ** 2 + b * 2 * t * (1 - t) + c * t * t for t in ts]
    along = [(b - a) * (1 - t) + (c - b) * t for t in ts]
    side = [np.array((v[1], -v[0])) / np.hypot(*v) for v in along]
    near, far_ = ([p + e * w for p, e in zip(line, side)] for w in (-0.12, 0.12))
    # The one that lies on the side of the corner is the farther.
    corner = np.array((half + 0.08, high + 0.08))
    if np.hypot(*(near[n // 2] - corner)) < np.hypot(*(far_[n // 2] - corner)):
        near, far_ = far_, near
    at = lambda q, d: s.at(way * q[0], q[1], d)
    front, back = 0.05, -0.15
    k.tint(k.oak, tone, 0.14)
    run = 0.0
    for i in range(n):
        step = float(np.hypot(*(line[i + 1] - line[i])))
        uv = [(0.0, -run), (0.24, -run), (0.24, -run - step), (0.0, -run - step)]
        for d, look in ((front, s.out), (back, -s.out)):
            k.oak.face([at(near[i], d), at(far_[i], d), at(far_[i + 1], d), at(near[i + 1], d)], look, uv)
        down = near[i] - far_[i] + near[i + 1] - far_[i + 1]
        k.oak.face([at(near[i], back), at(near[i], front), at(near[i + 1], front), at(near[i + 1], back)], s.way(way * down[0], down[1], 0), uv)
        run += step
    k.tint(k.oak, tone * 0.75, 0.14)
    for i in range(n):
        for d, look in ((front - 0.05, s.out), (back + 0.05, -s.out)):
            q = [corner, (far_[i] + line[i]) / 2, (far_[i + 1] + line[i + 1]) / 2]
            k.oak.face([at(e, d) for e in q], look, [(e[0], -e[1]) for e in q])


def bundle_in_net(k, f, r):
    """What is hoisted: sacks in a net, drawn together in a ring."""
    for x, y, z in ((-0.22, 0.05, 0.05), (0.26, 0.02, -0.10), (0.02, 0.48, 0.0)):
        wares.sack(k, f.on(x, y, z, turn=r.uniform(-30, 30)), (0.62, 0.52, 0.56), SACKING * r.uniform(0.55, 0.85), r, under=True)
    n, rows = 9, 4
    fat = lambda t: 0.10 + 0.62 * sin(pi * min(1.0, 0.10 + 0.80 * t)) ** 0.7 if t < 0.72 else 0.62 * (1 - t) / 0.28 * 0.92 + 0.03
    at = lambda i, t: f.at(fat(t) * cos(2 * pi * i / n), -0.10 + 1.62 * t, fat(t) * sin(2 * pi * i / n) * 0.9)
    for j in range(rows + 1):
        for i in range(n):
            for e in (-0.5, 0.5):
                base = i + 0.5 * (j % 2)
                k.pole(at(base, j / (rows + 1)), at(base + e, (j + 1) / (rows + 1)), 0.010, (0.27, 0.20, 0.13), k.rope_batch, 3, 1.0, ends=False, spread=0.1)
