"""The twelve-sided plinths, built of dressed blocks, in metres over the street. Only numpy.

The outline is that of the first plinths: 9.0 by 8.2 m at the foot, 3.0 m high. Each block is a
stone of its own with worn edges, and between them the joints are open to the mortar behind.
"""

import numpy as np

from field import smoothstep
from wings import join

DEEP = 0.911  # how much shallower than wide it is
FOOT = -0.80  # goes on below the street, which falls by half a metre round the Dawn Bearer
# The courses from the ground up: height, half width, and how sharply the stone turns there (1 is an arris).
COURSES = [
    [(FOOT, 4.50, 1), (0.10, 4.50, 0), (0.40, 4.50, 0), (0.575, 4.495, 0), (0.632, 4.46, 0), (0.650, 4.40, 0), (0.662, 4.22, 0), (0.668, 4.06, 1)],
    [(0.668, 4.17, 1), (0.74, 4.185, 0), (0.80, 4.165, 0), (0.845, 4.10, 0), (0.87, 4.045, 1), (0.895, 4.045, 1), (0.935, 3.965, 0), (0.965, 3.93, 1)],
    [(0.965, 3.905, 1), (1.15, 3.852, 0), (1.35, 3.795, 0), (1.545, 3.74, 1)],
    [(1.545, 3.74, 1), (1.75, 3.68, 0), (1.95, 3.625, 0), (2.115, 3.58, 1)],
    [(2.115, 3.63, 1), (2.165, 3.645, 0), (2.20, 3.625, 1), (2.225, 3.625, 0), (2.29, 3.65, 0), (2.36, 3.715, 0), (2.415, 3.80, 0), (2.45, 3.845, 1), (2.56, 3.865, 0), (2.60, 3.855, 1)],
    [(2.60, 3.835, 1), (2.635, 3.82, 0), (2.70, 3.70, 0), (2.80, 3.48, 0), (2.90, 3.22, 0), (2.945, 3.02, 1)],
]
JOINT = 0.007


def corner(k, r):
    a = k * np.pi / 6
    return np.stack([np.cos(a) * r, np.sin(a) * r * DEEP], -1)


def around(s, r):
    """The point s sides along the twelve, 0..12, for a half width r."""
    k = np.floor(s).astype(int)
    t = (s - k)[..., None]
    return corner(k, r) * (1 - t) + corner(k + 1, r) * t


class Noise:
    def __init__(self, seed):
        self.table = np.random.default_rng(seed).uniform(-1, 1, (32, 32, 32))

    def __call__(self, P):
        i = np.floor(P).astype(int)
        t = P - i
        t = t * t * (3 - 2 * t)
        out = 0
        for a in (0, 1):
            for b in (0, 1):
                for c in (0, 1):
                    w = np.where(a, t[..., 0], 1 - t[..., 0]) * np.where(b, t[..., 1], 1 - t[..., 1]) * np.where(c, t[..., 2], 1 - t[..., 2])
                    out = out + w * self.table[(i[..., 0] + a) % 32, (i[..., 1] + b) % 32, (i[..., 2] + c) % 32]
        return out

    def rough(self, P, octaves=3):
        return sum(self(P * 2.0**k + 7.3 * k) * 0.5**k for k in range(octaves))


def lines(length, inner, gap, bevel):
    """Where a block is cut into faces: close at its edges, wider in the middle."""
    edge = np.array([0.0, 0.30, 0.65, 1.0]) * bevel
    middle = np.arange(1, max(1, int(round((length - 2 * bevel) / inner)))) / max(1, int(round((length - 2 * bevel) / inner))) * (length - 2 * bevel) + bevel
    return np.concatenate([edge, middle, length - edge[::-1]])


