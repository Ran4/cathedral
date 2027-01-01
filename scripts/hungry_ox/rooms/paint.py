"""Paint what the things in the new rooms of the Hungry Ox are made of.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint.py [--only NAME] [--png DIRECTORY]

writes assets/textures/ox_*.ktx2, each 512 by 512, and every one of them repeats. With `--png` it writes them as PNG to look at
instead. A new one is a function here, a line in `pictures.py`, and nothing in the game: that finds it by its name.
"""
import argparse
import sys
from pathlib import Path
from struct import pack

import numpy as np
import zstandard

sys.dont_write_bytecode = True
OUT = Path(__file__).resolve().parents[3] / "assets/textures"
N = 512
Y, X = np.mgrid[0:N, 0:N] / N


def field(seed, size, sharp=1.0, stretch=(1, 1)):
    """Noise that repeats, 0 to 1. `size` is how many spots lie across the picture, and `stretch` makes them long."""
    r = np.random.default_rng(seed)
    f = np.fft.fft2(r.normal(size=(N, N)))
    fx, fy = np.meshgrid(np.fft.fftfreq(N, 1 / N) * stretch[0], np.fft.fftfreq(N, 1 / N) * stretch[1])
    d = np.hypot(fx, fy)
    out = np.fft.ifft2(f * np.exp(-((d / size) ** 2) / 2) * (1 - np.exp(-((d / size * 3) ** 2)))).real
    out = (out - out.mean()) / out.std()
    return 1 / (1 + np.exp(-out * 1.7 * sharp))


def layers(seed, sizes, **more):
    return sum(field(seed + k, s, **more) * 0.5**k for k, s in enumerate(sizes)) / sum(0.5**k for k in range(len(sizes)))


