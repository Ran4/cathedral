"""Paint what lies, hangs and stands about in the kitchen of the Hungry Ox: two sheets of 2048 by 2048, each with many small
pictures on it, so that a fish, a loaf and an onion need one mesh between them, and the lime of its walls
and the boards of its tables and shelves.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_kitchen.py [--png DIRECTORY]

writes assets/textures/ox_kitfood.ktx2, ox_kitware.ktx2 and ox_kitlime.ktx2. `FOOD` and `WARE` in `the_kitchen.py` say where each picture lies.
"""
import argparse
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
import paint  # noqa: E402
from the_kitchen import FOOD, WARE  # noqa: E402

# The places on a sheet are counted in parts of 1024, and each part is painted with so many points.
SIDE, FINE = 1024, 2


def cloud(seed, shape, size, sharp=1.0, stretch=(1, 1)):
    """Noise that repeats, 0 to 1, in a picture of any shape. `size` is how many spots lie across its longer side, and
    `stretch` how many times as many each way: (1, 0.1) is long and upright."""
    h, w = shape
    r = np.random.default_rng(seed)
    f = np.fft.fft2(r.normal(size=shape))
    fx, fy = np.meshgrid(np.fft.fftfreq(w, 1 / w) / stretch[0] * max(shape) / w, np.fft.fftfreq(h, 1 / h) / stretch[1] * max(shape) / h)
    d = np.hypot(fx, fy)
    out = np.fft.ifft2(f * np.exp(-((d / size) ** 2) / 2) * (1 - np.exp(-((d / size * 3) ** 2)))).real
    out = (out - out.mean()) / out.std()
    return 1 / (1 + np.exp(-out * 1.7 * sharp))


def clouds(seed, shape, sizes, **more):
    return sum(cloud(seed + k, shape, s, **more) * 0.55**k for k, s in enumerate(sizes)) / sum(0.55**k for k in range(len(sizes)))


def mix(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def lit(high, deep):
    gy, gx = np.gradient(high)
    deep = deep * FINE
    return np.clip(1 + deep * (gx + 1.4 * gy), 0.35, 1.8)[..., None]


def plane(w, h):
    y, x = np.mgrid[0:h, 0:w]
    return (x + 0.5) / w, (y + 0.5) / h


def line(x, y, a, b, wide):
    """How much a stroke from a to b covers."""
    ax, ay, bx, by = *a, *b
    d2 = max((bx - ax) ** 2 + (by - ay) ** 2, 1e-12)
    t = np.clip(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / d2, 0, 1)
    return np.clip(1.5 - np.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)) / wide, 0, 1)


def cells(seed, w, h, nx, ny, jig=0.4):
    """Each point's nearest seed and how far it is from the edge between two."""
    r = np.random.default_rng(seed)
    x, y = plane(w, h)
    gx, gy = np.meshgrid(np.arange(nx), np.arange(ny))
    px, py = (gx.ravel() + 0.5 + r.uniform(-jig, jig, nx * ny)) / nx, (gy.ravel() + 0.5 + r.uniform(-jig, jig, nx * ny)) / ny
    best, second, who = np.full((h, w), 9.0), np.full((h, w), 9.0), np.zeros((h, w), int)
    for k, (a, b) in enumerate(zip(px, py)):
        dx, dy = np.abs(x - a), np.abs(y - b)
        d = np.hypot(np.minimum(dx, 1 - dx) * nx, np.minimum(dy, 1 - dy) * ny)
        near = d < best
        second = np.where(near, best, np.minimum(second, d))
        who, best = np.where(near, k, who), np.where(near, d, best)
    return who, best, second - best


# ------------------------------------------------------------------------------------------------- what one eats
def scales(x, y, nx, ny):
    """Rows of scales: the shade of each, dark at its root."""
    out, top = np.zeros_like(x), np.full_like(x, -1.0)
    for off in (0.0, 0.5):
        u, v = x * nx + off, y * ny + off
        a, b = u % 1 - 0.5, v % 1 - 0.5
        d = np.hypot((a + 0.25) * 1.1, b * 1.25)
        inside = d < 0.62
        high = np.where(inside, a + 0.6, -1)
        out = np.where(high > top, 1 - 0.55 * np.clip((d - 0.40) / 0.22, 0, 1) - 0.18 * a, out)
        top = np.maximum(top, high)
    return np.clip(out, 0.3, 1.2)


def fish(w, h, seed=1, back=(0.165, 0.195, 0.180), side=(0.43, 0.44, 0.395), belly=(0.64, 0.61, 0.535), nx=62, ny=21, bars=0.45, fin=(0.50, 0.475, 0.40)):
    """Its left side: the head is at the left edge, the back at the top."""
    x, y = plane(w, h)
    at = (h, w)
    wave = 0.05 * (cloud(seed, at, 6) - 0.5) + 0.02 * (cloud(seed + 20, at, 24) - 0.5)
    c = mix(mix(back, side, step(0.14, 0.60, y + wave)), belly, step(0.55, 0.92, y + wave))
    # Brass and lead lie along its side, and the slime on it has dried in places.
    c = mix(c, np.asarray(side) * (1.08, 0.98, 0.72), step(0.45, 0.85, clouds(seed + 21, at, (4, 13), stretch=(0.4, 1))) * step(0.30, 0.45, y) * step(0.85, 0.65, y) * 0.45)
    shade = scales(x, y, nx, ny)
    gill = 0.215 + 0.055 * np.sin(pi * np.clip((y - 0.08) / 0.84, 0, 1))
    body = step(-0.006, 0.012, x - gill)
    c = c * (1 - 0.34 * (1 - shade) * body * step(0.92, 0.55, y))[..., None] * (0.86 + 0.28 * clouds(seed + 11, at, (5, 22, 70), stretch=(0.5, 1)))[..., None]
    c = mix(c, np.asarray(back) * 0.8, bars * body * step(0.50, 0.75, cloud(seed + 1, at, 15, 1.6, (1, 0.3))) * step(0.50, 0.30, y))
    c = mix(c, np.asarray(back) * 0.6, 0.35 * np.clip(1 - np.abs(y - 0.44 - 0.04 * np.sin(x * 4)) * h / 2.0, 0, 1) * body)
    # Head: bare skin and bone, darker than the rest, with the edge of the gill and the red under it.
    head = 1 - body
    c = mix(c, c * (0.92, 0.87, 0.77) * (0.80 + 0.42 * clouds(seed + 4, at, (7, 22, 60)))[..., None], head)
    c = mix(c, (0.10, 0.075, 0.06), np.exp(-(((x - gill) * w / 3.2) ** 2)) * 0.17 * step(0.10, 0.25, y) * step(0.97, 0.85, y))
    c = mix(c, (0.34, 0.09, 0.06), np.exp(-(((x - gill - 0.007) * w / 3.5) ** 2)) * 0.16 * step(0.45, 0.6, y))
    c = mix(c, (0.14, 0.12, 0.09), np.exp(-(((x - gill + 0.055 - 0.02 * y) * w / 2.0) ** 2)) * 0.22 * step(0.3, 0.45, y))
    d = np.hypot((x - 0.100) * w, (y - 0.38) * h)
    c = mix(c, (0.52, 0.44, 0.26), np.clip(h * 0.060 - d, 0, 1))
    c = mix(c, (0.012, 0.012, 0.014), np.clip(h * 0.040 - d, 0, 1))
    c = mix(c, (0.55, 0.57, 0.56), np.clip(h * 0.010 - np.hypot((x - 0.095) * w, (y - 0.355) * h), 0, 1))
    c = mix(c, (0.10, 0.06, 0.05), line(x * w, y * h, (0, 0.56 * h), (0.060 * w, 0.64 * h), h * 0.010))
    # Its tail and the fins are laid on the last piece of it.
    tail = step(0.86, 0.90, x)
    c = mix(c, np.asarray(fin) * (0.55 + 0.6 * (0.5 + 0.5 * np.sin(y * h * 0.45 + 3 * x)))[..., None], tail * 0.9)
    wet = np.exp(-(((y - 0.33 - 0.03 * np.sin(x * 9)) * 15) ** 2)) * step(0.02, 0.1, x) * step(0.35, 0.8, cloud(seed + 9, at, 20, 1, (0.5, 1)))
    return mix(c, (0.80, 0.82, 0.79), 0.22 * wet)


