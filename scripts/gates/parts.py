"""What the gates of the city are built of: arches, leaves, bars, battlements that were walled up, towers and sills.

Metres. X runs from the country to the city, Y up from the foot of the gate, and Z along the wall. A gate is so many numbers
(`Gate`), and every part takes them, so that the same tools make the widest gate and the narrowest.
The stones, the timbers and the irons are those of the Tally Bridge (`scripts/tally/kit.py`).
"""
import sys
from dataclasses import dataclass, field
from math import acos, asin, ceil, cos, pi, sin
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.append(str(ROOT / "scripts/tally"))
from frame import DARK, OLD, Carpenter  # noqa: E402,F401
from kit import UP, Arch, Frame, Kit, Mason, Side, noise, soiled, spread, stains, unit, vec  # noqa: E402,F401

WALL = vec(1.10, 0.98, 0.80)
CUT = vec(0.74, 0.66, 0.57)
RUBBLE = vec(3.9, 3.6, 3.15)
OAK = OLD * vec(0.45, 0.46, 0.47)
RUST = vec(1.9, 1.35, 1.0)
# The flags of the squares, as greasy as they are in a gate.
FLAGS = vec(0.57, 0.59, 0.63)
# A street goes in through every gate, and its cobbles lie so high (`STREET_Y` in src/city/gator.rs). What is to be seen in it
# lies over them.
STREET = 0.024
# How high the picture of the wall is, and the joints in it that go right across, from its top.
PICTURE = 5.0
JOINTS = np.array((122, 251, 342, 423, 510, 580, 634, 701, 785, 935, 1022)) / 1024


class Segment(Arch):
    """A flat arch, part of a round: half as wide as `a`, and `b` high over its springing."""

    def __init__(self, y, a, b):
        super().__init__(0.0, y, a, b)
        self.r = (a * a + b * b) / (2 * b)
        self.turn = asin(a / self.r)
        self.low = y + b - self.r

    def angle(self, turn):
        return pi / 2 + self.turn * (2 * turn / pi - 1)

    def at(self, turn, grow=0.0):
        e = self.angle(turn)
        return (self.r + grow) * cos(e), self.low + (self.r + grow) * sin(e)

    def high(self, u, grow=0.0):
        return self.low + ((self.r + grow) ** 2 - u * u) ** 0.5


class Pointed(Arch):
    """Two rounds that meet in a point, over one another's feet or a little farther out."""

    def __init__(self, y, a, b):
        super().__init__(0.0, y, a, b)
        self.r = (a * a + b * b) / (2 * a)
        self.aside, self.low = self.r - a, y
        self.turn = acos(self.aside / self.r)

    def at(self, turn, grow=0.0):
        r = self.r + grow
        e = min(turn, pi - turn) * 2 / pi * acos(self.aside / r)
        return (r * cos(e) - self.aside) * (1 if turn < pi / 2 else -1), self.y + r * sin(e)

    def angle(self, turn):
        e = min(turn, pi - turn) * 2 / pi * self.turn
        return e if turn < pi / 2 else pi - e

    def high(self, u, grow=0.0):
        return self.y + max((self.r + grow) ** 2 - (abs(u) + self.aside) ** 2, 0.0) ** 0.5


def span(form, half):
    """The arch over a passage: its springing and its rise, and a third word if it is pointed."""
    return (Pointed if len(form) > 2 else Segment)(form[0], half, form[1])


@dataclass
class Leaves:
    """They hang in the middle of the wall and open towards the city."""

    long: float
    high: float = 7.2
    thick: float = 0.46
    # The door of the porter: which leaf, and from where to where along it and up.
    door: tuple = ()


@dataclass
class Gate:
    name: str
    # Its middle in the plan, and how far X is turned from that of the plan, in degrees.
    middle: tuple
    turn: float
    # Half the passage, and half as deep as the store.
    half: float
    deep: float = 3.5
    # The arch towards the country, that the leaves shut against, and the one towards the city: springing and rise.
    outer: tuple = ()
    inner: tuple = ()
    rebate: float = -0.40
    leaves: Leaves | None = None
    # Where the bar is across, and how high when the gate is open.
    bar: tuple = ()
    # Where the grate hangs in the vault, and how high its points are. It is up, and stops nobody.
    grate: tuple = ()
    string: float = 12.35
    eave: float = 15.5
    ridge: float = 18.7
    merlons: int = 12
    # Those of the battlements that fell and were built up with rubble, towards the country and towards the city.
    fell: tuple = ((), ())
    # Where the hatch of the store is over the road, if it has one.
    hoist: float | None = None
    towers: tuple = ()
    tower_eave: float = 20.0
    lanes: tuple = ()
    # Half as far apart as the wheels of a cart are.
    track: float = 0.74
    # How seldom a wall was mended with rubble, and how many stones of an arch are new.
    mend: float = 0.30
    fresh: float = 0.0
    # The colour of its walls, times that of the others, and how high the towers stand on an older wall of boulders.
    tone: tuple = (1.0, 1.0, 1.0)
    boulders: float = 0.0
    # How light its flags are, times those of the others.
    flags: float = 1.0
    seed: int = 1060
    extra: list = field(default_factory=list)

    @property
    def country(self):
        return Side((-self.deep, 0, 0), (0, 0, 1), (-1, 0, 0))

    @property
    def city(self):
        return Side((self.deep, 0, 0), (0, 0, 1), (1, 0, 0))

    @property
    def middle_wall(self):
        """The face of the outer arch towards the leaves."""
        return Side((self.rebate, 0, 0), (0, 0, 1), (1, 0, 0))


class Works(Kit):
    # The flags are the stone of the squares, for that one gets wet.
    TILES = Kit.TILES | dict(slate=7.0, paving=4.0, lath=0.9)

    def block(self, f, x, y, z, base=(1, 1, 1), chip=0.018, m=None, spread=0.10, worn=0.08, skip=""):
        """Nobody sees a broken edge five metres up."""
        if f.o[1] + y[0] > 5.0:
            self.plain(m or self.cut, f, x, y, z, base, skip, spread)
        else:
            super().block(f, x, y, z, base, chip, m, spread, worn, skip)


# Walls.


def courses(r, y0, y1, most=4):
    """A wall of the city is one picture five metres high, and on a tower one sees it four times over. Here the wall goes up
    in runs of a few courses. Each comes from a place of its own in the picture, and ends in a joint."""
    y, runs = y0, []
    while y < y1 - 1e-6:
        a, n = int(r.integers(len(JOINTS))), int(r.integers(2, most + 1))
        b = a - n
        high = (JOINTS[a] - JOINTS[b % len(JOINTS)] + (b < 0)) * PICTURE
        top = y1 if y1 - (y + high) < 0.25 else y + high
        runs.append((y, top, JOINTS[a]))
        y = top
    return runs


# How far to each side soot spreads, and how much of the light it takes where it is thickest.
SMEAR, BLACK = 0.30, 0.42


def sooty(p, soot):
    """How black a place of a wall is."""
    dark = 0.0
    for u, y, wide, long in soot:
        fall = (y - p[1]) / long
        if -1e-6 <= fall <= 1:
            dark = max(dark, BLACK * (1 - fall) ** 0.8 * min(max(1 - (abs(p[0] - u) - wide) / SMEAR, 0), 1))
    return dark