def mix(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


def lit(high, deep):
    """The shade that lies in a height: lighter on what looks up to the left, darker in what is low."""
    dx, dy = np.roll(high, -1, 1) - np.roll(high, 1, 1), np.roll(high, -1, 0) - np.roll(high, 1, 0)
    return np.clip(1 + deep * (dx + dy), 0.35, 1.7)


def brick():
    """Six courses of fire brick in lime, half a brick off every other course. Eighty years of an oven have browned it."""
    rows, across = 6, 2
    wave = (field(3, 6) - 0.5) * 0.012
    y, x = (Y + wave) * rows, X + (field(4, 6) - 0.5) * 0.010
    row = np.floor(y).astype(int) % rows
    x = x * across + 0.5 * (row % 2)
    col = np.floor(x).astype(int) % across
    u, v = x % 1, y % 1
    edge = np.minimum(np.minimum(u, 1 - u) / across * rows, np.minimum(v, 1 - v))
    rough = field(9, 40) * 0.06
    body = np.clip((edge - 0.055 - rough) / 0.06, 0, 1)
    r = np.random.default_rng(5)
    tone, warm = r.uniform(0.72, 1.18, (rows, across))[row, col], r.uniform(0, 1, (rows, across))[row, col]
    grain = layers(20, (12, 40, 130))
    c = mix((0.52, 0.235, 0.135), (0.60, 0.36, 0.215), warm) * (tone * (0.72 + 0.56 * grain))[..., None]
    c = mix(c, (0.16, 0.10, 0.075), np.clip(field(31, 5, 2.2) * 1.5 - 0.85, 0, 0.75))
    lime = mix((0.50, 0.45, 0.37), (0.34, 0.29, 0.23), layers(40, (30, 110)))
    return mix(lime * (0.55 + 0.45 * np.clip(edge / 0.055, 0, 1))[..., None], c * lit(body * 0.5 + grain * 0.15, 1.2)[..., None], body)


def copper():
    """A kettle as the smith left it: facets of the hammer all over, bright where it is scoured, and brown between."""
    r = np.random.default_rng(11)
    n = 26
    g = (np.stack(np.meshgrid(np.arange(n), np.arange(n)), -1).reshape(-1, 2) + 0.5 + r.uniform(-0.36, 0.36, (n * n, 2))) / n
    best, second, who = np.full((N, N), 9.0), np.full((N, N), 9.0), np.zeros((N, N), int)
    for k, (a, b) in enumerate(g):
        dx, dy = np.abs(X - a), np.abs(Y - b)
        d = np.hypot(np.minimum(dx, 1 - dx), np.minimum(dy, 1 - dy))
        near = d < best
        second = np.where(near, best, np.minimum(second, d))
        who = np.where(near, k, who)
        best = np.where(near, d, best)
    rim = np.clip((second - best) * n * 1.5, 0, 1) ** 0.6
    tone = r.uniform(0.92, 1.08, n * n)[who]
    dome = 1 - np.clip(best * n * 1.3, 0, 1) ** 2
    c = mix((0.60, 0.29, 0.155), (0.84, 0.47, 0.28), np.clip(0.30 + 0.45 * dome * tone + 0.35 * (field(12, 3) - 0.5), 0, 1)) * (0.88 + 0.12 * rim)[..., None] * tone[..., None]
    c = mix(c, (0.20, 0.095, 0.06), np.clip(layers(50, (4, 16, 60)) * 1.9 - 1.0, 0, 0.7))
    return mix(c, (0.24, 0.36, 0.29), np.clip(layers(70, (7, 30, 90)) * 3.0 - 2.3, 0, 0.3))


def forged():
    """Black iron with the scale of the forge, and rust in its hollows."""
    grain = layers(80, (8, 30, 110))
    c = mix((0.17, 0.165, 0.165), (0.33, 0.315, 0.30), grain) * lit(layers(90, (22, 60)), 1.1)[..., None]
    return mix(c, (0.36, 0.17, 0.085), np.clip(layers(100, (6, 24, 90)) * 2.6 - 1.55, 0, 0.7))


def linen():
    """Coarse linen, thread over thread, with slubs."""
    n = 64
    a, b = X * n + (field(110, 5) - 0.5) * 0.9, Y * n + (field(111, 5) - 0.5) * 0.9
    over = (np.floor(a) + np.floor(b)) % 2
    round_ = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    thick = np.random.default_rng(6)
    warp, weft = thick.uniform(0.82, 1.1, n)[np.floor(a).astype(int) % n], thick.uniform(0.82, 1.1, n)[np.floor(b).astype(int) % n]
    shade = np.where(over > 0, (0.55 + 0.45 * round_(a)) * warp, (0.50 + 0.42 * round_(b)) * weft)
    fold = 0.86 + 0.28 * layers(120, (3, 9))
    c = mix((0.62, 0.56, 0.44), (0.80, 0.75, 0.63), layers(130, (10, 50))) * (shade * fold)[..., None]
    return np.clip(c * 1.18, 0, 1)


def strands(seed, count, tones, wide, long, back, spread=0.5):
    """Stalks that lie across each other, those on top lighter."""
    r = np.random.default_rng(seed)
    out, high = np.broadcast_to(np.asarray(back, float), (N, N, 3)).copy(), np.zeros((N, N))
    for k in range(count):
        x, y, a = r.uniform(0, 1), r.uniform(0, 1), r.normal(0, spread)
        l, w = r.uniform(*long), r.uniform(*wide)
        bend = r.uniform(-0.25, 0.25)
        n = int(l * N * 1.3)
        t = np.linspace(-0.5, 0.5, n)
        angle = a + bend * t
        cx, cy = x + t * l * np.cos(angle), y + t * l * np.sin(angle)
        level = k / count
        tone = np.asarray(tones[int(r.integers(len(tones)))]) * r.uniform(0.75, 1.15) * (0.30 + 0.75 * level)
        half = max(1, round(w * N / 2))
        for j in range(-half, half + 1):
            px = np.round((cx - j / N * np.sin(angle)) * N).astype(int) % N
            py = np.round((cy + j / N * np.cos(angle)) * N).astype(int) % N
            out[py, px] = tone * (1 - 0.45 * (j / (half + 0.5)) ** 2) * (0.92 + 0.16 * (np.arange(n) // 37 % 2))[:, None]
    return out


def hay():
    return np.clip(strands(140, 2600, ((0.66, 0.53, 0.27), (0.74, 0.63, 0.36), (0.50, 0.42, 0.20), (0.56, 0.52, 0.30)), (0.003, 0.009), (0.12, 0.5), (0.10, 0.075, 0.035), 0.9), 0, 1)


def hide():
    """Leather that hands have darkened, with its creases."""
    grain = layers(150, (40, 90))
    crease = np.abs(field(160, 9) - 0.5) * 2
    c = mix((0.27, 0.145, 0.075), (0.47, 0.285, 0.16), layers(170, (4, 14, 40))) * lit(grain, 0.6)[..., None]
    return c * np.clip(0.45 + crease * 3.2, 0, 1)[..., None]


def crust():
    """What is baked, cured or ripened: bread, ham and cheese take their colour from the brush."""
    crack = np.abs(field(180, 7) - 0.5) * 2
    c = mix((0.60, 0.52, 0.42), (0.98, 0.92, 0.82), layers(190, (6, 25, 90))) * lit(layers(200, (16, 50)), 0.8)[..., None]
    return np.clip(c * np.clip(0.62 + crack * 2.4, 0, 1)[..., None], 0, 1)


def earthen():
    """Thrown clay: the rings that the fingers left go across, with spots of ash under the glaze."""
    ring = np.sin(2 * np.pi * (Y * 22 + (field(210, 3) - 0.5) * 0.35)) * 0.5 + 0.5
    c = mix((0.70, 0.66, 0.60), (0.94, 0.91, 0.86), 0.45 * ring + 0.55 * layers(220, (5, 30)))
    c = mix(c, (0.38, 0.32, 0.27), np.clip(field(230, 60, 1.2) * 5 - 4.45, 0, 0.55))
    return c


def small(level):
    n = level.shape[0] // 2
    return level.reshape(n, 2, n, 2, 4).mean(axis=(1, 3))


def ktx2(rgb):
    """RGBA8 in the colours of a screen, with every smaller level, as scripts/coswald/paint.py has it."""
    level = np.dstack([np.clip(rgb, 0, 1) ** 2.2, np.ones((N, N))])
    blobs = []
    while True:
        out = level.copy()
        out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((zstandard.ZstdCompressor(level=19).compress(raw), len(raw)))
        if level.shape[0] == 1:
            break
        level = small(level)
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, N, N, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


ALL = (brick, copper, forged, linen, hay, hide, crust, earthen)

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for make in ALL:
        if a.only not in (None, make.__name__):
            continue
        rgb = np.clip(make(), 0, 1)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
