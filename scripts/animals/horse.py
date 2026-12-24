"""A heavy cart horse, 1.58 m over the withers, standing square in the harness."""
import sys

import numpy as np

from shapes import Loft, ball, carve, melt, rod, smoothstep, union
from skin import Mesh, agree, cast, cut_up, fall, leaf, noise, onto, outward, sheet, spread, strap, tube
from skin import face_normals
from shapes import slope

# The joints, from the side. The game bends the legs at these (road_carts/horse.rs reads them from the pack).
FORE_X, HIND_X = 0.150, 0.165
FORE = dict(blade=(1.42, -0.40), elbow=(0.925, -0.455), knee=(0.505, -0.490), fetlock=(0.205, -0.480), hoof=(0.0, -0.545))
HIND = dict(hip=(1.215, 0.52), stifle=(0.945, 0.425), hock=(0.605, 0.752), fetlock=(0.215, 0.745), hoof=(0.0, 0.680))
POLL, NECK = (1.875, -1.075), (1.22, -0.50)
DOCK = (1.435, 0.835)

TRUNK = Loft((0.0, 1.0), (0.0, -1.0), [
    # t runs forwards from z = 1, so z = 1 - t; up and down are heights over the street.
    (0.105, 1.26, -1.20, 0.030, 0.55, 2.0),
    (0.150, 1.385, -1.06, 0.160, 0.60, 2.0),
    (0.250, 1.480, -0.98, 0.240, 0.62, 2.2),
    (0.380, 1.542, -0.91, 0.280, 0.60, 2.2),
    (0.520, 1.552, -0.860, 0.300, 0.58, 2.2),
    (0.680, 1.522, -0.810, 0.322, 0.53, 2.2),
    (0.840, 1.500, -0.775, 0.336, 0.46, 2.2),
    (1.000, 1.502, -0.755, 0.336, 0.44, 2.2),
    (1.150, 1.530, -0.745, 0.318, 0.42, 2.1),
    (1.290, 1.572, -0.750, 0.284, 0.42, 1.9),
    (1.400, 1.580, -0.770, 0.256, 0.42, 1.8),
    (1.520, 1.530, -0.810, 0.240, 0.44, 1.9),
    (1.640, 1.420, -0.870, 0.222, 0.46, 2.1),
    (1.730, 1.290, -0.940, 0.175, 0.45, 2.2),
    (1.785, 1.170, -1.040, 0.060, 0.45, 2.0),
])
THROAT = Loft(NECK, POLL, [
    (-0.20, 0.320, 0.265, 0.190, 0.45, 2.0),
    (0.00, 0.300, 0.275, 0.182, 0.45, 2.0),
    (0.18, 0.272, 0.250, 0.158, 0.46, 1.9),
    (0.36, 0.240, 0.215, 0.132, 0.48, 1.9),
    (0.54, 0.204, 0.168, 0.110, 0.50, 1.9),
    (0.68, 0.168, 0.128, 0.094, 0.50, 2.0),
    (0.78, 0.130, 0.095, 0.078, 0.50, 2.0),
    (0.86, 0.060, 0.050, 0.045, 0.50, 2.0),
    (0.885, 0.020, 0.020, 0.015, 0.50, 2.0),
])
MUZZLE = (1.330, -1.385)
FACE = Loft(POLL, MUZZLE, [
    # Up is out of the brow, down is towards the jaw.
    (-0.050, 0.004, 0.012, 0.015, 0.50, 2.0),
    (-0.020, 0.044, 0.070, 0.062, 0.50, 2.0),
    (0.050, 0.081, 0.140, 0.090, 0.55, 2.2),
    (0.120, 0.090, 0.188, 0.106, 0.62, 2.4),
    (0.190, 0.091, 0.205, 0.111, 0.68, 2.5),
    (0.270, 0.087, 0.190, 0.096, 0.70, 2.6),
    (0.350, 0.080, 0.150, 0.077, 0.68, 2.6),
    (0.430, 0.073, 0.117, 0.066, 0.62, 2.5),
    (0.500, 0.068, 0.102, 0.066, 0.55, 2.5),
    (0.560, 0.064, 0.097, 0.071, 0.52, 2.5),
    (0.605, 0.053, 0.086, 0.064, 0.50, 2.4),
    (0.638, 0.022, 0.055, 0.042, 0.48, 2.2),
])
EYE = FACE.point(0.185, 0.036, 0.0965)
NOSTRIL = FACE.point(0.575, 0.030, 0.062)


def at(joints, name, x, dx=0.0, dy=0.0, dz=0.0):
    y, z = joints[name]
    return (x + dx, y + dy, z + dz)


