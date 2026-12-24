"""The long roofs before the cloth halls: posts on their stones, tie beams, king posts and rafters that
one sees from below, tiles over them, and flags under them.
"""
import numpy as np

from tools import BOARD, GREYED, HEMP, IRON, OAK, STONE
from kit import UP, unit, vec

POST, OUTER = OAK * 0.92, GREYED * 0.90
OLD, MENDED = OAK * 0.74, vec(0.95, 0.76, 0.56)
FLAG = vec(1.95, 1.80, 1.60)


def post(k, h, s, d, top, wide=0.33, base=POST, pad=0.31, high=0.26, solid=True):
    """A post on its stone. The stone goes with the street, and the head with the house."""
    g = h.g
    with k.on(s, d):
        k.block(g, (d - pad, d + pad), (-0.55, high - 0.10), (s - pad, s + pad), STONE * 0.52, 0.035, worn=0.4)
        k.block(g, (d - pad + 0.06, d + pad - 0.06), (high - 0.10, high), (s - pad + 0.06, s + pad - 0.06), STONE * 0.56, 0.03, worn=0.4)
    with k.between(s, d, top):
        k.beam(g.at(d, high - 0.02, s), g.at(d, top, s), wide, wide, base, up=g.z, chip=0.035, cut=0.9, spread=0.10)
        # The head is broader, for it bears two timbers.
        k.beam(g.at(d, top - 0.62, s), g.at(d, top, s), wide + 0.07, wide + 0.05, base, up=g.z, chip=0.05, spread=0.05)
        if solid:
            k.solid(g, (d - 0.2, d + 0.2), (s - 0.2, s + 0.2), (-0.5, top))


def floor(k, h, s, d, step=0.8, tone=FLAG):
    """Flags from one end to the other, on the ground as it lies."""
    m, g = k.flags, h.g
    m.shift, m.brush = np.zeros(2), tone
    ss, dd = (np.linspace(a, b, max(2, round((b - a) / step)) + 1) for a, b in (s, d))
    with k.draped():
        for a, b in zip(ss, ss[1:]):
            for c, e in zip(dd, dd[1:]):
                q = [(c, a), (e, a), (e, b), (c, b)]
                m.face([g.at(x, 0.03, z) for x, z in q], UP, [(x, z) for x, z in q])


def kerb(k, h, s, d, wide=0.34, gaps=()):
    """Long stones along the edge of the flags, trodden round."""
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
    at = d[0]
    while at < d[1] - 0.2:
        long = min(k.r.uniform(0.7, 1.25), d[1] - at)
        with k.on(s, at + long / 2):
            k.block(h.g, (at + 0.008, at + long - 0.008), (-0.35, 0.040 + k.r.uniform(-0.006, 0.006)), (s - wide / 2, s + wide / 2), STONE * 0.50, 0.022, worn=0.3, skip="d")
        at += long


