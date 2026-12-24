"""The shape of a head as a distance field, in millimetres.

x runs to the right of the painting (the sitter's left), y up from the line of the pupils and f
forward. The skull is centred on f = 0. Every landmark comes from measures.json, so the nose, the
lips and the jaw lie under the painted ones; depth, which a portrait cannot tell, follows from
anatomy, sex, age and fullness. Only numpy, so that Blender's own Python can run it.
"""

import json
from pathlib import Path

import numpy as np

MEASURES = json.loads((Path(__file__).parent / "measures.json").read_text())
COUNT = len(MEASURES)
CHILDREN = range(24, 32)


def curve(xs, ys):
    """A smooth curve through the points that never overshoots them (Fritsch and Carlson)."""
    xs, ys = np.asarray(xs, float), np.asarray(ys, float)
    order = np.argsort(xs)
    xs, ys = xs[order], ys[order]
    h = np.diff(xs)
    slope = np.diff(ys) / h
    m = np.zeros_like(xs)
    for i in range(1, len(xs) - 1):
        if slope[i - 1] * slope[i] > 0:
            a, b = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
            m[i] = (a + b) / (a / slope[i - 1] + b / slope[i])
    m[0], m[-1] = slope[0], slope[-1]

    def at(q):
        q = np.clip(q, xs[0], xs[-1])
        i = np.clip(np.searchsorted(xs, q) - 1, 0, len(xs) - 2)
        t = (q - xs[i]) / h[i]
        return (
            (2 * t**3 - 3 * t**2 + 1) * ys[i]
            + (t**3 - 2 * t**2 + t) * h[i] * m[i]
            + (3 * t**2 - 2 * t**3) * ys[i + 1]
            + (t**3 - t**2) * h[i] * m[i + 1]
        )

    return at


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def union(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * h * k / 6


def carve(a, b, k):
    """Take b out of a."""
    return -union(-a, b, k)


def ellipsoid(P, centre, radii):
    radii = np.asarray(radii, float)
    q = (P - np.asarray(centre, float)) / radii
    k0 = np.linalg.norm(q, axis=1)
    k1 = np.linalg.norm(q / radii, axis=1)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-9)


def capsule(P, a, b, ra, rb=None):
    rb = ra if rb is None else rb
    a, b = np.asarray(a, float), np.asarray(b, float)
    ab = b - a
    t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)
    return np.linalg.norm(P - (a + t[:, None] * ab), axis=1) - (ra + (rb - ra) * t)


def cast(field, origin, direction, far=190.0, near=0.0, steps=70, halvings=14):
    """The outermost surface along origin + t * direction, coming in from `far`."""
    count = len(origin)
    outer, inner = np.full(count, far), np.full(count, near)
    active = np.arange(count)
    step = (far - near) / steps
    for t in far - step * np.arange(1, steps + 1):
        inside = field(origin[active] + direction[active] * t) < 0
        inner[active[inside]] = t
        outer[active[inside]] = t + step
        active = active[~inside]
        if len(active) == 0:
            break
    for _ in range(halvings):
        middle = (outer + inner) / 2
        inside = field(origin + direction * middle[:, None]) < 0
        inner = np.where(inside, middle, inner)
        outer = np.where(inside, outer, middle)
    return (outer + inner) / 2


def gradient(field, P, h=0.4):
    g = np.zeros_like(P)
    for axis in range(3):
        q = np.zeros(3)
        q[axis] = h
        g[:, axis] = field(P + q) - field(P - q)
    return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9)


# How thick each cut of hair lies: on the crown, at the sides, at the back, and how far in from
# the hairline it takes to rise to that.
CUTS = {
    "cropped": (3.0, 2.5, 3.0, 14.0),
    "thin": (3.5, 3.0, 3.5, 20.0),
    "short": (8.0, 6.0, 6.5, 20.0),
    "fringe": (10.0, 8.0, 8.0, 12.0),
    "back": (6.5, 6.5, 9.0, 26.0),
    "parted": (8.5, 8.0, 11.0, 26.0),
}
# Every hat is cut for this skull, so a covered head takes its measures above the brow.
HAT_SKULL = dict(top=104.0, width=73.5, front=89.0, back=-97.0)


