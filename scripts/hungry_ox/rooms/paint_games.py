"""Paint what Ede Rook's room has that no other room has.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_games.py [--png DIRECTORY]

writes assets/textures/ox_gawood.ktx2, wood that hands and sleeves have polished, which repeats, ox_gaboard.ktx2, the boards of
the floor and of the walls, each of which repeats along itself, ox_galime.ktx2, the green wash over them, and ox_games.ktx2, one
picture with a place in it for each of a dozen things: `PLACES` says where. The one that one looks at is a painted cloth, the
poor man's tapestry: the wheel of Fortune, with the ox of the house on top of it and a crown on its head.
"""
import argparse
import sys
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint  # noqa: E402
from paint import X, Y, field, layers, lit, mix  # noqa: E402

WIDE, GAP = 2048, 12
# Where each lies in the picture, in its points from the upper left corner: x, y, how wide and how high. What lies within
# `GAP` of the edge is there only for the smaller levels.
PLACES = dict(
    wheel=(0, 0, 560, 560), baize=(560, 0, 400, 400), bone=(960, 0, 64, 400), glaze=(560, 400, 232, 160), pewter=(792, 400, 232, 160),
    leather=(0, 560, 256, 256), weave=(256, 560, 256, 256), black=(512, 560, 256, 256), wool=(768, 560, 256, 256),
    fleece=(0, 816, 204, 208), plait=(204, 816, 204, 208), hemp=(408, 816, 204, 208), slate=(612, 816, 204, 208), food=(816, 816, 208, 208))
PLACES = {name: tuple(2 * e for e in where) for name, where in PLACES.items()}


def wood():
    """Oak and elm that eighty years of sleeves have waxed. Its grain is fine and runs the whole length, with the flame of a board
    sawn through the middle of a log here and there, a few knots, and scratches with dirt in them. It has no large spots: what
    repeats is not to be seen."""
    bend = 0.030 * np.sin(2 * pi * (X + field(301, 3, stretch=(1, 3)) * 0.5)) + 0.012 * np.sin(4 * pi * X + 1)
    y = Y + bend
    line = lambda seed, many, sharp=1.0: field(seed, many, sharp, stretch=(70, 1))
    fibre = 0.5 * line(320, 74) + 0.3 * line(321, 130) + 0.2 * line(322, 300)
    flame = np.zeros_like(X)
    for k, (at, wide) in enumerate(((0.20, 0.085), (0.55, 0.13), (0.84, 0.07))):
        d = np.abs((y - at + 0.5) % 1 - 0.5)
        flame += np.exp(-((d / wide) ** 2)) * (0.5 + 0.5 * np.sin(2 * pi * (d * 52 + 2.2 * np.cos(2 * pi * (X + 0.31 * k)) + 0.5 * field(310 + k, 4, stretch=(2, 1))))) ** 1.5
    c = mix((0.455, 0.325, 0.215), (0.635, 0.475, 0.325), 0.22 + 0.50 * fibre + 0.34 * (field(330, 12, stretch=(9, 1)) - 0.5) - 0.24 * flame)
    pore = np.clip(field(340, 190, 1.4, stretch=(64, 1)) * 3.2 - 2.45, 0, 1)
    c = c * (1 - 0.17 * pore)[..., None]
    for a, b, r in ((0.31, 0.22, 0.012), (0.71, 0.64, 0.009), (0.06, 0.83, 0.010)):
        d = np.hypot(((X - a + 0.5) % 1 - 0.5) * 0.62, (Y - b + 0.5) % 1 - 0.5)
        c = mix(c, (0.20, 0.115, 0.07), np.clip(1.25 - d / r, 0, 1) * 0.80)
        c = mix(c, c * 0.74, np.exp(-((d / r / 2.2) ** 2)) * (0.5 + 0.5 * np.sin(d * 1000)) * 0.7)
    r = np.random.default_rng(350)
    n = paint.N
    for k in range(46):
        # A knife, a buckle, the foot of a mug.
        u, v, a, long = *r.uniform(0, 1, 2), r.normal(0, 0.9) + (pi / 2 if k % 3 == 0 else 0), r.uniform(0.02, 0.09)
        t = np.linspace(0, 1, int(long * n * 1.5))
        px = ((u + t * long * np.cos(a)) * n).astype(int) % n
        py = ((v + t * long * np.sin(a)) * n).astype(int) % n
        c[py, px] *= 0.80 if k % 4 else 1.15
    return np.clip(c * (0.94 + 0.12 * layers(360, (14, 40)))[..., None], 0, 1).transpose(1, 0, 2)


BOARDS_, LONG, BROAD = 8, 1024, 2048


