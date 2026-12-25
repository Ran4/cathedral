"""The swaddled child that a mother holds up to the window: linen wound crosswise, a cap, and a face asleep.

Metres, the head at +Y and the face to -Z. The hands of its mother know the measures (`supporting_arm` in
src/smart_actors/body/spare_shadow.rs), so the bundle keeps to the rings it always had.
"""
import numpy as np

from form import CLOTH, PLAIN, REPEAT, Form, unit
from skin import face_normals, noise, sheet, turn_out

# Height, breadth and depth of half the bundle.
RINGS = np.array([(-0.261, 0.0003, 0.0003), (-0.259, 0.022, 0.019), (-0.249, 0.048, 0.042), (-0.215, 0.073, 0.064), (-0.138, 0.089, 0.079), (-0.045, 0.101, 0.088), (0.045, 0.104, 0.091), (0.100, 0.098, 0.087), (0.127, 0.081, 0.075), (0.138, 0.056, 0.052), (0.149, 0.032, 0.030), (0.154, 0.0003, 0.0003)])
LINEN, BAND, WOOL = np.array([0.60, 0.55, 0.46]), np.array([0.50, 0.43, 0.33]), np.array([0.325, 0.23, 0.20])
SKIN, CHEEK, LIP = np.array([0.655, 0.520, 0.395]), np.array([0.655, 0.460, 0.355]), np.array([0.545, 0.360, 0.295])
LID = np.array([0.36, 0.24, 0.20])
HEAD, SIZE = np.array([0.0, 0.170, -0.030]), np.array([0.058, 0.066, 0.064])


def ring(y):
    return np.stack([np.interp(y, RINGS[:, 0], RINGS[:, k]) for k in (1, 2)], -1) * 1.015


def there_and_back(x):
    """Over the breadth of a band of the picture and back again, so that no seam shows."""
    return np.abs(x % 2 - 1)


def bump(x, y, at, wide):
    return np.exp(-(((x - at[0]) / wide[0]) ** 2 + ((y - at[1]) / wide[1]) ** 2))


def grid(f, P, U, colour, band=CLOTH, inside=None):
    """A sheet that closes round, seen from outside its middle."""
    rows, cols = P.shape[:2]
    V, T = P.reshape(-1, 3), sheet(P)
    middle = np.repeat(P.mean(1), cols, 0) if inside is None else np.tile(inside, (len(V), 1))
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    if (n * (V[T[:, 0]] - middle[T[:, 0]])).sum() < 0:
        T = T[:, ::-1]
    N = face_normals(V, T).reshape(rows, cols, 3)
    N[:, 0] = N[:, -1] = unit(N[:, 0] + N[:, -1])
    f.add(V, T, N.reshape(-1, 3), np.stack([U[..., 0], band[0] + band[1] * U[..., 1]], -1).reshape(-1, 2), colour)


def cloth(f):
    y = np.concatenate([[-0.261, -0.260], np.linspace(-0.258, -0.215, 7), np.linspace(-0.200, 0.100, 21), np.linspace(0.109, 0.138, 5), [0.144, 0.149, 0.152, 0.154]])
    a = np.linspace(0, 2 * np.pi, 41)
    Y, A = np.meshgrid(y, a, indexing="ij")
    # Turned a little about the child as it was wound.
    crease = np.sin(5 * A + 26 * Y) * 0.5 + np.sin(3 * A - 34 * Y + 1.0) * 0.5
    R = ring(Y) * (1 + 0.016 * crease * np.clip((0.12 - np.abs(Y + 0.06)) / 0.05 + 1, 0, 1))[..., None]
    P = np.stack([R[..., 0] * np.cos(A), Y, R[..., 1] * np.sin(A)], -1)
    U = np.stack([Y / REPEAT * 3 + 0.21 * np.sin(A + 1), there_and_back(4 * A / np.pi + 0.4)], -1)
    grid(f, P, U, (LINEN * (0.93 + 0.10 * crease)[..., None]).reshape(-1, 3))


