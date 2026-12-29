"""What a carpenter and a tiler make: framed walls, windows, jetties, galleries and roofs."""
from math import ceil, cos, hypot, pi, sin

import numpy as np

from kit import UP, Side, noise, spread, stains, unit, vec

OAK = vec(1.55, 1.42, 1.24)
OLD = vec(1.80, 1.66, 1.48)
DARK = vec(0.90, 0.84, 0.76)
LIME = vec(0.82, 0.82, 0.92)


def roof_at(grid, x, z):
    """How high the tiles lie at a place on the ground, or None beside them. `grid` is what `Carpenter.slope` gives."""
    g = np.asarray(grid)
    a, b, c, d = g[:-1, :-1].reshape(-1, 3), g[1:, :-1].reshape(-1, 3), g[1:, 1:].reshape(-1, 3), g[:-1, 1:].reshape(-1, 3)
    p, q, r = (np.concatenate(e) for e in ((a, a), (b, c), (c, d)))
    e, f = q - p, r - p
    area = e[:, 0] * f[:, 2] - e[:, 2] * f[:, 0]
    x, z = x - p[:, 0], z - p[:, 2]
    with np.errstate(divide="ignore", invalid="ignore"):
        u, v = (x * f[:, 2] - z * f[:, 0]) / area, (e[:, 0] * z - e[:, 2] * x) / area
        on = (np.abs(area) > 1e-9) & (u >= -1e-6) & (v >= -1e-6) & (u + v <= 1 + 1e-6)
    return float((p[on, 1] + u[on] * e[on, 1] + v[on] * f[on, 1]).max()) if on.any() else None