def boards():
    """Eight boards, one over the other, each as long as the picture. The upper four lie on the floor, and go round and round. In
    the lower four stand along the walls, painted green over an older red, and what the years have left of it: the first has almost
    all of its paint and the last almost none."""
    n = BROAD
    small = paint.N
    paint.N = n
    y, x = np.mgrid[0:n, 0:n] / n
    high = n // BOARDS_
    row = np.minimum((y * BOARDS_).astype(int), BOARDS_ - 1)
    v = (y * BOARDS_) % 1
    line = lambda seed, many, sharp=1.0, long=30: field(seed, many, sharp, stretch=(long, 1))
    fibre = 0.32 * line(1320, 90) + 0.28 * line(1321, 200) + 0.20 * line(1322, 380) + 0.20 * line(1323, 760)
    grit = layers(1330, (120, 260))
    r = np.random.default_rng(1350)
    c = np.zeros((n, n, 3))
    # ------------------------------------------------------------ the floor
    edge = np.minimum(v, 1 - v) * high
    for k in range(4):
        here = slice(k * high, (k + 1) * high)
        X_, V = x[here], v[here]
        bend = 0.05 * np.sin(2 * pi * (X_ + 0.3 * k)) + 0.02 * np.sin(6 * pi * X_ + k)
        at, wide = (0.42, 0.62, 0.35, 0.55)[k], (0.22, 0.16, 0.26, 0.20)[k]
        d = np.abs(V + bend - at)
        flame = np.exp(-((d / wide) ** 2)) * (0.5 + 0.5 * np.sin(2 * pi * (d * 11 + 1.8 * np.cos(2 * pi * (X_ + 0.27 * k)) + 0.6 * line(1340 + k, 6, 1, 3)[here]))) ** 2
        low, top = (((0.375, 0.320, 0.255), (0.545, 0.480, 0.395)), ((0.345, 0.290, 0.230), (0.505, 0.440, 0.360)), ((0.395, 0.335, 0.262), (0.570, 0.498, 0.405)), ((0.455, 0.365, 0.255), (0.640, 0.530, 0.385)))[k]
        t = 0.02 + 0.80 * fibre[here] + 0.20 * grit[here] - 0.20 * flame
        b = mix(low, top, 0.25 + 0.55 * (t - 0.1))
        b = b * 0.45 + b.mean(-1, keepdims=True) * 0.55 * np.array((1.06, 1.0, 0.90))
        # Where feet have gone the soft part of the grain is worn away, and the hard part stands up.
        b = b * lit(0.6 * fibre[here], 0.5)[..., None]
        # Long cracks, dark and thin.
        for _ in range((1, 1, 0, 0)[k]):
            a, e, long = r.uniform(0, 1), r.uniform(0.15, 0.85), r.uniform(0.10, 0.38)
            s = (X_ - a) % 1 / long
            path = e + 0.022 * np.sin(s * 4 + k) * s + 0.006 * np.sin(s * 17 + 2 * k) + bend * 0.4 + 0.03 * (line(1345 + k, 24, 1, 2)[here] - 0.5)
            open_ = 2.0 * np.sqrt(np.clip(1 - s, 0, 1)) * (s < 1) * np.clip(s * 12, 0, 1)
            b = mix(b, (0.085, 0.062, 0.045), np.clip(open_ + 0.3 - np.abs(V - path) * high, 0, 1) * (s < 1) * 0.9)
        # Three pairs of nails, sunk, with the black that iron makes in oak drawn out along the grain.
        for a in (0.10 + 0.07 * k, 0.61 + 0.05 * k):
            for e in (0.20, 0.80):
                a_, e_ = a + r.normal(0, 0.008), e + r.normal(0, 0.03)
                dx, dy = ((X_ - a_ + 0.5) % 1 - 0.5) * n, (V - e_) * high
                b = mix(b, (0.13, 0.095, 0.075), np.exp(-((dx / 17) ** 2 + (dy / 3.2) ** 2)) * 0.45)
                turn = r.uniform(0, 1.5)
                square = np.maximum(np.abs(dx * cos(turn) - dy * sin(turn)), np.abs(dx * sin(turn) + dy * cos(turn)))
                b = np.where((square < 4.6)[..., None], (0.110, 0.095, 0.085), b)
                b = np.where(((square < 2.9) & (dy < 0))[..., None], (0.290, 0.265, 0.245), b)
        for _ in range(16):
            # Chairs, boots, a cask that was rolled.
            a, e, long, turn = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.01, 0.07), r.normal(0, 0.9)
            t_ = np.linspace(0, 1, int(long * n * 1.5))
            px, py = ((a + t_ * long * np.cos(turn)) * n).astype(int) % n, np.clip((e * high + t_ * long * np.sin(turn) * n).astype(int), 0, high - 1)
            b[py, px] = b[py, px] * (0.80 if r.random() < 0.5 else 1.14)
        c[here] = b
    # Dirt lies against every joint, and the edge beside it has been rubbed round.
    ragged = 3.4 * layers(1360, (9, 60), stretch=(3, 1)) + 0.9
    joint = np.clip(1.25 - edge / ragged, 0, 1)
    floor = row < 4
    c = np.where(floor[..., None], mix(c * (1 + 0.14 * np.exp(-(((edge - ragged - 3) / 3) ** 2)))[..., None], (0.085, 0.068, 0.052), joint * 0.92), c)
    spots = np.clip(layers(1370, (9, 30, 90), stretch=(6, 1)) * 0.60 - 0.29, 0, 0.22)
    c = np.where(floor[..., None], mix(c, (0.215, 0.172, 0.132), spots), c)
    # ------------------------------------------------------------ the walls
    for k in range(4):
        here = slice((4 + k) * high, (5 + k) * high), slice(0, n)
        V, H = v[here], x[here]
        seed = 1400 + 20 * k
        own = lambda a, many, sharp=1.0, long=1: field(seed + a, many, sharp, stretch=(long, 1))[here]
        f, g = fibre[here], grit[here]
        bare = mix((0.225, 0.203, 0.168), (0.365, 0.330, 0.272), 0.1 + 0.8 * f) * lit(0.6 * f, 0.9)[..., None]
        bare = mix(bare, (0.145, 0.105, 0.075), np.clip(own(1, 14, 1.2, 4) * 1.6 - 0.8, 0, 0.6))
        # The paint was laid on with a broad brush along the board, and shows its hairs.
        hair = 0.6 * line(seed + 2, 70, 1, 60)[here] + 0.4 * line(seed + 3, 150, 1, 40)[here]
        green = mix((0.176, 0.262, 0.243), (0.246, 0.335, 0.312), 0.20 + 0.60 * hair + 0.16 * (own(4, 5, 1, 2) - 0.3)) * (0.96 + 0.08 * g)[..., None]
        much = (0.006, 0.040, 0.15, 0.44)[k]
        rim = np.minimum(V, 1 - V) * high
        # It goes where the board has its edges, where the grain opens, and where something rubs.
        t = 0.24 * own(5, 34, 1.1, 1.6) + 0.20 * own(6, 90, 1.1, 2.2) + 0.12 * own(9, 200, 1.1, 2) + 0.14 * f + 0.62 * own(7, 5, 1, 1.2) + 0.24 * np.exp(-rim / 6)
        line_ = np.quantile(t, 1 - much)
        over = np.clip((line_ - t) * 60 + 0.5, 0, 1)
        under = np.clip((line_ + 0.030 + 0.07 * own(8, 20) - t) * 60 + 0.5, 0, 1)
        red = mix((0.185, 0.165, 0.130), (0.245, 0.215, 0.170), hair)
        b = mix(mix(bare, red, under * 0.85), green, over)
        b = b * np.clip(1 + 1.6 * (np.roll(over, 1, 0) - np.roll(over, -1, 0)) * 0.22 + 0.9 * (np.roll(over, 1, 1) - np.roll(over, -1, 1)) * 0.18, 0.6, 1.5)[..., None]
        for _ in range((0, 0, 1, 2)[k]):
            a, e, long = r.uniform(0, 1), r.uniform(0.2, 0.8), r.uniform(0.08, 0.22)
            s = ((H - a) % 1) / long
            path = e + 0.02 * np.sin(s * 3 + k) + 0.004 * np.sin(s * 19)
            b = mix(b, (0.055, 0.048, 0.042), np.clip(1.9 * np.sqrt(np.clip(1 - s, 0, 1)) - np.abs(V - path) * high, 0, 1) * (s < 1) * 0.9)
        # Soot and hands have darkened it, more in the grain than on it.
        b = mix(b, (0.060, 0.072, 0.062), np.clip(0.02 + 0.42 * own(9, 3, 1, 3) * (1 - 0.6 * f), 0, 0.45))
        dark = np.clip(1.15 - rim / (2.2 + 2.5 * g), 0, 1)
        c[here] = mix(b * (1 + 0.16 * np.exp(-(((rim - 5) / 2) ** 2)))[..., None], (0.030, 0.030, 0.026), dark * 0.92)
    paint.N = small
    return np.clip(c, 0, 1)


