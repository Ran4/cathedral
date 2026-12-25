"""Meshes over the field: rings round the eyes and the mouth, rows across the nose, ears and eyes.

Runs in Blender's Python, for its constrained Delaunay triangulation.
"""

import numpy as np
from mathutils.geometry import delaunay_2d_cdt

import hair
from field import CUTS, Head, cast, gradient, smoothstep

CORE = np.array([0.0, -18.0, 0.0])  # everything on the head and neck can be seen from here
NECK_Y = -172.0

# --- The picture each head is painted on, 512 x 512 --------------------------------------------
SIZE = 512
SKIN_ROWS = 384  # the head unrolled, crown at the top; below it the small patches
V_TOP, V_FOOT = 169.0, NECK_Y
HAIR_BOX = (4, 388, 252, 508)
EAR_BOX = (260, 388, 348, 508)
EYE_BOX = (356, 388, 476, 460)
MOUTH_BOX = (484, 392, 508, 456)
PLAIN_BOX = (356, 468, 508, 508)
AXIS_F = -5.0


def unroll(P):
    """Angle round the head and height, with the dome laid out by its angle of elevation."""
    x, y, f = P[:, 0], P[:, 1], P[:, 2] - AXIS_F
    around = np.arctan2(x, f)
    flat = np.hypot(x, f)
    return around, np.where(y > 20, 20 + 95 * np.arctan2(y - 20, flat), y)


def spread(q):
    """0..1 from the nose to the nape: two thirds of the picture for the front half."""
    return 1.72 * q - 0.72 * q * q


def gather(u):
    return (1.72 - np.sqrt(np.maximum(1.72**2 - 4 * 0.72 * u, 0))) / 1.44


def skin_uv(P, around=None):
    a, v = unroll(P)
    if around is not None:
        a = around
    u = 0.5 + 0.5 * np.sign(a) * spread(np.clip(np.abs(a) / np.pi, 0, 1))
    row = (V_TOP - v) / (V_TOP - V_FOOT) * SKIN_ROWS
    return np.stack([1 + u * (SIZE - 2), np.clip(row, 0.5, SKIN_ROWS - 0.5)], 1) / SIZE


def past_edge(P, around):
    """The same past the right edge of the picture, for what lies just over the seam at the nape."""
    uv = skin_uv(P, around + 2 * np.pi)
    uv[:, 0] = (1 + (1.5 - 0.5 * spread(np.clip(np.abs(around) / np.pi, 0, 1))) * (SIZE - 2)) / SIZE
    return uv


def uv_across(P, T):
    """The picture under places in loose pieces. A piece that crosses the nape goes past the edge."""
    around, _ = unroll(P)
    piece = np.arange(len(P))
    while (piece[T].min(1) < piece[T].max(1)).any():
        np.minimum.at(piece, T, piece[T].min(1)[:, None])
    low, high, ahead = np.full(len(P), 9.0), np.full(len(P), -9.0), np.full(len(P), -999.0)
    np.minimum.at(low, piece, around)
    np.maximum.at(high, piece, around)
    np.maximum.at(ahead, piece, P[:, 2])
    over = ((high - low)[piece] > np.pi) & (around < 0) & (ahead[piece] < AXIS_F)
    uv = skin_uv(P)
    uv[over] = past_edge(P[over], around[over])
    return uv


def box_uv(box, u, v):
    x0, y0, x1, y1 = box
    return np.stack([x0 + np.clip(u, 0, 1) * (x1 - x0), y0 + np.clip(v, 0, 1) * (y1 - y0)], 1) / SIZE


# --- Landmark rings ------------------------------------------------------------------------------


def lid_line(eye, n, up):
    (ox, oy), (ix, iy) = eye["outer"], eye["inner"]
    t = np.linspace(0, 1, n)
    peak = eye["up"] if up else eye["low"]
    y = oy + (iy - oy) * t + (peak - (oy + iy) / 2) * (1 - np.abs(2 * t - 1) ** 2.2)
    return np.stack([ox + (ix - ox) * t, y], 1)


def opening(eye, n):
    return np.concatenate([lid_line(eye, n + 1, True)[:-1], lid_line(eye, n + 1, False)[::-1][:-1]])


