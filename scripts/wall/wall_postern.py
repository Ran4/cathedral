"""The way through the tower at the Reed Postern: "a work entrance in flood-scarred masonry rather than a romantic riverside portal"
(`lore/places/03_new_places_and_infrastructure.md`), for those who walk, for a barrow and for a bier. An ox cart does not get through.

A vault goes straight through the tower. It is open to the city. Towards the river it narrows to a doorway, and behind that hangs one
leaf of oak, which opens into the passage and lies along its north wall by day. The game moves the leaf, and
`src/city/gates/postern.rs` has the same measures. `d` runs from the country to the city, from the middle of the tower, and `v`
north along the wall.
"""
import numpy as np

import wall_parts as w
import wall_traits
from wall_parts import CUT, OAK, RUST, UP, WALL, Side, parts, unit, vec

# Half as deep as the tower, and the plane that the leaf shuts against.
DEEP, SHUT = 10.0, -8.9
# The passage and the doorway: half as wide, where the arch springs, and how much it rises.
HALF, VAULT = 1.30, (2.65, 0.75)
DOOR, ARCH = 0.95, (2.00, 0.55)
# Where the leaf turns, and how long, how high and how thick it is.
HINGE, LONG, HIGH, THICK = (SHUT + 0.035, 1.10), 2.10, 2.62, 0.09
# How wide the stones of an arch are, and how far to each side of the middle the wall of the tower is laid round them.
RING = 0.40
ROUND = {1: (HALF, HALF + 0.55, VAULT), 3: (DOOR, DOOR + 0.55, ARCH)}
# The hatch of the watch in the south wall: its middle, half as wide, and from where to where up.
HATCH = (-7.15, 0.24, 1.22, 1.72)
FLOOR = parts.STREET + 0.014
# The flags go on out on both sides, as far as this from the middle.
APRON = (-11.25, 10.16)
FLAGS = parts.FLAGS * vec(0.96, 1.0, 1.0)


def arch(form, half):
    return parts.Segment(form[0], half, form[1])


def middle(long):
    """Where the passage is along a side of the tower."""
    return long / 2


def holes(e, long):
    """What the wall of the tower leaves out on this side, as (u0, u1, y0, y1)."""
    if e not in ROUND:
        return []
    half, wide, (y, rise) = ROUND[e]
    c = middle(long)
    return [(c - half, c + half, -1.0, y), (c - wide, c + wide, y, y + rise + RING + 0.05)]


class Way:
    """The passage in the plan."""

    def __init__(self, tower):
        a, b, c, d = tower.ring
        self.o = (a + b + c + d) / 4
        self.into, self.north = unit(b - a), unit(c - b)
        self.out = -self.into

    def at(self, d, v, y=0.0):
        return self.o + self.into * d + self.north * v + UP * y

    def across(self, d, out):
        """A plane across it. `u` runs north, and `out` is 1 towards the city."""
        return Side(self.at(d, 0), self.north, self.into * out)

    def wall(self, side, half=HALF):
        """One of its walls: `u` is `d`, and `side` is 1 in the north."""
        return Side(self.at(0, side * half), self.into, self.north * -side)


def base(t):
    return t.base * 0.92


def over(k, s, u, half, y, base, low, step, **more):
    """The wall over an opening that is `half` as wide as this, up from where its arch springs, and on both sides of it. It has a corner
    at the springing. Where it had one on each side of that, one saw into the tower under the first stone of the arch."""
    for a, b, foot in ((-u, -half, None), (-half, half, lambda v: low(v) if abs(v) < half - 1e-6 else y[0]), (half, u, None)):
        parts.coursed(k, s, (a, b), y, base, step=step, low=foot, most=2, **more)


def springer(k, s, half, form, tone):
    """The first stone on each side of an arch leans out, and lies on one that is cut for it."""
    a, m, out, gap = arch(form, half), k.cut, 0.026, 0.004
    (x0, y0), (x1, y1) = a.at(0.0), a.at(0.0, RING)
    line = [(x0 + 2 * gap, y0 + gap), (half + 0.52, y0 + gap), (half + 0.52, y1), (x1 + gap, y1)]
    for way in (-1, 1):
        k.tint(m, tone, 0.10)
        q = [(way * x, y) for x, y in line]
        m.face([s.at(*p, out) for p in q], s.out, [(x, -y) for x, y in q])
        for b, c, normal in zip(q, q[1:], ((0, -1), (way, 0), (0, 1))):
            m.quad(s.at(*b, 0), s.at(*c, 0), s.at(*c, out), s.at(*b, out), normal=s.way(*normal, 0))


