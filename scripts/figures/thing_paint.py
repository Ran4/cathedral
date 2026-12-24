"""Paint what the things people carry are made of: woven wool, grained wood, and all else.

    uv run --with numpy python scripts/figures/thing_paint.py

Writes assets/textures/npc/things.ktx2, 1024 x 1024: three bands that repeat along the picture,
half a millimetre to a pixel. Neutral grey, for the game lays the colour of each part over it
(`models::painted` in src/smart_actors/hands.rs, which also knows where the bands lie).
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent)]

from generate_lanthorn_limestone import ktx2  # noqa: E402

SIZE = 1024
# Top and height of each band, in pixels.
CLOTH, WOOD, PLAIN = (0, 512), (512, 256), (768, 256)
NEUTRAL = 182.0


def noise(r, shape, across, along):
    """Smooth noise that repeats on all sides, its lumps so many pixels high and wide."""
    h, w = shape
    y, x = np.fft.fftfreq(h)[:, None], np.fft.rfftfreq(w)[None]
    keep = np.exp(-2 * np.pi**2 * ((y * across / 2.5) ** 2 + (x * along / 2.5) ** 2))
    out = np.fft.irfft2(np.fft.rfft2(r.normal(size=shape)) * keep, shape)
    return out / out.std()


def cloth(r):
    """A plain twill in thick yarn, fulled until it is soft, with worn and greasy places."""
    h, w = CLOTH[1], SIZE
    threads, rows = 200, 100
    Y, X = np.mgrid[0:h, 0:w] + 0.5
    Y = Y + 0.9 * noise(r, (h, w), 26, 60)
    X = X + 0.9 * noise(r, (h, w), 60, 26)
    a, b = X / w * threads, Y / h * rows
    i, j = np.floor(a).astype(int) % threads, np.floor(b).astype(int) % rows
    over = (i + j) % 4 < 2  # the warp lies on top
    round_ = np.where(over, np.cos((a % 1 - 0.5) * np.pi), np.cos((b % 1 - 0.5) * np.pi))
    yarn = np.where(over, r.normal(size=threads)[i], r.normal(size=rows)[j])
    k = 0.74 + 0.30 * round_ + 0.055 * yarn
    k *= 1 + 0.060 * noise(r, (h, w), 2.2, 2.2)
    k *= 1 + 0.075 * noise(r, (h, w), 70, 110) + 0.045 * noise(r, (h, w), 16, 22)
    return k * (1 - 0.20 * np.clip(noise(r, (h, w), 60, 60) - 1.1, 0, 1.2))


def wood(r):
    """Grain along the picture, darker streaks, and cracks that open and close."""
    shape = (WOOD[1], SIZE)
    drift = 9 * noise(r, shape, 60, 260)
    rows = (np.arange(shape[0])[:, None] + drift).astype(int) % shape[0]
    along = lambda across, long: np.take_along_axis(noise(r, shape, across, long), rows, 0)
    k = 1 + 0.10 * along(3.0, 190) + 0.10 * along(8.0, 300) + 0.07 * along(26, 400)
    crack = np.clip(along(3.4, 150) - 1.25, 0, 1)
    k *= 1 - 0.55 * crack
    return k * (1 + 0.045 * noise(r, shape, 1.6, 5)) * (1 + 0.05 * noise(r, shape, 40, 60))


def plain(r):
    """Clay, crust, bone and iron: a little uneven, a little soiled."""
    shape = (PLAIN[1], SIZE)
    k = 1 + 0.045 * noise(r, shape, 2.0, 2.0) + 0.05 * noise(r, shape, 9, 12) + 0.07 * noise(r, shape, 50, 60)
    return k * (1 - 0.16 * np.clip(noise(r, shape, 14, 14) - 1.4, 0, 1))


def paint():
    out = np.zeros((SIZE, SIZE))
    want = (NEUTRAL / 255) ** 2.2
    for (top, high), band in ((CLOTH, cloth), (WOOD, wood), (PLAIN, plain)):
        light = np.clip(band(np.random.default_rng(700 + top)), 0.05, None) ** 2.2
        out[top : top + high] = light * want / light.mean()  # a colour laid over it comes out true
    grey = np.clip(out, 0, 1) ** (1 / 2.2) * 255
    return np.repeat(np.uint8(np.clip(grey + 0.5, 0, 255))[..., None], 3, 2)


if __name__ == "__main__":
    picture = paint()
    target = HERE.parents[1] / "assets/textures/npc/things.ktx2"
    target.write_bytes(ktx2(picture))
    print("wrote", target, target.stat().st_size, "bytes")
