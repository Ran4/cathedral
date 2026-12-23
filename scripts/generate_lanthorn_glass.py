# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Make the painted glass of the Lanthorn's tall windows: two lights side by side.

One tile is as wide as a window and as high. Colours and shapes are those of the Great Rose:
long petals of sky blue on deep blue, a gold leaf, one red stone. The shapes are large, so
that the windows stay blue from the far side of the square.
"""

import argparse
from pathlib import Path

import numpy as np

from generate_lanthorn_limestone import ktx2

N = 1024
DEEP, MID, SKY, PALE = (np.array(c, float) for c in ([10, 22, 168], [16, 62, 196], [34, 132, 212], [120, 192, 232]))
GOLD, RED, LEAD = (np.array(c, float) for c in ([226, 164, 66], [176, 18, 34], [6, 6, 10]))


def light(r, late):
    """One light, N / 2 wide and N high, seamless from top to bottom: a single tall petal,
    like those of the rose, sky blue at the head and with a gold leaf at its foot."""
    w = N // 2
    y, x = np.mgrid[0:N, 0:w].astype(float)
    dx = x - w / 2

    def cover(shape, soft=1.8):
        return np.clip(0.5 - shape / soft, 0, 1)

    def lay(rgb, t, colour):
        return rgb * (1 - t[..., None]) + colour * t[..., None]

    # The ground: large panes of deep blue between slanting leads.
    slant = np.abs(dx) * 0.55
    band = np.floor((y + slant) / 128).astype(int) % 8
    half = (dx > 0).astype(int)
    depth = r.uniform(0.7, 1.25, (8, 2))[band, half]
    ground = np.where((r.random((8, 2)) < 0.3)[band, half][..., None], MID, DEEP) * depth[..., None]
    cut = np.minimum((y + slant) % 128, 128 - (y + slant) % 128)
    lead = np.clip((4.2 - cut) / 1.8, 0, 1)
    lead = np.maximum(lead, np.clip((4 - np.abs(dx)) / 1.8, 0, 1))
    rgb = lay(ground, lead, LEAD)

    # The petal: two arcs that meet in a point above and below.
    for lap in (-N, 0, N):
        v = (y - N / 2 - lap) / (N * 0.47)
        wide = 176 * np.clip(1 - np.abs(v) ** 2.2, 0, 1) ** 0.62
        edge = np.where(np.abs(v) < 1, np.abs(dx) - wide, 99.0)
        # Its panes run from pale at the head to blue at the foot, five rows and two sides.
        row = np.clip(np.floor((v + 1) * 2.5 + 0.10 * np.abs(dx) / 60), 0, 4).astype(int)
        shades = np.stack([PALE * 0.92, SKY, MID * 1.25, MID * 1.05, DEEP * 1.35])
        tone = r.uniform(0.86, 1.14, (5, 2))[row, half]
        inner = shades[row] * tone[..., None]
        step = ((v + 1) * 2.5 + 0.10 * np.abs(dx) / 60) % 1
        seam = np.clip((4 - np.minimum(step, 1 - step) * N * 0.47 / 2.5) / 1.8, 0, 1)
        seam = np.maximum(seam, np.clip((3.6 - np.abs(dx)) / 1.8, 0, 1))
        inner = lay(inner, seam, LEAD)
        for shape, colour in ((edge - 15, LEAD), (edge - 6, GOLD), (edge + 4, LEAD)):
            rgb = lay(rgb, cover(shape), colour)
        t = cover(edge + 13)
        rgb = rgb * (1 - t[..., None]) + inner * t[..., None]
        # The leaf at the foot: one tall blade and two that bend aside.
        foot = y - lap - N * 0.88
        for lean, long, thick in ((0.0, 250, 34), (0.62, 185, 27), (-0.62, 185, 27)):
            along = -(foot * np.cos(lean)) + dx * np.sin(lean)
            across = dx * np.cos(lean) + foot * np.sin(lean)
            s = np.clip(along / long, 0, 1)
            blade = np.where((along > 0) & (along < long), np.abs(across) - thick * np.sin(np.pi * s ** 0.8), 60.0)
            rgb = lay(rgb, cover(blade - 7), LEAD)
            vein = 0.86 + 0.2 * np.clip(np.abs(across) / thick, 0, 1)
            t = cover(blade)
            rgb = rgb * (1 - t[..., None]) + GOLD * vein[..., None] * t[..., None]
        if late:
            # A small flower where the other light has only blue.
            rad, ang = np.hypot(dx, y - lap - N * 0.30), np.arctan2(y - lap - N * 0.30, dx)
            flower = rad - 62 * (0.62 + 0.38 * np.abs(np.cos(2.5 * ang)))
            rgb = lay(rgb, cover(flower - 7), LEAD)
            rgb = lay(rgb, cover(flower), GOLD)
            rgb = lay(rgb, cover(rad - 17), RED)
        # One red stone between petal and petal.
        gem = np.abs(dx) * 0.9 + np.abs(y - lap) * 0.62 - 38
        rgb = lay(rgb, cover(gem - 7), LEAD)
        rgb = lay(rgb, cover(gem), RED)
    # A plain fillet of sky blue along the stone.
    side = np.minimum(x, w - 1 - x)
    strip = np.floor(y / 128).astype(int) % 8
    rgb = lay(rgb, cover(side - 40), SKY * 0.82)
    rgb = rgb * np.where(side < 40, r.uniform(0.8, 1.12, 8)[strip], 1)[..., None]
    rgb = lay(rgb, np.clip((4 - np.minimum(y % 128, 128 - y % 128)) / 1.8, 0, 1) * (side < 40), LEAD)
    rgb = lay(rgb, np.clip((6 - np.abs(side - 42)) / 1.8, 0, 1), LEAD)
    return lay(rgb, np.clip((15 - side) / 2, 0, 1), LEAD)


def make(seed=39811):
    r = np.random.default_rng(seed)
    rgb = np.concatenate([light(r, False), light(r, True)], 1)

    def noise(w):
        a = r.uniform(-1, 1, (w, w))
        t = np.arange(N) * w / N
        i, f = t.astype(int), t % 1
        f = f * f * (3 - 2 * f)
        row = a[:, i] * (1 - f) + a[:, (i + 1) % w] * f
        return row[i] * (1 - f[:, None]) + row[(i + 1) % w] * f[:, None]

    # Blown glass: clouds and bubbles.
    shade = 1 + 0.13 * noise(16) + 0.12 * noise(56) + 0.10 * noise(170)
    rgb = rgb * shade[..., None]
    return np.uint8(np.clip(rgb + 0.5, 0, 255))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    picture = make()
    if a.png:
        from PIL import Image

        Image.fromarray(picture).save(a.png)
    a.out.write_bytes(ktx2(picture))
    print("mean", picture.reshape(-1, 3).mean(0), "bytes", a.out.stat().st_size)
