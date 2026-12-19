# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5"]
# ///
"""Make the shared linear RGBA tile for limewash, leaded glass and the sky."""

import argparse
from pathlib import Path
from struct import pack
import subprocess

import numpy as np


def glass_tile():
    r = np.random.default_rng(970422)
    N = 1024

    def fade(x):
        return x * x * (3.0 - 2.0 * x)

    def periodic(w, h=None):
        if h is None:
            h = w
        xf = np.arange(N, dtype=np.float32) * w / N
        yf = np.arange(N, dtype=np.float32) * h / N
        ix, iy = xf.astype(int), yf.astype(int)
        a = r.uniform(-1, 1, (h, w)).astype(np.float32)
        tx = fade(xf - ix)
        ty = fade(yf - iy)
        ax = a[:, ix] * (1.0 - tx) + a[:, (ix + 1) % w] * tx
        return (ax[iy, :] * (1.0 - ty[:, None]) + ax[(iy + 1) % h, :] * ty[:, None]).astype(
            np.float32
        )

    Y, X = np.mgrid[0:N, 0:N].astype(np.float32) / N

    # Lead, tint, cloudy inclusions and bead marks in a sheet of glass.
    w = 11
    x = X * w + 0.052 * periodic(12) + 0.026 * periodic(36) + 0.004 * periodic(156)
    y = Y * w + 0.052 * periodic(12) + 0.026 * periodic(36) + 0.004 * periodic(156)
    i = np.floor(x).astype("int32")
    j = np.floor(y).astype("int32")
    low = np.full((N, N), 16, "float32")
    hi = low.copy()
    cell = np.zeros_like(low)
    cells = r.uniform(0.10, 0.90, (w, w, 3)).astype(np.float32)
    for y0 in [-1, 0, 1]:
        for x0 in [-1, 0, 1]:
            g = cells[(j + y0) % w, (i + x0) % w]
            d2 = ((x - (i + x0) - g[:, :, 0]) ** 2 + (y - (j + y0) - g[:, :, 1]) ** 2).astype(
                np.float32
            )
            cell = np.where(d2 < low, g[:, :, 2], cell)
            hi = np.minimum(hi, np.maximum(low, d2))
            low = np.minimum(low, d2)
    gap = np.sqrt(hi) - np.sqrt(low)
    line = np.clip(1.0 - (gap - 0.011) * 75, 0, 1)
    bead = np.exp(-(((gap - 0.043) / 0.012) ** 2))
    bloom = (
        0.5
        + 0.24 * periodic(15)
        + 0.15 * periodic(42)
        + 0.16 * periodic(96)
        + 0.064 * periodic(256)
        + 0.062 * periodic(512)
        + 0.039 * periodic(N)
    )
    bevel = 0.75 * bead + 0.19 * np.abs(periodic(37) + periodic(133))
    rgba = np.stack((line, cell, bloom, bevel), axis=-1)
    return np.uint8(np.clip(rgba * 255.0 + 0.5, 0, 255))


def ktx2(data):
    """One linear RGBA8 tile. Average the four channels independently, including A."""
    size = data.shape[0]
    levels = []
    while True:
        src = data.tobytes()
        dst = subprocess.check_output(["zstd", "-q", "-T1", "-9", "-c"], input=src)
        levels.append((dst, len(src)))
        if data.shape[0] == 1:
            break
        n = data.shape[0] // 2
        data = np.uint8(data.reshape(n, 2, n, 2, 4).mean(axis=(1, 3)) + 0.5)

    # Basic data format descriptor. RGBSDA, linear transfer, 4 bytes per texel.
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 1, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 15]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)

    # VK_FORMAT_R8G8B8A8_UNORM (37), one face, Zstandard (2), no key/value data.
    after_index = 80 + 24 * len(levels)
    header = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q", 37, 1, size, size, 0, 0, 1, len(levels), 2, after_index, len(dfd), 0, 0, 0, 0
    )
    # The index starts at full resolution, the level data at the smallest mip.
    index, pixels = b"", b""
    for dst, slen in reversed(levels):
        start = after_index + len(dfd) + len(pixels)
        index = pack("<QQQ", start, len(dst), slen) + index
        pixels += dst
    return header + index + dfd + pixels


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, help="New .ktx2 file")
    args = parser.parse_args()
    packed = ktx2(glass_tile())
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with args.out.open("xb") as file:
        file.write(packed)