class Roof:
    """A gallery with an open roof, from `a` to `b` along the hall and from `d0` out to `d1`."""

    def __init__(self, k, h, a, b, d0, d1, tie, bays, pitch=0.93):
        self.k, self.h, self.g = k, h, h.g
        self.a, self.b, self.d0, self.d1, self.tie = a, b, d0, d1, tie
        self.mid, self.half = (d0 + d1) / 2, (d1 - d0) / 2
        self.foot = tie + 0.30
        self.ridge = self.foot + self.half * pitch
        self.pitch = pitch
        self.ss = np.linspace(a + 0.25, b - 0.25, bays + 1)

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
            mended = n in stout
            wood = MENDED if mended else POST * rnd.uniform(0.88, 1.12)
            out = outer(s)
            post(k, h, s, out, tie - 0.32, 0.36 if mended else rnd.uniform(0.30, 0.35), wood if mended else OUTER * rnd.uniform(0.85, 1.1))
            if inner:
                post(k, h, s, d0 + 0.22, tie - 0.32, 0.27, POST * 0.85, pad=0.24, high=0.18, solid=False)
            # The tie grew with a little bend upwards.
            up = rnd.uniform(0.03, 0.10)
            y = tie - 0.02
            ends = [(d0 + 0.02, y), (d0 + self.half * 0.7, y + up), (d1 - self.half * 0.7, y + up), (d1 + 0.12, y - 0.04)]
            wide, high = (0.34, 0.40) if mended else (0.28, rnd.uniform(0.32, 0.38))
            k.bent([g.at(x, v, s) for x, v in ends], wide, high, wood * 0.96, chip=0.035)
            self.truss(s, wood * 0.92, y + up + high / 2, mended)
            # Crooked braces from the post to the tie and to the plate.
            k.strut(g.at(out - 0.10, tie - 1.50, s), g.at(out - 1.42, tie - 0.12, s), 0.17, 0.25, wood, bow=0.20, ends=(False, False))
            k.strut(g.at(d0 + 0.30, tie - 1.20, s), g.at(d0 + 1.25, tie - 0.12, s), 0.15, 0.20, wood * 0.9, bow=0.15, ends=(False, False), chip=0)
            for way in (-1, 1):
                if self.ss[0] - 0.1 < s + way < self.ss[-1] + 0.1:
                    k.strut(g.at(out, tie - 1.58, s + way * 0.10), g.at(out, tie - 0.40, s + way * 1.30), 0.18, 0.25, OUTER * rnd.uniform(0.85, 1.1), bow=0.20, ends=(False, False))
        # The plates lie on the heads of the posts, and the ties on them.
        a, b = self.a - 0.25, self.b + 0.25
        spots = [a, *self.ss[1:-1], b]
        for s0, s1 in zip(spots, spots[1:]):
            wood = POST * rnd.uniform(0.85, 1.1)
            k.beam(g.at(outer(s0), tie - 0.33, s0), g.at(outer(s1), tie - 0.33, s1), 0.30, 0.30, wood, chip=0.03, cut=1.2)
            k.beam(g.at(d0 + 0.2, tie - 0.33, s0), g.at(d0 + 0.2, tie - 0.33, s1), 0.24, 0.26, wood * 0.85, chip=0.02, cut=1.6)
            # Another lies out by the ends of the ties, under the rafters.
            low = self.under(d1 + 0.22) - 0.27
            k.beam(g.at(d1 + 0.22, low, s0), g.at(d1 + 0.22, low, s1), 0.18, 0.18, wood, chip=0.02, cut=1.6)
        self.rafters()

    def truss(self, s, wood, y, mended=False):
        """The king post, the principals and what holds them."""
        k, g, mid, half = self.k, self.g, self.mid, self.half
        top = self.ridge - 0.26
        k.beam(g.at(mid, y - 0.05, s), g.at(mid, top, s), 0.24, 0.22, wood, up=g.z, chip=0.025, cut=1.1)
        for side in (-1, 1):
            low = (mid + side * (half - 0.05), self.foot - 0.12)
            k.beam(g.at(low[0], low[1], s), g.at(mid + side * 0.05, top + 0.02, s), 0.20, 0.24, wood, chip=0.02, cut=1.3)
            # A strut from the foot of the king post, and a long crooked brace over the tie.
            k.beam(g.at(mid + side * 0.09, y + 0.22, s), g.at(mid + side * half * 0.50, self.under(half * 0.50 + mid) - 0.30, s), 0.15, 0.17, wood, chip=0.015)
            if mended:
                k.beam(g.at(mid + side * (half - 0.45), y - 0.02, s + 0.02), g.at(mid + side * half * 0.36, self.under(mid + half * 0.36) - 0.30, s + 0.02), 0.17, 0.2, MENDED, chip=0.015)

    def rafters(self, step=0.58):
        k, g, mid = self.k, self.g, self.mid
        a, b = self.a - 0.3, self.b + 0.3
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
                k.beam(g.at(d, self.under(d) - 0.10, s), g.at(mid + side * 0.03, self.ridge - 0.10, s), 0.10, 0.13, tone, chip=0, ends=side > 0)

    def tiles(self, parts, light=None, verge=0.45, boards=0.30):
        """The tiles, in `parts` of (from, to, tint): no two bays were mended with the same. Between the
        two ends of `light` the ridge is open, with louvres under a little roof of its own."""
        k, g, mid = self.k, self.g, self.mid
        a, b = self.a - verge, self.b + verge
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
                    k.slope(g, eave, (mid + side * back, self.ridge - back * self.pitch + up), (s0, s1), tint, sag=0.03, boards=boards, thick=0.07, step=1.15)
        if light:
            self.louvre(*light)
            for s0, s1 in ((a, light[0]), (light[1], b)):
                k.ridge(g, mid, self.ridge + 0.05, (s0, s1), sag=0.02)
        else:
            k.ridge(g, mid, self.ridge + 0.05, (a, b), sag=0.03)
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
            k.slats(f, -long, long, low + 0.10, low + 0.66, step=0.17, lean=0.09, base=OAK * 0.7, wide=0.13)
            for x in np.linspace(-long + 0.06, long - 0.06, max(2, round((s1 - s0) / 1.6)) + 1):
                k.beam(f.at(x, low - 0.05, -0.02), f.at(x, low + 0.78, -0.02), 0.09, 0.09, OAK * 0.7, up=f.z, chip=0)
            k.slope(g, (mid + side * (half + 0.24), low + 0.60), (mid, low + 0.60 + (half + 0.24) * 0.8), (s0 - 0.25, s1 + 0.25), vec(0.9, 0.86, 0.8), sag=0.0, boards=0.3, thick=0.05)
        k.ridge(g, mid, low + 0.62 + (half + 0.24) * 0.8, (s0 - 0.25, s1 + 0.25), sag=0.0)

    def gable(self, s, way, slats=True, verge=0.45):
        """The open end of the roof: boards on the slope, and louvres high up."""
        k, g, mid = self.k, self.g, self.mid
        edge = s + way * verge
        for side, far in ((1, self.half + 0.85), (-1, self.half)):
            low = g.at(mid + side * far, self.ridge - far * self.pitch - 0.12, edge)
            head = g.at(mid, self.ridge - 0.12, edge)
            mean = (low + head) / 2 - UP * 0.03
            for p, q in ((low, mean), (mean, head)):
                k.beam(p, q, 0.055, 0.25, OAK * 0.95, chip=0.008)
        if slats:
            f = g.on(mid, 0, s + way * 0.12, turn=0 if way > 0 else 180)
            top = lambda x: self.ridge - 0.16 - abs(x) * self.pitch
            k.slats(f, -self.half, self.half, self.ridge - self.half * self.pitch * 0.56, self.ridge - 0.2, top, step=0.21, lean=0.10 , base=OAK * 0.75, wide=0.16)

    def solids(self):
        """Nobody flies through the roof."""
        k, g = self.k, self.g
        k.solid(g, (self.d0, self.d1 + 0.5), (self.a - 0.3, self.b + 0.3), (self.tie + 0.2, self.foot + 0.9))
        k.solid(g, (self.mid - self.half * 0.62, self.mid + self.half * 0.62), (self.a - 0.3, self.b + 0.3), (self.foot + 0.9, self.ridge - 0.5))


def tackle(k, h, s, d, top, low, r=0.10):
    """A block and a hook on a rope, for what is lifted in over the kerb."""
    g = h.g.on(d, top, s, turn=float(k.r.uniform(0, 180)))
    k.rope([g.at(0, 0, 0), g.at(0, low - top + 0.25, 0)], 0.016, HEMP)
    k.pulley(g.on(0, low - top + 0.16, 0), r, BOARD * 0.7)
    k.rope([g.at(r * 0.8, low - top, 0), g.at(r * 0.8, low - top - 0.55, 0)], 0.012, HEMP)
    k.pole(g.at(r * 0.8, low - top - 0.55, 0), g.at(r * 0.8, low - top - 0.70, 0), 0.016, IRON, k.iron, 5, 1.0)
    k.pole(g.at(r * 0.8, low - top - 0.70, 0), g.at(r * 0.8 + 0.07, low - top - 0.74, 0), 0.014, IRON, k.iron, 5, 1.0)
    k.pole(g.at(r * 0.8 + 0.07, low - top - 0.74, 0), g.at(r * 0.8 + 0.10, low - top - 0.66, 0), 0.011, IRON, k.iron, 5, 0.6)