def herring(w, h):
    """Hung in the smoke until it was gold."""
    return fish(w, h, 21, (0.17, 0.135, 0.085), (0.47, 0.37, 0.20), (0.62, 0.51, 0.31), 50, 12, 0.1, (0.40, 0.28, 0.14))


def loaf(w, h):
    """From above: a round loaf that was cut with a cross before it went in, with flour in its cracks."""
    x, y = plane(w, h)
    d, a = np.hypot(x - 0.5, y - 0.5) * 2, np.arctan2(y - 0.5, x - 0.5)
    base = clouds(50, (h, w), (4, 12, 40))
    c = mix((0.55, 0.39, 0.225), (0.37, 0.235, 0.125), base * 1.2 - 0.15)
    c = mix(c, (0.23, 0.125, 0.065), step(0.55, 0.95, cloud(53, (h, w), 4, 1.2)) * 0.5)
    bubble = cloud(54, (h, w), 60)
    c = c * lit(bubble, 0.35) * (0.85 + 0.3 * clouds(56, (h, w), (90,)))[..., None]
    flour = step(0.36, 0.85, clouds(57, (h, w), (4, 14, 60))) * (1 - step(0.50, 0.90, d)) * 0.72
    c = mix(c, (0.86, 0.79, 0.66), flour)
    for turn, off in ((0.35, 0.02), (0.35 + pi / 2, -0.03)):
        u, v = (x - 0.5) * cos(turn) + (y - 0.5) * sin(turn), -(x - 0.5) * sin(turn) + (y - 0.5) * cos(turn) - off
        wide = 0.036 * np.clip(1 - (np.abs(u) / 0.36) ** 2, 0, 1) * (0.8 + 0.5 * cloud(60, (h, w), 20))
        open_ = np.clip((wide - np.abs(v)) * w * 0.6, 0, 1)
        c = mix(c, mix((0.80, 0.58, 0.32), (0.62, 0.38, 0.17), cloud(61, (h, w), 50)), open_)
        c = mix(c, (0.16, 0.065, 0.025), np.exp(-(((np.abs(v) - wide) * w / 1.8) ** 2)) * (wide > 0.004) * 0.85)
    ring = np.exp(-(((d - 0.74 - 0.04 * np.sin(a * 3)) * 14) ** 2))
    c = mix(c, (0.86, 0.79, 0.66), 0.35 * ring * cloud(64, (h, w), 25))
    return c * (1 - 0.35 * step(0.8, 1.05, d))[..., None]


def crumb(w, h):
    x, y = plane(w, h)
    c = mix((0.70, 0.56, 0.37), (0.80, 0.69, 0.50), clouds(70, (h, w), (6, 30)))
    hole = step(0.70, 0.86, clouds(72, (h, w), (22, 44), sharp=1.6))
    c = mix(c, (0.44, 0.30, 0.16), hole * 0.9)
    rim = np.minimum(np.minimum(x, 1 - x), np.minimum(y, 1 - y))
    return mix((0.34, 0.16, 0.06), c, step(0.01, 0.07, rim))


def ham(w, h):
    """Round it goes across, and from the hock at the top to the thick end down: a rind that the smoke made brown, in wrinkles that go up to the
    string, and pale fat where the knife trimmed it."""
    x, y = plane(w, h)
    c = mix((0.38, 0.265, 0.165), (0.285, 0.185, 0.11), clouds(80, (h, w), (3, 8)))
    # Salt that has come out of it, and mould.
    c = mix(c, (0.56, 0.49, 0.38), step(0.50, 0.90, clouds(82, (h, w), (5, 18, 50))) * 0.45)
    c = c * lit(clouds(83, (h, w), (16, 40), stretch=(1, 0.22)), 0.55)
    round_ = step(0.35, 0.6, 0.5 + 0.5 * np.cos(2 * pi * (x - 0.3)))
    brim = y + 0.12 * (cloud(86, (h, w), 4) - 0.5)
    c = mix(c, mix((0.70, 0.58, 0.39), (0.58, 0.44, 0.27), clouds(87, (h, w), (4, 14))), step(0.62, 0.72, brim) * round_ * 0.9)
    c = mix(c, (0.30, 0.13, 0.08), np.exp(-(((brim - 0.66) * 24) ** 2)) * round_ * 0.5)
    c = mix(c, (0.13, 0.08, 0.05), step(0.30, 0.0, y) * 0.6 + step(0.55, 0.95, clouds(89, (h, w), (3, 9))) * 0.4)
    # Where it came off the pig: dark lean that has dried to leather, with fat round it and the end of the bone.
    d = np.hypot((np.abs(x - 0.27 + 0.5) % 1 - 0.5) / 0.19, (y - 0.70) / 0.23) + 0.16 * (clouds(95, (h, w), (4, 11)) - 0.5)
    lean = mix((0.170, 0.066, 0.046), (0.250, 0.108, 0.074), clouds(96, (h, w), (5, 20, 60), stretch=(0.6, 1)))
    lean = mix(lean, (0.40, 0.27, 0.18), step(0.66, 0.96, clouds(98, (h, w), (22, 60), stretch=(0.45, 1))) * 0.5) * lit(clouds(99, (h, w), (14, 50)), 0.25)
    c = mix(c, mix((0.66, 0.54, 0.36), (0.52, 0.39, 0.23), clouds(97, (h, w), (6, 30))), step(1.12, 1.02, d))
    c = mix(c, lean, step(0.90, 0.82, d))
    b = np.hypot((x - 0.285) / 0.040, (y - 0.63) / 0.036)
    return mix(mix(c, (0.43, 0.34, 0.23), step(1.05, 0.55, b) * 0.85), (0.13, 0.07, 0.045), step(0.50, 0.25, b))


def hamcut(w, h):
    x, y = plane(w, h)
    d = np.hypot(x - 0.5, y - 0.5) * 2 + 0.07 * (cloud(90, (h, w), 5) - 0.5)
    c = mix((0.25, 0.085, 0.062), (0.37, 0.155, 0.110), clouds(91, (h, w), (7, 24, 70), stretch=(1, 0.5)))
    c = mix(c, (0.56, 0.38, 0.27), step(0.60, 0.95, clouds(93, (h, w), (16, 50), stretch=(0.4, 1))) * 0.6)
    c = mix(c, (0.62, 0.50, 0.34), step(0.78, 0.86, d))
    c = mix(c, (0.38, 0.19, 0.08), step(0.93, 0.97, d))
    b = np.hypot(x - 0.56, y - 0.44) * 2
    c = mix(c, (0.52, 0.42, 0.29), 1 - step(0.11, 0.17, b))
    return mix(c, (0.17, 0.08, 0.055), 1 - step(0.04, 0.09, b))


def bacon(w, h):
    """A side of a pig, the inner side, with its length up the picture: salted, smoked and stiff. The ribs were taken out and have left their
    hollows, dark lean between them and fat that went yellow along both edges."""
    y, x = plane(w, h)
    rib = np.cos(2 * pi * (x * 9 + 0.9 * (y - 0.5) ** 2 + 0.25 * cloud(100, (h, w), 3)))
    lean = mix((0.36, 0.19, 0.125), (0.25, 0.125, 0.085), clouds(101, (h, w), (5, 20)))
    lean = lean * (1 + 0.13 * rib)[..., None]
    fat = mix((0.76, 0.66, 0.49), (0.62, 0.49, 0.32), clouds(106, (h, w), (3, 12)))
    side = np.abs(y - 0.52 + 0.05 * np.sin(x * 5)) * 2 + 0.28 * (clouds(107, (h, w), (4, 11)) - 0.5) + 0.35 * np.clip(x - 0.62, 0, 1)
    c = mix(lean, fat, step(0.38, 0.62, side))
    c = mix(c, (0.62, 0.55, 0.43), step(0.62, 0.95, clouds(103, (h, w), (4, 12))) * 0.35)
    c = mix(c, (0.27, 0.16, 0.085), np.clip(1 - np.minimum(np.minimum(x, 1 - x), np.minimum(y, 1 - y)) / 0.05, 0, 1) * 0.7)
    return c * lit(clouds(105, (h, w), (10, 30)), 0.3)


