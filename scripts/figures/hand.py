"""A hand: palm, four fingers and a thumb in one skin. Millimetres from the wrist.

Modelled as the wearer's left with its palm turned forward and the thumb out, as the rig holds it.
At rest the fingers are half closed and the hand is rolled a little in, for no one stands with his
palms to the front. A hand that is doing something (`BUSY`) is not rolled: the pose turns the palm.

Near by, the flesh of the palm goes over into the fingers: what lies round their roots is laid on the
soft union (`Flesh`) of the palm and the first bone of each. Beyond that bone a finger is a tube.
Further off the hand is a palm and three tubes stuck into it.
"""

import numpy as np

from field import capsule, cast, curve, ellipsoid, gradient, smoothstep, union
from surface import Mesh, face_normals, grid

ROLL = np.radians(24)
# The pieces of the picture (`skin_paint.py`), x0 y0 x1 y1 of 256.
PALM, FINGER = (0, 0, 148, 256), (148, 0, 256, 256)
# Half the breadth of the hand from the wrist to the roots of the fingers.
HALF = curve([-103, -100, -92, -80, -66, -50, -32, -14, 0, 12, 20], [6, 28, 37, 40, 40.5, 38.5, 34.5, 30, 27, 21, 3])
DEEP = curve([20, 12, 0, -14, -32, -50, -66, -80, -92, -100, -103], [3, 17, 20, 20, 18.5, 16.5, 15, 13.5, 12, 9, 3])
# The same without the fingers, for a palm that they grow out of.
BROAD = curve([-99, -96, -90, -80, -66, -50, -32, -14, 0, 12, 20], [8, 27, 37, 40, 40.5, 38.5, 34.5, 30, 27, 21, 3])
THICK = curve([-99, -96, -90, -80, -66, -50, -32, -14, 0, 12, 20], [3, 7.5, 11, 13, 15, 16.5, 18.5, 20, 20, 17, 3])


def picture(box, u, v):
    x0, y0, x1, y1 = box
    u, v = np.broadcast_arrays(u, v)
    return np.column_stack([x0 + 2 + np.ravel(u) * (x1 - x0 - 4), y0 + 2 + np.ravel(v) * (y1 - y0 - 4)]) / 256



# From the thumb's side: where a finger leaves the palm (x, y), its length, its thickness, how it
# fans out, and the bend of its three joints in degrees.
FINGERS = (
    (27.5, -86, 72, 8.8, 4.0, (12, 20, 12)),
    (9.5, -90, 80, 9.1, 1.0, (15, 24, 14)),
    (-9.0, -87, 75, 8.6, -2.5, (18, 27, 16)),
    (-26.0, -79, 59, 7.6, -7.0, (20, 30, 18)),
)
# Where the thumb leaves the hand, its length, its thickness, the bend of its joints, how far it
# stands off the hand and how far its pad is turned towards the fingers.
THUMB = ((25, -36, 5), 64, 10.6, (4, 16, 12), 36, -62)


def closed(k, inward=0.0):
    """Finger k of `FINGERS`, shut on the palm."""
    x, y, length, thick, fan, _ = FINGERS[k]
    return x, y, length, thick, fan * 0.3 + inward, (82, 98, 66)


