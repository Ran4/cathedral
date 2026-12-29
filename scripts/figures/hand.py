"""A hand: palm, four fingers and a thumb. Millimetres from the wrist.

Modelled as the wearer's left with its palm turned forward and the thumb out, as the rig holds it.
At rest the fingers are half closed and the hand is rolled a little in, for no one stands with his
palms to the front. A hand that is doing something (`BUSY`) is not rolled: the pose turns the palm.
"""

import numpy as np

from field import curve, smoothstep
from surface import Mesh, face_normals, grid

ROLL = np.radians(24)
# The pieces of the picture (`skin_paint.py`), x0 y0 x1 y1 of 256.
PALM, FINGER = (0, 0, 148, 256), (148, 0, 256, 256)
# Half the breadth of the hand from the wrist to the roots of the fingers.
HALF = curve([-103, -100, -92, -80, -66, -50, -32, -14, 0, 12, 20], [6, 28, 37, 40, 40.5, 38.5, 34.5, 30, 27, 21, 3])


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
    return V, T, N, c.reshape(-1, 3), picture(FINGER, a / (2 * np.pi), (t[:, None] + 0.1) / 1.1)


def thumb_placed(base, length, thick, bends, *how, near):
    V, T, N, c, uv = finger((0, 0, 0), length, thick, 0, bends, near)
    if np.ndim(how[0]) == 0:
        q, w = np.radians(how[0]), np.radians(how[1])
        out = np.array([[np.cos(q), -np.sin(q), 0], [np.sin(q), np.cos(q), 0], [0, 0, 1]])
        turn = np.array([[np.cos(w), 0, np.sin(w)], [0, 1, 0], [-np.sin(w), 0, np.cos(w)]])
        M = out @ turn
    else:  # lay the line from root to tip on the way to the point, and turn the pad as told
        def frame(along, pad):
            along = np.array(along, float) / np.linalg.norm(along)
            pad = np.array(pad, float) - along * np.dot(pad, along)
            pad /= np.linalg.norm(pad)
            return np.column_stack([np.cross(along, pad), along, pad])

        tip = V[-1]
        end = np.radians(sum(bends))
        M = frame(np.subtract(how[0], base), how[1]) @ frame(tip, (0, np.sin(end), np.cos(end))).T
    return V @ M.T + base, T, N @ M.T, c, uv


def hand(detail, male=True, doing=None):
    near = detail == "near"
    shape = BUSY[doing] if doing else {}
    parts = []
    y = np.array([20, 12, 2, -14, -32, -50, -66, -80, -92, -100, -103]) if near else np.array([20, 0, -45, -88, -103])
    half = HALF(y)
    deep = curve([20, 12, 0, -14, -32, -50, -66, -80, -92, -100, -103], [3, 17, 20, 20, 18.5, 16.5, 15, 13.5, 12, 9, 3])(y) * shape.get("deep", 1.0)
    if doing:  # bent fingers no longer hide the end of the palm, so it is closed
        half[-1], deep[-1] = 0.3, 0.3
    a = np.linspace(0, 2 * np.pi, (12 if near else 8) + 1)
    P = []
    for h, b, d in zip(y, half, deep):
        s, k = np.sin(a), np.cos(a)
        x = b * np.sign(s) * np.abs(s) ** 0.8
        f = d * np.sign(k) * np.abs(k) ** 0.85
        # The ball of the thumb and the heel of the hand stand out on the palm.
        ball = shape.get("ball", 8.5) * np.exp(-(((x - 20) / 15) ** 2) - ((h + 34) / 24) ** 2) + 5.5 * np.exp(-(((x + 20) / 13) ** 2) - ((h + 42) / 26) ** 2)
        f = f + np.where(k > 0, ball * k, 0) - shape.get("back", 1.5)
        P.append(np.column_stack([x, np.full(len(a), float(h)), f]))
    P = np.array(P)
    V, T, N = sheet(P)
    # Closed at the wrist, but shaded as if it went on into the arm.
    N[:, 1] *= smoothstep(8, -16, V[:, 1])
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    c = np.ones((len(V), 3))
    c *= (1 - 0.14 * smoothstep(-80, -98, V[:, 1]))[:, None]
    parts.append((V, T, N, c, picture(PALM, a / (2 * np.pi), (20 - y[:, None]) / 123)))
    if near:
        for x, y0, length, thick, fan, bends in shape.get("fingers", FINGERS):
            parts.append(finger((x, y0, -1.0), length, thick, fan, bends, True))
    else:  # further off, two broad fingers for the four
        parts.append(finger((18, -88, -1.0), 76, 15.5, 2, (14, 22, 13), False))
        parts.append(finger((-17, -83, -1.0), 68, 14.5, -4, (19, 28, 17), False))
    # The thumb stands off the edge of the palm and turns in over it.
    parts.append(thumb_placed(*shape.get("thumb", THUMB), near=near))
    base = np.cumsum([0] + [len(p[0]) for p in parts])
    V = np.concatenate([p[0] for p in parts])
    T = np.concatenate([p[1] + b for p, b in zip(parts, base)])
    N = np.concatenate([p[2] for p in parts])
    c = np.concatenate([p[3] for p in parts])
    uv = np.concatenate([p[4] for p in parts])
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