def foreleg(P):
    x = FORE_X
    J = lambda name, dx=0.0, dy=0.0, dz=0.0: at(FORE, name, x, dx, dy, dz)
    return melt([
        (rod(P, J("elbow", 0.020, 0.06, 0.005), J("knee", 0.004, 0.10, 0.008), 0.104, 0.058, 0.84), 0),
        (rod(P, J("elbow", 0.020, -0.04, -0.062), J("knee", 0.002, 0.12, -0.026), 0.056, 0.030), 0.06),  # what lifts the foot
        (ball(P, J("elbow", 0.004, 0.010, 0.086), (0.036, 0.055, 0.040)), 0.05),  # the point of the elbow
        (rod(P, J("knee", 0, 0.14, 0.004), J("knee", 0, 0.02, 0.002), 0.050, 0.054), 0.05),
        (ball(P, J("knee", 0, 0.0, -0.008), (0.057, 0.070, 0.056)), 0.025),
        (ball(P, J("knee", 0, 0.012, 0.040), (0.034, 0.052, 0.030)), 0.03),
        (rod(P, J("knee", 0, -0.05, -0.008), J("fetlock", 0, 0.05, -0.016), 0.041, 0.037), 0.035),
        (rod(P, J("knee", 0, -0.05, 0.034), J("fetlock", 0, 0.03, 0.026), 0.029, 0.028), 0.045),
        *foot(P, J("fetlock"), J("hoof"), 1.12),
    ])


def foot(P, fetlock, hoof, size):
    f, h = np.array(fetlock), np.array(hoof)
    crown = h + [0, 0.098, 0.030]
    # The hoof: a cone cut off along the ground, with its toe ahead and its heels low.
    y = P[:, 1]
    q = np.clip(y / 0.098, 0, 1.25)
    mid = h[2] + 0.004 + 0.026 * q
    wide, long = (0.079 - 0.022 * q) * size, (0.088 - 0.026 * q) * size
    d = np.hypot((P[:, 0] - h[0]) / wide, (P[:, 2] - mid) / long)
    wall = (d - 1) * 0.07
    wall = np.maximum(np.maximum(wall, y - 0.096), -y)
    return [
        (ball(P, f + [0, 0.0, 0.004], (0.047 * size, 0.050, 0.053 * size)), 0.035),
        (ball(P, f + [0, -0.012, 0.050], (0.030 * size, 0.040, 0.028)), 0.035),
        (rod(P, f + [0, -0.03, -0.004], crown + [0, 0.012, 0.004], 0.042 * size, 0.050 * size), 0.035),
        (ball(P, crown, (0.062 * size, 0.026, 0.066 * size)), 0.022),
        (wall, 0.006),
    ]


def hindleg(P):
    x = HIND_X
    J = lambda name, dx=0.0, dy=0.0, dz=0.0: at(HIND, name, x, dx, dy, dz)
    return melt([
        (ball(P, J("hip", -0.010, 0.02, 0.10), (0.155, 0.270, 0.260), 0.25), 0),
        (ball(P, J("stifle", -0.004, 0.09, 0.11), (0.120, 0.200, 0.190), 0.5), 0.10),
        (rod(P, J("hip", -0.010, -0.02, 0.24), J("stifle", 0.0, -0.10, 0.225), 0.125, 0.092, 0.85), 0.10),  # the back of the thigh
        (ball(P, J("stifle", 0.012, 0.0, 0.005), (0.074, 0.095, 0.075)), 0.07),
        (rod(P, J("stifle", 0.004, -0.02, 0.070), J("hock", 0, 0.13, -0.045), 0.118, 0.058, 0.84), 0.07),
        (rod(P, J("stifle", 0.0, -0.05, 0.240), J("hock", 0, 0.085, 0.056), 0.072, 0.025), 0.09),  # the great sinew
        (ball(P, J("hock", 0, 0.0, 0.0), (0.052, 0.085, 0.064), 0.25), 0.035),
        (ball(P, J("hock", 0, 0.060, 0.062), (0.030, 0.044, 0.028), 0.3), 0.03),
        (rod(P, J("hock", 0, -0.05, 0.002), J("fetlock", 0, 0.05, -0.016), 0.045, 0.038), 0.04),
        (rod(P, J("hock", 0, -0.03, 0.048), J("fetlock", 0, 0.03, 0.026), 0.033, 0.029), 0.045),
        *foot(P, J("fetlock"), J("hoof"), 1.06),
    ])


def head(P):
    f = FACE
    d = melt([
        (f(P), 0),
        # The jaw: a flat disc on each side with a groove between the two.
        (ball(P, f.point(0.158, -0.110, 0.070), (0.036, 0.106, 0.112), 0.8), 0.025),
        (rod(P, f.point(0.215, -0.182, 0.040), f.point(0.47, -0.092, 0.026), 0.024, 0.017), 0.05),
        # Cheek bone, the arch over the eye with its lids, and the lips.
        (rod(P, f.point(0.225, 0.012, 0.095), f.point(0.345, 0.012, 0.066), 0.012, 0.007), 0.05),
        (ball(P, f.point(0.168, 0.042, 0.074), (0.026, 0.025, 0.058), 0.95), 0.06),
        (ball(P, EYE - [0.010, 0, 0], (0.024, 0.033, 0.037), 0.5), 0.02),
        (ball(P, f.point(0.606, -0.062, 0.0), (0.044, 0.030, 0.036)), 0.03),
        (ball(P, f.point(0.612, 0.012, 0.022), (0.046, 0.042, 0.040)), 0.045),
        (ball(P, NOSTRIL - [0.004, 0, 0], (0.024, 0.040, 0.034), -0.5), 0.030),
    ])
    d = carve(d, ball(P, f.point(0.160, -0.215, 0.0), (0.022, 0.035, 0.14), 0.80), 0.035)
    # The hollow over the eye, the hole of the nose, the line of the mouth.
    d = carve(d, ball(P, f.point(0.100, 0.036, 0.112), 0.018), 0.028)
    d = carve(d, ball(P, EYE + [0.0155, 0.001, -0.002], (0.014, 0.0175, 0.0300), 0.42), 0.007)
    d = carve(d, rod(P, NOSTRIL + [0.016, 0.016, 0.004], NOSTRIL + [0.018, -0.010, -0.010], 0.007, 0.012), 0.012)
    slit = rod(P, f.point(0.510, -0.050, 0.092), f.point(0.665, -0.036, 0.050), 0.004)
    d = carve(d, slit, 0.012)
    return np.minimum(d, ball(P, EYE - [0.0165, 0, 0], 0.0265))