# What the hands of people do that a hand at rest does not. A thumb given by its tip and the way its
# pad looks reaches for that point.
BUSY = {
    # The forefinger out to scratch with, and the thumb over the others.
    "scratching": dict(
        fingers=((27.5, -86, 73.5, 8.8, -1.0, (13, 5, 3)), closed(1), closed(2), closed(3)),
        thumb=((15, -40, 7), 66, 10.6, (4, 16, 24), (3, -82, 46), (-0.2, 0.25, -0.95)),
        ball=15,
    ),
    # A louse between the thumb and the side of the forefinger, the nail outwards. The game wants to
    # know where that nail is: `fingers::nail`.
    "pinching": dict(
        fingers=((27.5, -86, 70, 8.8, 2.0, (46, 72, 44)), closed(1, 2), closed(2), closed(3)),
        thumb=((25, -38, 6), 68, 10.4, (3, 5, 8), (46, -104, 29), (-0.95, -0.1, 0.25)),
    ),
    # Two fingers for an eyelid. The thumb holds the others down.
    "blessing": dict(
        fingers=((28.2, -86, 75.5, 8.3, 1.6, (3, 3, 2)), (8.2, -90, 81, 8.5, 0.0, (3, 3, 2)), closed(2), closed(3)),
        thumb=((14, -40, 7), 67, 10.6, (4, 18, 26), (-6, -82, 45), (-0.2, 0.25, -0.95)),
        ball=15,
    ),
    # Flat under a child in its bands, with a palm thick enough to reach the cloth.
    "holding": dict(
        fingers=tuple((x, y, length, thick, fan * 0.4, (7, 9, 6)) for x, y, length, thick, fan, _ in FINGERS),
        thumb=((25, -36, 5), 64, 10.6, (4, 10, 8), 40, -40),
        deep=1.46,
        back=-1.2,
    ),
    # Shut round a shaft that lies across the palm, 24 mm thick. The game wants to know where the
    # middle of it is: `body::at_work::SHAFT`.
    "gripping": dict(
        fingers=(
            (27.5, -86, 72, 8.8, 0.6, (68, 68, 46)),
            (9.5, -90, 80, 9.1, 0.2, (78, 71, 51)),
            (-9.0, -87, 75, 8.6, -0.4, (71, 70, 48)),
            (-26.0, -79, 59, 7.6, -1.2, (52, 55, 46)),
        ),
        thumb=((22, -38, 7), 66, 10.6, (6, 26, 30), (7, -64, 55), (-0.1, -0.45, -0.9)),
        ball=11,
    ),
    # Loosely round the other hand, a wrist or an arm, by those who stand with their hands together.
    "clasping": dict(
        fingers=(
            (27.5, -86, 72, 8.8, 1.6, (30, 38, 24)),
            (9.5, -90, 80, 9.1, 0.4, (33, 41, 26)),
            (-9.0, -87, 75, 8.6, -0.8, (36, 43, 27)),
            (-26.0, -79, 59, 7.6, -2.6, (38, 44, 28)),
        ),
        thumb=((25, -36, 5), 64, 10.6, (8, 24, 20), 30, -66),
        ball=9.5,
    ),
}


def tube(centres, frames, radii, sides, squash=1.0):
    a = np.linspace(0, 2 * np.pi, sides + 1)
    P = []
    for c, (across, out), r in zip(centres, frames, radii):
        P.append(c + (np.sin(a) * r)[:, None] * across + (np.cos(a) * r * squash)[:, None] * out)
    return np.array(P)


def sheet(P):
    rows, cols = P.shape[:2]
    V, T = P.reshape(-1, 3), grid(rows, cols)
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    middle = np.repeat(P.mean(1), cols, axis=0)
    if (n * (V[T].mean(1) - middle[T].mean(1))).sum() < 0:
        T = T[:, ::-1]
    N = face_normals(V, T).reshape(rows, cols, 3)
    both = N[:, 0] + N[:, -1]
    N[:, 0] = N[:, -1] = both / np.maximum(np.linalg.norm(both, axis=1, keepdims=True), 1e-9)
    return V, T, N.reshape(-1, 3)


SWELL = curve([-0.1, 0.0, 0.22, 0.45, 0.60, 0.76, 0.88, 0.965, 1.0], [1.05, 1.06, 0.98, 1.05, 0.93, 0.97, 0.88, 0.60, 0.10])
BONES = np.array([0.45, 0.31, 0.24])
assert tuple(np.cumsum(BONES)[:2]) == (0.45, 0.76)


def along(base, length, fan, bends, t):
    """Where a finger is after the part t of its length, which way it goes there, across and out."""
    lean, at, angle, s = np.radians(fan), np.array(base, float), np.radians(bends[0]), t * length
    for k, bone in enumerate(BONES * length):
        step = min(s, bone) if k < 2 else s
        d = np.array([np.sin(lean), -np.cos(angle), np.sin(angle)])
        d /= np.linalg.norm(d)
        at = at + d * step
        s -= step
        if s <= 1e-6 or k == 2:
            break
        angle += np.radians(bends[k + 1])
    palm = np.array([0.0, np.sin(angle), np.cos(angle)])
    across = np.cross(d, palm)
    return at, d, across / np.linalg.norm(across), palm


