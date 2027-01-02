"""The shell of a room: its walls with their doors and windows, its floor, and what is over it. A room has a file of its
own that calls `Room.shell` and then puts its things in (`README.md` here tells how).

In a room U and V are those of the house and Y is 0 on its own floor. `place(u, y, v, turn)` gives a frame there, and
`r.w["east"]` one in a wall: X runs along it, from the left of whoever looks at it, and Z comes out into the room.
"""
import sys
from math import ceil, cos, pi, sin
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
for where in (HERE.parent, HERE):
    sys.path.insert(0, str(where))
sys.dont_write_bytecode = True
import pictures  # noqa: E402
import plan  # noqa: E402
from loft import BLUE, BOARDS, BONE, GOLD, GREEN, LIMED, NIGHT, OCHRE, RED, SEA, SOOT, WINE, on_lime, on_oak, place  # noqa: E402, F401
from room import reveal, spans  # noqa: E402
from tools import BLACK, CLAY, FLAG, HEMP, IRON, OAK, PEWTER, STONE, TALLOW, TIMBER, UP, WAX, WORN, Inn, noise, unit, vec  # noqa: E402, F401
from tools import HOUSE  # noqa: E402
from grain import Grain  # noqa: E402
from works import Marked  # noqa: E402

LAP = 0.03