def body(P):
    muscles = melt([
        (TRUNK(P), 0),
        (THROAT(P), 0.13),
        (rod(P, (0.0, 1.46, -0.42), (0.0, 1.55, -0.62), 0.110, 0.100), 0.10),  # the crest runs into the withers
        # Shoulder: the blade with its ridge, the point of the shoulder, and what draws back the elbow.
        (rod(P, (0.155, 1.40, -0.360), (0.205, 1.12, -0.620), 0.105, 0.105, 0.50), 0.10),
        (ball(P, (0.180, 1.08, -0.655), (0.070, 0.110, 0.080)), 0.09),
        (rod(P, (0.205, 1.24, -0.43), (0.178, 0.98, -0.415), 0.130, 0.090, 0.60), 0.08),
        (ball(P, (0.095, 1.02, -0.690), (0.120, 0.140, 0.080)), 0.09),  # the breast
        (ball(P, (0.090, 0.84, -0.500), (0.110, 0.075, 0.140)), 0.08),
        (ball(P, (0.0, 1.13, -0.690), (0.150, 0.190, 0.115)), 0.08),
        (ball(P, (0.0, 1.27, 0.755), (0.130, 0.180, 0.110)), 0.08),
        # Croup, the point of the hip and the seat.
        (ball(P, (0.140, 1.390, 0.470), (0.150, 0.150, 0.290), -0.10), 0.10),
        (ball(P, (0.240, 1.385, 0.290), (0.045, 0.045, 0.055)), 0.08),
        (ball(P, (0.105, 1.220, 0.780), (0.085, 0.170, 0.100)), 0.09),
    ])
    # The flank sinks in before the thigh, the back has a furrow, and the breast one too.
    d = carve(muscles, ball(P, (0.365, 1.18, 0.245), (0.055, 0.15, 0.080)), 0.10)
    d = carve(d, ball(P, (0.0, 1.00, -0.835), (0.020, 0.12, 0.040)), 0.09)
    return carve(d, ball(P, (0.215, 1.33, -0.770), (0.050, 0.20, 0.055), 0.75), 0.09)  # before the shoulder


def field(P):
    P = np.column_stack([np.abs(P[:, 0]), P[:, 1:]])
    d = union(body(P), foreleg(P), 0.075)
    d = union(d, hindleg(P), 0.085)
    return union(d, head(P), 0.035)


BOX = ((-0.40, -0.02, -1.62), (0.40, 2.02, 1.02))


# --- Joints --------------------------------------------------------------------------------------

LEGS = ("fl", "fr", "hl", "hr")
JOINTS = ["body", "neck", "head", "jaw", "ear_l", "ear_r", "tail", "switch"] + [f"{leg}_{part}" for leg in LEGS for part in ("upper", "lower", "hoof", "cannon")]
J = {name: k for k, name in enumerate(JOINTS)}
EAR = FACE.point(0.010, 0.050, 0.060)
REST = {"body": (0, 0, 0), "neck": (0, 1.290, -0.470), "head": (0, 1.850, -1.040), "jaw": tuple(FACE.point(0.110, -0.070)),
        "ear_l": tuple(EAR * [-1, 1, 1]), "ear_r": tuple(EAR), "tail": (0, 1.440, 0.830), "switch": (0, 1.080, 0.985)}
for leg, x, joints, names in (("f", FORE_X, FORE, ("blade", "elbow", "hoof", "knee")), ("h", HIND_X, HIND, ("hip", "stifle", "hoof", "hock"))):
    for side, s in (("l", -1), ("r", 1)):
        for part, name in zip(("upper", "lower", "hoof", "cannon"), names):
            REST[f"{leg}{side}_{part}"] = (s * x, *joints[name])
MIRROR = [J[n.replace("_l", "_r") if n == "ear_l" else n.replace("_r", "_l") if n == "ear_r" else n[0] + {"l": "r", "r": "l"}[n[1]] + n[2:] if n[:2] in LEGS else n] for n in JOINTS]