def mouth(k, t, s, half, form, seed):
    """One end of it, from outside: the stones of the arch, those beside the opening, and the wall round them."""
    a = arch(form, half)
    n = parts.stones(None, a, 0.40)
    parts.ring(k, s, a, (0.0, RING), (-0.34, 0.035), n, CUT * 0.84, uneven=0.012)
    wide, top = half + 0.55, form[0] + form[1] + RING + 0.05
    over(k, s, wide, half, (form[0], top), t.base, lambda u: a.high(u, 0.22), wide / 4, seed=seed, top=top + 4)
    for way in (-1, 1):
        y, i = 0.0, 0
        while y < form[0] - 0.05:
            h = k.r.uniform(0.34, 0.56)
            h = form[0] - y if form[0] - y - h < 0.25 else h
            far = (0.52, 0.30)[i % 2] + k.r.uniform(-0.05, 0.05)
            x = sorted((way * half, way * (half + far)))
            tone = CUT * 0.80 * wall_traits.silt(s.o[0] + s.o[2], y + h / 2)
            # Into the passage they go as deep as the arch.
            k.plain(k.cut, s.frame(), x, (y + 0.004, y + h - 0.004), (-0.34, 0.03), tone, skip="bud" + ("r" if way > 0 else "l"), spread=0.13)
            y, i = y + h, i + 1


def floor(k, way):
    """Flags, hollow in the middle where four hundred years of barrows have gone on their one wheel."""
    d = APRON[0]
    r = k.r
    while d < APRON[1] - 0.05:
        long = r.uniform(0.62, 1.05)
        long = APRON[1] - d if APRON[1] - d - long < 0.4 else long
        # A row ends where the passage gets wider.
        for stop in (-DEEP - 0.04, SHUT):
            if d < stop - 0.02 < d + long:
                long = stop - d
        c = d + long / 2
        half = DOOR if -DEEP - 0.04 < c < SHUT else HALF
        cut = [sorted(r.uniform(0.35, half - 0.32, 1)) if half - 0.67 > 0.35 else [] for _ in range(2)]
        us = [-half, *(-x for x in cut[0]), -0.10, 0.10, *cut[1], half]
        for a, b in zip(us, us[1:]):
            rut = abs(a + b) < 1e-6
            y, gap = (parts.STREET + 0.006, 0.0) if rut else (FLOOR, 0.004)
            tone = FLAGS * (0.66 if rut else 0.98 - 0.22 * np.exp(-2.5 * abs((a + b) / 2)))
            parts.flag(k, [way.at(d + 0.004, a + gap, y), way.at(d + long - 0.004, a + gap, y), way.at(d + long - 0.004, b - gap, y), way.at(d + 0.004, b - gap, y)], tone, spread=0.04 if rut else 0.15)
        d += long
    k.paving.brush, k.paving.shift = FLAGS * 0.30, np.zeros(2)
    for d0, d1, half in ((APRON[0], -DEEP, HALF), (-DEEP, SHUT, DOOR), (SHUT, 0.0, HALF), (0.0, APRON[1], HALF)):
        k.paving.face([way.at(d0, -half, parts.STREET + 0.003), way.at(d1, -half, parts.STREET + 0.003), way.at(d1, half, parts.STREET + 0.003), way.at(d0, half, parts.STREET + 0.003)], UP, [(d0, -half), (d1, -half), (d1, half), (d0, half)])
    # Round the flags that lie outside.
    rim(k, k.paving, way, FLAGS * 0.7)


def rim(k, m, way, tone):
    m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
    for d, end in ((APRON[0], -1), (APRON[1], 1)):
        m.quad(way.at(d, -HALF, -0.08), way.at(d, HALF, -0.08), way.at(d, HALF, FLOOR), way.at(d, -HALF, FLOOR), normal=way.into * end)
        for side in (-1, 1):
            wall = end * DEEP
            m.quad(way.at(d, side * HALF, -0.08), way.at(wall, side * HALF, -0.08), way.at(wall, side * HALF, FLOOR), way.at(d, side * HALF, FLOOR), normal=way.north * side)


