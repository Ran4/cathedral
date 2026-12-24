"""Everything a statue is made of, as named meshes in the millimetres of body.py. Runs in Blender."""

from pathlib import Path

import numpy as np

import body
import cloth
import dress
import gold
import volume
import wings
from field import cast, smoothstep


def cord(line, thick, turns, strands=2, sides=6):
    """A rope along a line of points: strands wound round each other."""
    line = np.asarray(line, float)
    way = wings.unit(np.gradient(line, axis=0))
    x = wings.unit(np.cross(way, [0.13, 1.0, 0.21]))
    z = np.cross(way, x)
    t = np.linspace(0, 1, len(line))
    out = []
    for k in range(strands):
        a = 2 * np.pi * (turns * t + k / strands)
        out.append(wings.tube(line + (np.cos(a)[:, None] * x + np.sin(a)[:, None] * z) * thick * 0.52, np.full(len(line), thick * 0.56), sides))
    return wings.join(out)


def girdle(V, height, thick=7.5):
    """Round the waist of a finished gown, tied in front with two ends that hang."""
    a = np.linspace(0, 2 * np.pi, 97)
    ring = V[np.abs(V[:, 1] - height) < 16]
    turn = np.arctan2(ring[:, 0], ring[:, 2])
    far = np.hypot(ring[:, 0], ring[:, 2])
    r = np.array([np.percentile(far[np.cos(turn - q) > 0.985], 70) for q in a])
    r = np.convolve(np.pad(r[:-1], 5, "wrap"), np.ones(11) / 11, "valid")
    r = np.append(r, r[0]) + 3
    parts = []
    for up in (-7.0, 7.0):
        line = np.column_stack([np.sin(a) * r, height + up + 3 * np.sin(a * 2 + up), np.cos(a) * r])
        parts.append(cord(line, thick, 34))
    front = np.array([0.0, height, r[0] + 6])
    parts.append(gold.ball(front, 15.0, 9))
    for s, long in ((-1, 250.0), (1, 205.0)):
        y = np.linspace(0, -long, 24)
        x = s * (6 + 16 * np.linspace(0, 1, 24) ** 0.7)
        z = np.array([np.percentile(V[(np.abs(V[:, 1] - height - q) < 25) & (np.abs(V[:, 0] - p) < 22) & (V[:, 2] > 0), 2], 92) for p, q in zip(x, y)])
        z = np.convolve(np.pad(z, 3, "edge"), np.ones(7) / 7, "valid") + 5
        line = np.column_stack([x, height + y, z])
        parts.append(cord(line, thick * 0.86, 9))
        end = line[-1]
        parts.append(gold.lathe([(end[1] - 46, 13), (end[1] - 30, 11), (end[1] - 12, 9), (end[1] - 4, 11), (end[1] + 3, 6)], 9, (end[0], end[2]), ribs=lambda q, h: 1 + 0.12 * np.cos(q * 9)))
    return wings.join(parts)


def brooch(at, face, r=17.0):
    z = wings.unit(face)
    x = wings.unit(np.cross((0, 1, 0), z))
    y = np.cross(z, x)
    a = np.linspace(0, 2 * np.pi, 18, endpoint=False)
    rows = [(1.0, -5), (1.0, 2.5), (0.86, 5), (0.70, 3), (0.52, 3), (0.40, 6.5), (0.05, 8)]
    return wings.skin(np.array([np.asarray(at, float) + (np.cos(a)[:, None] * x + np.sin(a)[:, None] * y) * r * q + z * h for q, h in rows]))


def quads(Q):
    return np.concatenate([Q[:, [0, 1, 2]], Q[:, [0, 2, 3]]])