def cheese(w, h):
    """Its rind: the weave of the cloth it was pressed in, and mould."""
    x, y = plane(w, h)
    c = mix((0.64, 0.55, 0.37), (0.52, 0.41, 0.25), clouds(110, (h, w), (5, 18, 60)))
    weave = 0.93 + 0.07 * np.sign(np.sin(x * w * 1.4)) * np.sign(np.sin(y * h * 1.4))
    c = c * weave[..., None] * lit(clouds(113, (h, w), (12, 50)), 0.7)
    c = mix(c, (0.52, 0.53, 0.44), step(0.60, 0.80, clouds(115, (h, w), (7, 30, 90))) * 0.55)
    return mix(c, (0.27, 0.17, 0.08), step(0.72, 0.85, clouds(118, (h, w), (14, 60))) * 0.6)


def cheesecut(w, h):
    c = mix((0.85, 0.70, 0.40), (0.78, 0.60, 0.30), clouds(120, (h, w), (5, 30)))
    return mix(c, (0.50, 0.34, 0.14), step(0.80, 0.9, clouds(122, (h, w), (26, 60), sharp=1.4)) * 0.7)


def sausage(w, h):
    x, y = plane(w, h)
    c = mix((0.37, 0.175, 0.105), (0.25, 0.105, 0.065), clouds(130, (h, w), (6, 20)))
    c = mix(c, (0.56, 0.42, 0.30), step(0.66, 0.9, clouds(132, (h, w), (30, 60))) * 0.35)
    return c * (0.9 + 0.18 * np.sin(y * 2 * pi * 5 + 3 * cloud(134, (h, w), 5)))[..., None]


def roast(w, h):
    """Skin over the fire: brown and blistered, black where it came too near, and wet with its own fat."""
    x, y = plane(w, h)
    c = mix((0.47, 0.275, 0.135), (0.265, 0.135, 0.070), clouds(140, (h, w), (3, 9, 30)) * 1.2 - 0.1)
    who, d, edge = cells(141, w, h, 34, 17, 0.4)
    c = c * (1 + 0.16 * np.clip(1 - d * 2.2, 0, 1) * (np.random.default_rng(142).random(34 * 17) < 0.4)[who])[..., None]
    c = mix(c, (0.085, 0.045, 0.028), step(0.52, 0.88, clouds(145, (h, w), (4, 15, 50))) * 0.8)
    return mix(c, (0.66, 0.47, 0.27), step(0.70, 0.98, clouds(147, (h, w), (18, 60))) * 0.35)


def fowl(w, h):
    """Plucked skin."""
    x, y = plane(w, h)
    c = mix((0.84, 0.65, 0.47), (0.72, 0.48, 0.34), clouds(150, (h, w), (4, 14)))
    _, d, _ = cells(6, w, h, 20, 20, 0.28)
    c = c * (1 + 0.10 * np.clip(1 - d * 3.0, 0, 1))[..., None]
    c = mix(c, (0.50, 0.30, 0.22), np.clip(1 - d * 7.0, 0, 1) * 0.6)
    return mix(c, (0.62, 0.38, 0.40), step(0.60, 0.85, cloud(152, (h, w), 5)) * 0.35)


def stew(w, h):
    x, y = plane(w, h)
    c = mix((0.37, 0.29, 0.145), (0.255, 0.205, 0.095), clouds(160, (h, w), (5, 20)))
    r = np.random.default_rng(4)
    tones = ((0.60, 0.49, 0.24), (0.66, 0.58, 0.36), (0.38, 0.25, 0.15), (0.34, 0.37, 0.15), (0.44, 0.33, 0.18), (0.63, 0.56, 0.38))
    for k in range(46):
        a, b, s = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.022, 0.062)
        turn, flat = r.uniform(0, pi), r.uniform(0.5, 1.0)
        u, v = (x - a) * cos(turn) + (y - b) * sin(turn), (-(x - a) * sin(turn) + (y - b) * cos(turn)) / flat
        d = (np.abs(u) ** 3 + np.abs(v) ** 3) ** (1 / 3)
        t = np.asarray(tones[int(r.integers(len(tones)))]) * r.uniform(0.7, 1.05)
        c = mix(c, np.asarray(t) * 0.45, np.clip((s * 1.22 - d) * w * 0.30, 0, 1) * 0.55)
        c = mix(c, t, np.clip((s - d) * w * 0.35, 0, 1) * r.uniform(0.40, 0.95))
    for k in range(60):
        a, b, s = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.006, 0.022)
        d = np.hypot(x - a, y - b)
        c = mix(c, (0.62, 0.52, 0.27), np.exp(-(((d - s) * w / 0.9) ** 2)) * 0.12)
    return c


def cabbage(w, h):
    """One leaf. Its stalk is in the middle of the lower edge."""
    x, y = plane(w, h)
    c = mix((0.47, 0.53, 0.40), (0.30, 0.375, 0.27), clouds(170, (h, w), (3, 12, 40)))
    u, v = x - 0.5, 1 - y
    vein = np.clip(1.2 - np.abs(u) * w / (3.0 + 16 * (1 - v) ** 2), 0, 1)
    for k in range(7):
        foot = 0.05 + 0.115 * k
        for s in (-1, 1):
            along = np.clip(s * u, 0, 1)
            at = foot + along * 0.95 + 0.9 * along**2 + 0.02 * np.sin(along * 25 + k)
            vein = np.maximum(vein, np.clip(1.25 - np.abs(v - at) * h / (4.2 - 5.6 * along), 0, 1) * (s * u > 0) * (1 - step(0.34, 0.49, along)))
    who, _, edge = cells(8, w, h, 15, 15)
    fine = np.clip(1 - edge * 6, 0, 1)
    c = mix(c, (0.55, 0.61, 0.45), fine * 0.28)
    c = c * (0.88 + 0.22 * np.clip(edge * 2, 0, 1))[..., None]
    c = mix(c, (0.76, 0.78, 0.63), vein * 0.85)
    rim = np.maximum(np.abs(u) * 2, np.abs(y - 0.5) * 2)
    return mix(c, (0.44, 0.38, 0.17), step(0.80, 1.0, rim + 0.25 * (cloud(173, (h, w), 12) - 0.5)) * 0.5)


def onion(w, h):
    """Round it goes across, and from the neck at the top to the root: dry skin, as thin as paper."""
    x, y = plane(w, h)
    vein = cloud(180, (h, w), 30, 1.0, (1, 0.06))
    c = mix((0.70, 0.50, 0.265), (0.58, 0.375, 0.18), clouds(181, (h, w), (3, 9)))
    c = c * (0.90 + 0.18 * vein)[..., None]
    c = mix(c, (0.78, 0.62, 0.38), step(0.35, 1.0, cloud(183, (h, w), 3, 1.0, (1, 0.5))) * 0.4)
    c = mix(c, (0.47, 0.33, 0.18), 1 - step(0.02, 0.18, y))
    return mix(c, (0.36, 0.27, 0.17), step(0.90, 0.98, y))


def turnip(w, h):
    x, y = plane(w, h)
    c = mix((0.47, 0.27, 0.32), (0.80, 0.75, 0.62), step(0.28, 0.58, y + 0.15 * (cloud(190, (h, w), 8) - 0.5)))
    c = c * (0.80 + 0.35 * clouds(191, (h, w), (12, 40)))[..., None]
    c = mix(c, (0.34, 0.24, 0.15), step(0.66, 0.82, clouds(193, (h, w), (9, 40), stretch=(0.5, 1.6))) * 0.65)
    return mix(c, (0.38, 0.36, 0.15), 1 - step(0.02, 0.10, y))


def carrot(w, h):
    """Along it goes down. In those days they were pale, or yellow, or purple."""
    x, y = plane(w, h)
    c = mix((0.80, 0.70, 0.46), (0.66, 0.53, 0.29), clouds(200, (h, w), (5, 24)))
    ring = np.exp(-(((y * 15 + 1.5 * cloud(201, (h, w), 5)) % 1 - 0.5) * 7) ** 2)
    c = c * (1 - 0.28 * ring * step(0.45, 0.6, cloud(202, (h, w), 9)))[..., None]
    return mix(c, (0.33, 0.24, 0.15), step(0.62, 0.85, clouds(203, (h, w), (7, 30))) * 0.5)


def leek(w, h):
    """The white end is down."""
    x, y = plane(w, h)
    c = mix((0.27, 0.36, 0.20), (0.54, 0.60, 0.35), step(0.10, 0.45, y))
    c = mix(c, (0.86, 0.87, 0.74), step(0.38, 0.60, y))
    rib = 0.5 + 0.5 * np.sin(x * 2 * pi * 20)
    c = c * (0.93 + 0.14 * rib * (1 - y) ** 2 + 0.05 * cloud(210, (h, w), 20, 1, (1, 0.1)))[..., None]
    return mix(c, (0.48, 0.38, 0.22), step(0.96, 0.995, y) + 0.07 * step(0.7, 0.9, cloud(211, (h, w), 12)))


