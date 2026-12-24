"""Walls, offsets and arches for the Bellstand. Plain numpy, by the plan of the city: X, Y up, Z in metres.

A wall is a fine grid whose corners know the weather, so that one picture of ashlar serves a whole tower.
The timber, the ropes and the small stones come from the kit of Coswald's Yard.
"""
import sys
from math import acos, ceil, cos, hypot, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "coswald"))
import kit  # noqa: E402
from kit import UP, Batch, Frame, noise, unit, vec  # noqa: E402,F401


def arch(half, spring, rise, n=14):
    """Points of an arch from left to right. It is round where `rise` is `half` and pointed above that."""
    if rise <= half * 1.02:
        return [(-half * cos(pi * k / n), spring + rise * sin(pi * k / n)) for k in range(n + 1)]
    r = (half * half + rise * rise) / (2 * half)
    top = acos((r - half) / r)
    side = [(r - half - r * cos(top * 2 * k / n), spring + r * sin(top * 2 * k / n)) for k in range(n // 2 + 1)]
    side = [(x, y) for x, y in side]
    return [(x, y) for x, y in side] + [(-x, y) for x, y in reversed(side[:-1])]


class Mason(kit.Kit):
    TILES = dict(stone=6.4, rubble=5.0, fine=1.6, lime=3.4, oak=2.0, slate=4.6, tile=2.4, iron=1.0, glass=1.0, glow=1.0, paper=1.0, rope=0.6)

    def __init__(self, seed=12):
        super().__init__(seed)
        # Ledges that water runs from: how high, and how far down it stains.
        self.ledges = []

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, **more):
        """As in the yard, but nobody sees a broken edge from further than this."""
        super().beam(a, b, wide, high, base, up, 0 if min(a[1], b[1]) > 3.0 else chip, **more)

    # Weather.

    def weather(self, p, n, wet=1.0):
        """What years of rain and smoke did to a wall, as a tone for each of its points."""
        p, n = np.atleast_2d(p), np.atleast_2d(n)
        along = p[:, 0] * np.abs(n[:, 2]) + p[:, 2] * np.abs(n[:, 0]) + 0.37 * (p[:, 0] + p[:, 2])
        y = p[:, 1]
        broad = noise(p * vec(0.16, 0.10, 0.16), 3)
        streak = lambda wide, tall, own: noise(np.stack([along * wide, y * tall, along * 0 + own], 1), 5)
        run = streak(0.9, 0.05, 0) * 0.55 + streak(2.1, 0.07, 7) * 0.45
        # The foot is dark with what the street throws up and what comes down the wall.
        dark = 0.46 * np.clip(1 - y / 8.5, 0, 1) ** 1.1 + 0.05 * broad
        for high, far in self.ledges:
            under = np.where(y < high + 0.02, np.exp(-np.clip(high - y, 0, None) / (far * 1.7)), 0)
            dark = dark + 0.62 * under * np.clip(run * 1.9 + 0.12, 0, 1) * wet
        dark = np.clip(dark + 0.13 * np.clip(run * 1.8, 0, 1) * wet, 0, 0.74)
        tone = (1 - dark)[:, None] * np.ones(3)
        # Soot takes the yellow out of the stone, and near the ground there is a green in it.
        cold = dark[:, None] * vec(-0.03, 0.0, 0.04) + (np.clip(1 - y / 3.5, 0, 1) * np.clip(0.4 + broad, 0, 1))[:, None] * vec(-0.05, 0.01, -0.06)
        return tone * (1 + cold)

    # Surfaces.

    def grid(self, m, corner, n, count, uv, base=(1, 1, 1), wet=1.0, tone=None, bow=0.0):
        """A piece between four corners: `corner` is (0,0), (1,0), (1,1), (0,1)."""
        a, b, c, d = (np.asarray(q, float) for q in corner)
        n = unit(np.asarray(n, float))
        nu, nv = count
        s, t = np.meshgrid(np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), indexing="ij")
        s, t = s.ravel()[:, None], t.ravel()[:, None]
        mix = lambda q: (q[0] * (1 - s) + q[1] * s) * (1 - t) + (q[3] * (1 - s) + q[2] * s) * t
        p = mix((a, b, c, d))
        at = mix([np.asarray(q, float) for q in uv]) / m.tile
        way = np.repeat(n[None], len(p), 0)
        if bow:
            p = p + way * (bow * noise(p * 0.55, 21))[:, None]
        colour = np.asarray(base, float) * (self.weather(p, way, wet) if wet is not None else np.ones((len(p), 1)))
        if tone is not None:
            colour = colour * tone(p)[:, None]
        first = len(m.p)
        m.p += list(p)
        m.n += list(way)
        m.uv += list(at)
        m.c += list(colour)
        k = np.arange((nu + 1) * (nv + 1)).reshape(nu + 1, nv + 1)
        q00, q10, q11, q01 = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
        turn = np.cross(b - a, d - a) @ n + np.cross(c - b, d - b) @ n
        tri = np.concatenate([np.stack([q00, q10, q11], 1), np.stack([q00, q11, q01], 1)])
        m.i += [tuple(first + v) for v in (tri if turn > 0 else tri[:, ::-1])]

    def slab(self, m, a, b, c, d, n, base=(1, 1, 1), step=0.7, wet=1.0, tone=None, bow=0.0):
        """Any flat piece with four corners, the picture level along a-b."""
        a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
        x = unit(b - a) if np.linalg.norm(b - a) > 1e-6 else unit(c - d)
        up = np.cross(unit(np.asarray(n, float)), x)
        up = up if up[1] > 0 or abs(up[1]) < 1e-6 else -up
        shift = (a[0] + a[2]) * 0.7
        uv = [(shift + (q - a) @ x, -a[1] - (q - a) @ up) for q in (a, b, c, d)]
        wide = max(np.linalg.norm(b - a), np.linalg.norm(c - d))
        high = max(np.linalg.norm(d - a), np.linalg.norm(c - b))
        if wide < 1e-4 or high < 1e-4:
            return
        self.grid(m, (a, b, c, d), n, (max(1, ceil(wide / step)), max(1, ceil(high / step))), uv, base, wet, tone, bow)

    def wall(self, m, f, u, v, base=(1, 1, 1), holes=(), hole=None, step=0.7, wet=1.0, tone=None):
        """An upright wall in the plane z = 0 of a frame, X to the right as one looks at it. `holes` are
        square ones, as (u0, u1, v0, v1). `hole` is one with an arch: (middle, points, sill)."""
        shift = f.o @ f.x

        def piece(q):
            """Corners by (u, v), from the left below and round."""
            self.grid(m, [f.at(a, b, 0) for a, b in q], f.z,
                      (max(1, ceil((max(a for a, _ in q) - min(a for a, _ in q)) / step)), max(1, ceil((max(b for _, b in q) - min(b for _, b in q)) / step))),
                      [(shift + a, -(f.o[1] + b)) for a, b in q], base, wet, tone)

        def box(u0, u1, v0, v1):
            if u1 - u0 > 1e-4 and v1 - v0 > 1e-4:
                piece([(u0, v0), (u1, v0), (u1, v1), (u0, v1)])

        if hole:
            middle, points, sill = hole
            left, right = middle + points[0][0], middle + points[-1][0]
            box(u[0], left, *v)
            box(right, u[1], *v)
            box(left, right, v[0], sill)
            for (x0, y0), (x1, y1) in zip(points, points[1:]):
                piece([(middle + x0, y0), (middle + x1, y1), (middle + x1, v[1]), (middle + x0, v[1])])
            return
        us = sorted({u[0], u[1], *(min(max(x, u[0]), u[1]) for h in holes for x in h[:2])})
        for u0, u1 in zip(us, us[1:]):
            mid = (u0 + u1) / 2
            cuts = sorted((h[2], h[3]) for h in holes if h[0] < mid < h[1])
            low = v[0]
            for c0, c1 in cuts:
                box(u0, u1, low, c0)
                low = c1
            box(u0, u1, low, v[1])

    def reveal(self, m, f, middle, points, sill, deep, base=(1, 1, 1), slope=0.0, floor=True):
        """The sides, the arch and the sill of an opening, back into the wall. The sill can fall outward."""
        left, right = points[0], points[-1]
        ring = [(left[0], sill), *points, (right[0], sill)]
        for (x0, y0), (x1, y1) in zip(ring, ring[1:]):
            way = f.way(y1 - y0, -(x1 - x0), 0)
            q = [f.at(middle + x0, y0, 0), f.at(middle + x1, y1, 0), f.at(middle + x1, y1, -deep), f.at(middle + x0, y0, -deep)]
            if hypot(x1 - x0, y1 - y0) < 1e-4:
                continue
            run = max(1, ceil(hypot(x1 - x0, y1 - y0) / 0.9))
            uv = [(0, -y0), (0, -y1), (deep, -y1), (deep, -y0)]
            if abs(x1 - x0) > abs(y1 - y0):
                uv = [(x0, 0), (x1, 0), (x1, deep), (x0, deep)]
            self.grid(m, q, way, (run, max(1, ceil(deep / 0.7))), uv, base, 0.4)
        if floor:
            self.slab(m, f.at(middle + left[0], sill, 0), f.at(middle + right[0], sill, 0), f.at(middle + right[0], sill + slope, -deep),
                      f.at(middle + left[0], sill + slope, -deep), f.way(0, deep, slope), base, 0.6, 0.4)

    def voussoirs(self, f, middle, points, wide, proud, base=(1, 1, 1), m=None, group=1, jambs=None):
        """The stones of an arch, each with a tone of its own. `jambs` brings them down to that height."""
        m = m or self.stone
        points = points[::group] if (len(points) - 1) % group == 0 else points
        n = []
        for k in range(len(points)):
            a, b = points[max(k - 1, 0)], points[min(k + 1, len(points) - 1)]
            n.append(unit(vec(-(b[1] - a[1]), b[0] - a[0])))
        n[0], n[-1] = vec(-1, 0), vec(1, 0)
        out = [(p[0] + w[0] * wide, p[1] + w[1] * wide) for p, w in zip(points, n)]
        for k in range(len(points) - 1):
            tone = np.asarray(base, float) * self.r.uniform(0.80, 1.12)
            q = [points[k], points[k + 1], out[k + 1], out[k]]
            corner = [f.at(middle + x, y, proud) for x, y in q]
            self.grid(m, corner, f.z, (1, 1), [(self.r.uniform(0, 0.02) + x, -y) for x, y in q], tone, 0.7)
            self.slab(m, f.at(middle + out[k][0], out[k][1], proud), f.at(middle + out[k + 1][0], out[k + 1][1], proud),
                      f.at(middle + out[k + 1][0], out[k + 1][1], 0), f.at(middle + out[k][0], out[k][1], 0),
                      f.way(out[k][0] + out[k + 1][0] - q[0][0] - q[1][0], out[k][1] + out[k + 1][1] - q[0][1] - q[1][1], 0), tone, 2, 0.5)
            self.slab(m, corner[0], corner[1], f.at(middle + q[1][0], q[1][1], 0), f.at(middle + q[0][0], q[0][1], 0),
                      -f.way(out[k][0] - q[0][0], out[k][1] - q[0][1], 0), tone, 2, 0.4)
        if jambs is not None:
            for s, x in ((-1, points[0][0]), (1, points[-1][0])):
                y, top = jambs, points[0][1]
                k = 0
                while y < top - 0.05:
                    high = min(top, y + self.r.uniform(0.30, 0.46))
                    reach = wide * (1.55 if k % 2 else 0.95)
                    a, b = sorted((x, x + s * reach))
                    self.brick(f.on(middle, 0, 0), (a, b), (y + 0.008, high - 0.008), (-0.02, proud), np.asarray(base) * self.r.uniform(0.82, 1.1), m)
                    y, k = high, k + 1

    def brick(self, f, x, y, z, base=(1, 1, 1), m=None, skip="b", wet=0.6):
        """A square stone of the wall's own picture."""
        m = m or self.stone
        c = lambda a, b, d: f.at(x[a], y[b], z[d])
        for name, way, q in (
            ("l", (-1, 0, 0), ((0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 1, 0))), ("r", (1, 0, 0), ((1, 0, 1), (1, 0, 0), (1, 1, 0), (1, 1, 1))),
            ("d", (0, -1, 0), ((0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1))), ("u", (0, 1, 0), ((0, 1, 1), (1, 1, 1), (1, 1, 0), (0, 1, 0))),
            ("b", (0, 0, -1), ((1, 0, 0), (0, 0, 0), (0, 1, 0), (1, 1, 0))), ("f", (0, 0, 1), ((0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1))),
        ):
            if name not in skip:
                self.slab(m, *(c(*k) for k in q), f.way(*way), base, 1.4, wet)

    # By an outline in the plan, walked with the outside at the left hand: west, north, east, south.

    def band(self, path, y, profile, base=(1, 1, 1), m=None, closed=True, step=1.6, wet=0.8):
        """A moulding round an outline. `profile` is (out, up) from below and round to the top."""
        m = m or self.stone
        p = [np.asarray(q, float) for q in path]
        p = [q for k, q in enumerate(p) if np.linalg.norm(q - p[k - 1]) > 1e-4 or (k == 0 and not closed)]
        n = len(p)
        edge = [unit(p[(k + 1) % n] - p[k]) for k in range(n)]
        side = [vec(-d[1], d[0]) for d in edge]
        corner = []
        for k in range(n):
            if not closed and k in (0, n - 1):
                corner.append(side[0] if k == 0 else side[n - 2])
                continue
            a, b = side[k - 1], side[k]
            v = a + b
            corner.append(v / max(v @ b, 1e-3))
        at = lambda k, o, h: vec(p[k % n][0] + corner[k % n][0] * o, y + h, p[k % n][1] + corner[k % n][1] * o)
        for k in range(n if closed else n - 1):
            out = vec(side[k][0], 0, side[k][1])
            for (o0, h0), (o1, h1) in zip(profile, profile[1:]):
                way = out * (h1 - h0) + UP * (o0 - o1)
                self.slab(m, at(k, o0, h0), at(k + 1, o0, h0), at(k + 1, o1, h1), at(k, o1, h1), way, base, step, wet)

    def loft(self, low, high, y0, y1, base=(1, 1, 1), m=None, step=0.8):
        """The slopes that take a wall from one outline in to the next. Both have as many corners."""
        m = m or self.stone
        n = len(low)
        for k in range(n):
            a, b = (vec(q[0], y0, q[1]) for q in (low[k], low[(k + 1) % n]))
            c, d = (vec(q[0], y1, q[1]) for q in (high[(k + 1) % n], high[k]))
            along = b - a if np.linalg.norm(b - a) > np.linalg.norm(c - d) else c - d
            if np.linalg.norm(along) < 1e-3:
                continue
            out = np.cross(along, UP)
            way = np.cross(b - a, d - a) + np.cross(c - b, d - b)
            if np.linalg.norm(way) < 1e-6:
                continue
            self.slab(m, a, b, c, d, way if way @ (unit(out) + UP * 0.2) > 0 else -way, base, step)
