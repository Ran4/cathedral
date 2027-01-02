"""Paints the wood of the new rooms of the Hungry Ox: `assets/textures/ox_board.ktx2`, 3 m across and 2 m high, grain from top to foot.

Side by side lie eight kinds of wood, each as broad as a board: oak that was cleft and oak that was sawn, a post that the rain has been
at, pine with its knots, what the smoke has blackened, oak with the silver in it, ash, and elm. `grain.py` gives whatever is made of
`k.oak` a piece of one of them, and so no two things in a room are of the same tree.

`uv run --no-project --with numpy --with zstandard --with pillow python scripts/hungry_ox/rooms/paint_board.py [--png DIR] [--size 1024]`
"""
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
for where in ("../../coswald", "../../wickmarket", "."):
    sys.path.insert(0, str(Path(__file__).resolve().parent / where))
from paint import OUT  # noqa: E402
from paint_landing import wide_ktx2  # noqa: E402
from grain import ACROSS, HIGH  # noqa: E402, I001

# The dark of a year and the light of it, how many years to a hand, how strong they are, its pores, how much the grain wanders, how
# far it runs up in arches, its knots, its cracks, and what else there is to it.
KINDS = (
    dict(name="cleft oak", dark=(0.415, 0.325, 0.232), pale=(0.625, 0.525, 0.400), years=104, much=0.85, pores=0.95, wander=0.004, arch=0.0, knots=1, cracks=3),
    dict(name="sawn oak", dark=(0.470, 0.368, 0.255), pale=(0.690, 0.580, 0.432), years=54, much=0.95, pores=0.85, wander=0.005, arch=13.0, knots=1, cracks=2),
    dict(name="weathered", dark=(0.342, 0.302, 0.255), pale=(0.605, 0.555, 0.480), years=74, much=1.15, pores=1.20, wander=0.006, arch=3.0, knots=1, cracks=7, adze=1.0),
    dict(name="pine", dark=(0.520, 0.335, 0.190), pale=(0.735, 0.600, 0.420), years=32, much=0.88, pores=0.0, wander=0.004, arch=8.0, knots=4, cracks=1),
    dict(name="smoked", dark=(0.300, 0.222, 0.160), pale=(0.445, 0.348, 0.262), years=84, much=0.60, pores=0.55, wander=0.003, arch=0.0, knots=0, cracks=2, adze=1.3),
    dict(name="silver oak", dark=(0.440, 0.340, 0.230), pale=(0.610, 0.510, 0.380), years=130, much=0.55, pores=0.80, wander=0.002, arch=0.0, knots=0, cracks=1, rays=1.0),
    dict(name="ash", dark=(0.520, 0.420, 0.300), pale=(0.745, 0.668, 0.540), years=44, much=0.90, pores=0.65, wander=0.005, arch=9.0, knots=0, cracks=1),
    dict(name="elm", dark=(0.390, 0.262, 0.172), pale=(0.600, 0.452, 0.320), years=50, much=1.00, pores=0.70, wander=0.016, arch=3.4, knots=1, cracks=2, adze=0.6),
)


# How far each goes towards what they have in common, for they have all been in the one house for eighty years.
ALIKE = 0.22
COMMON = np.array((0.50, 0.41, 0.305))