def apple(w, h):
    x, y = plane(w, h)
    c = mix((0.56, 0.58, 0.27), (0.62, 0.53, 0.25), clouds(219, (h, w), (3, 9)))
    c = mix(c, (0.50, 0.20, 0.13), step(0.50, 0.95, cloud(220, (h, w), 2, 1.0) * 0.85 + 0.15 * cloud(221, (h, w), 30, 1, (1, 0.15))) * 0.8)
    c = mix(c, (0.72, 0.68, 0.42), step(0.82, 0.9, cloud(222, (h, w), 55)) * 0.4)
    c = mix(c, (0.33, 0.24, 0.13), step(0.80, 0.9, clouds(223, (h, w), (6, 20))) * 0.6)
    return mix(c, (0.28, 0.22, 0.10), 1 - step(0.02, 0.10, y))


def dough(w, h):
    """Smooth as skin, a little yellower where it is thin, and dusted with flour that lies in the small wrinkles."""
    c = mix((0.84, 0.775, 0.64), (0.81, 0.735, 0.59), clouds(230, (h, w), (2, 5)))
    c = c * lit(cloud(232, (h, w), 9, 0.8), 0.14) * lit(clouds(234, (h, w), (40, 110)), 0.05)
    dust = step(0.42, 0.95, clouds(233, (h, w), (4, 14, 60)))
    return mix(c, (0.93, 0.905, 0.85), dust * 0.38)


def bark(w, h, seed=240, a=(0.315, 0.275, 0.225), b=(0.075, 0.062, 0.050)):
    """Oak: ridges along the log, which goes up. They part and meet again, with deep furrows between, and lichen here and there."""
    x, y = plane(w, h)
    furrow = lambda k, size, wide, long=0.13: np.exp(-(((cloud(seed + k, (h, w), size, 1.0, (1, long)) - 0.5) / wide) ** 2))
    deep = np.maximum(furrow(0, 11, 0.085), 0.75 * furrow(1, 21, 0.075))
    deep = np.maximum(deep, 0.40 * furrow(2, 26, 0.060, 1.4))
    high = np.clip(1 - deep, 0, 1) * (0.80 + 0.35 * clouds(seed + 3, (h, w), (40, 110), stretch=(1, 0.4)))
    c = mix(b, a, high) * (0.72 + 0.55 * clouds(seed + 4, (h, w), (6, 30, 90)))[..., None] * lit(high, 0.9)
    return mix(c, (0.36, 0.38, 0.30), step(0.62, 0.84, clouds(seed + 6, (h, w), (4, 25, 80))) * 0.35 * high)


def birch(w, h):
    """White, with the short dark lines that go round it, and grey where it was rubbed."""
    x, y = plane(w, h)
    c = mix((0.66, 0.62, 0.55), (0.48, 0.43, 0.36), clouds(260, (h, w), (4, 14, 40), stretch=(0.5, 1)))
    dash = cloud(263, (h, w), 60, 1.2, (0.16, 1))
    c = mix(c, (0.16, 0.13, 0.11), step(0.72, 0.84, dash) * 0.8)
    return mix(c, (0.13, 0.11, 0.095), step(0.80, 0.92, cloud(265, (h, w), 5, 1.2)) * 0.8)


def split(w, h):
    """Wood that was split and drawn smooth by many hands: the fibres go along it."""
    x, y = plane(w, h)
    f = clouds(270, (h, w), (50, 130), stretch=(0.03, 1))
    c = mix((0.66, 0.55, 0.41), (0.50, 0.385, 0.26), f * 1.1)
    c = mix(c, (0.33, 0.24, 0.16), step(0.74, 0.86, cloud(273, (h, w), 26, 1.5, (0.06, 1))) * 0.5)
    return mix(c, (0.40, 0.33, 0.25), step(0.5, 0.9, clouds(274, (h, w), (3, 9))) * 0.5)


def endgrain(w, h):
    x, y = plane(w, h)
    d = np.hypot(x - 0.47, y - 0.53) * 2 + 0.03 * (cloud(280, (h, w), 5) - 0.5)
    a = np.arctan2(y - 0.53, x - 0.47)
    ring = 0.5 + 0.5 * np.sin(d * 2 * pi * 11 + 1.2 * np.sin(a * 2))
    c = mix((0.73, 0.55, 0.34), (0.50, 0.32, 0.17), ring * 0.7 * step(0.05, 0.3, d) + 0.25 * cloud(281, (h, w), 40))
    c = mix(c, (0.42, 0.25, 0.13), (1 - step(0.30, 0.46, d)) * 0.5)
    for k, at in enumerate((0.5, 1.9, 2.9, 4.1, 5.4)):
        long = (0.9, 0.55, 0.75, 0.5, 0.65)[k]
        off = np.angle(np.exp(1j * (a - at - 0.08 * np.sin(d * 9))))
        c = mix(c, (0.13, 0.075, 0.045), np.clip(1.6 - np.abs(off) * d * w / 4.0, 0, 1) * (d < long) * (d > 0.05))
    return mix(c, (0.16, 0.12, 0.09), step(0.90, 0.95, d))


def garlic(w, h):
    x, y = plane(w, h)
    rib = 0.5 + 0.5 * np.cos(x * 2 * pi * 8)
    c = mix((0.84, 0.80, 0.72), (0.62, 0.53, 0.50), (1 - rib) * 0.7 + 0.3 * cloud(290, (h, w), 14))
    c = mix(c, (0.52, 0.34, 0.40), step(0.55, 0.9, cloud(291, (h, w), 30, 1, (1, 0.1))) * 0.45)
    return mix(c, (0.50, 0.40, 0.27), 1 - step(0.02, 0.2, y))