class Mesh:
    """Triangles with positions in mm, normals, picture coordinates and how the face moves them.

    move holds, per vertex, how far a closing lid carries it down and forward (mm), how much of
    the jaw it follows, and 1 for the eyeballs, whose picture slides with the gaze.
    """

    def __init__(self, P, T, N, uv, move=None):
        self.P, self.T, self.N, self.uv = np.asarray(P, float), np.asarray(T, int), np.asarray(N, float), np.asarray(uv, float)
        self.move = np.zeros((len(P), 4)) if move is None else move

    @staticmethod
    def join(parts):
        base = np.cumsum([0] + [len(p.P) for p in parts])
        return Mesh(
            np.concatenate([p.P for p in parts]),
            np.concatenate([p.T + b for p, b in zip(parts, base)]),
            np.concatenate([p.N for p in parts]),
            np.concatenate([p.uv for p in parts]),
            np.concatenate([p.move for p in parts]),
        )


def face_normals(P, T):
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    N = np.zeros_like(P)
    for k in range(3):
        np.add.at(N, T[:, k], n)
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)


def grid(rows, cols, wrap=False):
    i = np.arange(rows * cols).reshape(rows, cols)
    j = np.roll(i, -1, 1) if wrap else i[:, 1:]
    i = i if wrap else i[:, :-1]
    a, b, c, d = i[:-1], j[:-1], i[1:], j[1:]
    return np.concatenate([np.stack([a, c, b], -1).reshape(-1, 3), np.stack([b, c, d], -1).reshape(-1, 3)])