def limed():
    """Lime on clay, laid on with a broad brush every other spring for eighty years, green the last times. One sees how the brush went to
    and fro, hair and chaff in the plaster under it, hairline cracks, and where a scale of the last coat has come off."""
    n = LONG
    small = paint.N
    paint.N = n
    r = np.random.default_rng(1700)
    brush = np.zeros((n, n))
    for _ in range(620):
        # One stroke: a bundle of bristles, a bow, and more lime where it began.
        cx, cy, a, long, wide, bow = *r.uniform(0, n, 2), r.choice((-0.5, 0.3, 1.2, 1.57)) + r.normal(0, 0.45), r.uniform(60, 260), r.uniform(22, 60), r.normal(0, 0.0016)
        reach = int(hypot(long, wide)) + 4
        dy, dx = np.mgrid[-reach:reach + 1, -reach:reach + 1]
        u, v = dx * cos(a) + dy * sin(a), -dx * sin(a) + dy * cos(a)
        v = v + bow * u * u
        bristle = np.interp(v, np.arange(-wide - 30, wide + 31, 2.2), r.normal(0, 1, len(np.arange(-wide - 30, wide + 31, 2.2))))
        body = np.clip((1 - np.abs(v) / wide) * 5, 0, 1) * np.clip((1 - np.abs(u) / long) * 4, 0, 1)
        iy, ix = (int(cy) + dy) % n, (int(cx) + dx) % n
        brush[iy, ix] = brush[iy, ix] * (1 - 0.8 * body) + 0.8 * body * (0.55 * bristle + r.normal(0, 0.55) - 0.35 * u / long)
    hump = layers(1710, (7, 18, 60))
    grit = field(1720, 300)
    t = 0.5 + 0.070 * brush + 0.66 * (layers(1730, (3, 8, 24)) - 0.5) + 0.10 * (grit - 0.5)
    c = mix((0.500, 0.505, 0.460), (0.700, 0.700, 0.650), t) * lit(hump * 0.30 + 0.004 * brush + 0.03 * grit, 1.1)[..., None]
    # The coat under it, which is paler and warmer, in scales with an edge.
    off = field(1740, 9) * 0.55 + field(1741, 34) * 0.30 + field(1742, 90) * 0.15
    here = np.clip((off - 0.885) * 42, 0, 1) * 0.80
    c = mix(c, c * (1.20, 1.12, 1.04), here)
    rim = np.clip(here - np.roll(here, (2, 1), (0, 1)), 0, 1)
    c = c * (1 - 0.30 * rim)[..., None]
    for _ in range(260):
        # Chaff and hair.
        a, b, turn, long = *r.uniform(0, n, 2), r.uniform(0, pi), r.uniform(5, 22)
        s = np.linspace(0, 1, int(long * 1.5))
        px, py = (a + s * long * cos(turn)).astype(int) % n, (b + s * long * sin(turn) + 2 * np.sin(s * 3)).astype(int) % n
        c[py, px] *= 0.86 if r.random() < 0.7 else 1.10
    def crack(x, y, way, long, dark):
        for j in range(int(long)):
            way += r.normal(0, 0.16) + (0.5 * r.normal() if r.random() < 0.06 else 0)
            x, y = x + cos(way), y + sin(way)
            c[int(y) % n, int(x) % n] *= 1 - dark * (1 - j / long) * (0.7 + 0.3 * r.random())
            if r.random() < 0.010 and long > 60:
                crack(x, y, way + r.choice((-1, 1)) * r.uniform(0.6, 1.2), long * 0.4, dark * 0.8)
    for _ in range(15):
        crack(*r.uniform(0, n, 2), r.uniform(0, 2 * pi), r.uniform(90, 330), 0.42)
    for _ in range(70):
        # Where something was knocked against it.
        a, b, e = *r.uniform(0, n, 2), r.uniform(1.0, 2.8)
        dy, dx = np.mgrid[-5:6, -5:6]
        c[(int(b) + dy) % n, (int(a) + dx) % n] *= (1 - 0.34 * np.exp(-(dx * dx + dy * dy) / e / e))[..., None]
    paint.N = small
    return np.clip(c, 0, 1)


def calm(c, much):
    """The same with less between its dark and its light: what is small in the room is seen from two metres off."""
    middle = c.mean((0, 1))
    return middle + (c - middle) * much


def leather():
    grain = layers(401, (50, 110))
    crease = np.abs(field(410, 8) - 0.5) * 2
    c = mix((0.33, 0.24, 0.175), (0.60, 0.46, 0.34), layers(420, (4, 14, 40))) * lit(grain, 0.5)[..., None]
    return calm(c * np.clip(0.55 + crease * 2.6, 0, 1)[..., None], 0.32)


