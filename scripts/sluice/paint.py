# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Paint the stone of the Old Sluice: the rubble of its walls with the relief of it, and the
plain face of a dressed block, for what is cut one stone at a time, and what is left of a coat of
lime. Nothing is downloaded.

    uv run --script scripts/sluice/paint.py [--png DIRECTORY]
"""
import argparse
import subprocess
from pathlib import Path
from struct import pack

import numpy as np

OUT = Path(__file__).resolve().parents[2] / "assets/textures"
F = np.float32
# Metres across each picture.
# The wall is drawn at 6.4 m and laid at 7.2, for the stones of a water gate are large.
WALL_M, BLOCK_M, LIME_M = 6.4, 2.4, 3.0
# How much of the depth of the joints is kept. With all of it the high sun draws every edge.
RELIEF = 0.75


class Sheet:
    """A square picture of `n` pixels over `span` metres that repeats both ways. Row 0 is the top."""

    def __init__(self, n, span, seed):
        self.n, self.span = n, span
        self.r = np.random.default_rng(seed)
        self.at = (np.arange(n, dtype=F) + 0.5) * span / n

    def noise(self, across, down=None):
        """Smooth noise with waves of so many metres, whole ones over the picture."""
        nx, ny = (max(1, round(self.span / m)) for m in (across, down or across))
        a = self.r.uniform(-1, 1, (ny, nx)).astype(F)
        x, y = (np.arange(self.n, dtype=F) * k / self.n for k in (nx, ny))
        ix, iy = x.astype(int), y.astype(int)
        tx, ty = (t * t * (3 - 2 * t) for t in (x - ix, y - iy))
        row = a[:, ix % nx] * (1 - tx) + a[:, (ix + 1) % nx] * tx
        return row[iy % ny] * (1 - ty[:, None]) + row[(iy + 1) % ny] * ty[:, None]

    def clouds(self, *waves):
        total = sum(0.6**k for k in range(len(waves)))
        return sum(0.6**k * self.noise(m) for k, m in enumerate(waves)) / total

    def cuts(self, least, most, wide):
        """Pieces between `least` and `most` that fill `wide`."""
        sizes = []
        while sum(sizes) < wide - 0.6 * least:
            sizes.append(self.r.uniform(least, most))
        return np.concatenate([[0], np.cumsum(np.array(sizes) * wide / sum(sizes))])


def step(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a * (1 - t[..., None]) + b * t[..., None]


def rubble(s):
    """Squared blocks in uneven courses, patched for four hundred years: the way to the nearest
    joint, the number of the stone and how many there are."""
    courses = s.cuts(0.19, 0.28, s.span)
    wob = lambda k: k * (s.noise(0.33) + 0.55 * s.noise(0.12) + 0.3 * s.noise(0.05))
    x = (s.at[None] + wob(0.012)) % s.span
    y = (s.at[:, None] + wob(0.011) + 0.020 * s.noise(2.1, 0.8)) % s.span
    row = np.clip(np.searchsorted(courses, y, side="right") - 1, 0, len(courses) - 2)
    near = np.full(x.shape, 9.0, F)
    stone = np.zeros(x.shape, np.int32)
    up = np.minimum(y - courses[row], courses[row + 1] - y)
    count = 0
    for k in range(len(courses) - 1):
        high = courses[k + 1] - courses[k]
        ends = s.cuts(0.85 * high, 2.3 * high, s.span)
        here = row == k
        at = (x[here] + s.r.uniform(0, s.span)) % s.span
        c = np.clip(np.searchsorted(ends, at, side="right") - 1, 0, len(ends) - 2)
        side = np.minimum(at - ends[c], ends[c + 1] - at)
        # One block in seven is made up of two flat ones.
        split = s.r.random(len(ends)) < 0.09
        middle = np.abs(y[here] - (courses[k] + high * 0.52))
        two = split[c] & (high > 0.22)
        up_here = up[here]
        up_here[two] = np.minimum(up_here[two], middle[two])
        up[here] = up_here
        upper = two & (y[here] > courses[k] + high * 0.52)
        near[here] = side
        stone[here] = count + 2 * c + upper
        count += 2 * len(ends)
    # Worn corners: near both joints counts as nearer.
    k = 0.05
    joint = np.minimum(near, up) - np.maximum(k - np.abs(near - up), 0) ** 2 / (4 * k)
    return joint, stone, count


def wall():
    s = Sheet(2048, WALL_M, 41417)
    joint, stone, count = rubble(s)
    r = s.r
    grain = s.clouds(0.045, 0.02, 0.0095)
    cloud = s.clouds(1.6, 0.6, 0.24)
    ragged = joint + 0.0045 * s.noise(0.03) + 0.003 * s.noise(0.0125)
    face = step(ragged, 0.002, 0.014)
    # For the relief a stone rounds off over the breadth of a finger.
    dome = step(ragged, -0.002, 0.036)
    light = np.clip(r.normal(0, 0.055, count), -0.16, 0.12)
    warm = np.clip(r.normal(0, 0.008, count), -0.016, 0.022)
    tone = np.array([175, 167, 155], F) * (1 + light[:, None])
    tone *= np.stack([1 + warm, np.ones(count), 1 - 1.7 * warm], 1)
    rgb = tone[stone].astype(F) * (1 + 0.21 * grain + 0.11 * cloud)[..., None]
    # Tool marks and the bedding of the stone.
    bed = s.noise(0.5, 0.022) * 0.6 + s.noise(0.2, 0.011) * 0.4
    rgb *= (1 + 0.055 * bed * r.uniform(0, 1.7, count).astype(F)[stone])[..., None]
    pits = np.clip(s.noise(0.021) * 0.65 + s.noise(0.0095) * 0.55 - 0.46, 0, 1) * 2.0
    pits *= r.uniform(0.0, 0.9, count).astype(F)[stone] * face
    rgb *= (1 - 0.42 * pits)[..., None]
    rgb *= (1 - 0.20 * (1 - step(joint, 0.010, 0.060)) * face)[..., None]
    # The lime of the joints is paler than the stone where it holds, and gone in places.
    gone = step(s.clouds(0.8, 0.27, 0.1), -0.26, 0.20)
    lime = np.array([178, 168, 150], F) * (1 + 0.14 * grain + 0.09 * cloud)[..., None]
    lime *= (1 - 0.63 * gone)[..., None]
    rgb = mix(lime, rgb, face)
    # Smeared over the edges by those who pointed the wall anew.
    smear = step(s.clouds(0.55, 0.19, 0.06), 0.20, 0.55) * (1 - step(joint, 0.012, 0.075))
    rgb = mix(rgb, np.array([181, 172, 155], F) * (1 + 0.13 * grain)[..., None], 0.7 * smear)
    # Soot in the pores, a little lichen, faint runs of water.
    soot = np.clip(s.clouds(0.5, 0.17, 0.05) + 0.35 * grain - 0.18, 0, 1)
    rgb *= (1 - 0.42 * soot)[..., None]
    lichen = np.clip(s.noise(0.17) + 0.8 * s.noise(0.06) + 0.4 * grain - 1.02, 0, 1)
    rgb = mix(rgb, np.array([178, 164, 118], F) * np.ones_like(rgb), np.clip(1.0 * lichen, 0, 0.35))
    run = np.clip(s.noise(0.11, 1.6) * 0.5 + s.noise(0.26, 3.2) * 0.5 + 0.3 * cloud, 0, 1)
    rgb *= (1 - 0.17 * run)[..., None]

    out = r.normal(0, 0.006, count).astype(F)[stone]
    lean = r.normal(0, 0.0025, count).astype(F)[stone] * s.noise(0.9)
    high = dome * (0.015 + out + lean) + 0.0035 * grain * (0.35 + face)
    high += 0.0042 * s.noise(0.11) * face - 0.0055 * pits - 0.006 * gone * (1 - face)
    high += 0.008 * smear * (1 - face)
    high *= RELIEF
    return np.uint8(np.clip(rgb + 0.5, 0, 255)), relief(high, s, 0.42)


def block():
    """The face of one dressed stone. No joint runs over it."""
    s = Sheet(1024, BLOCK_M, 2718)
    grain = s.clouds(0.05, 0.021, 0.0095)
    cloud = s.clouds(0.8, 0.31, 0.12)
    bed = s.noise(0.6, 0.025) * 0.6 + s.noise(0.24, 0.012) * 0.4
    rgb = np.array([152, 147, 138], F) * (1 + 0.20 * grain + 0.15 * cloud + 0.05 * bed)[..., None]
    pits = np.clip(s.noise(0.024) * 0.6 + s.noise(0.0105) * 0.6 - 0.44, 0, 1) * 2.0
    soot = np.clip(s.clouds(0.4, 0.13, 0.05) + 0.3 * grain - 0.15, 0, 1)
    rgb *= (1 - 0.40 * pits)[..., None] * (1 - 0.42 * soot)[..., None]
    return np.uint8(np.clip(rgb + 0.5, 0, 255))


def lime():
    """Lime-wash that has come off in flakes, thin at its edges. It is laid before the stone."""
    s = Sheet(1024, LIME_M, 1618)
    grain = s.clouds(0.05, 0.021, 0.0095)
    cloud = s.clouds(0.9, 0.35, 0.12)
    holds = s.clouds(0.7, 0.26, 0.10, 0.042, 0.018)
    # It wore off the courses first where they stand out.
    holds += 0.10 * s.noise(0.5, 0.11)
    alpha = step(holds, -0.16, 0.20) * (0.80 + 0.12 * grain)
    rgb = np.array([182, 177, 168], F) * (1 + 0.09 * grain + 0.12 * cloud)[..., None]
    rgb *= (1 - 0.25 * (1 - step(holds, -0.05, 0.30)))[..., None]
    return np.uint8(np.clip(np.dstack([rgb, alpha * 255]) + 0.5, 0, 255))


def relief(high, s, most):
    """The normals of a height in metres, at half the size. Green points up in the picture. No slope is
    steeper than `most`: the sun strokes along the wall of the lane, and lit every steep edge like a wire."""
    high = high.reshape(s.n // 2, 2, s.n // 2, 2).mean(axis=(1, 3))
    k = s.n / (4 * s.span)
    dx = (np.roll(high, -1, 1) - np.roll(high, 1, 1)) * k
    dy = (np.roll(high, -1, 0) - np.roll(high, 1, 0)) * k
    ease = 1 / np.sqrt(1 + (dx * dx + dy * dy) / most**2)
    n = np.stack([-dx * ease, dy * ease, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return np.uint8(np.clip(n * 127.5 + 128, 0, 255))


def ktx2(rgb, colour):
    """RGBA8 with every smaller level. A colour is averaged in linear light, a relief as it is."""
    rgba = rgb if rgb.shape[2] == 4 else np.dstack([rgb, np.full(rgb.shape[:2], 255, np.uint8)])
    level = rgba.astype(F) / 255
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
        if not colour:
            way = level[..., :3] * 2 - 1
            way /= np.maximum(np.linalg.norm(way, axis=-1, keepdims=True), 1e-6)
            level[..., :3] = way * 0.5 + 0.5
    # 43 is R8G8B8A8_SRGB and 37 the same in plain numbers, and so with 2 and 1 below.
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2 if colour else 1, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31 if colour else 15]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    size, after = rgb.shape[0], 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q", 43 if colour else 37, 1, size, size, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    colour, height = wall()
    for name, picture, is_colour in [
        ("sluice_stone", colour, True),
        ("sluice_stone_relief", height, False),
        ("sluice_block", block(), True),
        ("sluice_lime", lime(), True),
    ]:
        if a.png:
            from PIL import Image

            Image.fromarray(picture).save(a.png / f"{name}.png")
        data = ktx2(picture, is_colour)
        (OUT / f"{name}.ktx2").write_bytes(data)
        print(name, picture.shape[0], "mean", picture.reshape(-1, picture.shape[2]).mean(0).round(), len(data), "bytes")
