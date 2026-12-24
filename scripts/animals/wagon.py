"""The wagon of the road parties: planked sides between leaning stakes, spoked wheels shod with iron,
the shafts and the bar before it, and what it carries, roped down.

Metres from the street, facing -Z, about the middle between the axles. The simulation counts on its
measures (`wagon.rs` there): nothing goes past 1.2 m to either side but the hubs, or 1.6 m fore and aft.
Its surfaces are the bands of things.ktx2 (scripts/figures/thing_paint.py), and each corner has a colour.
"""
import numpy as np

from skin import face_normals, noise, sheet, turn_out

RADIUS, TRACK, HITCH = 0.52, 1.10, np.array([0.0, 0.76, 1.34])
UP = np.array([0.0, 1.0, 0.0])
# Where each band of the picture lies, and how many metres it is long before it repeats.
CLOTH, WOOD, PLAIN = (0.01, 0.48), (0.51, 0.23), (0.76, 0.23)
REPEAT = 0.5
OAK, ASH = np.array([0.375, 0.315, 0.245]), np.array([0.45, 0.375, 0.28])
IRON, ROPE = np.array([0.235, 0.215, 0.20]), np.array([0.56, 0.48, 0.35])
SACK, CANVAS = np.array([0.52, 0.44, 0.32]), np.array([0.66, 0.60, 0.49])
LEATHER = np.array([0.29, 0.22, 0.17])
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


# --- The wagon ------------------------------------------------------------------------------------


def lean(y):
    """How far out the inside of the sides stands at this height. They clear the wheels, and lean out."""
    return 0.845 + 0.21 * np.clip((y - 0.74) / 0.70, 0, 1.2)


def bed():
    f = Form(1)
    x = np.array([1.0, 0, 0])
    for z in (-1.0, 1.0):
        f.beam((-0.96, RADIUS, z), (0.96, RADIUS, z), 0.115, 0.115, colour=OAK * 0.85)
        f.beam((-0.80, RADIUS + 0.105, z), (0.80, RADIUS + 0.105, z), 0.095, 0.095, colour=OAK * 0.9)
        for s in (-1, 1):
            f.cord([(s * 0.94, RADIUS, z), (s * 1.235, RADIUS, z)], 0.026, IRON, sides=8)
            f.beam((s * 0.90, RADIUS, z - 0.004), (s * 0.945, RADIUS, z - 0.004), 0.135, 0.135, colour=IRON, band=PLAIN, tone=0.02)
    f.beam((0, 0.555, -1.18), (0, 0.555, 1.12), 0.085, 0.085, colour=OAK * 0.85, pieces=2)
    f.beam((0, 0.62, -1.30), (0, 0.62, -0.92), 0.16, 0.05, colour=IRON, band=PLAIN)
    f.cord([(0, 0.55, -1.34), (0, 0.80, -1.34)], 0.022, IRON, sides=8)
    for s in (-0.60, 0.60):
        f.beam((s, 0.695, -1.56), (s, 0.695, 1.56), 0.085, 0.055, colour=OAK * 0.92, pieces=2)
    # The floor, and the boards of the sides between their stakes.
    for k in range(8):
        at = -0.735 + 0.21 * k
        f.beam((at, 0.735, -1.50 + f.r.uniform(-0.02, 0.02)), (at, 0.735, 1.50 + f.r.uniform(-0.02, 0.02)), 0.198, 0.026, pieces=3, warp=0.003)
    for s in (-1, 1):
        for z in (-1.42, -0.50, 0.50, 1.42):
            foot, top = np.array([s * (lean(0.62) + 0.045), 0.615, z]), np.array([s * (lean(1.47) + 0.045), 1.47, z])
            f.beam(foot, top, 0.055, 0.050, up=x, colour=OAK * 0.95, taper=0.85)
            f.beam(foot + [0, 0.05, 0], foot + [0, 0.105, 0], 0.075, 0.070, up=x, colour=IRON, band=PLAIN, tone=0.02)
        for y, high in ((0.835, 0.165), (1.015, 0.165), (1.19, 0.095), (1.35, 0.075)):
            out = unit(np.array([s * 0.70, -0.21, 0.0]))
            a = np.array([s * lean(y), y, -1.53 + f.r.uniform(-0.02, 0.02)])
            b = np.array([s * lean(y), y, 1.53 + f.r.uniform(-0.02, 0.02)])
            f.beam(a, b, 0.024, high, up=np.cross(out, [0, 0, 1.0]) * -s, pieces=3, warp=0.004)
            for z in (-1.42, -0.50, 0.50, 1.42):
                p = np.array([s * (lean(y) - 0.012), y, z + f.r.uniform(-0.006, 0.006)])
                f.cord([p, p - [s * 0.006, 0, 0]], np.array([0.010, 0.005]), IRON, sides=6)
    for z, boards in ((-1.49, ((0.84, 0.17), (1.02, 0.16), (1.19, 0.10))), (1.49, ((0.84, 0.17), (1.02, 0.17)))):
        for y, high in boards:
            f.beam((-lean(y) + 0.01, y, z), (lean(y) - 0.01, y, z), 0.026, high, pieces=2, warp=0.003)
        for at in (-0.45, 0.45):
            f.beam((at, 0.72, z + 0.024 * np.sign(z)), (at, boards[-1][0] + 0.07, z + 0.024 * np.sign(z)), 0.06, 0.020, up=np.array([0, 0, 1.0]), colour=OAK * 0.85)
    # A pot of grease on its hook under the back.
    c = np.array([0.36, 0.44, 1.18])
    f.turned(c, UP, [(-0.09, 0.0), (-0.09, 0.055), (0.0, 0.068), (0.065, 0.070), (0.065, 0.058), (0.02, 0.055)], OAK * 0.6, WOOD, 10)
    a = np.linspace(0, np.pi, 9)
    f.cord(c + np.column_stack([0.068 * np.cos(a), 0.06 + 0.12 * np.sin(a), np.zeros(9)]), 0.006, ROPE, lay=0.03)
    return f.done(mud=0.75)


