"""A draught ox at rest, 1.42 m over the withers, with its neck where the yoke of the Tallage lies.

Its head hangs low, as in all cattle: a broad brow, a broad wet muzzle, and eyes that stand out at the sides.
"""
import sys

import numpy as np

from shapes import Loft, ball, carve, melt, rod, slope, smoothstep, union
from skin import Mesh, agree, along, cast, cut_up, face_normals, leaf, noise, outward, sheet, spread, tube

FORE_X, HIND_X = 0.205, 0.205
FORE = dict(blade=(1.300, -0.560), elbow=(0.770, -0.600), knee=(0.430, -0.660), fetlock=(0.150, -0.655), hoof=(0.0, -0.705))
HIND = dict(hip=(1.130, 0.570), stifle=(0.800, 0.460), hock=(0.515, 0.795), fetlock=(0.155, 0.775), hoof=(0.0, 0.725))
POLL, NECK = (1.395, -1.235), (1.120, -0.700)
MUZZLE = (0.985, -1.560)

TRUNK = Loft((0.0, 1.0), (0.0, -1.0), [
    # t runs forwards from z = 1.
    (0.015, 1.20, -1.10, 0.050, 0.55, 2.2),
    (0.050, 1.330, -0.980, 0.155, 0.60, 2.3),
    (0.150, 1.385, -0.900, 0.215, 0.66, 2.5),
    (0.310, 1.392, -0.830, 0.270, 0.70, 2.7),
    (0.470, 1.395, -0.775, 0.305, 0.70, 2.8),
    (0.600, 1.385, -0.725, 0.322, 0.64, 2.6),
    (0.760, 1.372, -0.665, 0.354, 0.52, 2.4),
    (0.930, 1.370, -0.630, 0.372, 0.46, 2.3),
    (1.120, 1.378, -0.615, 0.366, 0.44, 2.3),
    (1.300, 1.400, -0.610, 0.332, 0.45, 2.2),
    (1.460, 1.425, -0.600, 0.292, 0.47, 2.0),
    (1.600, 1.425, -0.600, 0.262, 0.48, 1.9),
    (1.720, 1.400, -0.640, 0.232, 0.48, 1.9),
    (1.810, 1.330, -0.730, 0.170, 0.48, 2.0),
    (1.860, 1.220, -0.860, 0.060, 0.48, 2.0),
])
THROAT = Loft(NECK, POLL, [
    (-0.16, 0.300, 0.400, 0.230, 0.52, 2.0),
    (0.00, 0.268, 0.345, 0.212, 0.52, 2.0),
    (0.14, 0.226, 0.280, 0.188, 0.52, 2.0),
    (0.28, 0.186, 0.225, 0.164, 0.52, 2.0),
    (0.42, 0.142, 0.180, 0.142, 0.52, 2.1),
    (0.54, 0.092, 0.140, 0.120, 0.52, 2.2),
    (0.62, 0.030, 0.060, 0.060, 0.50, 2.0),
])
FACE = Loft(POLL, MUZZLE, [
    (-0.040, 0.010, 0.020, 0.040, 0.50, 2.2),
    (-0.010, 0.056, 0.080, 0.108, 0.55, 2.6),
    (0.060, 0.076, 0.140, 0.126, 0.60, 2.8),
    (0.130, 0.082, 0.172, 0.131, 0.64, 2.9),
    (0.200, 0.080, 0.172, 0.124, 0.66, 2.9),
    (0.270, 0.074, 0.150, 0.104, 0.66, 2.8),
    (0.340, 0.067, 0.124, 0.090, 0.62, 2.6),
    (0.395, 0.067, 0.110, 0.095, 0.56, 2.5),
    (0.440, 0.070, 0.104, 0.110, 0.52, 2.7),
    (0.480, 0.065, 0.094, 0.114, 0.50, 2.7),
    (0.508, 0.046, 0.070, 0.095, 0.50, 2.4),
    (0.522, 0.014, 0.034, 0.050, 0.50, 2.2),
])
EYE = FACE.point(0.180, 0.026, 0.1215)
NOSTRIL = FACE.point(0.484, 0.030, 0.074)


