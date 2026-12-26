"""The long roofs before the cloth halls: posts on their stones, tie beams, king posts and rafters that
one sees from below, tiles over them, and flags under them.
"""
import numpy as np

from tools import BOARD, GREYED, HEMP, IRON, OAK, STONE
from kit import UP, unit, vec

POST, OUTER = OAK, GREYED * 0.92
OLD, MENDED = OAK * 0.72, OAK * 1.55
# Metres in the picture of the floor, along the hall and from the wall out to the kerb.
FLAGS = (8.0, 7.8)


def edge(k, h, a, b, out, wide=0.30):
    """The kerb of the plain form, from `a` to `b` in (s, d): its top and its outer side. `out` is the way
    that it looks, in the same."""
    g, (s0, d0), (s1, d1), (ox, oz) = h.g, a, b, out
    n = max(1, round(np.hypot(s1 - s0, d1 - d0) / 3.0))
    with k.draped():
        k.tint(k.curb, STONE * 0.50, 0.04)
        for t, u in zip(np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1)[1:]):
            p, q = [(s0 + (s1 - s0) * v, d0 + (d1 - d0) * v) for v in (t, u)]
            spot = lambda c, y, far: g.at(c[1] + oz * far, y, c[0] + ox * far)
            k.curb.quad(spot(p, 0.0, -wide / 2), spot(q, 0.0, -wide / 2), spot(q, 0.0, wide / 2), spot(p, 0.0, wide / 2), normal=UP)
            k.curb.quad(spot(p, -0.35, wide / 2), spot(q, -0.35, wide / 2), spot(q, 0.0, wide / 2), spot(p, 0.0, wide / 2), normal=g.way(oz, 0, ox))


def post(k, h, s, d, top, wide=0.33, base=POST, pad=0.31, high=0.26, solid=True):
    """A post on its stone. The stone goes with the street, and the head with the house."""
    g = h.g
    with k.on(s, d):
        k.block(g, (d - pad, d + pad), (-0.55, high - 0.10), (s - pad, s + pad), STONE * 0.52, 0.035, worn=0.4, skip="d")
        k.block(g, (d - pad + 0.06, d + pad - 0.06), (high - 0.10, high), (s - pad + 0.06, s + pad - 0.06), STONE * 0.56, 0.03, worn=0.4, skip="d")
        if k.plain_too:
            k.plain(k.curb, g, (d - pad + 0.05, d + pad - 0.05), (-0.5, high - 0.04), (s - pad + 0.05, s + pad - 0.05), STONE * 0.54, skip="d")
    with k.between(s, d, top):
        # It swells towards the head, for that bears two timbers.
        size = lambda y: wide * (1 + 0.24 * min(1, max(0, (y - top + 0.75) / 0.60)) ** 1.6)
        heights = [high - 0.02, 1.4, top - 0.75, top - 0.35, top] if solid else [high - 0.02, top]
        k.swelling([g.at(d, y, s) for y in heights], [size(y) for y in heights], base, g.z)
        if solid:
            k.solid(g, (d - 0.2, d + 0.2), (s - 0.2, s + 0.2), (-0.5, top))


# How much further the flags go in under the kerb.
LAP = 0.04


def floor(k, h, s, d, step=1.4, tone=1.0, kerb_at=None):
    """Flags from one end to the other, on the ground as it lies. `d[1]` is at the kerb, unless it is told that
    the picture has it elsewhere. They go on under the kerb, and have a side all round: the street may lie lower,
    and nobody shall look in under them."""
    m, g = k.flags, h.g
    out = d[1] if kerb_at is None else kerb_at
    m.shift, m.brush = np.zeros(2), np.ones(3) * tone
    ss, dd = (np.linspace(a, b, max(2, round((b - a) / step)) + 1) for a, b in (s, (d[0], d[1] + LAP)))
    with k.draped():
        for a, b in zip(ss, ss[1:]):
            for c, e in zip(dd, dd[1:]):
                q = [(c, a), (e, a), (e, b), (c, b)]
                m.face([g.at(x, 0.03, z) for x, z in q], UP, [(z / FLAGS[0] + 0.21 * h.n, 1 + (x - out) / FLAGS[1]) for x, z in q])
        sides = [((dd[-1], a), (dd[-1], b), g.x) for a, b in zip(ss, ss[1:])]
        sides += [((dd[0], a), (dd[0], b), -g.x) for a, b in zip(ss, ss[1:]) if a < 0 or b > h.L]
        sides += [((c, at), (e, at), way) for at, way in ((ss[0], -g.z), (ss[-1], g.z)) for c, e in zip(dd, dd[1:])]
        for p, q, way in sides:
            long = np.hypot(q[0] - p[0], q[1] - p[1])
            m.face([g.at(p[0], 0.03, p[1]), g.at(q[0], 0.03, q[1]), g.at(q[0], -0.35, q[1]), g.at(p[0], -0.35, p[1])], way,
                   [(0.1, 0.1), (0.1 + long / FLAGS[0], 0.1), (0.1 + long / FLAGS[0], 0.1 + 0.38 / FLAGS[1]), (0.1, 0.1 + 0.38 / FLAGS[1])])
        # Stone under them within the old wall, for the streets of the city that climbs end there.
        ss, dd = [np.linspace(a, b, int(np.ceil((b - a) / 1.0)) + 1) for a, b in ((max(s[0], 0.0), min(s[1], h.L)), (d[0], min(d[1], 0.0)))]
        for a, b in zip(ss, ss[1:]):
            for c, e in zip(dd, dd[1:]):
                k.solid(g, (c, e), (a, b), (-1.0, 0.0))