def build(seed, inner=0.30):
    """Blocks, and what they are: a tint for each point, how worn it is, and the mortar behind."""
    r = np.random.default_rng(seed)
    noise = Noise(seed + 1)
    parts, tints, worn, fresh, lay = [], [], [], [], []
    # Three or four stones to a plinth have cracked through, and a few corners are broken off.
    cracked = {(level, int(k)) for level, n in ((0, 1), (2, 1), (3, 1), (4, 1)) for k in r.choice(12, n, replace=False)}
    broken = {(level, int(k)) for level, n in ((0, 1), (4, 1), (5, 1)) for k in r.choice(12, n, replace=False)}
    for level, course in enumerate(COURSES):
        y, w, sharp = np.array(course, float).T
        run = np.concatenate([[0], np.cumsum(np.hypot(np.diff(y), np.diff(w)))])
        # The joints stand in the sides, never on a corner, and never over those of the course below.
        joints = []
        for side in range(12):
            if level in (0, 5):
                joints.append(side + 0.5 + r.uniform(-0.09, 0.09) + (0.16 if level == 5 else -0.12))
            elif level in (2, 3):
                at = (0.24, 0.72) if (level + side) % 2 else (0.46,)
                joints += [side + q + r.uniform(-0.05, 0.05) for q in at]
            else:
                joints.append(side + (0.33 if level == 1 else 0.62) + r.uniform(-0.08, 0.08))
        joints = np.array(joints)
        wide = 2 * np.sin(np.pi / 12) * w.max()
        pieces = []
        for k, (a, b) in enumerate(zip(joints, np.append(joints[1:], joints[0] + 12))):
            if (level, k) in cracked:
                # Not on a corner of the twelve: somewhere in the longer flat part.
                turns = [a, *range(int(np.ceil(a)), int(np.floor(b)) + 1), b]
                j = int(np.argmax(np.diff(turns)))
                m = turns[j] + (turns[j + 1] - turns[j]) * r.uniform(0.42, 0.58)
                way = [r.uniform(0.035, 0.07), r.uniform(5, 8), r.uniform(0, 6), r.uniform(0.015, 0.03), r.uniform(17, 26), r.uniform(-0.12, 0.12)]
                pieces += [(a, m, None, way, False), (m, b, way, None, False)]
            else:
                pieces.append((a, b, None, None, (level, k) in broken))
        for a, b, jag_a, jag_b, broke in pieces:
            bevel = r.uniform(0.010, 0.020) * (2.0 if level == 0 else 1.0)
            s = lines((b - a) * wide - 2 * JOINT, inner, JOINT, bevel) / wide + a + JOINT / wide
            for k in range(int(np.ceil(a)), int(np.floor(b)) + 1):  # the corners of the twelve
                near = np.abs(s - k) * wide < 0.045
                keep = ~near | (np.arange(len(s)) < 4) | (np.arange(len(s)) > len(s) - 5)
                s = np.sort(np.concatenate([s[keep], k + np.array([-0.045, -0.012, 0.012, 0.045]) / wide]))
            t = lines(run[-1] - 2 * JOINT, inner * 0.7, JOINT, bevel) + JOINT
            inside = run[1:-1]
            t = np.unique(np.concatenate([t[(np.abs(t[:, None] - inside[None]).min(1) > 0.014) | (t < JOINT + bevel * 1.01) | (t > run[-1] - JOINT - bevel * 1.01)], inside]))
            S, Tt = np.meshgrid(s, t, indexing="ij")
            for jag, end in ((jag_a, a), (jag_b, b)):
                if jag:  # the crack wanders, and the stone goes with it a hand's breadth
                    g = jag[0] * np.sin(Tt * jag[1] + jag[2]) + jag[3] * np.sin(Tt * jag[4]) + jag[5] * (Tt - run[-1] / 2)
                    near = 1 - smoothstep(0.0, 0.30, np.abs(S - end) * wide)
                    S = S + (g + (0.004 if jag is jag_b else -0.004) * 0) / wide * near
            Y, W = np.interp(Tt, run, y), np.interp(Tt, run, w)
            xz = around(S, 1.0) * W[..., None]
            P = np.stack([xz[..., 0], Y, xz[..., 1]], -1)
            # Which way is in: across the profile, and to the middle of the plinth.
            slope = np.gradient(np.stack([np.interp(t, run, y), np.interp(t, run, w)], 1), t, axis=0)
            slope /= np.linalg.norm(slope, axis=1, keepdims=True)
            k = np.floor(S).astype(int)
            mid = (k + 0.5) * np.pi / 6
            soft = np.clip((0.5 - np.abs(S - k - 0.5)) * wide / 0.045, 0, 1)
            mid = mid + np.where(S - k < 0.5, -1, 1) * (1 - soft) * np.pi / 12
            out = np.stack([np.cos(mid), 0 * mid, np.sin(mid) / DEEP], -1)
            out /= np.linalg.norm(out, axis=-1, keepdims=True)
            N = out * slope[None, :, 0, None] + np.array([0, 1.0, 0]) * -slope[None, :, 1, None]
            es = np.minimum(S - s[0], s[-1] - S) * wide
            et = np.minimum(Tt - t[0], t[-1] - Tt)
            hard = bevel * (1 + 0.8 * noise(P * 2.3))
            fall = lambda e: hard * (1 - np.sqrt(np.clip(1 - (1 - np.clip(e / hard, 0, 1)) ** 2, 0, 1)))
            down = np.maximum(fall(es), fall(et)) + 0.35 * np.minimum(fall(es), fall(et))
            arris = np.clip(1 - np.abs(S - np.round(S)) * wide / 0.05, 0, 1) * (np.round(S) > a) * (np.round(S) < b)
            down += arris * (0.012 + 0.016 * np.clip(noise(P * 1.7 + 11), 0, 1) + (0.020 if level == 0 else 0))
            down += 0.007 * noise.rough(P * 2.1) + 0.0035 * noise.rough(P * 8.0)
            bare = 0 * S
            if broke:
                at, size = r.choice([s[0], s[-1]]), r.uniform(0.24, 0.36)
                far = np.abs(S - at) * wide + np.abs(Tt - (t[-1] if level in (0, 4) else t[0])) * 1.2 + 0.05 * noise(P * 7)
                cut = np.clip(size - far, 0, None)
                down += cut * 0.75
                bare = smoothstep(0.0, 0.03, cut)
            # Chips out of the edges, a few to a stone.
            for _ in range(r.integers(2, 7)):
                at = (r.uniform(s[0], s[-1]), r.choice([t[0], t[-1]])) if r.random() < 0.75 else (r.choice([s[0], s[-1]]), r.uniform(t[0], t[-1]))
                size = r.uniform(0.03, 0.10) * (1.4 if level in (0, 4) else 1)
                far = np.hypot((S - at[0]) * wide, Tt - at[1])
                down += np.clip(size - far, 0, None) * 0.55
            use = 0 * S
            if level == 0:  # where people have sat, the edge is round and the tread is hollow
                for q, reach in SEATS:
                    d = np.abs((S - q + 6) % 12 - 6) * wide / reach
                    bow = np.exp(-(d**2)) * smoothstep(0.42, 0.62, Y)
                    use = np.maximum(use, bow)
                down += use * (0.052 * np.exp(-(((W - 4.42) / 0.13) ** 2)) + 0.006)
            shift = r.uniform(-0.004, 0.004)
            V = P - N * (down + shift)[..., None]
            tilt = r.normal(0, 0.0016, 2)
            V[..., 1] += (S - a) * wide * tilt[0]
            # The sides of the block go in to the mortar.
            wall = lambda q, n: q - n * 0.15
            V = np.concatenate([wall(V[:1], N[:1]), V, wall(V[-1:], N[-1:])], 0)
            Nt = np.concatenate([N[:1], N, N[-1:]], 0)
            V = np.concatenate([wall(V[:, :1], Nt[:, :1]), V, wall(V[:, -1:], Nt[:, -1:])], 1)
            u = np.pad(use, 1, "edge")
            fresh.append(np.pad(bare, 1, "edge").ravel())
            n, m = V.shape[:2]
            i = np.arange(n * m).reshape(n, m)
            p, q, g, h = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel()
            T = np.concatenate([np.column_stack([p, g, q]), np.column_stack([q, g, h])])
            parts.append((V.reshape(-1, 3), T))
            tone = r.normal(0, 1, 3) * [0.075, 0.03, 0.03]
            tints.append(np.tile(1 + tone[0] + np.array([1, 0, -1]) * tone[1] + np.array([0.4, -0.2, 0.2]) * tone[2], (n * m, 1)))
            worn.append(u.ravel())
            # Every stone was dressed before it was laid: the picture is turned and moved on each.
            lay.append(np.tile([r.choice([0, 90, 180, 270]) + r.uniform(-14, 14), r.uniform(0, 1), r.uniform(0, 1)], (n * m, 1)))
    V, T = join(parts)
    join_ = np.concatenate
    return {"stone": (V, T, join_(tints), join_(worn), join_(fresh), join_(lay)), "mortar": core(0.105)}