def at(joints, name, x, dx=0.0, dy=0.0, dz=0.0):
    y, z = joints[name]
    return (x + dx, y + dy, z + dz)


def claws(P, fetlock, hoof):
    """The foot of cattle: two claws with a cleft between them, and two small ones behind."""
    f, h = np.array(fetlock), np.array(hoof)
    y = P[:, 1]
    q = np.clip(y / 0.075, 0, 1.3)
    mid = h[2] + 0.006 + 0.022 * q
    x = P[:, 0] - h[0]
    d = np.hypot((np.abs(x) - (0.034 - 0.002 * q)) / (0.036 - 0.006 * q), (P[:, 2] - mid - 0.10 * np.maximum(0, -(P[:, 2] - mid)) * 0) / (0.079 - 0.020 * q))
    wall = np.maximum(np.maximum((d - 1) * 0.045, y - 0.075), -y)
    crown = h + [0, 0.082, 0.026]
    return [
        (ball(P, f, (0.049, 0.050, 0.052)), 0.03),
        (rod(P, f + [0, -0.02, -0.004], crown + [0, 0.012, 0.0], 0.044, 0.050), 0.03),
        (ball(P, crown, (0.062, 0.022, 0.060)), 0.018),
        (ball(P, f + [0.022, -0.028, 0.050], (0.014, 0.022, 0.016), 0.5), 0.008),
        (ball(P, f + [-0.022, -0.028, 0.050], (0.014, 0.022, 0.016), 0.5), 0.008),
        (wall, 0.005),
    ]


def foreleg(P):
    J = lambda name, dx=0.0, dy=0.0, dz=0.0: at(FORE, name, FORE_X, dx, dy, dz)
    return melt([
        (rod(P, J("elbow", 0.010, 0.05, 0.0), J("knee", 0.0, 0.08, 0.010), 0.106, 0.062, 0.86), 0),
        (rod(P, J("elbow", 0.012, -0.03, -0.055), J("knee", 0, 0.10, -0.022), 0.054, 0.032), 0.05),
        (ball(P, J("elbow", 0.004, 0.02, 0.085), (0.040, 0.055, 0.038)), 0.05),
        (ball(P, J("knee", 0, 0.0, -0.004), (0.061, 0.066, 0.058)), 0.035),
        (rod(P, J("knee", 0, -0.04, -0.004), J("fetlock", 0, 0.04, -0.008), 0.043, 0.039), 0.035),
        (rod(P, J("knee", 0, -0.04, 0.032), J("fetlock", 0, 0.03, 0.022), 0.028, 0.026), 0.035),
        *claws(P, J("fetlock"), J("hoof")),
    ])


def hindleg(P):
    J = lambda name, dx=0.0, dy=0.0, dz=0.0: at(HIND, name, HIND_X, dx, dy, dz)
    return melt([
        (ball(P, J("hip", -0.020, 0.00, 0.09), (0.125, 0.260, 0.240), 0.15), 0),
        (ball(P, J("stifle", -0.012, 0.08, 0.12), (0.098, 0.190, 0.180), 0.45), 0.09),
        (rod(P, J("hip", -0.030, -0.04, 0.27), J("stifle", -0.006, -0.06, 0.27), 0.090, 0.070, 0.85), 0.09),
        (ball(P, J("stifle", 0.010, 0.0, 0.005), (0.066, 0.085, 0.068)), 0.06),
        (rod(P, J("stifle", 0.0, -0.02, 0.07), J("hock", 0, 0.11, -0.04), 0.098, 0.056, 0.82), 0.06),
        (rod(P, J("stifle", -0.004, -0.03, 0.27), J("hock", 0, 0.085, 0.058), 0.056, 0.024), 0.08),
        (ball(P, J("hock"), (0.054, 0.080, 0.066), 0.2), 0.035),
        (ball(P, J("hock", 0, 0.060, 0.062), (0.030, 0.042, 0.028), 0.3), 0.03),
        (rod(P, J("hock", 0, -0.04, 0.004), J("fetlock", 0, 0.04, -0.008), 0.046, 0.039), 0.04),
        (rod(P, J("hock", 0, -0.03, 0.044), J("fetlock", 0, 0.03, 0.022), 0.031, 0.026), 0.04),
        *claws(P, J("fetlock"), J("hoof")),
    ])