def weights(P):
    """How much each joint carries a place on the right half."""
    P = np.asarray(P, float)
    x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]
    ss = smoothstep
    w = np.zeros((len(P), len(JOINTS)))
    # The foreleg: below the breast it is all leg, and the shoulder glides over the ribs.
    ahead = 1 - ss(-0.22, -0.10, z)
    line = -0.455 + (y - 0.925) / 0.495 * 0.055
    beside = 1 - ss(0.095, 0.185, np.abs(z - line))  # what is behind the elbow is ribs
    within = np.maximum(ss(0.045, 0.110, x) * beside, 1 - ss(0.70, 0.755, y)) * ahead
    hoof = 1 - ss(0.165, 0.240, y)
    cannon = 1 - ss(0.460, 0.550, y) - hoof
    lower = (1 - ss(0.850, 1.000, y)) - cannon - hoof
    upper = ss(0.850, 1.000, y) * (1 - ss(0.99, 1.43, y)) * (1 - ss(0.11, 0.27, np.abs(z - line))) * ss(0.07, 0.17, x) * 0.85
    w[:, J["fr_hoof"]], w[:, J["fr_cannon"]] = hoof * within, cannon * within
    w[:, J["fr_lower"]], w[:, J["fr_upper"]] = lower * within, upper * ahead
    # The hind leg: the thigh goes over into the flank and the croup.
    behind = ss(0.14, 0.36, z)
    reach = ((y - 0.945) * -0.721 + (z - 0.425) * 0.693)  # from the stifle down along the gaskin
    leg = np.maximum(ss(0.02, 0.09, x), 1 - ss(0.80, 0.88, y)) * behind
    hoof = 1 - ss(0.175, 0.250, y)
    cannon = 1 - ss(0.560, 0.660, y) - hoof
    lower = np.minimum(ss(-0.05, 0.14, reach), 1 - ss(0.88, 1.01, y)) * (1 - cannon - hoof)
    # It ends under the breeching, which stays where it is.
    upper = (1 - lower - cannon - hoof) * (1 - ss(0.89, 1.07, y))
    for name, v in (("hr_hoof", hoof), ("hr_cannon", cannon), ("hr_lower", lower), ("hr_upper", upper)):
        w[:, J[name]] = v * leg
    t = THROAT.local(P)[0]
    f, v, _ = FACE.local(P)
    front = 1 - ss(-0.60, -0.45, z)
    neck = ss(-0.04, 0.36, t) * front
    head = np.maximum(ss(0.66, 0.84, t), ss(0.12, 0.24, f) * ss(-0.30, -0.23, v)) * front
    neck = np.maximum(neck, head)
    jaw = head * ss(-0.030, -0.075, v) * ss(0.20, 0.42, f)
    w[:, J["neck"]] += neck - head
    w[:, J["head"]] += head - jaw
    w[:, J["jaw"]] += jaw
    rest = np.clip(1 - w.sum(1), 0, 1)
    w[:, 0] += rest
    return w / w.sum(1, keepdims=True)


def only(count, **parts):
    w = np.zeros((count, len(JOINTS)))
    for name, v in parts.items():
        w[:, J[name]] = v
    return w


# --- Where each place of the skin lies on the picture ---------------------------------------------

HALF = 512
SHEET = (1024, 512)
BOXES = {
    "trunk": (3, 3, 500, 336), "neck": (508, 3, 766, 226), "head": (774, 3, 1021, 214),
    "foreleg": (508, 234, 800, 332), "hindleg": (3, 344, 306, 508), "tail": (314, 344, 534, 446), "mane": (542, 340, 786, 440),
    "ear": (808, 222, 904, 286), "leather": (912, 222, 1021, 330), "wood": (794, 340, 904, 380), "iron": (912, 338, 1021, 380),
    "feather": (314, 454, 534, 508), "forelock": (794, 388, 904, 440), "cloth": (912, 388, 1021, 440), "eye": (542, 448, 602, 508),
}


def line_z(joints, names, y):
    ys, zs = zip(*sorted(joints[n] for n in names))
    return np.interp(y, ys, zs)


def places(P):
    """For every chart where a place would lie on it (along, around), both from 0 to 1."""
    x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]
    f, v, _ = FACE.local(P)
    t, u, _ = THROAT.local(P)
    out = {
        "trunk": ((z + 0.88) / 1.82, np.arctan2(x, y - 1.14) / np.pi),
        "neck": ((t - 0.06) / 0.86, np.arctan2(x, u - 0.02) / np.pi),
        "head": ((f + 0.07) / 0.74, np.arctan2(x, v + 0.045) / np.pi),
        "foreleg": ((1.06 - y) / 1.06, 0.5 + np.arctan2(z - line_z(FORE, ("elbow", "knee", "fetlock", "hoof"), y), x - FORE_X) / (2 * np.pi)),
        "hindleg": ((1.16 - y) / 1.16, 0.5 + np.arctan2(z - line_z(HIND, ("hock", "fetlock", "hoof"), y) - np.interp(y, (0.6, 0.95, 1.16), (0, -0.22, -0.20)), x - HIND_X) / (2 * np.pi)),
    }
    return {k: np.stack(v, 1) for k, v in out.items()}