def girdle(base, length, thick, fan, bends, t):
    """Eight places round a finger, each where its own t tells. On the inside of a bent joint the flesh of
    the two bones meets in the plane half way between them, and does not go through it."""
    out, ends = [], np.cumsum(BONES)
    for q, w in zip(np.broadcast_to(t, 8), np.arange(8) * np.pi / 4):
        r, half = thick * SWELL(q), np.radians(bends[1:]) / 2
        inward = 0.94 * r * max(np.cos(w), 0)
        if q in ends[:2]:
            k = int(q == ends[1])
            at, _, across, _ = along(base, length, fan, bends, q)
            before, after = (along(base, length, fan, bends, q + e)[3] for e in (-1e-3, 1e-3))
            palm = (before + after) / np.linalg.norm(before + after)
            lift = inward / np.cos(half[k]) + 0.94 * r * min(np.cos(w), 0)
            out.append(at + r * np.sin(w) * across + lift * palm)
            continue
        k, crease = int(np.searchsorted(ends, q)), inward * np.tan(half) + 0.6
        s = q * length
        if k > 0:
            s = max(s, ends[k - 1] * length + crease[k - 1])
        if k < 2:
            s = min(s, ends[k] * length - crease[k])
        at, _, across, palm = along(base, length, fan, bends, s / length)
        out.append(at + r * (np.sin(w) * across + 0.94 * np.cos(w) * palm))
    return np.array(out)


def finger(base, length, thick, fan, bends):
    """Three bones in one tube of five sides, for a hand that is further off."""
    t = np.array([-0.08, 0.35, 0.7, 0.93, 1.0])
    out, frames = [], []
    for q in t:
        at, _, across, palm = along(base, length, fan, bends, q)
        out.append(at)
        frames.append((across, palm))
    P = tube(out, frames, thick * SWELL(t), 5, 0.94)
    V, T, N = sheet(P)
    a = np.linspace(0, 2 * np.pi, P.shape[1])
    c = 1 - 0.22 * smoothstep(0.35, -0.05, t)[:, None] * np.abs(np.sin(a))
    return V, T, N, np.repeat(c.reshape(-1, 1), 3, 1), picture(FINGER, a / (2 * np.pi), (t[:, None] + 0.1) / 1.1)


def thumb_frame(base, length, thick, bends, *how):
    """Turns a thumb that hangs straight down to where it is to be."""
    if np.ndim(how[0]) == 0:
        q, w = np.radians(how[0]), np.radians(how[1])
        out = np.array([[np.cos(q), -np.sin(q), 0], [np.sin(q), np.cos(q), 0], [0, 0, 1]])
        turn = np.array([[np.cos(w), 0, np.sin(w)], [0, 1, 0], [-np.sin(w), 0, np.cos(w)]])
        return out @ turn

    # Lay the line from root to tip on the way to the point, and turn the pad as told.
    def frame(way, pad):
        way = np.array(way, float) / np.linalg.norm(way)
        pad = np.array(pad, float) - way * np.dot(pad, way)
        pad /= np.linalg.norm(pad)
        return np.column_stack([np.cross(way, pad), way, pad])

    tip, _, across, palm = along((0, 0, 0), length, 0, bends, 1.0)
    tip = tip + palm * 0.094 * thick
    end = np.radians(sum(bends))
    return frame(np.subtract(how[0], base), how[1]) @ frame(tip, (0, np.sin(end), np.cos(end))).T


def joined(parts):
    base = np.cumsum([0] + [len(p[0]) for p in parts])
    T = np.concatenate([p[1] + b for p, b in zip(parts, base)])
    return [np.concatenate([p[0] for p in parts]), T, *(np.concatenate([p[i] for p in parts]) for i in (2, 3, 4))]