def head(P):
    f = FACE
    d = melt([
        (f(P), 0),
        (ball(P, f.point(0.165, -0.100, 0.082), (0.038, 0.092, 0.100), 0.75), 0.03),
        (rod(P, f.point(0.210, -0.150, 0.056), f.point(0.42, -0.088, 0.036), 0.026, 0.018), 0.05),
        (ball(P, f.point(-0.006, 0.030, 0.0), (0.110, 0.045, 0.045)), 0.04),  # the knob between the horns
        (rod(P, f.point(0.000, 0.012, 0.090), f.point(0.000, 0.012, 0.135), 0.044, 0.040), 0.03),  # where a horn grows
        # The arch over the eye, its lids, and the cheek bone.
        (ball(P, f.point(0.156, 0.036, 0.105), (0.028, 0.026, 0.054), 0.8), 0.055),
        (ball(P, EYE - [0.012, 0, 0], (0.027, 0.034, 0.040), 0.4), 0.02),
        (rod(P, f.point(0.215, 0.000, 0.112), f.point(0.330, 0.004, 0.084), 0.013, 0.008), 0.05),
        # The muzzle: a broad pad with the nostrils at its corners, and the lip under it.
        (ball(P, f.point(0.474, 0.024, 0.0), (0.104, 0.048, 0.048), 0.62), 0.03),
        (ball(P, NOSTRIL, (0.030, 0.034, 0.034), 0.4), 0.025),
        (ball(P, f.point(0.468, -0.066, 0.0), (0.074, 0.038, 0.046), 0.62), 0.03),
    ])
    d = carve(d, ball(P, EYE + [0.0165, 0.002, -0.002], (0.014, 0.0175, 0.0290), 0.35), 0.007)
    d = carve(d, rod(P, NOSTRIL + [0.022, 0.014, -0.012], NOSTRIL + [0.004, -0.010, -0.038], 0.010, 0.013), 0.014)
    d = carve(d, rod(P, f.point(0.400, -0.052, 0.122), f.point(0.500, -0.036, 0.100), 0.004), 0.014)
    return np.minimum(d, ball(P, EYE - [0.0150, 0, 0], 0.0270))