class Skin:
    """The points of the head, gathered ring by ring, then triangulated in one go."""

    def __init__(self, head, detail):
        self.head, self.near, self.mid = head, detail == "near", detail == "mid"
        self.P, self.flat, self.edges, self.seen = [], [], [], []
        self.count, self.openings = 0, []

    def _keep(self, P, seen=None):
        self.P.append(P)
        self.seen.append(P if seen is None else seen)
        ids = np.arange(self.count, self.count + len(P))
        self.count += len(P)
        return ids

    def front(self, xy, apart=0.0):
        xy = np.asarray(xy, float).reshape(-1, 2)
        for _, eye in self.openings:
            (ox, oy), (ix, iy) = eye["outer"], eye["inner"]
            t = np.clip((xy[:, 0] - ox) / (ix - ox), 0, 1)
            line, bend = oy + (iy - oy) * t, 1 - np.abs(2 * t - 1) ** 2.2
            up, low = (line + (eye[k] - (oy + iy) / 2) * bend for k in ("up", "low"))
            xy = xy[~((t > 0) & (t < 1) & (xy[:, 1] < up) & (xy[:, 1] > low))]
            if len(xy) == 0:
                return np.zeros(0, int)
        if apart and self.flat:
            old = np.concatenate(self.flat)
            keep = [np.min(np.hypot(old[:, 0] - x, old[:, 1] - y)) > apart for x, y in xy]
            xy = xy[np.array(keep, bool)]
        if len(xy) == 0:
            return np.zeros(0, int)
        O = np.column_stack([xy, np.zeros(len(xy))])
        ahead = np.tile([0, 0, 1.0], (len(xy), 1))
        f = cast(self.head.field, O, ahead, 130, 2, 65)
        # Lips and nose fold back on themselves as seen from the core. For the triangulation the
        # points stand on a head without a face instead, where neighbours keep their order.
        plain = cast(self.head.plain, O, ahead, 130, 2, 45)
        self.flat.append(xy)
        return self._keep(np.column_stack([xy, f]), np.column_stack([xy, plain]))

    def edge_points(self, around, y):
        O = np.column_stack([np.zeros(len(y)), y, np.full(len(y), AXIS_F)])
        D = np.column_stack([np.sin(around), np.zeros(len(y)), np.cos(around)])
        P = O + D * cast(self.head.field, O, D, 130, 5, 60)[:, None]
        self.traced = np.concatenate([getattr(self, "traced", np.zeros((0, 3))), P])
        self._keep(P)

    def round(self, D):
        t = cast(self.head.field, np.tile(CORE, (len(D), 1)), D)
        return CORE + D * t[:, None]

    def ring(self, ids, closed=True):
        nxt = np.roll(ids, -1) if closed else ids[1:]
        self.edges += list(zip(ids if closed else ids[:-1], nxt))

    def gather(self):
        h, near, mid = self.head, self.near, self.mid
        if near:
            for eye in h.eyes:
                c = np.array(eye["centre"])
                ids = self.front(opening(eye, 11))
                self.ring(ids)
                self.openings.append((ids, eye))
                side = np.sign(c[0])
                for k, out in enumerate((1.5, 4.0, 8.0)):
                    p = opening(eye, 11 if k < 2 else 7)
                    v = p - c
                    p = p + v / np.maximum(np.hypot(v[:, 0], 1.25 * v[:, 1]), 1e-6)[:, None] * out * np.array([0.85, 1.0])
                    p[:, 0] = side * np.maximum(side * p[:, 0], 8.5)
                    self.front(p, 0.8 if k == 0 else 1.6)
        elif mid:
            for eye in h.eyes:
                self.front(np.concatenate([opening(eye, 3), [eye["centre"]]]))
        # The lips.
        n = 15 if near else 7 if mid else 3
        t = np.linspace(-1, 1, n)
        x = h.mouth_x + t * h.mouth_w
        self.slit = self.front(np.column_stack([x, h.gap_at(x)]))
        self.ring(self.slit, closed=False)
        t, x = t[1:-1], x[1:-1]
        up, low = h.lips_at(t)
        gap = h.gap_at(x)
        if near:
            for w in (0.22, 0.62, 1.03):
                self.front(np.column_stack([x, gap + np.maximum(up * w, 0.9 * w + 0.35)]), 0.6)
            for w in (0.20, 0.55, 1.03):
                self.front(np.column_stack([x, gap - np.maximum(low * w, 0.9 * w + 0.35)]), 0.6)
            t = np.linspace(-1.12, 1.12, 13)
            x = h.mouth_x + t * h.mouth_w
            arch = np.clip(1 - np.abs(t / 1.13) ** 2.5, 0, 1) ** 0.6
            sag = (np.mean([c[1] for c in h.corners]) - h.gap) * t**2
            self.front(np.column_stack([x, h.gap + (h.lip_top - h.gap + 3.2) * arch + sag]), 1.3)
            self.front(np.column_stack([x, h.gap - (h.gap - h.lip_foot + 3.6) * arch + sag]), 1.3)
        elif mid:
            self.front(np.column_stack([x, gap + np.maximum(up, 1)]), 0.7)
            self.front(np.column_stack([x, gap - np.maximum(low, 1)]), 0.7)
        # The nose, row by row.
        y0, foot = h.tip[1], h.nose_foot
        if near:
            # Two lines along its edge, one on the nose and one on the face, make the edge clean.
            edge = h.nose_edge()
            along = np.gradient(edge, axis=0)
            along /= np.maximum(np.linalg.norm(along, axis=1, keepdims=True), 1e-6)
            out = np.column_stack([along[:, 1], -along[:, 0]])
            out *= np.sign((out * (edge - [h.nose_x, h.wing_y + 3])).sum())
            for off in (-1.1, 0.9):
                self.ring(self.front(edge + out * off, 0.5), closed=False)
            rows = [9, 3, -4, -11, -18, y0 + 7, y0 + 3, y0 - 0.5, y0 - 3.5, (y0 + h.nostril_y) / 2 - 1.5, h.nostril_y - 0.3]
            cols = np.array([0, 0.2, 0.42, 0.64, 0.82, 0.98, 1.16])
        elif mid:
            rows, cols = [8, -8, y0 + 6, y0, h.nostril_y, foot - 1], np.array([0, 0.5, 1.08])
        else:
            rows, cols = [6, y0, foot - 1], np.array([0, 1.0])
        for y in rows:
            k = np.clip((9 - y) / (9 - h.wing_y), 0, 1)
            w = 5.5 + (h.nose_w - 5.5) * k**1.25
            if y < h.wing_y - 3:
                w = h.nose_w * (1 - 0.25 * np.clip((h.wing_y - 3 - y) / 8, 0, 1))
            xs = np.concatenate([-cols[::-1], cols[1:]]) * w + h.nose_x * k
            self.front(np.column_stack([xs, np.full(len(xs), float(y))]), 1.7 if near else 2.0)
        # The rest of the face, evenly.
        space = 7.6 if near else 14.5 if mid else 26.0
        top, y, row, even = h.hair_y + 10, h.chin + 2.5, 0, []
        while y < top:
            lim = 0.84 * (float(h.half(np.array([y]))[0]) if y < 40 else h.width)
            xs = np.arange(-int(lim / space) - 1, int(lim / space) + 2) * space + (row % 2) * space / 2
            even += [(x, y) for x in xs if abs(x) < lim]
            y += space * 0.866
            row += 1
        self.front(even, space * 0.58)
        if near:  # a clean edge where the hair begins, and one where it has risen
            line = h.trace_hairline()
            along = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(line, axis=0).T))])
            s = np.arange(0, along[-1], 9.0)
            q = np.column_stack([np.interp(s, along, line[:, 0]), np.interp(s, along, line[:, 1])])
            d = np.gradient(q, axis=0)
            d /= np.maximum(np.hypot(d[:, 0], d[:, 1]), 1e-6)[:, None]
            for off in (-0.8, 0.45 * CUTS[h.cut][3]):
                p = q + off * np.column_stack([-d[:, 1], d[:, 0]])
                p = p[(p[:, 0] > 52) & (p[:, 0] < 214) & (p[:, 1] < 40)]
                for side in (-1, 1):
                    self.edge_points(side * p[:, 0] / 70, p[:, 1])
        # The skull and the neck, by rings of directions from the core.
        space = 11.5 if near else 21.0 if mid else 33.0
        D, polar = [], 0.03
        while polar < np.pi * 0.93:
            m = max(5, int(2 * np.pi * 95 * np.sin(polar) / space))
            a = (np.arange(m) + 0.5 * (len(D) % 2)) / m * 2 * np.pi
            D.append(np.column_stack([np.sin(polar) * np.sin(a), np.full(m, np.cos(polar)), np.sin(polar) * np.cos(a)]))
            polar += space / 95 * 0.9
        P = self.round(np.concatenate(D))
        half = np.where(P[:, 1] < 40, h.half(P[:, 1]), h.width)
        face = (np.abs(P[:, 0]) < 0.84 * half + space * 0.35) & (P[:, 2] > 5)
        face &= (P[:, 1] > h.chin + 2.5 - space * 0.35) & (P[:, 1] < top + space * 0.2)
        rest = ~face & (P[:, 1] > NECK_Y + 5)
        if near:
            rest &= np.array([np.min(np.linalg.norm(self.traced - p, axis=1)) > 6.0 for p in P])
        self._keep(P[rest])
        m = 20 if near else 12 if mid else 8
        a = np.arange(m) / m * 2 * np.pi
        O = np.column_stack([np.zeros(m), np.full(m, NECK_Y), np.full(m, -29.0)])
        D = np.column_stack([np.sin(a), np.zeros(m), np.cos(a)])
        self.rim = self._keep(O + D * cast(h.field, O, D, 100, 1, 50)[:, None])
        self.ring(self.rim)

    def triangulate(self):
        """Delaunay on the sphere of directions, by way of its stereographic picture from the neck."""
        P = np.concatenate(self.P)
        D = np.concatenate(self.seen) - CORE
        D /= np.linalg.norm(D, axis=1, keepdims=True)
        pole = np.array([0, NECK_Y, -29.0]) - CORE
        pole /= np.linalg.norm(pole)
        e1 = np.array([1.0, 0, 0])
        e2 = np.cross(pole, e1)
        away = 1 - D @ pole
        flat = np.column_stack([D @ e1 / away, D @ e2 / away])
        out = delaunay_2d_cdt([tuple(p) for p in flat], [(int(a), int(b)) for a, b in self.edges], [], 0, 1e-9)
        source = [o[0] if o else -1 for o in out[3]]
        if min(source) < 0:
            raise ValueError(f"head {self.head.index}: the rings cross each other")
        T = np.array([[source[v] for v in f] for f in out[2]])
        within = lambda ids: np.isin(T, ids).all(1)
        T = T[~within(self.rim)]
        for ids, _ in self.openings:
            T = T[~np.isin(T, ids).all(1)]
        n = np.cross(D[T[:, 1]] - D[T[:, 0]], D[T[:, 2]] - D[T[:, 0]])
        turned = (n * D[T].mean(1)).sum(1) < 0
        T[turned] = T[turned][:, ::-1]
        return P, T