# Where people sit, in sides along the twelve, and how far each reaches in metres.
SEATS = [(2.62, 0.34), (2.95, 0.30), (4.35, 0.32), (7.66, 0.36), (8.05, 0.30), (9.2, 0.33), (10.6, 0.30), (0.4, 0.32)]


def core(inward=0.0, courses=COURSES, per=None):
    """The same outline in one piece: the mortar behind the blocks, or the whole plinth from afar."""
    line = [(y, w) for c in courses for y, w, sharp in c if per is None or sharp or y == 0.632]
    rows = []
    for y, w in line:
        p = corner(np.arange(12), w - inward)
        rows.append(np.column_stack([p[:, 0], np.full(12, y - inward * (y > 0.6)), p[:, 1]]))
    P = np.array(rows)
    i = np.arange(len(P) * 12).reshape(len(P), 12)
    j = np.roll(i, -1, 1)
    T = np.concatenate([np.stack([i[:-1], i[1:], j[:-1]], -1).reshape(-1, 3), np.stack([j[:-1], i[1:], j[1:]], -1).reshape(-1, 3)])
    V = np.concatenate([P.reshape(-1, 3), [[0, P[-1, 0, 1], 0]]])
    T = np.concatenate([T, np.column_stack([i[-1], np.full(12, len(V) - 1), j[-1]])])
    return V, T


def slab(top=3.0, low=2.86, half=(3.12, 2.98), sides=48):
    """The bronze plate the figure is cast on."""
    a = np.linspace(0, 2 * np.pi, sides, endpoint=False)
    squarer = 1 + 0.035 * np.cos(4 * a)
    rows = [(low, 1.0), (top - 0.035, 1.0), (top - 0.010, 0.994), (top, 0.982), (top + 0.004, 0.5)]
    P = np.array([np.column_stack([np.cos(a) * half[0] * squarer * q, np.full(sides, y), np.sin(a) * half[1] * squarer * q]) for y, q in rows])
    i = np.arange(len(P) * sides).reshape(len(P), sides)
    j = np.roll(i, -1, 1)
    T = np.concatenate([np.stack([i[:-1], i[1:], j[:-1]], -1).reshape(-1, 3), np.stack([j[:-1], i[1:], j[1:]], -1).reshape(-1, 3)])
    V = np.concatenate([P.reshape(-1, 3), [[0, top + 0.004, 0]]])
    return V, np.concatenate([T, np.column_stack([i[-1], np.full(sides, len(V) - 1), j[-1]])])