def band(f, turn, start, lift, seed):
    """A strip wound from the feet to the shoulders."""
    s = np.linspace(0, 1, 91)
    a = start + turn * s * 2 * np.pi * 2.25
    y = -0.222 + 0.318 * s
    across = np.array([-1.0, -0.82, 0.82, 1.0])
    out = np.array([-0.0015, lift, lift, -0.0015]) + 0.0
    slope = turn * 0.105  # the edges lie square to the way it runs
    tucked = 0.008 * np.clip(1 - np.minimum(s, 1 - s) / 0.03, 0, 1)
    P = []
    for w, o in zip(across, out):
        aa, yy = a - w * 0.0165 * slope * 9, y + w * 0.0165
        r = ring(yy) + 0.0010 + (o - tucked)[:, None]
        P.append(np.stack([r[:, 0] * np.cos(aa), yy, r[:, 1] * np.sin(aa)], -1))
    P = np.stack(P, 1)
    V, T = P.reshape(-1, 3), sheet(P)
    n = unit(np.stack([V[:, 0], np.zeros(len(V)), V[:, 2]], -1))
    T = turn_out(V, T, n)
    N = face_normals(V, T)
    U = np.stack(np.broadcast_arrays(s[:, None] * 5.6 + seed * 0.37, CLOTH[0] + CLOTH[1] * (0.5 + 0.13 * across[None])), -1).reshape(-1, 2)
    shade = BAND * (1 + 0.05 * np.sin(17 * s + seed))[:, None, None] * np.array([0.72, 1.03, 1.03, 0.72])[None, :, None]
    f.add(V, T, N, U, np.broadcast_to(shade, P.shape).reshape(-1, 3))


def face(f):
    """Rings about the line of sight, close together where the features are."""
    t = np.radians(np.concatenate([np.linspace(0, 56, 29), np.linspace(63, 126, 6)]))
    a = np.linspace(0, 2 * np.pi, 53)
    B, A = np.meshgrid(t, a, indexing="ij")
    D = np.stack([np.sin(B) * np.cos(A), np.sin(B) * np.sin(A), -np.cos(B)], -1)
    P = D * SIZE
    x, y = P[..., 0], P[..., 1]
    m = np.abs(x)
    front = np.clip(-D[..., 2] * 2, 0, 1)
    cheek = bump(m, y, (0.029, -0.019), (0.016, 0.015))
    lips = bump(x, y, (0, -0.0275), (0.0095, 0.0045))
    forward = (
        0.0050 * cheek
        - 0.0040 * bump(m, y, (0.0215, 0.007), (0.012, 0.008))
        + 0.0030 * bump(m, y, (0.0215, 0.005), (0.0085, 0.0055))
        + 0.0072 * bump(x, y, (0, -0.0080), (0.0066, 0.0075))
        + 0.0024 * bump(m, y, (0.0064, -0.0105), (0.0042, 0.0045))
        + 0.0030 * bump(x, y, (0, 0.004), (0.0055, 0.014))
        + 0.0045 * lips
        - 0.0022 * bump(x, y, (0, -0.0275), (0.0110, 0.0012))
        + 0.0045 * bump(x, y, (0, -0.043), (0.012, 0.008))
        - 0.0018 * bump(x, y, (0, -0.0355), (0.012, 0.0035))
    )
    P = P + HEAD
    P[..., 2] -= forward * front
    c = SKIN + (CHEEK - SKIN) * (0.75 * cheek + 0.5 * bump(x, y, (0, -0.010), (0.007, 0.006)))[..., None]
    c = c + (LIP - c) * np.clip(1.15 * bump(x, y, (0, -0.0275), (0.0095, 0.0040)), 0, 0.85)[..., None]
    c = c * (1 - 0.16 * bump(m, y, (0.0215, 0.011), (0.011, 0.005)) - 0.45 * bump(x, y, (0, -0.0277), (0.0105, 0.0010)) - 0.22 * bump(m, y, (0.0040, -0.0165), (0.0025, 0.0016)))[..., None]
    grid(f, P, np.full(P.shape[:2] + (2,), 0.5), c.reshape(-1, 3), PLAIN, HEAD)  # skin has no grain
    fore = P[:29].reshape(-1, 3)

    def surface(x, y):
        near = np.argsort((fore[:, 0] - x) ** 2 + (fore[:, 1] - y) ** 2)[:4]
        return fore[near, 2].mean()

    for s in (-1, 1):
        # Shut lids, their lashes down on the cheek, and a brow that is hardly there.
        k = np.linspace(-1, 1, 9)
        for wide, at, sag, thick, colour in ((0.0092, 0.0035, 0.0032, 0.00075, LID), (0.0120, 0.0190, -0.0026, 0.0006, SKIN * 0.72)):
            line = np.array([(s * 0.0215 + wide * q, 0.170 + at - sag * (1 - q * q), 0.0) for q in k])
            line[:, 2] = [surface(p[0], p[1]) - 0.0003 for p in line]
            line[1:-1, 2] = (line[:-2, 2] + 2 * line[1:-1, 2] + line[2:, 2]) / 4
            f.cord(line, thick * np.sqrt(np.clip(1.05 - k * k, 0.05, 1)), colour, sides=4, tone=0.0)