def body(P):
    d = melt([
        (TRUNK(P), 0),
        (THROAT(P), 0.12),
        (rod(P, (0.0, 1.345, -0.62), (0.0, 1.384, -1.02), 0.095, 0.092, 1.15), 0.08),  # the strong neck where the yoke lies
        (rod(P, (0.165, 1.255, -0.500), (0.215, 0.985, -0.735), 0.115, 0.100, 0.50), 0.11),
        (ball(P, (0.180, 0.945, -0.745), (0.070, 0.110, 0.080)), 0.10),
        (rod(P, (0.235, 1.120, -0.560), (0.215, 0.820, -0.545), 0.135, 0.095, 0.55), 0.09),
        # The brisket and the loose skin that hangs from the throat down to it.
        (ball(P, (0.0, 0.690, -0.760), (0.110, 0.160, 0.190), 0.2), 0.09),
        (rod(P, (0.0, 0.990, -1.000), (0.0, 0.760, -0.850), 0.090, 0.130, 0.26), 0.07),
        (rod(P, (0.0, 1.160, -1.130), (0.0, 0.990, -1.000), 0.060, 0.090, 0.30), 0.06),
        # The points of the hips and of the seat, with the hollow croup between them.
        (ball(P, (0.250, 1.318, 0.440), (0.055, 0.052, 0.080)), 0.10),
        (ball(P, (0.118, 1.240, 0.925), (0.056, 0.075, 0.052)), 0.09),
        (rod(P, (0.0, 1.345, 0.72), (0.0, 1.348, 0.935), 0.058, 0.046), 0.09),
        (ball(P, (0.0, 1.090, 0.830), (0.140, 0.210, 0.110)), 0.10),
    ])
    d = carve(d, ball(P, (0.375, 1.170, 0.290), (0.055, 0.13, 0.100)), 0.10)  # the hungry hollow
    d = carve(d, ball(P, (0.200, 1.410, 0.740), (0.075, 0.055, 0.130)), 0.09)
    d = carve(d, ball(P, (0.385, 1.100, -0.270), (0.045, 0.22, 0.070)), 0.10)  # behind the shoulder
    # The ribs just show.
    y, z = P[:, 1], P[:, 2]
    ribs = 0.0022 * np.cos((z + 0.10 * (y - 1.0)) * 2 * np.pi / 0.085) * np.exp(-(((z - 0.06) / 0.22) ** 2) - ((y - 1.05) / 0.20) ** 2) * smoothstep(0.2, 0.3, P[:, 0])
    return d + ribs


def field(P):
    P = np.column_stack([np.abs(P[:, 0]), P[:, 1:]])
    d = union(body(P), foreleg(P), 0.075)
    d = union(d, hindleg(P), 0.085)
    return union(d, head(P), 0.040)


BOX = ((-0.46, -0.02, -1.72), (0.46, 1.56, 1.14))
VIEW = dict(hel=((0, .78, -.30), 270, 840, 560), huvud=((0, 1.18, -1.36), 900, 620, 620), fram=((0, .75, -.8), 470, 560, 760), bak=((0, .75, .8), 470, 560, 760))

LEGS = ("fl", "fr", "hl", "hr")
JOINTS = ["body", "neck", "head", "jaw", "ear_l", "ear_r", "tail", "switch"] + [f"{leg}_{part}" for leg in LEGS for part in ("upper", "lower", "hoof", "cannon")]
J = {name: k for k, name in enumerate(JOINTS)}
EAR = np.array([0.128, 1.338, -1.205])
REST = {"body": (0, 0, 0), "neck": (0, 1.120, -0.720), "head": (0, 1.330, -1.190), "jaw": tuple(FACE.point(0.090, -0.090)),
        "ear_l": tuple(EAR * [-1, 1, 1]), "ear_r": tuple(EAR), "tail": (0, 1.350, 0.950), "switch": (0, 0.860, 1.030)}
for leg, x, joints, names in (("f", FORE_X, FORE, ("blade", "elbow", "hoof", "knee")), ("h", HIND_X, HIND, ("hip", "stifle", "hoof", "hock"))):
    for side, s in (("l", -1), ("r", 1)):
        for part, name in zip(("upper", "lower", "hoof", "cannon"), names):
            REST[f"{leg}{side}_{part}"] = (s * x, *joints[name])
MIRROR = [J[n.replace("_l", "_r") if n == "ear_l" else n.replace("_r", "_l") if n == "ear_r" else n[0] + {"l": "r", "r": "l"}[n[1]] + n[2:] if n[:2] in LEGS else n] for n in JOINTS]