def weave():
    """A homespun twill, in no colour of its own."""
    n = 72
    a, b = X * n + (field(430, 5) - 0.5) * 0.8, Y * n + (field(431, 5) - 0.5) * 0.8
    over = ((np.floor(a) + np.floor(b)) % 4) < 2
    thick = np.random.default_rng(8).uniform(0.78, 1.14, (2, n))
    half = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    shade = np.where(over, (0.50 + 0.5 * half(a)) * thick[0][np.floor(a).astype(int) % n], (0.42 + 0.45 * half(b)) * thick[1][np.floor(b).astype(int) % n])
    shade = 0.72 + 0.28 * shade * (0.6 + 0.8 * field(432, 60))
    c = mix((0.60, 0.58, 0.55), (0.88, 0.86, 0.82), layers(440, (6, 40, 150))) * (shade * (0.92 + 0.16 * layers(450, (3, 9))))[..., None]
    return calm(np.clip(c * 1.15, 0, 1), 0.55)


def wool():
    """Cloth that was fulled until no thread is seen, and has pilled since."""
    fluff = 0.5 * field(460, 190, stretch=(1, 2)) + 0.5 * field(461, 190, stretch=(2, 1))
    c = mix((0.56, 0.55, 0.53), (0.82, 0.81, 0.78), 0.25 + 0.5 * fluff + 0.45 * (layers(470, (3, 9, 26)) - 0.5))
    return calm(c * lit(fluff, 0.16)[..., None], 0.62)


def black():
    grain = layers(480, (9, 34, 120))
    c = mix((0.40, 0.395, 0.39), (0.50, 0.49, 0.48), grain) * lit(layers(490, (14, 36)), 0.8)[..., None]
    return calm(mix(c, (0.52, 0.36, 0.25), np.clip(layers(500, (5, 18, 90)) * 2.5 - 1.5, 0, 0.55)), 0.75)


def pewter():
    c = mix((0.55, 0.545, 0.53), (0.80, 0.79, 0.77), layers(510, (4, 20, 70)))
    c = c * (0.86 + 0.28 * field(520, 90, stretch=(9, 1)))[..., None]
    return calm(mix(c, (0.30, 0.285, 0.26), np.clip(layers(530, (8, 40)) * 2.4 - 1.5, 0, 0.6)), 0.55)


def glaze():
    """A lead glaze over red clay, with the rings of the thumb, runs and spots that missed it."""
    ring = np.sin(2 * pi * (Y * 15 + (field(540, 3) - 0.5) * 0.3)) * 0.5 + 0.5
    run = field(550, 9, 1.3, stretch=(1, 3))
    c = mix((0.55, 0.52, 0.48), (0.90, 0.87, 0.82), 0.10 * ring + 0.35 * run + 0.55 * layers(560, (6, 40)))
    return calm(mix(c, (0.34, 0.28, 0.24), np.clip(field(570, 46, 1.3) * 5 - 4.7, 0, 0.35)), 0.65)


def fleece():
    """Wool as it lies on a sheep: small locks that bend, with the dirt of a bench between them."""
    a, b = X + 0.020 * (layers(581, (9, 22)) - 0.5) * 2, Y + 0.020 * (layers(582, (9, 22)) - 0.5) * 2
    fibre = 0.5 * field(583, 150, stretch=(1, 4)) + 0.5 * field(584, 230, stretch=(1, 3))
    lock = 0.55 * layers(580, (26, 60)) + 0.25 * np.clip(0.5 + 0.5 * np.sin(2 * pi * (a * 31 + 1.4 * np.sin(2 * pi * b * 6))), 0, 1) + 0.20 * fibre
    c = mix((0.52, 0.46, 0.365), (0.86, 0.80, 0.68), lock)
    return calm(np.clip(c * lit(lock, 0.7)[..., None], 0, 1), 0.60)


def plait():
    """Straw in flat plaits, sewn round and round."""
    n, m = 9, 26
    row = np.floor(Y * n)
    y, x = (Y * n) % 1, (X * m + 0.5 * (row % 2)) % 1
    slope = (x + np.where(y > 0.5, y, 1 - y)) % 1
    c = mix((0.50, 0.37, 0.19), (0.90, 0.76, 0.48), 0.35 + 0.5 * np.sin(pi * slope) + 0.3 * (layers(590, (20, 90)) - 0.5))
    return c * (0.45 + 0.55 * np.clip(np.minimum(y, 1 - y) * 7, 0, 1))[..., None] * (0.6 + 0.4 * np.clip(np.minimum(slope, 1 - slope) * 6, 0, 1))[..., None]


def hemp():
    n = 22
    t = (X * n + Y * n) % 1
    c = mix((0.45, 0.36, 0.24), (0.92, 0.80, 0.60), np.sin(pi * t) * 0.8 + 0.3 * (layers(600, (20, 100)) - 0.5))
    return np.clip(c * (0.35 + 0.75 * np.sqrt(np.clip(np.sin(pi * t), 0, 1)))[..., None], 0, 1)


def slate():
    """Where the chalk of a thousand scores was wiped off with a sleeve."""
    c = mix((0.17, 0.18, 0.195), (0.27, 0.28, 0.295), layers(610, (5, 30, 90)))
    smear = np.clip(field(620, 7, 1.2, stretch=(0.4, 2.2)) * 1.4 - 0.55, 0, 1) * field(630, 40, stretch=(0.3, 3))
    return mix(c, (0.50, 0.50, 0.49), smear * 0.30)


def food():
    crack = np.abs(field(640, 7) - 0.5) * 2
    c = mix((0.58, 0.50, 0.40), (0.97, 0.91, 0.80), layers(650, (6, 25, 90))) * lit(layers(660, (16, 50)), 0.8)[..., None]
    return calm(np.clip(c * np.clip(0.62 + crack * 2.4, 0, 1)[..., None], 0, 1), 0.50)


def fine(paint_it):
    """Paint it in 1024 points, and not in 512."""
    def whole():
        global X, Y
        keep = paint.N, X, Y
        paint.N = LONG
        Y, X = np.mgrid[0:LONG, 0:LONG] / LONG
        try:
            return paint_it()
        finally:
            paint.N, X, Y = keep
    whole.__name__, whole.__doc__ = paint_it.__name__, paint_it.__doc__
    return whole


