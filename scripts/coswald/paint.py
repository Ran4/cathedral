# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Paint the oak, the stone, the tiles and the trodden ground of Coswald's Yard.

    uv run scripts/coswald/paint.py [--png DIRECTORY] [--only oak]

writes assets/textures/coswald_*.ktx2, and the same as PNG for look.py. Every picture repeats.
"""
import argparse
import subprocess
from pathlib import Path
from struct import pack

import numpy as np

OUT = Path(__file__).resolve().parents[2] / "assets/textures"
F = np.float32


class Sheet:
    """A square picture of `span` metres. All noise on it repeats."""

    def __init__(self, n, span, seed):
        self.n, self.span = n, span
        self.r = np.random.default_rng(seed)
        self.fx = np.fft.rfftfreq(n, span / n)[None, :]
        self.fy = np.fft.fftfreq(n, span / n)[:, None]
        self.x, self.y = np.meshgrid((np.arange(n) + 0.5) * span / n, (np.arange(n) + 0.5) * span / n)

    def noise(self, wide, high=None):
        """Smooth noise with lumps of about this many metres, mean 0 and spread 1."""
        high = high or wide
        white = np.fft.rfft2(self.r.standard_normal((self.n, self.n)))
        k = np.exp(-((self.fx * wide) ** 2 + (self.fy * high) ** 2) * 2.2)
        k[0, 0] = 0
        out = np.fft.irfft2(white * k, s=(self.n, self.n))
        return (out / out.std()).astype(F)

    def clouds(self, *sizes):
        out = sum(self.noise(s) / 1.6**i for i, s in enumerate(sizes))
        return out / out.std()

    def dots(self, count, small, large, power=2.0):
        """Round spots that repeat: for each the middle, the radius and a number of its own."""
        r = self.r
        return [(r.uniform(0, self.span), r.uniform(0, self.span), small + (large - small) * r.random() ** power, r.random()) for _ in range(count)]

    def stamp(self, x, y, reach):
        """The part of the sheet round a place, as (rows, columns, dx, dy) in metres."""
        m = self.n / self.span
        k = int(np.ceil(reach * m)) + 1
        cx, cy = x * m, y * m
        i, j = np.arange(int(cy) - k, int(cy) + k + 1), np.arange(int(cx) - k, int(cx) + k + 1)
        dx, dy = np.meshgrid((j + 0.5 - cx) / m, (i + 0.5 - cy) / m)
        return np.ix_(i % self.n, j % self.n), dx, dy


def step(v, a, b):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (np.asarray(b, F) - a) * t[..., None]


def oak():
    """Old timber out in the weather: silver on the ridges of the grain, brown in it, and cracks."""
    s = Sheet(1024, 2.0, 71)
    bend = 0.02 * s.noise(0.5, 1.1)
    grain = s.noise(0.006, 0.26) * 0.8 + s.noise(0.016, 0.42) + s.noise(0.05, 0.75) * 0.7
    # The grain wanders a little from side to side.
    shift = (bend * s.n / s.span * 0.6).astype(int)
    cols = (np.arange(s.n)[None, :] + shift) % s.n
    grain = np.take_along_axis(grain, cols, 1)
    grain /= grain.std()
    rgb = np.empty((s.n, s.n, 3), F)
    rgb[:] = (112, 101, 89)
    rgb = mix(rgb, (142, 135, 124), step(grain, -0.1, 1.9) * 0.85)
    rgb = mix(rgb, (60, 52, 44), step(-grain, 0.2, 2.0) * 0.8)
    patch = s.clouds(0.7, 0.3)
    rgb = mix(rgb, (120, 118, 113), step(patch, 0.1, 1.8) * 0.55)
    rgb = mix(rgb, (78, 65, 53), step(-patch, 0.3, 2.0) * 0.5)
    high = 0.0009 * grain
    # Cracks that run along the grain and close at both ends.
    crack = np.take_along_axis(s.noise(0.008, 0.28), cols, 1) + 0.5 * s.noise(0.3, 0.5)
    crack = step(crack, 1.75, 2.5)
    rgb = mix(rgb, (30, 23, 18), crack * 0.9)
    high -= 0.004 * crack
    for x, y, size, own in s.dots(17, 0.010, 0.032):
        at, dx, dy = s.stamp(x, y, size * 5)
        d = np.hypot(dx / size, dy / size / 1.7)
        ring = 0.5 + 0.5 * np.cos(d * 9 + own * 6)
        near = np.exp(-((d / 1.25) ** 2))
        rgb[at] = mix(rgb[at], (58, 42, 31), near * (0.55 + 0.35 * ring))
        high[at] -= 0.0012 * near * ring
    rgb *= (1 + 0.05 * s.noise(0.004, 0.02))[..., None]
    return rgb, relief(high, s), None


def stone():
    """Pale limestone, dressed with a broad chisel: slanting strokes, small holes, yellow and grey."""
    s = Sheet(1024, 1.6, 72)
    cloud, fine = s.clouds(0.6, 0.22, 0.09), s.clouds(0.02, 0.009)
    rgb = np.empty((s.n, s.n, 3), F)
    rgb[:] = (206, 197, 178)
    rgb = mix(rgb, (190, 172, 142), step(cloud, 0.1, 2.0) * 0.55)
    rgb = mix(rgb, (184, 182, 174), step(-cloud, 0.1, 2.0) * 0.6)
    rgb *= (1 + 0.035 * fine)[..., None]
    # Strokes in bands, each band with a slant of its own. A whole number of them fits the sheet.
    high = np.zeros((s.n, s.n), F)
    bands = 16
    for b in range(bands):
        rows = slice(b * s.n // bands, (b + 1) * s.n // bands)
        lean, count = s.r.uniform(0.25, 0.7) * s.r.choice([1, 1, 1, -1]), s.r.integers(95, 130)
        phase = (s.x[rows] + lean * (s.y[rows] - b * s.span / bands)) * count / s.span
        wave = phase - np.floor(phase)
        high[rows] = np.minimum(wave / 0.8, (1 - wave) / 0.2)
    worn = step(s.clouds(0.35, 0.12), -0.7, 0.9)
    high = 0.0014 * high * worn + 0.0005 * fine + 0.0012 * s.noise(0.12)
    pits = step(s.noise(0.011), 2.3, 3.2)
    high -= 0.003 * pits
    rgb = mix(rgb, (126, 113, 94), pits * 0.7)
    rgb *= (1 - 0.10 * worn * step(high.mean() - high, -0.0004, 0.0004))[..., None]
    veins = step(1 - np.abs(s.clouds(0.5, 0.2)) * 7, 0.2, 1) * step(s.noise(0.5), 0.2, 1.2)
    rgb = mix(rgb, (150, 132, 104), veins * 0.35)
    return rgb, relief(high, s), None


def tile():
    """Four courses of old pantiles, twelve to the course, each burnt a little differently."""
    s = Sheet(1024, 2.4, 73)
    rgb = np.empty((s.n, s.n, 3), F)
    high = np.zeros((s.n, s.n), F)
    rows, cols = 4, 12
    tones = np.array([(166, 92, 58), (150, 80, 52), (178, 106, 68), (134, 74, 52), (158, 98, 72), (120, 78, 60), (172, 118, 84)], F)
    lichen, dirt, fine = s.clouds(0.16, 0.05, 0.02), s.clouds(0.3, 0.1), s.clouds(0.03, 0.01)
    for a in range(rows):
        for b in range(cols):
            y, x = slice(a * s.n // rows, (a + 1) * s.n // rows), slice(b * s.n // cols, (b + 1) * s.n // cols)
            tone = tones[s.r.integers(len(tones))] * s.r.uniform(0.82, 1.14)
            rgb[y, x] = tone
            u = np.linspace(0, 1, x.stop - x.start, dtype=F)[None, :]
            # A roll at the left, then a wide shallow pan.
            wave = np.where(u < 0.34, np.sin(u / 0.34 * np.pi) * 0.024, -0.010 * np.sin((u - 0.34) / 0.66 * np.pi))
            high[y, x] = wave + s.r.uniform(-0.002, 0.002)
            shade = 1 + 11 * (wave - 0.004) - 0.35 * np.exp(-(((u - 0.35) / 0.045) ** 2)) - 0.3 * np.exp(-(((u - 0.0) / 0.03) ** 2))
            rgb[y, x] *= np.clip(shade, 0.35, 1.35)[..., None]
    rgb *= (1 + 0.07 * fine + 0.08 * dirt)[..., None]
    low = (s.y % (s.span / rows)) / (s.span / rows)
    rgb = mix(rgb, (74, 60, 48), step(dirt + 0.6 * low, 0.6, 2.2) * 0.55)
    rgb = mix(rgb, (128, 126, 92), step(lichen, 1.35, 2.3) * 0.55)
    rgb = mix(rgb, (66, 74, 44), step(lichen - 1.1 * low, 0.9, 2.2) * 0.45)
    return rgb, relief(high + 0.0008 * fine, s), None


def mud():
    """Trodden earth with lime and chips in it, and water in the hollows. The third picture says how rough
    each spot is, and the fourth number of the first where the paving shows through."""
    s = Sheet(2048, 7.0, 74)
    lumps, small, fine = s.clouds(1.1, 0.5, 0.2), s.clouds(0.11, 0.05), s.clouds(0.02, 0.008)
    # Two carts have gone the length of the sheet. Their tracks sway, and come and go.
    deep, bank = np.zeros((s.n, s.n), F), np.zeros((s.n, s.n), F)
    for middle, sway, own in ((1.55, 0.24, 0.4), (4.75, 0.30, 2.9)):
        t = 2 * np.pi * s.y / s.span
        line = middle + sway * np.sin(t + own) + 0.09 * np.sin(3 * t + 5 * own)
        for side in (-0.66, 0.66):
            d = np.abs((s.x - line - side + s.span / 2) % s.span - s.span / 2) + 0.012 * s.noise(0.12)
            deep = np.maximum(deep, 1 - step(d, 0.045, 0.125))
            bank = np.maximum(bank, np.exp(-(((d - 0.165) / 0.045) ** 2)))
    lasts = 0.25 + 0.75 * step(s.noise(1.3), -0.9, 0.5)
    deep, bank = deep * lasts, bank * lasts
    ground = 0.013 * lumps - 0.020 * deep + 0.007 * bank
    high = ground + 0.005 * small + 0.0014 * fine
    rgb = np.empty((s.n, s.n, 3), F)
    rgb[:] = (96, 82, 65)
    rgb = mix(rgb, (70, 58, 45), step(-lumps, -0.3, 1.8) * 0.75)
    rgb = mix(rgb, (124, 113, 95), step(s.clouds(0.9, 0.3), 0.1, 1.8) * 0.5)
    rgb *= (1 + 0.08 * small + 0.06 * fine)[..., None]
    # Shoes and hooves.
    for x, y, size, own in s.dots(300, 0.07, 0.12):
        at, dx, dy = s.stamp(x, y, size * 1.6)
        a = own * 6.3
        u, v = (dx * np.cos(a) + dy * np.sin(a)) / size, (dy * np.cos(a) - dx * np.sin(a)) / size / 0.42
        d = np.hypot(u, v)
        dent = step(1.15 - d, 0, 0.3)
        high[at] -= 0.009 * dent - 0.004 * np.exp(-(((d - 1.25) / 0.16) ** 2))
        rgb[at] *= (1 - 0.13 * dent)[..., None]
    # Chips lie in drifts, and the smallest are only dust. They are grey, not white, and most are trodden
    # half into the dirt: seen from a height of a man, white ones look like confetti.
    drift = s.clouds(1.3, 0.6)
    for x, y, size, own in s.dots(26000, 0.004, 0.055, 4.2):
        k = int(y / s.span * s.n) % s.n, int(x / s.span * s.n) % s.n
        if drift[k] < own * 3.3 - 1.75 or deep[k] > 0.5:
            continue
        at, dx, dy = s.stamp(x, y, size * 1.5)
        a = own * 40
        u, v = dx * np.cos(a) + dy * np.sin(a), (dy * np.cos(a) - dx * np.sin(a)) * (1.2 + own)
        n = 3 + int(own * 97) % 3
        way = np.arctan2(v, u)
        corner = np.cos(np.pi / n) / np.cos((way + own * 9) % (2 * np.pi / n) - np.pi / n)
        d = np.hypot(u, v) / (size * corner)
        on = step(1 - d, 0.0, 0.16)
        tone = np.array([158, 149, 132], F) * (0.62 + 0.42 * ((own * 53) % 1))
        shows = 0.30 + 0.62 * ((own * 31) % 1) ** 1.6
        rgb[at] = mix(rgb[at] * (1 - 0.35 * step(1.5 - d, 0, 0.5))[..., None], tone, on * shows)
        high[at] = np.maximum(high[at], high[at] * (1 - on) + on * (high[k] + size * 0.22 * shows + 0.12 * shows * (u * np.cos(own * 5) + v * np.sin(own * 5))))
    # Where the water stands. It is level, dark, and has a wet edge.
    lie = ground + 0.004 * small
    level = np.quantile(lie, 0.055)
    depth = level - lie
    pool = step(depth, 0.0, 0.0022)
    wet = step(depth, -0.009, 0.001)
    rgb = mix(rgb, rgb * 0.62, wet)
    rgb = mix(rgb, (46, 39, 31), pool * 0.8)
    rgb *= (1 - 0.2 * deep)[..., None]
    rough = 0.95 - 0.42 * np.maximum(wet, 0.8 * deep)
    rough = rough * (1 - pool) + 0.045 * pool
    high = high * (1 - pool) + level * pool
    left = np.clip(0.84 + 0.2 * s.clouds(0.7, 0.3, 0.12, 0.05), 0.25, 1)
    return np.dstack([rgb, left * 255]), relief(high, s), np.dstack([np.full_like(rough, 255), rough * 255, np.zeros_like(rough)])


def relief(high, s):
    """The normals of a height in metres, at half the size. Green points up in the picture."""
    high = high.reshape(s.n // 2, 2, s.n // 2, 2).mean(axis=(1, 3))
    k = s.n / (4 * s.span)
    dx, dy = (np.roll(high, -1, 1) - np.roll(high, 1, 1)) * k, (np.roll(high, -1, 0) - np.roll(high, 1, 0)) * k
    n = np.stack([-dx, dy, np.ones_like(dx)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True) * 127.5 + 128


def small(v):
    n = v.shape[0] // 2
    return v.reshape(n, 2, n, 2, -1).mean(axis=(1, 3))


def ktx2(data, colour):
    """RGBA8 with every smaller level. A colour is averaged in linear light, a relief as it is."""
    level = (data if data.shape[2] == 4 else np.dstack([data, np.full(data.shape[:2], 255, np.uint8)])).astype(F) / 255
    if colour:
        level[..., :3] **= 2.2
    blobs = []
    while True:
        out = level.copy()
        if colour:
            out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((subprocess.check_output(["zstd", "-q", "-T2", "-19", "-c"], input=raw), len(raw)))
        n = level.shape[0]
        if n == 1:
            break
        level = level.reshape(n // 2, 2, n // 2, 2, 4).mean(axis=(1, 3))
    # 43 is R8G8B8A8_SRGB and 37 the same in plain numbers, and so with 2 and 1 below.
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2 if colour else 1, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31 if colour else 15]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    size, after = data.shape[0], 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43 if colour else 37, 1, size, size, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for make in (oak, stone, tile, mud):
        if a.only not in (None, make.__name__):
            continue
        face, bumps, wet = make()
        for end, picture in (("", face), ("_relief", bumps), ("_wet", wet)):
            if picture is None:
                continue
            picture = np.uint8(np.clip((small(picture) if end == "_wet" else picture) + 0.5, 0, 255))
            name = f"coswald_{make.__name__}{end}"
            if a.png:
                from PIL import Image

                a.png.mkdir(parents=True, exist_ok=True)
                Image.fromarray(picture).save(a.png / f"{name}.png")
            else:
                data = ktx2(picture, not end)
                (OUT / f"{name}.ktx2").write_bytes(data)
                print(len(data), "bytes", end=" ")
            print(name, picture.shape, "mean", picture.reshape(-1, picture.shape[2]).mean(0).round())