def herb(w, h):
    """Dry leaves on their stalks, one over the other."""
    x, y = plane(w, h)
    r = np.random.default_rng(12)
    c = np.broadcast_to(np.array((0.10, 0.11, 0.055)), (h, w, 3)).copy()
    for k in range(420):
        a, b, s, turn = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.016, 0.042), r.normal(pi / 2, 0.8)
        dx, dy = (x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5
        u, v = dx * cos(turn) + dy * sin(turn), -dx * sin(turn) + dy * cos(turn)
        inside = np.clip((1 - (u / s) ** 2 - np.abs(v) / (s * 0.40)) * 4, 0, 1)
        t = mix((0.30, 0.36, 0.17), (0.52, 0.48, 0.26), np.full((h, w), r.uniform(0, 1))) * r.uniform(0.35 + 0.5 * k / 420, 1.1)
        t = t * (1 - 0.3 * np.exp(-((v * w / 0.9) ** 2)))[..., None]
        c = c * (1 - inside[..., None]) + t * inside[..., None]
    return c


def block(w, h):
    """A butcher's block from above: end grain that forty years of cleavers have beaten grey and hollow, with scraped fat in the cuts and old blood in the cracks."""
    x, y = plane(w, h)
    d = np.hypot(x - 0.42, y - 0.56) * 2
    ring = 0.5 + 0.5 * np.sin(d * 2 * pi * 17 + 3 * cloud(300, (h, w), 5))
    c = mix((0.53, 0.445, 0.335), (0.41, 0.335, 0.245), ring * 0.25 + 0.75 * clouds(301, (h, w), (6, 25, 90)))
    c = mix(c, (0.62, 0.555, 0.45), step(0.45, 0.90, clouds(306, (h, w), (4, 15, 60))) * 0.5)
    c = mix(c, (0.235, 0.135, 0.100), step(0.56, 0.84, clouds(303, (h, w), (5, 14, 50))) * 0.45)
    r = np.random.default_rng(9)
    for k in range(430):
        # The cleaver falls the way he stands, now from the one side and now from the other.
        a, b, turn, long = *np.clip(r.normal(0.5, 0.20, 2), 0.04, 0.96), r.normal(0.5, 0.30) + (pi / 2 if k % 3 == 0 else 0), r.uniform(0.04, 0.17)
        q = (a + long * cos(turn), b + long * sin(turn))
        s = line(x * w, y * h, (a * w, b * h), (q[0] * w, q[1] * h), r.uniform(0.7, 1.5))
        c = c * (1 - 0.60 * s * r.uniform(0.3, 1))[..., None] + (0.05 * np.roll(s, 2, 0))[..., None]
    for turn, off in ((0.9, 0.1), (2.6, -0.14)):
        v = -(x - 0.5) * sin(turn) + (y - 0.5) * cos(turn) - off + 0.02 * np.sin(x * 20) + 0.03 * (cloud(307, (h, w), 9) - 0.5)
        c = c * (1 - 0.80 * np.clip(1.5 - np.abs(v) * w / 1.8, 0, 1))[..., None]
    return c * (1 - 0.30 * step(0.72, 1.0, np.hypot(x - 0.5, y - 0.5) * 2))[..., None]


def stock(w, h):
    """Dried cod, split and as hard as a board: the colour of old cream, in long flakes, with a dark line where the spine was."""
    x, y = plane(w, h)
    c = mix((0.60, 0.49, 0.31), (0.43, 0.33, 0.19), clouds(310, (h, w), (4, 12), stretch=(0.4, 1)))
    c = c * lit(clouds(311, (h, w), (16, 40), stretch=(0.25, 1)), 0.3)
    c = mix(c, (0.36, 0.27, 0.17), np.exp(-(((y - 0.5) * 22) ** 2)) * 0.55)
    c = mix(c, (0.50, 0.38, 0.22), np.clip(np.abs(y - 0.5) * 2 - 0.72, 0, 1) * 2.0)
    return mix(c, (0.40, 0.30, 0.18), step(0.60, 0.95, clouds(313, (h, w), (4, 12))) * 0.35)


def ash(w, h):
    """White and grey and as light as flour, with what went out in it."""
    x, y = plane(w, h)
    c = mix((0.70, 0.68, 0.65), (0.50, 0.48, 0.455), clouds(320, (h, w), (4, 12, 40), stretch=(0.5, 1)))
    c = c * lit(clouds(323, (h, w), (26, 70), stretch=(0.5, 1)), 0.34)
    grit = step(0.70, 0.84, cloud(325, (h, w), 60, 1.2, (0.5, 1)))
    return mix(c, (0.20, 0.185, 0.17), grit * 0.62)


def straw(w, h):
    """The stalks of a broom, along it."""
    r = np.random.default_rng(15)
    x, y = plane(w, h)
    c = np.broadcast_to(np.array((0.13, 0.085, 0.045)), (h, w, 3)).copy()
    for k in range(240):
        a, slant, wide = r.uniform(0, 1), r.normal(0, 0.05), r.uniform(0.9, 2.2)
        v = ((x - a - slant * (y - 0.5) + 0.5) % 1 - 0.5) * w
        t = np.asarray(((0.62, 0.46, 0.24), (0.50, 0.34, 0.16), (0.70, 0.55, 0.32))[int(r.integers(3))]) * r.uniform(0.35, 1.0) * (0.5 + 0.55 * k / 240)
        m = np.clip(wide - np.abs(v), 0, 1)
        c = mix(c, t, m) * (1 - 0.25 * m * np.clip(v / wide, -1, 1))[..., None]
    return c


# ------------------------------------------------------------------------------------------------- what one eats from
def rings(w, h, count, seed):
    """The marks of the fingers on thrown clay."""
    x, y = plane(w, h)
    return 0.5 + 0.5 * np.sin(2 * pi * (y * count + 0.5 * cloud(seed, (h, w), 3) + 0.05 * np.sin(x * 2 * pi)))


def glazed(w, h, seed, clay, glaze, deep, runs):
    """A jug, round it and from its lip down. Lead glaze over the shoulder has run as it liked."""
    x, y = plane(w, h)
    body = mix(clay, np.asarray(clay) * 0.66, 0.16 * rings(w, h, 9, seed) + 0.7 * clouds(seed + 1, (h, w), (4, 14, 60), stretch=(1.4, 1)))
    edge = runs + 0.10 * np.sin(x * 2 * pi + seed) + 0.16 * (cloud(seed + 3, (h, w), 5, 1.0, (1, 0.3)) - 0.5) + 0.06 * step(0.50, 0.95, cloud(seed + 4, (h, w), 16, 1.2, (1, 0.02)))
    on = step(-0.05, 0.03, edge - y) * (1 - 0.6 * step(0.60, 0.95, clouds(seed + 6, (h, w), (4, 9))))
    thick = np.exp(-(((edge - y) * 30) ** 2)) * on * 0.6
    c = mix(glaze, deep, clouds(seed + 5, (h, w), (4, 13, 45), stretch=(1.0, 0.7)) * 1.3 - 0.15 + 0.55 * thick)
    c = mix(c, np.asarray(deep) * 0.35, step(0.80, 0.95, cloud(seed + 8, (h, w), 50)) * 0.35)
    c = c * (0.94 + 0.09 * rings(w, h, 9, seed))[..., None]
    shine = np.exp(-(((x - 0.28 - 0.01 * np.sin(y * 30)) * 30) ** 2)) + 0.6 * np.exp(-(((x - 0.74) * 40) ** 2))
    c = mix(c, (0.95, 0.90, 0.78), shine * 0.34 * (0.5 + 0.5 * cloud(seed + 9, (h, w), 20)))
    out = mix(body, c, on)
    return mix(out, (0.13, 0.095, 0.07), step(0.93, 1.0, y) * 0.5 + 0.22 * step(0.55, 1.0, clouds(seed + 11, (h, w), (4, 9))))


def glaze(w, h):
    return glazed(w, h, 400, (0.58, 0.415, 0.30), (0.34, 0.215, 0.095), (0.155, 0.090, 0.045), 0.46)


def green(w, h):
    return glazed(w, h, 420, (0.66, 0.56, 0.43), (0.33, 0.37, 0.17), (0.14, 0.17, 0.085), 0.40)


def soot(w, h):
    """A pot that has stood in the embers: black at its foot and up one side, red clay at its neck."""
    x, y = plane(w, h)
    c = mix((0.47, 0.295, 0.205), (0.31, 0.185, 0.125), 0.12 * rings(w, h, 9, 440) + 0.6 * clouds(441, (h, w), (7, 30), stretch=(2.6, 1)))
    lick = y + 0.18 * np.sin(x * 2 * pi + 0.6) + 0.30 * (clouds(443, (h, w), (6, 20), stretch=(1, 0.35)) - 0.5)
    c = mix(c, (0.060, 0.050, 0.045), step(0.30, 0.72, lick) * 0.96)
    c = mix(c, (0.30, 0.255, 0.215), step(0.66, 0.84, clouds(446, (h, w), (12, 50))) * 0.35)
    return mix(c, (0.50, 0.30, 0.13), np.clip(cloud(448, (h, w), 26, 2.0, (1, 0.08)) * 3 - 2.35, 0, 0.5) * (1 - step(0.3, 0.6, y)))


def buff(w, h):
    """Grey ware, unglazed, with salt and ash on it."""
    x, y = plane(w, h)
    c = mix((0.475, 0.415, 0.335), (0.345, 0.295, 0.230), 0.13 * rings(w, h, 9, 460) + 0.45 * clouds(461, (h, w), (6, 30), stretch=(2.6, 1)))
    c = mix(c, (0.52, 0.37, 0.25), step(0.55, 0.9, cloud(463, (h, w), 3, stretch=(2.6, 1))) * 0.30)
    return mix(c, (0.25, 0.20, 0.16), step(0.80, 0.95, cloud(464, (h, w), 60)) * 0.30 + step(0.55, 1.0, clouds(465, (h, w), (3, 7))) * 0.25)


def slip(w, h):
    """A dish from above: red clay with a glaze of lead that went brown and honey in the kiln, rings where the potter's fingers went, and worn by many spoons."""
    x, y = plane(w, h)
    d = np.hypot(x - 0.5, y - 0.5) * 2
    c = mix((0.40, 0.265, 0.155), (0.30, 0.190, 0.105), clouds(480, (h, w), (4, 16, 50)))
    ring = 0.5 + 0.5 * np.sin(d * 46 + 2.0 * cloud(481, (h, w), 3))
    c = c * (0.90 + 0.16 * ring)[..., None]
    c = mix(c, (0.38, 0.34, 0.13), step(0.50, 0.85, cloud(483, (h, w), 4)) * 0.22)
    bare = step(0.52, 0.72, clouds(482, (h, w), (7, 30)) + 0.30 * np.clip(0.55 - d, 0, 1) + 0.5 * step(0.93, 0.97, d))
    c = mix(c, (0.50, 0.31, 0.20), bare * 0.40)
    c = mix(c, (0.17, 0.10, 0.06), step(0.60, 1.0, clouds(484, (h, w), (5, 14))) * 0.35)
    r = np.random.default_rng(8)
    for k in range(40):
        t, b, long = r.uniform(0, 2 * pi), r.uniform(0, 0.25), r.uniform(0.05, 0.2)
        p = (0.5 + b * cos(t), 0.5 + b * sin(t))
        q = (p[0] + long * cos(t + 1), p[1] + long * sin(t + 1))
        c = mix(c, (0.66, 0.48, 0.32), line(x * w, y * h, (p[0] * w, p[1] * h), (q[0] * w, q[1] * h), 0.5) * 0.30)
    return c


def wood(w, h):
    """A turned plate from above, of beech or ash: the grain goes straight across it, and knives have been at it."""
    x, y = plane(w, h)
    d = np.hypot(x - 0.5, y - 0.5) * 2
    grain = clouds(500, (h, w), (40, 120), stretch=(1, 0.03))
    c = mix((0.72, 0.61, 0.45), (0.58, 0.46, 0.315), grain * 1.1)
    c = mix(c, (0.47, 0.36, 0.245), step(0.30, 1.0, clouds(503, (h, w), (3, 9, 40))) * 0.45)
    c = c * (0.97 + 0.04 * np.sin(d * 2 * pi * 24))[..., None]
    r = np.random.default_rng(18)
    for k in range(90):
        t, b, turn, long = r.uniform(0, 2 * pi), 0.33 * r.random() ** 0.6, r.normal(0.7, 0.5), r.uniform(0.04, 0.22)
        p = (0.5 + b * cos(t), 0.5 + b * sin(t))
        q = (p[0] + long * cos(turn), p[1] + long * sin(turn))
        c = c * (1 - 0.25 * line(x * w, y * h, (p[0] * w, p[1] * h), (q[0] * w, q[1] * h), 0.5) * r.uniform(0.3, 1))[..., None]
    return c * (1 - 0.22 * np.exp(-(((d - 0.80) * 22) ** 2)))[..., None]


def pewter(w, h):
    """Dull grey metal from above, with the light lying on it in two fans as it does on what was turned."""
    x, y = plane(w, h)
    d, a = np.hypot(x - 0.5, y - 0.5) * 2, np.arctan2(y - 0.5, x - 0.5)
    fan = np.exp(-((np.angle(np.exp(1j * (a - 0.9))) * 1.7) ** 2)) + 0.8 * np.exp(-((np.angle(np.exp(1j * (a - 0.9 - pi))) * 1.9) ** 2)) + 0.35 * np.exp(-((np.angle(np.exp(1j * (a + 0.9))) * 2.5) ** 2))
    c = mix((0.235, 0.222, 0.195), (0.50, 0.475, 0.415), fan * (0.80 + 0.07 * np.sin(d * 130)) * 0.80)
    c = mix(c, (0.20, 0.19, 0.17), step(0.50, 0.85, clouds(520, (h, w), (5, 18, 60))) * 0.6)
    r = np.random.default_rng(28)
    for k in range(70):
        t, b, turn, long = r.uniform(0, 2 * pi), 0.36 * r.random() ** 0.6, r.uniform(0, pi), r.uniform(0.03, 0.2)
        p = (0.5 + b * cos(t), 0.5 + b * sin(t))
        q = (p[0] + long * cos(turn), p[1] + long * sin(turn))
        c = mix(c, (0.60, 0.57, 0.50), line(x * w, y * h, (p[0] * w, p[1] * h), (q[0] * w, q[1] * h), 0.45) * r.uniform(0.15, 0.5))
    return c * (1 - 0.35 * np.exp(-(((d - 0.76) * 24) ** 2)) + 0.25 * np.exp(-(((d - 0.965) * 30) ** 2)))[..., None]


def wicker(w, h):
    """Rods in and out round upright stakes."""
    x, y = plane(w, h)
    stakes, rows = 16, 16
    row = np.floor(y * rows).astype(int)
    phase = np.cos(pi * (x * stakes + row))
    v = (y * rows) % 1
    r = np.random.default_rng(31)
    tone = r.uniform(0.72, 1.15, (rows, 8))[row, (np.floor(x * 8 + row * 0.37).astype(int)) % 8]
    round_ = np.sqrt(np.clip(1 - (2 * v - 1) ** 2, 0, 1))
    c = mix((0.36, 0.235, 0.125), (0.66, 0.475, 0.27), 0.25 + 0.55 * clouds(530, (h, w), (20, 60), stretch=(0.15, 1))) * (tone * (0.28 + 0.78 * round_) * (0.60 + 0.42 * phase))[..., None]
    stake = np.sqrt(np.clip(1 - ((((x * stakes) % 1) - 0.5) / 0.20) ** 2, 0, 1))
    return np.where(((phase < -0.55) & (stake > 0))[..., None], np.array((0.34, 0.225, 0.13)) * (0.35 + 0.6 * stake)[..., None], c)


def border(w, h):
    """The plaited brim of a basket."""
    x, y = plane(w, h)
    u = x * 22 + 0.9 * np.sin(y * pi)
    round_ = np.sqrt(np.clip(1 - (2 * (u % 1) - 1) ** 2, 0, 1))
    across = np.sqrt(np.clip(1 - (2 * y - 1) ** 2, 0, 1))
    return mix((0.34, 0.215, 0.11), (0.64, 0.455, 0.26), cloud(540, (h, w), 40)) * ((0.30 + 0.75 * round_) * (0.45 + 0.6 * across))[..., None]


def weave(w, h, n, m, seed, a, b):
    x, y = plane(w, h)
    p, q = x * n, y * m
    over = (np.floor(p) + np.floor(q)) % 2
    round_ = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    r = np.random.default_rng(seed)
    warp, weft = r.uniform(0.84, 1.1, n)[np.floor(p).astype(int) % n], r.uniform(0.84, 1.1, m)[np.floor(q).astype(int) % m]
    shade = np.where(over > 0, (0.84 + 0.17 * round_(p)) * warp ** 0.6, (0.81 + 0.17 * round_(q)) * weft ** 0.6)
    return mix(a, b, clouds(seed + 1, (h, w), (6, 30))) * shade[..., None]


def linen(w, h, seed, a, b, creases=0.5):
    """Threads of uneven thickness both ways, soft creases where it was folded, and what did not come out in the wash."""
    x, y = plane(w, h)
    r = np.random.default_rng(seed)
    warp, weft = r.normal(0, 1, w), r.normal(0, 1, h)
    soft = lambda v: (v + np.roll(v, 1)) / 1.41
    thread = 0.014 * soft(warp)[None] + 0.018 * soft(weft)[:, None] + 0.045 * r.normal(0, 1, (h, w))
    c = mix(a, b, 0.15 + 0.7 * clouds(seed + 1, (h, w), (2, 5))) * (1 + thread)[..., None]
    fold = np.zeros((h, w))
    for at, how in ((0.27, 1.0), (0.52, -0.8), (0.76, 0.9)):
        d = (y - at - 0.006 * np.sin(9 * x)) * 60
        fold += how * d * np.exp(-d * d)
    for at, how in ((0.34, 0.8), (0.68, -0.9)):
        d = (x - at - 0.005 * np.sin(7 * y)) * 60
        fold += how * d * np.exp(-d * d)
    rumple = cloud(seed + 5, (h, w), 9, 1.0, (1, 0.5)) - 0.5
    return c * (1 + creases * (0.13 * fold + 0.22 * rumple))[..., None]


def towel(w, h):
    """Linen with brown stripes near its ends, washed until they nearly went."""
    x, y = plane(w, h)
    c = linen(w, h, 550, (0.84, 0.79, 0.69), (0.74, 0.68, 0.56))
    for at, wide in ((0.10, 0.016), (0.135, 0.006), (0.165, 0.016), (0.835, 0.016), (0.865, 0.006), (0.90, 0.016)):
        c = mix(c, c * (0.66, 0.56, 0.47), np.clip((wide - np.abs(y - at)) * h, 0, 1) * (0.55 + 0.35 * cloud(551, (h, w), 20)))
    c = mix(c, c * (0.82, 0.72, 0.55), step(0.55, 1.0, clouds(553, (h, w), (3, 6))) * 0.5)
    return c * (1 - 0.25 * np.exp(-((np.minimum(x, 1 - x) * w / 3) ** 2)))[..., None]


def apron(w, h):
    """An apron, or a cloth that lies over dough. What hands wiped off on it is in the middle of it."""
    x, y = plane(w, h)
    c = linen(w, h, 560, (0.78, 0.72, 0.61), (0.67, 0.60, 0.485), 0.6)
    lap = np.exp(-(((x - 0.5) / 0.30) ** 2) - ((y - 0.45) / 0.28) ** 2)
    c = mix(c, c * (0.70, 0.60, 0.46), lap * (0.30 + 0.6 * clouds(561, (h, w), (3, 7))))
    return mix(c, c * (0.62, 0.45, 0.33), step(0.72, 1.0, clouds(563, (h, w), (4, 9))) * 0.35)


def sacking(w, h):
    c = linen(w, h, 570, (0.60, 0.49, 0.34), (0.49, 0.385, 0.25), 0.5) * (0.90 + 0.10 * weave(w, h, 64, 64, 575, (1, 1, 1), (1, 1, 1)))
    c = mix(c, c * (0.62, 0.56, 0.50), step(0.5, 1.0, clouds(571, (h, w), (3, 7))) * 0.25)
    return mix(c, (0.80, 0.74, 0.62), step(0.62, 1.0, clouds(573, (h, w), (3, 8))) * 0.25)


def leather(w, h):
    c = mix((0.36, 0.205, 0.11), (0.19, 0.095, 0.05), clouds(580, (h, w), (4, 14, 40)))
    crease = np.abs(clouds(583, (h, w), (9, 22)) - 0.5) * 2
    return c * np.clip(0.5 + crease * 5, 0, 1)[..., None] * lit(cloud(585, (h, w), 40), 1.0)


def rope(w, h):
    """Three strands laid together. It goes up."""
    x, y = plane(w, h)
    u = (x * 2 + y * 8) % 1
    round_ = np.sqrt(np.clip(1 - (2 * u - 1) ** 2, 0, 1))
    hair = 0.75 + 0.4 * cloud(590, (h, w), 40, 1.3, (1, 0.5))
    return mix((0.47, 0.345, 0.20), (0.68, 0.54, 0.35), cloud(591, (h, w), 12)) * ((0.25 + 0.8 * round_) * hair)[..., None]


def blade(w, h):
    """Steel that is whetted now and then: bright along its edge, which is at the right."""
    x, y = plane(w, h)
    c = mix((0.24, 0.235, 0.225), (0.36, 0.355, 0.345), clouds(600, (h, w), (8, 40), stretch=(1, 0.3)))
    c = mix(c, (0.34, 0.20, 0.12), step(0.66, 0.84, clouds(602, (h, w), (8, 40))) * 0.6)
    return mix(c, (0.80, 0.79, 0.76), step(0.84, 0.95, x + 0.05 * (cloud(604, (h, w), 20) - 0.5)) * 0.75)


def steel(w, h):
    """The inside of an iron pan that sees fat and sand every day."""
    x, y = plane(w, h)
    d = np.hypot(x - 0.5, y - 0.5) * 2
    c = mix((0.24, 0.215, 0.19), (0.40, 0.375, 0.34), clouds(610, (h, w), (6, 30)) * (1 - 0.6 * d))
    c = mix(c, (0.28, 0.15, 0.075), step(0.55, 0.95, clouds(612, (h, w), (4, 12))) * 0.5)
    return c * (0.95 + 0.03 * np.sin(d * 90))[..., None]


def tinned(w, h):
    """Copper with tin on it, where it holds food. At the edge and where the ladle goes the red shows."""
    x, y = plane(w, h)
    d, a = np.hypot(x - 0.5, y - 0.5) * 2, np.arctan2(y - 0.5, x - 0.5)
    fan = np.exp(-((np.angle(np.exp(1j * (a - 0.7))) * 1.6) ** 2)) + 0.6 * np.exp(-((np.angle(np.exp(1j * (a + 2.3))) * 2.0) ** 2))
    c = mix((0.27, 0.25, 0.225), (0.50, 0.47, 0.43), fan * 0.7 + 0.25 * clouds(620, (h, w), (8, 40)))
    c = mix(c, (0.42, 0.22, 0.125), step(0.45, 1.05, clouds(622, (h, w), (5, 20)) + 0.35 * step(0.85, 1.0, d)) * 0.8)
    return mix(c, (0.18, 0.13, 0.10), step(0.68, 0.88, clouds(625, (h, w), (7, 30))) * 0.5)


def stave(w, h):
    """The side of a tub or a cask: staves beside each other, wet and dark at the foot."""
    x, y = plane(w, h)
    n = 14
    r = np.random.default_rng(41)
    who = np.floor(x * n).astype(int) % n
    tone = r.uniform(0.74, 1.12, n)[who]
    grain = clouds(630, (h, w), (40, 110), stretch=(1, 0.05))
    c = mix((0.54, 0.40, 0.255), (0.33, 0.225, 0.13), grain * 1.2 - 0.1) * tone[..., None]
    joint = np.abs((x * n) % 1 - 0.5) * 2
    c = c * (1 - 0.72 * step(0.90, 0.985, joint))[..., None]
    c = mix(c, c * 0.45, step(0.55, 0.95, y + 0.2 * (cloud(633, (h, w), 9) - 0.5)) * 0.8)
    c = mix(c, (0.15, 0.10, 0.07), step(0.70, 0.86, clouds(634, (h, w), (6, 30), stretch=(1, 0.4))) * 0.45)
    for at in (0.14, 0.40, 0.84):
        # Rust has run from the hoops.
        c = mix(c, (0.20, 0.10, 0.055), np.exp(-(np.clip(y - at, 0, 1) * 15)) * (y > at - 0.02) * (0.2 + 0.5 * cloud(636, (h, w), 30, 1.3, (1, 0.05))))
    return c


def down(w, h):
    """Feathers on a heap, from above: white and cream, a few grey ones, each with its quill and its own shade on those below."""
    x, y = np.meshgrid((np.arange(w * 3) + 0.5) / w / 3, (np.arange(h * 6) + 0.5) / h / 6)
    c = np.full(x.shape + (3,), 0.55) * (1, 0.92, 0.82)
    r = np.random.default_rng(77)
    for _ in range(620):
        a, b, t, long = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0, 2 * pi), r.uniform(0.045, 0.10)
        u, v = (x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5
        u, v = (u * np.cos(t) + v * np.sin(t)) / long, (-u * np.sin(t) + v * np.cos(t)) / long
        v = v - r.uniform(-0.5, 0.5) * u**2
        wide = 0.30 * np.sqrt(np.clip(1 - u**2, 0, 1)) * (1 + 0.25 * u)
        on = np.clip((wide - np.abs(v)) * 9, 0, 1)
        colour = np.array([(0.86, 0.81, 0.72), (0.80, 0.73, 0.62), (0.74, 0.69, 0.62), (0.50, 0.42, 0.34)][r.choice(4, p=(0.45, 0.3, 0.17, 0.08))])
        shade = (0.80 + 0.20 * np.clip(1 - np.abs(v) / 0.3, 0, 1) + 0.05 * np.sin(u * 60 + np.abs(v) * 40)) * (1 - 0.25 * np.exp(-((v * 22) ** 2)))
        c = mix(c * (1 - 0.13 * np.clip((wide + 0.16 - np.abs(v)) * 6, 0, 1))[..., None], colour * shade[..., None], on)
    return c.reshape(h, 6, w, 3, 3).mean((1, 3))


def raw(w, h):
    """A hen that was plucked and never saw the fire: pale, yellow over the fat and blue where the skin is thin."""
    x, y = plane(w, h)
    c = mix((0.84, 0.76, 0.62), (0.76, 0.63, 0.52), clouds(350, (h, w), (3, 12)))
    c = mix(c, (0.60, 0.55, 0.55), step(0.55, 0.85, cloud(351, (h, w), 4)) * 0.35)
    _, d, _ = cells(6, w, h, 24, 24, 0.28)
    c = c * (1 + 0.08 * np.clip(1 - d * 3.0, 0, 1))[..., None]
    c = mix(c, (0.50, 0.38, 0.32), np.clip(1 - d * 8.0, 0, 1) * 0.5)
    return mix(c, (0.66, 0.36, 0.34), step(0.68, 0.9, cloud(352, (h, w), 7)) * 0.35)


def copper(w, h):
    """Beaten, dented and scoured with sand: the marks of the hammer, brown where nobody reached and red where somebody did."""
    x, y = plane(w, h)
    c = mix((0.70, 0.68, 0.66), (0.48, 0.45, 0.43), clouds(900, (h, w), (4, 15, 50)))
    who, d, edge = cells(901, w, h, 24, 12, 0.35)
    c = c * (0.90 + 0.18 * np.random.default_rng(902).random(24 * 12)[who] + 0.05 * np.clip(1 - d * 1.4, 0, 1))[..., None]
    c = mix(c, (0.26, 0.19, 0.15), step(0.50, 0.90, clouds(903, (h, w), (5, 18, 60))) * 0.65)
    return mix(c, (0.36, 0.42, 0.34), step(0.80, 0.93, clouds(905, (h, w), (9, 40))) * 0.45)


def iron(w, h):
    """Wrought, and black with oil and smoke. It is smooth where it was held, and a little brown where it was wet."""
    c = mix((0.60, 0.58, 0.55), (0.50, 0.475, 0.45), clouds(700, (h, w), (4, 14, 50)))
    who, d, edge = cells(701, w, h, 24, 12, 0.4)
    c = c * (0.95 + 0.09 * np.random.default_rng(702).random(24 * 12)[who])[..., None]
    return mix(c, (0.50, 0.37, 0.27), step(0.58, 0.92, clouds(703, (h, w), (5, 20, 70))) * 0.45)


def brick(w, h):
    """Sixteen of them, four in a row, each burnt a little otherwise. They are soft and sandy, and have taken up smoke."""
    out = np.zeros((h, w, 3))
    r = np.random.default_rng(700)
    for j in range(4):
        for k in range(4):
            n, size = 4 * j + k, (h // 4, w // 4)
            x, y = plane(size[1], size[0])
            base = np.array([(0.53, 0.385, 0.29), (0.57, 0.435, 0.34), (0.46, 0.32, 0.24), (0.56, 0.455, 0.36)][r.integers(4)]) * r.uniform(0.88, 1.1)
            c = mix(base, base * (0.80, 0.74, 0.72), clouds(710 + 9 * n, size, (3, 9, 30)))
            c = mix(c, base * (1.16, 1.22, 1.25), step(0.60, 0.9, clouds(712 + 9 * n, size, (5, 18))) * 0.6)
            sand = cloud(714 + 9 * n, size, 40, 1.0, (1, 0.3))
            c = c * (0.96 + 0.08 * sand)[..., None] * lit(cloud(715 + 9 * n, size, 9, 1.0, (1, 0.35)), 0.3)
            c = mix(c, (0.20, 0.13, 0.11), step(0.80, 0.98, cloud(716 + 9 * n, size, 16, 1.0)) * 0.30)
            if r.random() < 0.3:
                # The end that lay nearest the fire.
                c = mix(c, (0.21, 0.15, 0.14), step(0.45, 0.95, (x if r.random() < 0.5 else 1 - x) + 0.35 * (cloud(717 + 9 * n, size, 4) - 0.5)) * 0.65)
            edge = np.minimum(np.minimum(x, 1 - x) * size[1], np.minimum(y, 1 - y) * size[0]) + 5 * (cloud(718 + 9 * n, size, 12) - 0.5)
            lime = (1 - step(0.5, 5, edge)) * step(0.35, 0.8, cloud(719 + 9 * n, size, 5))
            out[j * size[0]:(j + 1) * size[0], k * size[1]:(k + 1) * size[1]] = mix(c, (0.62, 0.55, 0.44), lime * 0.55)
    return out


def cloudy(a, n):
    """The same, a little blurred."""
    for axis in (0, 1):
        a = sum(np.roll(a, k, axis) for k in range(-n, n + 1)) / (2 * n + 1)
    return a


def limewash(w, h):
    """Lime that was brushed on forty times, one coat over the other. It has no stain that one would know again: those the walls have in
    their corners. 2.3 metres, and it repeats."""
    at = (h, w)
    c = mix((0.765, 0.715, 0.61), (0.725, 0.67, 0.56), clouds(800, at, (3, 8, 22)))
    # The brush went this way and that, a hand and a half wide.
    one, two = cloud(803, at, 80, 0.8, (1, 0.10)), cloud(804, at, 80, 0.8, (0.10, 1))
    where = step(0.10, 0.90, cloud(805, at, 5, 1.0))
    brush = one * where + two * (1 - where)
    c = c * (0.992 + 0.014 * brush)[..., None]
    # The clay below was laid with a hand, and swells.
    c = c * lit(cloud(806, at, 4), 0.9) * lit(cloud(807, at, 17), 0.20) * lit(cloud(808, at, 90), 0.045)
    # Where a coat let go one sees the one before, which was yellower, and its edge throws a thin shade.
    left = clouds(810, at, (4, 11, 30, 90)) - 0.66
    gone = step(-0.03, 0.02, left)
    c = mix(c, c * (0.88, 0.80, 0.68), cloudy(gone, 5) * 0.20) * lit(cloudy(gone, 4), 0.10)
    # It is cracked as fine as old china, but not everywhere.
    _, _, rim = cells(820, w // 2, h // 2, 15, 15)
    _, _, fine = cells(821, w // 4, h // 4, 22, 22)
    def wander(a, seed):
        # No crack goes straight.
        y, x = np.mgrid[0:h, 0:w]
        dx, dy = ((clouds(seed + k, at, (6, 22, 70)) - 0.5) * 0.11 * w for k in (0, 5))
        return a[(y + dy).astype(int) % h, (x + dx).astype(int) % w]

    near = np.clip(1 - np.kron(rim, np.ones((2, 2))) / 0.035, 0, 1) * step(0.50, 0.72, clouds(822, at, (4, 9)))
    near = np.maximum(near, 0.8 * np.clip(1 - np.kron(fine, np.ones((4, 4))) / 0.045, 0, 1) * step(0.55, 0.75, clouds(824, at, (5, 12))))
    c = mix(c, c * (0.52, 0.44, 0.35), wander(near, 840) * 0.20)
    # Flies, and what was spat and splashed there.
    c = mix(c, c * (0.40, 0.32, 0.24), step(0.968, 0.990, cloud(826, at, 150, 1.0)) * step(0.55, 0.85, cloud(827, at, 5)) * 0.30)
    # Brown water has run down it, more than once.
    run = step(0.62, 0.90, cloud(828, at, 26, 1.0, (1, 0.05))) * step(0.45, 0.75, clouds(829, at, (3, 7)))
    c = mix(c, c * (0.84, 0.75, 0.62), run * 0.26)
    old = step(0.52, 0.82, clouds(831, at, (2, 5, 13)))
    c = mix(c, c * (0.86, 0.78, 0.65), old * 0.38)
    return c


# How much is left of the contrast of each: in the light of one fire what is strong here is far too strong there.
CALM = dict(split=0.6, dough=0.6, loaf=0.72, roast=0.85, onion=0.9, bacon=0.85, bark=0.5, birch=0.72, endgrain=0.6, block=0.62, ham=0.9, ash=0.7, raw=0.9, copper=0.9, straw=0.7, garlic=0.7, turnip=0.8,
            cheese=0.7, apple=0.8, cabbage=0.72, stock=0.85, crumb=0.7, hamcut=0.8, fowl=0.7, wood=0.55, iron=0.8, stave=0.66, buff=0.72, soot=0.72, slip=0.85, pewter=0.7, tinned=0.7, steel=0.7,
            wicker=0.75, brick=0.6, apron=0.85, towel=0.9, border=0.75, sacking=0.75, glaze=0.85, green=0.85, leather=0.7, rope=0.7)


def sheet(table):
    out = np.full((SIDE * FINE, SIDE * FINE, 3), 0.25)
    for name, place in table.items():
        x, y, w, h = (e * FINE for e in place)
        c = globals()[name](w, h)
        mean = c.mean((0, 1))
        out[y:y + h, x:x + w] = np.clip(mean + (c - mean) * CALM.get(name, 1.0), 0, 1)
    return out


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    paint.N = SIDE * FINE
    for name, draw in (("kitfood", lambda: sheet(FOOD)), ("kitware", lambda: sheet(WARE)), ("kitlime", lambda: np.clip(limewash(SIDE * FINE, SIDE * FINE), 0, 1))):
        rgb = draw()
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{name}.png")
        else:
            (paint.OUT / f"ox_{name}.ktx2").write_bytes(paint.ktx2(rgb))
        print("ox_" + name, "gives back", (rgb**2.2).mean((0, 1)).round(3))