@fine
def baize():
    """The horse blanket on the table for dice. It was grey, with dark stripes near its ends. Now it is bare where the dice fall, with
    burns, a patch from another cloth, and what was spilt. It is seen once, half as long again as it is broad."""
    fluff = layers(700, (160, 400))
    a, b = X * 300 + (field(705, 9) - 0.5) * 1.2, Y * 200 + (field(706, 9) - 0.5) * 1.2
    r = np.random.default_rng(707)
    thick, thin = r.uniform(0.72, 1.2, 400), r.uniform(0.72, 1.2, 400)
    half = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    over = ((np.floor(a) + np.floor(b)) % 4) < 2
    twill = np.where(over, half(a) * thick[np.floor(a).astype(int) % 400], 0.82 * half(b) * thin[np.floor(b).astype(int) % 400])
    nap = 0.20 * twill + 0.80 * fluff
    c = mix((0.235, 0.225, 0.190), (0.480, 0.450, 0.370), 0.15 + 0.62 * nap + 0.30 * (layers(710, (3, 9)) - 0.5))
    bend = X + 0.0022 * np.sin(Y * 7) + (field(703, 5) - 0.5) * 0.005
    for at, wide, tone in ((0.105, 0.030, (0.105, 0.135, 0.165)), (0.155, 0.009, (0.105, 0.135, 0.165)), (0.895, 0.030, (0.105, 0.135, 0.165)), (0.845, 0.009, (0.105, 0.135, 0.165)), (0.190, 0.007, (0.300, 0.115, 0.080)), (0.810, 0.007, (0.300, 0.115, 0.080))):
        t = np.clip((wide - np.abs(bend - at)) / 0.0022 + 0.5 + 0.8 * (twill - 0.5), 0, 1)
        c = mix(c, np.array(tone) * (0.55 + 0.9 * nap)[..., None], t * (0.90 - 0.35 * field(704, 14)))
    # Where the dice fall the nap is gone, and the threads are bare.
    bare = np.clip(1.25 - np.hypot((X - 0.50) / 0.30, (Y - 0.52) / 0.34) + (layers(730, (7, 20, 60)) - 0.5) * 1.3, 0, 1)
    c = mix(c, mix((0.300, 0.255, 0.185), (0.600, 0.530, 0.400), 0.15 + 0.40 * twill + 0.45 * fluff), bare * 0.60)
    c = mix(c, (0.20, 0.170, 0.125), np.clip(layers(735, (5, 17, 60)) * 1.2 - 0.58, 0, 0.22))
    for a, b, r_, much in ((0.72, 0.30, 0.085, 0.30), (0.20, 0.70, 0.055, 0.28), (0.37, 0.20, 0.10, 0.16)):
        e = np.hypot((X - a) * 1.5, Y - b) / r_ + (layers(740 + int(100 * r_), (5, 14, 40)) - 0.5) * 0.8
        c = mix(c, c * (0.62, 0.52, 0.40), np.clip((1 - e) * 5, 0, 1) * much * 2 + np.exp(-(((e - 0.97) / 0.06) ** 2)) * much * 1.6)
    for a, b, r_ in ((0.80, 0.66, 0.0095), (0.41, 0.83, 0.007), (0.53, 0.33, 0.005), (0.66, 0.82, 0.004)):
        # A spark from the brazier, or a candle that fell: the planks are seen through the hole, and round it the wool is brown.
        e = np.hypot((X - a) * 1.5, Y - b) / r_ + (field(760, 60) - 0.5) * 1.3
        c = mix(c, (0.235, 0.150, 0.080), np.clip((2.1 - e) * 1.4, 0, 1) * 0.85)
        c = mix(c, (0.105, 0.062, 0.036), np.clip((1.25 - e) * 6, 0, 1))
    # A patch of brown stuff, sewn on with long stitches.
    a, b = (X - 0.285 + 0.05 * (Y - 0.4)) / 0.070, (Y - 0.40 - 0.04 * X) / 0.088
    far = np.maximum(np.abs(a), np.abs(b)) + (field(771, 50) - 0.5) * 0.05
    inside = np.clip((1 - far) / 0.02, 0, 1)
    c = c * (1 - 0.45 * np.clip(1 - np.abs(far - 1.02) / 0.06, 0, 1))[..., None]
    c = mix(c, mix((0.170, 0.095, 0.060), (0.360, 0.225, 0.140), 0.35 * fluff + 0.55 * twill + 0.2 * layers(770, (9,))), inside)
    edge, way = np.abs(far - 0.97), np.where(np.abs(a) > np.abs(b), Y, X * 1.5)
    stitch = (edge < 0.11) & (((way * 52 + 0.35 * np.where(np.abs(a) > np.abs(b), a, b)) % 1) < 0.30)
    c = np.where(stitch[..., None], np.array((0.56, 0.50, 0.37)) * (0.7 + 0.5 * fluff)[..., None], c)
    return np.clip(c, 0, 1)