def weights(P):
    P = np.asarray(P, float)
    x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]
    ss = smoothstep
    w = np.zeros((len(P), len(JOINTS)))
    line = -0.600 + (y - 0.770) / 0.530 * 0.040
    ahead = 1 - ss(-0.38, -0.26, z)
    beside = 1 - ss(0.10, 0.19, np.abs(z - line))
    within = np.maximum(ss(0.070, 0.130, x) * beside, 1 - ss(0.52, 0.565, y)) * ahead
    hoof = 1 - ss(0.115, 0.185, y)
    cannon = 1 - ss(0.385, 0.475, y) - hoof
    lower = 1 - ss(0.680, 0.840, y) - cannon - hoof
    upper = ss(0.680, 0.840, y) * (1 - ss(0.83, 1.30, y)) * (1 - ss(0.12, 0.28, np.abs(z - line))) * ss(0.10, 0.20, x) * 0.85
    w[:, J["fr_hoof"]], w[:, J["fr_cannon"]] = hoof * within, cannon * within
    w[:, J["fr_lower"]], w[:, J["fr_upper"]] = lower * within, upper * ahead
    behind = ss(0.19, 0.39, z)
    reach = (y - 0.800) * -0.648 + (z - 0.460) * 0.762
    leg = np.maximum(ss(0.05, 0.12, x), 1 - ss(0.62, 0.69, y)) * behind
    hoof = 1 - ss(0.120, 0.190, y)
    cannon = 1 - ss(0.470, 0.565, y) - hoof
    lower = np.minimum(ss(-0.05, 0.14, reach), 1 - ss(0.79, 0.90, y)) * (1 - cannon - hoof)
    upper = (1 - lower - cannon - hoof) * (1 - ss(0.90, 1.24, y))
    for name, v in (("hr_hoof", hoof), ("hr_cannon", cannon), ("hr_lower", lower), ("hr_upper", upper)):
        w[:, J[name]] = v * leg
    t = THROAT.local(P)[0]
    f, v, _ = FACE.local(P)
    front = 1 - ss(-0.86, -0.72, z)
    # The yoke holds the root of the neck still.
    neck = ss(0.22, 0.44, t) * front
    head_ = np.maximum(ss(0.46, 0.60, t), ss(0.06, 0.16, f) * ss(-0.30, -0.23, v)) * front * (1 - ss(-1.20, -1.08, z))
    neck = np.maximum(neck, head_)
    jaw = head_ * ss(-0.030, -0.070, v) * ss(0.14, 0.34, f)
    w[:, J["neck"]] += neck - head_
    w[:, J["head"]] += head_ - jaw
    w[:, J["jaw"]] += jaw
    w[:, 0] += np.clip(1 - w.sum(1), 0, 1)
    return w / w.sum(1, keepdims=True)


def only(count, **parts):
    w = np.zeros((count, len(JOINTS)))
    for name, v in parts.items():
        w[:, J[name]] = v
    return w


SHEET = (1024, 512)
BOXES = {
    "trunk": (3, 3, 520, 330), "neck": (528, 3, 700, 226), "head": (708, 3, 1021, 262),
    "foreleg": (528, 270, 800, 372), "hindleg": (3, 340, 320, 508), "horn": (808, 270, 1021, 330),
    "ear": (808, 338, 908, 420), "tail": (328, 340, 520, 400), "tuft": (328, 408, 520, 508), "curls": (528, 380, 700, 508),
    "eye": (916, 338, 976, 398),
}
SKINS = ("trunk", "neck", "head", "foreleg", "hindleg")
LIES = ("curls",)


def line_z(joints, names, y):
    ys, zs = zip(*sorted(joints[n] for n in names))
    return np.interp(y, ys, zs)


def places(P):
    x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]
    f, v, _ = FACE.local(P)
    t, u, _ = THROAT.local(P)
    out = {
        "trunk": ((z + 1.20) / 2.32, np.arctan2(x, y - 1.02) / np.pi),
        "neck": ((t + 0.02) / 0.68, np.arctan2(x, u + 0.04) / np.pi),
        "head": ((f + 0.08) / 0.65, np.arctan2(x, v + 0.045) / np.pi),
        "foreleg": ((0.90 - y) / 0.90, 0.5 + np.arctan2(z - line_z(FORE, ("elbow", "knee", "fetlock", "hoof"), y), x - FORE_X) / (2 * np.pi)),
        "hindleg": ((1.02 - y) / 1.02, 0.5 + np.arctan2(z - line_z(HIND, ("hock", "fetlock", "hoof"), y) - np.interp(y, (0.515, 0.80, 1.02), (0, -0.20, -0.18)), x - HIND_X) / (2 * np.pi)),
    }
    return {k: np.stack(v, 1) for k, v in out.items()}