def lines(k, s, u, seed):
    """The river has stood in here three times, and each left its line of salt (`wall_traits.floods`). In here no rain has washed it
    off, but hands and barrows have."""
    us = np.linspace(*u, round((u[1] - u[0]) / 0.45) + 1)
    for n, (y, high, tone) in enumerate(wall_traits.FLOODS):
        side = seed + float(n)
        noise = lambda f, m: w.noise([(x * f, side, 0.0) for x in us], m)
        line = [y + 0.05 * a + 0.03 * b for a, b in zip(noise(0.16, 83), noise(1.1, 84))]
        kept = np.clip(0.9 * noise(0.31, 82) + 0.8 * noise(1.7, 85) + 0.30, 0, 1)
        kept[0] = kept[-1] = 0
        for i in range(len(us) - 1):
            a, b = kept[i], kept[i + 1]
            if a + b > 0:
                t0, t1 = 0.55 * high * a, 0.55 * high * b
                q = [(us[i], line[i] - t0 * 0.5), (us[i + 1], line[i + 1] - t1 * 0.5), (us[i + 1], line[i + 1] + t1), (us[i], line[i] + t0)]
                wall_traits.patch(k, k.cut, s, q if a and b else q[:3] if b else [q[0], q[1], q[3]], CUT * vec(1.0, 1.0, 0.98) * tone * 0.62, 0.012)


def hatch(k, s):
    """Here the watch sees who comes, with the leaf open or shut, and draws the bolt with a cord."""
    c, half, y0, y1 = HATCH
    k.dark.brush = vec(0.035, 0.030, 0.026)
    k.dark.quad(s.at(c - half, y0, -0.30), s.at(c + half, y0, -0.30), s.at(c + half, y1, -0.30), s.at(c - half, y1, -0.30), normal=s.out)
    k.cut.brush, k.cut.shift = CUT * 0.55, np.zeros(2)
    for p, q, n in (((c - half, y0), (c - half, y1), (1, 0)), ((c + half, y0), (c + half, y1), (-1, 0)), ((c - half, y0), (c + half, y0), (0, 1)), ((c - half, y1), (c + half, y1), (0, -1))):
        k.cut.quad(s.at(*p, 0), s.at(*q, 0), s.at(*q, -0.30), s.at(*p, -0.30), normal=s.way(*n, 0))
    k.plain(k.cut, s.frame(c, y1, 0), (-half - 0.16, half + 0.16), (0, 0.20), (0.0, 0.03), CUT * 0.86, skip="b")
    k.plain(k.cut, s.frame(c, y0, 0), (-half - 0.12, half + 0.12), (-0.13, 0.0), (-0.02, 0.07), CUT * 0.86, skip="b")
    for x in (-1, 1):
        k.plain(k.cut, s.frame(c + x * (half + 0.08), y0, 0), (-0.08, 0.08), (0, y1 - y0), (0.0, 0.025), CUT * 0.80, skip="bud")
    for u in (c - 0.12, c, c + 0.12):
        k.plain(k.iron, s.frame(u, y0, -0.08), (-0.012, 0.012), (0, y1 - y0), (-0.012, 0.012), RUST, skip="ud")
    k.plain(k.iron, s.frame(c, (y0 + y1) / 2, -0.066), (-half, half), (-0.012, 0.012), (-0.01, 0.01), RUST, skip="lrb")
    # The ring that the cord goes through, and the cord to the bolt.
    k.plain(k.iron, s.frame(c - half - 0.25, 1.62, 0), (-0.03, 0.03), (-0.03, 0.03), (0.0, 0.05), RUST, skip="b")