def wheel():
    f = Form(2)
    o, x = np.zeros(3), np.array([1.0, 0, 0])
    joints = lambda a: 1 - 0.45 * (np.abs((a / (np.pi / 3)) % 1 - 0.5) > 0.47)
    f.hoop(o, x, 0.432, 0.507, 0.060, ASH * 0.92, WOOD, 48, joints)
    f.hoop(o, x, 0.505, RADIUS, 0.056, IRON * 1.05, PLAIN, 48, lambda a: 1 + 0.10 * np.sin(5 * a))
    for k in range(12):
        a = k * np.pi / 6
        way = np.array([0, np.sin(a), np.cos(a)])
        f.beam(way * 0.075, way * 0.440, 0.026, 0.046, up=np.cross(way, x), colour=ASH, taper=0.86, bevel=0.007, ends=False)
    f.turned(o, x, [(-0.128, 0.0), (-0.128, 0.046), (-0.120, 0.050), (-0.070, 0.066), (-0.040, 0.088), (0.040, 0.088), (0.070, 0.066), (0.120, 0.050), (0.128, 0.046), (0.128, 0.0)], ASH * 0.8, WOOD, 14)
    for s in (-1, 1):
        f.hoop(x * s * 0.108, x, 0.040, 0.056, 0.022, IRON, PLAIN, 14)
        f.hoop(x * s * 0.056, x, 0.060, 0.080, 0.018, IRON, PLAIN, 14)
        f.cord([(s * 0.128, -0.034, 0), (s * 0.128, 0.034, 0)], 0.007, IRON, sides=6)
    return f.done()


def bar():
    """One metre long about its middle. The game stretches it from the wagon to the shafts."""
    f = Form(3)
    f.beam((0, 0, -0.5), (0, 0, 0.5), 0.095, 0.085, colour=OAK, pieces=1)
    for s in (-1, 1):
        f.beam((0, 0, s * 0.40), (0, 0, s * 0.505), 0.108, 0.098, colour=IRON, band=PLAIN, tone=0.02)
    return f.done()


def chain(f, a, b):
    a, b = np.asarray(a, float), np.asarray(b, float)
    links = max(int(round(np.linalg.norm(b - a) / 0.034)), 1)
    along = unit(b - a)
    flat = unit(np.cross(along, UP))
    for k in range(links):
        t = (k + 0.5) / links
        c = a + (b - a) * t - UP * 0.4 * np.linalg.norm(b - a) * t * (1 - t)
        across = flat if k % 2 == 0 else np.cross(flat, along)
        w = np.linspace(0, 2 * np.pi, 9)
        f.cord(c + along * 0.021 * np.cos(w)[:, None] + across * 0.012 * np.sin(w)[:, None], 0.0048, IRON, sides=4, closed=True)


