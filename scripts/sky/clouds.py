# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "numba"]
# ///
"""The clouds of a clear day, all round the horizon: assets/textures/fair_clouds.ktx2.

Heaps of cloud with flat feet 1,100 m up, marched through from the ground and lit from high in the
south. The picture has no light of its own: `src/weather/render.rs` lays it on a dome and gives it
that of the hour. A column is an eleventh of a degree of the compass, from +X over +Z, and a row as
much of the height, from straight overhead down to the horizon.

    uv run scripts/sky/clouds.py            # some twenty seconds, and as many to pack it
    uv run scripts/sky/clouds.py --size 1024 --npy /tmp/clouds.npy
"""

import argparse
import math
import subprocess
from pathlib import Path
from struct import pack

import numpy as np
from numba import njit

SEED = 33
# How much of the sky has clouds, how high their feet stand, how high they can be, and how thick
# they are, a metre.
COVER, FOOT_M, HIGH_M, THICK = 0.466, 1100.0, 900.0, 0.012
N = 96
# The lightest of the clouds is lighter than one, and the picture cannot be.
LIGHTEST = 1.1


@njit(fastmath=True, cache=True)
def at(a, x, y, z):
    """The noise there, which begins again after N."""
    n = a.shape[0]
    xi, yi, zi = math.floor(x), math.floor(y), math.floor(z)
    fx, fy, fz = x - xi, y - yi, z - zi
    fx, fy, fz = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy), fz * fz * (3 - 2 * fz)
    x0, y0, z0 = int(xi) % n, int(yi) % n, int(zi) % n
    x1, y1, z1 = (x0 + 1) % n, (y0 + 1) % n, (z0 + 1) % n
    near = (a[x0, y0, z0] * (1 - fx) + a[x1, y0, z0] * fx) * (1 - fy) + (a[x0, y1, z0] * (1 - fx) + a[x1, y1, z0] * fx) * fy
    far = (a[x0, y0, z1] * (1 - fx) + a[x1, y0, z1] * fx) * (1 - fy) + (a[x0, y1, z1] * (1 - fx) + a[x1, y1, z1] * fx) * fy
    return near * (1 - fz) + far * fz


@njit(fastmath=True, cache=True)
def cells(points, c, n):
    """Bubbles, c of them along a side: one in the middle of each and nothing between them."""
    out = np.zeros((n, n, n), np.float32)
    for i in range(n):
        for j in range(n):
            for k in range(n):
                x, y, z = (i + 0.5) / n * c, (j + 0.5) / n * c, (k + 0.5) / n * c
                xi, yi, zi, least = int(x), int(y), int(z), 9.0
                for u in range(-1, 2):
                    for v in range(-1, 2):
                        for w in range(-1, 2):
                            p = points[(xi + u) % c, (yi + v) % c, (zi + w) % c]
                            dx, dy, dz = xi + u + p[0] - x, yi + v + p[1] - y, zi + w + p[2] - z
                            least = min(least, dx * dx + dy * dy + dz * dz)
                out[i, j, k] = max(0.0, 1 - math.sqrt(least))
    return out


def bubbles(seed):
    r = np.random.default_rng(seed)
    return sum(share * cells(r.random((c, c, c, 3)), c, N) for c, share in ((4, 0.55), (9, 0.29), (19, 0.16))).astype(np.float32)


@njit(fastmath=True, cache=True)
def cloud(a, w, x, y, z, fine):
    """How dense it is there, from none to one."""
    h = (y - FOOT_M) / HIGH_M
    if h <= 0 or h >= 1:
        return 0.0
    # Where there are clouds: companies of them, the heaps in those, and what they are heaped of.
    c = 0.42 * at(a, x / 5200, 7.3, z / 5200) + 0.38 * at(a, x / 1050 + 31, 3.7, z / 1050 + 11) + 0.20 * at(a, x / 430 + 5, 9.1, z / 430 + 47)
    # Fewer overhead, where one would close the sky over a street.
    c -= 0.075 * max(0.0, 1 - math.sqrt(x * x + z * z) / 4200)
    c = min(1.0, (c - (1 - COVER)) / 0.20)
    if c <= 0:
        return 0.0
    # Each has a round top.
    s = (1 - (h / (0.12 + 0.86 * c**0.68)) ** 1.7) * min(1.0, 0.14 + 1.35 * c)
    if s <= -0.02:
        return 0.0
    if h < 0.07:
        s = s * h / 0.07 - 0.1 * (1 - h / 0.07)
    # They bubble at the top, and are frayed at the foot.
    q = N / 900.0
    b = at(w, x * q, y * q, z * q)
    if fine > 0:
        b = 0.68 * b + 0.32 * at(w, x * q * 3.1 + 11, y * q * 3.1, z * q * 3.1 + 5)
    if fine > 1:
        b += 0.10 * (at(w, x * q * 8.3, y * q * 8.3 + 7, z * q * 8.3) - 0.42)
    d = s - (1.02 - 1.25 * b) * (0.46 + 0.62 * h) * (1.25 - 0.5 * c) - 0.16 * (at(a, x / 210, y / 210, z / 210) - 0.5)
    return min(1.0, max(0.0, 5 * d))


