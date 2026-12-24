"""Meshes for Gaunt Passage, built point by point. Coordinates are those of the game."""
import numpy as np


def unit(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


class Batch:
    """All of one material: corners with a normal, a place in the picture and a colour."""

    def __init__(self, name):
        self.name = name
        self.p, self.n, self.uv, self.c, self.t = [], [], [], [], []
        self.count = 0

    def add(self, p, n, uv, tri, colour=(1, 1, 1)):
        p, n, uv = (np.asarray(a, float).reshape(-1, k) for a, k in ((p, 3), (n, 3), (uv, 2)))
        colour = np.broadcast_to(np.asarray(colour, float), (len(p), 3))
        self.p.append(p), self.n.append(unit(n)), self.uv.append(uv), self.c.append(colour)
        self.t.append(np.asarray(tri, int).reshape(-1, 3) + self.count)
        self.count += len(p)

    def mark(self):
        return len(self.p)

    def turn(self, mark, about, angle):
        """Turn everything added since `mark` about an upright line at `about` (x, z)."""
        cos, sin = np.cos(angle), np.sin(angle)
        spin = np.array([[cos, 0, -sin], [0, 1, 0], [sin, 0, cos]])
        middle = np.array([about[0], 0, about[1]])
        for i in range(mark, len(self.p)):
            self.p[i] = (self.p[i] - middle) @ spin + middle
            self.n[i] = self.n[i] @ spin

    def arrays(self):
        return [np.concatenate(a) for a in (self.p, self.n, self.uv, self.c, self.t)]

    def grid(self, p, uv, out, colour=(1, 1, 1), flat=False, close=False):
        """A sheet of points [i, j]. `out` is a direction, or a point if it is inside (`close`),
        that tells which side is seen."""
        p, uv = np.asarray(p, float), np.asarray(uv, float)
        a, b = p.shape[:2]
        du, dv = np.empty_like(p), np.empty_like(p)
        if close:   # the last row is the first again
            du[1:-1] = p[2:] - p[:-2]
            du[0] = du[-1] = p[1] - p[-2]
        else:
            du = np.gradient(p, axis=0)
        dv = np.gradient(p, axis=1)
        n = np.cross(du, dv)
        bad = np.linalg.norm(n, axis=-1) < 1e-12
        n = unit(n)
        k = np.arange(a * b).reshape(a, b)
        tri = np.stack([k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, :-1], k[1:, 1:], k[:-1, 1:]], -1).reshape(-1, 3)
        toward = p - np.asarray(out, float) if close else np.broadcast_to(np.asarray(out, float), p.shape)
        if (n * toward)[~bad].sum() < 0:
            n, tri = -n, tri[:, ::-1]
        if bad.any():
            n[bad] = unit(toward[bad])
        colour = np.broadcast_to(np.asarray(colour, float), p.shape).reshape(-1, 3)
        if flat:
            q, m, w, c = p.reshape(-1, 3)[tri], None, uv.reshape(-1, 2)[tri], colour[tri]
            m = np.repeat(np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0])[:, None], 3, 1)
            self.add(q, m, w, np.arange(len(tri) * 3), c.reshape(-1, 3))
        else:
            self.add(p, n, uv, tri, colour)

    def facet(self, points, out, uv, colour=(1, 1, 1)):
        """A flat convex polygon."""
        points, uv = np.asarray(points, float), np.asarray(uv, float)
        n = sum(np.cross(points[i] - points[0], points[i + 1] - points[0]) for i in range(1, len(points) - 1))
        tri = [(0, i, i + 1) for i in range(1, len(points) - 1)]
        if np.dot(n, out) < 0:
            n, tri = -n, [t[::-1] for t in tri]
        self.add(points, np.repeat(n[None], len(points), 0), uv, tri, colour)

    def block(self, middle, axes, half, tile, colour=(1, 1, 1), bevel=0.015, rough=0.0, seed=0):
        """A box with its edges taken off. `axes` are its three directions, `half` its half
        sizes. The picture runs along the longest."""
        middle, axes, half = np.asarray(middle, float), unit(axes), np.asarray(half, float)
        r = np.random.default_rng(seed)
        shift, b = r.uniform(0, 1, 2), min(bevel, 0.45 * half.min())
        nudge = r.uniform(-rough, rough, (2, 2, 2, 3)) if rough else np.zeros((2, 2, 2, 3))
        long = int(np.argmax(half))

        def at(s, k):       # the corner s, drawn in from the two faces that are not k
            inset = np.where(np.arange(3) == k, half, half - b) * np.asarray(s)
            return middle + ((inset + nudge[tuple((np.asarray(s) > 0).astype(int))]) @ axes)

        for k in range(3):
            i, j = [m for m in range(3) if m != k]
            if i == long:
                i, j = j, i     # j runs along the grain
            for side in (-1, 1):
                ring = []
                for a, c in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    s = [0, 0, 0]
                    s[k], s[i], s[j] = side, a, c
                    ring.append((at(s, k), (a * half[i] / tile + shift[0] + k * 0.37, c * half[j] / tile + shift[1])))
                self.facet([q for q, _ in ring], axes[k] * side, [w for _, w in ring], colour)
        for k in range(3):      # the bevels along k
            i, j = [m for m in range(3) if m != k]
            for a in (-1, 1):
                for c in (-1, 1):
                    s0, s1 = [0, 0, 0], [0, 0, 0]
                    s0[k], s1[k] = -1, 1
                    s0[i] = s1[i] = a
                    s0[j] = s1[j] = c
                    quad = [at(s0, i), at(s1, i), at(s1, j), at(s0, j)]
                    w = shift[0] + 0.21 * a + 0.13 * c
                    run = half[k] / tile
                    self.facet(quad, axes[i] * a + axes[j] * c,
                               [(w, -run), (w, run), (w + b / tile, run), (w + b / tile, -run)], np.asarray(colour) * 1.08)

    def beam(self, a, b, wide, high, tile=2.4, colour=(1, 1, 1), up=(0, 1, 0), seed=0, wane=0.012, ends=True):
        """A hewn timber from `a` to `b`, a little crooked, with waney edges."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        r = np.random.default_rng(seed)
        way = unit(b - a)
        side = unit(np.cross(way, np.asarray(up, float)))
        top = np.cross(side, way)
        long = np.linalg.norm(b - a)
        n = max(2, int(long / 0.45) + 1)
        s = np.linspace(0, 1, n)
        bow = r.uniform(-1, 1, 2) * 0.006 * long
        c = min(0.20 * min(wide, high), 0.045)
        ring = np.array([(-wide / 2, -high / 2 + c), (-wide / 2, high / 2 - c), (-wide / 2 + c, high / 2), (wide / 2 - c, high / 2),
                         (wide / 2, high / 2 - c), (wide / 2, -high / 2 + c), (wide / 2 - c, -high / 2), (-wide / 2 + c, -high / 2)])
        points = np.empty((n, 8, 3))
        for i, k in enumerate(s):
            wob = ring + r.normal(0, wane, ring.shape)
            mid = a + way * long * k + (side * bow[0] + top * bow[1]) * np.sin(np.pi * k)
            points[i] = mid + wob[:, :1] * side + wob[:, 1:] * top
        around = np.concatenate([[0], np.cumsum(np.linalg.norm(np.roll(ring, -1, 0) - ring, axis=1))])
        shift = r.uniform(0, 1, 2)
        for j in range(8):
            k = (j + 1) % 8
            p = np.stack([points[:, j], points[:, k]], 1)
            uv = np.stack([np.stack([np.full(n, (around[j + e]) / tile + shift[0]), s * long / tile + shift[1]], -1) for e in (0, 1)], 1)
            out = side * (ring[j] + ring[k])[0] + top * (ring[j] + ring[k])[1]
            self.grid(p, uv, out, np.asarray(colour) * (1.0 + 0.07 * r.uniform(-1, 1)))
        if ends:
            for q, out in ((points[0], -way), (points[-1], way)):
                self.facet(q, out, ring / tile + shift, np.asarray(colour) * 0.85)

    def turned(self, foot, up, profile, sides=20, tile=1.0, colour=(1, 1, 1), dent=None, scale=(1, 1)):
        """A round thing: `profile` is (radius, height) from the bottom. `dent(turn, share)` is a
        factor on the radius. `colour` may be a list, one to each point of the profile."""
        foot, up = np.asarray(foot, float), unit(up)
        side = unit(np.cross(up, (0.13, 0.21, 0.97) if abs(up[2]) < 0.9 else (1, 0, 0)))
        front = np.cross(up, side)
        profile = np.asarray(profile, float)
        turn = np.linspace(0, 2 * np.pi, sides + 1)
        share = np.linspace(0, 1, len(profile))
        tt, ss = np.meshgrid(turn, share, indexing="ij")
        radius = profile[None, :, 0] * (dent(tt, ss) if dent else 1)
        p = foot + (radius * np.cos(tt) * scale[0])[..., None] * side + (radius * np.sin(tt) * scale[1])[..., None] * front \
            + profile[None, :, 1, None] * up
        run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(profile, axis=0).T))])
        size = 2 * np.pi * max(profile[:, 0].max(), 1e-3)
        uv = np.stack([tt / (2 * np.pi) * max(1, round(size / tile)), np.broadcast_to(run / tile, tt.shape)], -1)
        c = np.asarray(colour, float)
        if c.ndim == 2:
            c = np.broadcast_to(c[None], p.shape)
        # Seen from outside: away from the middle line.
        middle = foot + profile[None, :, 1, None] * up
        du = np.gradient(p, axis=0)
        du[0] = du[-1] = p[1] - p[-2]
        n = np.cross(du, np.gradient(p, axis=1))
        away = p - middle
        k = np.arange(p.shape[0] * p.shape[1]).reshape(p.shape[:2])
        tri = np.stack([k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, :-1], k[1:, 1:], k[:-1, 1:]], -1).reshape(-1, 3)
        if (n * away).sum() < 0:
            n, tri = -n, tri[:, ::-1]
        flat = np.linalg.norm(n, axis=-1) < 1e-10
        n[flat] = np.where(ss[flat][:, None] < 0.5, -up, up)
        keep = np.linalg.norm(np.cross(p.reshape(-1, 3)[tri[:, 1]] - p.reshape(-1, 3)[tri[:, 0]],
                                       p.reshape(-1, 3)[tri[:, 2]] - p.reshape(-1, 3)[tri[:, 0]]), axis=1) > 1e-9
        self.add(p, n, uv, tri[keep], np.broadcast_to(c, p.shape).reshape(-1, 3))

    def rope(self, path, thick, tile=0.25, colour=(1, 1, 1), sides=6, close=False):
        """A round line through these points."""
        path = np.asarray(path, float)
        way = unit(np.gradient(path, axis=0))
        if close:
            way[0] = way[-1] = unit(path[1] - path[-2])
        ref = np.array([0.0, 1, 0]) if abs(way[0][1]) < 0.9 else np.array([1.0, 0, 0])
        side, frames = unit(np.cross(way[0], ref)), []
        for w in way:
            side = unit(side - w * np.dot(side, w))
            frames.append((side, np.cross(w, side)))
        turn = np.linspace(0, 2 * np.pi, sides + 1)
        p = np.array([[q + thick * (np.cos(t) * a + np.sin(t) * b) for q, (a, b) in zip(path, frames)] for t in turn])
        run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
        uv = np.stack(np.meshgrid(turn / (2 * np.pi), run / tile, indexing="ij"), -1)
        n = np.array([[np.cos(t) * a + np.sin(t) * b for a, b in frames] for t in turn])
        a, b = p.shape[:2]
        k = np.arange(a * b).reshape(a, b)
        tri = np.stack([k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, :-1], k[1:, 1:], k[:-1, 1:]], -1).reshape(-1, 3)
        q = p.reshape(-1, 3)[tri]
        if (np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]) * n.reshape(-1, 3)[tri[:, 0]]).sum() < 0:
            tri = tri[:, ::-1]
        self.add(p, n, uv, tri, colour)