def kerb(k, h, s, d, wide=0.34, gaps=()):
    """Long stones along the edge of the flags, trodden round."""
    edge(k, h, (s[0], d), (s[1], d), (0, 1))
    at = s[0]
    while at < s[1] - 0.2:
        long = min(k.r.uniform(0.7, 1.25), s[1] - at)
        mid = at + long / 2
        if not any(a < mid < b for a, b in gaps):
            with k.on(mid, d):
                k.block(h.g, (d - wide / 2, d + wide / 2), (-0.35, 0.040 + k.r.uniform(-0.006, 0.006)), (at + 0.008, at + long - 0.008), STONE * 0.50, 0.022, worn=0.3, skip="d")
        at += long


def sill(k, h, s, d, wide=0.34):
    """The same across an open end."""
    edge(k, h, (s, d[0]), (s, d[1]), (1 if s > h.L / 2 else -1, 0))
    at = d[0]
    while at < d[1] - 0.2:
        long = min(k.r.uniform(0.7, 1.25), d[1] - at)
        with k.on(s, at + long / 2):
            k.block(h.g, (at + 0.008, at + long - 0.008), (-0.35, 0.040 + k.r.uniform(-0.006, 0.006)), (s - wide / 2, s + wide / 2), STONE * 0.50, 0.022, worn=0.3, skip="d")
        at += long


def quoin(k, h, s, d, wide=0.36):
    """The stone where two kerbs meet."""
    with k.on(s, d):
        k.block(h.g, (d - wide / 2, d + wide / 2), (-0.35, 0.052), (s - wide / 2, s + wide / 2), STONE * 0.52, 0.028, worn=0.5, skip="d")