class Ox(Inn):
    """The tools of the Inn, with the pictures of `pictures.py`. `k.copper`, `k.linen` and the rest are materials like
    `k.oak`, and their brush is the colour itself: `k.tint(k.copper, vec(0.45, 0.17, 0.08))`."""

    def __init__(self, seed):
        super().__init__(seed)
        self.batches.update({name: Marked(tile, self) for name, tile in pictures.TILES.items()})
        if pictures.KINDS["oak"][0] == "board":
            # A room that has painted a picture of its own for its wood lays it out itself.
            self.batches["oak"] = Grain(pictures.TILES.get("oak", self.TILES["oak"]), self)
        # Where somebody works, sits, lies or stands: see `Room.spot`.
        self.spots = []

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, m=None, cut=0.0, **more):
        """Of oak it has worn edges, that are paler, and ends where one sees across the years. A long one was hewn by eye."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        long = float(np.linalg.norm(b - a))
        wood = m is None or m is self.oak
        hewn = wood and long > 1.2 and min(wide, high) > 0.07
        m = self.oak if wood else m
        first = len(m.p)
        super().beam(a, b, wide, high, base, up=up, chip=chip, m=m, cut=min(cut or 0.30, 0.30) if hewn else cut, **more)
        if not wood or long < 1e-6:
            return
        axis = (b - a) / long
        across = np.cross(axis, up)
        across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(0, 0, 1)))
        over = np.cross(across, axis)
        for i in range(first, len(m.p)):
            n = m.n[i]
            if abs(n @ axis) > 0.9:
                m.c[i] = m.c[i] * 0.74
                # The years lie in it as they did in the tree, in layers that go aslant over the end.
                x, y = m.uv[i] - m.shift
                m.uv[i] = m.shift + np.array([y + 0.22 * x, 0.28 * x])
            elif abs(n @ across) > 0.3 and abs(n @ over) > 0.3:
                m.c[i] = m.c[i] * 1.22
        if hewn:
            p = np.array(m.p[first:])
            off = np.stack([noise(p * 2.6 + 31.7 * j, 41 + j) for j in range(3)], 1) * 0.0045
            m.p[first:] = list(p + off - (off @ axis)[:, None] * axis)

    def ribbons(self, m, f, wide, high, *more):
        """The flame of a candle is a drop: it is blue and dark at the wick, white in its belly, and orange where it ends. And who looks at it
        is a little dazzled."""
        if m is not self.batches["flame"] or wide > 0.03:
            return super().ribbons(m, f, wide, high, *more)
        m.brush = vec(1, 1, 1)
        half = lambda t: wide * 0.62 * min(1.0, (t + 0.02) / 0.26) ** 0.55 * max(0.0, 1 - max(0.0, (t - 0.26) / 0.74) ** 1.5) + 0.0004

        def look(s, t):
            body = (1 - s * s) ** 1.2
            warm = vec(2.5, 0.62 + 0.95 * body * (1 - t) ** 0.5, 0.08 + 0.62 * body**2 * (1 - t) ** 0.8)
            return (warm * smooth((t - 0.06) / 0.20) * (1 - 0.55 * t) + vec(0.06, 0.13, 0.42) * (1 - smooth(t / 0.18))) * body * 0.62

        across, up = np.linspace(-1, 1, 7), np.linspace(0, 1, 9)
        for turn in np.arange(3) * pi / 3 + 0.3:
            x = f.way(cos(turn), 0, sin(turn))
            at = lambda s, t: f.at(0, high * t, 0) + x * s * half(t) + f.x * 0.0025 * sin(3 * t) * t
            for s0, s1 in zip(across, across[1:]):
                for t0, t1 in zip(up, up[1:]):
                    m.face([at(s0, t0), at(s1, t0), at(s1, t1), at(s0, t1)], np.cross(x, UP), [(0, 0)] * 4, tones=[look(s0, t0), look(s1, t0), look(s1, t1), look(s0, t1)])
        heart = f.at(0, high * 0.42, 0)
        rings, turns = (0.0, 0.014, 0.030, 0.052, 0.082, 0.122, 0.175), np.linspace(0, 2 * pi, 13)
        shine = lambda d: vec(1.0, 0.52, 0.18) * (0.17 * np.exp(-((d / 0.030) ** 2)) + 0.040 * np.exp(-((d / 0.085) ** 2))) * smooth((0.175 - d) / 0.06)
        for turn in np.arange(3) * pi / 3 + 0.8:
            x = vec(cos(turn), 0, sin(turn))
            at = lambda d, q: heart + x * d * cos(q) + UP * d * sin(q)
            for d0, d1 in zip(rings, rings[1:]):
                for q0, q1 in zip(turns, turns[1:]):
                    m.face([at(d0, q0), at(d1, q0), at(d1, q1), at(d0, q1)], np.cross(x, UP), [(0, 0)] * 4, tones=[shine(d) for d in (d0, d1, d1, d0)])


def smooth(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


class Wall:
    """One of the walls of a room. `at(x)` is where a place of the house lies along it, given its U or its V."""

    def __init__(self, room, side, wall, holes):
        u, v, turn, self.long, *_ = wall
        self.side, self.f, self.holes = side, place(u, 0, v, turn), holes
        self.at = lambda x: plan.along(wall, x)
        self.gaps = [hole[1:5] for hole in holes]

    def free(self, x, wide=0.1):
        """Whether an upright timber this wide would stand clear of the doors and the windows."""
        return all(x + wide < a - 0.06 or x - wide > b + 0.06 for a, b, *_ in self.gaps)


class Room:
    """`always` is the kit for all that stands there, with the lights that always burn, and `evening` has only the flames that
    somebody lights at dusk: `loft.candle(r, frame, lumens)` puts the candle in the one and its flame in the other."""

    def __init__(self, name, city="level", seed=None):
        self.name, self.city, self.spec = name, city, plan.ROOMS[name]
        seed = 3000 + 17 * list(plan.ROOMS).index(name) if seed is None else seed
        self.k = self.always = Ox(seed)
        self.evening = Ox(seed + 500)
        self.r = self.k.r
        self.u0, self.u1, self.v0, self.v1 = self.spec.box
        self.high = self.spec.high
        holes = plan.holes(name, city)
        self.w = {side: Wall(self, side, wall, holes[side]) for side, wall in plan.walls(name).items()}
        self.stairs = []  # What one walks up on, of the solids.
        self.floors = [self.spec.box] + ([self.spec.more] if self.spec.more else [])

    # ------------------------------------------------------------------------------------------- what people use
    def spot(self, what, u, v, looks, seat=None, high=0.46):
        """Where somebody can be: `what` is work, sit, lie or stand. They look to `looks`, in degrees as the frames turn: 0 is to
        the south, 90 to the east. Who sits or lies has the middle of the seat in `seat`, and stands at (u, v) before it."""
        self.k.spots.append((what, u, v, looks, *(seat or (u, v)), high if seat else 0.0))

    # ------------------------------------------------------------------------------------------- the shell
    def shell(self, floor="boards", over="joists", wall="lime", **look):
        """All of it in one go. `floor` is boards, flags or None, and `wall` is lime, smoke, stone or None. What is None one makes
        oneself. `look` goes to the walls."""
        if floor:
            getattr(self, floor)()
        if over:
            self.joists()
        for side in self.w:
            self.hem(side)
            if wall:
                getattr(self, wall)(side, **look)
        self.doorways()
        self.windows()
        if self.spec.more:
            self.quoins()
        if self.name == "store" and self.city == "terraces":
            self.steps()

    def quoins(self, base=vec(0.34, 0.30, 0.245)):
        """Dressed stones, long and short, on the corner that the foot of the stair makes in the store."""
        u, v, y = self.u0, self.spec.more[3], 0.0
        tone = base / vec(0.32, 0.285, 0.23)
        j = 0
        while y < self.high:
            h = self.r.uniform(0.24, 0.34)
            a, b = (0.46, 0.24) if j % 2 else (0.24, 0.46)
            self.k.block(HOUSE, (u - a, u + 0.045), (y + 0.005, min(y + h - 0.005, self.high + LAP)), (v - 0.045, v + b), tone * self.r.uniform(0.95, 1.2), 0.02, spread=0.08)
            y, j = y + h, j + 1

    def boards(self, along="v", base=BOARDS, wide=0.27, spread=0.16, rooms=None):
        """Broad boards with black joints between them."""
        k, r = self.k, self.r
        for u0, u1, v0, v1 in rooms or self.floors:
            across, long = ((u0, u1), (v0, v1)) if along == "v" else ((v0, v1), (u0, u1))
            spot = (lambda a, b, y: HOUSE.at(a, y, b)) if along == "v" else (lambda a, b, y: HOUSE.at(b, y, a))
            n = max(1, round((across[1] - across[0]) / wide))
            for j in range(n):
                a, b = (across[0] + (across[1] - across[0]) * (j + e) / n for e in (0, 1))
                cuts = [long[0]]
                while cuts[-1] < long[1] - 1.0:
                    cuts.append(min(long[1], cuts[-1] + r.uniform(1.6, 3.2)))
                cuts[-1] = long[1]
                for c, d in zip(cuts, cuts[1:]):
                    k.tint(k.oak, base, spread)
                    y, g = -r.uniform(0.0, 0.004), 0.004
                    k.oak.face([spot(a + g, c + g, y), spot(b - g, c + g, y), spot(b - g, d - g, y), spot(a + g, d - g, y)], UP, [(a, -c), (b, -c), (b, -d), (a, -d)])
            self.under(u0, u1, v0, v1)

    def under(self, u0, u1, v0, v1, y=-0.02, colour=SOOT * 0.6):
        self.k.tint(self.k.clay, colour, 0.0)
        self.k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, y, v0 - 0.05), (u1 + 0.05, y, v0 - 0.05), (u1 + 0.05, y, v1 + 0.05), (u0 - 0.05, y, v1 + 0.05))], UP, [(0, 0)] * 4)

    def flags(self, size=0.6, base=FLAG, wet=()):
        """Worn stones. `wet` are places (u, v, radius) where water stands."""
        for u0, u1, v0, v1 in self.floors:
            self.k.flags(HOUSE, (u0, u1), (v0, v1), 0.0, size, base, wet)
            self.under(u0, u1, v0, v1, -0.03, base * 0.08)

    def joists(self, across="u", base=TIMBER * 0.9, boards=None, step=0.72, wide=0.14, deep=0.18):
        """Joists with their boards on them. They lie across the room along `across`."""
        k, high = self.k, self.high
        for room in self.floors:
            u0, u1, v0, v1 = room
            side, run = ((u0, u1), (v0, v1)) if across == "u" else ((v0, v1), (u0, u1))
            spot = (lambda a, b, y: HOUSE.at(a, y, b)) if across == "u" else (lambda a, b, y: HOUSE.at(b, y, a))
            n = max(1, round((run[1] - run[0]) / step))
            for j in range(n):
                b = run[0] + (run[1] - run[0]) * (j + 0.5) / n
                k.beam(spot(side[0] - 0.02, b, high - deep / 2), spot(side[1] + 0.02, b, high - deep / 2), wide, deep, base, chip=0.014, cut=1.1, ends=False)
            count = max(1, round((side[1] - side[0]) / 0.25))
            for j in range(count):
                a, c = (side[0] + (side[1] - side[0]) * (j + e) / count for e in (0, 1))
                k.tint(k.oak, base * 0.8 if boards is None else on_oak(boards), 0.14)
                q = [(a + 0.003, run[0]), (c - 0.003, run[0]), (c - 0.003, run[1]), (a + 0.003, run[1])]
                k.oak.face([spot(x, y, high) for x, y in q], -UP, [(x, -y) for x, y in q])
            k.tint(k.clay, SOOT, 0.0)
            k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v1 + 0.05), (u0 - 0.05, high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)

    def skirting(self, side, high=0.14, base=TIMBER * 0.55, thick=0.045):
        w = self.w[side]
        for a, b in self.clear(side, 0.0, high):
            self.k.batten(w.f, (a, high / 2 - 0.02), (b, high / 2 - 0.02), high + 0.04, base, thick=thick, cut=1.3)

    def hem(self, side, colour=SOOT):
        """The wall goes on below the floor, so that nobody sees out between the two."""
        w = self.w[side]
        self.k.tint(self.k.clay, colour, 0.0)
        for a, b in self.clear(side, 0.0, 0.01):
            self.k.clay.face([w.f.at(x, y, 0.001) for x, y in ((a, -0.05), (b, -0.05), (b, 0.02), (a, 0.02))], w.f.z, [(0, 0)] * 4)

    def clear(self, side, y0, y1):
        """From where to where along a wall nothing is open between two heights."""
        w = self.w[side]
        return [(a, b) for a, b in spans(w.long, [h for h in w.gaps if h[2] < y1 and h[3] > y0]) if b - a > 0.02]

    def posts(self, side, every=2.2, timber=TIMBER, wide=0.17, thick=0.08):
        """Upright timbers in the corners and between, clear of whatever is open."""
        w = self.w[side]
        n = max(1, round((w.long - 0.2) / every))
        for j in range(n + 1):
            x = 0.1 + (w.long - 0.2) * j / n
            if w.free(x, wide / 2):
                self.k.batten(w.f, (x, 0), (x, self.high - 0.1), wide, timber * self.r.uniform(0.85, 1.05), thick=thick, cut=0.9)

    def lime(self, side, wash=LIMED, dado=None, line=BONE, rail=1.02, grime=0.9, timber=TIMBER * 1.05, every=2.2):
        """Lime on the wall, over a painted dado if there is one, and the timbers of the house."""
        k, w = self.k, self.w[side]
        if dado is None:
            k.panel(w.f, w.long, self.high + LAP, w.gaps, on_lime(wash), z=0.0, step=0.5, grime=grime)
        else:
            k.panel(w.f, w.long, self.high + LAP, [(a, b, max(c, rail), d) for a, b, c, d in w.gaps if d > rail], on_lime(wash), z=0.0, step=0.5, grime=grime, foot=rail)
            k.panel(w.f, w.long, rail, [(a, b, c, min(d, rail)) for a, b, c, d in w.gaps if c < rail], on_lime(dado), z=0.0, step=0.5, grime=grime * 0.5)
            for a, b in self.clear(side, rail - 0.05, rail + 0.05):
                k.tint(k.clay, line, 0.03)
                k.clay.face([w.f.at(x, y, 0.004) for x, y in ((a, rail - 0.022), (b, rail - 0.022), (b, rail + 0.022), (a, rail + 0.022))], w.f.z, [(0, 0)] * 4)
        self.skirting(side)
        k.batten(w.f, (0, self.high - 0.24), (w.long, self.high - 0.24), 0.15, timber * 0.8, thick=0.07, cut=1.4)
        self.posts(side, every, timber)

    def smoke(self, side, wash=vec(0.62, 0.47, 0.30), **look):
        """The same where people have smoked, fried and brewed for eighty years."""
        self.lime(side, wash, grime=1.3, **look)

    def stone(self, side, base=vec(0.34, 0.30, 0.245), size=(0.52, 0.27), lime=vec(0.30, 0.26, 0.20)):
        """Rough stones in lime, in courses that somebody has whitewashed now and then and then no more."""
        k, r, w = self.k, self.r, self.w[side]
        k.panel(w.f, w.long, self.high + LAP, w.gaps, on_lime(lime), z=0.001, step=0.6, grime=1.1)
        y = 0.0
        while y < self.high - 0.02:
            h = min(r.uniform(0.75, 1.25) * size[1], self.high + LAP - y)
            x = -r.uniform(0, size[0] * 0.6)
            while x < w.long - 0.02:
                wide = r.uniform(0.6, 1.5) * size[0]
                a, b = max(x, 0.0), min(x + wide, w.long)
                x += wide
                pieces = [(a, b)]
                for g0, g1, lo, hi in w.gaps:
                    if lo < y + h and hi > y:
                        pieces = [p for s, t in pieces for p in ((s, min(t, g0)), (max(s, g1), t)) if p[1] - p[0] > 0.05]
                for s, t in pieces:
                    tone = base / vec(0.32, 0.285, 0.23) * r.uniform(0.75, 1.2)
                    k.block(w.f, (s + 0.007, t - 0.007), (y + 0.006, y + h - 0.006), (-0.03, r.uniform(0.008, 0.035)), tone, 0.016, spread=0.1, skip="b")
            y += h

    def doorways(self, timber=TIMBER):
        """The sides of every hole as far as the leaf in the middle of the wall, a frame round it in the colour of the door, and half
        of the worn board on its floor."""
        k = self.k
        for w in self.w.values():
            for key, a, b, lo, hi, door in w.holes:
                if key == "window":
                    continue
                deep, out = (door.line[2] - door.line[1]) / 2, 0.0
                if door.leaf:
                    # The leaf hangs at the face of the wall where it swings, and the other room has the whole of the wall.
                    deep, out = (0.04, -0.05) if plan.into(door) == self.name else (2 * deep - 0.02, 0.0)
                base = on_oak(np.asarray(door.paint) * 0.85) if door.paint else timber
                # Behind the timbers, which are not straight: in one plane with them the lime would show through.
                reveal(k, w.f, (a - 0.008, b + 0.008, lo, hi + 0.008), deep=deep, base=on_lime(LIMED * 0.7), sill=key in plan.SILLS)
                wide = min(0.14, a - 0.005, w.long - b - 0.005)
                if wide > 0.04:
                    for x in (a - wide / 2, b + wide / 2):
                        k.beam(w.f.at(x, lo - 0.03 if key not in plan.SILLS else lo, out), w.f.at(x, hi + wide, out), wide, 0.15, base, up=w.f.z, chip=0.010, cut=0.9)
                    top = min(0.16, self.high - hi - 0.02)
                    k.beam(w.f.at(a - wide * 1.3, hi + top / 2, out + 0.008), w.f.at(b + wide * 1.3, hi + top / 2, out + 0.008), 0.17, top, base * 0.95, chip=0.012, cut=0.9)
                if key not in plan.SILLS:
                    k.beam(w.f.at(a, lo - 0.012, -deep / 2 + 0.01), w.f.at(b, lo - 0.012, -deep / 2 + 0.01), deep + 0.02, 0.03, WORN * 1.1, chip=0, cut=0.45, ends=False)

    def leaves(self):
        """The doors that hang in the walls of this room, which the game draws: for each its key, the door, and the corners of
        its leaf shut and as far open as it goes."""
        out = []
        for w in self.w.values():
            for key, a, b, lo, hi, door in w.holes:
                if key != "window" and door.leaf:
                    there = {True: [], False: []}
                    for angle, open_ in ((0, False), (None, True)):
                        (u0, v0), (u1, v1) = plan.leaf(key, angle)
                        there[open_] = [HOUSE.at(u, y, v) for u, v, y in ((u0, v0, lo), (u1, v1, lo), (u1, v1, hi), (u0, v0, hi))]
                    out.append((key, door, there[False], there[True]))
        return out

    def windows(self, base=TIMBER):
        """The sides of each window as far as the glass, splayed white, and a broad board for a sill. The game has the glass."""
        k = self.k
        for w in self.w.values():
            for key, a, b, lo, hi, _ in w.holes:
                if key != "window":
                    continue
                deep = 0.45
                reveal(k, w.f, (a, b, lo, hi), deep=deep - 0.02, base=on_lime(LIMED))
                k.beam(w.f.at(a - 0.06, lo - 0.02, -deep / 2 + 0.03), w.f.at(b + 0.06, lo - 0.02, -deep / 2 + 0.03), deep + 0.02, 0.045, BOARDS * 0.9, chip=0.008, cut=0.5)
                for x in (a - 0.05, b + 0.05):
                    k.beam(w.f.at(x, lo, 0.0), w.f.at(x, hi + 0.1, 0.0), 0.10, 0.09, base, up=w.f.z, chip=0.008, cut=0.7)
                k.beam(w.f.at(a - 0.14, hi + 0.055, 0.005), w.f.at(b + 0.14, hi + 0.055, 0.005), 0.11, 0.11, base, chip=0.008, cut=0.7)

    def steps(self):
        """The four steps up to the kitchen in the city that climbs."""
        k, (u0, u1, v0, v1) = self.k, plan.STEPS
        rise = plan.RISE["terraces"] / 4
        for j in range(4):
            a = v0 + (v1 - v0) * j / 4
            k.block(HOUSE, (u0, u1), (-0.05, rise * (j + 1)), (a, v1 if j == 3 else a + 0.34), STONE * vec(0.95, 0.95, 0.95), 0.022)
            k.solid(HOUSE, (u0, u1), (a, v1), (0, rise * (j + 1)))
            self.stairs.append(k.solids[-1])


def build(name, city="level"):
    """A room with all that is in it, from the file that has its name."""
    import importlib

    module = importlib.import_module("the_" + name)
    room = Room(name, city)
    module.make(room)
    return room, module


def round_about(n, start=0.0):
    return [start + 2 * pi * j / n for j in range(n)]


if __name__ == "__main__":
    for name in sys.argv[1:] or plan.ROOMS:
        room, _ = build(name)
        for part, k in (("always", room.always), ("evening", room.evening)):
            m = {key: len(b.i) for key, b in k.batches.items() if b.i}
            if m:
                print(f"{name:10} {part:8} {sum(m.values()):7} triangles of {room.spec.triangles}", m, "lights", len(k.lights), "solids", len(k.solids), "spots", len(k.spots))