def bone():
    """Down a strip: the six faces of a die, the two faces of a worn penny, and under them plain bone."""
    from PIL import Image, ImageDraw

    s = 4
    im = Image.new("RGB", (64 * s, 400 * s), (226, 208, 168))
    d = ImageDraw.Draw(im)
    dots = {1: ((0, 0),), 2: ((-1, -1), (1, 1)), 3: ((-1, -1), (0, 0), (1, 1)), 4: ((-1, -1), (1, -1), (-1, 1), (1, 1)), 5: ((-1, -1), (1, -1), (0, 0), (-1, 1), (1, 1)), 6: ((-1, -1), (-1, 0), (-1, 1), (1, -1), (1, 0), (1, 1))}
    for k in range(6):
        y = 48 * k
        for a, b in dots[k + 1]:
            x0, y0 = (32 + 12.5 * a) * s, (y + 24 + 12.5 * b) * s
            # A ring and a dot, as the drill of a maker of beads leaves them.
            d.ellipse((x0 - 6 * s, y0 - 6 * s, x0 + 6 * s, y0 + 6 * s), fill=(40, 28, 20))
            d.ellipse((x0 - 4.1 * s, y0 - 4.1 * s, x0 + 4.1 * s, y0 + 4.1 * s), fill=(214, 194, 152))
            d.ellipse((x0 - 2.6 * s, y0 - 2.6 * s, x0 + 2.6 * s, y0 + 2.6 * s), fill=(34, 24, 18))
    for k in range(2):
        y = 288 + 48 * k
        x0, y0 = 32 * s, (y + 24) * s
        d.rectangle((0, y * s, 64 * s, (y + 48) * s), fill=(150, 146, 136))
        for r, tone in ((23, (116, 111, 102)), (21.5, (176, 171, 160)), (17, (110, 105, 96)), (16, (160, 155, 144))):
            d.ellipse((x0 - r * s, y0 - r * s, x0 + r * s, y0 + r * s), fill=tone)
        if k:
            for a, b in ((-1, 0), (0, -1)):
                d.line((x0 + 20 * a * s, y0 + 20 * b * s, x0 - 20 * a * s, y0 - 20 * b * s), fill=(98, 93, 85), width=4 * s)
        else:
            d.ellipse((x0 - 7 * s, y0 - 9 * s, x0 + 7 * s, y0 + 8 * s), fill=(196, 190, 178), outline=(96, 91, 84), width=s)
            for j in range(16):
                a = 2 * pi * j / 16
                d.ellipse((x0 + (19 * cos(a) - 1) * s, y0 + (19 * sin(a) - 1) * s, x0 + (19 * cos(a) + 1) * s, y0 + (19 * sin(a) + 1) * s), fill=(90, 86, 80))
    c = np.asarray(im.resize((128, 800), Image.LANCZOS), float) / 255
    grime = np.tile(layers(780, (9, 30, 90)), (2, 1))[:800, :128]
    return np.clip(c * (0.72 + 0.5 * grime)[..., None], 0, 1)