def build(index, detail="near", covered=False):
    """One head: skin with the hair and beard raised on it, ears, eyes, and the inside of the mouth."""
    h = Head(index, covered)
    s = Skin(h, detail)
    s.gather()
    P, T = s.triangulate()
    N = gradient(h.field, P, 0.5)
    lift = h.growth(P)
    uv = skin_uv(P)
    move = np.zeros((len(P), 4))
    move[:, 2] = jaw_weight(h, P)
    raised = P + N * lift[:, None]
    parts = []
    # Part the lips: the lower edge gets vertices of its own.
    if detail != "far":
        inner = s.slit[1:-1]
        low = dict(zip(inner.tolist(), range(len(P), len(P) + len(inner))))
        for k in range(len(T)):
            if any(int(v) in low for v in T[k]):
                rest = [v for v in T[k] if v not in s.slit]
                x, y = P[rest if rest else T[k]].mean(0)[:2]
                if y < np.interp(x, P[s.slit, 0], P[s.slit, 1]):
                    T[k] = [low.get(int(v), v) for v in T[k]]
        P, raised, N, uv = (np.concatenate([a, a[inner]]) for a in (P, raised, N, uv))
        move = np.concatenate([move, move[inner]])
        move[inner, 2] = 0.0
        move[len(P) - len(inner) :, 2] = parted(h, P[inner, 0])
    # Hair has its own shading; bare skin takes the normal of the field itself.
    smooth = face_normals(raised, T)
    hairy = np.concatenate([lift, lift[s.slit[1:-1]]]) if len(lift) < len(P) else lift
    w = smoothstep(0.2, 1.5, hairy)
    # A crease finer than the net must not leave one dark corner: there the net's own normal holds.
    # The nose and the lips have points enough of their own.
    x, y, f = raised.T
    used = np.linalg.norm(smooth, axis=1) > 0.5
    rough = smoothstep(0.93, 0.72, (N * smooth).sum(1)) * used
    w = np.maximum(w, rough * np.where((np.abs(x) < 24) & (y > h.lip_foot - 4) & (f > 72), 0, 1))[:, None]
    N = N * (1 - w) + smooth * w
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    if detail == "near":
        blink(h, s, raised, move)
    uv, raised, N, move, T = seam(P, uv, raised, N, move, T)
    parts.append(Mesh(raised, T, N, uv, move))
    if detail == "near":
        for ids, eye in s.openings:
            parts += eyeball(h, eye, raised, N, uv, move, ids)
        parts.append(mouth(h, raised, uv, move, s, low))
    parts += [ear(h, side, detail) for side in (-1, 1)]
    if not covered:
        if hair.has_knot(h):
            parts.append(bun(h, detail))
        for P, T, N, at in hair.plaits(h, detail):
            parts.append(Mesh(P, T, N, box_uv(HAIR_BOX, at[:, 0], at[:, 1])))
        for P, T, N, place in hair.locks(h, detail):
            parts.append(Mesh(P, T, N, uv_across(place, T)))
    return h, Mesh.join(parts)