def charts(P, T, N):
    """Which chart each triangle goes to."""
    c, n = P[T].mean(1), N[T].mean(1)
    x, y, z = c.T
    t = THROAT.local(c)[0]
    w = weights(c)
    out = np.full(len(T), "trunk", dtype="U10")
    out[(t > 0.17) & (z < -0.55)] = "neck"
    out[w[:, J["head"]] + w[:, J["jaw"]] > 0.5] = "head"
    # The inside of the thighs and what lies below the body can not be seen from its middle.
    away = n[:, 0] * x + n[:, 1] * (y - 1.14)
    away /= np.hypot(x, y - 1.14)
    fore = (z < -0.15) & (y < 1.02) & ((y < 0.74) | (w[:, J["fr_lower"]] + w[:, J["fr_cannon"]] + w[:, J["fr_hoof"]] > 0.5) | (away < 0.1) & (y < 0.95))
    hind = (z > 0.15) & (y < 1.12) & ((y < 0.76) | (w[:, J["hr_lower"]] + w[:, J["hr_cannon"]] + w[:, J["hr_hoof"]] > 0.4) | (away < 0.1))
    out[fore & (out == "trunk")] = "foreleg"
    out[hind & (out == "trunk")] = "hindleg"
    return agree(T, out)


SKINS = ("trunk", "neck", "head", "foreleg", "hindleg")
LIES = ("leather", "cloth", "mane")


# --- Hair ------------------------------------------------------------------------------------------


def ear():
    parts = leaf(EAR, (0.20, 0.95, -0.22), (0.55, 0.12, -1.0), 0.175, [0.026, 0.033, 0.037, 0.029, 0.016, 0.001], [2.75, 2.0, 1.5])
    for m in parts:
        m.w = only(len(m.P), ear_r=m.up, head=1 - m.up)
    return parts


def mane():
    """It falls to the left."""
    n = 72
    t = np.linspace(0.835, 0.045, n)
    centre = np.array([THROAT.point(v, -0.02) for v in t])
    up = np.tile(THROAT.up, (n, 1))
    side = np.tile([-1.0, 0, 0], (n, 1))
    long = np.interp(t, [0.045, 0.12, 0.25, 0.5, 0.835], [0.07, 0.17, 0.25, 0.25, 0.17])
    k = np.arange(n) / 4.2
    long = long * (1 + 0.22 * noise(k[:, None], 3) + 0.20 * noise(k[:, None] * 2.9, 4))
    m = fall(field, centre, up, side, -0.22, long, 21, 0.020, "mane")
    w = weights(m.P)
    m.w = w[:, MIRROR]
    return m


def forelock():
    n = 15
    across = np.linspace(-1, 1, n)
    # Its crest goes over the poll from ear to ear, and it falls down the brow.
    start = np.array([FACE.point(0.000, 0.0, 0.0)] * n)
    rows, length = 9, 0.20 * (1 - 0.35 * across**2) * (1 + 0.18 * noise(np.arange(n)[:, None] / 1.7, 31))
    P = np.empty((n, rows, 3))
    for i, a in enumerate(across):
        f = -0.030 + np.linspace(0, 1, rows) * length[i]
        x = a * np.interp(np.linspace(0, 1, rows), [0, 0.3, 1], [0.046, 0.042, 0.020]) + 0.012 * np.linspace(0, 1, rows)
        O = np.array([FACE.point(v, -0.01, u) for v, u in zip(f, x)])
        P[i] = cast(field, O, np.tile(FACE.up, (rows, 1)))
    q = np.linspace(0, 1, rows)
    I, Q = np.meshgrid(np.arange(n) / n, q, indexing="ij")
    lock = noise(np.column_stack([I.ravel() * 7, Q.ravel() * 1.2]), 33).reshape(n, rows)
    high = 0.017 * np.interp(q, [0, 0.15, 0.8, 1], [0.2, 1, 0.8, -0.1])[None] * (1 + 0.5 * lock) * np.clip((1 - np.abs(across)) * 5 + 0.1, 0, 1)[:, None]
    flat = P.reshape(-1, 3) + FACE.up * high.reshape(-1, 1)
    T = outward(flat, sheet(P), np.tile(FACE.up, (len(flat), 1)))
    del start
    return Mesh(flat, T, face_normals(flat, T), "forelock", np.stack([I, Q], -1).reshape(-1, 2), only(len(flat), head=1.0))