def thickened(V, Q, thick, keep=None):
    """Gives cloth an inside, and an edge where it ends."""
    T = quads(Q)
    N = np.zeros_like(V)
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    for k in range(3):
        np.add.at(N, T[:, k], n)
    N = wings.unit(N + 1e-12)
    E = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]])
    key = np.sort(E, 1)
    _, first, count = np.unique(key, axis=0, return_index=True, return_counts=True)
    rim = E[first[count == 1]]
    m = len(V)
    side = np.concatenate([np.column_stack([rim[:, 1], rim[:, 0], rim[:, 0] + m]), np.column_stack([rim[:, 1], rim[:, 0] + m, rim[:, 1] + m])])
    return np.concatenate([V, V - N * thick]), np.concatenate([T, T[:, ::-1] + m, side])


def outward(V, T, centre=(0.0, None, 0.0)):
    """Turns cloth so that its face looks away from the body."""
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    way = V[T].mean(1) * [1, 0, 1]
    return T if (n * way).sum() > 0 else T[:, ::-1]


def cloths(folder, name, times=3, thick=5.0):
    z = np.load(Path(folder) / f"{name}.npz")
    V, Q = z["V"], z["Q"]
    if outward(V, quads(Q)) is not None:
        T = quads(Q)
        n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
        if (n * (V[T].mean(1) * [1, 0, 1])).sum() < 0:
            Q = Q[:, ::-1]
    V = cloth.smoothed(V, Q, times)
    return V, Q, thickened(V, Q, thick)


LEVELS = ("near", "mid", "far")


def tamed(V, figure):
    """Lays the edges of the gown under the arms back against the body, and draws in the points that
    the simulation has left on the breast."""
    w = smoothstep(1225, 1285, V[:, 1]) * smoothstep(92, 122, np.abs(V[:, 0]))
    k = np.flatnonzero(w > 0.01)
    P = V[k]
    d = figure.torso(P)
    g = np.stack([figure.torso(P + e) - figure.torso(P - e) for e in np.eye(3)], 1)
    P = P - wings.unit(g) * (np.maximum(d - 7, 0) * w[k])[:, None]
    V = V.copy()
    V[k] = P
    return V


def dawn(folder, step=3.0):
    d = body.Dawn()
    head = volume.mesh(lambda P: np.minimum(d.bare(P), d.hair(P)), (-262, 1250, -200), (200, 2060, 190), step)
    feet = volume.mesh(d.feet, (-180, -6, -200), (190, 150, 260), step * 1.5)
    low = volume.mesh(d.arms, (120, 1000, -110), (300, 1420, 330), step)
    gown, Q, _ = cloths(folder, "dawn-gown", 5)
    calm = cloth.smoothed(gown, Q, 24)
    gown = gown + (calm - gown) * (smoothstep(1110, 1160, gown[:, 1]) * smoothstep(1400, 1350, gown[:, 1]))[:, None]
    gown = tamed(gown, d)
    cloak = cloths(folder, "dawn-cloak", 6)[2]
    F, Q2 = dress.fall([(234, 1132, -46), (239, 1128, 20), (231, 1098, 100), (225, 1082, 158)], (1, 0, 0.05), 520.0, 250.0, seed=4)
    T = quads(Q2)
    n = np.cross(F[T[:, 1]] - F[T[:, 0]], F[T[:, 2]] - F[T[:, 0]])
    outer = T.min(1) > len(F) * 0.7
    if n[outer][:, 0].sum() < 0:
        Q2 = Q2[:, ::-1]
    pins = wings.join([brooch((100, 1380, 60), (0.35, 0.25, 0.9)), brooch((-88, 1420, 64), (-0.3, 0.3, 0.9))])
    return {
        "bronze": {
            "head": head, "arm": low, "feet": feet, "gown": thickened(gown, Q, 5.0), "cloak": cloak, "fall": thickened(F, Q2, 9.0),
            "girdle": girdle(gown, dress.WAIST), "pins": pins, "wings": {k: wings.join(wings.dawn(k)) for k in LEVELS},
        },
        "gold": {"lantern": {k: gold.lantern(k == "near") for k in LEVELS}},
        "light": {"flame": gold.flame()},
    }


