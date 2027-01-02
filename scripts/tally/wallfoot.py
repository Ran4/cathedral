"""What stands along the foot of the city wall, on the grass between it and the lane inside it: fences, sheds, stairs up to
the walk, great buttresses and shores, stacks of wood, lines over the lane, and beds.

The parts are made here once, for all who build along the wall (features/implemented/vertikalitet/M15_vid_murens_fot.md). A place is a
function that calls them, under `@place`, in a file of whoever owns that side. It is called twice: with the near form, and
with a `Foot` that is `afar`, for the few faces that one sees from ninety metres on. So nothing about how large a thing is may
come from the dice.

Along the wall one counts `u` from the corner of the plan that the side begins at, as in scripts/wall, and `d` from the inner face
of the wall into the city. Everything finds the ground by itself, in both cities.
"""
import json
import sys
from math import ceil, cos, pi, radians, sin
from pathlib import Path

import numpy as np

sys.path.append(str(Path(__file__).resolve().parents[1] / "green"))

import far  # noqa: E402
import wares  # noqa: E402
from approach import CANVAS, HEMP, MADDER, UNDYED, WOAD  # noqa: E402
from frame import OLD  # noqa: E402
from kit import UP, Mason, Side, noise, soiled, stains, unit, vec  # noqa: E402
from parish import BARK, CUT, EARTH, GRASS, GREY, MOSSY, PLASTER, SPLIT, STONE, Land, along, around, ball, leaves, low_wall, low_wall_afar, on_map, stop, strip, tuft  # noqa: E402,F401

ROOT = Path(__file__).resolve().parents[2]
RING = np.array(json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["wall_polygon_xz"], float)
# The wall, its walk, how far that stands out over the inner face, and where what stops a body ends before it.
THICK, WALK, OVER, STOPS = 3.2, 14.24, 0.75, 0.48
# What the picture of the oak has for a mean. Straw and brushwood are drawn in it, for its grain.
OAK = vec(0.098, 0.070, 0.048)
THATCH, HAY, BRUSH = vec(0.098, 0.077, 0.047) / OAK, vec(0.205, 0.160, 0.074) / OAK, vec(0.080, 0.058, 0.042) / OAK
# The same with the tint that its material has (`tally.rs`): a paint is divided by this. Birch and alder that were cut last winter have red bark.
UNDER_PAINT = vec(0.1175, 0.1025, 0.0890)
TWIGS = vec(0.104, 0.077, 0.057) / UNDER_PAINT
SOIL = vec(0.075, 0.054, 0.036)
CABBAGE, LEEK, BEAN = vec(0.092, 0.106, 0.054), vec(0.078, 0.098, 0.046), vec(0.072, 0.082, 0.030)
DYES = (UNDYED, UNDYED * 1.15, MADDER, WOAD, UNDYED * 0.85)


def side_of(edge):
    """A side of the wall: the corner it begins at, its way, its length and the way into the city, on the map."""
    a, b = RING[edge], RING[(edge + 1) % len(RING)]
    long = float(np.hypot(*(b - a)))
    way = (b - a) / long
    into = np.array((-way[1], way[0]))
    return a, way, long, into if into @ (RING.mean(0) - a) > 0 else -into


class Foot(Land):
    """The ground inside one side of the wall."""

    def __init__(self, h, city, edge, afar=False):
        super().__init__(h, city)
        self.h, self.edge, self.afar = h, edge, afar
        self.middle = np.array(self.middle, float)
        self.corner, self.way, self.long, self.into = side_of(edge)

    def y(self, x, z):
        """The bare earth that one sees here. The game lays it 3.5 cm under what one walks on, and whatever stands on the other hangs
        in the air."""
        return super().y(x, z) - self.bank + EARTH

    # There are no cobbles and no flags between the lane and the wall.
    skin = y

    def xz(self, u, d):
        """A place on the map."""
        return self.corner + self.way * u + self.into * (THICK / 2 + d)

    def ground(self, u, d):
        return self.y(*self.xz(u, d))

    def p(self, u, d, up=0.0):
        """A place in the form, so high over the ground there."""
        return self.at(*self.xz(u, d), up)

    def side(self, u=0.0, d=0.0, turn=0.0):
        """The upright plane through a place, that looks into the city. Turned, it looks towards where `u` grows. Its heights are
        over the floor of the house that all this is told of, not over the ground."""
        c, s, o = cos(radians(turn)), sin(radians(turn)), self.xz(u, d) - self.middle
        x, z = self.way * c - self.into * s, self.into * c + self.way * s
        return Side(vec(o[0], 0, o[1]), vec(x[0], 0, x[1]), vec(z[0], 0, z[1]))

    def plane(self, a, b, inside=1):
        """The upright plane from one place on the map to another, and how long it is. It looks away from `inside`."""
        a, b = np.array(a, float), np.array(b, float)
        long = float(np.linalg.norm(b - a))
        w = (b - a) / long
        o = a - self.middle
        return Side(vec(o[0], 0, o[1]), vec(w[0], 0, w[1]), vec(-w[1], 0, w[0]) * inside), long

    def under_side(self, s, u, d=0.0):
        """The ground under a place in a plane."""
        return self.under(s.at(u, 0, d))

    def spans(self, s, u, d):
        """The lowest and the highest ground under a box in a plane."""
        g = [self.under_side(s, a, b) for a in np.linspace(*u, max(2, ceil(abs(u[1] - u[0]) / 2) + 1)) for b in d]
        return min(g), max(g)

    def stops(self, k, s, u, d, high, low=0.4):
        """What stops a body: an upright box in a plane, so high over the ground."""
        if self.afar:
            return
        g = self.spans(s, u, d)
        stop(k, self, on_map(self, *(s.at(a, 0, b) for a, b in ((u[0], d[0]), (u[1], d[0]), (u[1], d[1]), (u[0], d[1])))), g[0] - low, g[1] + high)

    def dry(self, s, u, d, high):
        """A roof that the rain meets, by the wall of the house that all this is told of. That wall may stand askew to it, and then the roof is told
        in strips, each as deep as the roof is there."""
        if self.afar:
            return
        h, c = self.h, []
        for a, b in ((u[0], d[0]), (u[1], d[0]), (u[1], d[1]), (u[0], d[1])):
            q = (s.at(a, 0, b)[[0, 2]] + self.middle) - h.middle
            c.append((float(q @ h.side.along[[0, 2]]), float(q @ h.side.out[[0, 2]])))
        low, high_ = min(x for x, _ in c), max(x for x, _ in c)
        askew = abs(float(s.along[[0, 2]] @ h.side.out[[0, 2]]))
        askew = min(askew, (1 - min(askew, 1.0) ** 2) ** 0.5)
        n = 1 if askew < 0.05 else max(1, round((high_ - low) / max(1.0, 0.5 / askew)))
        cuts = np.linspace(low, high_, n + 1)
        for x0, x1 in zip(cuts, cuts[1:]):
            mid, ys = (x0 + x1) / 2, []
            for (a, y0), (b, y1) in zip(c, c[1:] + c[:1]):
                if min(a, b) <= mid <= max(a, b) and abs(a - b) > 1e-9:
                    ys.append(y0 + (y1 - y0) * (mid - a) / (b - a))
            if n == 1:
                ys = [y for _, y in c]
            if max(ys) - min(ys) > 0.6:
                h.tents.append((float(x0), float(x1), 0.0, min(ys), max(ys), high, 0.0))


PIECES, AFAR = {}, {}


def place(name, edge):
    """A place along a side of the wall. `make(k, foot, r)` builds it."""
    def told(make):
        PIECES[name] = lambda k, h, city, r: make(k, Foot(h, city, edge), r) if city else None
        AFAR[name] = lambda k, h, city: make(k, Foot(h, city, edge, True), np.random.default_rng(1)) if city else None
        return make
    return told


# Fences.


def cut_out(line, s0, s1):
    """A part of a line on the map, from so far along it to so far."""
    out, run = [], 0.0
    for a, b in zip(line, line[1:]):
        a, b = np.array(a, float), np.array(b, float)
        long = float(np.linalg.norm(b - a))
        t0, t1 = (max(s0 - run, 0.0) / long, min(s1 - run, long) / long)
        if t1 - t0 > 1e-6:
            out = out or [a + (b - a) * t0]
            out.append(a + (b - a) * t1)
        run += long
    return out


def length(line):
    return sum(float(np.hypot(*(np.array(b, float) - np.array(a, float)))) for a, b in zip(line, line[1:]))


def sheet(m, foot, line, low, high, tone, long=1):
    """A fence from far away: a face on both sides, that goes with the ground. Its grain stands, or lies with `long` 0."""
    pts = [q for q, _ in along(line, 5.0)]
    for a, b in zip(pts, pts[1:]):
        for inside in (1, -1):
            s, far_ = foot.plane(a, b, inside)
            ya, yb = foot.y(*a), foot.y(*b)
            m.brush, m.shift = np.asarray(tone, float) * 0.78, np.zeros(2)
            ring = [s.at(0, ya + low, 0.01), s.at(far_, yb + low, 0.01), s.at(far_, yb + high, 0.01), s.at(0, ya + high, 0.01)]
            m.quad(*ring, normal=s.out, long=long, probes=far.probes(ring, s.out))


def barred(k, foot, line, high, thick=0.18, more=0.08):
    """What a fence stops: all of it, with its posts."""
    if not foot.afar:
        for a, b in zip(line, line[1:]):
            ends = foot.y(*a), foot.y(*b)
            stop(k, foot, strip(a, b, thick, more), min(ends) - 0.4, max(ends) + high)


def aired(m, first, off=0.2, out=0.15):
    """The shade of the timber that was drawn in `m` since `first` is asked for clear of what its ends are let into, or a rail would be black from
    post to post."""
    middle = np.mean(m.p[first:], 0)
    for i in range(first, len(m.p)):
        way = middle - m.p[i]
        long = float(np.linalg.norm(way))
        m.s[i] = m.p[i] + way / max(long, 1e-6) * min(off, long) + m.n[i] * out
    m.moved = True


def rail(k, a, b, wide, high, tone, **more):
    """A squared timber between two others, or one far away."""
    first = len(k.oak.p)
    k.beam(a, b, wide, high, tone, chip=0, ends=False, **more)
    aired(k.oak, first)


def uneven(long, least, most, r):
    """From 0 to `long` in steps of which no two are alike, each about from `least` to `most`."""
    parts = r.uniform(least, most, max(1, round(long * 2 / (least + most))))
    return np.concatenate([[0.0], np.cumsum(parts) * long / parts.sum()])


def stations(line, step, r=None):
    """The stretches between the posts of a fence, as (one place, the next, whether it is the last). `step` is one length, or with `r` the
    least and the most."""
    out = []
    for a, b in zip(line, line[1:]):
        a, b = np.array(a, float), np.array(b, float)
        long = float(np.linalg.norm(b - a))
        at = np.linspace(0, 1, max(1, round(long / step)) + 1) if r is None else uneven(long, *step, r) / long
        out += [(a + (b - a) * p, a + (b - a) * q) for p, q in zip(at, at[1:])]
    return [(a, b, i == len(out) - 1) for i, (a, b) in enumerate(out)]


def pales(k, foot, line, high, r, tone, inside):
    """Cleft boards that stand side by side, no two of a height, nailed to two rails."""
    barred(k, foot, line, high + 0.14, 0.36, 0.10)
    if foot.afar:
        # With the dark between them.
        return sheet(k.oak, foot, line, 0.02, high, tone * 0.75)
    for a, b, last in stations(line, 2.2):
        s, long = foot.plane(a, b, inside)
        g0, g1 = foot.y(*a), foot.y(*b)
        for t, g in ((0.0, g0), (long, g1))[: 2 if last else 1]:
            lean = r.uniform(-0.025, 0.025)
            k.beam(s.at(t, g - 0.3, -0.10), s.at(t + lean, g + high + 0.07, -0.10), 0.11, 0.11, tone * 0.85, up=s.out, chip=0)
        for y in (0.27, high - 0.27):
            rail(k, s.at(-0.04, g0 + y, -0.025), s.at(long + 0.04, g1 + y + r.uniform(-0.02, 0.02), -0.025), 0.045, 0.085, tone * 0.8)
        t = r.uniform(0.01, 0.04)
        while t < long - 0.03:
            w = min(r.uniform(0.085, 0.130), long - t)
            if r.random() > 0.03:
                g, tall, lean = g0 + (g1 - g0) * t / long, high + r.uniform(-0.07, 0.06), r.normal() * 0.012
                peak = r.uniform(0.2, 0.8) * w
                ring = [(0, -0.05), (w, -0.05), (w + lean, tall - 0.05), (peak + lean, tall), (lean, tall - r.uniform(0.02, 0.07))]
                k.tint(k.oak, tone * r.choice([0.80, 0.95, 1.05, 1.25]), 0.10)
                for d, way in ((0.014, 1), (0.0, -1)):
                    p = [s.at(t + x, g + y, d) for x, y in ring]
                    k.oak.face(p, s.out * way, [(x, -y) for x, y in ring], tones=[0.72, 0.72, 1.05, 1.1, 1.05])
            t += w + r.uniform(0.018, 0.045)