def seam(P, uv, raised, N, move, T):
    """Double the vertices of triangles that cross the nape, where the picture's edges meet."""
    around, _ = unroll(P)
    a = around[T]
    cross = (a.max(1) - a.min(1)) > np.pi
    extra = {}
    T = T.copy()
    for k in np.where(cross)[0]:
        for j in range(3):
            v = int(T[k, j])
            if around[v] < 0:
                extra.setdefault(v, len(P) + len(extra))
                T[k, j] = extra[v]
    if not extra:
        return uv, raised, N, move, T
    ids = np.array(list(extra))
    more = past_edge(P[ids], around[ids])
    return (
        np.concatenate([uv, more]), np.concatenate([raised, raised[ids]]), np.concatenate([N, N[ids]]),
        np.concatenate([move, move[ids]]), T,
    )


# --- What moves ----------------------------------------------------------------------------------


def jaw_weight(h, P):
    """0 above the lips, 1 on the chin; the jaw turns about an axis just before the ears."""
    x, y, f = P.T
    turn = np.degrees(np.arctan2(-(y + 15), np.maximum(f - 2, 1)))
    gap = np.degrees(np.arctan2(-(h.gap_at(x) + 15), 86))
    soft = smoothstep(gap - 12, gap + 15, turn)
    # The lips part in the middle and hold together at the corners.
    part = parted(h, x)
    below = h.gap_at(x) - y
    hard = (below > 0) * (part + (1 - part) * smoothstep(0, 26, below))
    beside = smoothstep(0.85, 1.6, np.abs(x - h.mouth_x) / h.mouth_w)
    return (hard * (1 - beside) + soft * beside) * smoothstep(10, 55, f)


def parted(h, x):
    """How far the lower lip follows the jaw, along the mouth."""
    return np.sqrt(np.clip(1 - ((x - h.mouth_x) / (0.99 * h.mouth_w)) ** 2, 0, 1))