class Roof:
    """A gallery with an open roof, from `a` to `b` along the hall and from `d0` out to `d1`."""

    def __init__(self, k, h, a, b, d0, d1, tie, bays, pitch=0.93, spots=None):
        self.k, self.h, self.g = k, h, h.g
        self.a, self.b, self.d0, self.d1, self.tie = a, b, d0, d1, tie
        self.mid, self.half = (d0 + d1) / 2, (d1 - d0) / 2
        self.foot = tie + 0.30
        self.ridge = self.foot + self.half * pitch
        self.pitch = pitch
        # Where one roof goes on from another, the last truss of the first bears both.
        self.ss = np.linspace(a + 0.25, b - 0.25, bays + 1) if spots is None else np.array(spots, float)
        self.shared = spots is not None and a > spots[0] - 0.2

    def under(self, d):
        """The height of the rafters over a place."""
        return self.ridge - abs(d - self.mid) * self.pitch

    def frame(self, outer=None, inner=True, stout=()):
        """The posts, the ties and everything between them."""
        k, g, h = self.k, self.g, self.h
        d0, d1, tie = self.d0, self.d1, self.tie
        outer = outer or (lambda s: d1 - 0.2)
        rnd = k.r
        for n, s in enumerate(self.ss):
            if n == 0 and self.shared:
                continue
            mended = n in stout
            wood = MENDED if mended else POST * rnd.uniform(0.88, 1.12)
            out = outer(s)
            post(k, h, s, out, tie - 0.32, 0.36 if mended else rnd.uniform(0.30, 0.35), wood if mended else OUTER * rnd.uniform(0.85, 1.1))
            if inner:
                # They stand against the wall, in the dark.
                with k.near_only():
                    post(k, h, s, d0 + 0.22, tie - 0.32, 0.27, POST * 0.85, pad=0.24, high=0.18, solid=False)
            # The tie grew with a little bend upwards.
            up = rnd.uniform(0.03, 0.10)
            y = tie - 0.02
            ends = [(d0 + 0.02, y), (d0 + self.half * 0.7, y + up), (d1 - self.half * 0.7, y + up), (d1 + 0.12, y - 0.04)]
            wide, high = (0.34, 0.40) if mended else (0.28, rnd.uniform(0.32, 0.38))
            k.bent([g.at(x, v, s) for x, v in ends], wide, high, wood * 0.96, chip=0.035, cuts=2)
            self.truss(s, wood * 0.92, y + up + high / 2, mended)
            # Crooked braces from the post to the tie and to the plate.
            k.strut(g.at(out - 0.06, tie - 1.62, s), g.at(out - 1.52, tie + 0.02, s), 0.18, 0.26, wood, bow=0.13, ends=(False, False), parts=4)
            k.strut(g.at(d0 + 0.24, tie - 1.32, s), g.at(d0 + 1.36, tie + 0.02, s), 0.15, 0.20, wood * 0.9, bow=0.10, ends=(False, False), chip=0, parts=3)
            for way in (-1, 1):
                if self.ss[0] - 0.1 < s + way < self.ss[-1] + 0.1:
                    k.strut(g.at(out, tie - 1.72, s + way * 0.04), g.at(out, tie - 0.30, s + way * 1.42), 0.18, 0.26, OUTER * rnd.uniform(0.80, 1.05), bow=0.12, ends=(False, False), parts=4)
        # The plates lie on the heads of the posts, and the ties on them.
        a, b = self.a - (0.0 if self.shared else 0.25), self.b + 0.20
        spots = [a, *self.ss[1:-1], b]
        for s0, s1 in zip(spots, spots[1:]):
            wood = POST * rnd.uniform(0.85, 1.1)
            k.beam(g.at(outer(s0), tie - 0.33, s0), g.at(outer(s1), tie - 0.33, s1), 0.30, 0.30, wood, chip=0.03, cut=1.2)
            with k.near_only():
                k.beam(g.at(d0 + 0.2, tie - 0.33, s0), g.at(d0 + 0.2, tie - 0.33, s1), 0.24, 0.26, wood * 0.85, chip=0.02, cut=1.6)
            # Another lies out by the ends of the ties, under the rafters.
            low = self.under(d1 + 0.22) - 0.27
            k.beam(g.at(d1 + 0.22, low, s0), g.at(d1 + 0.22, low, s1), 0.18, 0.18, wood, chip=0.02, cut=1.6)
        self.rafters()

    def truss(self, s, wood, y, mended=False):
        """The king post, the principals and what holds them."""
        k, g, mid, half = self.k, self.g, self.mid, self.half
        wood = wood * 0.82
        top = self.ridge - 0.26
        k.beam(g.at(mid, y - 0.05, s), g.at(mid, top, s), 0.24, 0.22, wood, up=g.z, chip=0.025, cut=1.1)
        for side in (-1, 1):
            low = (mid + side * (half - 0.05), self.foot - 0.12)
            k.beam(g.at(low[0], low[1], s), g.at(mid + side * 0.05, top + 0.02, s), 0.20, 0.24, wood, chip=0, cut=1.3)
            # Two great crooked struts sweep out from the foot of the king post, like wings.
            end = mid + side * half * 0.66
            foot, head = np.array([mid + side * 0.06, y + 0.12]), np.array([end, self.under(end) - 0.26])
            way = head - foot
            line = [foot + way * t + np.array([-way[1], way[0]]) * side * 0.15 * 4 * t * (1 - t) for t in np.linspace(0, 1, 6)]
            k.bent([g.at(x, v, s) for x, v in line], 0.20, 0.27, wood * 0.95, up=unit(g.way(-way[1], way[0], 0)), chip=0.025, ends=(False, False), thin=0.8, cuts=2)
            if mended:
                k.beam(g.at(mid + side * (half - 0.45), y - 0.02, s + 0.02), g.at(mid + side * half * 0.36, self.under(mid + half * 0.36) - 0.30, s + 0.02), 0.17, 0.2, MENDED, chip=0.015)

    def rafters(self, step=0.58):
        k, g, mid = self.k, self.g, self.mid
        a, b = self.a - (0.0 if self.shared else 0.3), self.b + 0.15
        for side in (-1, 1):
            for t in (0.36, 0.70):
                d = mid + side * self.half * (1 - t)
                k.beam(g.at(d, self.under(d) - 0.24, a), g.at(d, self.under(d) - 0.24, b), 0.19, 0.17, OLD, up=unit(g.way(side * self.pitch, 1, 0)), chip=0.015, cut=2.0)
        k.beam(g.at(mid, self.ridge - 0.22, a), g.at(mid, self.ridge - 0.22, b), 0.16, 0.24, OLD, chip=0.015, cut=2.0)
        reach = {1: self.half + 0.78, -1: self.half - 0.06}
        for s in np.arange(a + 0.1, b, step):
            for side in (-1, 1):
                d = mid + side * reach[side]
                tone = OLD * k.r.uniform(0.75, 1.2)
                k.beam(g.at(d, self.under(d) - 0.135, s), g.at(mid + side * 0.03, self.ridge - 0.165, s), 0.10, 0.13, tone, chip=0, ends=side > 0)
        # Broad boards down the slope, black above the smoke of the lamps.
        for side in (-1, 1):
            s, far = a, self.half + (0.80 if side > 0 else 0.0)
            while s < b - 0.05:
                e = min(b, s + k.r.uniform(0.24, 0.34))
                k.tint(k.oak, OAK * 0.50, 0.24)
                q = [(mid + side * far, self.ridge - far * self.pitch - 0.062), (mid, self.ridge - 0.062)]
                k.oak.quad(g.at(*q[0], s), g.at(*q[0], e - 0.008), g.at(*q[1], e - 0.008), g.at(*q[1], s), normal=g.way(-side * self.pitch, -1, 0))
                s = e

    def tiles(self, parts, light=None, ends=(0.45, 0.45)):
        """The tiles, in `parts` of (from, to, tint): no two bays were mended with the same. Between the
        two ends of `light` the ridge is open, with louvres under a little roof of its own."""
        k, g, mid = self.k, self.g, self.mid
        a, b = self.a - ends[0], self.b + ends[1]
        up = 0.03
        for lo, hi, tint in parts:
            lo, hi = max(lo, a), min(hi, b)
            cuts = [lo, hi]
            if light:
                cuts = sorted({lo, hi, *(v for v in light if lo < v < hi)})
            for s0, s1 in zip(cuts, cuts[1:]):
                open_ = light and light[0] - 0.01 < (s0 + s1) / 2 < light[1] + 0.01
                back = 0.52 if open_ else 0.0
                for side, far in ((1, self.half + 0.85), (-1, self.half)):
                    eave = (mid + side * far, self.ridge - far * self.pitch + up)
                    # The boards under the tiles belong to the plain form. Near, broader ones lie under them.
                    with k.part("core"):
                        k.slope(g, eave, (mid + side * back, self.ridge - back * self.pitch + up), (s0, s1), tint, sag=0.0, boards=0.30, thick=0.055, step=2.3)
        if light:
            self.louvre(*light)
            for s0, s1 in ((a, light[0]), (light[1], b)):
                k.ridge(g, mid, self.ridge - 0.005, (s0, s1), sag=0.0)
        else:
            k.ridge(g, mid, self.ridge - 0.005, (a, b), sag=0.0)
        # Lead in the valley against the house.
        k.tint(k.iron, vec(2.6, 2.7, 2.8), 0.04)
        d = self.d0
        k.iron.quad(g.at(d, self.foot + 0.16, a), g.at(d + 0.34, self.foot + 0.14, a), g.at(d + 0.34, self.foot + 0.14, b), g.at(d, self.foot + 0.16, b), normal=UP)

    def louvre(self, s0, s1):
        """A raised ridge that lets the light in and the damp of the cloth out."""
        k, g, mid = self.k, self.g, self.mid
        half, low = 0.52, self.ridge - 0.52 * self.pitch
        for side in (-1, 1):
            f = g.on(mid + side * half, 0, (s0 + s1) / 2, turn=90 * side)
            # f.x runs along the ridge, and f.z out over the tiles.
            long = (s1 - s0) / 2
            k.slats(f, -long, long, low + 0.02, low + 0.66, step=0.115, lean=0.10, base=OAK * 0.8, wide=0.15)
            for x in np.linspace(-long + 0.06, long - 0.06, max(2, round((s1 - s0) / 1.6)) + 1):
                k.beam(f.at(x, low - 0.05, -0.02), f.at(x, low + 0.78, -0.02), 0.09, 0.09, OAK * 0.7, up=f.z, chip=0)
            k.tint(k.core, OAK * 0.45, 0.0)
            k.core.quad(f.at(-long, low - 0.05, -0.05), f.at(long, low - 0.05, -0.05), f.at(long, low + 0.64, -0.05), f.at(-long, low + 0.64, -0.05), normal=f.z)
            k.slope(g, (mid + side * (half + 0.24), low + 0.60), (mid, low + 0.60 + (half + 0.24) * 0.8), (s0 - 0.25, s1 + 0.25), vec(0.9, 0.86, 0.8), sag=0.0, boards=0.3, thick=0.05)
        k.ridge(g, mid, low + 0.58 + (half + 0.24) * 0.8, (s0 - 0.25, s1 + 0.25), sag=0.0)
        for s, way in ((s0, -1), (s1, 1)):
            f = g.on(mid, 0, s, turn=0 if way > 0 else 180)
            k.tint(k.oak, OAK * 0.8, 0.05)
            k.oak.face([f.at(x, y, 0.02) for x, y in ((-half, low - 0.05), (half, low - 0.05), (half, low + 0.66), (0, low + 0.60 + half * 0.8), (-half, low + 0.66))], f.z,
                       [(0, 0), (1.04, 0), (1.04, -0.7), (0.52, -1.1), (0, -0.7)])

    def gable(self, s, way, slats=True, verge=0.45, foot=0.50):
        """The open end of the roof: boards on the slope, and louvres high up, from `foot` of its height."""
        k, g, mid = self.k, self.g, self.mid
        edge = s + way * verge
        for side, far in ((1, self.half + 0.85), (-1, self.half - 0.30)):
            low = g.at(mid + side * far, self.ridge - far * self.pitch - 0.12, edge)
            head = g.at(mid, self.ridge - 0.12, edge)
            mean = (low + head) / 2 - UP * 0.03
            for p, q in ((low, mean), (mean, head)):
                k.beam(p, q, 0.055, 0.25, OAK * 0.95, chip=0.008)
        if slats:
            f = g.on(mid, 0, s + way * 0.12, turn=0 if way > 0 else 180)
            top = lambda x: self.ridge - 0.16 - abs(x) * self.pitch
            k.slats(f, -self.half, self.half, self.ridge - self.half * self.pitch * foot, self.ridge - 0.2, top, step=0.235, lean=0.10, base=OAK * 0.8, wide=0.15)

    def solids(self):
        """Nobody flies through the roof."""
        k, g = self.k, self.g
        k.solid(g, (self.d0, self.d1 + 0.5), (self.a - 0.3, self.b + 0.3), (self.tie + 0.2, self.foot + 0.9))
        k.solid(g, (self.mid - self.half * 0.62, self.mid + self.half * 0.62), (self.a - 0.3, self.b + 0.3), (self.foot + 0.9, self.ridge - 0.5))


