"""A hand at rest: palm, four fingers half closed over it, a thumb. Millimetres from the wrist.

Modelled as the wearer's left with its palm turned forward and the thumb out, as the rig holds it,
then rolled a little in, for no one stands with his palms to the front.
"""

import numpy as np

from field import curve, smoothstep
from surface import Mesh, face_normals, grid

ROLL = np.radians(24)
# From the thumb's side: where a finger leaves the palm (x, y), its length, its thickness, how it
# fans out, and the bend of its three joints in degrees.
FINGERS = (
    (27.5, -86, 72, 8.8, 4.0, (12, 20, 12)),
    (9.5, -90, 80, 9.1, 1.0, (15, 24, 14)),
    (-9.0, -87, 75, 8.6, -2.5, (18, 27, 16)),
    (-26.0, -79, 59, 7.6, -7.0, (20, 30, 18)),
)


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


def finger(base, length, thick, fan, bends, near, thumb=False):
    """Three bones, swelling at the joints; f is forward, over the palm."""
    bones = np.array([0.45, 0.31, 0.24]) * length
    t = np.array([-0.10, 0.0, 0.22, 0.40, 0.45, 0.52, 0.68, 0.76, 0.82, 0.90, 0.965, 1.0]) if near else np.array([-0.08, 0.35, 0.7, 0.93, 1.0])
    swell = curve([-0.1, 0.0, 0.22, 0.45, 0.60, 0.76, 0.88, 0.965, 1.0], [1.05, 1.06, 0.98, 1.05, 0.93, 0.97, 0.88, 0.60, 0.10])
    lean = np.radians(fan)
    out, frames = [], []
    for q in t:
        s, at, angle = q * length, np.array(base, float), np.radians(bends[0])
        for k, bone in enumerate(bones):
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
        out.append(at)
        frames.append((across / np.linalg.norm(across), palm))
    P = tube(out, frames, thick * swell(t), 8 if near else 5, 0.94)
    V, T, N = sheet(P)
    rows, cols = P.shape[:2]
    c = np.ones((rows, cols, 3))
    a = np.linspace(0, 2 * np.pi, cols)
    side = np.abs(np.sin(a))
    c *= (1 - 0.22 * smoothstep(0.35, -0.05, t)[:, None] * side)[..., None]
    c *= (1 - 0.10 * np.exp(-(((t - 0.45) / 0.05) ** 2) - 0)[:, None] * (np.cos(a) < -0.3))[..., None]
    c = c * (1 + smoothstep(0.7, 1.0, t)[:, None, None] * np.array([0.06, -0.03, -0.03]))
    nail = (t > 0.84) & (t < 0.98)
    c[np.ix_(nail, np.cos(a) < -0.5)] = [1.16, 1.06, 1.00]
    return V, T, N, c.reshape(-1, 3)


def hand(detail, male=True):
    near = detail == "near"
    parts = []
    y = np.array([20, 12, 2, -14, -32, -50, -66, -80, -92, -100, -103]) if near else np.array([20, 0, -45, -88, -103])
    half = curve([20, 12, 0, -14, -32, -50, -66, -80, -92, -100, -103], [3, 21, 27, 30, 34.5, 38.5, 40.5, 40, 37, 28, 6])(y)
    deep = curve([20, 12, 0, -14, -32, -50, -66, -80, -92, -100, -103], [3, 17, 20, 20, 18.5, 16.5, 15, 13.5, 12, 9, 3])(y)
    a = np.linspace(0, 2 * np.pi, (12 if near else 8) + 1)
    P = []
    for h, b, d in zip(y, half, deep):
        s, k = np.sin(a), np.cos(a)
        x = b * np.sign(s) * np.abs(s) ** 0.8
        f = d * np.sign(k) * np.abs(k) ** 0.85
        # The ball of the thumb and the heel of the hand stand out on the palm.
        ball = 8.5 * np.exp(-(((x - 20) / 15) ** 2) - ((h + 34) / 24) ** 2) + 5.5 * np.exp(-(((x + 20) / 13) ** 2) - ((h + 42) / 26) ** 2)
        f = f + np.where(k > 0, ball * k, 0) - 1.5
        P.append(np.column_stack([x, np.full(len(a), float(h)), f]))
    P = np.array(P)
    V, T, N = sheet(P)
    c = np.ones((len(V), 3))
    front = N[:, 2] > 0.3
    c[front] *= [1.03, 0.97, 0.95]
    c *= (1 - 0.14 * smoothstep(-80, -98, V[:, 1]))[:, None]
    knuckle = np.exp(-(((V[:, 1] + 86) / 9) ** 2)) * (N[:, 2] < -0.3)
    c *= 1 + knuckle[:, None] * np.array([0.05, -0.05, -0.05])
    parts.append((V, T, N, c))
    if near:
        for x, y0, length, thick, fan, bends in FINGERS:
            parts.append(finger((x, y0, -1.0), length, thick, fan, bends, True))
    else:  # further off, two broad fingers for the four
        parts.append(finger((18, -88, -1.0), 76, 15.5, 2, (14, 22, 13), False))
        parts.append(finger((-17, -83, -1.0), 68, 14.5, -4, (19, 28, 17), False))
    # The thumb stands off the edge of the palm and turns in over it.
    V, T, N, c = finger((0, 0, 0), 64, 10.6, 0, (4, 16, 12), near)
    q = np.radians(36)
    R = np.array([[np.cos(q), -np.sin(q), 0], [np.sin(q), np.cos(q), 0], [0, 0, 1]])
    w = np.radians(-62)  # its pad looks at the fingers
    W = np.array([[np.cos(w), 0, np.sin(w)], [0, 1, 0], [-np.sin(w), 0, np.cos(w)]])
    M = R @ W
    parts.append((V @ M.T + [25, -36, 5], T, N @ M.T, c))
    base = np.cumsum([0] + [len(p[0]) for p in parts])
    V = np.concatenate([p[0] for p in parts])
    T = np.concatenate([p[1] + b for p, b in zip(parts, base)])
    N = np.concatenate([p[2] for p in parts])
    c = np.concatenate([p[3] for p in parts])
    s, k = np.sin(ROLL), np.cos(ROLL)
    roll = np.array([[k, 0, -s], [0, 1, 0], [s, 0, k]])
    V, N = V @ roll.T, N @ roll.T
    size = np.array([1.0, 1.0, 1.0]) if male else np.array([0.88, 0.94, 0.88])
    V = V * size
    d1, d2, d3 = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]
    T = T[np.linalg.norm(np.cross(d2 - d1, d3 - d1), axis=1) > 0.05]
    return Mesh(V, T, N, np.zeros((len(V), 2))), c


def mirror(mesh):
    return Mesh(mesh.P * [-1, 1, 1], mesh.T[:, ::-1], mesh.N * [-1, 1, 1], mesh.uv)