def lid_f(h, eye, x, y):
    cx, cy = eye["centre"]
    a, b, c = h.LID
    return h.EYE_F + c * np.sqrt(np.clip(1 - ((x - cx) / a) ** 2 - ((y - cy + 0.5) / b) ** 2, 0, 1))


def blink(h, s, P, move):
    for ids, eye in s.openings:
        cx, _ = eye["centre"]
        (ox, oy), (ix, iy) = eye["outer"], eye["inner"]
        lo, hi = min(ox, ix), max(ox, ix)
        near = (P[:, 0] > lo - 9) & (P[:, 0] < hi + 9) & (P[:, 1] < eye["up"] + 13) & (P[:, 1] > eye["low"] - 9) & (P[:, 2] > 50)
        for v in np.where(near)[0]:
            x, y = P[v, 0], P[v, 1]
            t = (x - ox) / (ix - ox)
            tc = np.clip(t, 0, 1)
            bend = 1 - np.abs(2 * tc - 1) ** 2.2
            line = oy + (iy - oy) * tc
            up = line + (eye["up"] - (oy + iy) / 2) * bend
            low = line + (eye["low"] - (oy + iy) / 2) * bend
            meet = low + 0.12 * (up - low)
            beside = np.exp(-((max(lo - x, x - hi, 0) / 3.0) ** 2))
            if y >= (up + low) / 2:
                hold = 1 - smoothstep(0.5, 11.0, y - up)
                to = y + (meet - up) * hold * beside
            else:
                hold = 1 - smoothstep(0.3, 6.0, low - y)
                to = y + (meet - low) * hold * beside
            move[v, 0] = to - y
            move[v, 1] = (lid_f(h, eye, x, to) - lid_f(h, eye, x, y)) * hold * beside


def eyeball(h, eye, P, N, uv, move, ids):
    cx, cy = eye["centre"]
    rows, cols = 6, 10
    xs = np.linspace(-1, 1, cols) * (abs(eye["outer"][0] - eye["inner"][0]) / 2 + 3) + (eye["outer"][0] + eye["inner"][0]) / 2
    ys = np.linspace(eye["up"] + 2.5, eye["low"] - 2.5, rows)
    X, Y = np.meshgrid(xs, ys)
    # The uncut skin already runs over the eye. Lay the ball just behind it, corners and all.
    B = np.column_stack([X.ravel(), Y.ravel(), np.zeros(X.size)])
    B[:, 2] = cast(h.field, B, np.tile([0, 0, 1.0], (len(B), 1)), 130, 2, 65) - 1.3
    n = np.column_stack([(B[:, 0] - cx) / 14.0, (B[:, 1] - cy) / 13.0, np.ones(len(B))])
    n /= np.linalg.norm(n, axis=1, keepdims=True)
    m = np.zeros((len(B), 4))
    m[:, 3] = 1.0
    tuv = box_uv(EYE_BOX, 0.5 + (B[:, 0] - cx) / 40, 0.5 - (B[:, 1] - cy) / 24)
    ball = Mesh(B, orient(B, grid(rows, cols), n), n, tuv, m)
    # The thickness of the lids, from their edge in to the eye.
    edge = P[ids]
    middle = np.array([cx, (eye["up"] + eye["low"]) / 2])
    inward = middle - edge[:, :2]
    inward /= np.maximum(np.linalg.norm(inward, axis=1, keepdims=True), 1e-6)
    back = edge.copy()
    back[:, :2] += inward * 0.5
    back[:, 2] -= 2.0
    k = len(ids)
    ring = np.concatenate([edge, back])
    T = np.concatenate(
        [np.array([[i, (i + 1) % k, k + i], [(i + 1) % k, k + (i + 1) % k, k + i]]) for i in range(k)]
    )
    facing = np.concatenate([np.column_stack([inward, np.full(k, 0.8)])] * 2)
    facing /= np.linalg.norm(facing, axis=1, keepdims=True)
    rim = Mesh(ring, orient(ring, T, facing), facing, np.concatenate([uv[ids]] * 2), np.concatenate([move[ids]] * 2))
    return [ball, rim]


def orient(P, T, N):
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    turned = (n * N[T].mean(1)).sum(1) < 0
    T = T.copy()
    T[turned] = T[turned][:, ::-1]
    return T