def tail():
    line = spread([(0, 1.440, 0.770), (0, 1.440, 0.840), (0, 1.375, 0.912), (0, 1.220, 0.952), (0, 0.95, 0.965), (0, 0.62, 0.950), (0, 0.42, 0.955), (0, 0.315, 0.965)], 26)
    q = np.linspace(0, 1, 26)
    wide = np.interp(q, [0, 0.08, 0.2, 0.45, 0.7, 0.88, 1], [0.034, 0.040, 0.058, 0.088, 0.098, 0.076, 0.020])
    deep = np.interp(q, [0, 0.08, 0.2, 0.45, 0.7, 0.88, 1], [0.034, 0.038, 0.044, 0.058, 0.064, 0.050, 0.012])

    def wave(s, a):
        shape = np.broadcast_shapes(s.shape, a.shape)
        S, A = np.broadcast_to(s, shape), np.broadcast_to(a, shape)
        ring = np.column_stack([np.cos(A).ravel() * 1.6 + 5, np.sin(A).ravel() * 1.6 + 5, S.ravel() * 3.0])
        fine = np.column_stack([np.cos(A).ravel() * 3.4 + 9, np.sin(A).ravel() * 3.4 + 9, S.ravel() * 4.0])
        return 1 + (0.34 * noise(ring, 41) + 0.26 * noise(fine, 42)).reshape(shape) * smoothstep(0.05, 0.45, S)

    m = tube(line, wide, deep, 22, chart="tail", wave=wave)
    # The hairs do not all end at one height.
    low = smoothstep(0.62, 0.32, m.P[:, 1])
    a = np.arctan2(m.P[:, 0], m.P[:, 2] - 0.955)
    m.P[:, 1] += low * 0.10 * noise(np.column_stack([np.cos(a) * 2.6 + 4, np.sin(a) * 2.6 + 4]), 44)
    m.N = m.N * [1, 0.6, 1]
    m.N /= np.linalg.norm(m.N, axis=1, keepdims=True)
    low = smoothstep(1.24, 0.92, m.P[:, 1])
    m.w = only(len(m.P), tail=1 - low, switch=low)
    return m


def feather(joints, x, chart="feather"):
    """The long hair behind the fetlock."""
    y0, z0 = joints["fetlock"]
    cols, rows = 21, 7
    a = np.linspace(0, 2 * np.pi, cols)
    back = 0.5 - 0.5 * np.cos(a)  # 0 ahead, 1 behind
    q = np.linspace(0, 1, rows)
    long = 0.075 + 0.105 * back + 0.020 * noise(np.column_stack([np.cos(a) * 3 + 4, np.sin(a) * 3 + 4]), 51)
    top = y0 + 0.030 + 0.050 * back
    P, out = np.empty((rows, cols, 3)), np.empty((rows, cols, 3))
    for i, v in enumerate(q):
        y = top - v * long
        way = np.stack([np.sin(a), np.zeros(cols), -np.cos(a)], 1)
        O = np.stack([np.full(cols, x), y, line_z(joints, ("fetlock", "hoof"), y) * 0 + z0 - np.clip(y0 - y, 0, 0.2) * 0.22], 1)
        P[i] = cast(field, O, way, 0.2, 60) + way * ((-0.002 + 0.022 * v**0.8) * (0.25 + 0.75 * back) * (1 if i < rows - 1 else 0.35))[:, None]
        out[i] = way + np.array([0, 0.25, 0])
    flat, W = P.reshape(-1, 3), out.reshape(-1, 3)
    T = outward(flat, sheet(P), W)
    N = face_normals(flat, T).reshape(rows, cols, 3)
    N[:, 0] = N[:, -1] = N[:, 0] + N[:, -1]
    N = N.reshape(-1, 3) / np.maximum(np.linalg.norm(N.reshape(-1, 3), axis=1, keepdims=True), 1e-9)
    uv = np.stack(np.broadcast_arrays((a / (2 * np.pi))[None], q[:, None]), -1).reshape(-1, 2)
    m = Mesh(flat, T, N, chart, uv)
    m.w = weights(m.P)
    return m


# --- Harness ---------------------------------------------------------------------------------------


def round_the(points, off, count, closed=True):
    """A line round the body through a few directions, laid on the skin: (centre, first way, second way)."""
    centre, a, b = (np.asarray(v, float) for v in points)
    turn = np.linspace(0, 2 * np.pi, count, endpoint=not closed)
    way = np.cos(turn)[:, None] * a + np.sin(turn)[:, None] * b
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    P = cast(field, np.tile(centre, (count, 1)), way, 0.9)
    out = slope(field, P, 0.01)
    return P + out * off, out


def soften(P, times=2):
    for _ in range(times):
        P = (np.roll(P, 1, 0) + 2 * P + np.roll(P, -1, 0)) / 4
    return P


def laid(knots, off, n):
    """A line over the skin from place to place."""
    line = spread(knots, n)
    for _ in range(3):
        line = onto(field, line, off)
        line[1:-1] = (line[:-2] + 2 * line[1:-1] + line[2:]) / 4
    line = onto(field, line, off)
    return line, slope(field, line, 0.012)


def ringlet(at, axis, r, thick, chart="iron"):
    a = np.linspace(0, 2 * np.pi, 11)
    axis = np.asarray(axis, float) / np.linalg.norm(axis)
    u = np.cross(axis, [0, 1, 0.1])
    u /= np.linalg.norm(u)
    v = np.cross(axis, u)
    line = np.asarray(at) + r * (np.cos(a)[:, None] * u + np.sin(a)[:, None] * v)
    return tube(line, thick, thick, 5, caps=False, chart=chart)


def both(m, joint=None):
    """The same on the other side."""
    if m.w is None:
        m.w = weights(m.P) if joint is None else only(len(m.P), **{joint: 1.0})
    return [m, m.mirrored(MIRROR)]