def passage(k, t):
    way = Way(t)
    for e, s, long, _, _ in t.sides():
        if e in ROUND:
            half, _, form = ROUND[e]
            mouth(k, t, Side(s.at(middle(long), 0), s.along, s.out), half, form, t.seed + 40 + e)
    inner, outer = arch(VAULT, HALF), arch(ARCH, DOOR)
    for side in (-1, 1):
        s = way.wall(side)
        hole = [(HATCH[0] - HATCH[1], HATCH[0] + HATCH[1], HATCH[2], HATCH[3])] if side < 0 else []
        parts.coursed(k, s, (SHUT, DEEP - 0.33), (-0.05, VAULT[0]), base(t), hole, 2.0, t.seed + 50 + side, None, 0.0, wash=wall_traits.silt, marks=(0.4, 0.8, 1.2, 1.6, 2.1))
        lines(k, s, (SHUT + 0.05, DEEP - 0.33), 11.0 + 3 * side)
        if hole:
            hatch(k, s)
        # The doorway is of great stones, each as deep as it.
        r, y = way.wall(side, DOOR), 0.0
        while y < ARCH[0] - 0.05:
            h = k.r.uniform(0.36, 0.60)
            h = ARCH[0] - y if ARCH[0] - y - h < 0.25 else h
            cut = k.r.uniform(-9.75, -9.15)
            for d0, d1 in ((-DEEP + 0.33, cut), (cut, SHUT)):
                if d1 - d0 > 0.05:
                    k.tint(k.cut, CUT * 0.72 * wall_traits.silt(d0, y + h / 2), 0.12)
                    k.cut.quad(r.at(d0 + 0.004, y + 0.004), r.at(d1 - 0.004, y + 0.004), r.at(d1 - 0.004, y + h - 0.004), r.at(d0 + 0.004, y + h - 0.004), normal=r.out)
            y += h
        # What lies in their joints, and in those of the stones at the end towards the city.
        k.cut.brush, k.cut.shift = CUT * 0.28, np.zeros(2)
        for own, d0, d1, top in ((r, -DEEP, SHUT, ARCH[0]), (s, DEEP - 0.36, DEEP, VAULT[0])):
            k.cut.quad(own.at(d0, -0.05, -0.02), own.at(d1, -0.05, -0.02), own.at(d1, top + 0.03, -0.02), own.at(d0, top + 0.03, -0.02), normal=own.out)
    city, country, rebate = way.across(DEEP, 1), way.across(-DEEP, -1), way.across(SHUT, 1)
    parts.vault(k, city, inner, (SHUT - DEEP, -0.32), WALL * 0.66, n=12, seed=17, step=1.6)
    parts.vault(k, country, outer, (-DEEP - SHUT, -0.32), WALL * 0.62, n=10, seed=18, step=0.8)
    # The wall that the leaf shuts against.
    # Both vaults are of flat pieces, and it ends a little behind them, or one would see past its edges.
    behind = lambda u: outer.high(u) - 0.008
    over(k, rebate, HALF, DOOR, (ARCH[0], VAULT[0] + VAULT[1] + 0.05), base(t) * 0.92, behind, HALF / 8, seed=t.seed + 60, top=5.0, high=lambda u: inner.high(u) + 0.03)
    for side in (-1, 1):
        x = sorted((side * DOOR, side * HALF))
        parts.coursed(k, rebate, x, (-0.05, ARCH[0]), base(t) * 0.92, step=0.5, seed=t.seed + 60, top=None, foot=0.0, wash=wall_traits.silt, marks=(0.4, 0.8, 1.2, 1.6))
    # The hooks that the leaf hangs on, and the keep of its bolt.
    for y in (0.50, 1.36, 2.22):
        k.pole(way.at(HINGE[0], HINGE[1], y - 0.13), way.at(HINGE[0], HINGE[1], y + 0.13), 0.022, RUST * 1.2, k.iron, 6)
        k.plain(k.iron, rebate.frame(HINGE[1], y - 0.16, 0), (-0.02, 0.05), (-0.035, 0.035), (0.0, 0.06), RUST, skip="b")
    k.plain(k.iron, rebate.frame(-1.13, 1.10, 0), (-0.05, 0.05), (-0.07, 0.07), (0.0, 0.17), RUST, skip="b")
    floor(k, way)
    for e, s, long, _, _ in t.sides():
        if e in ROUND:
            half, _, form = ROUND[e]
            springer(k, Side(s.at(middle(long), 0), s.along, s.out), half, form, CUT * 0.82)