def mouth(h, P, uv, move, s, low):
    """A shallow dark pocket behind the lips, seen only when they part."""
    upper = s.slit
    lower = np.array([low.get(int(v), v) for v in s.slit])
    a, b = P[upper], P[lower]
    deep = lambda e, dy: e + np.array([0, dy, -9.0])
    V = np.concatenate([a, deep(a, 3.0), deep(b, -3.0), b])
    n = len(upper)
    N = np.tile([0, 0, 1.0], (len(V), 1))
    T = orient(V, grid(4, n), N)
    m = np.zeros((len(V), 4))
    m[n * 2 :, 2] = move[lower, 2].tolist() * 2
    tuv = box_uv(MOUTH_BOX, np.tile(np.linspace(0, 1, n), 4), np.repeat([0.0, 0.35, 0.7, 1.0], n))
    return Mesh(V, T, N, tuv, m)


# --- Ears ----------------------------------------------------------------------------------------

# The rim, from the front of the lobe up behind and over to the front again; the height is 1.
EAR = np.array(
    [(0.09, 0.30), (0.10, 0.18), (0.15, 0.06), (0.26, 0.00), (0.38, 0.05), (0.46, 0.18), (0.54, 0.35), (0.60, 0.53),
     (0.61, 0.70), (0.56, 0.85), (0.44, 0.96), (0.29, 1.00), (0.16, 0.95), (0.08, 0.83), (0.06, 0.69), (0.06, 0.55), (0.07, 0.42)]
)
EAR_MIDDLE = np.array([0.27, 0.50])
EAR_RINGS = (1.0, 0.94, 0.84, 0.72, 0.58, 0.42, 0.22, 0.0)


def ear_relief(p):
    """Height over the plane of the ear in mm: rim, inner ridge with its fork, bowl, the flap before it."""
    u, v = p[..., 0], p[..., 1]
    q = p - EAR_MIDDLE
    rim = EAR - EAR_MIDDLE
    angle = np.arctan2(rim[:, 1], rim[:, 0])
    order = np.argsort(angle)
    t = np.hypot(q[..., 0], q[..., 1]) / np.interp(np.arctan2(q[..., 1], q[..., 0]), angle[order], np.hypot(*rim.T)[order], period=2 * np.pi)
    lobe = smoothstep(0.27, 0.12, v)
    before = smoothstep(0.17, 0.07, u) * (1 - lobe)

    def stroke(points, wide, high):
        best = np.full(u.shape, 9.0)
        for a, b in zip(np.array(points), np.array(points[1:])):
            ab = b - a
            k = np.clip(((p - a) @ ab) / (ab @ ab), 0, 1)
            best = np.minimum(best, np.linalg.norm(p - (a + k[..., None] * ab), axis=-1))
        return high * np.exp(-((best / wide) ** 2))

    h = 3.4 * np.exp(-(((t - 0.93) / 0.085) ** 2)) * (1 - lobe) * (1 - 0.8 * before)
    h += stroke([(0.27, 0.22), (0.40, 0.32), (0.45, 0.50), (0.38, 0.68)], 0.055, 3.2)
    h += stroke([(0.38, 0.68), (0.27, 0.85)], 0.045, 2.0) + stroke([(0.38, 0.68), (0.16, 0.70)], 0.045, 2.2)
    h -= 8.5 * np.exp(-(((u - 0.25) / 0.115) ** 2) - ((v - 0.45) / 0.15) ** 2) + 3.0 * np.exp(-(((u - 0.20) / 0.09) ** 2) - ((v - 0.61) / 0.06) ** 2)
    h += 4.6 * np.exp(-(((u - 0.10) / 0.055) ** 2) - ((v - 0.44) / 0.075) ** 2) + 2.0 * np.exp(-(((u - 0.22) / 0.05) ** 2) - ((v - 0.24) / 0.05) ** 2)
    return h + 1.4 * lobe * smoothstep(1.0, 0.6, t), t