@njit(fastmath=True, cache=True)
def march(a, w, out):
    """The light of the clouds, how much of the sky they hide, and how far off they are."""
    rows, columns = out.shape[:2]
    for j in range(rows):
        up = (rows - 0.5 - j) / rows * math.pi / 2
        if up < math.radians(2.2):
            continue
        rise, flat = math.sin(up), math.cos(up)
        begin, end = FOOT_M / rise, (FOOT_M + HIGH_M) / rise
        step = max(26.0, min(70.0, begin * 0.006))
        fine = 2 if begin < 5000 else 1
        for i in range(columns):
            round_ = (i + 0.5) / columns * 2 * math.pi
            dx, dz = math.cos(round_) * flat, math.sin(round_) * flat
            t = begin + step * ((i * 73 + j * 151) % 64) / 64.0
            left, light, off, empty = 1.0, 0.0, 0.0, 0
            while t < end and left > 0.02:
                x, y, z = dx * t, rise * t, dz * t
                d = cloud(a, w, x, y, z, fine)
                if d > 0:
                    over = 0.0
                    for q in range(5):
                        r = (q + 0.6) * 30 * (1 + 0.35 * q)
                        over += cloud(a, w, x - 0.45 * r, y + 0.89 * r, z + 0.05 * r, 0) * 30 * (1 + 0.7 * q)
                    sun = 0.66 * math.exp(-over * THICK * 0.40) + 0.34 * math.exp(-over * THICK * 0.085)
                    sky = 0.34 + 0.42 * (y - FOOT_M) / HIGH_M
                    here = 1 - math.exp(-d * THICK * step)
                    light += left * here * (0.92 * sun + 0.36 * sky)
                    off += left * here * t
                    left *= 1 - here
                    t += step
                    empty = 0
                else:
                    empty += 1
                    t += step * (1.0 if empty < 3 else 1.8)
            hidden = 1 - left
            if hidden > 0.004:
                out[j, i, 0], out[j, i, 1], out[j, i, 2] = light / hidden, hidden, off / hidden


def smoothstep(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def ktx2(level):
    """RGBA8 in sRGB with every smaller level, averaged in light and by how much each pixel hides."""
    srgb = lambda v: np.where(v <= 0.0031308, 12.92 * v, 1.055 * np.maximum(v, 1e-9) ** (1 / 2.4) - 0.055)
    blobs, (high, wide) = [], level.shape[:2]
    while True:
        light, hidden = level[..., 0] / np.maximum(level[..., 1], 1e-6), level[..., 1]
        # Where nothing is hidden the colour still is that of the edge beside it.
        light = (light * hidden + 0.8 * 0.02) / (hidden + 0.02)
        grey = np.uint8(np.clip(srgb(light / LIGHTEST), 0, 1) * 255 + 0.5)
        raw = np.dstack([grey, grey, grey, np.uint8(np.clip(hidden, 0, 1) * 255 + 0.5)]).tobytes()
        blobs.append((subprocess.check_output(["zstd", "-q", "-19", "-c"], input=raw), len(raw)))
        h, w = level.shape[:2]
        if h == w == 1:
            break
        level = level.reshape(max(h // 2, 1), min(h, 2), max(w // 2, 1), min(w, 2), 2).mean(axis=(1, 3))
    # 43 is R8G8B8A8_SRGB, and so with the 2 below.
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, wide, high, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--size", type=int, default=4096, help="columns, a power of two")
    p.add_argument("--npy", type=Path, help="write light, hidden and distance there, and no picture")
    p.add_argument("--from-npy", type=Path)
    p.add_argument("--out", type=Path, default=Path(__file__).parents[2] / "assets/textures/fair_clouds.ktx2")
    a = p.parse_args()
    if a.from_npy:
        seen = np.load(a.from_npy)
    else:
        seen = np.zeros((a.size // 4, a.size, 3), np.float32)
        march(np.random.default_rng(SEED).random((N, N, N), dtype=np.float32), bubbles(SEED + 1), seen)
    if a.npy:
        np.save(a.npy, seen)
        raise SystemExit
    up = ((seen.shape[0] - 0.5 - np.arange(seen.shape[0])) / seen.shape[0] * 90)[:, None]
    # The air before the far ones, and none in the haze over the land or where the dome closes.
    hidden = seen[..., 1] * np.exp(-np.maximum(seen[..., 2] - 3000, 0) / 14000) * np.clip((up - 3) / 6, 0, 1) * (1 - smoothstep((up - 78) / 9))
    a.out.write_bytes(ktx2(np.dstack([seen[..., 0] * hidden, hidden]).astype(np.float64)))
    print("bytes", a.out.stat().st_size)