def shafts():
    """In the frame of the horse. Two poles of ash, steamed a little to the line of its sides."""
    f = Form(4)
    end = np.array([0.61, 0, 0])
    f.cord([HITCH - end, HITCH, HITCH + end], np.array([0.040, 0.050, 0.040]), OAK, WOOD, 10)
    for x in (-0.35, 0.0, 0.35):
        f.hoop(HITCH + [x, 0, 0], (1.0, 0, 0), 0.038, 0.054, 0.03, IRON, PLAIN, 12)
    for s in (-1, 1):
        o = np.array([s, 1, 1])
        rear, tip = HITCH + end * [s, 1, 1], np.array([0.475, 1.13, -0.63]) * o
        t = np.linspace(0, 1, 9)
        line = rear + (tip - rear) * t[:, None] + np.outer(np.sin(np.pi * t) * 0.022, [s, 0.3, 0])
        f.cord(line, np.interp(t, [0, 0.5, 1], [0.043, 0.038, 0.032]), ASH, WOOD, 9)
        shaft = lambda z: np.array([np.interp(-z, -line[:, 2], line[:, k]) for k in range(3)])
        f.cord([tip, tip + (rear - tip) * 0.06], np.array([0.036, 0.040]), IRON, sides=9)
        f.cord([rear - (tip - rear) * 0.02, rear + (tip - rear) * 0.05], 0.049, IRON, sides=9)
        chain(f, np.array([0.334, 1.335, -0.670]) * o, shaft(-0.54) + UP * 0.040)
        chain(f, np.array([0.350, 1.085, 0.150]) * o, shaft(-0.18) + UP * 0.040)
        f.beam(np.array([0.352, 1.262, -0.02]) * o, shaft(-0.02) + UP * 0.030, 0.036, 0.009, up=np.array([s, 0.5, 0]), colour=LEATHER, band=PLAIN, bevel=0.002)
        for z in (-0.54, -0.18, -0.02):
            f.hoop(shaft(z), unit(tip - rear), 0.036, 0.046, 0.040, LEATHER, PLAIN, 14)
    return f.done()


# --- The load -------------------------------------------------------------------------------------


def frame(at, turn, tip=0.0, roll=0.0):
    a, b, c = np.radians([turn, tip, roll])
    Ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    Rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    R = Ry @ Rx @ Rz
    return lambda P: np.asarray(P) @ R.T + np.asarray(at, float)


def sack(f, place, seed, size=(0.235, 0.150, 0.40)):
    """Full of corn, lying down, tied at the neck. Its length is along Z, and the neck is at +Z."""
    r = np.random.default_rng(seed)
    rows, cols = 17, 19
    t = np.linspace(0, 1, rows)
    a = np.linspace(0, 2 * np.pi, cols)
    fat = np.interp(t, [0, 0.03, 0.10, 0.25, 0.55, 0.74, 0.84, 0.885, 0.93, 1.0], [0.0, 0.62, 0.86, 1.0, 1.0, 0.82, 0.42, 0.15, 0.26, 0.34])
    z = np.interp(t, [0, 0.03, 0.10, 0.84, 1.0], [-1.0, -0.985, -0.88, 0.86, 1.18])
    X = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** 0.85
    Y = np.sign(np.sin(a)) * np.abs(np.sin(a)) ** 0.85
    P = np.stack([fat[:, None] * X[None] * size[0], fat[:, None] * Y[None] * size[1], np.broadcast_to(z[:, None] * size[2], (rows, cols))], -1)
    # It lies flat on what is under it, bulges, and draws together in folds at the neck.
    P[..., 1] = np.maximum(P[..., 1], -0.62 * size[1])
    neck = np.clip((t - 0.55) / 0.33, 0, 1)[:, None] * np.clip((1.05 - t) / 0.2, 0, 1)[:, None]
    lump = noise(np.column_stack([np.cos(a).repeat(rows).reshape(cols, rows).T.ravel() * 1.6 + seed, np.sin(a).repeat(rows).reshape(cols, rows).T.ravel() * 1.6, np.repeat(t, cols) * 3.5]), seed).reshape(rows, cols)
    P[..., :2] *= (1 + 0.07 * lump + 0.10 * neck * np.cos(9 * a + seed)[None])[..., None]
    P[:, -1] = P[:, 0]
    U = np.stack(np.broadcast_arrays(t[:, None] * 1.9 + r.uniform(0, 1), np.abs((a[None] / np.pi) - 1)), -1)
    shade = SACK * (1 + 0.10 * r.normal(0, 1)) * (1 - 0.30 * neck * (0.5 - 0.5 * np.cos(9 * a + seed)[None]))[..., None]
    shade = shade * (1 - 0.28 * np.clip(-P[..., 1:2] / size[1], 0, 1)) * (1 + 0.06 * lump[..., None])
    f.stuff(place(P.reshape(-1, 3)).reshape(P.shape), U, shade.reshape(-1, 3))
    w = np.linspace(0, 2 * np.pi, 13)
    k = 0.90 * size[2]
    f.cord(place(np.column_stack([0.044 * np.cos(w), 0.030 * np.sin(w), np.full(13, k + 0.012)])), 0.008, ROPE, sides=5, closed=True, lay=0.03)


