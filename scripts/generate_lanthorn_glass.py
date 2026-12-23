# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Make the painted glass of the Lanthorn's tall windows: two lights side by side.

One tile is as wide as a window and as high. The colours are those of the Great Rose:
deep blue and sky blue, gold and a little red, between dark leads.
"""

import argparse
from pathlib import Path

import numpy as np

from generate_lanthorn_limestone import ktx2

N = 1024
DEEP, SKY, PALE = np.array([14, 34, 196.0]), np.array([32, 128, 214.0]), np.array([112, 190, 232.0])
GOLD, RED, LEAD = np.array([222, 158, 58.0]), np.array([186, 20, 34.0]), np.array([7, 6, 9.0])


def light(r, turn):
    """One light, N / 2 wide and N high, seamless from top to bottom."""
    w = N // 2
    y, x = np.mgrid[0:N, 0:w].astype(float)
    rgb = np.zeros((N, w, 3))
    lead = np.zeros((N, w))

    def paint(where, colour, glow):
        rgb[where] = (np.asarray(colour) * glow[..., None])[where] if np.ndim(glow) else np.asarray(colour) * glow

    # The field: lozenges of deep blue, each its own depth.
    step = 74.0
    a, b = (x + 0.5 * y * w / 512) / step, (x - 0.5 * y * w / 512) / step
    period = N * 0.5 / step
    a, b = a * round(period) / period, b * round(period) / period
    ia, ib = np.floor(a).astype(int), np.floor(b).astype(int)
    depth = r.uniform(0.62, 1.3, (64, 64))
    pick = r.random((64, 64))
    m = round(period)
    ka, kb = ia % 64, (ib + 32 * m) % 64
    # The pattern runs into itself after one tile: a grows and b falls by m.
    ka, kb = (ia + ib) % 64, (ia - ib) % (2 * m)
    glow = depth[ka, kb]
    field = np.where((pick[ka, kb] < 0.24)[..., None], SKY, DEEP)
    rgb[:] = field * glow[..., None]
    near = np.minimum(np.minimum(a - ia, ia + 1 - a), np.minimum(b - ib, ib + 1 - b)) * step * 0.7
    lead = np.maximum(lead, np.clip((3.6 - near) / 1.6, 0, 1))
    # A gold bead where the leads cross, here and there.
    cross = np.hypot(np.minimum(a - ia, ia + 1 - a), np.minimum(b - ib, ib + 1 - b)) * step
    ra, rb = np.rint(a).astype(int), np.rint(b).astype(int)
    bead = (cross < 11) & (((ra + rb) % 4) == 0)
    rgb[bead] = GOLD * 0.95
    lead[bead] = np.clip((cross[bead] - 8.5) / 2, 0, 1)

    def cover(shape, soft=1.6):
        return np.clip(0.5 - shape / soft, 0, 1)

    # Two medallions to a tile, a rosette between them.
    for k in range(-1, 3):
        cy, cx = 256 + 512 * k, w / 2
        dx, dy = x - cx, y - cy
        lobes = [np.hypot(dx - 82 * np.cos(t), dy - 82 * np.sin(t)) - 88 for t in np.arange(4) * np.pi / 2 + turn]
        foil = np.minimum.reduce(lobes)
        ang, rad = np.arctan2(dy, dx), np.hypot(dx, dy)
        inside = cover(foil + 27)
        panes = np.floor((ang + np.pi) / (np.pi / 8)).astype(int) % 16
        ringed = np.floor(rad / 44).astype(int)
        tone = r.uniform(0.75, 1.3, (16, 8))[panes, np.clip(ringed, 0, 7)]
        colour = np.where((ringed % 2 == 0)[..., None], SKY, np.where((panes % 4 == 0)[..., None], PALE, SKY * 0.85)) * tone[..., None]
        for shape, c in ((foil + 0, LEAD), (foil + 11, GOLD * 0.9), (foil + 22, LEAD)):
            t = cover(shape)[..., None]
            rgb[:] = rgb * (1 - t) + c * t
            lead *= 1 - t[..., 0]
        rgb[:] = rgb * (1 - inside[..., None]) + colour * inside[..., None]
        fold = np.abs((ang / (np.pi / 8) + 8) % 1 - 0.5)
        spoke = np.clip((3 - (0.5 - fold) * np.pi / 8 * rad) / 1.5, 0, 1) * inside
        hoop = np.clip((2.8 - np.abs((rad / 44) % 1 * 44 - 1)) / 1.5, 0, 1) * inside
        lead[:] = np.maximum(lead, np.maximum(spoke, hoop))
        # A red pane in one lobe, a gold leaf star and a red heart.
        lobe = cover(np.hypot(dx - 100 * np.cos(turn + np.pi / 2), dy - 100 * np.sin(turn + np.pi / 2)) - 36)
        rgb[:] = rgb * (1 - lobe[..., None]) + RED * lobe[..., None]
        leaf = rad - 78 * (0.42 + 0.58 * np.abs(np.cos(2 * (ang - turn - np.pi / 4))) ** 1.4)
        t = cover(leaf - 7)
        rgb[:] = rgb * (1 - t[..., None]) + LEAD * t[..., None]
        lead *= 1 - t
        t = cover(leaf)
        vein = 0.82 + 0.3 * np.abs(np.sin(4 * (ang - turn)))
        rgb[:] = rgb * (1 - t[..., None]) + GOLD * vein[..., None] * t[..., None]
        t = cover(rad - 13)
        rgb[:] = rgb * (1 - t[..., None]) + RED * 1.1 * t[..., None]
        # Between the medallions.
        dy = y - (cy + 256)
        rad, ang = np.hypot(dx, dy), np.arctan2(dy, dx)
        for shape, c in ((rad - 66, LEAD), (rad - 58, RED), (rad - 42, LEAD), (rad - 36, GOLD), (rad - 15, LEAD), (rad - 11, SKY)):
            t = cover(shape)
            rgb[:] = rgb * (1 - t[..., None]) + c * t[..., None]
            lead *= 1 - t
        lead[:] = np.maximum(lead, np.clip((2.6 - np.abs(np.sin(3 * ang)) * rad / 3) / 1.5, 0, 1) * (rad < 58) * (rad > 15))

    # The border: short panes of blue, gold and red between two leads.
    for edge in (x, w - 1 - x):
        strip = edge < 58
        cell = np.floor(y / 64).astype(int) % 16
        order = np.array([0, 3, 0, 2, 0, 3, 0, 1] * 2)[cell]
        colours = np.stack([DEEP * 1.15, RED, GOLD * 0.95, SKY])[order]
        tone = r.uniform(0.8, 1.2, 16)[cell]
        rgb[strip] = (colours * tone[..., None])[strip]
        lead[strip] = 0
        cut = np.minimum(y % 64, 64 - y % 64)
        lead = np.maximum(lead, np.clip((4 - cut) / 1.6, 0, 1) * strip)
        lead = np.maximum(lead, np.clip((13 - edge) / 2, 0, 1))
        lead = np.maximum(lead, np.clip((5.5 - np.abs(edge - 60)) / 1.6, 0, 1))
    return rgb, lead


def make(seed=39811):
    r = np.random.default_rng(seed)
    halves = [light(r, 0.0), light(r, np.pi / 4)]
    rgb = np.concatenate([h[0] for h in halves], 1)
    lead = np.concatenate([h[1] for h in halves], 1)

    def noise(w):
        a = r.uniform(-1, 1, (w, w))
        t = np.arange(N) * w / N
        i, f = t.astype(int), t % 1
        f = f * f * (3 - 2 * f)
        row = a[:, i] * (1 - f) + a[:, (i + 1) % w] * f
        return row[i] * (1 - f[:, None]) + row[(i + 1) % w] * f[:, None]

    # Blown glass: clouds, bubbles and a darker rim of dirt at every lead.
    shade = 1 + 0.16 * noise(24) + 0.14 * noise(64) + 0.12 * noise(170)
    rgb = rgb * shade[..., None] + 30 * np.clip(noise(120) - 0.55, 0, 1)[..., None]
    rgb = rgb * (1 - lead[..., None]) + LEAD * lead[..., None]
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