def middle(m, joint=None):
    """What goes over the middle. Its weights come from the half it lies on."""
    if joint:
        m.w = only(len(m.P), **{joint: 1.0})
        return [m]
    w = weights(m.P)
    left = m.P[:, 0] < 0
    w[left] = w[left][:, MIRROR]
    m.w = w
    return [m]


# The hoop of the collar leans as the shoulder does, from before the withers down to the breast.
COLLAR = ((0.0, 1.300, -0.640), (0.0, 0.800, 0.360), (1.0, 0.0, 0.0))


def harness():
    parts = []
    # The collar: a stuffed roll of hide with a hollow behind it, and two wooden hames before it.
    line, _ = round_the(COLLAR, 0.0, 40)
    centre = np.array(COLLAR[0])
    ahead = np.cross(COLLAR[1], COLLAR[2])
    ahead /= np.linalg.norm(ahead)
    ahead *= np.sign(-ahead[2])
    out = line - centre
    out /= np.linalg.norm(out, axis=1, keepdims=True)
    line = soften(centre + out * (np.linalg.norm(line - centre, axis=1) + 0.030)[:, None], 3)
    low = np.clip(-(line[:, 1] - 1.30) / 0.35, 0, 1)
    ring = np.concatenate([line, line[:1]])
    fat = 0.044 + 0.016 * np.concatenate([low, low[:1]])
    up = np.concatenate([out, out[:1]])
    plain = (0, 0.24, 1, 0.76)  # the part of the hide without a seam
    parts += middle(tube(ring, 0.062, fat, 12, up=up, caps=False, chart="leather", box=plain, long=0.9), "body")
    parts[-1].uv[:, 0] = np.abs((parts[-1].uv[:, 0] + 1) % 2 - 1)
    rim = np.concatenate([line, line[:1]]) + ahead * 0.052 + up * 0.014
    parts += middle(tube(rim, 0.020, 0.020, 7, up=up, caps=False, chart="leather", box=plain, long=0.6), "body")
    parts[-1].uv[:, 0] = np.abs((parts[-1].uv[:, 0] + 1) % 2 - 1)
    # Hames: from a horn over the withers down to where a strap ties them below.
    turn = np.linspace(0, 2 * np.pi, 40, endpoint=False)
    side = (turn > 0.10) & (turn < np.pi - 0.16)
    bar = line[side] + ahead * 0.040 + out[side] * 0.050
    horn = np.array([bar[0] + [0.018, 0.105, 0.010], bar[0] + [0.004, 0.050, 0.004]])
    bar = spread(np.concatenate([horn, bar[1:]]), 26)
    grow = np.interp(np.linspace(0, 1, 26), [0, 0.08, 0.5, 0.95, 1], [0.012, 0.018, 0.027, 0.019, 0.012])
    hame = tube(bar, grow, grow * 0.72, 8, chart="wood")
    parts += both(hame, "body")
    hook = bar[13]
    parts += both(ringlet(hook + [0.030, 0.0, -0.004], (0.2, 0, 1), 0.026, 0.006), "body")
    parts += both(strap(bar[12:15], bar[12:15] - centre, 0.05, 0.022, "iron"), "body")
    a, b = bar[-1], bar[-1] * [-1, 1, 1]
    parts += middle(strap(spread([a, (a + b) / 2 + ahead * 0.012 - [0, 0.012, 0], b], 7), np.tile(ahead, (7, 1)), 0.026, 0.008), "body")
    # The saddle on the back, its girth, and the loops that the shafts hang in.
    knots = [(0.0, 1.53, -0.02), (0.13, 1.48, -0.02), (0.255, 1.36, -0.02), (0.315, 1.24, -0.02)]
    pad, way = laid(knots, 0.008, 11)
    broad = np.interp(np.linspace(0, 1, 11), [0, 0.3, 0.85, 1], [0.13, 0.17, 0.12, 0.075])
    parts += both(strap(pad, way, broad, np.interp(np.linspace(0, 1, 11), [0, 0.12, 0.4, 1], [0.018, 0.030, 0.036, 0.020]), "cloth", repeat=0.7))
    top, way = laid(knots, 0.040, 11)
    parts += both(strap(top, way, np.interp(np.linspace(0, 1, 11), [0, 0.3, 1], [0.090, 0.110, 0.070]), 0.012))
    belt, way = round_the(((0.0, 1.12, -0.02), (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)), 0.004, 36)
    parts += middle(strap(soften(belt, 1), way, 0.062, 0.008, closed=True))
    # The breeching: a broad band behind the thighs, held by a strap over the croup.
    seat, way = laid([(0.330, 1.085, 0.14), (0.330, 1.110, 0.38), (0.285, 1.125, 0.62), (0.190, 1.130, 0.80), (0.0, 1.130, 0.885)], 0.016, 17)
    parts += both(strap(seat, way, 0.066, 0.011), "body")
    hip, way = laid([(0.0, 1.555, 0.43), (0.14, 1.535, 0.44), (0.25, 1.40, 0.46), (0.300, 1.25, 0.47), (0.310, 1.14, 0.48)], 0.006, 11)
    parts += both(strap(hip, way, 0.036, 0.007), "body")
    back, way = laid([(0.0, 1.51, 0.08), (0.0, 1.535, 0.28), (0.0, 1.555, 0.45), (0.0, 1.545, 0.64), (0.0, 1.475, 0.80)], 0.006, 12)
    parts += middle(strap(back, way, 0.036, 0.007), "body")
    parts += both(ringlet(seat[6] + [0.016, 0.0, 0.0], (1, 0, 0), 0.030, 0.006), "body")
    return parts + bridle()