def depth_at(mesh, x, y, front=True):
    """Where a line along f meets a mesh first, from before or from behind, and the way it looks there."""
    V, T = mesh
    a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]
    near = (np.minimum.reduce([a[:, 0], b[:, 0], c[:, 0]]) <= x) & (np.maximum.reduce([a[:, 0], b[:, 0], c[:, 0]]) >= x)
    near &= (np.minimum.reduce([a[:, 1], b[:, 1], c[:, 1]]) <= y) & (np.maximum.reduce([a[:, 1], b[:, 1], c[:, 1]]) >= y)
    a, b, c = a[near], b[near], c[near]
    d = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (c[:, 0] - a[:, 0]) * (b[:, 1] - a[:, 1])
    d = np.where(np.abs(d) < 1e-9, 1e-9, d)
    u = ((x - a[:, 0]) * (c[:, 1] - a[:, 1]) - (c[:, 0] - a[:, 0]) * (y - a[:, 1])) / d
    v = ((b[:, 0] - a[:, 0]) * (y - a[:, 1]) - (x - a[:, 0]) * (b[:, 1] - a[:, 1])) / d
    on = (u >= 0) & (v >= 0) & (u + v <= 1)
    if not on.any():
        return None, None
    f = (a[:, 2] + u * (b[:, 2] - a[:, 2]) + v * (c[:, 2] - a[:, 2]))[on]
    k = f.argmax() if front else f.argmin()
    n = np.cross(b[on][k] - a[on][k], c[on][k] - a[on][k])
    n = n / np.linalg.norm(n)
    s = 1 if front else -1
    return f[k], n * np.sign(n[2] * s + 1e-9)


def seraph(folder, step=3.0):
    s = body.Seraph()
    hands = volume.mesh(s.bare, (-240, 1040, -150), (240, 1780, 260), step)
    feet = volume.mesh(s.feet, (-180, -6, -200), (190, 150, 260), step * 1.5)
    gown, _, sheet = cloths(folder, "seraph-gown", 5)
    sleeves = cloths(folder, "seraph-sleeves", 7)[2]
    veil = cloths(folder, "seraph-veil", 2, 3.5)[2]
    flock = wings.join(wings.seraph("near"))
    eyes = {k: [] for k in LEVELS}
    for x, y in wings.spots(gold.EYES):
        for side in (1, -1):
            for front in (True, False):
                at, n = depth_at(flock[:2], side * x, y, front)
                if at is None:
                    print("no feather under the eye at", side * x, y)
                    continue
                n = wings.unit(n * [0.4, 0.4, 1])
                tilt = side * (0.35 if y > 1450 else -0.75) * (1 if front else -1)
                for k in LEVELS:
                    eyes[k].append(gold.eye(np.array([side * x, y, at]) + n * 2.0, n, (30.0, 13.5), tilt, k == "near"))
    ys = np.linspace(1700, 1560, 15)
    line = np.array([[0.0, y, (depth_at(veil, 0.01, y)[0] or 90.0) + 0.6] for y in ys])
    line[:, 2] = np.convolve(np.pad(line[:, 2], 1, "edge"), [0.25, 0.5, 0.25], "valid")
    seam = wings.tube(line, 4.6 * np.sin(np.linspace(0.12, np.pi - 0.12, 15)) ** 0.5, 6, 0.55, (0, 0, 1))
    return {
        "bronze": {"hands": hands, "feet": feet, "gown": sheet, "sleeves": sleeves, "veil": veil, "girdle": girdle(gown, dress.WAIST), "wings": {k: wings.join(wings.seraph(k)) for k in LEVELS}},
        "gold": {"halo": {k: gold.halo(k == "near") for k in LEVELS}, "eyes": {k: wings.join(v) for k, v in eyes.items()}, "seam": seam},
    }