@fine
def wheel():
    """The painted cloth. Whoever painted the sign and the doors of the house had size, ochre, red lead, verdigris and soot, and a
    week in which it rained."""
    from PIL import Image, ImageChops, ImageDraw

    s, n = 4, 1120
    size = 560 * s
    r = np.random.default_rng(811)
    ink = (56, 38, 26)
    ground = Image.new("RGB", (size, size), (176, 148, 104))
    d = ImageDraw.Draw(ground)

    def shape(points, fill, line=2.2, wobble=1.6, closed=True):
        """A piece of colour with a line of soot round it, by a hand that was not in a hurry. In points of 0 to 560."""
        out = []
        ring = list(points) + ([points[0]] if closed else [])
        for (a, b), (c, e) in zip(ring, ring[1:]):
            m = max(1, int(np.hypot(c - a, e - b) / 14))
            out += [((a + (c - a) * t / m + r.normal(0, wobble * 0.35)) * s, (b + (e - b) * t / m + r.normal(0, wobble * 0.35)) * s) for t in range(m)]
        if not closed:
            out.append((ring[-1][0] * s, ring[-1][1] * s))
        if fill is not None:
            d.polygon(out, fill=fill)
        if line:
            # A brush that is pressed and lifted, and runs dry.
            way = out + (out[:1] if closed else [])
            for j, (p, q) in enumerate(zip(way, way[1:])):
                w = line * s * (0.55 + 0.55 * (0.5 + 0.5 * np.sin(j * 0.9 + len(out))) + r.uniform(-0.12, 0.12))
                d.line((p, q), fill=ink, width=max(1, int(w)))
                d.ellipse((q[0] - w / 2, q[1] - w / 2, q[0] + w / 2, q[1] + w / 2), fill=ink)

    round_ = lambda x, y, a, b=None, k=28, turn=0.0: [(x + a * cos(t) * cos(turn) - (b or a) * sin(t) * sin(turn), y + a * cos(t) * sin(turn) + (b or a) * sin(t) * cos(turn)) for t in np.linspace(0, 2 * pi, k + 1)[:-1]]
    red, blue, green, bone_, gold, brown, skin, white = (122, 50, 38), (56, 72, 92), (78, 92, 62), (206, 190, 154), (178, 138, 66), (98, 64, 42), (206, 168, 130), (212, 198, 168)
    # The border: red, with a running branch in it.
    d.rectangle((0, 0, size, size), fill=red)
    d.rectangle((44 * s, 44 * s, size - 44 * s, size - 44 * s), fill=(186, 158, 110))
    for side in range(4):
        at = lambda t, o: ((t, 22 + o), (560 - 22 - o, t), (560 - t, 560 - 22 - o), (22 + o, 560 - t))[side]
        shape([at(22 + 516 * t, 8.5 * np.sin(t * 2 * pi * 5.5)) for t in np.linspace(0, 1, 90)], None, 2.0, 0.6, closed=False)
        for k in range(11):
            t, up = 22 + 516 * (k + 0.5) / 11, 1 if k % 2 else -1
            for lean, big in ((-0.75, 9), (0.0, 11), (0.75, 9)):
                x, y = at(t + 9 * np.sin(lean), up * (1 - 9 * cos(lean)))
                x2, y2 = at(t + 20 * np.sin(lean), up * (1 - 20 * cos(lean)))
                shape(round_((x + x2) / 2, (y + y2) / 2, big * 0.72, big * 0.34, 10, np.arctan2(y2 - y, x2 - x)), (168, 142, 88) if k % 3 else (128, 124, 78), 1.0, 0.5)
    for k in (40, 47):
        d.rectangle((k * s, k * s, size - k * s, size - k * s), outline=ink if k == 40 else gold, width=2 * s)
    # Hills, and a river with a boat in it.
    shape([(50, 420), (110, 392), (190, 408), (260, 388), (360, 410), (450, 384), (510, 404), (510, 510), (50, 510)], (116, 124, 66), 2)
    shape([(50, 470), (150, 456), (280, 472), (400, 454), (510, 468), (510, 510), (50, 510)], (72, 104, 112), 2)
    for k in range(9):
        x = 66 + k * 50
        shape([(x, 484 + 6 * (k % 2)), (x + 12, 480 + 6 * (k % 2)), (x + 26, 485 + 6 * (k % 2))], None, 1.6, closed=False)
    # Fortune stands behind her wheel. She has a band over her eyes, and one hand on a spoke.
    cx, cy, big = 280, 296, 138
    shape([(254, 246), (306, 246), (322, 300), (338, 372), (372, 478), (340, 486), (300, 482), (262, 488), (222, 483), (190, 478), (224, 372), (240, 300)], blue, 2.2)
    for x0, x1, y in ((258, 212, 300), (266, 240, 318), (276, 270, 306), (288, 296, 320), (297, 322, 304), (304, 350, 322)):
        shape([(x0, y), ((x0 * 2 + x1) / 3 + 3, y + 60), ((x0 + 2 * x1) / 3 - 2, y + 112), (x1, 476)], None, 1.5, closed=False)
    shape([(262, 222), (256, 196), (268, 178), (281, 174), (294, 178), (304, 196), (300, 224), (312, 258), (298, 252), (262, 252), (248, 258)], (142, 104, 58), 1.8)
    shape([(272, 232), (290, 232), (292, 250), (281, 256), (270, 250)], skin, 1.6)
    shape(round_(281, 212, 14.5, 20, 22), skin, 1.8)
    shape([(265, 203), (297, 202), (298, 212), (265, 213)], white, 1.5, 0.6)
    shape([(298, 206), (312, 214), (308, 220), (298, 212)], white, 1.3, 0.6)
    shape([(281, 213), (278, 220), (282, 221)], None, 1.1, 0.3, closed=False)
    shape([(276, 226), (281, 227.5), (286, 226)], None, 1.3, 0.3, closed=False)
    # The wheel.
    for a, b, tone in ((big + 11, big - 11, gold), (big + 2, big - 3, red)):
        ring = Image.new("L", (size, size), 0)
        e = ImageDraw.Draw(ring)
        e.ellipse([(cx - a) * s, (cy - a) * s, (cx + a) * s, (cy + a) * s], fill=255)
        e.ellipse([(cx - b) * s, (cy - b) * s, (cx + b) * s, (cy + b) * s], fill=0)
        ground.paste(tone, mask=ring)
        for q in (a, b):
            shape(round_(cx, cy, q, q, 60), None, 2.2, 1.2)
    for k in range(8):
        a = pi / 4 * k + 0.2
        c, e = cos(a), sin(a)
        w = 4.5
        shape([(cx + 20 * c - w * e, cy + 20 * e + w * c), (cx + 126 * c - w * e, cy + 126 * e + w * c), (cx + 126 * c + w * e, cy + 126 * e - w * c), (cx + 20 * c + w * e, cy + 20 * e - w * c)], gold, 1.8, 0.8)
    shape(round_(cx, cy, 23, 23), red, 2.4)
    shape(round_(cx, cy, 9, 9, 14), gold, 1.8)
    shape([(252, 252), (222, 268), (182, 258), (178, 270), (196, 282), (202, 306), (222, 292), (250, 286)], blue, 1.9)
    shape(round_(172, 263, 8, 5.5, 12, 0.3), skin, 1.5)
    shape([(308, 252), (342, 272), (386, 302), (381, 314), (362, 312), (346, 330), (338, 306), (310, 286)], blue, 1.9)
    shape(round_(391, 311, 8, 5.5, 12, 0.6), skin, 1.5)

    def man(x, y, turn, coat, legs, size=1.0, arms=(1.0, -0.8), hat=brown):
        """Somebody in a long gown with a belt, and wide sleeves. His shoes have points."""
        c, e = cos(turn), sin(turn)
        at = lambda a, b: (x + size * (a * c - b * e), y + size * (a * e + b * c))
        for side in (-1, 1):
            shape([at(side * 7 - 3.5, 44), at(side * 7 + 3.5, 44), at(side * 7 + 3, 66), at(side * 7 + 15, 71), at(side * 7 - 4, 72)], legs, 1.5, 0.6)
        shape([at(-9, -24), at(9, -24), at(14, -14), at(10, 6), at(16, 30), at(22, 54), at(8, 58), at(-6, 55), at(-20, 57), at(-15, 30), at(-10, 6), at(-14, -14)], coat, 1.9)
        for a, b in ((-6, -13), (0, -2), (6, 11)):
            shape([at(a * 0.7, 10), at(a, 30), at(b, 54)], None, 1.2, 0.8, closed=False)
        shape([at(-11, 3), at(11, 3), at(11, 8), at(-11, 8)], ink, 0)
        for side, lift in zip((-1, 1), arms):
            shape([at(side * 9, -22), at(side * 24, -20 - 14 * lift), at(side * 37, -19 - 30 * lift), at(side * 40, -9 - 28 * lift), at(side * 34, 8 - 16 * lift), at(side * 24, -4 - 8 * lift), at(side * 11, -6)], coat, 1.6)
            shape(round_(*at(side * 42, -16 - 31 * lift), 4.6 * size, 3.6 * size, 10), skin, 1.2, 0.5)
        shape([at(-3.5, -33), at(3.5, -33), at(4, -24), at(-4, -24)], skin, 1.1, 0.4)
        shape(round_(*at(0, -41), 8.5 * size, 10.5 * size, 16, turn), skin, 1.5, 0.7)
        shape([at(-10, -40), at(-11, -50), at(-3, -57), at(8, -55), at(12, -46), at(9, -41), at(5, -48), at(-5, -47)], hat, 1.5, 0.8)
        for side in (-1, 1):
            shape([at(side * 3.4 - 1.5, -42), at(side * 3.4 + 1.5, -42)], None, 1.3, 0.2, closed=False)
        shape([at(0, -41), at(-1.5, -37), at(1, -37)], None, 0.9, 0.2, closed=False)
        shape([at(-2.5, -34), at(2.5, -34)], None, 1.1, 0.2, closed=False)

    man(106, 306, 0.35, green, brown, 1.0, (1.2, 0.4))
    man(454, 284, pi - 0.30, (150, 92, 56), blue, 1.0, (0.9, 1.3), (70, 66, 62))
    man(286, 474, pi / 2 + 0.08, (150, 130, 100), brown, 0.86, (0.3, -0.2))
    # His crown comes after him.
    shape([(482, 372), (510, 380), (508, 358), (500, 368), (497, 354), (490, 366), (484, 352)], gold, 1.8, 0.8)
    # The ox sits on top of it all with a sceptre.
    shape([(226, 142), (236, 92), (262, 76), (304, 78), (330, 96), (338, 142), (318, 152), (248, 152)], (118, 62, 42), 2.0)
    shape([(232, 150), (222, 122), (238, 112), (252, 146)], (120, 50, 30), 2.2)
    shape([(324, 128), (352, 118), (360, 92), (350, 88), (340, 104), (316, 108)], (120, 50, 30), 2.2)
    shape([(350, 126), (355, 126), (369, 52), (364, 51)], gold, 1.4, 0.5)
    shape(round_(368, 45, 8, 8, 12), gold, 1.6, 0.6)
    shape([(248, 100), (256, 124), (254, 148)], None, 1.5, closed=False)
    shape([(312, 96), (306, 122), (310, 148)], None, 1.5, closed=False)
    shape([(258, 78), (256, 50), (268, 36), (294, 36), (306, 50), (304, 78), (294, 92), (268, 92)], (142, 64, 38), 2.4)
    shape([(264, 72), (298, 72), (294, 92), (268, 92)], (208, 178, 136), 1.8)
    for side in (-1, 1):
        shape([(281 + side * 22, 44), (281 + side * 46, 34), (281 + side * 50, 14), (281 + side * 42, 26), (281 + side * 22, 36)], bone_, 2)
        shape(round_(281 + side * 11, 57, 3.2, 3.2, 8), ink, 0)
        shape(round_(281 + side * 7, 82, 2.4, 2.8, 8), ink, 0)
        shape([(281 + side * 24, 48), (281 + side * 42, 52), (281 + side * 26, 58)], (120, 50, 30), 1.6)
    shape([(262, 36), (258, 10), (270, 22), (281, 6), (292, 22), (304, 10), (300, 36)], gold, 2.2)
    c = np.asarray(ground.resize((n, n), Image.LANCZOS), float) / 255
    # Then it hung here for thirty years.
    yy, xx = np.mgrid[0:n, 0:n] / n
    take = lambda f: np.asarray(Image.fromarray(np.float32(f)).resize((n, n), Image.BICUBIC))
    cloth = take(linen_threads())
    c = c * (0.74 + 0.34 * cloth)[..., None]
    gone = np.clip(take(layers(820, (7, 24, 90))) * 3.2 - 1.95, 0, 1)
    gone = np.maximum(gone, np.clip(take(layers(830, (30, 120))) * 4 - 2.9, 0, 1) * 0.7)
    for at in (0.24, 0.5, 0.755):
        # Where it lay folded, the paint came off along the edge.
        for t in (xx, yy):
            gone = np.maximum(gone, np.clip(1 - np.abs(t - at - 0.004 * np.sin(9 * (xx + yy))) / 0.006, 0, 1) * (0.35 + 0.65 * (take(field(840, 30)) > 0.45)))
    c = mix(c, np.array((0.60, 0.52, 0.385)) * (0.70 + 0.42 * cloth)[..., None], gone * 0.88)
    tide = np.hypot((xx - 0.90) / 0.30, (yy - 0.02) / 0.42) + (take(layers(850, (4, 12))) - 0.5) * 0.35
    c = mix(c, c * np.array((0.66, 0.56, 0.42)), np.clip((1 - tide) * 6, 0, 1) * 0.55)
    c = mix(c, c * np.array((0.42, 0.32, 0.22)), np.exp(-(((tide - 1.0) / 0.035) ** 2)) * 0.8)
    c = mix(c, c * 0.5, np.clip(take(layers(860, (40, 130))) * 3 - 2.1, 0, 1) * 0.5)
    c = mix(c, c.mean(-1, keepdims=True) * np.array((1.10, 1.0, 0.84)), np.full(c.shape[:2], 0.16))
    c = c * (1 - 0.62 * np.clip(1 - yy / 0.42, 0, 1) ** 1.5 - 0.20 * np.clip((yy - 0.8) / 0.2, 0, 1))[..., None]
    c = c * 0.84 + c.mean(-1, keepdims=True) * np.array((1.06, 0.99, 0.86)) * 0.16
    return np.clip(c * np.array((0.95, 0.89, 0.76)), 0, 1)