def ear(h, side, detail):
    tall = h.ear_top - h.ear_foot
    # Hang it between the skull at its top and the jaw at its lobe.
    y = np.array([h.ear_top - 4, h.ear_foot + 8])
    O = np.column_stack([np.zeros(2), y, [-12.0, -5.0]])
    halves = cast(h.field, O, np.tile([1.0, 0, 0], (2, 1)), 100, 5, 60)
    reach = np.clip(h.ear_reach - h.half(np.array([(h.ear_top + h.ear_foot) / 2]))[0], 8, 14)
    if not h.male:
        reach = min(reach, 11.0)
    if h.covered:
        reach *= 0.45
    wide = 0.55 * tall
    out = np.clip(reach / wide, 0.12, 0.6)
    back = np.array([out, 0, -np.sqrt(1 - out**2)])
    top, foot = np.array([halves[0], h.ear_top, -11.0]), np.array([halves[1], h.ear_foot, -1.0])
    up = top - foot
    up /= np.linalg.norm(up)
    face = np.cross(back, up)
    face *= np.sign(face[0]) / np.linalg.norm(face)
    rim = EAR[:: 1 if detail == "near" else 2 if detail == "mid" else 4]
    rings = EAR_RINGS if detail == "near" else (1.0, 0.92, 0.6, 0.2) if detail == "mid" else (1.0, 0.5)
    lobe = smoothstep(0.27, 0.12, rim[:, 1])[:, None]
    before = smoothstep(0.16, 0.08, rim[:, 0])[:, None]
    at = lambda p: foot + back * (p[:, :1] * wide / 0.61) + up * (p[:, 1:] * tall) - np.array([2.6, 0, 0])
    V, U = [], []
    for t in rings:
        p = EAR_MIDDLE + (rim - EAR_MIDDLE) * t
        lift = ear_relief(p)[0][:, None] * tall / 60
        # Its front edge does not stand off: it runs into the cheek.
        V.append(at(p) + face * (lift - 4.0 * before * (t > 0.95)))
        U.append(p)
    for t, high in ((0.95, -2.5), (0.55, -15.0)) if detail != "far" else ((0.6, -13.0),):
        p = EAR_MIDDLE + (rim - EAR_MIDDLE) * t
        V.insert(0, at(p) + face * high * (1 - 0.6 * lobe))
        U.insert(0, EAR_MIDDLE + (rim - EAR_MIDDLE) * 0.99)
    k = len(rim)
    P = np.concatenate(V)
    T = grid(len(V), k, wrap=True)
    n = face_normals(P, T)
    if (n[-k * 2 : -k] @ face).mean() < 0:
        T, n = T[:, ::-1], -n
    U = np.concatenate(U)
    if side < 0:
        P, n, T = P * [-1, 1, 1], n * [-1, 1, 1], T[:, ::-1]
    return Mesh(P, T, n, box_uv(EAR_BOX, U[:, 0] / 0.70 + 0.03, 1 - (U[:, 1] * 0.94 + 0.03)))


# --- Gathered hair -------------------------------------------------------------------------------


def bun(h, detail):
    """A woman's hair wound up at the back of the head."""
    big = h.cut == "parted"
    r = np.array([37.0, 31.0, 23.0]) if big else np.array([28.0, 25.0, 19.0])
    if h.child:
        r = r * 0.85
    centre = np.array([0.0, 2.0 if big else 12.0, h.back(np.array([0.0]))[0] - r[2] * 0.45 - 4])
    rows, cols = (9, 16) if detail == "near" else (6, 9) if detail == "mid" else (4, 6)
    a = np.linspace(0, 2 * np.pi, cols + 1)
    b = np.linspace(0.08, 0.62, rows) * np.pi
    A, B = np.meshgrid(a, b)
    coil = 1 + 0.07 * np.cos(3 * A + 5.5 * B)  # the turns of the plait
    D = np.stack([np.sin(B) * np.cos(A), np.sin(B) * np.sin(A), -np.cos(B)], -1)
    P = (centre + D * r * coil[..., None]).reshape(-1, 3)
    N = (D / r).reshape(-1, 3)
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    T = orient(P, grid(rows, cols + 1), N)
    N = face_normals(P, T) * 0.7 + N * 0.3
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    return Mesh(P, T, N, box_uv(HAIR_BOX, (A * 1.0 / (2 * np.pi)).ravel(), np.repeat(np.linspace(0, 1, rows), cols + 1)))


def folds(mesh):
    """How many triangles face away from their own shading, which is how a fold shows itself."""
    a, b, c = (mesh.P[mesh.T[:, k]] for k in range(3))
    n = np.cross(b - a, c - a)
    size = np.linalg.norm(n, axis=1)
    lit = (n * mesh.N[mesh.T].mean(1)).sum(1) / np.maximum(size, 1e-9)
    return int(((lit < 0.1) & (size > 0.4)).sum())