def far_passage(k, t):
    """A hole with a dark way behind it, square but for the corners of its arch."""
    way = Way(t)

    def sheet(m, tone, points, normal, tones=None):
        m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
        m.face([way.at(*p) for p in points], normal, [(p[0] + p[1], -p[2]) for p in points], tones=tones)

    wash = [wall_traits.silt(0.0, 0.0), wall_traits.silt(0.0, 0.0), vec(1, 1, 1), vec(1, 1, 1)]
    for d0, d1, half, (y, rise), tone in ((SHUT, DEEP, HALF, VAULT, 0.72), (-DEEP, SHUT, DOOR, ARCH, 0.62)):
        top = y + rise
        for side in (-1, 1):
            sheet(k.wall, base(t) * tone, [(d0, side * half, 0.0), (d1, side * half, 0.0), (d1, side * half, top), (d0, side * half, top)], way.north * -side, wash)
        sheet(k.wall, WALL * tone * 0.8, [(d0, -half, top), (d1, -half, top), (d1, half, top), (d0, half, top)], -UP)
        # The corners of its arch. That of the doorway is seen from the passage too.
        ends = [(DEEP, way.into, CUT * 0.80)] if d1 == DEEP else [(-DEEP, -way.into, CUT * 0.80), (SHUT, way.into, base(t) * 0.66)]
        for end, out, own in ends:
            for side in (-1, 1):
                bow, corner = (end, side * half * 0.62, y + rise * 0.72), (end, side * half, top)
                sheet(k.cut, own, [bow, (end, side * half, y), corner], out)
                sheet(k.cut, own, [bow, corner, (end, 0.0, top)], out)
    top, door = VAULT[0] + VAULT[1], ARCH[0] + ARCH[1]
    for v0, v1, y0, y1 in ((-HALF, -DOOR, 0.0, door), (DOOR, HALF, 0.0, door), (-HALF, HALF, door, top)):
        sheet(k.wall, base(t) * 0.66, [(SHUT, v0, y0), (SHUT, v1, y0), (SHUT, v1, y1), (SHUT, v0, y1)], way.into)
    for d0, d1, half in ((APRON[0], -DEEP, HALF), (-DEEP, SHUT, DOOR), (SHUT, APRON[1], HALF)):
        sheet(k.cut, FLAGS * 0.55, [(d0, -half, FLOOR), (d1, -half, FLOOR), (d1, half, FLOOR), (d0, half, FLOOR)], UP)
    rim(k, k.cut, way, FLAGS * 0.5)


def used_to_the_dark(tower, form, before):
    """Whoever goes in there sees more after a step or two than one sees from outside, and the game has no eyes that get used to it.
    `before` is each colour before it was shaded."""
    way = Way(tower)
    for m, a in form.items():
        p = a["p"] - way.o
        inside = (abs(p @ way.into) < DEEP) & (abs(p @ way.north) < HALF + 0.05) & (a["p"][:, 1] < sum(VAULT) + 0.05)
        light = np.clip(a["c"][:, :3] / np.maximum(before[m], 1e-6), 1e-3, 1.0)
        a["c"][inside, :3] = (before[m] * light**0.72)[inside]


class Leaf:
    """The leaf by itself, as it hangs when it is shut, from where it turns. The game turns it a quarter about that."""

    name, middle, seed = "postern 02", np.zeros(2), 6990

    def __init__(self, tower):
        self.way = Way(tower)

    def sides(self):
        """Towards the country, and towards the city. `u` runs from the hinge."""
        along = -self.way.north
        return Side((0, 0, 0), along, -self.way.into), Side((0, 0, 0), along, self.way.into)

    def opened(self, p):
        """Where its places are when it is open."""
        n, i = self.way.north, self.way.into
        x, z = p @ i, p @ n
        return np.outer(-z, i) + np.outer(x, n) + np.outer(p[:, 1], UP)

    def hinge(self):
        return self.way.at(HINGE[0], HINGE[1])