def grain(side):
    """Five sacks on one side of the back half, three below and two over them."""
    f = Form(10 + side)
    s = 1 if side else -1
    sack(f, frame((s * 0.58, 0.845, 0.98), 180 + s * 4), 21 + side)
    sack(f, frame((s * 0.56, 0.845, 0.36), 6 * s), 31 + side, (0.245, 0.155, 0.31))
    sack(f, frame((s * 0.225, 0.840, 0.72), 178 - s * 5), 41 + side, (0.20, 0.145, 0.41))
    sack(f, frame((s * 0.46, 1.080, 0.40), s * 66, 0, s * 4), 51 + side, (0.215, 0.140, 0.38))
    sack(f, frame((s * 0.44, 1.095, 0.97), 180 + s * 58, -3, s * 3), 61 + side, (0.230, 0.150, 0.37))
    # Roped down from the rail to the middle, where the other half's rope begins.
    over = np.array([(s * 1.075, 1.33, 0.72), (s * 0.90, 1.300, 0.72), (s * 0.70, 1.255, 0.71), (s * 0.45, 1.235, 0.70), (s * 0.20, 1.165, 0.70), (0.0, 1.03, 0.70)])
    q = np.linspace(0, 1, 26)
    f.cord(np.column_stack([np.interp(q, np.linspace(0, 1, 6), over[:, k]) for k in range(3)]), 0.0115, ROPE, sides=6, lay=0.035)
    knot(f, (s * 1.085, 1.345, 0.72))
    return f.done()


def knot(f, at):
    w = np.linspace(0, 2 * np.pi, 11)
    for k in (-1, 1):
        f.cord(np.asarray(at) + np.column_stack([0.022 * np.cos(w), 0.052 * np.sin(w), np.full(11, 0.012 * k)]), 0.0105, ROPE, sides=5, closed=True, lay=0.035)
    f.cord(np.asarray(at) + np.array([(0.02, -0.03, 0.0), (0.035, -0.10, 0.01), (0.03, -0.17, 0.0)]), np.array([0.010, 0.010, 0.013]), ROPE, sides=5, lay=0.035)


def bale(f, centre, half, colour, seed, ropes):
    """Pressed wool sewn into canvas: a box that swells between its ropes."""
    cx = np.asarray(centre, float)
    half = np.asarray(half, float)
    rows, cols = 19, 29
    b = np.linspace(0, np.pi, rows)
    a = np.linspace(0, 2 * np.pi, cols)
    B, A = np.meshgrid(b, a, indexing="ij")
    D = np.stack([np.sin(B) * np.cos(A), np.sin(B) * np.sin(A), np.cos(B)], -1)
    box = lambda D: D / (np.abs(D) ** 5).sum(-1, keepdims=True) ** (1 / 5)

    def skin(D):
        Q = box(D)
        P = Q * half
        press = np.zeros(P.shape[:-1])
        for axis, at in ropes:
            press = np.maximum(press, np.exp(-(((P[..., axis] - at) / 0.055) ** 2)))
        swell = 1 + 0.075 * (1 - np.max(np.abs(Q), -1, initial=0) * 0) * (1 - press) - 0.02 * press
        lump = noise(D.reshape(-1, 3) * 2.6 + seed, seed).reshape(D.shape[:-1])
        out = P * (swell + 0.025 * lump)[..., None]
        out[..., 1] = np.maximum(out[..., 1], -half[1])
        return out, press, lump

    P, press, lump = skin(D)
    U = np.stack([2 * A / np.pi * half[0] * 1.6, np.abs(((B / np.pi) * 2.2) % 2 - 1)], -1)
    shade = colour * (1 - 0.30 * press + 0.05 * lump)[..., None] * (1 - 0.25 * np.clip(-P[..., 1] / half[1], 0, 1) ** 2)[..., None]
    f.stuff(P + cx, U, shade.reshape(-1, 3))
    for axis, at in ropes:
        w = np.linspace(0, 2 * np.pi, 41)
        others = [k for k in range(3) if k != axis]
        E = np.zeros((41, 3))
        E[:, others[0]], E[:, others[1]] = np.cos(w), np.sin(w)
        E[:, axis] = at / half[axis] * np.max(np.abs(box(E)), 1)
        R, _, _ = skin(E)
        R[:, axis] = at
        away = R.copy()
        away[:, axis] = 0
        f.cord(cx + R + unit(away) * 0.004, 0.0105, ROPE, sides=5, closed=True, lay=0.035)


