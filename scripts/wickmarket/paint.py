# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Paint the plaster, the roof tiles and the willow of the Wickmarket.

    uv run scripts/wickmarket/paint.py [--png DIRECTORY] [--only plaster]

writes assets/textures/wickmarket_*.ktx2, and the same as PNG for look.py. Every picture repeats. The oak
and the dressed stone are Coswald's, and the rubble is that of the Ilvane.
"""
import argparse
import importlib.util
import os
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve()
YARD = Path(os.environ.get("COSWALD", HERE.parents[1] / "coswald"))
spec = importlib.util.spec_from_file_location("yard_paint", YARD / "paint.py")
yard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(yard)
Sheet, step, mix, relief, F = yard.Sheet, yard.step, yard.mix, yard.relief, yard.F
OUT = HERE.parents[2] / "assets/textures"


def plaster():
    """Lime on clay between the timbers: many coats, cracked, stained, and gone here and there."""
    s = Sheet(1024, 3.0, 31)
    cloud, small, fine = s.clouds(1.0, 0.4, 0.16), s.clouds(0.09, 0.035), s.clouds(0.016, 0.007)
    rgb = np.empty((s.n, s.n, 3), F)
    rgb[:] = (182, 171, 150)
    rgb = mix(rgb, (150, 136, 112), step(cloud, 0.0, 2.0) * 0.8)
    rgb = mix(rgb, (200, 193, 176), step(-cloud, 0.3, 2.0) * 0.6)
    # Rain and soot have run down it in streaks.
    run = s.noise(0.05, 1.1) + 0.6 * s.noise(0.018, 0.7)
    rgb = mix(rgb, (104, 92, 76), step(run, 0.7, 2.6) * 0.55)
    rgb = mix(rgb, (128, 112, 88), step(s.clouds(0.5, 0.2), 0.8, 2.2) * 0.6)
    rgb *= (1 + 0.045 * small + 0.03 * fine)[..., None]
    high = 0.003 * s.noise(0.35) + 0.0012 * small + 0.0004 * fine
    # Where a coat has come off, the older one or the clay shows, with an edge.
    lost = s.clouds(0.55, 0.22, 0.09, 0.04)
    thin = step(lost, 1.35, 1.44)
    rgb = mix(rgb, (150, 132, 104) * (1 + 0.07 * small)[..., None], thin * 0.85)
    high -= 0.0025 * thin
    deep = step(lost, 2.05, 2.12)
    clay = np.array((112, 86, 58), F) * (1 + 0.12 * small + 0.08 * s.noise(0.012, 0.2))[..., None]
    rgb = mix(rgb, clay, deep)
    high -= 0.007 * deep
    rim = step(lost, 1.97, 2.05) - deep
    rgb = mix(rgb, (92, 78, 60), np.clip(rim, 0, 1) * 0.5)
    # Hair cracks, by the ridges of two clouds.
    for wide, share in ((0.42, 0.9), (0.23, 0.6)):
        ridge = np.abs(s.clouds(wide, wide / 2.3, wide / 5))
        line = (1 - step(ridge, 0.004, 0.022)) * step(s.noise(0.7), 0.0, 0.9) * share
        rgb = mix(rgb, (72, 60, 46), line * 0.75)
        high -= 0.0016 * line
    return rgb, relief(high, s), None


def tile():
    """Flat clay tiles, ten to the course and twelve courses, brown with age and moss."""
    s = Sheet(1024, 1.6, 32)
    rows, cols = 12, 10
    r = s.r
    v = s.y / s.span * rows
    row = np.floor(v).astype(int)
    u = s.x / s.span * cols + 0.5 * (row % 2) + 0.05 * s.noise(0.3)
    col = np.floor(u).astype(int) % cols
    own = r.random((rows, cols, 4)).astype(F)
    pick = own[row % rows, col]
    down, across = v - row, u - np.floor(u)
    tones = np.array([(104, 84, 68), (94, 76, 62), (114, 92, 74), (84, 70, 59), (108, 94, 78), (98, 76, 60), (92, 84, 73)], F)
    rgb = tones[(pick[..., 0] * len(tones)).astype(int)] * (0.82 + 0.34 * pick[..., 1:2])
    fine, dirt, lichen = s.clouds(0.02, 0.008), s.clouds(0.25, 0.08), s.clouds(0.14, 0.05, 0.02)
    rgb *= (1 + 0.07 * fine + 0.06 * dirt)[..., None]
    # Each lies on the one below, and its foot is ragged.
    foot = down + 0.05 * s.noise(0.06) + 0.10 * (pick[..., 2] - 0.5)
    high = 0.013 * np.clip(down, 0, 1) + 0.004 * (pick[..., 3] - 0.5) * (across - 0.5)
    edge = step(foot, 0.88, 0.98)
    gap = np.maximum(edge, 1 - step(np.minimum(across, 1 - across), 0.015, 0.05))
    rgb *= (1 - 0.62 * gap)[..., None]
    high -= 0.010 * gap
    rgb *= (1 - 0.25 * step(0.16 - down, 0, 0.16))[..., None]
    rgb = mix(rgb, (120, 122, 96), step(lichen, 1.4, 2.6) * 0.38)
    rgb = mix(rgb, (66, 68, 48), step(dirt + 1.1 * down - 0.4, 1.3, 2.8) * 0.5)
    return rgb, relief(high + 0.0006 * fine, s), None


def wicker():
    """Willow rods woven round stakes."""
    s = Sheet(512, 0.8, 33)
    rods, stakes = 36, 16
    v, u = s.y / s.span * rods, s.x / s.span * stakes
    row, col = np.floor(v).astype(int), np.floor(u).astype(int)
    over = (row + col) % 2
    arch = np.sin((v - row) * np.pi) ** 0.7
    bend = np.sin((u - col) * np.pi)
    lift = np.where(over == 1, bend, -0.55 * bend)
    tone = s.r.random(rods)[row % rods]
    rgb = np.empty((s.n, s.n, 3), F)
    rgb[:] = (150, 116, 74)
    rgb *= (0.68 + 0.5 * tone)[..., None]
    rgb *= (0.34 + 0.66 * arch)[..., None] * (0.74 + 0.26 * lift)[..., None]
    rgb *= (1 + 0.06 * s.noise(0.05, 0.004))[..., None]
    return np.clip(rgb, 0, 255), None, None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for make in (plaster, tile, wicker):
        if a.only not in (None, make.__name__):
            continue
        face, bumps, _ = make()
        for end, picture in (("", face), ("_relief", bumps)):
            if picture is None:
                continue
            picture = np.uint8(np.clip(picture + 0.5, 0, 255))
            name = f"wickmarket_{make.__name__}{end}"
            if a.png:
                from PIL import Image

                a.png.mkdir(parents=True, exist_ok=True)
                Image.fromarray(picture).save(a.png / f"{name}.png")
            else:
                (OUT / f"{name}.ktx2").write_bytes(yard.ktx2(picture, not end))
            print(name, picture.shape, "mean", picture.reshape(-1, 3).mean(0).round())