def far_hand():
    """The palm, two broad fingers for the four, and the thumb."""
    y = np.array([20, 0, -45, -88, -103])
    half, deep = HALF(y), DEEP(y)
    a = np.linspace(0, 2 * np.pi, 9)
    P = []
    for h, b, d in zip(y, half, deep):
        s, k = np.sin(a), np.cos(a)
        x = b * np.sign(s) * np.abs(s) ** 0.8
        f = d * np.sign(k) * np.abs(k) ** 0.85
        f = f + np.where(k > 0, balls(x, h) * k, 0) - 1.5
        P.append(np.column_stack([x, np.full(len(a), float(h)), f]))
    V, T, N = sheet(np.array(P))
    c = np.ones((len(V), 3))
    c *= (1 - 0.14 * smoothstep(-80, -98, V[:, 1]))[:, None]
    parts = [(V, T, at_wrist(V, N), c, picture(PALM, a / (2 * np.pi), (20 - y[:, None]) / 123))]
    parts.append(finger((18, -88, -1.0), 76, 15.5, 2, (14, 22, 13)))
    parts.append(finger((-17, -83, -1.0), 68, 14.5, -4, (19, 28, 17)))
    base, length, thick, bends, *how = THUMB
    M = thumb_frame(base, length, thick, bends, *how)
    V, T, N, c, uv = finger((0, 0, 0), length, thick, 0, bends)
    parts.append((V @ M.T + base, T, N @ M.T, c, uv))
    return joined(parts)


def balls(x, y, ball=8.5):
    """How far the ball of the thumb and the heel of the hand stand out on the palm."""
    return ball * np.exp(-(((x - 20) / 15) ** 2) - ((y + 34) / 24) ** 2) + 5.5 * np.exp(-(((x + 20) / 13) ** 2) - ((y + 42) / 26) ** 2)


def at_wrist(V, N):
    """Closed at the wrist, but shaded as if it went on into the arm."""
    N = N.copy()
    N[:, 1] *= smoothstep(8, -16, V[:, 1])
    return N / np.linalg.norm(N, axis=1, keepdims=True)


class Flesh:
    """How far a place is from the skin round the palm and the roots of the fingers."""

    SOFT, WEB, CROTCH = 7.0, 3.0, 11.0

    def __init__(self, fingers, thumb, deep=1.0, ball=8.5, back=1.5):
        self.deep, self.ball, self.back = deep, ball, back
        # The palm ends with the fingers, sooner under the little one.
        x, y = np.array([(f[0], f[1]) for f in FINGERS[::-1]]).T
        self.end = curve([-45, *x, 45], [y[0], *y, y[-1]])
        self.first = []
        for bx, by, length, thick, fan, bends in fingers:
            base = np.array([bx, by, -1.0])
            at, *_ = along(base, length, fan, bends, 0.45)
            self.first.append((base, at, thick * 1.04, thick * 0.98))
        base, length, thick, bends, *how = thumb
        M = thumb_frame(base, length, thick, bends, *how)
        self.thumb = [M @ along((0, 0, 0), length, 0, bends, t)[0] + base for t in (-0.1, 0.45, 0.76)], thick

    def level(self, P):
        x, y, f = P.T
        y = y - (self.end(x) + 89) * smoothstep(-40, -84, y)
        b, d = BROAD(y), THICK(y) * self.deep
        d = np.where(f + self.back > 0, d + balls(x, y, self.ball), d)
        return ((np.abs(x) / b) ** 2.5 + (np.abs(f + self.back) / d) ** 2.3) ** 0.42

    def palm(self, P):
        g, h = self.level(P), 0.5
        slope = np.stack([self.level(P + e) - self.level(P - e) for e in np.eye(3) * h], 1) / (2 * h)
        return (g - 1) / np.maximum(np.linalg.norm(slope, axis=1), 0.02)

    def finger(self, P, k):
        a, b, ra, rb = self.first[k]
        return union(capsule(P, a, b, ra, rb), ellipsoid(P, a + [0, 1.5, -2.2], (9.4, 11, 9.4)), 4)

    def with_finger(self, P, k):
        return union(self.palm(P), self.finger(P, k), self.SOFT)

    def __call__(self, P):
        palm = self.palm(P)
        d = None
        for k in range(len(self.first)):
            one = union(palm, self.finger(P, k), self.SOFT)
            d = one if d is None else union(d, one, self.WEB)
        (a, b, c), r = self.thumb
        bone = union(capsule(P, a, b, r * 1.05, r * 1.0), capsule(P, b, c, r * 1.0, r * 0.95), 3)
        return union(d, bone, self.CROTCH)

    def onto(self, P, rounds=4, outwards=False):
        """The places moved to the skin. With `outwards` only those that lie under it."""
        for _ in range(rounds):
            d = self(P)
            if outwards:
                d = np.minimum(d, 0)
            P = P - np.clip(d, -4, 4)[:, None] * gradient(self, P)
        return P