def coursed(k, s, u, y, base=WALL, holes=(), step=2.0, seed=3, top=None, foot=None, low=None, high=None, new=None, d=0.0, most=4, soot=(), seams=None, sag=None, clear=0.0):
    """A wall of coursed stone with square holes in it, as (u0, u1, y0, y1). It can end below or above in a line, `low` and
    `high` of `u`. Where `new` of a place says so it fell once, and was made good with rubble. The rain has washed `soot` down
    from these places, as (u, y, half as wide, long). `base` can differ from place to place. Two walls of one `seed` have their courses
    at the same heights, and with `seams` of their own not the same stones. `sag` says how far a place has sunk. Where cornerstones lie
    on it, its shade is measured `clear` of them."""
    r = np.random.default_rng(seed)
    grid = np.linspace(*u, max(1, ceil((u[1] - u[0]) / step - 1e-6)) + 1)
    bend = lambda e, v: min(max(v, low(e)) if low else v, high(e) if high else np.inf)
    runs = courses(r, *y, most)
    r = r if seams is None else np.random.default_rng(seams)
    # On the long wall what was mended is as light as the rest of it.
    patch = 1.0 if seams is None else vec(1.28, 1.20, 1.05)
    for y0, y1, joint in runs:
        # Along the wall it goes on from another place of the picture after a few metres, or the same stone would come back
        # every fifth.
        seams, e = [], 0
        while e < len(grid) - 1:
            seams.append((grid[e], r.uniform(0, 1), 1 if r.random() < 0.5 else -1))
            e += int(r.integers(1, 4))
        near = [h for h in holes if h[2] < y1 - 1e-4 and h[3] > y0 + 1e-4]
        black = [q for q in soot if q[1] - q[3] < y1 and q[1] > y0]
        downs = [q[1] - q[3] * t for q in black for t in (0.0, 0.3, 0.65, 1.0)]
        ys = sorted({y0, y1, *(v for v in [v for h in near for v in h[2:]] + downs if y0 + 1e-3 < v < y1 - 1e-3)})
        for v0, v1 in zip(ys, ys[1:]):
            here = [h for h in near if h[2] < (v0 + v1) / 2 < h[3]]
            lines = [c + w for c, up, wide, long in black if up - long < (v0 + v1) / 2 < up for w in (-wide - SMEAR, -wide, wide, wide + SMEAR)]
            us = sorted({*grid, *(e for e in [e for h in here for e in h[:2]] + lines if u[0] < e < u[1])})
            us = [us[0]] + [b for a, b in zip(us, us[1:]) if b - a > 1e-4]
            for a, b in zip(us, us[1:]):
                mid = (a + b) / 2
                if any(h[0] < mid < h[1] for h in here):
                    continue
                q = [(a, bend(a, v0)), (b, bend(b, v0)), (b, bend(b, v1)), (a, bend(a, v1))]
                if max(q[2][1] - q[1][1], q[3][1] - q[0][1]) < 2e-3:
                    continue
                places = np.array([s.at(p[0], p[1] - (sag(*p) if sag else 0.0), d) for p in q])
                tones = soiled(stains(places, top, foot, seed) * [1 - sooty(p, black) for p in q])
                # Beside a hole the wall lies behind the stones that stand out round it, or sees them. That made windows look scorched.
                edge = [any(h[0] - 0.36 < p[0] < h[1] + 0.36 and h[2] - 0.25 < p[1] < h[3] + 0.25 for h in near) for p in q]
                probes = [at + s.out * (0.12 if e else clear) for at, e in zip(places, edge)] if clear or any(edge) else None
                if new is not None and new(mid, (v0 + v1) / 2):
                    k.stone.brush, k.stone.shift = RUBBLE * patch, np.zeros(2)
                    k.stone.face(places, s.out, [(p[0], -p[1]) for p in q], tones=list(tones), probes=probes)
                    continue
                _, shift, hand = max(seam for seam in seams if seam[0] < mid)
                k.wall.brush, k.wall.shift = np.asarray(base(mid, (v0 + v1) / 2) if callable(base) else base, float), np.zeros(2)
                k.wall.face(places, s.out, [(hand * p[0] + shift * PICTURE, joint * PICTURE - (p[1] - y0)) for p in q], tones=list(tones), probes=probes)


def mended(seed, share=0.30):
    """Where a wall fell: in steps along the courses."""

    def new(u, y):
        row = round(y / 0.75)
        return noise([((u + 0.5 * (row % 2)) * 0.24, row * 0.32, 2.0)], seed)[0] > share

    return new


def ledge(k, s, u, y, high, out, base, long=2.4):
    """A string of cut stones along a wall."""
    n = max(1, round((u[1] - u[0]) / long))
    for a, b in zip(np.linspace(*u, n + 1), np.linspace(*u, n + 1)[1:]):
        k.plain(k.cut, s.frame(), (a + 0.004, b - 0.004), (y, y + high), (0.0, out + k.r.uniform(-0.012, 0.012)), base, skip="blr", spread=0.12)


def corbels(k, s, u, y, high, out, base, apart=1.3, free=lambda u: True):
    """Stones that carry a string or the eaves, where the wall is `free` for them."""
    n = max(1, round((u[1] - u[0]) / apart))
    for i in range(n):
        c = u[0] + (u[1] - u[0]) * (i + 0.5) / n
        if not free(c):
            continue
        k.plain(k.cut, s.frame(c, y, 0), (-0.14, 0.14), (0, high), (0.0, out), base, skip="bu", spread=0.12)


def quoins(k, corner, along, y, base=CUT * 0.76, proud=0.025, high=(0.36, 0.62)):
    """Long and short stones up a corner. `along` are the ways of the two walls from it."""
    (a, b), at, i = [unit(vec(*w)) for w in along], y[0], 0
    corner = vec(*corner)
    while at < y[1] - 0.05:
        h = k.r.uniform(*high)
        top = y[1] if y[1] - at - h < 0.25 else at + h
        far = [k.r.uniform(0.66, 0.92), k.r.uniform(0.44, 0.62)][:: 1 if i % 2 else -1]
        k.tint(k.cut, base, 0.15)
        for way, other, long in ((a, b, far[0]), (b, a, far[1])):
            out = -other * proud
            p = corner - a * proud - b * proud
            q = corner + way * long + out
            k.cut.quad(p + UP * (at + 0.005), q + UP * (at + 0.005), q + UP * (top - 0.005), p + UP * (top - 0.005), normal=-other)
            if at < 6.0:
                # Its end stands out from the wall.
                k.cut.quad(q + UP * (at + 0.005), q - out + UP * (at + 0.005), q - out + UP * (top - 0.005), q + UP * (top - 0.005), normal=way)
        at, i = top, i + 1


# Arches.


def ring(k, s, arch, r, d, n, base, soffit=True, lip=True, back=False, spread=0.17, uneven=0.02, fresh=0.0):
    """The cut stones of an arch, from `r[0]` to `r[1]` over its line and from `d[0]` to `d[1]` out of the wall."""
    turn = np.linspace(pi, 0, n + 1)
    m = k.cut
    m.brush, m.shift = np.asarray(base, float) * 0.34, np.zeros(2)
    joints = turn if n % 2 else turn[::2]
    for a, b in zip(joints, joints[1:]):
        # What lies in the joints. Without it the sky is seen through them.
        p, q, e, f = arch.at(a, r[0]), arch.at(a, r[1]), arch.at(b, r[1]), arch.at(b, r[0])
        m.quad(*(s.at(*c, d[1] - uneven - 0.03) for c in (p, q, e, f)), normal=s.out)
        if soffit:
            p, f = arch.at(a, r[0] + 0.03), arch.at(b, r[0] + 0.03)
            m.quad(s.at(*p, d[0]), s.at(*f, d[0]), s.at(*f, d[1] - 0.05), s.at(*p, d[1] - 0.05), normal=s.way(-p[0] - f[0], 2 * arch.low - p[1] - f[1], 0))
    for a, b in zip(turn, turn[1:]):
        k.tint(m, base * (1.5 if fresh and k.r.random() < fresh else 1.0), spread)
        out, gap = d[1] + k.r.uniform(-uneven, uneven), 0.007 / arch.r
        a, b = a - gap * pi / 2 / arch.turn, b + gap * pi / 2 / arch.turn
        ends = [(arch.at(a, r[0]), 0.0), (arch.at(a, r[1]), 0.0), (arch.at(b, r[1]), 1.0), (arch.at(b, r[0]), 1.0)]
        wide = arch.r * 2 * arch.turn / n
        flat = [(0, 0), (0, -(r[1] - r[0])), (wide, -(r[1] - r[0])), (wide, 0)]
        c = [e for e, _ in ends]
        m.face([s.at(*e, out) for e in c], s.out, flat)
        inward = lambda e: (-e[0], arch.low - e[1])
        for on, i, j, way in ((soffit, 0, 3, 1), (lip, 1, 2, -1)):
            if on:
                w = inward((np.array(c[i]) + c[j]) / 2)
                m.face([s.at(*c[i], d[0]), s.at(*c[j], d[0]), s.at(*c[j], out), s.at(*c[i], out)], s.way(w[0] * way, w[1] * way, 0), [(0, 0), (wide, 0), (wide, out - d[0]), (0, out - d[0])])
        if back:
            m.face([s.at(*e, d[0]) for e in c], -s.out, flat)


def vault(k, s, arch, d, base, n=32, seed=8, step=1.1, soot=()):
    """The underside of an arch. Smoke has blackened it over the fires at `soot`, as (u, d)."""
    m = k.wall
    m.brush, m.shift = np.asarray(base, float), k.r.uniform(0, 1, 2)
    turn = np.linspace(pi, 0, n + 1)
    line = [arch.at(t) for t in turn]
    run = [arch.r * 2 * arch.turn * i / n for i in range(n + 1)]
    ds = spread(*d, step)
    grid = np.array([[s.at(u, y, e) for e in ds] for u, y in line])
    tone = soiled(stains(grid.reshape(-1, 3), None, None, seed)).reshape(n + 1, len(ds), 3)
    for u0, d0 in soot:
        fall = np.exp(-((np.array(line)[:, :1] - u0) / 2.0) ** 2 - ((ds[None] - d0) / 1.5) ** 2)
        tone = tone * (1 - 0.80 * fall)[..., None]
    into = [s.way(-cos(arch.angle(t)), -sin(arch.angle(t)), 0) for t in turn]
    for i in range(n):
        for j in range(len(ds) - 1):
            c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            m.face([grid[a, b] for a, b in c], into[i] + into[i + 1], [(ds[b], -run[a]) for a, b in c], [into[a] for a, _ in c], [tone[a, b] for a, b in c])