def cap(f):
    """Linen drawn over the head and tied under the chin, its rim rolled back."""
    a = np.linspace(0, 2 * np.pi, 49)
    lean = np.radians(6)
    B0 = np.radians(61) + np.radians(5) * np.sin(a)  # higher over the brow than under the chin
    t = np.linspace(0, 1, 17)
    B = B0[None] + (np.pi - B0[None]) * t[:, None]
    A = np.tile(a, (len(t), 1))
    D = np.stack([np.sin(B) * np.cos(A), np.sin(B) * np.sin(A), -np.cos(B)], -1)
    fold = np.sin(9 * A + 4 * t[:, None]) * np.clip(t[:, None] * 3, 0, 1) * (1 - t[:, None])
    size = SIZE + 0.0065 + 0.010 * np.clip(t[:, None, None] * 1.4, 0, 1) * np.array([0.7, 0.9, 1.0])
    P = HEAD + D * size * (1 + 0.022 * fold)[..., None]
    P[..., 2] += np.sin(lean) * (P[..., 1] - HEAD[1])
    grid(f, P, np.stack([t[:, None] * 0.9 + 0 * A, there_and_back(4 * A / np.pi)], -1), (LINEN * (1.06 + 0.10 * fold)[..., None]).reshape(-1, 3), CLOTH, HEAD)
    ahead = np.array([0.0, 0.0, 1.0])
    f.cord(P[0] + [0, 0, 0.001], 0.0056, LINEN * 0.98, CLOTH, 7, closed=True, tone=0.0, up=ahead)
    f.cord(P[1] + (P[1] - HEAD) * 0.02, 0.0030, WOOL, CLOTH, 5, closed=True, tone=0.0, up=ahead)


def shawl(f):
    """Wool about the neck, where the bundle ends and the head begins. It lies clear of the linen."""
    a = np.linspace(0, 2 * np.pi, 41)
    for y, r, thick, turn in ((0.105, (0.086, 0.078), 0.0175, 0.0), (0.122, (0.077, 0.071), 0.0165, 1.7), (0.137, (0.061, 0.057), 0.0150, 3.1)):
        line = np.stack([r[0] * np.cos(a), y + 0.004 * np.sin(a + turn) - 0.010 * np.exp(-((np.sin(a) + 1) / 0.25) ** 2), r[1] * np.sin(a) - 0.004], -1)
        f.cord(line, thick * (1 + 0.12 * np.sin(4 * a + turn)), WOOL, CLOTH, 9, closed=True, tone=0.03, squash=0.85)


def child():
    f = Form(40)
    cloth(f)
    band(f, 1, 0.4, 0.0030, 1)
    band(f, -1, 2.2, 0.0055, 2)
    shawl(f)
    face(f)
    cap(f)
    return f.done()