# The columns round the palm from the middle of it towards the thumb, by where they go at the
# fingers: the middle of a finger, or between two of them. `True` is on the back.
COLUMNS = (
    (0.25, 0), (9.5, 0), (18.5, 0), (27.5, 0), (34.5, 0), (40.0, None), (34.5, 1), (27.5, 1), (18.5, 1), (9.5, 1),
    (0.25, 1), (-9.0, 1), (-17.5, 1), (-26.0, 1), (-32.5, 1), (-40.0, None), (-32.5, 0), (-26.0, 0), (-17.5, 0), (-9.0, 0),
)
# Which of them each finger has round its root, as its own rings go: from the middle of the pad
# towards the little finger. The three after the columns are the webs between the fingers.
ROOTS = ((3, 2, 20, 8, 7, 6, 5, 4), (1, 0, 21, 10, 9, 8, 20, 2), (19, 18, 22, 12, 11, 10, 21, 0), (17, 16, 15, 14, 13, 12, 22, 18))
ROWS = (20, 12, 2, -14, -32, -50, -66)
STATIONS = (0.25, 0.40, 0.45, 0.52, 0.68, 0.76, 0.82, 0.90, 0.965)


class Skin:
    """Corners and the fields between them. A field knows where in the picture each of its corners is,
    for where the palm goes over into a finger the two have a corner in common, but not a picture."""

    def __init__(self):
        self.P, self.c, self.free, self.T, self.uv, self.beside = [], [], [], [], [], []

    def add(self, points, shade, free):
        first = len(self.P)
        self.P.extend(np.asarray(points, float))
        self.c.extend(np.broadcast_to(shade, len(points)))
        self.free.extend([free] * len(points))
        self.beside.extend([] for _ in points)
        return list(range(first, first + len(points)))

    def field(self, *corners):
        """Three or four corners, each (number, its place in the picture)."""
        for n in range(len(corners) - 2):
            three = (corners[0], corners[n + 1], corners[n + 2])
            self.T.append([i for i, _ in three])
            self.uv.append([at for _, at in three])
        for (i, _), (j, _) in zip(corners, corners[1:] + corners[:1]):
            self.beside[i].append(j)
            self.beside[j].append(i)

    def round(self, one, two, at, to, skip=(), back=True):
        """A band between two closed rows. `at` and `to` give the picture of place j in each. The palm
        counts round one way and the fingers the other, `back`."""
        n = len(one)
        for j in range(n):
            i = (j + 1) % n
            if not {one[j], two[j], two[i], one[i]} & set(skip):
                four = ((one[j], at(j)), (two[j], to(j)), (two[i], to(j + 1)), (one[i], at(j + 1)))
                self.field(*(four[::-1] if back else four))

    def even_out(self, flesh, rounds):
        """Draw the loose corners out over the flesh as cloth would lie."""
        P = np.array(self.P)
        loose = [i for i, free in enumerate(self.free) if free and self.beside[i]]
        for _ in range(rounds):
            P[loose] = flesh.onto((P[loose] + np.array([P[self.beside[i]].mean(0) for i in loose])) / 2, 2)
        self.P = list(P)

    def cut(self):
        """Triangles that face out, with a normal for each corner and its own corners for each picture."""
        P, T, uv = np.array(self.P), np.array(self.T), np.array(self.uv)
        n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
        if (P[T[:, 0]] * n).sum() < 0:
            T, uv, n = T[:, ::-1], uv[:, ::-1], -n
        N = np.zeros_like(P)
        for i in range(3):
            np.add.at(N, T[:, i], n)
        N[np.linalg.norm(N, axis=1) < 1e-9] = [0, 0, 1]  # a corner that no field has
        N = at_wrist(P, N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9))
        keys = np.column_stack([T.ravel(), np.round(uv.reshape(-1, 2) * 65535)])
        _, first, which = np.unique(keys, axis=0, return_index=True, return_inverse=True)
        of = T.ravel()[first]
        c = np.repeat(np.array(self.c, float)[of, None], 3, 1)
        return P[of], which.reshape(-1, 3), N[of], c, uv.reshape(-1, 2)[first]