def tackle(k, h, s, d, tie, low, load=False):
    """A beam that reaches out under the eaves, with a wheel, a rope and a hook, to lift the bales in over
    the kerb. A load hangs over the heads of those who pass."""
    g = h.g
    low = tie - 0.78 if load else low
    out = d + 0.62
    k.beam(g.at(d - 1.5, tie - 0.62, s), g.at(out + 0.16, tie - 0.58, s), 0.13, 0.16, OAK * 1.1, chip=0.012)
    f = g.on(out, tie - 0.66, s, turn=90)
    k.rope([f.at(0, 0.18, 0.085), f.at(0, 0.02, 0.0), f.at(0, 0.18, -0.085), f.at(0, 0.18, 0.085)], 0.016, HEMP)
    k.pulley(f.on(0, -0.08, 0), 0.10, BOARD * 0.6)
    k.rope([f.at(0.09, -0.24, 0), f.at(0.09, low - tie + 0.66, 0)], 0.015, HEMP)
    k.rope([f.at(-0.09, -0.24, 0), g.at(d - 0.02, 1.25, s + 0.9)], 0.013, HEMP)
    if load:
        k.bale(f.on(0.09, low - tie + 0.66 - 0.74, 0, turn=20), 0.95, 0.62, 0.58)
        for a in (-0.3, 0.3):
            k.rope([f.at(0.09, low - tie + 0.70, 0), f.at(0.09 + a, low - tie + 0.52, 0)], 0.011, HEMP)
    else:
        for p, q in (((0.09, 0.0), (0.09, -0.13)), ((0.09, -0.13), (0.15, -0.17)), ((0.15, -0.17), (0.19, -0.10))):
            base = low - tie + 0.66
            k.pole(f.at(p[0], base + p[1], 0), f.at(q[0], base + q[1], 0), 0.013, IRON, k.iron, 5, 1.0)