class Carpenter:
    # How far apart the corners of the plaster are, which carry its dirt.
    grid = 0.62

    def __init__(self, k, mason):
        self.k, self.mason = k, mason

    def stud(self, s, u, y, wide=0.19, deep=0.16, base=OLD, d=0.0, chip=0.012, cut=0.0):
        self.k.beam(s.at(u, y[0], d), s.at(u + self.k.r.uniform(-0.012, 0.012), y[1], d), wide, deep, base, up=s.out, chip=chip, spread=0.16, ends=False, cut=cut)

    def rail(self, s, u, y, high=0.20, deep=0.18, base=OLD, d=0.0, chip=0.012, ends=True, cut=2.2):
        self.k.beam(s.at(u[0], y, d), s.at(u[1], y, d), deep, high, base, up=UP, chip=chip, spread=0.14, ends=ends, cut=cut)

    def brace(self, s, a, b, wide=0.16, deep=0.13, base=OLD, d=0.0):
        self.k.beam(s.at(*a, d), s.at(*b, d), wide, deep, base, up=s.out, chip=0.01, spread=0.16, ends=False)

    def framed(self, s, u, y, windows=(), step=1.05, mid=None, braces=(), base=OLD, lime=LIME, seed=21, sill=True, plate=True, joined=False):
        """A wall of oak and plaster. A window is (middle, foot, width, height, kind). `mid` is the height
        of a rail and `braces` are (u0, y0, u1, y1). With `joined` windows beside each other have one sill and
        one lintel."""
        k = self.k
        holes = [(c - w / 2, c + w / 2, f, f + h) for c, f, w, h, _ in windows]
        self.mason.wall(k.plaster, s, u, y, holes, self.grid, d=-0.055, base=lime, top=y[1], seed=seed, shift=(seed * 0.37 % 1, seed * 0.61 % 1))
        if sill:
            self.rail(s, u, y[0] + 0.11, 0.24, 0.22, base, 0.015)
        if plate:
            self.rail(s, u, y[1] - 0.10, 0.21, 0.20, base, 0.01)
        at = [u[0] + 0.10, u[1] - 0.10]
        for a, b, *_ in holes:
            at += [a - 0.09, b + 0.09]
        at.sort()
        more = []
        for a, b in zip(at, at[1:]):
            wide = b - a
            if any(h[0] - 0.12 < a and b < h[1] + 0.12 for h in holes) or wide < step * 1.25:
                continue
            n = round(wide / step)
            more += [a + wide * i / n + k.r.uniform(-0.04, 0.04) for i in range(1, n)]
        for v in sorted(at + more):
            over = [h for h in holes if h[0] + 0.02 < v < h[1] - 0.02]
            if not over:
                self.stud(s, v, (y[0] + 0.2, y[1] - 0.16), 0.17 + k.r.uniform(-0.02, 0.035), 0.16, base)
        # Short studs under and over the windows.
        for a, b, c, d in holes:
            for v in np.linspace(a, b, max(1, round((b - a) / 0.62)) + 1)[1:-1]:
                if c - y[0] > 0.45:
                    self.stud(s, v, (y[0] + 0.2, c - 0.08), 0.14, 0.14, base)
                if y[1] - d > 0.4:
                    self.stud(s, v, (d + 0.08, y[1] - 0.16), 0.14, 0.14, base)
            if joined and any(e[1] < a < e[1] + 0.3 and e[2:] == (c, d) for e in holes):
                continue
            while joined and any(b < e[0] < b + 0.3 and e[2:] == (c, d) for e in holes):
                b = min(e[1] for e in holes if b < e[0] < b + 0.3 and e[2:] == (c, d))
            self.rail(s, (a - 0.14, b + 0.14), c - 0.07, 0.15, 0.24, base, 0.03)
            self.rail(s, (a - 0.10, b + 0.10), d + 0.07, 0.15, 0.20, base, 0.015)
        if mid is not None:
            free = [u[0]] + [e for h in sorted(holes) if h[2] < mid < h[3] for e in h[:2]] + [u[1]]
            for a, b in zip(free[::2], free[1::2]):
                self.rail(s, (a, b), mid, 0.15, 0.15, base, -0.004)
        for i, (a, b, c, d) in enumerate(braces):
            self.brace(s, (a, b), (c, d), base=base, d=-0.012 - 0.008 * (i % 2))
        for c, f, w, h, kind in windows:
            self.window(s, c, f, w, h, kind, base)

    def window(self, s, c, f, w, h, kind, base=OLD):
        k = self.k
        a, b = c - w / 2, c + w / 2
        self.mason.hollow(s, (a, b), (f, f + h), 1.3 if w > 1.2 else 0.5, sides=k.oak, back=0.10 if w > 1.2 else 0.05)
        if kind in ("open", "bare"):
            # A low arch of two curved timbers at the head.
            for e, way in ((a, 1), (b, -1)):
                p = [(e + way * w * 0.5 * (1 - cos(t)), f + h - 0.30 * (1 - sin(t))) for t in np.linspace(0, pi / 2, 5)]
                for q, r in zip(p, p[1:]):
                    k.face_strip(s, q, r, f + h + 0.02, 0.02, base)
            # Something stands inside: a desk, a shelf, a beam.
            k.beam(s.at(a, f + 0.16, -0.75), s.at(b, f + 0.16, -0.75), 0.45, 0.06, base * 0.5, chip=0, ends=False)
            k.beam(s.at(a + w * 0.3, f, -1.05), s.at(a + w * 0.3, f + h, -1.05), 0.12, 0.12, base * 0.45, up=s.out, chip=0, ends=False)
        if kind == "open":
            for e, way in ((a, -1), (b, 1)):
                self.shutter(s, e, f, w * 0.48, h, way, k.r.uniform(96, 150), base)
        elif kind == "half":
            self.shutter(s, a, f, w * 0.5, h, -1, k.r.uniform(110, 160), base)
            self.shutter(s, b, f, w * 0.5, h, 1, k.r.uniform(12, 30), base)
        if kind in ("lattice", "half", "bars"):
            n, m = max(2, round(w / 0.2)), max(2, round(h / 0.24))
            thick = 0.022 if kind != "bars" else 0.032
            for i in range(1, n):
                x = a + w * i / n
                k.beam(s.at(x, f, -0.09), s.at(x, f + h, -0.09), thick, thick, (1.3, 1.2, 1.1), up=s.out, chip=0, m=k.iron, ends=False)
            for j in range(1, m):
                y = f + h * j / m
                k.beam(s.at(a, y, -0.09), s.at(b, y, -0.09), thick, thick, (1.3, 1.2, 1.1), up=UP, chip=0, m=k.iron, ends=False)

    def shutter(self, s, u, y, wide, high, way, angle, base):
        """A leaf of three boards on hinges at `u`, opened by `angle` degrees from shut."""
        k = self.k
        a = angle * pi / 180
        # Shut it lies over the hole. It swings out and round to the wall beside it.
        along = s.way(-way * cos(a), 0, sin(a))
        out = np.cross(along, UP)
        leaf = Side(s.at(u, y, 0.09), along, out)
        for i in range(3):
            x0, x1 = wide * i / 3 + 0.004, wide * (i + 1) / 3 - 0.004
            k.plain(k.oak, leaf.frame(), (x0, x1), (0.02, high - 0.03), (-0.018, 0.018), base * 1.12, spread=0.16)
        for h in (0.18, 0.82):
            k.plain(k.oak, leaf.frame(), (0.0, wide - 0.02), (high * h - 0.05, high * h + 0.05), (-0.042, 0.042), base * 0.85, grain=0)

    def jetty(self, s, u, y, out, step=0.95, base=OLD, high=0.22, knees=True, drop=1.0, plank=True):
        """Joists that run out of a wall and carry the storey over it, with curved brackets under them."""
        k = self.k
        n = max(1, round((u[1] - u[0]) / step))
        for i in range(n + 1):
            x = u[0] + 0.12 + (u[1] - u[0] - 0.24) * i / n
            tip = out + k.r.uniform(0.03, 0.10)
            k.beam(s.at(x, y + high / 2, -0.3), s.at(x, y + high / 2, tip), 0.17, high, base, chip=0.016)
            if knees and i % 2 == 0:
                self.knee(s, x, y, out * 0.86, drop, base)
        if plank:
            m = k.oak
            k.tint(m, base * 0.55, 0.05)
            for a, b in zip(spread(u[0], u[1], 2.0), spread(u[0], u[1], 2.0)[1:]):
                m.quad(s.at(a, y + high, -0.05), s.at(b, y + high, -0.05), s.at(b, y + high, out), s.at(a, y + high, out), normal=-UP)

    def knee(self, s, u, y, out, drop, base=OLD, wide=0.15):
        """A bracket that bends from the wall up to a joist."""
        k = self.k
        p = [(0.05 + (out - 0.05) * (1 - cos(t)), y - drop + drop * sin(t)) for t in np.linspace(0, pi / 2, 5)]
        for a, b in zip(p, p[1:]):
            k.beam(s.at(u, a[1], a[0]), s.at(u, b[1], b[0]), wide, 0.16, base, up=np.cross(unit(s.at(u, b[1], b[0]) - s.at(u, a[1], a[0])), s.along), chip=0.012, spread=0.05, ends=False)
        k.beam(s.at(u, y - drop - 0.25, 0.07), s.at(u, y, 0.07), wide * 0.95, 0.15, base, up=s.out, chip=0.012)

    def balustrade(self, s, u, y, high=0.95, base=OLD, step=0.24, boards=False):
        k = self.k
        self.rail(s, u, y + high, 0.11, 0.13, base)
        self.rail(s, u, y + 0.14, 0.09, 0.10, base)
        n = round((u[1] - u[0]) / step)
        for i in range(n + 1):
            x = u[0] + (u[1] - u[0]) * i / n
            if boards:
                k.plain(k.oak, s.frame(x, y + 0.16, 0), (-step / 2 + 0.006, step / 2 - 0.006), (0, high - 0.2), (-0.016, 0.016), base, spread=0.2, skip="ud")
            else:
                k.beam(s.at(x, y + 0.16, 0), s.at(x, y + high - 0.04, 0), 0.055, 0.055, base, up=s.out, chip=0, ends=False)

    # Roofs.

    def slope(self, a, b, c, d, sag=0.08, base=(1, 1, 1), step=0.8, thick=0.10, seed=31, verge="", under=True, shift=None, rolls=0.24, bare=(0.0, 0.0)):
        """Tiles from the eaves `a`-`b` up to `d`-`c`. In `verge` the ends that show their edge: "l", "r". There
        are no rolls so near to the ends as `bare` says."""
        k, m = self.k, self.k.tile
        a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
        nu, nv = max(2, ceil(np.linalg.norm(b - a) / step)), max(2, ceil(np.linalg.norm(d - a) / step))
        up = np.cross(b - a, d - a)
        up = unit(up if up[1] > 0 else -up)
        m.brush, m.shift = np.asarray(base, float), k.r.uniform(0, 1, 2) if shift is None else np.asarray(shift, float)
        grid = np.empty((nu + 1, nv + 1, 3))
        for i in range(nu + 1):
            for j in range(nv + 1):
                s, t = i / nu, j / nv
                p = (a * (1 - s) + b * s) * (1 - t) + (d * (1 - s) + c * s) * t
                grid[i, j] = p - UP * sag * sin(pi * s) * (0.4 + 0.6 * t)
        flat = grid.reshape(-1, 3)
        grid = (flat + np.outer(noise(flat / 1.7, seed) * 0.6 + noise(flat / 0.7, seed + 1) * 0.4, UP) * 0.035).reshape(grid.shape)
        tone = (0.95 + 0.20 * noise(grid.reshape(-1, 3) / 1.3, seed + 2) + 0.10 * noise(grid.reshape(-1, 3) / 0.5, seed + 3)).reshape(nu + 1, nv + 1)
        along = unit(b - a)
        rise = unit(np.cross(up, along))
        rise = rise if rise[1] > 0 else -rise
        uv = lambda p: ((p - a) @ along, -((p - a) @ rise))
        nn = np.empty_like(grid)
        for i in range(nu + 1):
            for j in range(nv + 1):
                x = grid[min(i + 1, nu), j] - grid[max(i - 1, 0), j]
                y = grid[i, min(j + 1, nv)] - grid[i, max(j - 1, 0)]
                q = np.cross(x, y)
                nn[i, j] = up if np.linalg.norm(q) < 1e-6 else unit(q if q @ up > 0 else -q)
        for i in range(nu):
            for j in range(nv):
                q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                m.face([grid[w] for w in q], up, [uv(grid[w]) for w in q], [nn[w] for w in q], [tone[w] for w in q])
        # The thick lower edge, tile by tile, and the boards under them.
        low = -up * thick
        for i in range(nu):
            p, q = grid[i, 0], grid[i + 1, 0]
            m.face([p, q, q + low, p + low], np.cross(along, up) if np.cross(along, up) @ rise < 0 else -np.cross(along, up), [(uv(p)[0], 0), (uv(q)[0], 0), (uv(q)[0], thick), (uv(p)[0], thick)], tones=[0.7] * 4)
        # The lowest row lies in rolls, and they make the edge of the roof uneven.
        wide = np.linalg.norm(b - a)
        for x in np.arange(rolls / 2, wide - 0.05, rolls):
            if not bare[0] <= x <= wide - bare[1]:
                continue
            i = min(int(x / wide * nu), nu - 1)
            t = x / wide * nu - i
            e = grid[i, 0] * (1 - t) + grid[i + 1, 0] * t
            k.tint(m, np.asarray(base, float) * 0.95, 0.12)
            turn = np.linspace(0, pi, 4)
            out = k.r.uniform(0.03, 0.09)
            near = [e - rise * out + along * 0.062 * cos(w) + up * (0.075 * sin(w) + 0.004) for w in turn]
            far = [p + rise * (0.62 + out) - up * 0.03 for p in near]
            # Its lower corners end at the edge of the roof. From the street one looks up into what goes on past it,
            # and an open tile was only a thin hook against the sky.
            near[0], near[3] = near[0] + rise * out, near[3] + rise * out
            for j in range(3):
                w = (turn[j] + turn[j + 1]) / 2
                m.face([near[j], near[j + 1], far[j + 1], far[j]], along * cos(w) + up * sin(w), [(j * 0.07, 0), (j * 0.07 + 0.07, 0), (j * 0.07 + 0.07, -0.6), (j * 0.07, -0.6)],
                       [along * cos(turn[c]) + up * sin(turn[c]) for c in (j, j + 1, j + 1, j)])
            m.face(near, unit(-rise * 0.065 - up * out), [(0.07 * j, 0.0) for j in range(4)], tones=[0.5] * 4)
        for end, i, way in (("l", 0, -along), ("r", nu, along)):
            if end in verge:
                # The boards under the tiles go in one piece from the eaves to the ridge, and so does the foot of this edge,
                # a little past them. If it followed the tiles, one would see the sky between it and the boards.
                foot = [grid[i, 0] + (grid[i, nv] - grid[i, 0]) * j / nv + low * 1.06 for j in range(nv + 1)]
                for j in range(nv):
                    p, q = grid[i, j], grid[i, j + 1]
                    m.face([p, q, foot[j + 1], foot[j]], way, [(uv(p)[1], 0), (uv(q)[1], 0), (uv(q)[1], thick), (uv(p)[1], thick)], tones=[0.8] * 4)
        if under:
            k.tint(k.oak, DARK * 0.8, 0.03)
            for i in range(nu):
                k.oak.quad(grid[i, 0] + low, grid[i + 1, 0] + low, grid[i + 1, nv] + low, grid[i, nv] + low, normal=-up)
        # Tiles that have slipped or been laid anew.
        for _ in range(int(nu * nv * 0.05)):
            s, t = k.r.uniform(0.04, 0.96), k.r.uniform(0.05, 0.9)
            i, j = min(int(s * nu), nu - 1), min(int(t * nv), nv - 1)
            p = grid[i, j] + up * 0.03
            x, y = unit(along + rise * k.r.uniform(-0.16, 0.16)), rise
            k.tint(m, vec(1, 0.96, 0.92) * k.r.choice([0.86, 0.95, 1.08]), 0.08)
            w, h = 0.1, 0.3
            q = [p - x * w, p + x * w, p + x * w + y * h, p - x * w + y * h]
            m.face(q, up, [(-w, 0), (w, 0), (w, -h), (-w, -h)])
            m.face([q[0], q[1], q[1] - up * 0.05, q[0] - up * 0.05], -rise, [(-w, 0), (w, 0), (w, 0.05), (-w, 0.05)], tones=[0.6] * 4)
        return grid

    def ridge(self, a, b, r=0.19, base=(0.95, 0.90, 0.86), sag=0.08, piece=(0.36, 0.43), sides=5, roofs=()):
        """Half round tiles over a ridge or a hip. Their feet lie in the slopes of `roofs` (what `slope` gave), if they are
        told. See `seated_ridge`."""
        k = self.k
        m = k.tile
        a, b = np.asarray(a, float), np.asarray(b, float)
        long = np.linalg.norm(b - a)
        axis = (b - a) / long
        side = unit(np.cross(axis, UP))
        up = np.cross(side, axis)
        at = 0.0
        level = abs(axis[1]) < 0.1
        dip = lambda t: UP * (sag * sin(pi * t / long) if level else 0.0)
        while at < long - 0.05:
            to = min(at + k.r.uniform(*piece), long)
            k.tint(m, base, 0.18)
            turn = np.linspace(0.02, pi - 0.02, sides + 1)
            # They sit down over the edge, so that no sky is seen under them.
            p = [a + axis * at - dip(at) + side * r * 1.06 * cos(t) + up * r * (1.36 * sin(t) - 0.96) for t in turn]
            q = [a + axis * (to + 0.03) - dip(to) + side * r * 0.92 * cos(t) + up * r * (1.24 * sin(t) - 0.92) for t in turn]
            if roofs:
                # As close as those of a gable lie.
                q = [a + axis * (to + 0.03) - dip(to) + side * r * 1.03 * cos(t) + up * r * (1.34 * sin(t) - 0.96) for t in turn]
            for ring, along, wide in ((p, at, 1.06), (q, to + 0.03, 1.03)) if roofs else ():
                for e, way in ((0, 1), (-1, -1)):
                    foot = a + axis * along + side * r * wide * way
                    under = [y for y in (roof_at(grid, foot[0], foot[2]) for grid in roofs) if y is not None]
                    if under:
                        ring[e] = vec(foot[0], min(max(under) - 0.045, ring[e][1]), foot[2])
            for i in range(sides):
                m.face([p[i], p[i + 1], q[i + 1], q[i]], side * cos((turn[i] + turn[i + 1]) / 2) + up * sin((turn[i] + turn[i + 1]) / 2),
                            [(i * 0.09, 0), (i * 0.09 + 0.09, 0), (i * 0.09 + 0.09, -0.4), (i * 0.09, -0.4)],
                            [side * cos(turn[j]) + up * sin(turn[j]) for j in (i, i + 1, i + 1, i)])
            at = to

    def seated_ridge(self, s, c, roofs, d, base, piece=(0.36, 0.43), sides=5):
        """Half round tiles over the ridge of two slopes, from one place to another out from the wall `s`. `roofs` has what
        `slope` gave for the one on each side, by -1 and 1. The feet of the tiles lie in the roof, however that sags. The game
        shows no face from behind, so past a foot that hangs in the air one sees the sky, through the tile itself."""
        k, m = self.k, self.k.tile
        place = lambda p: (abs(float((p - s.o) @ s.along) - c), float(p[1] - s.o[1]), float((p - s.o) @ s.out))
        rows = {}
        for way, grid in roofs.items():
            rows[way] = np.array([[place(p) for p in row] for row in grid])
            if rows[way][0, -1, 2] > rows[way][-1, -1, 2]:
                rows[way] = rows[way][::-1]
        # A slope can be longer at the ridge than at the eaves.
        on_row = lambda way, across, what: [np.interp(-across, -row[:, 0], row[:, what]) for row in rows[way]]
        high = lambda way, across, at: float(np.interp(at, on_row(way, across, 2), on_row(way, across, 1)))
        long, on, at = abs(d[1] - d[0]), 1.0 if d[1] > d[0] else -1.0, 0.0
        turn = np.linspace(0, pi, sides + 1)
        ways = [s.way(cos(t), max(sin(t), 0.3), 0) for t in turn]
        while at < long - 0.05:
            to = min(at + k.r.uniform(*piece), long)
            k.tint(m, base, 0.18)
            rings = []
            # The end of each lies close within the beginning of the next, or one would look in between them from the street.
            for e, wide, over in ((at, 0.201, 0.055), (to + 0.03, 0.195, 0.051)):
                out = d[0] + on * e
                top = max(high(way, 0.0, out) for way in (-1, 1)) + over
                y = [top + 0.258 * (sin(t) - sin(turn[sides // 2])) for t in turn]
                y[0], y[-1] = (high(way, wide, out) - 0.045 for way in (1, -1))
                rings.append([s.at(c + wide * cos(t), e_, out) for t, e_ in zip(turn, y)])
            p, q = rings
            for i in range(sides):
                m.face([p[i], p[i + 1], q[i + 1], q[i]], ways[i] + ways[i + 1], [(i * 0.09, 0), (i * 0.09 + 0.09, 0), (i * 0.09 + 0.09, -0.4), (i * 0.09, -0.4)], [ways[j] for j in (i, i + 1, i + 1, i)])
            # The first and the last are closed.
            for ring, way in [(p, -on)] * (at == 0.0) + [(q, on)] * bool(to >= long):
                m.face(ring, s.out * way, [(0.09 * j, 0.0) for j in range(sides + 1)], tones=[0.55] * (sides + 1))
            at = to

    def rafters(self, a, b, up, long=0.7, step=0.55, base=OLD, drop=0.17):
        """Tails of rafters along an eave from `a` to `b`. `up` is the way up the slope."""
        k = self.k
        a, b, up = np.asarray(a, float), np.asarray(b, float), unit(np.asarray(up, float))
        for t in spread(0, 1, step / np.linalg.norm(b - a)):
            p = a + (b - a) * min(max(t, 0.01), 0.99) - UP * drop
            k.beam(p + up * 0.04, p + up * long, 0.09, 0.12, base, chip=0, spread=0.14)

    def chimney(self, x, z, foot, top, size=(0.95, 0.75), base=(0.86, 0.82, 0.76), pots=1):
        """A stack of cut stones with a ledge, a cap and a pot or two."""
        from kit import Frame

        k, f, y = self.k, Frame(x, z), foot
        w, d = size[0] / 2, size[1] / 2
        while y < top - 0.05:
            h = min(k.r.uniform(0.26, 0.36), top - y)
            split = k.r.uniform(-0.3, 0.3) * w
            e = k.r.uniform(-0.012, 0.012, 4)
            tone = np.asarray(base) * (1 - 0.35 * max(0, (y - foot) / (top - foot) - 0.5))
            k.block(f, (-w + e[0], split - 0.004), (y + 0.003, y + h - 0.003), (-d + e[1], d + e[2]), tone, 0.02)
            k.block(f, (split + 0.004, w + e[3]), (y + 0.003, y + h - 0.003), (-d + e[1], d + e[2]), tone, 0.02)
            y += h
        k.block(f, (-w - 0.1, w + 0.1), (top - 0.42, top - 0.28), (-d - 0.1, d + 0.1), np.asarray(base) * 0.8, 0.03)
        k.block(f, (-w - 0.13, w + 0.13), (top, top + 0.15), (-d - 0.13, d + 0.13), np.asarray(base) * 0.62, 0.03)
        for i in range(pots):
            g = f.on((i - (pots - 1) / 2) * 0.42, top + 0.15, 0)
            k.tint(k.tile, vec(0.8, 0.7, 0.62), 0.1)
            k.lathe(k.tile, g, [(0.17, 0), (0.13, 0.32), (0.16, 0.36), (0.16, 0.42), (0.10, 0.42), (0.09, 0.2)], 10)