def near_hand(shape):
    """One skin: twenty columns up the palm, which part round the roots of the fingers."""
    fingers, thumb = shape.get("fingers", FINGERS), shape.get("thumb", THUMB)
    flesh, skin = Flesh(fingers, thumb, **{k: shape[k] for k in ("deep", "ball", "back") if k in shape}), Skin()
    cols = len(COLUMNS)
    across = np.array([x / 40.0 for x, _ in COLUMNS])
    side = np.array([0 if back is None else -1 if back else 1 for _, back in COLUMNS])
    # Where the picture has the columns: it was drawn round a palm with rounded edges.
    a = np.arcsin(np.sign(across) * np.abs(across) ** 1.25)
    a = np.where(side < 0, np.pi - a, a) % (2 * np.pi)
    a = np.append(np.where(np.arange(cols) == 0, 0.0, a), 2 * np.pi)
    palm_at = lambda y: lambda j: tuple(picture(PALM, a[j] / (2 * np.pi), (20 - y) / 123)[0])
    on_finger = lambda t: lambda j: tuple(picture(FINGER, j / 8, (np.broadcast_to(t, 8)[j % 8] + 0.1) / 1.1)[0])

    def level(y):
        """A row over the palm, each corner found from within."""
        y = np.full(cols, float(y))
        start = np.column_stack([np.where(side == 0, 0, BROAD(y) * across), y, np.full(cols, -flesh.back)])
        way = np.column_stack([np.where(side == 0, np.sign(across), 0), 0 * y, side])
        return start + way * cast(flesh.palm, start, way, far=60.0)[:, None]

    rows = [skin.add(level(y), 1.0, y < -10) for y in ROWS]

    # Each finger leaves the palm by a ring that stands half way between the two.
    turn = np.arange(8) * np.pi / 4
    ring, count, hubs = np.zeros((cols + 3, 3)), np.zeros(cols + 3), []
    for k, (x, y, length, thick, fan, bends) in enumerate(fingers):
        hub, d, sideways, out = along((x, y, -1.0), length, fan, (bends[0] / 2, 0, 0), 8.5 / length)
        way, start = np.sin(turn)[:, None] * sideways + np.cos(turn)[:, None] * out, np.repeat(hub[None], 8, 0)
        at = hub + way * cast(lambda p: flesh.with_finger(p, k), start, way, far=30.0)[:, None]
        for place, j in zip(at, ROOTS[k]):
            ring[j] += place
            count[j] += 1
        hubs.append((hub, d))
    for k in range(3):
        (p, d), (q, e) = hubs[k], hubs[k + 1]
        ring[cols + k], count[cols + k] = (p + q) / 2 + (d + e) / 2 * 3.0 + [0, 0, 1.5], 1
    ring /= count[:, None]
    between = np.isin(np.arange(cols), (0, 2, 8, 10, 12, 18))
    rows.append(skin.add(flesh.onto((np.array(skin.P)[rows[-1]] + ring[:cols]) / 2), np.where(between, 0.97, 1.0), True))
    dark = np.append(np.where(between, np.where(side > 0, 0.84, 0.90), 0.95), [0.68] * 3)
    root = skin.add(ring, dark, True)
    rows.append(root[:cols])

    # The thumb takes the place of the four fields round the corner next to where it comes out.
    base, length, thick, bends, *how = thumb
    M = thumb_frame(base, length, thick, bends, *how)

    def thumb_ring(t):
        return girdle((0, 0, 0), length, thick, 0, bends, t) @ M.T + base

    steps = np.linspace(-0.1, 0.5, 31)
    inside = np.array([flesh.palm(thumb_ring(t)) < 3.0 for t in steps])
    middle = np.array([thumb_ring(t).mean(0) for t in steps])
    leaves = middle[np.argmax(flesh.palm(middle) > -2.0)]
    P = np.array(skin.P)
    r, q = min(((r, q) for r in (4, 5) for q in range(cols)), key=lambda c: np.linalg.norm(P[rows[c[0]][c[1]]] - leaves))
    hole = [(r + i, q + j) for i, j in ((-1, -1), (-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (0, -1))]
    y = (*ROWS, -80, -95)
    for n in range(len(rows) - 1):
        skin.round(rows[n], rows[n + 1], palm_at(y[n]), palm_at(y[n + 1]), (rows[r][q],), back=False)
    # The corner of the hole for each of the thumb's own, the way round that leaves it least twisted.
    near_by = thumb_ring(0.35)
    ways = [[hole[(way * j + off) % 8] for j in range(8)] for way in (1, -1) for off in range(8)]
    hole = min(ways, key=lambda those: np.linalg.norm([P[rows[i][j % cols]] for i, j in those] - near_by, axis=1).sum())
    # Its outer side is out of the palm long before the one towards the fingers.
    starts = np.clip([steps[np.flatnonzero(inside[:, j])[-1]] if inside[:, j].any() else 0 for j in range(8)], 0.10, 0.48)
    # The picture of the palm goes on over the first of it.
    edge = np.array([palm_at(y[i])(j) for i, j in hole])
    over = edge + 0.45 * (np.array(palm_at(y[r])(q)) - edge)
    last, before = [rows[i][j % cols] for i, j in hole], lambda j: tuple(edge[j % 8])
    for n, t in enumerate((starts, (starts + 0.60) / 2, *STATIONS[4:])):
        at = thumb_ring(t)
        corners = skin.add(flesh.onto(at, outwards=True) if n < 2 else at, 0.96 if n == 0 else 1.0, n < 2)
        skin.round(last, corners, before, (lambda j: tuple(over[j % 8])) if n == 0 else on_finger(t))
        last, before = corners, on_finger(t)
    tips = [(last, M @ along((0, 0, 0), length, 0, bends, 1.0)[0] + base)]

    for k, (x, y, length, thick, fan, bends) in enumerate(fingers):
        last, before = [root[j] for j in ROOTS[k]], 0.0
        for t in STATIONS:
            low = 1 - 0.14 * smoothstep(0.42, 0.2, t) * np.sin(turn) ** 2
            corners = skin.add(girdle((x, y, -1.0), length, thick, fan, bends, t), low, False)
            skin.round(last, corners, on_finger(before), on_finger(t))
            last, before = corners, t
        tips.append((last, along((x, y, -1.0), length, fan, bends, 1.0)[0]))
    for last, at in tips:
        (tip,) = skin.add([at], 1.0, False)
        end = on_finger(STATIONS[-1])
        for j in range(8):
            skin.field((last[(j + 1) % 8], end(j + 1)), (tip, tuple(picture(FINGER, (j + 0.5) / 8, 1.0)[0])), (last[j], end(j)))
    skin.even_out(flesh, 8)
    return skin.cut()


def hand(detail, male=True, doing=None):
    V, T, N, c, uv = near_hand(BUSY[doing] if doing else {}) if detail == "near" else far_hand()
    turn = 0.0 if doing else ROLL
    s, k = np.sin(turn), np.cos(turn)
    roll = np.array([[k, 0, -s], [0, 1, 0], [s, 0, k]])
    V, N = V @ roll.T, N @ roll.T
    size = np.array([1.0, 1.0, 1.0]) if male else np.array([0.88, 0.94, 0.88])
    V = V * size
    d1, d2, d3 = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]
    T = T[np.linalg.norm(np.cross(d2 - d1, d3 - d1), axis=1) > 0.05]
    return Mesh(V, T, N, uv), c


def mirror(mesh):
    return Mesh(mesh.P * [-1, 1, 1], mesh.T[:, ::-1], mesh.N * [-1, 1, 1], mesh.uv)