def stones(gate, arch, wide=0.56):
    """How many stones an arch has. A pointed one has a joint in its point, and has it in half as many too."""
    n = max(9, round(arch.r * 2 * arch.turn / wide))
    return 8 * round(n / 8) if isinstance(arch, Pointed) else n | 1


def arches(k, gate, fires=()):
    """The low arch towards the country, that the leaves shut against, and the high one that they open under. Without leaves
    one arch goes right through."""
    inner = span(gate.inner, gate.half)
    n = stones(gate, inner)
    r, c, m = gate.middle_wall, gate.city, gate.country
    if gate.outer:
        outer = Segment(gate.outer[0], gate.half, gate.outer[1])
        q = stones(gate, outer)
        ring(k, m, outer, (0.52, 1.16), (-0.35, 0.10), q, CUT)
        ring(k, m, outer, (0.0, 0.56), (-0.80, -0.14), q, CUT * 0.86, lip=False)
        ring(k, m, outer, (1.16, 1.32), (0.0, 0.22), q // 2, CUT * 0.92, uneven=0.008)
        vault(k, m, outer, (-(gate.deep + gate.rebate), -0.72), WALL * 0.62, soot=fires)
        ring(k, r, outer, (0.0, 0.62), (-0.30, 0.03), q, CUT * 0.80, lip=False)
        coursed(k, r, (-gate.half, gate.half), (outer.y, inner.y + inner.b + 0.01), WALL * 0.80, step=1.4, seed=gate.seed + 13, top=inner.y + inner.b,
                low=lambda u: min(outer.high(u, 0.60), inner.high(u)), high=inner.high)
        vault(k, r, inner, (0.0, gate.deep - gate.rebate - 0.40), WALL * 0.70, seed=17)
        sides = ((m, outer, 1.30, 5), (c, inner, 1.10, 9))
    else:
        vault(k, c, inner, (0.40 - 2 * gate.deep, -0.40), WALL * 0.70, seed=17, soot=fires)
        ring(k, m, inner, (0.42, 0.98), (-0.30, 0.09), n, CUT, fresh=gate.fresh)
        ring(k, m, inner, (0.0, 0.46), (-0.42, -0.08), n, CUT * 0.90, lip=False, fresh=gate.fresh)
        ring(k, m, inner, (0.98, 1.12), (0.0, 0.20), n // 2, CUT * 0.90, uneven=0.008)
        sides = ((m, inner, 1.10, 5), (c, inner, 1.10, 9))
    ring(k, c, inner, (0.42, 0.98), (-0.30, 0.09), n, CUT, fresh=gate.fresh)
    ring(k, c, inner, (0.0, 0.46), (-0.42, -0.08), n, CUT * 0.90, lip=False, fresh=gate.fresh)
    ring(k, c, inner, (0.98, 1.12), (0.0, 0.20), n // 2, CUT * 0.90, uneven=0.008)
    for s, arch, grow, seed in sides:
        coursed(k, s, (-gate.half, gate.half), (arch.y, gate.string), WALL * vec(*gate.tone), step=1.1, seed=gate.seed + seed, top=gate.string, low=lambda u: arch.high(u, grow), new=mended(seed, gate.mend), most=3)
    # Each arch comes down on stones that stand out of the tower.
    for way in (-1, 1):
        f = Frame(0, way * gate.half)
        reach = lambda out: tuple(sorted((0.0, -way * out)))
        for i, out in enumerate((0.10, 0.17, 0.25)):
            y = inner.y - 0.78 + 0.26 * i
            ends = [(gate.rebate if gate.outer else -gate.deep) + 0.02, gate.deep - 0.02]
            if gate.bar:
                # The ends of the bar go up and down between them.
                ends[1:1] = [gate.bar[0] - 0.36, gate.bar[0] + 0.36]
            for a, b in zip(ends[::2], ends[1::2]):
                k.plain(k.cut, f, (a, b), (y, y + 0.255), reach(out), CUT * (0.80 + 0.05 * i), skip="u", spread=0.06)
        if gate.outer:
            for i, out in enumerate((0.07, 0.14)):
                y = outer.y - 0.44 + 0.22 * i
                k.plain(k.cut, f, (0.02 - gate.deep, gate.rebate - 0.02), (y, y + 0.215), reach(out), CUT * (0.72 + 0.05 * i), skip="u", spread=0.06)


def tip(k, x, y, z, long, wide):
    """The iron point of a stake, downwards."""
    c = [(-wide, -wide), (wide, -wide), (wide, wide), (-wide, wide)]
    k.iron.brush = RUST * 1.1
    for (a, b), (e, f) in zip(c, c[1:] + c[:1]):
        k.iron.face([vec(x + a, y, z + b), vec(x + e, y, z + f), vec(x, y - long, z)], vec(a + e, -wide * 0.4, b + f), [(0, 0), (0.1, 0), (0.05, 0.3)])


def portcullis(k, gate):
    """A grate of oak that hangs in its slot, with its points under the vault."""
    x, foot = gate.grate
    arch = span(gate.inner, gate.half)
    zs = np.linspace(-gate.half + 0.24, gate.half - 0.24, round((2 * gate.half - 0.48) / 0.43) + 1)
    for z in zs:
        top = arch.high(z) + 0.30
        if top - foot > 0.45:
            k.plain(k.oak, Frame(x, z), (-0.055, 0.055), (foot, top), (-0.055, 0.055), OAK * 0.95, skip="ud", spread=0.2)
            k.plain(k.iron, Frame(x, z), (-0.064, 0.064), (foot - 0.02, foot + 0.12), (-0.064, 0.064), RUST, skip="u")
            tip(k, x, foot - 0.02, z, 0.30, 0.055)
    y = foot + 0.30
    while y < arch.y + arch.b + 0.1:
        inside = [z for z in np.linspace(0, gate.half, 200) if arch.high(z) + 0.2 > y]
        if inside and inside[-1] > 0.4:
            k.plain(k.oak, Frame(x + 0.075), (-0.035, 0.035), (y - 0.065, y + 0.065), (-inside[-1], inside[-1]), OAK * 0.85, skip="fb", spread=0.2)
        y += 0.60
    # The slot that it goes up in.
    k.dark.brush = vec(0.03, 0.027, 0.024)
    turn = np.linspace(pi, 0, 25)
    for a, b in zip(turn, turn[1:]):
        (u0, y0), (u1, y1) = arch.at(a, -0.012), arch.at(b, -0.012)
        way = -cos((arch.angle(a) + arch.angle(b)) / 2), -sin((arch.angle(a) + arch.angle(b)) / 2)
        k.dark.quad(vec(x - 0.15, y0, u0), vec(x + 0.17, y0, u0), vec(x + 0.17, y1, u1), vec(x - 0.15, y1, u1), normal=vec(0, way[1], way[0]))


def merlon(k, s, u, y, out, base, seed, wide=1.40, high=1.0, cap=True):
    """One of the teeth of a parapet."""
    c, m = u, wide / 2
    coursed(k, s, (c - m, c + m), (y, y + high), base, step=1.5, seed=seed, top=y + high + 0.5, d=out, most=2)
    k.plain(k.cut, s.frame(c, 0, 0), (-m, m), (y, y + high), (out - 0.42, out - 0.004), CUT * 0.80, skip="fd" + ("u" if cap else ""))
    if cap:
        k.plain(k.cut, s.frame(c, y + high, 0), (-m - 0.07, m + 0.07), (0, 0.15), (out - 0.50, out + 0.08), CUT * k.r.uniform(0.84, 1.0))


def ringed(k, s, u, y):
    """An iron ring to tie a beast to."""
    k.plain(k.iron, s.frame(u, y, 0), (-0.03, 0.03), (-0.03, 0.05), (0, 0.05), RUST, skip="b")
    for i in range(8):
        a, b = 2 * pi * i / 8, 2 * pi * (i + 1) / 8
        k.pole(s.at(u + 0.09 * cos(a), y - 0.09 + 0.09 * sin(a), 0.03), s.at(u + 0.09 * cos(b), y - 0.09 + 0.09 * sin(b), 0.03), 0.010, RUST * 1.4, k.iron, 3, 1.0, ends=False)


# The store.


def store(k, gate, wood):
    """The walk on the wall was open once. Its battlements are walled up and carry a roof."""
    half, foot = gate.half, gate.string
    crown = foot + 2.15
    pitch, gap = 2 * half / gate.merlons, 0.98
    for s, fell, seed in ((gate.country, gate.fell[0], 21), (gate.city, gate.fell[1], 25)):
        ledge(k, s, (-half, half), foot - 0.22, 0.24, 0.24, CUT * 0.95)
        # In the middle the arch towards the city carries the string itself.
        arch = Segment(gate.inner[0], half, gate.inner[1])
        free = lambda u: s.out[0] < 0 and gate.outer or arch.high(u, 1.15) < foot - 0.66
        corbels(k, s, (-half, half), foot - 0.62, 0.40, 0.20, CUT * 0.86, free=free)
        for i in range(gate.merlons):
            c = -half + pitch * (i + 0.5)
            a, b, w = c - (pitch - gap) / 2, c + (pitch - gap) / 2, pitch - gap
            old = i not in fell
            if old:
                coursed(k, s, (a, b), (foot, crown), WALL * k.r.uniform(0.98, 1.14), step=1.2, seed=gate.seed + seed + i, top=crown + 0.6, most=3)
                for way, e in ((1, a), (-1, b)):
                    y, j = foot, 0
                    while y < crown - 0.05:
                        h = min(k.r.uniform(0.32, 0.46), crown - y)
                        x = sorted((e - way * 0.012, e + way * (0.36, 0.20)[j % 2]))
                        k.plain(k.cut, s.frame(), x, (y + 0.004, y + h - 0.004), (0.0, 0.012), CUT * 0.80, skip="blrud", spread=0.14)
                        y, j = y + h, j + 1
            else:
                k.stone.brush, k.stone.shift = RUBBLE * 1.08, np.zeros(2)
                coursed(k, s, (a, b), (foot, crown), step=1.2, seed=gate.seed + seed + i, top=crown + 0.6, new=lambda u, y: True)
            k.plain(k.cut, s.frame(c, crown, 0), (-w / 2 - 0.08, w / 2 + 0.08), (0, 0.17), (0.0, 0.09 if old else 0.05), CUT * (k.r.uniform(0.82, 0.98) if old else 0.70), skip="b")
        for i in range(gate.merlons + 1):
            c = -half + pitch * i
            a, b = max(c - gap / 2, -half), min(c + gap / 2, half)
            light = 0 < i < gate.merlons and (i % 3 == 1 or i in (gate.merlons // 2, gate.merlons // 2 + 3))
            hole = [(c - 0.23, c + 0.23, foot + 1.02, foot + 1.72)] if light else []
            coursed(k, s, (a, b), (foot, crown + 0.17), holes=hole, step=1.2, seed=gate.seed + seed + 40 + i, top=crown + 0.8, new=lambda u, y: True, d=-0.07)
            for h in hole:
                k.dark.brush = vec(0.10, 0.085, 0.07)
                k.dark.quad(*(s.at(u, y, -0.30) for u, y in ((h[0], h[2]), (h[1], h[2]), (h[1], h[3]), (h[0], h[3]))), normal=s.out)
                k.stone.brush = RUBBLE * 0.6
                for p, q, way in (((h[0], h[2]), (h[0], h[3]), (1, 0)), ((h[1], h[2]), (h[1], h[3]), (-1, 0)), ((h[0], h[2]), (h[1], h[2]), (0, 1)), ((h[0], h[3]), (h[1], h[3]), (0, -1))):
                    k.stone.quad(s.at(*p, -0.07), s.at(*q, -0.07), s.at(*q, -0.30), s.at(*p, -0.30), normal=s.way(*way, 0))
                for u in (c - 0.08, c + 0.08):
                    k.plain(k.iron, s.frame(u, h[2], -0.16), (-0.013, 0.013), (0, h[3] - h[2]), (-0.013, 0.013), RUST, skip="bud")
                k.plain(k.cut, s.frame(c, h[3], -0.07), (-0.36, 0.36), (0, 0.16), (0.0, 0.05), CUT, skip="b")
        # Boards from the coping up to the eaves, and the feet of the rafters over them.
        low = crown + 0.17
        k.oak.brush, k.oak.shift = DARK * 0.10, np.zeros(2)
        k.oak.quad(*(s.at(u, y, -0.10) for u, y in ((-half, low), (half, low), (half, gate.eave), (-half, gate.eave))), normal=s.out)
        at = -half
        while at < half - 0.05:
            wide = min(k.r.uniform(0.26, 0.46), half - at)
            k.plain(k.oak, s.frame(at + wide / 2, 0, 0), (-wide / 2 + 0.008, wide / 2 - 0.008), (low, gate.eave), (-0.10, -0.055 + k.r.uniform(0, 0.02)), OAK * k.r.uniform(0.72, 1.15), skip="lrbud", spread=0.10)
            at += wide
        wood.rail(s, (-half, half), gate.eave - 0.10, 0.22, 0.24, OAK * 0.9, 0.02, chip=0, ends=False, cut=6.0)
        n = round(2 * half / 1.05)
        for i in range(n):
            u = -half + 2 * half * (i + 0.5) / n
            k.beam(s.at(u, gate.eave + 0.16, -0.1), s.at(u, gate.eave - 0.12, 0.42), 0.11, 0.13, OAK * 0.9, chip=0)
    roof(k, gate)
    if gate.hoist is not None:
        hoist(k, gate, wood)


def roof(k, gate, over=0.55, rows=3):
    """Slates, with a ridge that has sunk between the towers."""
    m, rise = k.slate, gate.ridge - gate.eave
    n = max(4, round(2 * gate.half / 2.8))
    zs = np.linspace(-gate.half - 0.2, gate.half + 0.2, n + 1)
    m.brush, m.shift = vec(1, 1, 1), np.zeros(2)
    sunk = lambda z: 0.005 * gate.half * cos(z / gate.half * pi / 2)
    for side in (-1, 1):
        out = side * (gate.deep + over)
        grid = np.array([[vec(out * (1 - t), gate.eave - 0.05 + rise * t - 2 * sunk(z) * t + 0.03 * noise([(z * 0.4, t * 3, side)], 4)[0], z) for t in np.linspace(0, 1, rows + 1)] for z in zs])
        for i in range(n):
            for j in range(rows):
                c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                q = [grid[a, b] for a, b in c]
                m.face(q, vec(side * rise, gate.deep + over, 0), [(p[2], -5 * b / rows) for p, (_, b) in zip(q, c)], tones=[0.86 + 0.22 * noise([(p[2] * 0.6, p[1] * 0.9, side * 3.0)], 6)[0] for p in q])
        a, b, y, back = zs[0], zs[-1], gate.eave - 0.05, side * (gate.deep - 0.1)
        k.oak.brush = DARK * 0.5
        k.oak.quad(vec(out, y - 0.08, a), vec(out, y - 0.08, b), vec(out, y + 0.04, b), vec(out, y + 0.04, a), normal=vec(side, 0, 0))
        k.oak.quad(vec(out, y - 0.08, a), vec(out, y - 0.08, b), vec(back, y + 0.22, b), vec(back, y + 0.22, a), normal=-UP)


def hoist(k, gate, wood):
    """What is dear goes up out of the carts and into the store: a gable over the road, with a beam and a hook."""
    c, half, foot, top = gate.hoist, 1.35, gate.string + 0.1, gate.eave + 0.4
    face, base, ridge = gate.city, OAK, gate.eave + 1.95
    s = face.moved(0.62)
    for u in (c - half + 0.1, c, c + half - 0.1):
        k.beam(face.at(u, foot - 0.08, -0.3), face.at(u, foot - 0.08, 0.74), 0.20, 0.22, base, chip=0)
        k.beam(face.at(u, foot - 1.15, 0.06), face.at(u, foot - 0.14, 0.62), 0.15, 0.17, base * 0.95, chip=0, ends=False)
    for u, way in ((c - half, 1), (c + half, -1)):
        wood.stud(s, u, (foot, top), 0.20, 0.20, base, chip=0)
        wood.stud(s, u + way * 0.42, (foot, top), 0.15, 0.16, base, chip=0)
        k.beam(face.at(u, top, 0.0), face.at(u, top, 0.72), 0.18, 0.18, base, chip=0)
        side = Side(face.at(u, 0, 0), face.out, face.way(-way, 0, 0))
        for i in range(3):
            k.plain(k.oak, side.frame(0.10 + 0.21 * i, 0, 0), (-0.1, 0.1), (foot, top), (0.0, 0.03), base * k.r.uniform(0.7, 1.0), skip="blrud")
        k.plain(k.oak, s.frame(u + way * 0.21, 0, 0), (-0.21, 0.21), (foot, top), (-0.04, 0.02), base * 0.8, skip="blrud")
    for y in (foot + 0.1, top):
        wood.rail(s, (c - half - 0.1, c + half + 0.1), y, 0.22, 0.21, base, chip=0)
    k.dark.brush = vec(0.09, 0.075, 0.06)
    k.dark.quad(s.at(c - 0.95, foot, -0.9), s.at(c + 0.95, foot, -0.9), s.at(c + 0.95, top, -0.9), s.at(c - 0.95, top, -0.9), normal=s.out)
    for i in range(4):
        k.plain(k.oak, s.frame(c - 0.80 + 0.21 * i, 0, 0), (-0.10, 0.10), (foot + 0.24, top - 0.12), (-0.07, -0.03 + 0.012 * (i % 2)), OAK * k.r.uniform(1.1, 1.4), skip="bud")
    for y in (foot + 0.7, top - 0.6):
        k.plain(k.iron, s.frame(c - 0.48, y, 0), (-0.42, 0.36), (-0.03, 0.03), (-0.03, 0.0), RUST, skip="blr")
    # The gable, its boards and its two slopes of slate.
    up = lambda u: top + 0.1 + (ridge - top - 0.1) * (1 - abs(u - c) / (half + 0.12))
    us = np.linspace(c - half - 0.1, c + half + 0.1, 11)
    for a, b in zip(us, us[1:]):
        k.tint(k.oak, base * 0.95, 0.2)
        k.oak.face([s.at(a + 0.006, top, 0.02), s.at(b - 0.006, top, 0.02), s.at(b - 0.006, up(b), 0.02), s.at(a + 0.006, up(a), 0.02)], s.out, [(a, -top), (b, -top), (b, -up(b)), (a, -up(a))])
    for way in (-1, 1):
        low, tip = (c + way * (half + 0.45), top - 0.22), (c, ridge + 0.14)
        q = [face.at(*low, -2.2), face.at(*low, 1.15), face.at(*tip, 1.15), face.at(*tip, -2.2)]
        k.slate.brush, k.slate.shift = vec(1, 1, 1) * 0.95, np.zeros(2)
        k.slate.face(q, face.way(way * 0.8, 1, 0), [(0, 0), (3.35, 0), (3.35, -2.3), (0, -2.3)])
        k.beam(face.at(low[0], low[1] - 0.05, 1.10), face.at(tip[0], tip[1] - 0.06, 1.10), 0.07, 0.17, base, chip=0)
        k.oak.brush = DARK * 0.5
        k.oak.face([p - UP * 0.05 for p in q], face.way(-way * 0.8, -1, 0), [(0, 0), (3, 0), (3, 2), (0, 2)])
    beam = ridge - 0.42
    k.beam(face.at(c, beam, -0.5), face.at(c, beam, 2.05), 0.22, 0.27, base * 1.05, chip=0.02)
    k.beam(face.at(c, beam - 0.95, 0.66), face.at(c, beam - 0.12, 1.55), 0.13, 0.14, base, chip=0)
    disc(k, face.moved(1.80), c, beam - 0.36, 0.17, 0.0, 0.10, n=10)
    low = 8.9
    k.rope([face.at(c, beam - 0.4, 1.86), face.at(c, low + 0.62, 1.86)], 0.024, n=4)
    # A bale from the wharves in its sacking, on its way up.
    f = face.frame(c, low, 1.86)
    k.block(f, (-0.42, 0.42), (-0.62, 0.0), (-0.34, 0.34), vec(0.62, 0.52, 0.38), m=k.sack)
    for x in (-0.2, 0.2):
        for z in (-0.35, 0.35):
            k.rope([f.at(x, 0.0, z), f.at(x, -0.62, z)], 0.014, n=3)
        k.rope([f.at(x, 0.0, 0.0), f.at(0, 0.62, 0.0)], 0.016, n=3)


# Towers.


def towers(k, gate, openings):
    """The faces of the towers with their dirt, in the outline that the city has. The city hangs its own windows and doors in
    the holes, which `openings` tells of: by tower, for each side of its outline, as (u, y, wide, high, kind)."""
    for t, (name, outline) in enumerate(gate.towers):
        ring_ = [vec(x, 0, z) for x, z in outline]
        inside = sum(ring_) / 4
        for e in range(4):
            a, b = ring_[e], ring_[(e + 1) % 4]
            long = float(np.linalg.norm(b - a))
            out = np.cross(b - a, UP)
            out = out if out @ (a - inside) > 0 else -out
            s, seed = Side(a, b - a, out), gate.seed + 31 + 10 * t + e
            holes = [(u - w / 2, u + w / 2, y - h / 2, y + h / 2) for u, y, w, h, _ in openings[name][e]]
            # The side that nobody comes near, for the wall of the city goes on from it.
            away = abs((a + b)[2] / 2) > abs(inside[2]) + 1
            loops = [] if away else [(long * (i + 0.5) / 5, 15.6) for i in range(5) if (i + e + t) % 3]
            slots = [(u - 0.13, u + 0.13, y, y + 1.10) for u, y in loops]
            soot = [(u, y, 0.13, 1.7 + 1.5 * abs(noise([(u * 0.9, y, seed)], 4)[0])) for u, y in loops]
            old = (lambda u, y: y < gate.boulders + 1.5 * noise([(u * 0.23, 0.0, seed)], 9)[0]) if gate.boulders else None
            coursed(k, s, (0, long), (-0.05, gate.tower_eave), WALL * 1.02 * vec(*gate.tone), holes + slots, 3.2 if away else 2.2, seed, gate.tower_eave, 0.0, new=old, soot=soot)
            for u, y, w, h, kind in openings[name][e]:
                if away:
                    continue
                # Dressed stones on both sides of it. The city has made its sill and its lintel.
                for way in (-1, 1):
                    k.tint(k.cut, CUT * 0.86, 0.10)
                    x = sorted((u + way * w / 2, u + way * (w / 2 + (0.26 if kind == "door" else 0.19))))
                    foot = max(y - h / 2, 0.0)
                    k.cut.quad(s.at(x[0], foot, 0.02), s.at(x[1], foot, 0.02), s.at(x[1], y + h / 2, 0.02), s.at(x[0], y + h / 2, 0.02), normal=s.out)
            for u0, u1, y0, y1 in slots:
                k.dark.brush = vec(0.05, 0.043, 0.036)
                k.dark.quad(s.at(u0, y0, -0.35), s.at(u1, y0, -0.35), s.at(u1, y1, -0.35), s.at(u0, y1, -0.35), normal=s.out)
                k.wall.brush, k.wall.shift = WALL * 0.45, np.zeros(2)
                for p, q, way in (((u0, y0), (u0, y1), (1, 0)), ((u1, y0), (u1, y1), (-1, 0)), ((u0, y0), (u1, y0), (0, 1)), ((u0, y1), (u1, y1), (0, -1))):
                    k.wall.quad(s.at(*p, 0), s.at(*q, 0), s.at(*q, -0.35), s.at(*p, -0.35), normal=s.way(*way, 0))
                for x in ((u0 - 0.17, u0), (u1, u1 + 0.17)):
                    k.tint(k.cut, CUT * 0.86, 0.10)
                    k.cut.quad(s.at(x[0], y0, 0.02), s.at(x[1], y0, 0.02), s.at(x[1], y1, 0.02), s.at(x[0], y1, 0.02), normal=s.out)
                k.plain(k.cut, s.frame((u0 + u1) / 2, y0 - 0.15, 0), (-0.36, 0.36), (0, 0.15), (0.0, 0.07), CUT * 0.86, skip="b")
                k.plain(k.cut, s.frame((u0 + u1) / 2, y1, 0), (-0.34, 0.34), (0, 0.2), (0.0, 0.03), CUT * 0.86, skip="b")
            if not away:
                ledge(k, s, (0, long), 13.35, 0.20, 0.13, CUT * 0.92, 4.0)
            # Under the slates, that the city lays: they come down past the wall.
            ledge(k, s, (0, long), gate.tower_eave - 0.52, 0.30, 0.24, CUT * 0.92, 4.0)
            corbels(k, s, (0, long), gate.tower_eave - 0.94, 0.42, 0.20, CUT * 0.84, 1.7)
            quoins(k, a, (ring_[e - 1] - a, b - a), (0.0, gate.tower_eave - 0.94))
            rise = gable(ring_, e)
            if rise:
                line = lambda u: gate.tower_eave + rise * (1 - abs(2 * u / long - 1))
                coursed(k, s, (0, long), (gate.tower_eave - 0.22, gate.tower_eave + rise), WALL * vec(*gate.tone), step=2.4, seed=seed + 5, top=gate.tower_eave + rise + 0.5, high=line, d=0.02)


def gable(ring_, e):
    """How high the gable is on a side of a house with four corners, or 0. The city sets it on the two short sides
    (`add_building_roof`)."""
    long = [float(np.linalg.norm(np.subtract(ring_[(i + 1) % 4], ring_[i]))) for i in (0, 1)]
    return min(4.2, max(1.25, min(long) * 0.32 + 0.65)) if e % 2 == (0 if long[0] <= long[1] else 1) else 0.0


# Leaves.


def nail(k, s, u, y, d, r=0.034):
    """The rose head of a nail: four small slopes."""
    c = [(-r, -r), (r, -r), (r, r), (-r, r)]
    for (a, b), (e, f) in zip(c, c[1:] + c[:1]):
        k.iron.face([s.at(u + a, y + b, d), s.at(u + e, y + f, d), s.at(u, y, d + r * 0.75)], s.way((a + e) / 2, (b + f) / 2, r * 0.9), [(0, 0), (0.1, 0), (0.05, 0.1)])


def board(k, s, u, y, d, base):
    """A board of a gate. Water stands at its foot some days of the year: it is black there, with a line of silt over it."""
    levels = [y[0], *(v for v in (0.34, 0.68, 0.76, 1.5, 4.4) if y[0] + 0.05 < v < y[1] - 0.05), y[1]]
    tone = lambda v: np.interp(v, (0.1, 0.34, 0.68, 0.72, 0.80, 1.5, 4.4, 7.2), (0.34, 0.42, 0.62, 1.12, 0.92, 0.95, 1.05, 0.86))
    k.tint(k.oak, base, 0.07)
    for v0, v1 in zip(levels, levels[1:]):
        k.oak.face([s.at(u[0], v0, d), s.at(u[1], v0, d), s.at(u[1], v1, d), s.at(u[0], v1, d)], s.out, [(u[0], -v0), (u[1], -v0), (u[1], -v1), (u[0], -v1)], tones=[tone(v0), tone(v0), tone(v1), tone(v1)])


def strap(k, s, u0, u1, y, d, split=True):
    """A flat iron with its nails, drawn out to a fork at its end."""
    way = 1 if u1 > u0 else -1
    end = u1 - way * 0.55 if split else u1
    a, b = sorted((u0, end))
    k.plain(k.iron, s.frame(0, 0, 0), (a, b), (y - 0.085, y + 0.085), (d, d + 0.014), RUST, skip="blr", spread=0.08)
    if split:
        for up in (-1, 1):
            line = [(end - way * 0.03, y + up * 0.045, 0.10), (end + way * 0.30, y + up * 0.13, 0.07), (end + way * 0.50, y + up * 0.25, 0.045), (end + way * 0.42, y + up * 0.32, 0.02)]
            for (p, q, w), (e, f, v) in zip(line, line[1:]):
                on = unit(vec(e - p, f - q, 0))
                off = vec(-on[1], on[0], 0)
                c = [(p + off[0] * w / 2, q + off[1] * w / 2), (p - off[0] * w / 2, q - off[1] * w / 2), (e - off[0] * v / 2, f - off[1] * v / 2), (e + off[0] * v / 2, f + off[1] * v / 2)]
                k.iron.face([s.at(*g, d + 0.013) for g in c], s.out, [(0, 0), (0.1, 0), (0.1, 0.3), (0, 0.3)])
    for u in np.arange(a + 0.18, b - 0.05, 0.62):
        nail(k, s, u, y, d + 0.014, 0.036)


def disc(k, s, u, y, r, d0, d1, n=14):
    """A wheel of one block of oak with an iron tyre."""
    at = lambda t, rad, d: s.at(u + rad * cos(t), y + rad * sin(t), d)
    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        k.iron.brush = RUST * 1.3
        k.iron.face([at(a, r - 0.035, d1), at(b, r - 0.035, d1), at(b, r, d1), at(a, r, d1)], s.out, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
        k.iron.face([at(a, r, d0), at(b, r, d0), at(b, r, d1), at(a, r, d1)], s.way(cos((a + b) / 2), sin((a + b) / 2), 0), [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
        k.oak.brush = OAK * 0.9
        k.oak.face([s.at(u, y, d1 - 0.008), at(a, r - 0.035, d1 - 0.008), at(b, r - 0.035, d1 - 0.008)], s.out, [(0, 0), (r * cos(a), r * sin(a)), (r * cos(b), r * sin(b))])
    k.plain(k.iron, s.frame(u, y, d1 - 0.02), (-0.06, 0.06), (-0.06, 0.06), (0, 0.05), RUST, skip="b")


def leaf(k, gate, side, wicket):
    """One leaf as it hangs shut, from its hinge. `side` is the way along the wall that it goes. The face towards the country
    is the one that is seen when it stands open along the tower."""
    form = gate.leaves
    long, tall, r = form.long, form.high, k.r
    s, b = Side((0, 0, 0), (0, 0, side), (-1, 0, 0)), Side((0, 0, 0), (0, 0, side), (1, 0, 0))
    front, foot, hub = form.thick / 2, 0.11, long - 1.05
    door = form.door if wicket else None
    beside = lambda u, more: door and door[0] - more < u < door[1] + more
    # Broad boards of old oak, no two of one width. Some at the foot have been let in anew.
    u, edges = 0.0, []
    while u < long - 0.02:
        wide = r.uniform(0.29, 0.47)
        wide = long - u if long - u - wide < 0.2 else wide
        edges.append((u, u + wide))
        u += wide
    for i, (a, e) in enumerate(edges):
        tone = OAK * r.uniform(0.66, 1.12) * vec(1, r.uniform(0.97, 1.03), r.uniform(0.94, 1.08))
        proud, low, c = front - 0.075 + r.uniform(-0.010, 0.010), foot + r.uniform(-0.02, 0.05), (a + e) / 2
        spans = [(low, tall - 0.02, tone)]
        if i % 9 in (4, 5) and not beside(c, 0.4):
            cut = 2.5 + 0.45 * (i % 9 == 5)
            spans = [(low, cut - 0.006, tone * 1.32), (cut + 0.006, tall - 0.02, tone)]
        if beside(c, 0.05):
            spans = [(door[3] + 0.02, tall - 0.02, tone)]
        for y0, y1, t in spans:
            board(k, s, (a + 0.008, e - 0.008), (y0, y1), proud, t)
        k.plain(k.oak, b.frame(c, 0, 0), ((a - e) / 2 + 0.006, (e - a) / 2 - 0.006), (foot + 0.02, tall - 0.02), (0.0, 0.15), OAK * r.uniform(0.6, 0.9), skip="blrud", spread=0.1)
    for f in (s, b):
        k.oak.brush, k.oak.shift = DARK * 0.10, np.zeros(2)
        k.oak.quad(f.at(0, foot, 0.12), f.at(long, foot, 0.12), f.at(long, tall - 0.05, 0.12), f.at(0, tall - 0.05, 0.12), normal=f.out)
    # The post that it hangs by, the one where the leaves meet, and a capping that the rain runs off.
    k.beam(s.at(0.17, 0.02, 0.0), s.at(0.17, tall, 0.0), 0.34, 2 * front, OAK * 0.95, up=s.out, chip=0.03, cut=3.6)
    k.beam(s.at(long - 0.15, foot, 0.0), s.at(long - 0.15, tall, 0.0), 0.30, 2 * front, OAK, up=s.out, chip=0.04, cut=3.6)
    k.beam(s.at(0.0, tall - 0.075, 0.0), s.at(long, tall - 0.075, 0.0), 2 * front, 0.15, OAK * 0.82, chip=0, cut=5.0)
    kicking(k, s, front, foot, long, hub, door)
    # Three long straps from the hinges with split ends, short ones that hold the other post, and the nails of the ledgers.
    for y, share in ((1.62, 0.79), (3.95, 0.70), (6.25, 0.83)):
        y = y * tall / 7.2
        strap(k, s, 0.0, door[0] - 0.22 if door and y < door[3] else long * share, y, front - 0.072)
        strap(k, s, long - 0.02, long - (2.4 if y > 2 else 3.0) * min(1, long / 16), y, front - 0.072)
        for i, (a, e) in enumerate(edges):
            c = (a + e) / 2
            if not (beside(c, 0.2) and y < door[3] + 0.1):
                nail(k, s, c + r.uniform(-0.03, 0.03), y + (0.21 if i % 2 else -0.21) + r.uniform(-0.012, 0.012), front - 0.072)
    # A drawn rod from the head of the post to the toe holds up a leaf as heavy as six carts.
    p, q = (0.32, tall - 0.34), (long - 0.82, 2.05)
    k.beam(s.at(*p, front + 0.0), s.at(*q, front + 0.0), 0.030, 0.085, RUST * 0.95, chip=0, m=k.iron, ends=False)
    for u, y in (p, q, tuple((np.array(p) + q) / 2)):
        k.plain(k.iron, s.frame(u, y, front - 0.07), (-0.13, 0.13), (-0.10, 0.10), (0, 0.10), RUST, skip="b")
    k.dark.brush = vec(0.05, 0.045, 0.04)
    k.dark.quad(s.at(hub - 0.42, foot, front - 0.06), s.at(hub + 0.42, foot, front - 0.06), s.at(hub + 0.42, 0.72, front - 0.06), s.at(hub - 0.42, 0.72, front - 0.06), normal=s.out)
    disc(k, s, hub, 0.36, 0.34, front - 0.08, front)
    if door:
        porters(k, s, door, front)
    if side == -1:
        cover(k, s, gate, front, foot, tall)
    # Its other side: ledgers and posts, with braces between them.
    for y in (0.75, 3.6, 6.45):
        k.beam(b.at(0.2, y * tall / 7.2, 0.29), b.at(long - 0.2, y * tall / 7.2, 0.29), 0.22, 0.34, OAK * 0.9, chip=0, cut=5.0)
    n = max(3, round(long / 3.2))
    posts = np.linspace(0.3, long - 0.3, n + 1)
    for u0, u1 in zip(posts, posts[1:]):
        for y0, y1 in ((0.95, 3.42), (3.80, 6.27)):
            k.beam(b.at(u0, y0 * tall / 7.2, 0.27), b.at(u1, y1 * tall / 7.2, 0.27), 0.16, 0.22, OAK * 0.85, up=b.out, chip=0, ends=False)
        k.beam(b.at(u1, 0.2, 0.25), b.at(u1, tall - 0.1, 0.25), 0.26, 0.18, OAK * 0.9, up=b.out, chip=0, cut=3.6)


# Between the leaves there is a gap that they swing in, and a lath covers it on the outside. It goes so far over each of them.
GAP, LAP = 0.16, 0.05


def cover(k, s, gate, front, foot, tall):
    """It is nailed to the one leaf. As both swing, its free edge comes 18 mm nearer to the other, so it stands off by more than that."""
    long = gate.leaves.long
    a, b, d = long - LAP, long + GAP + LAP, front + 0.025
    n = 4
    for y0, y1 in zip(np.linspace(foot, tall, n + 1), np.linspace(foot, tall, n + 1)[1:]):
        k.plain(k.lath, s.frame(), (a, b), (y0, y1), (d, d + 0.055), OAK * 1.05, skip="du" if y0 > foot and y1 < tall else "u" if y1 < tall else "d" if y0 > foot else "", spread=0.05, grain=0)
        k.plain(k.lath, s.frame(), (a, long), (y0, y1), (front - 0.01, d), OAK * 0.6, skip="fud", spread=0.05, grain=0)
    for y in np.arange(foot + 0.35, tall - 0.2, 0.62):
        k.lath.brush = vec(0.03, 0.027, 0.025)
        k.lath.quad(*(s.at(a + 0.028 + u, y + v, d + 0.057) for u, v in ((-0.014, -0.014), (0.014, -0.014), (0.014, 0.014), (-0.014, 0.014))), normal=s.out)


def kicking(k, s, front, foot, long, hub, door):
    """Two courses of elm along the foot, for the hubs of the carts. They have worn it pale at the height of an axle."""
    spans = [(0.36, long - 0.32)] if not door else [(0.36, door[0] - 0.17), (door[1] + 0.17, long - 0.32)]
    for u0, u1 in spans:
        for y0, y1, base in ((foot + 0.02, 0.53, 0.50), (0.55, 0.98, 0.98)):
            a = u0
            while a < u1 - 0.05:
                b = min(a + k.r.uniform(2.3, 3.9), u1)
                b = u1 if u1 - b < 0.7 else b
                e = hub - 0.42 if y0 < 0.6 and a < hub + 0.42 and b > hub - 0.42 else b
                if e - a > 0.1:
                    k.plain(k.oak, s.frame(), (a + 0.006, e - 0.006), (y0, y1), (front - 0.09, front - 0.02), OAK * base * vec(1.0, 0.98, 0.95), skip="b", spread=0.12)
                    for u in np.arange(a + 0.3, e - 0.1, 1.1):
                        nail(k, s, u, (y0 + y1) / 2 + k.r.uniform(-0.1, 0.1), front - 0.022, 0.028)
                a = b
    # Long scars, where hubs have gone along it.
    for _ in range(round(long)):
        u, far = k.r.uniform(1.0, long - 2.6), k.r.uniform(0.35, 1.5)
        if door and u < door[1] + 0.2 and u + far > door[0] - 0.2:
            continue
        y, high = k.r.uniform(0.66, 0.92), k.r.uniform(0.010, 0.032)
        k.tint(k.oak, OLD * 0.72, 0.15)
        d = front - 0.016
        k.oak.face([s.at(u, y, d), s.at(u + far * 0.5, y - high / 2, d), s.at(u + far, y + 0.01, d), s.at(u + far * 0.45, y + high / 2, d)], s.out, [(0, u), (0, u + far / 2), (0.03, u + far), (0.03, u + far / 2)])


def porters(k, s, door, front):
    """The porter's own small door in the leaf, for the hours when the gate is shut."""
    a, b, y0, y1 = door
    base = OAK * 1.35
    d = front - 0.09
    for u in (a - 0.07, b + 0.07):
        k.beam(s.at(u, 0.11, d), s.at(u, y1 + 0.12, d), 0.17, 0.17, base * 0.82, up=s.out, chip=0)
    k.beam(s.at(a - 0.2, y1 + 0.07, d), s.at(b + 0.2, y1 + 0.07, d), 0.18, 0.20, base * 0.86, chip=0.02)
    k.beam(s.at(a - 0.02, 0.20, d), s.at(b + 0.02, 0.20, d), 0.18, 0.19, base * 1.5, chip=0.05)
    k.dark.brush = vec(0.05, 0.045, 0.04)
    k.dark.quad(s.at(a, y0, 0.125), s.at(b, y0, 0.125), s.at(b, y1, 0.125), s.at(a, y1, 0.125), normal=s.out)
    n = 5
    for i in range(n):
        u0, u1 = a + (b - a) * i / n, a + (b - a) * (i + 1) / n
        board(k, s, (u0 + 0.006, u1 - 0.006), (y0 + 0.02, y1 - 0.02), front - 0.085 + 0.006 * (i % 2), base * k.r.uniform(0.82, 1.1))
    for y in (y0 + 0.36, y1 - 0.34):
        strap(k, s, b - 0.01, a + 0.12, y, front - 0.076, split=False)
    # A grating at the height of the eyes, a ring, and the plate that hands have worn bright.
    m, y, d = (a + b) / 2, 1.78, front - 0.074
    k.dark.quad(s.at(m - 0.13, y - 0.13, d), s.at(m + 0.13, y - 0.13, d), s.at(m + 0.13, y + 0.13, d), s.at(m - 0.13, y + 0.13, d), normal=s.out)
    for e in (-0.13, -0.045, 0.045, 0.13):
        k.plain(k.iron, s.frame(m, y, d), (e - 0.012, e + 0.012), (-0.15, 0.15), (0, 0.016), RUST, skip="bud")
        k.plain(k.iron, s.frame(m, y, d), (-0.15, 0.15), (e - 0.012, e + 0.012), (0, 0.012), RUST, skip="blr")
    k.plain(k.iron, s.frame(a + 0.16, 1.18, d), (-0.07, 0.07), (-0.13, 0.13), (0, 0.008), RUST * 3.2, skip="blrud")
    for i in range(8):
        t0, t1 = 2 * pi * i / 8, 2 * pi * (i + 1) / 8
        k.pole(s.at(a + 0.16 + 0.075 * cos(t0), 1.13 + 0.075 * sin(t0), front - 0.045), s.at(a + 0.16 + 0.075 * cos(t1), 1.13 + 0.075 * sin(t1), front - 0.045), 0.011, RUST * 1.6, k.iron, 3, 1.0, ends=False)
    # What the porter counts in chalk beside it: loads that went out after dark.
    for row, count in enumerate((5, 5, 3)):
        for j in range(count):
            x, y = b + 0.42 + 0.075 * j + 0.03 * row, 1.95 - 0.20 * row
            q = [(x, y), (x + 0.014, y), (x + 0.024, y + 0.14), (x + 0.010, y + 0.14)] if j < 4 else [(x - 0.31, y + 0.03), (x - 0.30, y + 0.015), (x - 0.03, y + 0.11), (x - 0.04, y + 0.125)]
            k.cut.brush, k.cut.shift = vec(1.25, 1.25, 1.2), np.zeros(2)
            k.cut.face([s.at(*p, front - 0.058) for p in q], s.out, [(0, 0), (0.01, 0), (0.01, 0.1), (0, 0.1)])


def bar(k, gate, locked):
    """The bar of three baulks scarfed into one, from its middle, and the chains that lift it into the vault. They are as long
    as they have to be when it is down, and the rest of them is in the store when it is up."""
    _, raised = gate.bar
    inner = span(gate.inner, gate.half)
    long = gate.half + 0.9
    cuts = [-long, -long * 0.33, long * 0.35, long]
    for a, b in zip(cuts, cuts[1:]):
        k.beam(vec(0, 0, a), vec(0, 0, b), 0.60, 0.46, OAK * k.r.uniform(1.15, 1.45), chip=0.035, cut=4.0)
    bands = [z + e for z in cuts[1:3] for e in (-0.75, -0.25, 0.25, 0.75)]
    holds = [gate.half * e for e in (-0.70, -0.21, 0.21, 0.70)]
    for z in bands + holds:
        k.plain(k.iron, Frame(0, z), (-0.31, 0.31), (-0.24, 0.24), (-0.06, 0.06), RUST, spread=0.05)
    for z in holds:
        top = inner.high(z) + 0.5 - locked
        for i in range(ceil((top - 0.24) / 0.26)):
            y, flat = 0.24 + 0.26 * i, i % 2
            wide = (0.05, 0.012) if flat else (0.012, 0.05)
            k.plain(k.iron, Frame(0, z, 0, y), (-wide[0], wide[0]), (-0.03, 0.29), (-wide[1], wide[1]), RUST * 1.1, skip="ud")


def slots(k, gate):
    """What the chains go up through, and the chases that the ends of the bar go down in."""
    x, raised = gate.bar
    inner = span(gate.inner, gate.half)
    k.dark.brush = vec(0.03, 0.027, 0.024)
    for e in (-0.70, -0.21, 0.21, 0.70):
        z = gate.half * e
        k.dark.quad(*(vec(x + dx, inner.high(z + dz) - 0.012, z + dz) for dx, dz in ((-0.2, -0.24), (0.2, -0.24), (0.2, 0.24), (-0.2, 0.24))), normal=-UP)
    for way in (-1, 1):
        s = Side((0, 0, way * gate.half), (1, 0, 0), (0, 0, -way))
        k.dark.quad(s.at(x - 0.36, 2.86, 0.006), s.at(x + 0.36, 2.86, 0.006), s.at(x + 0.36, inner.y + 0.05, 0.006), s.at(x - 0.36, inner.y + 0.05, 0.006), normal=s.out)
        for u in (x - 0.42, x + 0.42):
            k.plain(k.oak, s.frame(u, 0, 0), (-0.06, 0.06), (2.86, inner.y - 0.78), (0.0, 0.05), OAK * 0.8, skip="bud")


def flag(k, points, base, tones=None, spread=0.14):
    """A flag in the ground, in one piece. Its picture is turned and laid as chance will have it."""
    m = k.paving
    k.tint(m, base, spread)
    e, turn = k.r.uniform(0, 2 * pi), k.r.uniform(0, 4.0, 2)
    m.face(points, UP, [(p[0] * cos(e) - p[2] * sin(e) + turn[0], p[0] * sin(e) + p[2] * cos(e) + turn[1]) for p in points], tones=tones)


def bed(k, points, gate):
    """What flags lie in."""
    k.paving.brush, k.paving.shift = FLAGS * gate.flags * 0.30, np.zeros(2)
    k.paving.face(points, UP, [(p[0], p[2]) for p in points])


def sill(k, gate):
    """The sill of the gate, greasy and hollow from wheels, and the tracks that the toe of each leaf has worn."""
    half, f = gate.half, Frame()
    ruts = [c + e for c in gate.lanes for e in (-gate.track, gate.track)]
    z = -half + 0.02
    while z < half - 0.05:
        long = min(k.r.uniform(0.8, 1.6), half - z)
        long = half - z if half - z - long < 0.4 else long
        for x0, x1 in ((-1.35, -0.52), (-0.50, 0.42)):
            cuts = sorted({z, z + long, *(e + w for e in ruts for w in (-0.11, 0.11) if z < e + w < z + long)})
            for a, b in zip(cuts, cuts[1:]):
                near = min(abs((a + b) / 2 - e) for e in ruts)
                rut = near < 0.11
                gap, y = (0, STREET + 0.006) if rut else (0.004, STREET + 0.014)
                tone = FLAGS * gate.flags * (0.52 if rut else 1.0 - 0.2 * np.exp(-near))
                flag(k, [vec(x0, y, a + gap), vec(x1, y, a + gap), vec(x1, y, b - gap), vec(x0, y, b - gap)], tone, spread=0.04 if rut else 0.16)
                if not rut:
                    k.plain(k.paving, f, (x0, x1), (-0.10, y), (a + gap, b - gap), tone, skip="du", spread=0.03)
        z += long
    # The joints are full of dirt. The lime on the street under them shone through.
    bed(k, [vec(-1.35, STREET + 0.003, -half), vec(0.42, STREET + 0.003, -half), vec(0.42, STREET + 0.003, half), vec(-1.35, STREET + 0.003, half)], gate)
    if not gate.leaves:
        return
    radius, n = gate.leaves.long - 1.05, round(gate.leaves.long * 1.5)
    for way in (-1, 1):
        hinge = vec(0, 0, way * half)
        at = lambda t, r, y: hinge + vec(r * sin(t), y, -way * r * cos(t))
        # No two of the flags are as long or as broad, and the wheel has worn all of them hollow and dark in the middle.
        turns = pi / 2 * (np.arange(n + 1) + np.r_[0, k.r.uniform(-0.28, 0.28, n - 1), 0]) / n
        for a, b in zip(turns, turns[1:]):
            tone, gap = FLAGS * gate.flags * k.r.uniform(0.72, 1.08), k.r.uniform(0.0004, 0.0012)
            wide = [0.27 + k.r.uniform(-0.07, 0.06) for _ in range(2)]
            bed(k, [at(a, radius - wide[0], STREET + 0.003), at(b, radius - wide[0], STREET + 0.003), at(b, radius + wide[1], STREET + 0.003), at(a, radius + wide[1], STREET + 0.003)], gate)
            for r0, r1, y0, y1, t0, t1 in ((-wide[0], -0.06, 0.012, 0.006, 1.0, 0.74), (-0.06, 0.06, 0.006, 0.006, 0.60, 0.60), (0.06, wide[1], 0.006, 0.012, 0.74, 1.0)):
                flag(k, [at(a + gap, radius + r0, STREET + y0), at(b - gap, radius + r0, STREET + y0), at(b - gap, radius + r1, STREET + y1), at(a + gap, radius + r1, STREET + y1)], tone, [t0, t0, t1, t1], 0.03)


# The wall of the city.


# The game has the walls in the limestone of the city, and the tools in that of the Tally Bridge, which is darker.
LIMESTONE = np.array((0.62, 0.60, 0.57)) / np.array((0.7874, 0.7305, 0.6038))
# How thick it is, how high its walk lies, and how far this stone stands out from the old. What stops a body goes half a
# metre farther out than that.
THICK, WALK, COAT = 3.2, 14.0, 0.03


def town(way):
    """The side of the wall that lies towards the city."""
    out = np.cross(vec(way[0], 0, way[1]), UP)
    return out if out[0] > 0 else -out


def wall_end(k, gate, at, way, long, seed, pier):
    """The wall of the city where it ends beside a gate, in the stone of the towers, for `long` metres from its end `at`. The old
    stone is behind it. A `pier` stands where the two meet."""
    d, side = unit(vec(way[0], 0, way[1])), town(way)
    first, half, tone = vec(at[0], 0, at[1]) - d * COAT, THICK / 2 + COAT, WALL * 1.02 * vec(*gate.tone)
    for n, out in enumerate((side, -side)):
        s = Side(first + out * half, d, out)
        coursed(k, s, (0, long + COAT), (-0.4, WALK), tone, step=2.2, seed=seed + n, top=WALK, foot=0.0)
        ledge(k, s, (0, long), WALK - 0.30, 0.28, 0.20, CUT * 0.92, 4.0)
        corbels(k, s, (0, long), WALK - 0.72, 0.42, 0.34, CUT * 0.84, 1.3)
        quoins(k, first + out * half, (d, -out), (0.0, WALK - 0.30))
        y = 0.0
        while pier and n == 0 and y < WALK - 0.8:
            high = k.r.uniform(0.40, 0.66)
            a, b = long - 1.0 + k.r.uniform(-0.10, 0.10), long + k.r.uniform(-0.04, 0.04)
            k.plain(k.cut, s.frame(), (a, b), (y + 0.004, min(y + high, WALK - 0.72) - 0.004), (0.0, 0.11 + k.r.uniform(-0.012, 0.012)), CUT * 0.98, skip="bud", spread=0.14)
            y += high
    s = Side(first - side * half, side, -d)
    coursed(k, s, (0, 2 * half), (-0.4, WALK), tone, step=1.7, seed=seed + 2, top=WALK, foot=0.0)
    ledge(k, s, (0, 2 * half), WALK - 0.30, 0.28, 0.12, CUT * 0.92, 4.0)


def wall_tower(k, gate, middle, reach, high, seed):
    """The side of a tower on the wall that one sees from the gate. The tower stands with a corner towards the city."""
    near, corner, back = (vec(middle[0] + x * reach, 0, middle[1] + z * reach) for x, z in ((0, -1), (1, 0), (0, 1)))
    out = unit(vec(1, 0, -1)) * COAT
    s, long = Side(near + out, corner - near, out), reach * 2**0.5
    coursed(k, s, (0, long), (-0.4, high), WALL * 1.02 * vec(*gate.tone), step=2.4, seed=seed, top=high, foot=0.0)
    ledge(k, s, (0, long), high - 0.40, 0.26, 0.20, CUT * 0.92, 4.0)
    corbels(k, s, (0, long), high - 0.82, 0.42, 0.18, CUT * 0.84, 1.7)
    quoins(k, corner + vec(COAT * 1.42, 0, 0), (near - corner, back - corner), (0.0, high - 0.82), base=CUT * 0.90)