class Head:
    def __init__(self, index, covered=False):
        m = MEASURES[index]
        self.index, self.covered = index, covered
        self.male = 1.0 if m["sex"] == "m" else 0.0
        self.grown = self.male * (0.25 if index in CHILDREN else 0.7 if index in (23, 34) else 1.0)
        self.age, self.full, self.beard, self.cut = m["age"], m["full"], m["beard"], m["cut"]
        self.child = index in CHILDREN
        (lx, ly, lr), (rx, ry, rr) = m["iris"]
        self.cx, self.ey = (lx + rx) / 2, (ly + ry) / 2
        # Half by the distance between the pupils and half by the height of the face, so that both
        # may differ from one sitter to the next.
        apart, tall = np.hypot(rx - lx, ry - ly), m["face"][0] - m["crown"]
        scale = 0.5 * (63.0 if self.male else 61.5) / apart + 0.5 * (229.0 if self.male else 219.0) / tall
        if self.child:
            scale = 61.5 / apart
        self.pupils = scale * apart
        # The children were painted wide, for the old projection. Bring them in a little.
        self.sx = scale * (0.90 if index in range(24, 28) else 0.93 if self.child else 1.0)
        self.sy = scale * (1.02 if self.child else 1.0)
        X, Y = self.X, self.Y = (lambda x: (x - self.cx) * self.sx), (lambda y: (self.ey - y) * self.sy)
        self.eyes = [
            dict(
                centre=(X(cx), Y(cy)), iris=r * self.sx,
                outer=(X(cx + e[0]), Y(cy + e[1])), inner=(X(cx + e[2]), Y(cy + e[3])),
                up=Y(cy + e[4]), low=Y(cy + e[5]),
            )
            for (cx, cy, r), e in zip(m["iris"], m["eyes"])
        ]
        n, q = m["nose"], m["mouth"]
        self.tip = (X(n[0]), Y(n[1]))
        self.wings, self.wing_y = (X(n[2]), X(n[3])), Y(n[4])
        self.nostril_y, self.nose_foot = Y(n[5]), Y(n[6])
        self.nose_x, self.nose_w = sum(self.wings) / 2, (self.wings[1] - self.wings[0]) / 2
        self.corners = ((X(q[0]), Y(q[1])), (X(q[2]), Y(q[3])))
        self.mouth_x = (self.corners[0][0] + self.corners[1][0]) / 2
        self.mouth_w = (self.corners[1][0] - self.corners[0][0]) / 2
        self.gap, self.lip_top, self.lip_foot = Y(q[4]), Y(q[5]), Y(q[6])
        self.chin, self.ear_top, self.ear_foot, self.hair_y, self.brow = (Y(v) for v in m["face"])
        self._outline(m)
        self._curves()

    # --- What the painting says about the outline ------------------------------------------

    def _outline(self, m):
        rows = [(y, (b - a) / 2 * self.sx) for y, (a, b) in enumerate(m["outline"]) if a is not None and b is not None]
        y = np.array([self.Y(v) for v, _ in rows])
        w = np.array([v for _, v in rows])
        self.outline = (y[::-1], w[::-1])  # half width by height, upwards
        ears = (y < self.ear_top) & (y > self.ear_foot)
        self.ear_reach = float(np.percentile(w[ears], 92))
        jaw = (y < self.ear_foot - 2) & (y > self.chin + 1)
        self.jaw_rows = np.stack([y[jaw], w[jaw]], 1)
        crown_y = self.Y(m["crown"])
        crown, side, back, _ = CUTS[self.cut]
        if self.covered:
            self.top, self.width = HAT_SKULL["top"], HAT_SKULL["width"]
        else:
            self.top = float(np.clip(crown_y - crown, 96, 114))
            self.width = float(np.clip(self._half(42.0) - side, 69, 77))
        self.hairline = np.array(
            [(d * self.sx, self.Y(m["crown"] + k)) for k, d in enumerate(m["hairline"]) if d > 0 and k % 3 == 0]
        )

    def _half(self, y):
        return np.interp(y, *self.outline)

    # --- The big forms ----------------------------------------------------------------------

    def _curves(self):
        c = self.chin
        cheek = float(np.median(self.jaw_rows[:4, 1]))
        self.cheek = cheek + 1.5
        # The painted outline gives the jaw, except where a neck or a double chin stands behind it.
        usual = curve([0, 0.50, 0.66, 0.80, 0.90, 0.965, 1.0], [1.0, 0.955, 0.86, 0.70, 0.52, 0.33, 0.16])
        start = self.jaw_rows[0, 0] / c
        ys, ws = [], []
        for t in (0.62, 0.72, 0.80, 0.87, 0.93, 0.97, 1.0):
            if t > start + 0.03:
                painted = self.jaw_rows[np.argmin(np.abs(self.jaw_rows[:, 0] - c * t)), 1]
                ys.append(c * t)
                ws.append(min(painted, self.cheek * float(usual(t)) * 1.12))
        w = self.width
        self.half = curve(
            [60, 40, 20, 0, -20, c * start] + ys + [c * 1.03],
            [w, w, w - 1.0, max(self.cheek + 2.0, 67), self.cheek + 1.0, self.cheek] + ws + [ws[-1] * 0.45],
        )
        front = HAT_SKULL["front"] if self.covered else 90.0
        back = HAT_SKULL["back"] if self.covered else -98.0
        self.front_top, self.back_top = front, back
        self.front = curve(
            [60, 40, 18, 4, -12, -28, -46, -60, 0.74 * c, 0.86 * c, 0.95 * c, c, 1.03 * c],
            [front, front, 91, 88, 85.5, 86, 89, 90, 87.5, 86.5, 86, 80, 72],
        )
        self.widest = curve(
            [60, 40, 0, -30, 0.52 * c, 0.62 * c, 0.72 * c, 0.82 * c, 0.92 * c, c],
            [-8, -8, -2, 2, 7, 11, 24, 42, 60, 72],
        )
        # Below the ear the jaw has an edge of its own, from the angle behind the ear down to the chin.
        self.back = curve(
            [60, 40, 20, 0, -20, 0.40 * c, 0.50 * c, 0.60 * c, 0.70 * c, 0.80 * c, 0.90 * c, c],
            [back, back, back + 1.5, -93, -86, -66, -38, -13, 7, 27, 47, 66],
        )
        self.square = curve(
            [60, 40, 0, -40, 0.7 * c, 0.9 * c, c], [2.2, 2.2, 2.3, 2.35, 2.25, 2.05, 2.0]
        )

    def _skull(self, P):
        x, y, f = P.T
        # Below the temples, level by level.
        half = np.maximum(self.half(y), 0.5)
        mid, n = self.widest(y), self.square(y)
        depth = np.maximum(np.where(f > mid, self.front(y) - mid, mid - self.back(y)), 0.5)
        q = (np.abs(x / half) ** n + np.abs((f - mid) / depth) ** n) ** (1 / n)
        d = np.hypot(x, f - mid) * (1 - 1 / np.maximum(q, 1e-6))
        d = np.where(q < 1e-6, -np.minimum(half, depth), d)
        # Above them a dome, measured from its own middle so that a hat can stand off it evenly.
        reach = np.where(f > -8, self.front_top + 8, self.back_top + 8)
        q = (np.abs(x / self.width) ** 2.2 + np.abs((f + 8) / reach) ** 2.2) ** (2.1 / 2.2)
        q = (q + np.abs(np.maximum(y - 40, 0) / (self.top - 40)) ** 2.1) ** (1 / 2.1)
        dome = np.linalg.norm(P - [0, 40, -8], axis=1) * (1 - 1 / np.maximum(q, 1e-6))
        dome = np.where(q < 1e-6, -50.0, dome)
        return -union(-np.where(y > 40, dome, d), y - self.chin * 1.03, 5)

    def _neck(self, P):
        x, y, f = P.T
        size = 0.80 if self.child else 1.0
        half = (44.5 + 6.5 * self.grown + 4 * self.full * (not self.child)) * size
        depth = (41 + 4 * self.grown + 4 * self.full * (not self.child)) * size
        middle = np.interp(-y, [40, 60, 110, 175], [-14, -15, -19, -30])
        half = half + smoothstep(120, 185, -y) * 12
        q = np.hypot(x / half, (f - middle) / depth)
        d = np.where(q < 1e-6, -half, np.hypot(x, f - middle) * (1 - 1 / np.maximum(q, 1e-6)))
        for s in (-1, 1):  # the muscle from behind the ear to the breastbone
            d = union(d, capsule(P, (s * 47 * size, -50, -22), (s * 13, -178, 8), 9.5, 8.5), 9)
        d = union(d, ellipsoid(P, (0, self.chin - 24, 24 * size), (7, 10, 5 + 4.5 * self.grown)), 7)
        return -union(-d, -(y + 45), 8)

    # --- The face ---------------------------------------------------------------------------

    def plain(self, P):
        """The head without a face: the skull, the neck and the fullness of the cheeks and chin."""
        full, male = self.full, self.grown
        d = union(self._skull(P), self._neck(P), 9 + 12 * max(full, 0))
        d = union(d, ellipsoid(P, (0, 0.95 * self.chin, 38), (24, 11, 30)), 14)  # the floor of the mouth
        if full > 0.3 and not self.child:
            d = union(d, ellipsoid(P, (0, self.chin + 2, 42), (40 + 8 * full, 15 + 6 * full, 40)), 26)
        for s in (-1, 1):
            d = union(d, ellipsoid(P, (s * 43, -21, 54), (18, 12, 14.5)), 24)
            if full >= 0:
                r = (20 + 4 * full, 20 + 4 * full, 20 + 5 * full)
                d = union(d, ellipsoid(P, (s * 38, 0.42 * self.chin, 50 + 4 * full), r), 18)
            elif full < -0.25:
                # Hollow, but not ill: the thinnest have the least flesh over the jaw.
                d = carve(d, ellipsoid(P, (s * 51, 0.52 * self.chin, 81 + 6 * full), (15, 19, 17)), 20)
        d = union(d, ellipsoid(P, (self.mouth_x, self.gap + 3, 61), (31, 23, 29.5)), 13)
        return union(d, ellipsoid(P, (0, 0.885 * self.chin, 73), (15 + 3 * male, 11, 16)), 10)

    def _face(self, P, nose=True):
        a, male = self.age, self.grown
        d = self.plain(P)
        for s in (-1, 1):
            b, r = self.brow, 3.0 + 3.2 * male
            d = union(d, capsule(P, (s * 9, b - 3, 85 + 2 * male), (s * 30, b + 1, 81 + 1.5 * male), r + 3, r + 2.5), 12)
            d = union(d, capsule(P, (s * 30, b + 1, 81 + 1.5 * male), (s * 49, b - 5, 64), r + 2.5, r), 12)
        for eye in self.eyes:
            x, y = eye["centre"]
            d = carve(d, ellipsoid(P, (x + 2 * np.sign(x), y + 3, 92), (21, 13.5, 14.5 + 1.5 * a)), 13)
        if nose:
            d = self._nose(P, d)
        d = d - self._lips(P)
        for s, wing, corner in zip((-1, 1), self.wings, self.corners):
            # The fold from the nose past the corner of the mouth, deeper with the years. It is laid
            # into the skin wherever that is, or it would cut a slit through a full cheek.
            line = np.array([
                (wing + s * 3.0, self.wing_y + 4), (corner[0] + s * 5, 0.55 * (self.wing_y + corner[1])),
                (corner[0] + s * 7.5, corner[1] - 3),
            ])
            off = np.full(len(P), 1e3)
            for p, q in zip(line, line[1:]):
                t = np.clip((P[:, :2] - p) @ (q - p) / ((q - p) @ (q - p)), 0, 1)
                off = np.minimum(off, np.linalg.norm(P[:, :2] - p - t[:, None] * (q - p), axis=1))
            ends = smoothstep(line[2, 1] - 5, line[2, 1] + 5, P[:, 1])
            d = d + (0.7 + 1.9 * a) * np.exp(-((off / (3.2 + 1.3 * a)) ** 2)) * ends * smoothstep(55, 70, P[:, 2])
        if a > 0.6:  # the jowls of the old
            for s in (-1, 1):
                d = union(d, ellipsoid(P, (s * 33, 0.80 * self.chin, 56), (9, 11, 12)), 14)
        return d

    def _nose(self, P, d):
        x, tip_y, w = self.nose_x, self.tip[1], self.nose_w
        reach = 106.5 + 3.0 * self.grown + 1.5 * self.age - (7.5 if self.child else 0)
        r = float(min(0.46 * w + 1.0, 0.72 * (tip_y - self.nose_foot))) * (0.88 if self.child else 1.0)
        d = union(d, capsule(P, (x * 0.3, 5.0, 84 + 1.5 * self.grown - 2.5 * self.child), (x, tip_y + 4, reach - r + 0.5), 5.2 + 0.6 * self.grown, r - 1.2), 7)
        d = union(d, ellipsoid(P, (x, tip_y + 0.6, reach - r), (r + 0.8, r, r)), 5.0)
        for s, wing in zip((-1, 1), self.wings):
            d = union(d, ellipsoid(P, (wing - s * 5.6, self.wing_y + 0.8, reach - 18.0), (6.0, 6.2, 11.0)), 5.0)
            # Flesh between the tip and the wing, over the nostril.
            d = union(d, ellipsoid(P, (x + s * 0.52 * w, self.wing_y + 1.6, reach - 14.0), (0.30 * w, 5.4, 8.0)), 4.0)
        d = union(d, capsule(P, (x, self.nose_foot + 4.6, 91), (x, tip_y - 2, reach - 8), 3.0, 3.8), 5)
        for s in (-1, 1):
            d = carve(d, ellipsoid(P, (x + s * 0.42 * w, self.nostril_y - 2.6, reach - 13.0), (2.8, 2.0, 4.5)), 4.0)
        return d

    def nose_edge(self):
        """Where the nose leaves the face: from the bridge down one side, round the foot and up the other."""
        r = np.arange(3.0, 30.0, 0.3)

        def last(centre, way):
            """How far from each centre the nose reaches along each way."""
            P = centre[:, None] + way[:, None] * r[None, :, None]
            O = np.column_stack([P.reshape(-1, 2), np.zeros(P.shape[0] * len(r))])
            ahead = np.tile([0, 0, 1.0], (len(O), 1))
            with_it = cast(self._face, O, ahead, 125, 50, 50, 8)
            without = cast(lambda p: self._face(p, False), O, ahead, 125, 50, 40, 8)
            on = (with_it - without).reshape(len(centre), -1) > 2.5
            return np.array([r[row][-1] if row.any() else r[0] for row in on])

        hub = np.array([self.nose_x, self.wing_y + 3.0])
        turns = np.radians(np.linspace(-180, 0, 17))
        way = np.column_stack([np.cos(turns), np.sin(turns)])
        reach = last(np.tile(hub, (len(turns), 1)), way)
        reach = np.median(np.stack([np.roll(np.pad(reach, 1, "edge"), k)[1:-1] for k in (-1, 0, 1)]), axis=0)
        foot = hub + way * reach[:, None]
        ys = np.linspace(-7.0, hub[1], 7)[:-1]
        sides = []
        for s, end in ((-1, foot[0]), (1, foot[-1])):
            k = np.clip((9 - ys) / (9 - self.wing_y), 0, 1)
            middle = np.column_stack([self.nose_x * k, ys])
            x = last(middle, np.tile([float(s), 0.0], (len(ys), 1)))
            x = np.maximum.accumulate(x)  # it only widens on the way down
            sides.append(middle + np.column_stack([s * np.minimum(x, abs(end[0] - self.nose_x) + 1), 0 * ys]))
        edge = np.concatenate([sides[0], foot, sides[1][::-1]])
        # Evenly spaced and a little smoothed, or the corners over the wings would cross themselves.
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(edge, axis=0), axis=1))])
        t = np.linspace(0, s[-1], int(s[-1] / 2.3))
        edge = np.column_stack([np.interp(t, s, edge[:, k]) for k in (0, 1)])
        for _ in range(2):
            edge[1:-1] = 0.25 * edge[:-2] + 0.5 * edge[1:-1] + 0.25 * edge[2:]
        return edge

    def gap_at(self, x):
        """Height of the line between the lips."""
        t = (x - self.mouth_x) / self.mouth_w
        corner = np.where(t < 0, self.corners[0][1], self.corners[1][1])
        return self.gap + (corner - self.gap) * np.minimum(np.abs(t), 1.3) ** 2

    def lips_at(self, t):
        """Height of the upper and depth of the lower lip at -1..1 across the mouth."""
        t = np.clip(np.abs(t), 0, 1)
        up = max(self.lip_top - self.gap, 1.5) * (1 - t**1.9) ** 0.8
        up = up * (1 + 0.16 * np.exp(-(((t - 0.24) / 0.13) ** 2)) - 0.06 * np.exp(-((t / 0.09) ** 2)))
        return up, max(self.gap - self.lip_foot, 2.0) * (1 - t**2.4) ** 0.75

    def _lips(self, P):
        x, y, f = P.T
        t = (x - self.mouth_x) / self.mouth_w
        at = np.clip(np.abs(t), 0, 1)
        gap = self.gap_at(x)
        up, low = self.lips_at(t)
        tall, deep = max(self.lip_top - self.gap, 1.5), max(self.gap - self.lip_foot, 2.0)
        over, under = (y - gap) / np.maximum(up + 0.25, 0.6), (gap - y) / np.maximum(low + 0.25, 0.6)
        rise = np.sin(np.pi / 2 * np.clip(over, 0, 1) ** 0.55) * np.exp(-np.clip(over - 1, 0, None) * tall / 7)
        rise = np.where(over >= 0, rise * (1 + 0.35 * np.exp(-(((over - 0.55) / 0.35) ** 2))), 0)
        pout = np.where(under >= 0, np.sin(np.pi * np.clip(under, 0, 1) ** 0.62), 0)
        thick_up, thick_low = np.clip(tall / 8, 0.35, 1.15), np.clip(deep / 10, 0.35, 1.1)
        h = 4.2 * thick_up * rise * (1 - at**2.5) + 4.8 * thick_low * pout * (1 - at**2.2)
        h -= (1.3 + 0.4 * thick_low) * np.exp(-((np.abs(y - gap) / 1.7) ** 1.5)) * np.clip(1.12 - at**4, 0, 1)
        for cx, cy in self.corners:
            h -= 1.8 * np.exp(-(((x - cx) / 4.5) ** 2) - ((y - cy) / 4.0) ** 2)
        h -= 2.4 * np.exp(-(((x - self.mouth_x) / 16) ** 2) - ((y - (self.lip_foot - 5.5)) / 5.0) ** 2)
        # The groove from the nose to the bow of the lip, and the ridges beside it.
        g = np.clip((y - self.lip_top) / max(self.nose_foot - self.lip_top, 2), -0.3, 1.2)
        h -= 1.1 * np.exp(-(((x - self.mouth_x) / 2.6) ** 2) - ((g - 0.45) / 0.45) ** 2)
        for s in (-1, 1):
            h += 0.7 * np.exp(-(((x - self.mouth_x - s * 4.6) / 2.2) ** 2) - ((g - 0.35) / 0.45) ** 2)
        fade = np.exp(-(np.clip(np.abs(t) - 0.92, 0, 9) ** 2) / 0.02)
        return h * fade * smoothstep(60, 75, f)

    LID = np.array([18.0, 15.5, 15.4])
    EYE_F = 63.4

    def field(self, P):
        """The skin: the face with the lids drawn over the eyes."""
        d = self._face(P)
        for eye in self.eyes:
            x, y = eye["centre"]
            d = union(d, ellipsoid(P, (x, y - 0.5, self.EYE_F), self.LID), 5)
        return d

    # --- Hair -------------------------------------------------------------------------------

    def turn(self, P):
        """How far round from the nose a point lies, as an arc on a 70 mm cylinder."""
        return 70 * np.abs(np.arctan2(P[:, 0], P[:, 2] + 5))

    def trace_hairline(self):
        """The painted hairline, then on past the ear to the nape where no portrait shows it."""
        x, y = self.hairline.T
        x = np.minimum(x, 0.97 * np.where(y < 40, self.half(y), self.width))
        O = np.stack([x, y, np.zeros(len(x))], 1)
        f = cast(self.field, O, np.tile([0, 0, 1.0], (len(x), 1)), 130, 2, 65)
        a = self.turn(np.stack([x, y, f], 1))
        # The hair rises just behind its painted edge, so that the brow stays clear of the step.
        up = 3.0 if self.cut in ("short", "fringe") else 1.0
        points = [(0.0, self.hair_y + up)] + [(p + 0.6 * up, q + up) for p, q in zip(a, y) if p > 4 and q > 4]
        end = max(points[-1][0], 72.0)
        if self.male:
            foot = 2.0 if self.child else -20.0
            points += [
                (end + 1.5, 4.0), (max(end + 5, 90), foot), (max(end + 14, 103), foot - 1), (107, self.ear_top - 3),
                (113, self.ear_top - 1), (134, self.ear_top - 6), (143, -26.0), (150, -48.0), (172, -58), (221, -60),
            ]
        else:  # drawn back over the top of the ear
            points += [
                (end + 3, 6.0), (96, self.ear_top - 6), (108, self.ear_top - 15), (132, self.ear_top - 24),
                (145, -42.0), (165, -49), (221, -52),
            ]
        line = np.array(points)
        line[:, 0] = np.maximum.accumulate(line[:, 0] + np.arange(len(line)) * 1e-3)
        return line

    def hair_depth(self, P):
        """Distance in from the hairline, negative on bare skin."""
        if not hasattr(self, "_line"):
            self._line = self.trace_hairline()
        q = np.stack([self.turn(P), P[:, 1]], 1)
        best = np.full(len(q), 1e9)
        for a, b in zip(self._line, self._line[1:]):
            ab = b - a
            t = np.clip(((q - a) @ ab) / max(ab @ ab, 1e-9), 0, 1)
            best = np.minimum(best, np.linalg.norm(q - (a + t[:, None] * ab), axis=1))
        over = q[:, 1] > np.interp(q[:, 0], *self._line.T)
        return np.where(over, best, -best)

    def hair(self, P):
        """How thick the hair lies over each point of the scalp."""
        crown, side, back, rise = CUTS[self.cut]
        x, y, f = P.T
        r = np.linalg.norm(np.stack([x, np.maximum(y - 20, 0), f + 8], 1), axis=1)
        up, out, behind = np.maximum(y - 20, 0) / r, np.abs(x) / r, np.maximum(-(f + 8), 0) / r
        rows = np.maximum(y, self.ear_top + 2)
        skull = np.where(rows > 40, self.width * np.sqrt(np.clip(1 - ((rows - 40) / (self.top - 40)) ** 2, 0, 1)), self.width)
        painted = np.clip(self._half(rows) - skull, 0.7 * side, 2.2 * side + 2)
        w = np.stack([up**2, out**2, behind**2, np.maximum(f + 8, 0) ** 2 / r**2], 1)
        w /= w.sum(1, keepdims=True)
        thick = w @ np.array([crown, 0, back, crown]) + w[:, 1] * painted
        # Full almost at once over the brow, but thinned out down the sides and to the nape.
        low = smoothstep(62, 95, self.turn(P)) * smoothstep(45, 10, y)
        t = np.clip(self.hair_depth(P) / (rise * (1 - low) + max(34.0, rise) * low), 0, 1)
        if not self.male:
            low = low * 0.5  # a woman's hair keeps its body down to the ear
        thick = thick * (np.sqrt(1 - (1 - t) ** 2) * (1 - low) + smoothstep(0, 1, t) * low)
        if self.cut == "parted":
            thick = thick * (1 - 0.6 * np.exp(-((x / 3.0) ** 2)) * smoothstep(-45, -20, f))
        if self.covered:
            thick = np.minimum(thick, 1.0 + 3.0 * smoothstep(38, 22, y))
        return thick

    def beard_depth(self, P):
        """0..1 over the jaw and the lip of a bearded man."""
        x, y, f = P.T
        if not self.beard:
            return np.zeros(len(P))
        a = self.turn(P)
        cheek = np.interp(a, [0, 30, 60, 85, 110], [self.nose_foot, self.nose_foot - 4, self.gap + 4, -28, -20])
        jaw = smoothstep(0, 10, cheek - y) * smoothstep(118, 104, a) * smoothstep(self.chin - 26, self.chin - 8, y)
        lips = np.exp(-np.clip(np.abs((x - self.mouth_x) / self.mouth_w), 0, 9) ** 4)
        up, low = self.lips_at((x - self.mouth_x) / self.mouth_w)
        gap = self.gap_at(x)
        bare = lips * smoothstep(-low - 3, -low, y - gap) * smoothstep(up + 2.5, up, y - gap)
        return jaw * (1 - bare)

    def growth(self, P):
        return self.hair(P) + self.beard * 5.0 * self.beard_depth(P) * (0.35 + 0.65 * smoothstep(self.gap, self.chin, P[:, 1]))
