"""Bare forearms and hands, in the neutral grey that each sitter's skin is laid over.

The forearm is a piece of every picture of clothes (`cloth_paint.py`). The hands share one small picture of
their own, assets/textures/npc/skin.ktx2: the palm and back on the left, one finger for all ten on the right.
"""

import numpy as np

import hand
from field import smoothstep
from paint import blur, grain, resize

NEUTRAL = 182.0
SIZE = 256
# Sun on the arm, less of it under a sleeve. Where arm and hand meet they must be the same.
WRIST = 0.97
DIRT = np.array([0.62, 0.50, 0.38])
BLOOD = np.array([1.030, 0.965, 0.950])
VEIN = np.array([0.915, 0.950, 0.955])
# The nape as the heads have it painted, which sees less sun and more blood than an arm.
NAPE = np.array([0.993, 0.948, 0.885])


def bump(x, wide):
    return np.exp(-((x / wide) ** 2))


def flesh(r, h, w):
    """What all skin has: pores, uneven blood, freckles from the sun."""
    fine = 0.014 * r.normal(0, 1, (h, w)) + 0.016 * grain(r, h, w, 1.1)
    broad = resize(grain(r, h // 6 + 2, w // 6 + 2, 1.6), h, w)
    k = 1 + fine + 0.018 * broad
    red = np.clip(resize(grain(r, h // 5 + 2, w // 5 + 2, 1.4), h, w), -1, 1.5)[..., None] * (BLOOD - 1) * 0.28
    spots = blur((r.random((h, w)) < 0.004).astype(float), 0.8) * 4
    return k[..., None] * (1 + red) * (1 - np.clip(spots, 0, 1)[..., None] * [0.07, 0.10, 0.12])


def hairs(r, where, count, slant, long):
    """Single hairs lying down along the arm, each a stroke a pixel wide."""
    h, w = where.shape
    out = np.zeros((h, w))
    y, x = r.uniform(0, h - 1, count), r.uniform(0, w, count)
    keep = r.random(count) < where[y.astype(int), x.astype(int) % w]
    for y0, x0 in zip(y[keep], x[keep]):
        n = long * r.uniform(0.6, 1.4)
        turn = slant + r.normal(0, 0.28)
        s = np.arange(0, n, 0.5)
        yy, xx = y0 + s * np.cos(turn), x0 + s * np.sin(turn) + 0.02 * s * s
        dark = r.uniform(0.05, 0.13) * (1 - 0.6 * s / n)
        i, j = yy.astype(int), np.floor(xx).astype(int)
        f = xx - j
        inside = i < h
        np.add.at(out, (i[inside], j[inside] % w), (dark * (1 - f))[inside])
        np.add.at(out, (i[inside], (j[inside] + 1) % w), (dark * f)[inside])
    return 1 - np.clip(out * 0.6, 0, 0.22)[..., None] * [0.85, 0.95, 1.0]


def forearm(r, u, v, male, work):
    """From above the elbow down to the wrist; u runs round the arm from behind, v down it."""
    turn = (u * 2 - 1) * np.pi
    h, w = u.shape
    round_to = lambda a: (turn - a + np.pi) % (2 * np.pi) - np.pi
    back = smoothstep(-0.2, 0.6, 0.6 * np.sin(turn) - 0.8 * np.cos(turn))
    c = flesh(r, h, w)
    k = np.ones((h, w))
    # Two cords on the inside of the wrist, the groove between the muscles, the bone at the elbow.
    for at in (-0.28, 0.22):
        d = round_to(at)
        k *= 1 + smoothstep(0.62, 0.9, v) * (0.06 * bump(d, 0.09) - 0.07 * bump(np.abs(d) - 0.2, 0.07))
    k *= 1 - 0.09 * bump(round_to(1.35 - 0.5 * v), 0.20) * bump(v - 0.5, 0.22)
    k *= 1 + 0.05 * bump(round_to(2.3), 0.35) * bump(v - 0.93, 0.06)
    elbow = bump(v - 0.24, 0.075) * smoothstep(0.3, 0.9, -np.cos(turn))
    k *= 1 - 0.07 * elbow * (np.sin(v * h * 0.9 + 1.5 * np.sin(turn * 3)) > 0.2)
    crook = smoothstep(0.35, 0.9, np.cos(turn))
    k *= 1 - 0.13 * crook * (bump(v - 0.235 - 0.012 * np.cos(turn * 2), 0.010) + 0.6 * bump(v - 0.265, 0.008))
    k *= 1 - 0.16 * bump(v - 0.075, 0.045)  # under the rolled sleeve
    c *= (k * (1.045 - (1.045 - WRIST) * smoothstep(0.1, 0.6, v)))[..., None]
    c *= 1 + (BLOOD - 1) * (elbow * 0.9)[..., None]
    for at, sway, wide, depth in ((0.55, 5.5, 0.055, 1.0), (-0.75, 7.0, 0.05, 0.8), (2.5, 6.0, 0.05, 0.7)):
        d = round_to(at + 0.22 * np.sin(v * sway + at * 9) + 0.08 * np.sin(v * 17 + at))
        seen = depth * smoothstep(0.32, 0.6, v) * (1.0 if male else 0.6)
        c *= 1 - 0.8 * (seen * bump(d, wide))[..., None] * (1 - VEIN) + 0.02 * (seen * bump(d - 0.09, wide))[..., None]
    c *= hairs(r, back * smoothstep(0.16, 0.36, v) * smoothstep(0.92, 0.72, v), 900 if male else 170, 0.45, 7)
    grime = work * (0.5 * elbow + 0.5 * smoothstep(0.5, 0.75, v) * smoothstep(0.92, 0.78, v)) * np.clip(resize(grain(r, h // 5, w // 5, 1.5), h, w) * 0.7 + 0.3, 0, 1)
    c *= 1 - np.clip(0.55 * grime, 0, 0.5)[..., None] * (1 - DIRT)
    # The neck between collar and head is painted with the top of it, which no one sees on an arm.
    top = smoothstep(0.055, 0.035, v)[..., None]
    return NEUTRAL * (c * (1 - top) + NAPE * top * (1 + 0.008 * grain(r, h, w, 1.2))[..., None])


def palm_and_back(r, u, v):
    y = 20 - v * 123
    a = u * 2 * np.pi
    half = hand.HALF(np.clip(y, -103, 20))
    x = half * np.sign(np.sin(a)) * np.abs(np.sin(a)) ** 0.8  # towards the thumb
    back, front = smoothstep(0.0, 0.55, -np.cos(a)), smoothstep(0.0, 0.55, np.cos(a))
    h, w = u.shape
    c = flesh(r, h, w)
    k = np.ones((h, w))
    knuckles = [(f[0], f[1]) for f in hand.FINGERS]
    down = np.clip(-y / 88, 0, 1)
    for n, (kx, ky) in enumerate(knuckles):
        d = x - kx * (0.30 + 0.70 * down)
        cord = back * smoothstep(0.12, 0.45, down) * smoothstep(1.02, 0.85, down)
        k *= 1 + cord * (0.045 * bump(d, 2.4) - 0.028 * bump(np.abs(d) - 5.2, 2.6))
        # The knuckle, and the hollow on each side of it.
        far = np.hypot(d / 7.5, (y - ky) / 6.5)
        k *= 1 + back * (0.07 * bump(far, 0.75) - 0.09 * bump(np.abs(d) - 9.2, 2.6) * bump(y - ky, 11))
        wrinkle = np.sin((y - ky) * 1.9 + 0.05 * d * d) > 0.45
        k *= 1 - back * 0.09 * wrinkle * bump(far, 0.8)
        c *= 1 + (BLOOD - 1) * (back * 0.6 * bump(far, 1.1))[..., None]
    for x0, x1, bend, seen in ((6, 18, 3.0, 1.0), (-4, -16, 4.0, 0.9), (14, 1, 3.5, 0.7)):
        d = x - x0 - (x1 - x0) * down - bend * np.sin(down * 6 + x0)
        there = back * seen * smoothstep(0.02, 0.15, down) * smoothstep(0.86, 0.6, down)
        c *= 1 - 0.8 * (there * bump(d, 1.5))[..., None] * (1 - VEIN) + 0.02 * (there * bump(d - 2.2, 1.3))[..., None]
    # The lines of the palm, and the pads beside them.
    line = lambda d, wide=1.2: 1 - 0.12 * front * bump(d, wide)
    life = np.hypot(x - 32, (y + 36) * 0.72) - 25
    k *= np.where((x > -6) & (y < -4), line(life), 1)
    k *= np.where((x > -30) & (x < 24), line(y + 58 + 0.20 * (x - 24) + 2.5 * np.sin(x / 9)), 1)
    k *= np.where((x > -38) & (x < 20), line(y + 74 - 0.008 * (x + 34) ** 2 * 0.25), 1)
    k *= 1 - 0.10 * front * (bump(y - 3, 1.0) + 0.7 * bump(y + 2, 0.9))  # at the wrist
    k *= 1 + 0.05 * front * bump(np.hypot((x - 22) / 16, (y + 34) / 24), 0.8)
    c *= 1 + front[..., None] * np.array([0.035, 0.0, -0.005])
    c *= k[..., None]
    c *= hairs(r, back * bump(x + 14, 18) * bump(y + 34, 26), 130, 0.5, 6)
    # Worked in: the lines and knuckles hold what the well does not take.
    grime = np.clip((1 - k) * 3.0, 0, 0.6) + 0.10 * np.clip(resize(grain(r, h // 6, w // 6, 1.5), h, w), 0, 1)
    c *= 1 - np.clip(0.55 * grime, 0, 0.45)[..., None] * (1 - DIRT)
    wrist = smoothstep(2, 16, y)[..., None]
    return WRIST * (c * (1 - wrist) + wrist)


def finger(r, u, v):
    t = v * 1.1 - 0.1  # along it, as hand.py counts
    a = (u - 0.5) * 2 * np.pi  # from the middle of the back
    back, front = smoothstep(-0.1, 0.5, np.cos(a)), smoothstep(-0.1, 0.5, -np.cos(a))
    h, w = u.shape
    c = flesh(r, h, w)
    k = np.ones((h, w))
    for joint, wide in ((0.45, 0.050), (0.76, 0.036)):
        here = bump(t - joint, wide)
        folds = np.cos((t - joint) * (1 + 0.10 * a * a) * 2 * np.pi / 0.026) > 0.35
        k *= 1 - 0.15 * back * here * folds + 0.05 * back * here
        k *= 1 - 0.17 * front * (bump(t - joint - 0.006, 0.006) + 0.6 * bump(t - joint + 0.014, 0.005))
        c *= 1 + (BLOOD - 1) * (0.6 * back * here)[..., None]
    k *= 1 - 0.17 * front * bump(t - 0.03, 0.008)
    c *= 1 + (front * smoothstep(0.7, 0.95, t))[..., None] * (BLOOD - 1) * 0.8
    c *= hairs(r, back * bump(t - 0.24, 0.09), 60, 0.2, 5)
    c *= k[..., None]
    grime = np.clip((1 - k) * 2.6, 0, 0.6)
    c *= 1 - np.clip(0.5 * grime, 0, 0.45)[..., None] * (1 - DIRT)
    # The nail: a plate with a pale moon, a rim of skin round it and a dark edge.
    across, along = a / 0.86, (t - 0.905) / 0.066
    square = (np.abs(across) ** 3.0 + np.abs(along) ** 3.5) ** (1 / 3.2)
    plate = smoothstep(1.04, 0.94, square)[..., None]
    nail = np.array([1.10, 1.03, 1.00]) * (1 + 0.05 * np.cos(a * 1.8) + 0.015 * np.cos(a * 26))[..., None]
    nail = nail * (1 + 0.06 * bump(np.hypot(across * 1.3, (along + 1.0) * 1.5), 0.7))[..., None]
    nail = nail * (1 - 0.55 * smoothstep(0.74, 0.92, along)[..., None] * (1 - DIRT * 0.8))
    c *= (1 - 0.24 * bump(square - 1.10, 0.09) * back)[..., None]
    c = c * (1 - plate) + nail * plate
    return WRIST * c


def paint_hands():
    r = np.random.default_rng(6100)
    out = np.full((SIZE, SIZE, 3), WRIST)
    for (x0, y0, x1, y1), paint in ((hand.PALM, palm_and_back), (hand.FINGER, finger)):
        yy, xx = np.mgrid[y0:y1, x0:x1]
        u = np.clip((xx + 0.5 - x0 - 2) / (x1 - x0 - 4), 0, 1)
        v = np.clip((yy + 0.5 - y0 - 2) / (y1 - y0 - 4), 0, 1)
        out[y0:y1, x0:x1] = paint(r, u, v)
    return np.clip(out * NEUTRAL, 0, 255).astype(np.uint8)