def board(high=2048):
    wide = high * 2
    Y, X = np.mgrid[0:high, 0:wide]
    Y, X = Y * HIGH / high, X * ACROSS / wide  # In metres.
    dot = ACROSS / wide
    N = 1 / dot
    count = len(KINDS)
    clip = lambda v: np.clip(v, 0, 1)
    smooth = lambda v: clip(v) ** 2 * (3 - 2 * clip(v))
    blend = lambda a, b, t: np.asarray(a, float) * (1 - clip(t)[..., None]) + np.asarray(b, float) * clip(t)[..., None]
    look = lambda line, x: np.interp((x % 1) * len(line), np.arange(len(line) + 1), np.append(line, line[0]))
    wrap = lambda d, whole: (d + whole / 2) % whole - whole / 2
    fx, fy = np.meshgrid(np.fft.rfftfreq(wide, ACROSS / wide), np.fft.fftfreq(high, HIGH / high))

    def field(seed, x, y, sharp=1.0):
        """Noise that repeats, 0 to 1, in spots so many metres across and so many high."""
        f = np.fft.rfft2(np.random.default_rng(seed).normal(size=(high, wide)).astype(np.float32))
        d = np.hypot(fx * x, fy * y)
        out = np.fft.irfft2(f * np.exp(-(d**2) / 2) * (1 - np.exp(-((d * 3) ** 2))), s=(high, wide))
        out = (out - out.mean()) / out.std()
        return (1 / (1 + np.exp(-out * 1.7 * sharp))).astype(np.float32)

    def hair(seed, n_, soft):
        window = np.hanning(soft + 2)[1:-1]
        return np.convolve(np.tile(np.random.default_rng(seed).uniform(size=n_), 3), window / window.sum(), "same")[n_:2 * n_]

    # The edge between two of them goes with the grain, and never straight.
    swing = 0.010 * (field(901, 0.4, 0.7) - 0.5) + 0.006 * (field(902, 0.10, 0.5) - 0.5)
    drift, small = field(903, 0.30, 0.66) - 0.5, field(904, 0.031, 0.19) - 0.5
    gate, flake = field(905, 0.0062, 0.21, 1.3), field(906, 0.0060, 0.027, 1.6)
    stain = 0.6 * field(907, 0.20, 0.72) + 0.28 * field(917, 0.11, 0.27) + 0.12 * field(927, 0.045, 0.11)
    patch, lump = field(908, 0.06, 0.06), field(909, 0.25, 0.25, 2.0)
    whole, weight = np.zeros((high, wide, 3)), np.zeros((high, wide))
    for z, kind in enumerate(KINDS):
        r = np.random.default_rng(1000 + z)
        half = 0.5 * ACROSS / count
        middle = (2 * z + 1) * half
        dark_, pale_ = (np.asarray(kind[key]) * (1 - ALIKE) + COMMON * np.mean(kind[key]) / COMMON.mean() * ALIKE for key in ("dark", "pale"))
        even = (COMMON.mean() / (dark_ + pale_).mean() * 2) ** 0.35
        dark_, pale_ = dark_ * even, pale_ * even
        near = half - np.abs(wrap(X + swing - middle, ACROSS))
        share = smooth(near / 0.005 + 0.5)
        columns = np.flatnonzero((share > 0).any(0))
        at_ = np.ix_(np.arange(high), columns)
        x, y, share = wrap(X[at_] - middle, ACROSS), Y[at_] / HIGH, share[at_]
        # How far to the side the grain is: it wanders, and bends out round the knots.
        aside = kind["wander"] * (2.0 * np.sin(2 * np.pi * (y + r.uniform())) + np.sin(4 * np.pi * (y + r.uniform())) + 3.0 * drift[at_])
        dark, rings = np.zeros_like(x), np.zeros_like(x)
        for j in range(kind["knots"]):
            cx, cy = r.uniform(-0.66, 0.66) * half, (j + r.uniform(0.15, 0.85)) / kind["knots"]
            size, tall, turn = r.uniform(0.006, 0.017), r.uniform(1.15, 1.9), r.uniform(-0.4, 0.4)
            dx, dy = x - cx, wrap(y - cy, 1) * HIGH
            dx = dx - turn * dy
            far = np.hypot(dx / size, dy / (size * tall))
            aside = aside - 0.95 * size * np.tanh(dx / (0.5 * size)) * np.exp(-np.abs(dx) / (1.9 * size)) * np.exp(-((dy / (3.4 * size * tall)) ** 2))
            dark = np.maximum(dark, clip(1.25 - far))
            rings += clip(1.15 - far) * (0.5 + 0.5 * np.sin(far * 19 + 2 * np.arctan2(dy, dx)))
        along = x + aside
        # Where the saw went beside the heart, the years run up in arches.
        years = kind["years"] / (2 * half)
        heart = r.uniform(-0.25, 0.25) * half
        bow = kind["arch"] * (np.sin(2 * np.pi * (y + r.uniform())) + 0.45 * np.sin(4 * np.pi * (y + r.uniform())) + 0.22 * np.sin(6 * np.pi * (y + r.uniform())))
        old = years * (np.sqrt((along - heart) ** 2 + 0.014**2) if kind["arch"] > 5 else along + half) + bow + 0.35 * small[at_]
        edge = np.concatenate([[0], np.cumsum(r.uniform(0.35, 1.65, 420))])
        place = (old + 60) % edge[-1]
        k = np.searchsorted(edge, place, side="right") - 1
        t = (place - edge[k]) / (edge[np.minimum(k + 1, 420)] - edge[k])
        year = r.uniform(0.35, 1.0, 422)[k]
        # Oak and ash are dark where a year begins, with its great pores, and pine where it ends.
        summer = 1 - year * np.exp(-t * 4.5) - 0.30 * year * clip((t - 0.85) * 7) if kind["pores"] else 1 - year * clip((t - 0.45) * 1.9) ** 1.6
        line = (along + 0.0020 * small[at_]) / (2 * half)
        fine, broad = look(hair(1100 + z, 520, 3), line), look(hair(1200 + z, 46, 5), line)
        slits = look(hair(1300 + z, 330, 1), line)
        pores = clip((slits - 0.58) * 4) * clip((gate[at_] - 0.30) * 2.4) * (0.35 + 0.85 * np.exp(-t * 4)) * kind["pores"]
        light = clip(0.5 + kind["much"] * (summer - 0.58) + 0.38 * (broad - 0.5))
        c = blend(dark_, pale_, light)
        c = c * (1 + 0.20 * (fine - 0.5))[..., None]
        if "rays" in kind:
            # The silver in it: where the cleft went along the rays they shine, as flakes that lie across the grain.
            silver = clip((flake[at_] - 0.66) * 5) * (0.5 + 0.5 * lump[at_])
            c = blend(c, pale_ * 1.16, 0.55 * silver)
        c = blend(c, dark_ * 0.52, 0.62 * pores)
        if "adze" in kind:
            # Where the adze took a chip it dips a little, and so many years have worn off the edges.
            col = (x + half) / (2 * half) * 4 + 0.5 * (patch[at_] - 0.5)
            nr = np.floor(col).astype(int) % 5
            row = (y * r.integers(14, 21, 5)[nr] + r.uniform(0, 1, 5)[nr] + 0.35 * (col % 1 - 0.5) ** 2 + 0.10 * patch[at_]) % 1
            c = c * (1 + 0.075 * kind["adze"] * np.cos(2 * np.pi * row) * np.cos(np.pi * (col % 1 - 0.5)) * clip(lump[at_] * 1.8 - 0.55))[..., None]
        # A knot is red and brown, with its rings and a crack through its heart, and not black.
        c = blend(c, dark_ * (0.80, 0.66, 0.55), 0.72 * clip(dark * 1.3)) * (1 - 0.42 * rings * clip(dark * 3))[..., None]
        # It cracked as it dried, always along the grain, and mostly from nowhere to nowhere.
        for _ in range(kind["cracks"]):
            x0, y0, long, broad_ = r.uniform(-0.85, 0.85) * half, r.uniform(), r.uniform(0.06, 0.30), r.uniform(0.0007, 0.0023)
            dy = wrap(y - y0, 1) * HIGH
            here = along - x0 + 0.0009 * np.sin(dy * 38 + 90 * x0) + 0.0005 * np.sin(dy * 139)
            gap = broad_ * clip(1 - (dy / long) ** 2) ** 0.7 * (0.75 + 0.5 * np.sin(dy * 75 + x0 * 300) ** 2)
            inside = np.abs(dy) < long
            c = blend(c, (0.075, 0.055, 0.042), 0.92 * inside * clip((gap - np.abs(here)) * N * 0.9 + 0.5) * (gap > 0.00025))
            c = c * (1 + 0.16 * inside * np.exp(-(((here - gap - 0.0012) / 0.0010) ** 2)) * (gap > 0.0004))[..., None]
        whole[at_] += c * share[..., None]
        weight[at_] += share
    c = whole / np.maximum(weight, 1e-6)[..., None]
    # Hands, smoke and spilt beer have been at all of it, a little here and there.
    c = c * (1 - 0.15 * clip(stain * 2.6 - 1.05))[..., None] * (1 + 0.10 * clip(0.9 - stain * 2.2))[..., None]
    r = np.random.default_rng(77)
    for _ in range(190):
        # Scratches: short, pale, and mostly across.
        x0, y0, turn, long = r.uniform(0, ACROSS), r.uniform(0, HIGH), r.normal(np.pi / 2, 0.7), r.uniform(0.008, 0.050)
        a, b = np.ix_(np.flatnonzero(np.abs(wrap(Y[:, 0] - y0, HIGH)) < long), np.flatnonzero(np.abs(wrap(X[0] - x0, ACROSS)) < long))
        dx, dy = wrap(X[a, b] - x0, ACROSS), wrap(Y[a, b] - y0, HIGH)
        on, off = dx * np.sin(turn) + dy * np.cos(turn), dx * np.cos(turn) - dy * np.sin(turn) + r.normal(0, 2.5) * (dx * dx + dy * dy)
        c[a, b] *= (1 + 0.20 * clip((0.00050 - np.abs(off)) * N * 1.1 + 0.5) * clip((long - np.abs(on)) / (0.4 * long)))[..., None]
    for n in range(110):
        # Worm, and only in the two that it likes.
        x0, y0 = ((2.5, 7.5)[n % 2] + r.normal(0, 0.17)) * ACROSS / count, r.normal(1.3, 0.26) % HIGH
        a, b = np.ix_(np.flatnonzero(np.abs(Y[:, 0] - y0) < 0.004), np.flatnonzero(np.abs(X[0] - x0) < 0.004))
        c[a, b] = blend(c[a, b], (0.09, 0.065, 0.045), 0.9 * clip((0.0010 - np.hypot(X[a, b] - x0, Y[a, b] - y0)) * N * 1.2 + 0.5))
    return clip(c)


if __name__ == "__main__":
    want = lambda key, old: sys.argv[sys.argv.index(key) + 1] if key in sys.argv else old
    rgb = board(int(want("--size", "2048")))
    if "--png" in sys.argv:
        from PIL import Image

        Path(want("--png", ".")).mkdir(parents=True, exist_ok=True)
        Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(Path(want("--png", ".")) / "ox_board.png")
    else:
        (OUT / "ox_board.ktx2").write_bytes(wide_ktx2(rgb))
    print("ox_board gives back", (rgb**2.2).mean((0, 1)).round(3))