def wattle(k, foot, line, high, r, tone, inside, thick=0.18):
    """Hazel rods woven between stakes."""
    barred(k, foot, line, high + 0.18, thick)
    if foot.afar:
        return sheet(k.oak, foot, line, 0.02, high, tone * BRUSH * 2.1 / OLD, 0)
    tone = tone * BRUSH * 2.0 / OLD
    # No two strips are of a breadth, and no two stakes so far apart, or it all looks like one great basket.
    dice = np.random.default_rng(int(abs(line[0][0]) * 10 + abs(line[0][1])))
    ys, cells = 0.03 + uneven(high, 0.07, 0.14, dice), stations(line, (0.45, 0.80), dice)
    rows = len(ys) - 1
    shades = [r.uniform(0.84, 1.18) for _ in range(rows)]
    for i, (a, b, last) in enumerate(cells):
        s, long = foot.plane(a, b, inside)
        g0, g1 = foot.y(*a), foot.y(*b)
        for t, g in ((0.0, g0), (long, g1))[: 2 if last else 1]:
            k.pole(s.at(t, g - 0.25, 0), s.at(t + r.uniform(-0.02, 0.02), g + high + r.uniform(0.03, 0.14), 0), 0.024, tone * 0.8, n=5)
        for j in range(rows):
            e = 0.028 * (1 if (i + j) % 2 else -1)
            y0, y1 = ys[j], ys[j + 1]
            k.tint(k.oak, tone * shades[(j + i // 5) % rows], 0.08)
            for way in (1, -1):
                # Flat, and as light at its foot as at its head: with a shade to each strip it looks like a basket. The rods lie, and so does the
                # grain, which is drawn so narrow that each strip looks like three or four of them.
                d = way * 0.015
                p = [s.at(0, g0 + y0, e + d), s.at(long, g1 + y0, -e + d), s.at(long, g1 + y1, -e + d), s.at(0, g0 + y1, e + d)]
                # The shade is asked for well clear of the rods, or each end of a strip would lie in that of its neighbours, like a chessboard. They
                # are a little darker where they go behind a stake.
                near, off = (1.10, 0.74) if e * way > 0 else (0.74, 1.10)
                k.oak.face(p, s.out * way, [(4.2 * y0, 0), (4.2 * y0, -long), (4.2 * y1, -long), (4.2 * y1, 0)], tones=[near, off, off, near], probes=[q + s.out * way * 0.25 for q in p])


def rails(k, foot, line, high, r, tone, inside, thick=0.26):
    """Split rails between posts, for what has four legs."""
    barred(k, foot, line, high + 0.16, thick, 0.24)
    if foot.afar:
        for y in (0.42, high - 0.08):
            sheet(k.oak, foot, line, y - 0.06, y + 0.06, tone, 0)
        return
    for a, b, last in stations(line, 2.5):
        s, long = foot.plane(a, b, inside)
        g0, g1 = foot.y(*a), foot.y(*b)
        for t, g in ((0.0, g0), (long, g1))[: 2 if last else 1]:
            k.pole(s.at(t, g - 0.3, 0), s.at(t + r.uniform(-0.03, 0.03), g + high + 0.10, 0), 0.075, tone * 0.85, n=6, thin=0.92)
        for y in np.linspace(0.30, high - 0.06, 3):
            sag = r.uniform(-0.04, 0.04)
            k.pole(s.at(-0.16, g0 + y + sag, 0.03), s.at(long + 0.16, g1 + y - sag, -0.03), 0.047, tone * r.choice([0.85, 1.0, 1.2]), n=5, thin=0.8)


def stones(k, foot, line, high, r, tone, inside):
    """A low wall of field stones."""
    base = STONE * float(np.mean(tone / GREY))
    if foot.afar:
        return low_wall_afar(k, foot, line, high, 0.46, base * 0.88)
    low_wall(k, foot, line, high, 0.46, r, base=base, cap="cocks" if inside > 0 else "flat", seed=int(line[0][0]) % 90 + 5, solid=False)
    # What it stops is as wide as the stones that lie on it, and goes on over its corners.
    barred(k, foot, line, high + 0.42, 0.62, 0.32)


def doors(k, foot, line, high, r, tone, inside):
    """Whatever stood somewhere else before: old doors on their sides and on end, a shutter, the end of a bed."""
    barred(k, foot, line, high + 0.34, 0.24, 0.10)
    if foot.afar:
        return sheet(k.oak, foot, line, 0.02, high + 0.05, tone)
    paints = (vec(1.0, 1.0, 1.0), vec(0.55, 0.85, 1.15), vec(1.0, 0.95, 0.9), vec(1.25, 0.55, 0.42), vec(0.80, 1.05, 0.72), vec(1.1, 1.0, 0.85))
    dice = np.random.default_rng(int(abs(line[0][0]) * 7) % 1000)
    for n, (a, b, last) in enumerate(stations(line, 1.15)):
        s, long = foot.plane(a, b, inside)
        g0, g1 = foot.y(*a), foot.y(*b)
        for t, g in ((0.0, g0), (long, g1))[: 2 if last else 1]:
            k.pole(s.at(t, g - 0.3, -0.05), s.at(t, g + high + 0.22, -0.05), 0.045, tone * 0.85, n=5)
        g, paint, lean = min(g0, g1), paints[int(dice.integers(len(paints)))], r.uniform(-2.5, 2.5)
        f = s.frame(long / 2, g + 0.03, 0.0).on(roll=lean)
        if n % 5 == 3:
            # The end of a bed, with a heart or what was one.
            for x in (-long / 2 + 0.08, long / 2 - 0.08):
                k.beam(f.at(x, 0, 0), f.at(x, high + 0.12, 0), 0.07, 0.07, tone * vec(1.2, 0.85, 0.7), up=f.z)
                k.plain(k.oak, f, (x - 0.05, x + 0.05), (high + 0.10, high + 0.20), (-0.05, 0.05), tone * 1.1)
            for y in np.linspace(0.18, high - 0.02, 4):
                k.plain(k.oak, f, (-long / 2 + 0.08, long / 2 - 0.08), (y - 0.06, y + 0.10), (-0.018, 0.018), tone * vec(1.15, 0.85, 0.72), skip="lr", grain=0)
            continue
        tall = high + dice.uniform(-0.12, 0.22)
        x = -long / 2 + 0.03
        while x < long / 2 - 0.05:
            e = min(x + r.uniform(0.15, 0.24), long / 2 - 0.03)
            k.plain(k.oak, f, (x + 0.003, e - 0.003), (0, tall), (-0.018, 0.018), tone * paint * r.uniform(0.85, 1.15), skip="lr")
            x = e
        for y in (0.22, tall - 0.25):
            k.plain(k.oak, f, (-long / 2 + 0.04, long / 2 - 0.04), (y - 0.05, y + 0.05), (0.018, 0.042), tone * paint * 0.85, skip="b", grain=0)
        if n % 2 == 0:
            for y in (0.22, tall - 0.25):
                k.plain(k.iron, f, (-long / 2 + 0.05, -long / 2 + 0.42), (y - 0.022, y + 0.022), (0.042, 0.050), (1.9, 1.4, 1.1), skip="b")


KINDS = dict(pales=pales, wattle=wattle, rails=rails, stones=stones, doors=doors)


def fence(k, foot, line, kind="pales", high=1.2, gate=None, r=None, tone=1.0, inside=1, thick=None):
    """A fence along `line`, its corners as (u, d), of "pales", "wattle", "rails", "stones" or old "doors". `gate` is how far along it the middle of the gate is, how wide that is, and by
    how many degrees it stands open. `inside` 1 has the posts on the left of one who goes along the line, and -1 on the right.
    `thick` is for one of "wattle" or "rails" that stands a little askew: the ways of the city are baked in cells of 25 cm, and what stops a body
    may fall between two rows of them if it is thinner than that. Then people walk through it. It is only what stops them, and nothing that is seen."""
    line = [foot.xz(*q) for q in line]
    long, tone = length(line), GREY * 1.25 * tone
    parts = [(0.0, long)] if gate is None else [(0.0, gate[0] - gate[1] / 2), (gate[0] + gate[1] / 2, long)]
    for a, b in parts:
        if b - a > 0.3:
            KINDS[kind](k, foot, cut_out(line, a, b), high, r, tone, inside, **({"thick": thick} if thick else {}))
    if gate is None:
        return
    a, b = cut_out(line, *(gate[0] + e * gate[1] / 2 for e in (-1, 1)))[:: 1][0], cut_out(line, *(gate[0] + e * gate[1] / 2 for e in (-1, 1)))[-1]
    s, wide = foot.plane(a, b, inside)
    tall = max(high + 0.35, 1.45)
    for u, q in ((0.0, a), (wide, b)):
        g = foot.y(*q)
        k.beam(s.at(u, g - 0.35, 0), s.at(u, g + tall, 0), 0.17, 0.17, tone * 0.85, up=s.out, chip=0 if foot.afar else 0.02)
        foot.stops(k, s, (u - 0.10, u + 0.10), (-0.10, 0.10), tall)
    leaf(k, foot, a, b, gate[2], min(high, 1.25), kind, r, tone, inside, thick or 0.16)


def leaf(k, foot, a, b, open_, high, kind, r, tone, inside, thick=0.16):
    """The leaf of a gate. It hangs in the post at `a`."""
    t, w = radians(open_) * inside, np.array(b, float) - np.array(a, float)
    w = np.array((w[0] * cos(t) + w[1] * sin(t), w[1] * cos(t) - w[0] * sin(t)))
    s, wide = foot.plane(a, np.array(a, float) + w, inside)
    u0, u1, g = 0.10, wide - 0.09, max(foot.y(*a), foot.y(*(np.array(a, float) + w))) + 0.07
    foot.stops(k, s, (u0 - 0.03, u1 + 0.03), (-thick / 2, thick / 2), high + 0.14)
    if foot.afar:
        for way in (1, -1):
            far.flat(k.oak, Side(s.o, s.along, s.out * way), (u0, u1), (g, g + high), 0.01, tone * (0.75 if kind in ("pales", "stones", "doors") else 0.5))
        return
    if kind in ("pales", "stones", "doors"):
        u = u0
        while u < u1 - 0.02:
            e = min(u + r.uniform(0.14, 0.21), u1)
            k.plain(k.oak, s.frame(0, g, 0), (u + 0.004, e - 0.004), (r.uniform(0, 0.03), high + r.uniform(-0.03, 0.01)), (0.0, 0.028), tone * r.uniform(0.85, 1.25), skip="lr", spread=0.05)
            u = e
        bars, d = (0.18, high - 0.20), -0.024
    else:
        bars, d = np.linspace(0.12, high - 0.06, 5), 0.0
        for u in (u0 + 0.04, u1 - 0.04):
            k.beam(s.at(u, g, 0), s.at(u, g + high, 0), 0.07, 0.07, tone, up=s.out, chip=0)
    for y in bars:
        k.beam(s.at(u0, g + y, d), s.at(u1, g + y, d), 0.045, 0.085, tone * 0.85, chip=0)
    k.beam(s.at(u0 + 0.06, g + bars[0], d), s.at(u1 - 0.06, g + bars[-1], d), 0.04, 0.08, tone * 0.8, chip=0, ends=False)


# Roofs that lean on the wall.


def slope(a, b, c, d):
    """The ways of a roof from the eaves `a`-`b` up to `d`-`c`: along it, up it and out of it, and how long and how deep it is."""
    a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
    x = unit(b - a)
    up = unit(np.cross(b - a, d - a))
    up = up if up[1] > 0 else -up
    y = unit(np.cross(up, x))
    y = y if y[1] > 0 else -y
    return x, y, up, float((b - a) @ x), float((d - a) @ y)


def plain_roof(k, a, b, c, d, tone, thick=0.08):
    """Any roof from far away."""
    a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
    up = slope(a, b, c, d)[2]
    k.oak.brush, k.oak.shift = np.asarray(tone, float) * 0.85, np.zeros(2)
    k.oak.quad(a, b, c, d, normal=up)
    k.oak.brush = np.asarray(tone, float) * 0.35
    k.oak.quad(*(q - up * thick for q in (a, b, c, d)), normal=-up)
    k.oak.brush = np.asarray(tone, float) * 0.5
    k.oak.quad(a, b, b - up * thick, a - up * thick, normal=unit(a - d) * vec(1, 0, 1))
    for p, q, way in ((a, d, a - b), (b, c, b - a)):
        k.oak.quad(p, q, q - up * thick, p - up * thick, normal=way)


def thatch(k, a, b, c, d, r, tone=1.0, thick=0.27):
    """Straw, thick and round at the eaves, dark where it stays wet, with moss and with rods that hold it down."""
    a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
    x, y, up, long, deep = slope(a, b, c, d)
    nu, nv = max(2, round(long / 0.8)), max(3, round(deep / 0.75))
    # From the lower edge, round over the eaves and up.
    rows = [(0.10, -thick), (-0.05, -thick * 0.55), (-0.02, -0.07), (0.16, 0.0)] + [(0.16 + (deep - 0.16) * j / nv, 0.0) for j in range(1, nv + 1)]
    grid, tones = {}, {}
    for i in range(nu + 1):
        for j, (v, w) in enumerate(rows):
            p = a + x * (long * i / nu) + y * v + up * (w + thick)
            n = float(noise([p / 0.9], 61)[0]) * 0.035 + float(noise([p / 2.6], 62)[0]) * 0.05
            grid[i, j] = p + up * n * (0.5 if j < 3 else 1.0)
            wet = 0.62 + 0.38 * min(v / 1.3, 1.0) if j > 2 else 0.55
            tones[i, j] = wet * (1.0 + 0.30 * float(noise([p / 0.7], 63)[0]))
    shift = r.uniform(0, 1, 2)
    for i in range(nu):
        for j in range(len(rows) - 1):
            q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            p = [grid[e] for e in q]
            n = np.cross(p[1] - p[0], p[3] - p[0])
            out = up * 1.0 + (-y * 1.4 if j < 2 else -y * 0.6 if j == 2 else 0)
            moss = float(noise([p[0] / 1.5], 64)[0]) > 0.30 and j > 2
            k.oak.brush, k.oak.shift = THATCH * tone * (vec(0.70, 0.86, 0.60) if moss else 1.0), shift
            k.oak.face(p, n if n @ out > 0 else -n, [((e - a) @ x, -((e - a) @ y)) for e in p], tones=[tones[e] for e in q])
    k.tint(k.oak, THATCH * tone * 0.30, 0.05)
    k.oak.quad(a + y * 0.10, b + y * 0.10, c, d, normal=-up)
    for i, way in ((0, -x), (nu, x)):
        top = [grid[i, j] for j in range(len(rows))]
        k.oak.brush = THATCH * tone * 0.75
        k.oak.face([*top, top[-1] - up * thick], way, [((p - a) @ y, -((p - a) @ up)) for p in (*top, top[-1] - up * thick)], tones=[0.8] * (len(rows) + 1))
    # The rods, two along it with short ones in between, as one ties down a rick.
    for v in (deep * 0.40, deep * 0.80):
        e = [a + x * (long * t) + y * v + up * (thick + 0.055) for t in (0.01, 0.5, 0.99)]
        for p, q in zip(e, e[1:]):
            k.pole(p, q, 0.017, BRUSH * 2.2, n=4, ends=False, thin=1.0)
    for i in range(round(long / 0.42)):
        u, w = (i + 0.5) * 0.42, 0.16 * (1 if i % 2 else -1)
        k.pole(a + x * (u - w) + y * deep * 0.40 + up * (thick + 0.06), a + x * (u + w) + y * deep * 0.80 + up * (thick + 0.06), 0.011, BRUSH * 2.4, n=3, ends=False, thin=1.0)


def shakes(k, a, b, c, d, r, tone=1.0):
    """Long shingles in rows, silver of the weather, some of them new."""
    a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
    x, y, up, long, deep = slope(a, b, c, d)
    base, rows = GREY * vec(1.35, 1.38, 1.40) * tone, max(3, round(deep / 0.36))
    k.tint(k.oak, base * 0.35, 0.05)
    k.oak.quad(*(q - up * 0.02 for q in (a, b, c, d)), normal=-up)
    # One that has slipped leaves a gap, and in there it is dark.
    k.oak.quad(*(q - up * 0.01 for q in (a, b, c, d)), normal=up)
    for j in range(rows):
        v0, v1, u = deep * j / rows - (0.05 if j == 0 else 0.0), min(deep * (j + 1) / rows + 0.05, deep), -0.05
        while u < long + 0.04:
            e = min(u + r.uniform(0.34, 0.95), long + 0.05)
            e = long + 0.05 if long + 0.05 - e < 0.2 else e
            slip, lift = (r.uniform(0.02, 0.10) if r.random() < 0.10 else r.uniform(0, 0.02)), r.uniform(0.035, 0.055)
            low, high = v0 - slip, v1 - slip * 0.5
            k.tint(k.oak, base * (r.choice([0.72, 0.9, 1.0, 1.12]) if r.random() > 0.05 else vec(1.9, 1.5, 1.1)), 0.08)
            p = [a + x * u + y * low + up * lift, a + x * e + y * low + up * lift, a + x * e + y * high + up * 0.012, a + x * u + y * high + up * 0.012]
            k.oak.quad(*p, normal=up)
            k.oak.face([p[0], p[1], p[1] - up * 0.03, p[0] - up * 0.03], -y, [(0, 0), (0.3, 0), (0.3, 0.03), (0, 0.03)], tones=[0.45] * 4)
            u = e
    for p, q, way in ((a - x * 0.05, d - x * 0.05, -x), (b + x * 0.05, c + x * 0.05, x)):
        k.tint(k.oak, base * 0.6, 0.05)
        k.oak.quad(p - up * 0.05, q - up * 0.05, q + up * 0.05, p + up * 0.05, normal=way)


def boards(k, a, b, c, d, r, tone=1.0):
    """Boards from the wall down to the eaves, with a lath over every joint, and stones that keep them there."""
    a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
    x, y, up, long, deep = slope(a, b, c, d)
    base, u = GREY * vec(1.10, 1.10, 1.05) * tone, 0.0
    k.tint(k.oak, base * 0.40, 0.05)
    k.oak.quad(*(q - up * 0.02 for q in (a, b, c, d)), normal=-up)
    k.oak.quad(*(q - up * 0.01 for q in (a, b, c, d)), normal=up)
    while u < long - 0.02:
        e = min(u + r.uniform(0.22, 0.36), long)
        e = long if long - e < 0.10 else e
        low, high = -r.uniform(0.0, 0.10), deep
        k.tint(k.oak, base * r.choice([0.72, 0.9, 1.0, 1.2]), 0.10)
        p = [a + x * (u + 0.004) + y * low + up * 0.02, a + x * (e - 0.004) + y * low + up * 0.02, a + x * (e - 0.004) + y * high + up * 0.02, a + x * (u + 0.004) + y * high + up * 0.02]
        k.oak.quad(*p, normal=up)
        k.oak.face([p[0], p[1], p[1] - up * 0.04, p[0] - up * 0.04], -y, [(0, 0), (0.3, 0), (0.3, 0.04), (0, 0.04)], tones=[0.55] * 4)
        if e < long:
            k.beam(a + x * e + y * low + up * 0.035, a + x * e + y * high + up * 0.035, 0.055, 0.03, base * 0.85, up=up, chip=0, ends=False)
        u = e
    for p, q, way in ((a, d, -x), (b, c, x)):
        k.oak.quad(p - up * 0.06, q - up * 0.06, q + up * 0.03, p + up * 0.03, normal=way)
    for _ in range(max(1, round(long / 2.2))):
        p = a + x * r.uniform(0.3, long - 0.3) + y * r.uniform(deep * 0.25, deep * 0.75) + up * 0.05
        size = r.uniform(0.11, 0.17)
        k.stone.brush, k.stone.shift = STONE * r.uniform(0.7, 1.0), r.uniform(0, 1, 2)
        ball(k.stone, p + up * size * 0.55, vec(size * 1.3, size * 0.7, size), 6)


ROOFS = dict(thatch=(thatch, THATCH * 0.92), shakes=(shakes, GREY * 0.68), boards=(boards, GREY * 0.55))


def shed(k, foot, u, wide, deep, back=3.7, front=2.35, roof="shakes", sides=("boards", "boards"), before="open", within=None, r=None, tone=1.0, reach=0.38, s=None, bay=2.4):
    """A shed that leans on the wall, or on another whose plane is `s` (`foot.plane(a, b)` between two places on the map), from `u` on. Its roof begins so high over the ground at the wall (`back`) and ends so high at the
    posts (`front`). `sides` and `before` are "open", "boards", "low" (to the breast), "wattle" or None, and `before` can be "doors".
    `within(k, foot, s, u, d, high, r)` puts something in it: the plane of the wall, from and to along it and out from it, and how high
    there is room over the ground at the front. Its posts stand about `bay` apart. Returns the plane and the highest ground under it."""
    s, wood = s or foot.side(), GREY * 1.15 * tone
    low, g = foot.spans(s, (u, u + wide), (0.0, deep))
    make, far_tone = ROOFS[roof]
    fall, over = (back - front) / (deep - 0.02), 0.24
    eave = g + front - fall * reach + 0.08
    ring = [s.at(u - over, eave, deep + reach), s.at(u + wide + over, eave, deep + reach), s.at(u + wide + over, g + back + 0.08, 0.02), s.at(u - over, g + back + 0.08, 0.02)]
    # As far out as its eaves, for those are lower than a tall man.
    foot.stops(k, s, (u - over - 0.10, u + wide + over + 0.10), (0.0, deep + reach + 0.14), max(front, 2.62) + 0.1)
    foot.dry(s, (u - over, u + wide + over), (0.0, deep + reach), (eave + g + back) / 2)
    n = max(1, round(wide / bay))
    posts = [u + 0.08 + (wide - 0.16) * i / n for i in range(n + 1)]
    ground = lambda a, d: foot.under_side(s, a, d)
    line = lambda d: g + back - fall * (d - 0.02)
    if foot.afar:
        # The straw lies on what carries it.
        thick = 0.26 if roof == "thatch" else 0.08
        plain_roof(k, *((q + UP * thick for q in ring) if roof == "thatch" else ring), far_tone * tone, thick)
        for a in posts:
            # A timber here too: from beside it one that is only flat is gone, and the roof hangs in the air.
            rail(k, s.at(a, ground(a, deep) - 0.1, deep), s.at(a, line(deep), deep), 0.14, 0.14, wood * 0.8, up=s.out)
        for a, way in ((posts[0], -1), (posts[-1], 1)):
            # The hindmost, by the wall, as one sees it who comes along there.
            far.side(k.oak, s, a, (ground(a, 0.32) - 0.1, line(0.32)), (0.25, 0.40), way, wood * 0.8)
        far.flat(k.oak, s, (u, u + wide), (line(deep) - 0.16, line(deep)), deep + 0.07, wood * 0.8, 0)
        for e, way, kind in ((u, -1, sides[0]), (u + wide, 1, sides[1])):
            if kind and kind != "open":
                m = 1.15 if kind == "low" else None
                t = Side(s.at(e, 0, 0), s.out, s.along * way)
                top = (lambda d: ground(e, d) + m) if m else line
                k.oak.brush, k.oak.shift = wood * 0.42, np.zeros(2)
                for turn in (1, -1):
                    p = [t.at(a, y, 0.01 * turn) for a, y in ((0.05, low - 0.1), (deep, low - 0.1), (deep, top(deep) - 0.05), (0.05, top(0.05) - 0.05))]
                    k.oak.quad(*p, normal=t.out * turn, probes=far.probes(p, t.out * turn))
        if before and before != "open":
            far.flat(k.oak, s, (u, u + wide), (low - 0.1, g + 1.15 if before == "low" else line(deep)), deep, wood * (0.72 if before == "low" else 0.48))
        elif "boards" in sides:
            # In there it is dark. One that is open on all sides shows the wall.
            far.flat(k.dark, s, (u + 0.1, u + wide - 0.1), (low - 0.05, line(deep) - 0.1), 0.30, vec(0.75, 0.66, 0.55))
        if within:
            within(k, foot, s, (u + 0.18, u + wide - 0.18), (0.45, deep - 0.15), line(deep) - g - 0.25, np.random.default_rng(1))
        return s, g
    make(k, *ring, r, tone)
    for i, a in enumerate(posts):
        for d, w in ((deep, 0.17), (0.32, 0.15)):
            k.beam(s.at(a, ground(a, d) - 0.3, d), s.at(a + r.uniform(-0.03, 0.03), line(d) - 0.14, d), w, w, wood * 0.9, up=s.out, chip=0.018 if d == deep else 0, ends=False)
        k.beam(s.at(a, line(0.2) - 0.09, 0.2), s.at(a, line(deep + reach - 0.06) - 0.09, deep + reach - 0.06), 0.11, 0.13, wood * 0.85, chip=0)
        for way in (-1, 1):
            # A brace to both sides, but not out of the shed.
            if 0 <= i + way <= n:
                k.beam(s.at(a, line(deep) - 0.85, deep), s.at(a + way * 0.55, line(deep) - 0.24, deep), 0.09, 0.11, wood * 0.85, up=s.out, chip=0, ends=False)
        if ground(a, deep) > low - 9:
            f = s.frame(a, ground(a, deep), deep)
            k.block(f, (-0.17, 0.17), (-0.2, 0.09), (-0.17, 0.17), CUT * 0.85, 0.03, skip="d")
    for d, y in ((deep, 0.0), (0.32, 0.0)):
        k.beam(s.at(u - 0.12, line(d) - 0.22 + y, d), s.at(u + wide + 0.12, line(d) - 0.22 + y, d), 0.15, 0.17, wood, chip=0.012 if d == deep else 0, cut=2.4)
    for e, way, kind in ((u, -1, sides[0]), (u + wide, 1, sides[1])):
        if kind and kind != "open":
            t = Side(s.at(e, 0, 0), s.out, s.along * way)
            screen(k, foot, t, (0.12, deep - 0.09), (lambda d, e=e: ground(e, d) + 1.15) if kind == "low" else lambda d: line(d) - 0.10, r, wood, kind)
    if before and before != "open":
        t = s.moved(deep + 0.02)
        screen(k, foot, t, (u + 0.17, u + wide - 0.17), (lambda a: ground(a, deep) + 1.15) if before == "low" else lambda a: line(deep) - 0.28, r, wood, before)
    if within:
        within(k, foot, s, (u + 0.18, u + wide - 0.18), (0.45, deep - 0.15), line(deep) - g - 0.25, r)
    return s, g


def screen(k, foot, s, u, top, r, tone, kind):
    """A wall of boards or wattle in a plane, from the ground up to `top(u)`. With "doors" its middle opens in two leaves."""
    ground = lambda a: foot.under_side(s, a)
    if kind == "wattle":
        dice = np.random.default_rng(int(abs(s.at(u[0], 0) @ vec(10, 0, 1))))
        us = u[0] + uneven(u[1] - u[0], 0.42, 0.62, dice)
        n, strips = len(us) - 1, uneven(6.0, 0.08, 0.17, dice)
        for i, (a, b) in enumerate(zip(us, us[1:])):
            for t in (a, b) if i == n - 1 else (a,):
                k.pole(s.at(t, ground(t) - 0.1, 0), s.at(t, top(t), 0), 0.028, BRUSH * 0.85, n=4, ends=False)
            rows = max(1, int(np.searchsorted(strips, min(top(a), top(b)) - ground(a) - 0.06)))
            for j in range(rows):
                e = 0.028 * (1 if (i + j) % 2 else -1)
                k.tint(k.oak, BRUSH * r.choice([0.85, 0.95, 1.10]), 0.08)
                for way in (1, -1):
                    ya, yb = 0.03 + strips[j], 0.03 + strips[j + 1]
                    near, off = (1.05, 0.86) if e * way > 0 else (0.86, 1.05)
                    p = [s.at(a, ground(a) + ya, e + way * 0.01), s.at(b, ground(b) + ya, -e + way * 0.01), s.at(b, ground(b) + yb, -e + way * 0.02), s.at(a, ground(a) + yb, e + way * 0.02)]
                    k.oak.face(p, s.out * way, [(4.2 * ya, 0), (4.2 * ya, a - b), (4.2 * yb, a - b), (4.2 * yb, 0)], tones=[near, off, off, near], probes=[q + s.out * way * 0.45 for q in p])
        return
    a, mid = u[0], (u[0] + u[1]) / 2
    while a < u[1] - 0.02:
        b = min(a + r.uniform(0.16, 0.27), u[1])
        b = u[1] if u[1] - b < 0.08 else b
        door = kind == "doors" and abs((a + b) / 2 - mid) < min(1.15, (u[1] - u[0]) / 2 - 0.2)
        k.tint(k.oak, tone * (0.72 if door else 1.0) * r.choice([0.75, 0.92, 1.0, 1.18]), 0.08)
        foot_ = min(ground(a), ground(b)) - (0.0 if door else 0.05) + (r.uniform(0.03, 0.06) if door else 0.0)
        for d, way in ((0.028 + (0.02 if door else 0.0), 1), (0.0, -1)):
            ring = [(a + 0.004, foot_), (b - 0.004, foot_), (b - 0.004, top(b)), (a + 0.004, top(a))]
            k.oak.face([s.at(x, y, d) for x, y in ring], s.out * way, [(x, -y) for x, y in ring], tones=[0.55, 0.55, 1.0, 1.0])
        a = b
    if kind == "low":
        k.beam(s.at(u[0] - 0.05, top(u[0]) + 0.02, 0.012), s.at(u[1] + 0.05, top(u[1]) + 0.02, 0.012), 0.10, 0.07, tone * 0.9, chip=0)
    if kind == "doors":
        half = min(1.15, (u[1] - u[0]) / 2 - 0.2)
        for y in (0.45, 1.65):
            for way in (-1, 1):
                # Straps of iron, and a bar across both.
                k.plain(k.iron, s.frame(mid + way * half * 0.55, ground(mid) + y, 0), (-half * 0.42, half * 0.42), (-0.03, 0.03), (0.046, 0.056), (1.6, 1.3, 1.1), skip="b")
        k.beam(s.at(mid - 0.55, ground(mid) + 1.05, 0.10), s.at(mid + 0.55, ground(mid) + 1.05, 0.10), 0.07, 0.10, tone * 1.1, up=s.out)


# What lies in a shed, or under the open sky.


def billets(k, foot, s, u, d, high, r, both=False, tone=1.0):
    """Split wood, piled with its ends to the lane at `d[1]`, back to `d[0]`. The topmost row is not full."""
    near, deep = d[1], d[1] - d[0]
    ground = lambda x: foot.under_side(s, x, near)
    for e, way in ((near, 1), (d[0], -1))[: 2 if both else 1]:
        t = Side(s.at(0, 0, e), s.along, s.out * way)
        if foot.afar:
            # Without a grain, and as dark as the wood with the gaps between it.
            far.flat(k.dark, t, u, (min(ground(u[0]), ground(u[1])) - 0.05, min(ground(u[0]), ground(u[1])) + high), 0.0, SPLIT * 0.29 * tone * UNDER_PAINT / far.DARK)
            continue
        k.dark.brush, k.dark.shift = vec(0.42, 0.33, 0.25), np.zeros(2)
        k.dark.quad(t.at(u[0], ground(u[0]) - 0.05, -0.07), t.at(u[1], ground(u[1]) - 0.05, -0.07), t.at(u[1], ground(u[1]) + high - 0.05, -0.07), t.at(u[0], ground(u[0]) + high - 0.05, -0.07), normal=t.out)
        y, row = 0.08, 0
        while y < high:
            x = u[0] + 0.08 + 0.08 * (row % 2)
            while x < u[1] - 0.05:
                last = y + 0.15 >= high
                if not (last and r.random() < 0.35):
                    size, turn = r.uniform(0.094, 0.112), r.uniform(0, 6)
                    here = t.at(x, ground(x) + y + r.uniform(-0.013, 0.013), r.uniform(-0.07, 0.03))
                    ring = [(0.0, 0.62)] + [(e_, 1.0) for e_ in np.linspace(2.0, 4.3, 4)] if r.random() < 0.7 else [(e_, 0.92) for e_ in np.linspace(0, 2 * pi, 6)[:-1]]
                    at = [here + (s.along * cos(turn + e_) + UP * sin(turn + e_)) * size * g * r.uniform(0.95, 1.10) for e_, g in ring]
                    k.tint(k.oak, SPLIT * r.uniform(0.42, 0.86) * tone, 0.08)
                    k.oak.face(at, t.out, [((p - here) @ s.along, (p - here)[1]) for p in at])
                    if last and way > 0:
                        k.tint(k.oak, BARK * r.uniform(0.8, 1.3), 0.1)
                        for a, b, ya, yb in ((-size, 0.0, 0.0, size * 0.9), (0.0, size, size * 0.9, 0.0)):
                            k.oak.quad(here + s.along * a + UP * ya, here + s.along * b + UP * yb, here + s.along * b + UP * yb - s.out * deep, here + s.along * a + UP * ya - s.out * deep, normal=UP + s.along * (a + b) / size, long=0)
                x += 0.165
            y += 0.142
            row += 1
    if foot.afar:
        g = max(ground(u[0]), ground(u[1])) + high
        k.oak.brush, k.oak.shift = BARK * 0.65, np.zeros(2)
        k.oak.quad(s.at(u[0], g, near), s.at(u[1], g, near), s.at(u[1], g, d[0]), s.at(u[0], g, d[0]), normal=UP)


def ends_of(k, foot, s, u, d, high, tone):
    """The two ends of a pile from far away."""
    for e, way in ((u[0], -1), (u[1], 1)):
        far.side(k.oak, s, e, (foot.under_side(s, e, d[1]) - 0.05, foot.under_side(s, e, d[1]) + high), d, way, tone)


def cordwood(k, foot, u, d, high, r, tone=1.0, turn=0.0, s=None):
    """A pile of split wood by itself, between stakes, under some boards. It lies along the wall, or along `s`."""
    # Nobody comes behind one that stands at the wall.
    behind = s is not None or d[0] > 1.2
    s, wide = foot.side(u[0], 0.0, turn) if s is None else Side(s.at(u[0], 0), s.along, s.out), u[1] - u[0]
    foot.stops(k, s, (-0.20, wide + 0.20), (d[0] - 0.13, d[1] + 0.15), high + 0.42)
    billets(k, foot, s, (0.0, wide), d, high, r, behind, tone)
    if not behind:
        far.flat(k.oak, Side(s.at(0, 0, d[0]), s.along, -s.out), (0.0, wide), (min(foot.under_side(s, e, d[0]) for e in (0.0, wide)) - 0.05, min(foot.under_side(s, e, d[0]) for e in (0.0, wide)) + high), 0.0, BARK * 0.7)
    if foot.afar:
        return ends_of(k, foot, s, (0.0, wide), d, high, BARK * 0.7)
    ground = lambda a, b: foot.under_side(s, a, b)
    for e, way in ((-0.05, -1), (wide + 0.05, 1)):
        for b in (d[0] + 0.18, d[1] - 0.18):
            k.pole(s.at(e, ground(e, b) - 0.3, b), s.at(e + way * r.uniform(0.02, 0.09), ground(e, b) + high + r.uniform(0.15, 0.35), b), 0.045, BARK * 1.2, n=6)
        y = 0.08
        while y < high - 0.08:
            # The outermost logs, by their round sides.
            k.pole(s.at(e - way * 0.09, ground(e, d[1]) + y, d[1] - 0.03), s.at(e - way * 0.09, ground(e, d[0]) + y, d[0] + 0.03), 0.085, BARK * r.uniform(0.8, 1.3), n=6, thin=0.95, ends=False)
            y += 0.150
    x = -0.10
    while x < wide:
        w = r.uniform(0.9, 1.5)
        for b0, b1 in ((d[0] - 0.08, (d[0] + d[1]) / 2 + 0.02), ((d[0] + d[1]) / 2 - 0.02, d[1] + 0.10)):
            g = [ground(x, b0) + high + 0.12, ground(min(x + w, wide), b0) + high + 0.12]
            k.beam(s.at(x, g[0], (b0 + b1) / 2), s.at(min(x + w, wide + 0.12), g[1] + 0.02, (b0 + b1) / 2), b1 - b0, 0.035, GREY * r.uniform(1.0, 1.5), chip=0)
        x += w * 0.93


# How far apart the rows of a pile of brushwood lie, and how thick its bundles are.
LAYER, BUNDLE = 0.50, 0.30
# The picture of the fieldstone has so much less light than that of the oak, and between the rods lies shade.
RODS = vec(4.0, 4.1, 4.1) * 0.18


def faggot(k, a, b, size, r, floor, tone=1.0, bare=True, top=True, back=False):
    """A bundle of brushwood, as thick as one can get one's arms round. A withy draws it in at its middle, and at both ends the twigs stand out.
    One that does not lie at the `top` of a pile and is not `bare` lies among others, and only its end is seen. `floor` is where the ground is,
    and with `back` one sees the end at `a` too."""
    axis, long = unit(b - a), float(np.linalg.norm(b - a))
    base = TWIGS * tone * r.choice([0.70, 0.90, 1.05, 1.30])
    x = unit(np.cross(axis, UP))
    y = np.cross(x, axis)
    # It has corners, for it was tied on the ground with a knee on it.
    n = 7
    turn, corners = r.uniform(0, 1), r.uniform(0.84, 1.08, n)
    spot = lambda t, i, thick: a + axis * (long * t) + (x * cos(turn + 2 * pi * (i % n) / n) + y * sin(turn + 2 * pi * (i % n) / n)) * size * thick * corners[i % n]
    # From the side one sees rods in light and in shade, and not one smooth log. But its corners are no edges, or it looks like boards.
    sides = np.roll([0.80, 1.10, 0.90, 1.16, 0.84, 1.06, 0.96], r.integers(n))[:: r.choice([-1, 1])]
    round_ = lambda i: x * cos(turn + 2 * pi * (i % n) / n) + y * sin(turn + 2 * pi * (i % n) / n)
    if top or bare:
        for t0, t1, e0, e1 in ((0.0, 0.5, 1.04, 0.72), (0.5, 1.0, 0.72, 1.08)):
            for i in range(n):
                q = [spot(t0, i, e0), spot(t0, i + 1, e0), spot(t1, i + 1, e1), spot(t1, i, e1)]
                # No two rods are of one length, so the end of it is no edge.
                for c, w in ((0, -1), (1, -1)) if t0 == 0.0 else ((2, 1), (3, 1)):
                    q[c] = q[c] + axis * w * r.uniform(-0.10, 0.12)
                way = np.cross(q[1] - q[0], q[3] - q[0])
                way = way if way @ (sum(q) / 4 - (a + axis * long * (t0 + t1) / 2)) > 0 else -way
                if unit(way)[1] < -0.55:
                    continue
                # The grain of the bark is drawn so narrow that it looks like rods of a thumb's thickness, and it leans a little on every side.
                k.oak.brush, k.oak.shift = base * sides[i] * r.uniform(0.92, 1.08), r.uniform(0, 1, 2)
                slant = r.uniform(-0.16, 0.16)
                k.oak.face(q, way, [(0, -long * t0), (1.35, -long * t0), (1.35 + slant, -long * t1), (slant, -long * t1)], [round_(c) for c in (i, i + 1, i + 1, i)])
        # Loose rods along its upper side, from under the withy and out over the end.
        for i in range(12):
            t0, t1 = (0.52, 1.0) if i % 2 else (0.48, 0.0)
            w = pi / 2 + (i - 5.5) / 5.5 * 1.45 + r.uniform(-0.12, 0.12)
            at = lambda t, e: a + axis * long * t + (x * cos(w) + y * sin(w)) * size * e
            p, tip = at(t0, 0.74), at(t1, 1.07) + axis * (t1 - t0) * r.uniform(0.0, 0.45) + x * r.uniform(-0.10, 0.10)
            side = np.cross(axis, x * cos(w) + y * sin(w)) * r.uniform(0.014, 0.024)
            k.oak.brush, k.oak.shift = base * r.choice([0.40, 0.55, 0.75, 1.25, 1.5]), r.uniform(0, 1, 2)
            k.oak.face([p - side, p + side, tip], x * cos(w) + y * sin(w), [(0, 0), (0.04, 0), (0.02, -0.8)], probes=[v + (x * cos(w) + y * sin(w)) * 0.12 for v in (p, p, tip)])
        c = a + axis * long * 0.5
        k.pole(c - axis * 0.03, c + axis * 0.03, size * 0.765, SPLIT * 0.75, n=7, thin=1.0, ends=False)
    # At its end it opens like a broom: tufts all round, longer twigs among them, and between them one looks in where it is dark.
    for t, e, way in ((1.0, b, axis), (0.0, a, -axis))[: 2 if back else 1]:
        # Only who goes in between the pile and the wall sees the other end.
        much = t == 1.0
        # The ends of the rods stand close, some farther in than others, and what is between them lies in the shade. Were it all dark, the end
        # would look like the mouth of a pipe.
        rim = lambda c: spot(t, int(c), 1.0) * (1 - c % 1) + spot(t, int(c) + 1, 1.0) * (c % 1)
        ring = [e + (spot(t, m, 1.0) - e) * r.uniform(0.90, 1.04) + way * r.uniform(-0.12, -0.05) for m in range(n)]
        heart = e + (x * r.uniform(-0.25, 0.25) + y * r.uniform(-0.25, 0.25)) * size - way * 0.03
        # The picture of the fieldstone, so small that every stone in it is the end of a rod. That of the wood has a grain, and would make a log of it.
        shift, flat = r.uniform(0, 1, 2), lambda v: ((v - e) @ x * 11.0, (v - e) @ y * 19.0)
        for m in range(n):
            k.stone.brush, k.stone.shift = base * RODS * r.uniform(0.85, 1.1), shift
            q = (ring[m], ring[(m + 1) % n], heart)
            k.stone.face(q, way, [flat(v) for v in q], probes=[v + way * 0.3 for v in q])
        # Round its edge the outermost twigs stand off, narrow and of unlike length.
        for i in range(6):
            c, w, far_in = (i + r.uniform(0.0, 0.9)) * n / 6, r.uniform(0.09, 0.15), r.uniform(0.10, 0.34)
            p, q = rim(c), rim(c + w)
            out = unit((p + q) / 2 - e)
            tip = (p + q) / 2 + out * r.uniform(0.00, 0.09) + way * r.uniform(0.04, 0.21) + x * r.uniform(-0.05, 0.05)
            tip[1] = max(tip[1], floor + 0.03)
            k.oak.brush, k.oak.shift = base * r.uniform(0.7, 1.6), r.uniform(0, 1, 2)
            k.oak.face([p - way * far_in, q - way * far_in, tip], out + way * 0.3, [(0, 0), (0.12, 0), (0.06, -0.4)], tones=[0.8, 0.8, 1.15], probes=[v + way * 0.3 + out * 0.06 for v in (p, q, tip)])
        # Those of the thicker ones were cut with a hook, and the wood is light there. Between them one looks in where it is dark. They look out
        # to the lane, and the slivers do not.
        for i in range(9 if much else 5):
            w, h = 2.4 * i + r.uniform(-0.3, 0.3), size * 0.86 * ((i + 0.5) / (9 if much else 5)) ** 0.5
            hole = i % 2 == 1
            wide, c, v = r.uniform(0.030, 0.055) if hole else r.uniform(0.024, 0.045), e + (x * cos(w) + y * sin(w)) * h + way * (0.0 if hole else r.uniform(0.01, 0.05)), r.uniform(0, 2)
            k.oak.brush, k.oak.shift = base * (r.uniform(0.16, 0.30) if hole else vec(1.10, 1.0, 0.86) * r.uniform(0.75, 1.45)), r.uniform(0, 1, 2)
            k.oak.face([c + (x * cos(v + j * pi / 2) + y * sin(v + j * pi / 2) * 0.8) * wide for j in range(4)], way, [(0, 0), (0.06, 0), (0.06, -0.06), (0, -0.06)], probes=[c + way * 0.3 + UP * 0.1] * 4)
        # And short ends stick out, each a sliver.
        for i in range(4 if much else 3):
            w, h = 2.4 * i + r.uniform(-0.4, 0.4), size * 0.92 * ((i + 0.5) / 6) ** 0.5
            p = e + (x * cos(w) + y * sin(w)) * h - way * 0.12
            tip = p + way * r.uniform(0.14, 0.32) + (x * cos(w) + y * sin(w)) * r.uniform(-0.02, 0.09) + x * r.uniform(-0.05, 0.05)
            tip[1] = max(tip[1], floor + 0.03)
            side = unit(x * r.uniform(0.6, 1.0) + y * r.uniform(-0.6, 0.6)) * r.uniform(0.012, 0.022)
            see = np.cross(side, tip - p)
            see = see if see @ (UP + way * 0.4) > 0 else -see
            k.oak.brush, k.oak.shift = base * r.choice([0.7, 1.0, 1.3, 1.6]), r.uniform(0, 1, 2)
            k.oak.face([p - side, p + side, tip], see, [(0, 0), (0.05, 0), (0.025, -0.4)], tones=[0.45, 0.45, 1.2], probes=[v + way * 0.3 + UP * 0.1 for v in (p, p, tip)])


def faggots(k, foot, u, d, rows, r, tone=1.0, turn=0.0, s=None):
    """Brushwood for the ovens, in bundles, laid up like tiles: a row less wide on every other. Its ends look at the lane. A row is half a
    metre high."""
    size, layer = BUNDLE, LAYER
    if s is None:
        s, u = foot.side(u[0], 0.0, turn), (0.0, u[1] - u[0])
        foot.stops(k, s, (u[0] - 0.16, u[1] + 0.16), (d[0] - 0.58, d[1] + 0.58), rows * layer + 0.46)
    high = rows * layer + 0.12
    if foot.afar:
        g = min(foot.under_side(s, u[0], d[1]), foot.under_side(s, u[1], d[1]))
        # Without a grain, or it would look like a box of boards.
        dim = lambda much: TWIGS * much * tone * UNDER_PAINT / far.DARK
        in_, low = size * (rows - 1), high - (0.3 if rows > 1 else 0.06)
        far.flat(k.dark, s, u, (g - 0.05, g + low), d[1], dim(0.36))
        tops = [(u, low)]
        if rows > 1:
            tops.append(((u[0] + in_, u[1] - in_), high))
            far.flat(k.dark, s, tops[1][0], (g + low, g + high), d[1] - 0.05, dim(0.42))
        for (a, b), y in tops:
            k.dark.brush = dim(0.60)
            k.dark.quad(s.at(a, g + y, d[1]), s.at(b, g + y, d[1]), s.at(b, g + y, d[0]), s.at(a, g + y, d[0]), normal=UP)
        return ends_of(k, foot, s, u, d, low, TWIGS * 0.70 * tone)
    # In between them it is dark.
    a, b, top = u[0] + size, u[1] - size, max((rows - 1) * layer + 0.06, size)
    slope_ = size * (rows - 1)
    for e, way in ((d[1] - 0.24, 1), (d[0] + 0.24, -1)):
        g = [foot.under_side(s, x, e) for x in (a, b)]
        k.oak.brush, k.oak.shift = TWIGS * 0.24, np.zeros(2)
        k.oak.quad(s.at(a, g[0], e), s.at(b, g[1], e), s.at(b - slope_, g[1] + top, e), s.at(a + slope_, g[0] + top, e), normal=s.out * way)
    # Whoever can get behind it sees the other ends.
    back = d[0] > 1.6
    n = max(1, round((u[1] - u[0]) / (2 * size)))
    # Some of the topmost have been taken. One sees the sides of those that lie under them, and at both ends.
    taken = {i for i in range(max(n - rows + 1, 0)) if rows > 1 and r.random() < 0.25}
    for j in range(rows):
        for i in range(max(n - j, 0)):
            if j == rows - 1 and i in taken:
                continue
            x = u[0] + (u[1] - u[0]) * (i + 0.5 + j / 2) / n
            low, front = (foot.under_side(s, x, e) + size * 0.94 + layer * j + r.uniform(-0.02, 0.03) for e in d)
            shift = r.uniform(-0.09, 0.09)
            faggot(k, s.at(x + r.uniform(-0.04, 0.04), low, d[0] + shift), s.at(x + r.uniform(-0.04, 0.04), front, d[1] + shift), size * r.uniform(0.94, 1.05), r,
                   foot.under_side(s, x, d[1] + 0.3), tone, i in (0, n - j - 1) or j == rows - 2 and bool({i - 1, i} & taken), j == rows - 1, back)


def lumber(k, foot, u, d, high, r, tone=1.0, turn=0.0, s=None):
    """Sawn boards that dry on sticks, with the length along `u`."""
    s, wide = foot.side(u[0], 0.0, turn) if s is None else Side(s.at(u[0], 0), s.along, s.out), u[1] - u[0]
    foot.stops(k, s, (-0.25, wide + 0.25), (d[0] - 0.02, d[1] + 0.02), high + 0.15)
    g = max(foot.under_side(s, a, b) for a in (0, wide) for b in d)
    if foot.afar:
        for way, e in ((1, d[1]), (-1, d[0])):
            far.flat(k.oak, Side(s.at(0, 0, e), s.along, s.out * way), (0, wide), (g + 0.1, g + high), 0.0, SPLIT * 0.6 * tone, 0)
        for e, way in ((0.0, -1), (wide, 1)):
            far.side(k.oak, s, e, (g + 0.1, g + high), d, way, SPLIT * 0.95 * tone)
        k.oak.brush = SPLIT * 0.75 * tone
        k.oak.quad(s.at(0, g + high, d[1]), s.at(wide, g + high, d[1]), s.at(wide, g + high, d[0]), s.at(0, g + high, d[0]), normal=UP, long=0)
        return
    sticks = np.linspace(0.25, wide - 0.25, max(2, round(wide / 1.3)))
    for a in sticks:
        k.beam(s.at(a, g - 0.03, d[0] + 0.03), s.at(a, g - 0.03, d[1] - 0.03), 0.16, 0.24, GREY, chip=0)
    # In between the boards it is dark. If one saw the wall through them, the pile would look like a crate.
    for way, e in ((1, d[1] - 0.10), (-1, d[0] + 0.10)):
        k.oak.brush, k.oak.shift = SPLIT * 0.16 * tone, np.zeros(2)
        k.oak.quad(s.at(0.02, g + 0.06, e), s.at(wide - 0.02, g + 0.06, e), s.at(wide - 0.02, g + high - 0.08, e), s.at(0.02, g + high - 0.08, e), normal=s.out * way, long=0)
    thick, gap = 0.058, 0.027
    y, n = g + 0.10, max(3, round((d[1] - d[0]) / 0.27))
    while y < g + high - 0.04:
        for i in range(n):
            a, b = d[0] + (d[1] - d[0]) * i / n, d[0] + (d[1] - d[0]) * (i + 1) / n
            hidden = "" if y + thick + gap >= g + high - 0.04 else "u"
            k.plain(k.oak, s.frame(0, y, 0), (r.uniform(-0.12, 0.08), wide + r.uniform(-0.08, 0.14)), (0, thick), (a + 0.012, b - 0.012), SPLIT * r.uniform(0.55, 0.95) * tone, skip="d" + hidden + ("b" if i else "") + ("f" if i < n - 1 else ""), grain=0)
        y += thick
        if y + gap < g + high - 0.04:
            for a in sticks:
                k.plain(k.oak, s.frame(a, y, 0), (-0.02, 0.02), (0, gap), (d[0], d[1]), GREY * 0.8, skip="ud")
        y += gap


def leaning(k, foot, u, n, tall, r, tone=1.0, away=1.7, s=None):
    """Long poles that stand against the wall, or against `s`."""
    s = s or foot.side()
    foot.stops(k, s, (u[0] - 0.35, u[1] + 0.35), (0.0, away + 0.47), 2.7)
    for i in range(n if not foot.afar else max(3, n // 2)):
        t = (i + 0.5) / (n if not foot.afar else max(3, n // 2))
        a = u[0] + (u[1] - u[0]) * t + (0.0 if foot.afar else r.uniform(-0.10, 0.10))
        d, h = away + (0.0 if foot.afar else r.uniform(-0.35, 0.35)), tall * (1.0 if foot.afar else r.uniform(0.72, 1.06))
        end = a + (0.0 if foot.afar else r.uniform(-0.35, 0.35))
        size = 0.10 if foot.afar else r.uniform(0.045, 0.085)
        k.pole(s.at(a, foot.under_side(s, a, d) - 0.03, d), s.at(end, foot.under_side(s, end, 0.1) + h, 0.10 + size), size, BARK * tone * (1.3 if foot.afar else r.uniform(0.9, 1.9)), n=3 if foot.afar else 6, thin=0.6, ends=not foot.afar)


def hay(k, foot, s, u, d, high, r, tone=1.0):
    """Hay that fills a place from the back, and hangs out over its edge."""
    n, m = (3, 2) if foot.afar else (max(4, round((u[1] - u[0]) / 0.45)), 5)
    base = HAY * tone * (0.75 if foot.afar else 1.0)
    at = {}
    for i in range(n + 1):
        for j in range(m + 1):
            a, t = u[0] + (u[1] - u[0]) * i / n, j / m
            w = 0.0 if foot.afar else float(noise([(a * 1.7, t * 3, 5.0)], 71)[0])
            at[i, j] = s.at(a, foot.under_side(s, a, d[1]) + high * min(t * 1.25, 1.0) * (1 + 0.10 * w), d[1] + 0.10 * w - (d[1] - d[0]) * max(0.0, t * 1.9 - 0.95))
    for i in range(n):
        for j in range(m):
            q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            p = [at[e] for e in q]
            way = np.cross(p[1] - p[0], p[3] - p[0])
            k.tint(k.oak, base * (1.0 if foot.afar else r.uniform(0.8, 1.15)), 0.06)
            k.oak.face(p, way if way @ (s.out + UP) > 0 else -way, [((e - s.o) @ s.along * 1.6, -e[1]) for e in p], tones=[0.7 + 0.35 * j_ / m for _, j_ in q])
    if foot.afar:
        return
    for _ in range(int((u[1] - u[0]) * 26)):
        a, t = r.uniform(*u), r.random() ** 1.5
        p = s.at(a, foot.under_side(s, a, d[1]) + high * t * 0.8, d[1] + 0.05)
        way = unit(s.way(r.normal() * 0.7, r.uniform(-1.0, 0.2), r.uniform(0.4, 1.2)))
        w = unit(np.cross(way, UP)) * 0.012
        k.tint(k.oak, base * r.uniform(0.9, 1.5), 0.05)
        tip = p + way * r.uniform(0.12, 0.30)
        for turn in (1, -1):
            k.oak.face([p - w, p + w, tip], np.cross(w, way) * turn, [(0, 0), (0.02, 0), (0.01, -0.2)])


def casks(k, foot, s, u, d, high, r, n=None, tone=1.0):
    """Casks and tubs in a row, one lying."""
    n = n or max(1, int((u[1] - u[0]) / 0.72))
    for i in range(n):
        a, b = u[0] + (u[1] - u[0]) * (i + 0.5) / n, d[1] - 0.42
        f = s.frame(a, foot.under_side(s, a, b), b)
        if foot.afar:
            far.flat(k.oak, s, (a - 0.27, a + 0.27), (f.o[1], f.o[1] + 0.85), b + 0.25, GREY * 1.0 * tone)
        elif i == n // 2 and n > 2:
            k.barrel(f.on(-0.42, 0.29, 0, roll=-90), 0.29, 0.84, GREY * r.uniform(1.1, 1.6) * tone, n=10, solid=False)
        else:
            k.barrel(f, 0.29 * r.uniform(0.92, 1.05), r.uniform(0.80, 0.92), GREY * r.uniform(1.1, 1.6) * tone, n=10, solid=False)


def tools(k, foot, s, u, d, high, r):
    """Spades, a rake, a fork and a ladder against the wall behind."""
    if foot.afar:
        return
    for i, a in enumerate(np.arange(u[0] + 0.25, u[1] - 0.2, 0.42)):
        b, g = d[0] + 0.45, foot.under_side(s, a, d[0] + 0.45)
        top = s.at(a + r.uniform(-0.12, 0.12), g + r.uniform(1.45, 1.75), d[0] - 0.05)
        low = s.at(a, g, b)
        k.pole(low, top, 0.019, SPLIT * r.uniform(0.5, 0.9), n=5)
        f = s.frame(a, g - 0.02, b)
        if i % 3 == 0:
            k.plain(k.oak, f, (-0.10, 0.10), (0.0, 0.30), (-0.012, 0.012), GREY * 1.1)
            k.plain(k.iron, f, (-0.105, 0.105), (-0.01, 0.07), (-0.016, 0.016), (1.8, 1.5, 1.3))
        elif i % 3 == 1:
            k.beam(f.at(-0.24, 0.04, 0), f.at(0.24, 0.04, 0), 0.04, 0.05, GREY * 1.2, chip=0)
            for x in np.linspace(-0.2, 0.2, 6):
                k.pole(f.at(x, 0.04, 0), f.at(x, 0.03, 0.10), 0.008, GREY, n=3)
        else:
            for x in (-0.07, 0.0, 0.07):
                k.pole(f.at(x, 0.30, 0), f.at(x * 1.2, 0.0, 0.03), 0.009, (1.6, 1.4, 1.2), k.iron, n=4, thin=0.4)


def filled(what, **more):
    """What a shed has in it: `shed(..., within=filled("wood", share=0.7))`. With `share` it takes so much of the breadth, from `start`."""
    share, start, up = more.pop("share", 1.0), more.pop("start", 0.0), more.pop("up", 1.0)

    def within(k, foot, s, u, d, high, r):
        wide = u[1] - u[0]
        u = (u[0] + wide * start, u[0] + wide * (start + share))
        high *= up
        if what == "wood":
            billets(k, foot, s, u, (max(d[1] - 1.1, d[0]), d[1] - 0.15), high, r, **more)
        elif what == "brush":
            faggots(k, foot, u, (max(d[1] - 1.4, d[0]), d[1] - 0.30), max(1, int(high / LAYER)), r, s=s, **more)
        elif what == "hay":
            hay(k, foot, s, u, d, high, r, **more)
        elif what == "casks":
            casks(k, foot, s, u, d, high, r, **more)
        elif what == "tools":
            tools(k, foot, s, u, d, high, r)
        elif what == "cart" and not foot.afar:
            a = (u[0] + u[1]) / 2
            wares.handcart(k, s.frame(a, foot.under_side(s, a, d[1] - 0.8), (d[0] + d[1]) / 2 + 0.2), r)
    return within


def many(*all_):
    """Several things in one shed."""
    def within(*args):
        for one in all_:
            one(*args)
    return within


# What goes up the wall, or holds it up.


def crown(foot, u):
    """How high the walk lies over a place, over the floor of the house: the wall goes with the ground under it, and that is what one walks on
    and not the earth that one sees."""
    return foot.ground(u, -THICK / 2) - EARTH + WALK


def climbed(k, foot, s, x, steps, rails, posts):
    """What a body stands on up a stair that one can go up, and what holds it there: steps as (from, to along it, from, to out from the wall, top),
    rails as (from, to, how far out, their foot at both ends), and posts as (where along it, how far out, their foot)."""
    if foot.afar:
        return
    ring = lambda a, b, c, d: [s.at(x(t), 0, e) for t, e in ((a, c), (b, c), (b, d), (a, d))]
    # Places here count from the middle of the street, as the meshes do (`pack.on_the_map`).
    tell = lambda low, high, place: k.told.append(("step", low, high, *(float(e) for p in place for e in (p[0], p[2]))))
    for a, b, c, d, top, deep in steps:
        tell(top - deep, top, ring(a, b, c, d))
    for a, b, d, low, high in rails:
        tell(low - 0.3, high + 1.06, ring(a, b, d - 0.05, d + 0.05))
    for a, d, low in posts:
        tell(low - 0.3, low + 2.4, ring(a - 0.08, a + 0.08, d - 0.08, d + 0.08))


def stair(k, foot, u, r, way=1, wide=1.05, stone=4.4, under="door", roofed=False, climb=False):
    """A stair along the wall up to the walk, that begins at `u` and goes `way`: `stone` metres of masonry with a hollow under its landing,
    and timber from there on. A gate of bars closes it at the foot, for only the watch goes up. `under` is "door", "open" or a
    function like those within a shed. One with `climb` has rails on both sides, and the game hangs the leaf in its gate, for anybody goes up it
    by day. Returns where along the wall it ends."""
    s, d0 = foot.side(), OVER + 0.14
    d1, tread, rise = d0 + wide, 0.27, 0.205
    g = foot.ground(u, d1)
    n = round(stone / rise)
    x = lambda t: u + way * t
    flight = n * tread
    # The landing, and the way on from there.
    land0, land1, top = flight, flight + 1.25, g + n * rise
    slope_ = 0.92
    end = land1 + (WALK - stone) / slope_
    for _ in range(3):
        end = land1 + (crown(foot, x(end)) - top) / slope_
    low, high = foot.spans(s, sorted((x(0), x(land1))), (0.0, d1))
    # What stops a body, as the steps go.
    for i in range(4):
        a, b = land1 * i / 4, land1 * (i + 1) / 4
        # Where one can go up, the steps lie on these (`climbed`), and they are as low as the first of those.
        most = g + (int(a / tread) * rise + 0.06 if climb else min(b / tread * rise + rise, stone) + 0.1)
        ring = sorted((x(a - 0.05), x(b + (0.10 if i == 3 else 0.04)))), (0.0, d1 + 0.12)
        foot.stops(k, s, *ring, most - foot.spans(s, *(ring if climb else (sorted((x(a), x(b))), (0.0, d1))))[1])
    # The gate, or the sill of one that opens.
    ring = sorted((x(-0.25), x(0.25))), (0.0, d1 + 0.24)
    foot.stops(k, s, *ring, g + 0.06 - foot.spans(s, *ring)[1] if climb else 2.62)
    foot.dry(s, sorted((x(land0), x(end + 1.2))), (d0, d1), top)
    f0 = s.moved(d1)
    if foot.afar:
        ring = [(0, low - 0.2), (land1, low - 0.2), (land1, top), (land0, top), (0, g)]
        k.stone.brush, k.stone.shift = STONE * 0.65, np.zeros(2)
        p = [f0.at(x(a), y) for a, y in ring]
        k.stone.face(p, s.out, [(a, -y) for a, y in ring], probes=far.probes(p, s.out))
        far.side(k.stone, s, x(land1), (low - 0.2, top), (0.0, d1), way, STONE * 0.7)
        far.flat(k.dark, s, sorted((x(land0 - 0.9), x(land1 - 0.3))), (low, low + 2.0), d1 + 0.02, (0.6, 0.5, 0.4))
        # The strings and the rail are timbers here too: one who comes along the wall sees them from their ends.
        rise_at = lambda t: top + (crown(foot, x(end)) - top) * (t - land1) / (end - land1)
        for d, y, w, h in ((d0 + 0.03, -0.05, 0.10, 0.30), (d1 - 0.03, -0.05, 0.10, 0.30), (d1 - 0.02, 0.98, 0.09, 0.12), (d1 - 0.02, 0.52, 0.09, 0.10)):
            rail(k, s.at(x(land1 - 0.1), rise_at(land1 - 0.1) + y, d), s.at(x(end), rise_at(end) + y, d), w, h, GREY * 1.05)
        for t in np.linspace(land1 + 0.1, end - 0.02, 4):
            rail(k, s.at(x(t), rise_at(t) - 0.1, d1 - 0.02), s.at(x(t), rise_at(t) + 1.08, d1 - 0.02), 0.10, 0.10, GREY * 1.05, up=s.out)
        # The head of it, which stands up over the wall.
        y = rise_at(end)
        k.oak.brush, k.oak.shift = GREY * 1.2, np.zeros(2)
        for e, out in ((-0.02, UP), (-0.12, -UP)):
            q = [s.at(x(end - 0.02), y + e, OVER - 0.1), s.at(x(end + 1.12), y + e, OVER - 0.1), s.at(x(end + 1.12), y + e, d1), s.at(x(end - 0.02), y + e, d1)]
            k.oak.quad(*q, normal=out, probes=far.probes(q, out))
        for e in (0.98, 0.52):
            rail(k, s.at(x(end), y + e, d1 - 0.02), s.at(x(end + 1.1), y + e, d1 - 0.02), 0.09, 0.11, GREY * 1.1)
            rail(k, s.at(x(end + 1.08), y + e, d1 - 0.02), s.at(x(end + 1.08), y + e, OVER), 0.09, 0.11, GREY * 1.1)
        for d in (d1 - 0.02, OVER + 0.05):
            rail(k, s.at(x(end + 1.08), y - 0.15, d), s.at(x(end + 1.08), y + 1.08, d), 0.11, 0.11, GREY * 1.05, up=s.out)
        # The treads, of which one sees more the flatter one looks at them: a board and a gap by turns.
        steps = max(4, round((end - land1) / 0.36))
        for i in range(steps):
            a, b = (land1 + (end - land1) * (i + e) / steps for e in (0.08, 0.38))
            q = [(a, d0), (b, d0), (b, d1), (a, d1)]
            for out, tone in ((1, 0.95), (-1, 1.50)):
                k.oak.brush, k.oak.shift = GREY * tone, np.zeros(2)
                k.oak.quad(*(s.at(x(e), top + (e - land1) * (crown(foot, x(end)) - top) / (end - land1) + 0.02 * out, d) for e, d in q), normal=s.way(-way * 0.9 * out, out, 0))
        for t in np.linspace(land1 + 1.2, end - 0.4, 4):
            y = top + (t - land1) * slope_ - 0.1
            k.beam(s.at(x(t), y - 1.5, 0.0), s.at(x(t), y, d1 - 0.05), 0.15, 0.15, GREY, chip=0, ends=False)
        # The steps of stone, which are the lightest thing by the whole wall, the landing, and the gate at the foot.
        for (a0, y0), (a1, y1), out in (((0, g), (land0, top), unit(s.way(-0.76 * way, 1, 0))), ((land0, top), (land1, top), UP)):
            q = [s.at(x(a0), y0, 0.0), s.at(x(a1), y1, 0.0), s.at(x(a1), y1, d1 + 0.05), s.at(x(a0), y0, d1 + 0.05)]
            k.cut.brush, k.cut.shift = CUT * 0.90, np.zeros(2)
            k.cut.quad(*q, normal=out, probes=far.probes(q, out))
        for d in (d0 - 0.02, d1 + 0.02):
            k.beam(s.at(x(0), g - 0.3, d), s.at(x(0), g + 2.35, d), 0.15, 0.15, GREY * 0.95, up=s.out, chip=0, ends=False)
        k.beam(s.at(x(0), g + 2.30, 0.05), s.at(x(0), g + 2.30, d1 + 0.18), 0.15, 0.17, GREY * 0.95, chip=0, ends=False)
        rust = vec(0.052, 0.040, 0.032) / far.DARK
        for turn in (1, -1):
            for d in np.linspace(0.2, d1 - 0.12, 4):
                far.flat(k.dark, Side(s.at(x(0), 0, d), s.out * turn, s.along * turn), (-0.045, 0.045), (g + 0.1, g + 2.24), 0.0, rust)
            far.flat(k.dark, Side(s.at(x(0), 0, (0.05 + d1) / 2), s.out * turn, s.along * turn), (-(d1 - 0.05) / 2, (d1 - 0.05) / 2), (g + 1.12, g + 1.18), 0.01, rust)
        return x(end)
    mason = Mason(k)
    base = STONE * vec(1.04, 1.02, 0.98)
    # The face of the masonry in strips under each two steps, so that its shade can change, round the hollow under the landing.
    hollow = (land0 - 0.95, land1 - 0.32)
    shift = r.uniform(0, 1, 2)
    head = lambda a: low + 2.05 + 0.42 * max(0.0, 1 - ((a - sum(hollow) / 2) / ((hollow[1] - hollow[0]) / 2)) ** 2) ** 0.5
    cuts = sorted({*(i * tread * 2 for i in range(n // 2 + 1)), land0, land1, *np.linspace(*hollow, 7)})
    for a, b in zip(cuts, cuts[1:]):
        if b - a < 1e-3:
            continue
        mid = (a + b) / 2
        t0, t1 = (g + min(e / tread * rise, stone) for e in (a, b))
        spans = [(low - 0.3, low - 0.3, t0, t1)]
        if hollow[0] < mid < hollow[1]:
            spans = [(head(a), head(b), t0, t1)]
        for y0, y1, y2, y3 in spans:
            ys = np.linspace(0, 1, max(2, round((y2 - y0) / 1.0) + 1))
            for t, w in zip(ys, ys[1:]):
                ring = [(a, y0 + (y2 - y0) * t), (b, y1 + (y3 - y1) * t), (b, y1 + (y3 - y1) * w), (a, y0 + (y2 - y0) * w)]
                p = [f0.at(x(e), y) for e, y in ring]
                k.stone.brush, k.stone.shift = base, shift
                # Its shade is asked for clear of the stones of the arch and the ends of the steps, which stand out before it.
                k.stone.face(p, s.out, [(e, -y) for e, y in ring], tones=list(soiled(stains(np.array(p), None, low, 17))), probes=[q + s.out * 0.10 for q in p])
    back = Side(s.at(x(land1), 0, 0), s.out, s.along * way)
    mason.wall(k.stone, back, (0.0, d1), (low - 0.3, top), step=1.2, base=base * 0.95, top=top + 1, foot=low, seed=18)
    mason.quoins(f0, x(land1), (low, top - 0.06), -way, CUT * 0.92)
    # The steps, worn in the middle, and the flags of the landing.
    for i in range(n - 1):
        y = g + (i + 1) * rise
        a, b = sorted((x(i * tread), x((i + 1) * tread + 0.03)))
        tone = CUT * r.uniform(0.86, 1.08)
        m0 = (d0 + d1) / 2
        k.tint(k.cut, tone, 0.05)
        for e0, e1, h0, h1 in ((0.0, m0, 0.0, -0.022), (m0, d1 + 0.05, -0.022, 0.0)):
            k.cut.quad(s.at(a, y + h0, e0), s.at(b, y + h0, e0), s.at(b, y + h1, e1), s.at(a, y + h1, e1), normal=UP)
            k.cut.quad(s.at(x(i * tread), y - rise, e0), s.at(x(i * tread), y - rise, e1), s.at(x(i * tread), y + h1, e1), s.at(x(i * tread), y + h0, e0), normal=-s.along * way)
        k.cut.quad(s.at(a, y - 0.15, d1 + 0.05), s.at(b, y - 0.15, d1 + 0.05), s.at(b, y, d1 + 0.05), s.at(a, y, d1 + 0.05), normal=s.out)
    k.block(s.frame(0, 0, 0), sorted((x(land0 - tread), x(land1 + 0.05))), (top - 0.14, top), (0.0, d1 + 0.07), CUT * 0.95, 0.02, skip="db")
    # The hollow: the stones round it, and what is in there.
    ring = [(hollow[0], low), (hollow[0], low + 2.05)] + [(a, head(a)) for a in np.linspace(*hollow, 7)[1:-1]] + [(hollow[1], low + 2.05), (hollow[1], low)]
    for (a, y0), (b, y1) in zip(ring, ring[1:]):
        mid = vec((a + b) / 2 - sum(hollow) / 2, (y0 + y1) / 2 - low - 1.0, 0)
        k.tint(k.cut, CUT * 0.72, 0.08)
        k.cut.quad(f0.at(x(a), y0, 0.02), f0.at(x(b), y1, 0.02), f0.at(x(b), y1, -0.55), f0.at(x(a), y0, -0.55), normal=-(s.along * way * mid[0] + UP * mid[1]))
        grow = lambda e, y: (e + np.sign(e - sum(hollow) / 2) * 0.20 * (1 if y <= low + 2.06 else 0.5), y + (0.20 if y > low + 2.04 else 0.0))
        (c, y2), (e, y3) = grow(a, y0), grow(b, y1)
        k.tint(k.cut, CUT * 0.98, 0.14)
        k.cut.quad(f0.at(x(a), y0, 0.022), f0.at(x(b), y1, 0.022), f0.at(x(e), y3, 0.022), f0.at(x(c), y2, 0.022), normal=s.out)
    k.dark.brush, k.dark.shift = vec(0.35, 0.28, 0.22), np.zeros(2)
    k.dark.face([f0.at(x(a), y, -0.54) for a, y in ring], s.out, [(0, 0)] * len(ring))
    if under == "door":
        t = f0.moved(-0.34)
        a, b = sorted((x(hollow[0]), x(hollow[1])))
        for i in range(6):
            p, q = a + (b - a) * i / 6, a + (b - a) * (i + 1) / 6
            tops = [head((e - u) * way) for e in (p, q)]
            k.tint(k.oak, GREY * r.uniform(0.85, 1.2), 0.06)
            k.oak.quad(t.at(p + 0.004, low - 0.02), t.at(q - 0.004, low - 0.02), t.at(q - 0.004, tops[1]), t.at(p + 0.004, tops[0]), normal=s.out)
        for y in (0.40, 1.70):
            k.plain(k.iron, t.frame((a + b) / 2, low + y, 0), (-0.48, 0.48), (-0.03, 0.03), (0.0, 0.02), (1.6, 1.3, 1.1), skip="b")
        k.plain(k.iron, t.frame(b - 0.22, low + 1.05, 0), (-0.06, 0.06), (-0.09, 0.09), (0.0, 0.05), (1.8, 1.5, 1.2), skip="b")
    elif callable(under):
        under(k, foot, s, tuple(sorted((x(hollow[0] + 0.08), x(hollow[1] - 0.08)))), (d1 - 0.5, d1 - 0.05), 1.7, r)
    # The gate at its foot: two posts, a lintel and bars, with a lock.
    e = 0.04
    for d in (d0 - 0.02, d1 + 0.02):
        k.beam(s.at(x(e), g - 0.3, d), s.at(x(e), g + 2.35, d), 0.15, 0.15, GREY * 0.95, up=s.out, chip=0.015)
    k.beam(s.at(x(e), g + 2.30, 0.05), s.at(x(e), g + 2.30, d1 + 0.18), 0.15, 0.17, GREY * 0.95, chip=0.012)
    # Where a leaf hangs between the posts, only what is between them and the wall stands fast.
    last = d0 - 0.06 if climb else d1
    for d in np.arange(0.12, last - 0.02, 0.135):
        k.pole(s.at(x(e), g + 0.10, d), s.at(x(e), g + 2.24, d), 0.013, (1.7, 1.45, 1.25), k.iron, n=4, thin=1.0, ends=False)
    for y in (0.35, 1.15, 2.0):
        k.beam(s.at(x(e), g + y, 0.05), s.at(x(e), g + y, last), 0.02, 0.05, (1.7, 1.45, 1.25), chip=0, m=k.iron, ends=False)
    if not climb:
        k.plain(k.iron, s.frame(x(e), g + 1.06, d1 - 0.28), (-0.05, 0.05), (0, 0.18), (-0.08, 0.08), (2.0, 1.6, 1.3))
    # The timber: two strings, the treads between them, a rail, and what carries it out of the wall.
    y_at = lambda t: top + (crown(foot, x(end)) - top) * (t - land1) / (end - land1)
    for d in (d0 + 0.03, d1 - 0.03):
        k.beam(s.at(x(land1 - 0.15), y_at(land1 - 0.15) - 0.05, d), s.at(x(end), y_at(end) - 0.05, d), 0.07, 0.30, GREY * 1.05, chip=0, cut=2.5)
    m = round((crown(foot, x(end)) - top) / 0.215)
    for i in range(m):
        t = land1 + (end - land1) * (i + 0.5) / m
        k.plain(k.oak, s.frame(x(t), y_at(t) + 0.02, 0), (-0.13, 0.13), (0, 0.045), (d0 + 0.06, d1 - 0.06), GREY * r.uniform(0.9, 1.5), skip="b", grain=0)
    posts = np.linspace(land1 - 0.05, end - 0.02, max(4, round((end - land1) / 1.7)))
    for a, b in zip(posts, posts[1:]):
        for y in (0.98, 0.52):
            rail(k, s.at(x(a), y_at(a) + y, d1 - 0.02), s.at(x(b), y_at(b) + y, d1 - 0.02), 0.06, 0.09, GREY * 1.15)
    for a in posts:
        k.beam(s.at(x(a), y_at(a) - 0.15, d1 - 0.02), s.at(x(a), y_at(a) + 1.08, d1 - 0.02), 0.09, 0.09, GREY * 1.1, up=s.out, chip=0)
    for a in posts[1:-1:2]:
        y = y_at(a) - 0.20
        k.beam(s.at(x(a), y, -0.1), s.at(x(a), y, d1 + 0.08), 0.15, 0.17, GREY * 0.95, chip=0.012)
        k.beam(s.at(x(a), y - 1.55, 0.02), s.at(x(a), y - 0.05, d1 - 0.10), 0.13, 0.14, GREY * 0.9, chip=0)
        k.block(s.frame(x(a), y - 1.75, 0), (-0.17, 0.17), (0, 0.24), (-0.05, 0.20), CUT * 0.85, 0.02, skip="b")
    # The head of it, level with the walk.
    y = crown(foot, x(end))
    k.beam(s.at(x(end + 0.55), y - 0.06, OVER - 0.1), s.at(x(end + 0.55), y - 0.06, d1), 1.15, 0.09, GREY * 1.2, chip=0)
    for a in (end + 0.05, end + 1.08):
        k.beam(s.at(x(a), y - 0.22, -0.1), s.at(x(a), y - 0.22, d1), 0.14, 0.16, GREY * 0.95, chip=0)
        k.beam(s.at(x(a), y - 1.7, 0.02), s.at(x(a), y - 0.25, d1 - 0.15), 0.12, 0.13, GREY * 0.9, chip=0)
    for y1 in (0.98, 0.52):
        rail(k, s.at(x(end), y + y1, d1 - 0.02), s.at(x(end + 1.1), y + y1, d1 - 0.02), 0.06, 0.09, GREY * 1.15)
        rail(k, s.at(x(end + 1.08), y + y1, d1 - 0.02), s.at(x(end + 1.08), y + y1, OVER + 0.05), 0.06, 0.09, GREY * 1.15)
    for d in (d1 - 0.02, OVER + 0.05):
        k.beam(s.at(x(end + 1.08), y - 0.15, d), s.at(x(end + 1.08), y + 1.08, d), 0.09, 0.09, GREY * 1.1, up=s.out, chip=0)
    if climb:
        # A rail on the other side too, for there is a gap between the timber and the wall, and one beside the steps of stone.
        for a, b in zip(posts, posts[1:]):
            rail(k, s.at(x(a), y_at(a) + 0.98, d0 + 0.02), s.at(x(b), y_at(b) + 0.98, d0 + 0.02), 0.06, 0.09, GREY * 1.15)
        for a in posts:
            k.beam(s.at(x(a), y_at(a) - 0.15, d0 + 0.02), s.at(x(a), y_at(a) + 1.08, d0 + 0.02), 0.09, 0.09, GREY * 1.1, up=s.out, chip=0)
        rail(k, s.at(x(end), y + 0.98, d0 + 0.02), s.at(x(end), y + 0.98, OVER), 0.06, 0.09, GREY * 1.15)
        step_at = lambda t: g + min(t / tread + 1, n) * rise
        low_posts = np.linspace(tread * 2.5, land1 - 0.05, 5)
        for a, b in zip(low_posts, low_posts[1:]):
            for e, high in ((0.98, 0.09), (0.52, 0.07)):
                rail(k, s.at(x(a), step_at(a) + e, d1 - 0.02), s.at(x(b), step_at(b) + e, d1 - 0.02), 0.06, high, GREY * 1.15)
        for a in low_posts[:-1]:
            k.beam(s.at(x(a), step_at(a) - 0.15, d1 - 0.02), s.at(x(a), step_at(a) + 1.08, d1 - 0.02), 0.09, 0.09, GREY * 1.1, up=s.out, chip=0)
        steps = [(i * tread, (i + 1) * tread, 0.0, d1 + 0.05, g + (i + 1) * rise, (i + 1) * rise + 0.3) for i in range(n - 1)]
        steps.append(((n - 1) * tread, land1 + 0.05, 0.0, d1 + 0.05, top, 0.5))
        steps += [(land1 + (end - land1) * i / m, land1 + (end - land1) * (i + 1) / m, d0, d1, y_at(land1 + (end - land1) * (i + 0.5) / m) + 0.065, 0.3) for i in range(m)]
        steps.append((end, end + 1.14, OVER - 0.2, d1, y - 0.015, 0.3))
        along = [e for a, b in zip(posts, posts[1:]) for e in zip(*(lambda c: (c, c[1:]))(np.linspace(a, b, 3)))]
        rails_ = [(a, b, d, y_at(a), y_at(b)) for a, b in along for d in (d1 - 0.02, d0 + 0.02)]
        rails_ += [(a, b, d1 - 0.02, step_at(a), step_at(b)) for a, b in zip(low_posts, low_posts[1:])]
        rails_ += [(end, end + 1.14, d1 - 0.02, y, y)]
        # The rail at the far end of the head, and the one that closes the gap at its near end, across it.
        across = [(end + 1.03, end + 1.13, (OVER - 0.05, d1)), (end - 0.05, end + 0.05, (OVER - 0.05, d0 + 0.07))]
        steps += [(a, b, *d, y + 1.06, 1.3) for a, b, d in across]
        # The flight of timber has nothing to the wall under it, and the landing has a rail across there.
        steps.append((land1 - 0.05, land1 + 0.05, 0.0, d0 + 0.07, top + 1.06, 1.3))
        for h in (0.98, 0.52):
            rail(k, s.at(x(land1 - 0.02), top + h, 0.02), s.at(x(land1 - 0.02), top + h, d0 + 0.02), 0.06, 0.09, GREY * 1.15)
        climbed(k, foot, s, x, steps, rails_, [(0.04, d, g) for d in (d0 - 0.02, d1 + 0.02)] + [(0.04, d, g) for d in (0.15, 0.45)])
        k.told.append(("climb", g, y, *(e for t, d in ((0.0, (d0 + d1) / 2), (land0 - tread, (d0 + d1) / 2), (land1, (d0 + d1) / 2), (end, (d0 + d1) / 2), (end + 0.57, OVER - 0.3), (0.04, d0 + 0.07)) for p in [s.at(x(t), 0, d)] for e in (float(p[0]), float(p[2])))))
    return x(end)


# A buttress of each time that the wall was mended: the old one of large stones, the one after the Great Rains of dressed
# ones, and the one after the Hammering of whatever there was.
# They are lighter than the picture of the fieldstone, which is nearly black between its stones: beside pale corners it looks like a hole.
MENDED = dict(old=(STONE * vec(1.50, 1.44, 1.34), 1.0), rains=(STONE * vec(1.85, 1.75, 1.56), 0.8), hammering=(STONE * vec(1.40, 1.27, 1.14), 1.25))


def buttress(k, foot, u, r, out=2.0, wide=2.2, high=8.4, time="old", toothed=False):
    """A great buttress in two steps, that leans a little. `u` is its middle. Returns how far out it stands at the height of a head. A
    `toothed` one has the long and the short stones of its corners far away too, for one sees it change."""
    s, (base, rough) = foot.side(), MENDED[time]
    low, g = foot.spans(s, (u - wide / 2, u + wide / 2), (0.0, out))
    stages = [(0.0, 0.52 * high, out, out * 0.86, wide / 2, wide / 2 * 0.95), (0.52 * high, high, out * 0.56, out * 0.46, wide / 2 * 0.90, wide / 2 * 0.86)]
    foot.stops(k, s, (u - wide / 2 - 0.05, u + wide / 2 + 0.05), (0.0, out + 0.08), 0.52 * high)
    foot.stops(k, s, (u - wide * 0.46, u + wide * 0.46), (0.0, out * 0.58), high + 0.6, low=-0.52 * high + 0.1)
    mason = Mason(k)
    for i, (y0, y1, d0, d1, w0, w1) in enumerate(stages):
        a, b = (low - 0.4 if i == 0 else g + y0), g + y1
        n = 1 if foot.afar else 4
        for j in range(n):
            t0, t1 = j / n, (j + 1) / n
            ya, yb = a + (b - a) * t0, a + (b - a) * t1
            da, db, wa, wb = d0 + (d1 - d0) * t0, d0 + (d1 - d0) * t1, w0 + (w1 - w0) * t0, w0 + (w1 - w0) * t1
            faces = [([(-wa, ya, da), (wa, ya, da), (wa, yb, db), (-wa, yb, db)], s.way(0, (d0 - d1) / (y1 - y0), 1), 0)]
            faces += [([(e * wa, ya, 0.0), (e * wa, ya, da), (e * wb, yb, db), (e * wb, yb, 0.0)], s.way(e, 0, 0), 2) for e in (-1, 1)]
            for ring, way, flat in faces:
                p = [s.at(u + x, y, d) for x, y, d in ring]
                # The flanks of the lower step are the darkest of it near by, with what runs down them.
                k.stone.brush, k.stone.shift = base * ((0.45 if toothed and flat == 0 else 0.86 if flat == 0 or i else 0.57) if foot.afar else 1.0), np.array((u * 0.37 % 1, i * 0.3))
                k.stone.face(p, way, [(q[flat] * rough, -q[1] * rough) for q in ring], tones=None if foot.afar else list(0.5 + 0.5 * soiled(stains(np.array(p), b + 0.4, g, 21))),
                             probes=far.probes(p, unit(way)) if foot.afar else None)
        # Its head, that throws off the rain onto the next step or away from the wall.
        deep, back = d1 + 0.07, (stages[1][2] - 0.02 if i == 0 else 0.0)
        up = (deep - back) * 1.35
        for e0, e1 in ((-w1 - 0.06, w1 + 0.06),):
            k.tint(k.cut, CUT * 0.80 * (0.85 if foot.afar else 1.0), 0.06)
            k.cut.quad(s.at(u + e0, b, deep), s.at(u + e1, b, deep), s.at(u + e1, b + up, back), s.at(u + e0, b + up, back), normal=s.way(0, 1, 1.35))
            k.cut.quad(s.at(u + e0, b - 0.16, deep), s.at(u + e1, b - 0.16, deep), s.at(u + e1, b, deep), s.at(u + e0, b, deep), normal=s.out)
            for e, way in ((e0, -1), (e1, 1)):
                k.cut.face([s.at(u + e, b - 0.16, 0), s.at(u + e, b - 0.16, deep), s.at(u + e, b, deep), s.at(u + e, b + up, back), s.at(u + e, b + up, 0)], s.along * way, [(0, 0.16), (deep, 0.16), (deep, 0), (back, -up), (0, -up)])
        if foot.afar:
            # Its light corners, by which one knows it: a band on each of the two sides of them.
            pale = CUT * (0.62 if time == "hammering" else 0.80) * (vec(1.0, 0.9, 0.8) if time == "old" else 1.0)
            k.cut.brush, k.cut.shift = pale, np.zeros(2)
            top, front = b - 0.16, s.way(0, (d0 - d1) / (y1 - y0), 1)
            # From where to where, how far in on the front and on the flank, and how light: one band, or the long and the short stones.
            courses = [(a, top, 0.46, 0.46, 1.0)]
            if toothed:
                courses = [(y, min(y + 0.47, top), *((0.62, 0.36) if m % 2 else (0.36, 0.62)), (1.0, 1.2, 0.85)[m % 3]) for m, y in enumerate(np.arange(max(a, g - 0.15), top - 0.2, 0.5))]
            for e in (-1, 1):
                for low_, high_, wide_, deep_, light in courses:
                    (wa, da), (wb, db) = ((w0 + (w1 - w0) * t, d0 + (d1 - d0) * t) for t in ((q - a) / (top - a) for q in (low_, high_)))
                    for ring, way in (([(wa, low_, da), (wa - wide_, low_, da), (wb - wide_, high_, db), (wb, high_, db)], front),
                                      ([(wa, low_, da), (wa, low_, da - deep_), (wb, high_, db - deep_), (wb, high_, db)], s.way(e, 0, 0))):
                        p = [s.at(u + e * x, y, d) + unit(way) * 0.02 for x, y, d in ring]
                        k.cut.brush = pale * light * (1.35 if toothed and way is not front else 1.0)
                        k.cut.quad(*p, normal=way, probes=far.probes(p, unit(way)))
            continue
        # Its corners, stone by stone. Those of the Hammering do not go all the way up.
        y, m = max(a, g - 0.15), 0
        while y < b - 0.2:
            h = min(r.uniform(0.30, 0.52) * rough, b - 0.16 - y)
            if h < 0.08:
                break
            t = (y + h / 2 - a) / (b - a)
            d, w = d0 + (d1 - d0) * t, w0 + (w1 - w0) * t
            for e in (-1, 1):
                if time == "hammering" and r.random() < 0.45:
                    continue
                lx, lz = (0.62, 0.36) if (m + (e > 0)) % 2 else (0.36, 0.62)
                tone = CUT * r.uniform(0.80, 1.12) * (vec(1.0, 0.9, 0.8) if time == "old" else 1.0)
                x = sorted((u + e * (w + 0.022), u + e * (w - lx)))
                k.block(s.frame(0, 0, 0), x, (y + 0.006, y + h - 0.006), (max(d - lz, 0.05), d + 0.022), tone, 0.022, skip="b")
            y, m = y + h, m + 1
    return stages[0][2]


def shore(k, foot, u, r, out=3.6, high=6.4, n=2, apart=2.6):
    """Timbers that hold up the wall till somebody mends it: `n` pairs of raking shores from a sill in the ground to a plate on the wall."""
    s, tone = foot.side(), GREY * 1.05
    for i in range(n):
        a = u + (i - (n - 1) / 2) * apart
        g = foot.under_side(s, a, out)
        y = g + high
        foot.stops(k, s, (a - 0.17, a + 0.17), (0.0, out + 0.35), 2.7)
        ends = [(out, 0.05, y - 0.25, 0.13), (out - 0.45, 0.05, g + high * 0.56, 0.13)]
        for d, y0, y1, w in ends:
            k.beam(s.at(a, g + y0, d), s.at(a, y1, 0.16), 0.27, 0.27, tone * r.uniform(0.95, 1.15), chip=0 if foot.afar else 0.022, cut=0.0 if foot.afar else 2.2, up=s.along)
        k.beam(s.at(a, g + high * 0.40, 0.10), s.at(a, y + 0.3, 0.10), 0.30, 0.14, tone, up=s.out, chip=0 if foot.afar else 0.015)
        if foot.afar:
            continue
        k.beam(s.at(a, g - 0.02, out - 0.95), s.at(a, g - 0.02, out + 0.40), 0.36, 0.18, tone * 0.85, chip=0.02)
        # What ties the two together, wedges at the foot and iron at the head.
        t = 0.45
        k.beam(s.at(a, g + high * 0.26, 0.12), s.at(a, g + high * 0.27, out * (1 - 0.27) + 0.12), 0.09, 0.20, tone * 0.95, chip=0)
        for d in (out + 0.16, out - 0.68):
            k.plain(k.oak, s.frame(a, g + 0.07, d), (-0.16, 0.16), (0, 0.13), (-0.09, 0.09), SPLIT * 0.7)
        for y1 in (y - 0.32, g + high * 0.54):
            k.plain(k.iron, s.frame(a, y1, 0.17), (-0.16, 0.16), (-0.04, 0.04), (0, 0.03), (1.8, 1.4, 1.1), skip="b")


# Over the lane.


def line(k, foot, house, post, r, high=4.3, hung="wash", tall=4.6, seed=3, tone=1.0, dye=None):
    """A line from the wall of a house, at a place on the map, over the lane to a post at (u, d). `hung` is "wash", "yarn" in hanks, "cloths",
    which are white and of one length, as bakers have them, or None. If `dye` is given, all the yarn has come out of that vat. The line begins
    `high` over the ground at the house, and at least 3.4 m has to be free over a lane with carts, 2.6 m over others."""
    a = foot.at(*house, high)
    b = foot.p(*post, tall)
    s, long = foot.plane(*on_map(foot, a, b))
    sag = min(0.045 * long, 0.42)
    foot.stops(k, foot.side(*post), (-0.17, 0.17), (-0.17, 0.17), tall)
    k.pole(b - UP * (tall + 0.4), b + UP * 0.12, 0.085, GREY * 1.1, n=4 if foot.afar else 7, thin=0.75)
    at = lambda t: a + (b - a) * t - UP * sag * 4 * t * (1 - t)
    rng = np.random.default_rng(seed)
    n = max(2, int(long / 1.25))
    if not foot.afar:
        k.rope([at(t) for t in np.linspace(0, 1, 9)], 0.012, HEMP * 1.2, n=4)
        out = unit((a - b) * vec(1, 0, 1))
        k.beam(a + out * 0.10, a - out * 0.16, 0.06, 0.09, GREY, chip=0)
        # A stay against the pull, and a cleat that the end is made fast to.
        a_, b_ = on_map(foot, b, b - out * 1.35)
        g = min(foot.y(*a_), foot.y(*b_))
        stop(k, foot, strip(a_, b_, 0.14, 0.02), g - 0.3, g + 2.75)
        k.pole(b - UP * 1.0, foot.under(b - out * 1.25) * UP + (b - out * 1.25) * vec(1, 0, 1) - UP * 0.1, 0.045, GREY * 1.05, n=5)
        k.lashing(b - UP * 0.05, UP, 0.095, 0.12, HEMP)
        k.beam(b - UP * 3.2 + s.along * 0.09 - s.out * 0.13, b - UP * 3.2 + s.along * 0.09 + s.out * 0.13, 0.035, 0.04, GREY * 1.3, chip=0)
    if hung is None:
        return
    pieces, hues = [], (MADDER, WOAD, UNDYED, vec(0.20, 0.14, 0.04), vec(0.07, 0.085, 0.045))
    if hung == "yarn":
        # As it comes out of the vat: hank by hank, and all of one dye beside each other.
        t, last = 0.05, -1
        while t < 0.93:
            last = (last + int(rng.integers(1, len(hues)))) % len(hues)
            hue = hues[last] if dye is None else dye
            m, step = int(rng.integers(3, 7)), rng.uniform(0.35, 0.45) / long
            m = min(m, int((0.97 - t) / step))
            # From far away too: it is by their colours that one knows them.
            pieces += [(t + (i + 0.5) * step, rng.uniform(0.20, 0.26), rng.uniform(0.72, 0.92), hue * rng.uniform(0.85, 1.15) * tone) for i in range(m)]
            t += max(m, 1) * step + rng.uniform(0.2, 0.7) / long
    for i in range(0 if hung == "yarn" else n):
        t = (i + 0.5) / n + rng.uniform(-0.12, 0.12) / n
        wide, down, dye = rng.uniform(0.55, 1.15), rng.uniform(0.7, 1.25), DYES[int(rng.integers(len(DYES)))] * rng.uniform(0.9, 1.1) * tone
        if hung == "cloths":
            t, wide, down, dye = (i + 0.5) / n, 0.82, 0.95, UNDYED * vec(1.42, 1.45, 1.50) * tone
        elif rng.random() < 0.18:
            continue
        pieces.append((t, wide, down, dye))
    for t, wide, down, dye in pieces:
        half = wide / 2 / long
        p, q = at(t - half), at(t + half)
        m, rows = (1, 1) if foot.afar or hung == "yarn" else (max(2, round(wide / 0.28)), 2)
        phase = rng.uniform(0, 6)
        spot = lambda x, y, way: p + (q - p) * x - UP * (down * y + 0.02) + s.out * ((0.05 * y * sin(2.4 * m * x + phase) if not foot.afar else 0.0) + 0.004 * way + 0.05 * y)
        narrow = lambda x, y: 0.5 + (x - 0.5) * (0.55 + 0.45 * y if hung == "yarn" else 1)
        for ix in range(m):
            for iy in range(rows):
                for way in (1, -1):
                    c = [(ix / m, iy / rows), ((ix + 1) / m, iy / rows), ((ix + 1) / m, (iy + 1) / rows), (ix / m, (iy + 1) / rows)]
                    k.cloth.brush, k.cloth.shift = dye / CANVAS, np.zeros(2)
                    # The picture of canvas is of coarse stuff with seams: here it is half as large, and goes to and fro between two of them.
                    weave = lambda e: (e[0] * wide * 1.8, 2.0 * (0.39, 0.82)[round(e[1] * rows) % 2])
                    for tri in (c[:3], [c[0], *c[2:]]):
                        k.cloth.face([spot(narrow(*e), e[1], way) for e in tri], s.out * way, [weave(e) for e in tri], tones=[0.90 + 0.12 * sin(2.4 * m * e[0] + phase) * (0 if foot.afar else 1) for e in tri])


# What grows there.


def soil(k, foot, s, u, d, high=0.13, tone=1.0):
    """A bed: earth that is dug up into a long low bank, along `d`."""
    wide, run = u[1] - u[0], max(1, round((d[1] - d[0]) / 2.0))
    prof = [(0.0, -0.03), (0.16, 0.75), (0.5, 1.0), (0.84, 0.75), (1.0, -0.03)] if not foot.afar else [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]
    ds = np.linspace(*d, run + 1)
    for i, (a, b) in enumerate(zip(ds, ds[1:])):
        for (x0, y0), (x1, y1) in zip(prof, prof[1:]):
            q = [s.at(u[0] + wide * x, foot.under_side(s, u[0] + wide * x, e) + high * y, e) for x, y, e in ((x0, y0, a), (x1, y1, a), (x1, y1, b), (x0, y0, b))]
            way = np.cross(q[1] - q[0], q[3] - q[0])
            k.dark.brush, k.dark.shift = SOIL * tone / far.DARK * (1.0 if foot.afar else k.r.uniform(0.85, 1.12)), np.zeros(2)
            k.dark.face(q, way if way[1] > 0 else -way, [(0, 0)] * 4)
    if not foot.afar:
        for e, way in ((d[0], -1), (d[1], 1)):
            ring = [s.at(u[0] + wide * x, foot.under_side(s, u[0] + wide * x, e) + high * y, e) for x, y in prof]
            k.dark.face(ring, s.out * way, [(0, 0)] * len(ring))


def green(k, p, out, wide, long, tone, lift=0.6):
    """One leaf, seen from both sides (the plaster of the city is)."""
    side = unit(np.cross(out, UP)) * wide / 2
    tip = p + out * long + UP * long * lift
    mid = p + out * long * 0.55 + UP * long * (lift * 0.8 + 0.05)
    k.plaster.brush, k.plaster.shift = tone / PLASTER, np.zeros(2)
    k.plaster.face([p, mid - side, tip, mid + side], unit(UP + out * 0.35), [(0, 0), (0.05, 0.1), (0, 0.2), (0.05, 0.1)], tones=[0.6, 1.0, 1.1, 1.0], probes=[p + UP * 0.4 + out * 0.1] * 4)


def crop(k, foot, s, u, d, what, r):
    """Plants in a bed, along `d`."""
    mid, high = (u[0] + u[1]) / 2, 0.12
    ground = lambda a, b: s.at(a, foot.under_side(s, a, b) + high, b)
    if foot.afar and what == "beans":
        # The pale poles with the one that lies over them, and the green that has climbed half of the way.
        places = np.arange(d[0] + 0.35, d[1] - 0.2, 0.93)
        bars = [((b - 0.03, 0.0), (b + 0.03, 0.0), (b + 0.03, 1.90), (b - 0.03, 1.90)) for b in places] + [((places[0] - 0.2, 1.72), (places[-1] + 0.2, 1.72), (places[-1] + 0.2, 1.79), (places[0] - 0.2, 1.79))]
        for way in (1, -1):
            for ring, m, tone in [(q, k.oak, BRUSH * 2.0) for q in bars] + [(((d[0] + 0.1, 0.0), (d[1] - 0.1, 0.0), (d[1] - 0.1, 0.85), (d[0] + 0.1, 0.85)), k.plaster, BEAN * 0.60 / PLASTER)]:
                m.brush, m.shift = tone, np.zeros(2)
                p = [ground(mid, b) + UP * y + s.along * way * 0.02 for b, y in ring]
                m.quad(*p, normal=s.along * way, probes=[q + s.along * way * 0.3 for q in p])
        return
    if foot.afar:
        tone, tall = dict(cabbage=(CABBAGE, 0.32), leek=(LEEK, 0.50), kale=(CABBAGE * 0.7, 0.62), fallow=(GRASS, 0.15)).get(what, (GRASS, 0.2))
        for way in (1, -1):
            t = Side(s.at(mid, 0, 0), s.out, s.along * way)
            g = [foot.under_side(s, mid, e) for e in d]
            k.plaster.brush, k.plaster.shift = tone * 0.85 / PLASTER, np.zeros(2)
            p = [t.at(d[0], g[0] + 0.05, 0.02), t.at(d[1], g[1] + 0.05, 0.02), t.at(d[1], g[1] + high + tall, 0.02), t.at(d[0], g[0] + high + tall, 0.02)]
            k.plaster.quad(*p, normal=t.out, probes=far.probes(p, t.out))
        return
    if what in ("cabbage", "kale"):
        tall = 0.0 if what == "cabbage" else 0.42
        for b in np.arange(d[0] + 0.3, d[1] - 0.2, 0.52 if what == "cabbage" else 0.60):
            if r.random() < 0.08:
                continue
            p, size, turn = ground(mid + r.uniform(-0.05, 0.05), b), r.uniform(0.8, 1.15), r.uniform(0, 6)
            if tall:
                k.pole(p - UP * 0.05, p + UP * tall * size, 0.02, vec(0.13, 0.12, 0.075) / PLASTER, k.plaster, n=4, ends=False)
            tone = CABBAGE * (vec(1, 1, 1) if tall == 0 else vec(0.76, 0.82, 0.68)) * r.uniform(0.85, 1.2)
            for i in range(7 if tall == 0 else 9):
                w = turn + i * 2.4
                out = vec(cos(w), 0, sin(w))
                green(k, p + UP * (tall * size * (0.55 + 0.05 * i) if tall else 0.02 + 0.012 * i), out, 0.21 * size, (0.26 - 0.012 * i) * size * (1.25 if tall else 1), tone * (0.8 + 0.06 * i), 0.25 + 0.12 * i if not tall else r.uniform(-0.2, 0.7))
    elif what == "leek":
        for b in np.arange(d[0] + 0.2, d[1] - 0.1, 0.30):
            for a in (mid - 0.15, mid + 0.15):
                p, turn = ground(a, b + r.uniform(-0.03, 0.03)), r.uniform(0, 6)
                # The pale shaft, one face that is seen from both sides, and three leaves.
                e = vec(cos(turn + 0.8), 0, sin(turn + 0.8)) * 0.018
                k.plaster.brush, k.plaster.shift = vec(0.32, 0.33, 0.24) / PLASTER, np.zeros(2)
                k.plaster.face([p - e, p + e, p + e + UP * 0.17, p - e + UP * 0.17], unit(UP * 0.8 + np.cross(e, UP) / 0.018), [(0, 0), (0.04, 0), (0.04, -0.17), (0, -0.17)], tones=[0.7, 0.7, 1.0, 1.0], probes=[p + UP * 0.4] * 4)
                for i in range(3):
                    w = turn + i * 2 * pi / 3
                    green(k, p + UP * 0.14, vec(cos(w), 0, sin(w)), 0.045, r.uniform(0.19, 0.29), LEEK * r.uniform(0.8, 1.25), 1.5)
    elif what == "beans":
        # Poles that lean together over the bed, tied to a ridge.
        places = np.arange(d[0] + 0.35, d[1] - 0.2, 0.62)
        top = lambda b: ground(mid, b) + UP * 1.75
        foot.stops(k, s, (mid - 0.40, mid + 0.40), (places[0] - 0.25, places[-1] + 0.25), 2.2)
        k.pole(top(places[0]) - s.out * 0.2, top(places[-1]) + s.out * 0.2, 0.018, BRUSH * 2.6, n=5)
        for b in places:
            for way in (-1, 1):
                p, q = ground(mid + way * 0.33, b), top(b) + UP * r.uniform(0.05, 0.22) - s.along * way * 0.05
                k.pole(p, q, 0.015, BRUSH * 2.4, n=3, ends=False)
                for t in np.arange(0.08, 0.98, 0.15):
                    w = r.uniform(0, 2 * pi)
                    green(k, p + (q - p) * t, vec(cos(w), 0, sin(w)), r.uniform(0.14, 0.20), r.uniform(0.15, 0.22), BEAN * r.uniform(0.7, 1.35), r.uniform(-0.8, 0.4))
    elif what == "fallow":
        for _ in range(int((d[1] - d[0]) * 4)):
            # It has the height of the bed to get through as well.
            tuft(k, foot, *on_map(foot, s.at(r.uniform(*u), 0, r.uniform(*d)))[0], r.uniform(0.10, 0.32) + high, r, blades=5)


def beds(k, foot, u, d, crops, r, wide=0.95, path=0.42, tone=1.0):
    """A garden of beds at right angles to the wall, from `u[0]` on, one for each of `crops`, with a trodden path between them. Nothing in
    it stops a body: the fence round it does. Returns where the next would begin."""
    s, a = foot.side(), u
    for what in crops:
        if what is not None:
            soil(k, foot, s, (a, a + wide), d, tone=tone)
            if what != "bare":
                crop(k, foot, s, (a, a + wide), d, what, r)
        a += wide + path
    return a


def weeds(k, foot, u, d, n, r, tall=(0.10, 0.36)):
    """Grass by the foot of a wall or a fence."""
    if not foot.afar:
        for _ in range(n):
            tuft(k, foot, *foot.xz(r.uniform(*u), r.uniform(*d)), r.uniform(*tall), r, blades=7)