def leaf(t):
    f, k = Leaf(t), parts.Works(Leaf.seed)
    s, b = f.sides()
    r, u, edges = k.r, 0.02, []
    while u < LONG - 0.02:
        wide = r.uniform(0.24, 0.36)
        wide = LONG - u if LONG - u - wide < 0.2 else wide
        edges.append((u, u + wide))
        u += wide
    for i, (a, e) in enumerate(edges):
        tone = OAK * r.uniform(0.80, 1.25) * vec(1, r.uniform(0.97, 1.03), r.uniform(0.94, 1.08))
        low = 0.055 + r.uniform(0, 0.025)
        # One of them was let in anew at its foot, after the last flood.
        spans = [(low, 0.86, tone * 1.5), (0.87, HIGH, tone)] if i == 3 else [(low, HIGH, tone)]
        for y0, y1, own in spans:
            parts.board(k, s, (a + 0.005, e - 0.005), (y0, y1), 0.0 + r.uniform(-0.004, 0.004), own)
        k.plain(k.oak, b.frame(), (a + 0.004, e - 0.004), (low, HIGH), (0.0, THICK), OAK * r.uniform(0.7, 1.0), skip="blrud", spread=0.1)
    k.oak.brush, k.oak.shift = OAK * 0.16, np.zeros(2)
    for side, d in ((s, -0.012), (b, THICK - 0.012)):
        k.oak.quad(side.at(0.02, 0.06, d), side.at(LONG, 0.06, d), side.at(LONG, HIGH - 0.01, d), side.at(0.02, HIGH - 0.01, d), normal=side.out)
    k.plain(k.oak, b.frame(), (0.02, LONG), (0.06, HIGH), (0.0, THICK), OAK * 0.8, skip="fb")
    # Two ledges and a brace on the side of the city, that hang it up on its straps.
    for y in (0.50, 1.36, 2.22):
        k.plain(k.oak, b.frame(), (0.10, LONG - 0.08), (y - 0.085, y + 0.085), (THICK, THICK + 0.045), OAK * 0.95, skip="b", spread=0.08)
        parts.strap(k, s, 0.0, LONG - 0.28, y, 0.004)
        for a, e in edges[::2]:
            parts.nail(k, b, (a + e) / 2, y, THICK + 0.045, 0.022)
    for y0, y1 in ((0.585, 1.275), (1.445, 2.135)):
        k.beam(b.at(0.24, y0 + 0.02, THICK + 0.02), b.at(LONG - 0.22, y1 - 0.02, THICK + 0.02), 0.04, 0.13, OAK * 0.85, up=np.cross(b.out, unit(b.at(LONG - 0.22, y1) - b.at(0.24, y0))), chip=0, ends=False)
    # The bolt, on the side of the city.
    k.pole(b.at(LONG - 0.52, 1.10, THICK + 0.035), b.at(LONG + 0.02, 1.10, THICK + 0.035), 0.018, RUST * 1.5, k.iron, 6)
    for u in (LONG - 0.44, LONG - 0.10):
        k.plain(k.iron, b.frame(u, 1.10, THICK), (-0.025, 0.025), (-0.05, 0.05), (0.0, 0.058), RUST, skip="b")
    # A grating at the height of the eyes, a ring, and the plate that hands have worn bright.
    m, y, d = 1.27, 1.66, 0.006
    k.dark.brush = vec(0.045, 0.038, 0.032)
    k.dark.quad(s.at(m - 0.12, y - 0.10, d), s.at(m + 0.12, y - 0.10, d), s.at(m + 0.12, y + 0.10, d), s.at(m - 0.12, y + 0.10, d), normal=s.out)
    for e in (-0.12, -0.04, 0.04, 0.12):
        k.plain(k.iron, s.frame(m, y, d), (e - 0.009, e + 0.009), (-0.115, 0.115), (0, 0.016), RUST, skip="bud")
    for e in (-0.10, 0.0, 0.10):
        k.plain(k.iron, s.frame(m, y, d), (-0.13, 0.13), (e - 0.009, e + 0.009), (0, 0.012), RUST, skip="blr")
    c = LONG - 0.20
    k.plain(k.iron, s.frame(c, 1.06, 0.004), (-0.06, 0.06), (-0.12, 0.12), (0, 0.007), RUST * 3.0, skip="blrud")
    for i in range(8):
        t0, t1 = 2 * np.pi * i / 8, 2 * np.pi * (i + 1) / 8
        k.pole(s.at(c + 0.065 * np.cos(t0), 1.02 + 0.065 * np.sin(t0), 0.030), s.at(c + 0.065 * np.cos(t1), 1.02 + 0.065 * np.sin(t1), 0.030), 0.009, RUST * 1.6, k.iron, 3, 1.0, ends=False)
    return k


def far_leaf(t):
    k = parts.Works(1)
    k.plain(k.oak, Leaf(t).sides()[1].frame(), (0.02, LONG), (0.06, HIGH), (0.0, THICK), OAK * 0.85, skip="d", spread=0)
    return k