def bridle():
    f, parts = FACE, []
    girth = lambda t, v, off, n: round_the((f.point(t, v), f.up, np.array([1.0, 0, 0])), off, n)
    nose, way = girth(0.415, -0.012, 0.004, 22)
    parts += middle(strap(soften(nose, 1), way, 0.026, 0.006, closed=True), "head")
    bit = f.point(0.500, -0.046, 0.074)
    cheek, way = laid([f.point(0.018, 0.040, 0.098), f.point(0.12, -0.020, 0.118), f.point(0.26, -0.030, 0.104), f.point(0.415, -0.034, 0.075), bit], 0.004, 14)
    parts += both(strap(cheek, way, 0.022, 0.006), "head")
    over, way = laid([f.point(0.018, 0.040, 0.098), f.point(-0.022, 0.070, 0.062), f.point(-0.040, 0.062, 0.0)], 0.005, 8)
    parts += both(strap(over, way, 0.024, 0.006), "head")
    brow, way = laid([f.point(0.030, 0.034, 0.100), f.point(0.050, 0.075, 0.070), f.point(0.058, 0.090, 0.0)], 0.006, 9)
    parts += both(strap(brow, way, 0.022, 0.006), "head")
    throat, way = round_the((THROAT.point(0.735, 0.0), THROAT.up, np.array([1.0, 0, 0])), 0.006, 24)
    parts += middle(strap(soften(throat, 1), way, 0.017, 0.005, closed=True))
    parts += both(ringlet(bit + [0.012, 0, 0], (1, 0, 0), 0.027, 0.0055), "head")
    parts += both(ringlet(f.point(0.415, -0.030, 0.082), (1, 0, 0), 0.015, 0.0045), "head")
    # A rein from the bit back to the hames, hanging a little. Its ends go with what they are tied to.
    a, b = bit + [0.016, -0.018, 0.012], np.array([0.150, 1.545, -0.560])
    line = spread([a, a * [1, 0, 0] * 0.4 + a * 0.6 * [1, 0, 0] + [0.050, 1.395, -1.120], [0.200, 1.420, -0.800], b], 16)
    rein = strap(line, np.tile([1.0, 0.15, 0.0], (16, 1)), 0.020, 0.005)
    q = np.clip((rein.P[:, 2] - a[2]) / (b[2] - a[2]), 0, 1)
    head, body = smoothstep(0.5, 0.0, q), smoothstep(0.5, 1.0, q)
    rein.w = only(len(rein.P), head=head, body=body, neck=1 - head - body)
    return parts + both(rein)


def hooves_and_eyes():
    """The ball of the eye, wet and dark, a little out through its lids."""
    n = 11
    a, b = np.meshgrid(np.linspace(0, 2 * np.pi, n), np.linspace(0, 0.5 * np.pi, 6))
    D = np.stack([np.cos(b), np.sin(b) * np.sin(a), np.sin(b) * np.cos(a)], -1)
    P = EYE - [0.0160, 0, 0] + D * 0.0268
    T = outward(P.reshape(-1, 3), sheet(P), D.reshape(-1, 3))
    uv = np.stack([0.5 + 0.49 * np.sin(b) * np.cos(a), 0.5 - 0.49 * np.sin(b) * np.sin(a)], -1).reshape(-1, 2)
    return Mesh(P.reshape(-1, 3), T, D.reshape(-1, 3), "eye", uv, only(P.size // 3, head=1.0))


def build(P, T):
    """The whole horse from the right half of its skin."""
    half = [cut_up(sys.modules[__name__], P, T), *ear(), feather(FORE, FORE_X), feather(HIND, HIND_X), hooves_and_eyes()]
    whole = [m for part in half for m in (part, part.mirrored(MIRROR))]
    t = tail()
    return Mesh.join([*whole, mane(), forelock(), t, *harness()]).weld()


HALF_TRIANGLES = 5000


def dear(P):
    """Where the net has to stay fine: the head most of all, then the joints of the legs."""
    w = weights(P)
    head = w[:, J["head"]] + w[:, J["jaw"]]
    f, v, _ = FACE.local(P)
    face = np.maximum(np.exp(-(((f - 0.175) / 0.06) ** 2) - ((v - 0.03) / 0.05) ** 2), smoothstep(0.48, 0.56, f)) * (head > 0.5)
    leg = smoothstep(0.80, 0.60, P[:, 1])
    sole = smoothstep(0.125, 0.105, P[:, 1])
    return np.clip(0.44 + 0.24 * head + 0.28 * face + 0.16 * leg + 0.20 * sole, 0, 0.94)