def charts(P, T, N):
    c, n = P[T].mean(1), N[T].mean(1)
    x, y, z = c.T
    t = THROAT.local(c)[0]
    w = weights(c)
    out = np.full(len(T), "trunk", dtype="U10")
    out[(t > 0.14) & (z < -0.86) & (y > 1.00)] = "neck"
    f, v, _ = FACE.local(c)
    out[(w[:, J["head"]] + w[:, J["jaw"]] > 0.5)] = "head"
    away = (n[:, 0] * x + n[:, 1] * (y - 1.02)) / np.hypot(x, y - 1.02)
    fore = (z < -0.35) & (z > -0.90) & (y < 0.88) & ((y < 0.545) | (w[:, J["fr_lower"]] + w[:, J["fr_cannon"]] + w[:, J["fr_hoof"]] > 0.5) | (away < 0.05) & (x > 0.06) & (y < 0.80))
    hind = (z > 0.19) & (y < 1.00) & ((y < 0.60) | (w[:, J["hr_lower"]] + w[:, J["hr_cannon"]] + w[:, J["hr_hoof"]] > 0.4) | (away < 0.05))
    out[fore & (out == "trunk")] = "foreleg"
    out[hind & (out == "trunk")] = "hindleg"
    return agree(T, out)


def ear():
    parts = leaf(EAR, (0.955, -0.115, 0.27), (0.10, -0.25, -0.96), 0.205, [0.024, 0.044, 0.056, 0.047, 0.028, 0.002], [2.6, 1.7, 1.2], bow=-0.014)
    for m in parts:
        m.w = only(len(m.P), ear_r=m.up, head=1 - m.up)
    return parts


def horn():
    knots = [(0.095, 1.405, -1.232), (0.200, 1.428, -1.236), (0.320, 1.432, -1.272), (0.415, 1.462, -1.345), (0.462, 1.530, -1.412), (0.470, 1.605, -1.440)]
    line = spread(knots, 15)
    q = np.linspace(0, 1, 15)
    r = np.interp(q, [0, 0.12, 0.5, 0.85, 1], [0.043, 0.040, 0.031, 0.015, 0.002])
    ring = lambda s, a: 1 + 0.05 * np.cos(s * 95) * smoothstep(0.55, 0.05, s)
    m = tube(line, r, r, 11, chart="horn", wave=ring)
    m.w = only(len(m.P), head=1.0)
    return m


def curls():
    """The mop between the horns, down over the brow."""
    n, rows = 19, 8
    across = np.linspace(-1, 1, n)
    long = 0.150 * (1 - 0.30 * across**2) * (1 + 0.20 * noise(np.arange(n)[:, None] / 1.6, 31))
    P = np.empty((n, rows, 3))
    for i, a in enumerate(across):
        f = -0.020 + np.linspace(0, 1, rows) * long[i]
        x = a * np.interp(np.linspace(0, 1, rows), [0, 0.3, 1], [0.088, 0.090, 0.066])
        O = np.array([FACE.point(v, -0.02, u) for v, u in zip(f, x)])
        P[i] = cast(field, O, np.tile(FACE.up, (rows, 1)))
    q = np.linspace(0, 1, rows)
    I, Q = np.meshgrid(np.arange(n) / n, q, indexing="ij")
    lock = noise(np.column_stack([I.ravel() * 8, Q.ravel() * 3.2]), 33).reshape(n, rows)
    high = 0.024 * np.interp(q, [0, 0.15, 0.75, 1], [0.2, 1, 0.8, -0.12])[None] * (1 + 0.55 * lock) * np.clip((1 - np.abs(across)) * 5 + 0.05, 0, 1)[:, None]
    flat = P.reshape(-1, 3) + FACE.up * high.reshape(-1, 1)
    T = outward(flat, sheet(P), np.tile(FACE.up, (len(flat), 1)))
    return Mesh(flat, T, face_normals(flat, T), "curls", np.stack([I, Q], -1).reshape(-1, 2), only(len(flat), head=1.0))