def wool():
    f = Form(20)
    bale(f, (0.44, 1.045, -0.80), (0.40, 0.295, 0.56), CANVAS, 61, [(2, -0.27), (2, 0.27), (0, 0.0)])
    line = np.array([(1.075, 1.33, -0.80), (0.97, 1.36, -0.80), (0.82, 1.375, -0.80), (0.44, 1.385, -0.80), (0.10, 1.36, -0.80), (0.0, 1.20, -0.80), (-0.02, 0.76, -0.80)])
    q = np.linspace(0, 1, 30)
    f.cord(np.column_stack([np.interp(q, np.linspace(0, 1, 7), line[:, k]) for k in range(3)]), 0.0115, ROPE, sides=6, lay=0.035)
    knot(f, (1.085, 1.345, -0.80))
    return f.done()


def cloth():
    """Bolts of broadcloth on a sheet of canvas."""
    f = Form(30)
    dyes = [(0.22, 0.26, 0.32), (0.42, 0.355, 0.23), (0.30, 0.185, 0.165), (0.50, 0.45, 0.36), (0.245, 0.275, 0.225)]
    f.beam((-0.44, 0.756, -1.42), (-0.44, 0.756, -0.18), 0.80, 0.016, colour=CANVAS * 0.8, band=CLOTH, pieces=4, warp=0.004)
    pile = [(-0.79 + 0.216 * k + 0.108 * row, 0.874 + 0.187 * row) for row in range(3) for k in range(4 - row)]
    for k, (x, y) in enumerate(pile):
        r, long = 0.108 + f.r.uniform(-0.004, 0.002), f.r.uniform(1.02, 1.16)
        dye = np.array(dyes[(k * 3 + k // 4) % 5]) * f.r.uniform(0.88, 1.12)
        z0, z1 = -0.80 - long / 2, -0.80 + long / 2
        n = 9
        line = np.column_stack([np.full(n, x), np.full(n, y), np.linspace(z0, z1, n)])
        thick = r * (1 - 0.05 * np.exp(-(((np.linspace(-1, 1, n)[:, None] - np.array([-0.5, 0.5])) / 0.10) ** 2)).sum(1))
        f.cord(line, thick, dye, CLOTH, 12, tone=0.0)
        # The turns of the cloth show at both ends.
        for z, way in ((z0, -1), (z1, 1)):
            rings = np.linspace(0, 1, 7)
            w = np.linspace(0, 2 * np.pi, 13)
            turn = rings[:, None] * r * (1 + 0.02 * np.cos(w)[None])
            P = np.stack([x + turn * np.cos(w)[None], y + turn * np.sin(w)[None], np.full(turn.shape, z + way * 0.004) - way * 0.010 * (np.arange(7) % 2)[:, None]], -1)
            T = sheet(P)
            N = np.tile([0, 0, float(way)], (P[..., 0].size, 1))
            C = dye * np.where(np.arange(7) % 2, 0.55, 1.15)[:, None, None] * np.ones((7, 13, 1))
            f.add(P.reshape(-1, 3), turn_out(P.reshape(-1, 3), T, N), N, np.stack([P[..., 0] / REPEAT, CLOTH[0] + CLOTH[1] * (0.5 + (P[..., 1] - y) / r * 0.4)], -1).reshape(-1, 2), C.reshape(-1, 3))
        w = np.linspace(0, 2 * np.pi, 13)
        for z in (-0.80 - long / 4, -0.80 + long / 4):
            f.cord(np.column_stack([x + (r * 0.965 + 0.004) * np.cos(w), y + (r * 0.965 + 0.004) * np.sin(w), np.full(13, z)]), 0.0065, ROPE, sides=4, closed=True, lay=0.03)
    line = np.array([(-1.075, 1.33, -0.80), (-0.92, 1.30, -0.80), (-0.70, 1.34, -0.80), (-0.57, 1.372, -0.80), (-0.36, 1.370, -0.80), (-0.20, 1.17, -0.80), (-0.02, 0.76, -0.80)])
    q = np.linspace(0, 1, 30)
    f.cord(np.column_stack([np.interp(q, np.linspace(0, 1, 7), line[:, k]) for k in range(3)]), 0.0115, ROPE, sides=6, lay=0.035)
    knot(f, (-1.085, 1.345, -0.80))
    return f.done()


# In the order of `wagon.rs` in the game.
PARTS = dict(bed=bed, wheel=wheel, bar=bar, shafts=shafts, grain_left=lambda: grain(0), grain_right=lambda: grain(1), wool=wool, cloth=cloth)