def linen_threads():
    """Threads of linen, a little thicker than the picture can show."""
    return 0.5 * field(870, 300, stretch=(1, 7)) + 0.5 * field(871, 300, stretch=(7, 1)) + 0.25 * field(872, 50, stretch=(1, 5)) - 0.05


def fit(c, wide, high, whole=False):
    """A picture of 512 in its place. One that repeats goes on round the edge, and one that is seen whole is stretched there."""
    from PIL import Image

    w, h = wide - 2 * GAP, high - 2 * GAP
    if c.shape[:2] != (h, w):
        c = np.stack([np.asarray(Image.fromarray(np.float32(c[..., k])).resize((w, h), Image.LANCZOS)) for k in range(3)], -1)
    return np.pad(c, ((GAP, GAP), (GAP, GAP), (0, 0)), mode="edge" if whole else "wrap")


def games():
    out = np.zeros((WIDE, WIDE, 3))
    for name, (x, y, w, h) in PLACES.items():
        c = globals()[name]()
        out[y:y + h, x:x + w] = c if name == "bone" else fit(c, w, h, name in ("wheel", "baize"))
    return np.clip(out, 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for name, paint_it in (("gawood", fine(wood)), ("gaboard", boards), ("galime", limed), ("games", games)):
        if a.only not in (None, name):
            continue
        rgb = paint_it()
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{name}.png")
        else:
            paint.N = len(rgb)
            (paint.OUT / f"ox_{name}.ktx2").write_bytes(paint.ktx2(rgb))
        print("ox_" + name, rgb.shape, "gives back", (rgb**2.2).mean((0, 1)).round(3))