def tail():
    line = spread([(0, 1.345, 0.880), (0, 1.350, 0.970), (0, 1.260, 1.018), (0, 1.05, 1.032), (0, 0.80, 1.028), (0, 0.58, 1.024)], 18)
    q = np.linspace(0, 1, 18)
    rope = tube(line, np.interp(q, [0, 0.15, 0.4, 1], [0.040, 0.034, 0.024, 0.016]), np.interp(q, [0, 0.15, 0.4, 1], [0.036, 0.030, 0.022, 0.016]), 9, chart="tail")
    hair = spread([(0, 0.640, 1.026), (0, 0.52, 1.026), (0, 0.40, 1.030), (0, 0.300, 1.024)], 10)
    s = np.linspace(0, 1, 10)

    def wave(s, a):
        shape = np.broadcast_shapes(s.shape, a.shape)
        S, A = np.broadcast_to(s, shape), np.broadcast_to(a, shape)
        return 1 + 0.42 * noise(np.column_stack([np.cos(A).ravel() * 2.4 + 5, np.sin(A).ravel() * 2.4 + 5, S.ravel() * 2.5]), 41).reshape(shape) * smoothstep(0.1, 0.5, S)

    tuft = tube(hair, np.interp(s, [0, 0.3, 0.7, 1], [0.014, 0.042, 0.050, 0.008]), np.interp(s, [0, 0.3, 0.7, 1], [0.014, 0.036, 0.042, 0.008]), 14, chart="tuft", wave=wave)
    for m in (rope, tuft):
        low = smoothstep(1.05, 0.72, m.P[:, 1])
        m.w = only(len(m.P), tail=1 - low, switch=low)
    return [rope, tuft]


def eye():
    n = 11
    a, b = np.meshgrid(np.linspace(0, 2 * np.pi, n), np.linspace(0, 0.5 * np.pi, 6))
    D = np.stack([np.cos(b), np.sin(b) * np.sin(a), np.sin(b) * np.cos(a)], -1)
    P = EYE - [0.0145, 0, 0] + D * 0.0273
    T = outward(P.reshape(-1, 3), sheet(P), D.reshape(-1, 3))
    uv = np.stack([0.5 + 0.49 * np.sin(b) * np.cos(a), 0.5 - 0.49 * np.sin(b) * np.sin(a)], -1).reshape(-1, 2)
    return Mesh(P.reshape(-1, 3), T, D.reshape(-1, 3), "eye", uv, only(P.size // 3, head=1.0))


def build(P, T):
    half = [cut_up(sys.modules[__name__], P, T), *ear(), horn(), eye()]
    whole = [m for part in half for m in (part, part.mirrored(MIRROR))]
    return Mesh.join([*whole, curls(), *tail()]).weld()


HALF_TRIANGLES = 5200


def dear(P):
    w = weights(P)
    head_ = w[:, J["head"]] + w[:, J["jaw"]]
    f, v, _ = FACE.local(P)
    face = np.maximum(np.exp(-(((f - 0.17) / 0.06) ** 2) - ((v - 0.03) / 0.05) ** 2), smoothstep(0.42, 0.47, f)) * (head_ > 0.5)
    return np.clip(0.44 + 0.24 * head_ + 0.28 * face + 0.16 * smoothstep(0.62, 0.46, P[:, 1]) + 0.20 * smoothstep(0.11, 0.08, P[:, 1]), 0, 0.94)


VIEWS = dict(hel=((0, .78, -.30), .32, 840, 560), huvud=((0, 1.20, -1.36), .95, 640, 620), fram=((0, .80, -.8), .50, 560, 760), kvart=((0, 1.05, -.9), .55, 760, 640))
del along, slope
