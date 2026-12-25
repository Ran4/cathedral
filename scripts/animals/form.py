"""Things put together of timber, cord, hoops and stuffed cloth, with a colour to each corner.

Their surfaces are the bands of things.ktx2 (scripts/figures/thing_paint.py). `build_animals.py` packs them.
"""
import numpy as np

from skin import face_normals, noise, sheet, turn_out

UP = np.array([0.0, 1.0, 0.0])
# Where each band of the picture lies, and how many metres it is long before it repeats.
CLOTH, WOOD, PLAIN = (0.01, 0.48), (0.51, 0.23), (0.76, 0.23)
REPEAT = 0.5
OAK, ROPE = np.array([0.375, 0.315, 0.245]), np.array([0.56, 0.48, 0.35])
MUD = np.array([0.30, 0.25, 0.19])


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


class Form:
    """Triangles with places, normals, picture and colour."""

    def __init__(self, seed):
        self.r = np.random.default_rng(seed)
        self.parts = []

    def add(self, P, T, N, uv, colour):
        P = np.asarray(P, float)
        self.parts.append((P, np.asarray(T, int), unit(np.asarray(N, float)), np.asarray(uv, float), np.broadcast_to(colour, (len(P), 3)).copy()))

    def done(self, mud=None):
        base = np.cumsum([0] + [len(p[0]) for p in self.parts])
        P, N, uv, C = (np.concatenate([p[k] for p in self.parts]) for k in (0, 2, 3, 4))
        T = np.concatenate([p[1] + b for p, b in zip(self.parts, base)])
        if mud is not None:  # thrown up from the street, most of it low down
            how = np.clip(mud - P[:, 1], 0, mud)[:, None] / mud * (0.55 + 0.45 * noise(P * 9, 5)[:, None])
            C = C + (MUD - C) * np.clip(0.75 * how, 0, 0.8)
        return P, T, N, uv, np.clip(C, 0, 1)

    # --- Timber ---------------------------------------------------------------------------------

    def beam(self, a, b, wide, high, up=UP, colour=OAK, band=WOOD, bevel=0.006, pieces=1, warp=0.0, taper=1.0, tone=0.13, ends=True):
        """A squared timber from one place to another, its edges taken off."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        long = np.linalg.norm(b - a)
        along = (b - a) / long
        side = unit(np.cross(along, up))
        up = np.cross(side, along)
        w, h, e = wide / 2, high / 2, min(bevel, wide / 4, high / 4)
        ring = np.array([(w - e, h), (e - w, h), (-w, h - e), (-w, e - h), (e - w, -h), (w - e, -h), (w, e - h), (w, h - e)])
        s = np.linspace(0, 1, pieces + 1)
        bow = warp * self.r.normal(0, 1, 2)
        middle = a + along * (s * long)[:, None] + (side * bow[0] + up * bow[1]) * np.sin(np.pi * s)[:, None]
        scale = 1 + (taper - 1) * s
        shade = colour * (1 + tone * self.r.normal(0, 1)) * (1 + 0.010 * self.r.normal(0, 1, 3))
        start = self.r.uniform(0, 1)
        P, T, N, U, C = [], [], [], [], []
        for k in range(8):
            p, q = ring[k], ring[(k + 1) % 8]
            n = np.array([p[1] - q[1], q[0] - p[0]])
            n = side * -n[0] + up * -n[1]
            edge = k % 2 == 1
            n0 = len(P)
            across = (0.1, 0.9) if not edge else (0.46, 0.54)
            for i in range(pieces + 1):
                for c, v in ((p, across[0]), (q, across[1])):
                    P.append(middle[i] + (side * c[0] + up * c[1]) * scale[i])
                    N.append(n)
                    U.append((start + s[i] * long / REPEAT, band[0] + band[1] * v))
                    C.append(shade * (1.12 if edge else 1.0))
            for i in range(pieces):
                j = n0 + 2 * i
                T += [(j, j + 1, j + 2), (j + 1, j + 3, j + 2)]
        if ends:
            for i, way in ((0, -along), (pieces, along)):
                n0 = len(P)
                for c in ring:
                    P.append(middle[i] + (side * c[0] + up * c[1]) * scale[i])
                    N.append(way)
                    U.append((start + c[0] * 0.6, band[0] + band[1] * (0.5 + 0.4 * c[1] / max(h, w))))
                    C.append(shade * 0.62)  # end grain drinks the rain
                T += [(n0, n0 + k, n0 + k + 1) for k in range(1, 7)]
        P, N = np.array(P), np.array(N)
        self.add(P, turn_out(P, np.array(T), N), N, U, np.array(C))

    # --- What is round --------------------------------------------------------------------------

    def cord(self, line, r, colour, band=PLAIN, sides=6, lay=0.0, closed=False, tone=0.08, squash=1.0, up=None):
        """A pole, a rope or an iron rod along a line. `lay` twists the strands of a rope."""
        line = np.asarray(line, float)
        n = len(line)
        along = np.gradient(line, axis=0)
        if closed:
            along[0] = along[-1] = along[0] + along[-1]
        along = unit(along)
        ref = np.tile(UP if up is None else up, (n, 1))
        ref[np.abs((along * ref).sum(1)) > 0.92] = [1.0, 0, 0]
        side = unit(np.cross(along, ref))
        top = np.cross(side, along)
        A = np.linspace(0, 2 * np.pi, sides + 1)
        r = np.broadcast_to(r, n)
        N = side[:, None] * np.cos(A)[None, :, None] + top[:, None] * np.sin(A)[None, :, None]
        V = line[:, None] + side[:, None] * (np.cos(A)[None] * r[:, None])[..., None] + top[:, None] * (np.sin(A)[None] * r[:, None] * squash)[..., None]
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
        U = np.stack(np.broadcast_arrays(s[:, None] / REPEAT, band[0] + band[1] * (0.1 + 0.8 * A[None] / (2 * np.pi))), -1)
        C = np.broadcast_to(colour * (1 + tone * self.r.normal(0, 1)), V.shape).copy()
        if lay:
            C *= (1 + 0.22 * np.sin(s[:, None] * 2 * np.pi / lay + 2 * A[None]))[..., None]
        i = np.arange(V[..., 0].size).reshape(n, sides + 1)
        a, b, c, d = i[:-1, :-1], i[:-1, 1:], i[1:, :-1], i[1:, 1:]
        T = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([b, d, c], -1).reshape(-1, 3)])
        P, N = V.reshape(-1, 3), N.reshape(-1, 3)
        self.add(P, turn_out(P, T, N), N, U.reshape(-1, 2), C.reshape(-1, 3))
        if not closed:
            for k, way in ((0, -along[0]), (-1, along[-1])):
                if r[k] > 0.012:
                    P = np.concatenate([[line[k]], V[k]])
                    T = np.array([(0, j, j + 1) for j in range(1, sides + 1)])
                    N = np.tile(way, (len(P), 1))
                    self.add(P, turn_out(P, T, N), N, np.tile([0.5, band[0] + 0.5 * band[1]], (len(P), 1)), colour * 0.7)

    def hoop(self, centre, axis, inner, outer, wide, colour, band, around=36, ticks=None):
        """A flat ring with square edges, such as a rim or a tyre."""
        axis = unit(np.asarray(axis, float))
        u = unit(np.cross(axis, UP if abs(axis[1]) < 0.9 else np.array([1.0, 0, 0])))
        v = np.cross(axis, u)
        a = np.linspace(0, 2 * np.pi, around + 1)
        out = u * np.cos(a)[:, None] + v * np.sin(a)[:, None]
        tone = np.ones(around + 1) if ticks is None else ticks(a)
        for (r0, x0), (r1, x1), way in (((outer, -1), (outer, 1), "out"), ((inner, 1), (inner, -1), "in"), ((inner, -1), (outer, -1), -1), ((outer, 1), (inner, 1), 1)):
            P = np.concatenate([centre + out * r + axis * x * wide / 2 for r, x in ((r0, x0), (r1, x1))])
            n = out if way == "out" else -out if way == "in" else np.tile(axis * way, (len(a), 1))
            N = np.concatenate([n, n])
            s = a * outer / REPEAT
            U = np.concatenate([np.column_stack([s, np.full(len(a), band[0] + band[1] * w)]) for w in (0.15, 0.85)])
            k = np.arange(around)
            m = around + 1
            T = np.concatenate([np.column_stack([k, k + 1, k + m]), np.column_stack([k + 1, k + m + 1, k + m])])
            self.add(P, turn_out(P, T, N), N, U, colour * np.concatenate([tone, tone])[:, None])

    def turned(self, centre, axis, profile, colour, band, sides=12):
        """Turned on a lathe: how far along the axis and how thick, one ring after the other."""
        axis = unit(np.asarray(axis, float))
        self.cord(np.array([centre + axis * x for x, _ in profile]), np.array([r for _, r in profile]), colour, band, sides, tone=0.0, up=np.array([0.0, 0, 1]))

    def stuff(self, P, U, colour, band=CLOTH):
        """A filled skin given as a grid that closes round and at both ends."""
        rows, cols = P.shape[:2]
        V = P.reshape(-1, 3)
        T = sheet(P)
        middle = V.mean(0)
        n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
        if (n * (V[T].mean(1) - middle)).sum() < 0:
            T = T[:, ::-1]
        N = face_normals(V, T).reshape(rows, cols, 3)
        N[:, 0] = N[:, -1] = unit(N[:, 0] + N[:, -1])
        uv = np.stack([U[..., 0], band[0] + band[1] * U[..., 1]], -1).reshape(-1, 2)
        self.add(V, T, N.reshape(-1, 3), uv, colour)
