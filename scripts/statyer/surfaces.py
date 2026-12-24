# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Paint the two surfaces of the statues, seen close: weathered bronze and dressed limestone. Both
are near white and lie over the colours of the model, which carry the age of the whole figure.

    uv run --script scripts/statyer/surfaces.py [--png DIRECTORY] [bronze|stone ...]
"""
import argparse
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "gaunt")]

from paint import OUT, Sheet, ktx2, mix, relief, step  # noqa: E402


def toned(rgb, mean):
    """Brings the picture to a mean, so that the model's colours are the ones that are seen."""
    return np.clip(rgb * (mean / rgb.mean((0, 1))), 0, 1) ** (1 / 2.2) * 255


def bronze():
    """1.6 by 3.2 m. The rain has run down it for longer than anyone has counted."""
    s = Sheet(512, 1024, 1.6, 3.2, 41)
    ones = np.ones((s.h, s.w, 3), np.float32)
    cloud = s.clouds(0.5, 0.22, 0.10, 0.05)
    runs = 0.6 * s.noise(0.055, 1.1) + 0.45 * s.noise(0.025, 0.7) + 0.35 * cloud
    crust = step(s.clouds(0.09, 0.04, 0.02) + 0.35 * cloud, 0.06, 0.34)
    pits = step(s.noise(0.016) + 0.5 * s.noise(0.008), 0.62, 1.05)
    c = ones * [0.80, 0.80, 0.78] * (1 + 0.16 * cloud)[..., None]
    c = mix(c, ones * [0.92, 1.10, 1.02], 0.60 * step(runs, 0.10, 0.62))
    c = mix(c, ones * [0.52, 0.47, 0.40], 0.55 * step(-runs, 0.22, 0.70))
    c = mix(c, ones * [1.02, 1.16, 1.10], 0.34 * crust)
    c = mix(c, ones * [0.40, 0.36, 0.30], 0.60 * pits)
    height = 0.0013 * crust + 0.0013 * s.clouds(0.16, 0.08) + 0.0010 * s.noise(0.012) - 0.0028 * pits + 0.0012 * step(runs, 0.1, 0.6)
    return {"statue_bronze": (toned(c, 0.78), True), "statue_bronze_relief": (relief(height, s), False)}


def stone():
    """2 by 2 m of limestone, dressed with a broad chisel and long out in the weather."""
    s = Sheet(512, 512, 2.0, 2.0, 57)
    ones = np.ones((s.h, s.w, 3), np.float32)
    cloud = s.clouds(0.7, 0.3, 0.14, 0.06)
    grain = s.noise(0.012) + 0.7 * s.noise(0.0065)
    # Strokes in bands, each band leaning its own way.
    X, Y = np.meshgrid(s.x, s.y)
    band = np.floor((Y + 0.012 * s.noise(0.5)) / 0.125).astype(int)
    lean = np.random.default_rng(3).choice([-1, 1, 2, -2], 16)[band % 16] * 0.5
    stroke = np.sin(2 * np.pi * (np.round(2.0 / 0.032) * X / 2.0 + np.round(8 * lean) * Y / 0.125 / 16) + 1.2 * s.noise(0.2))
    left = step(s.clouds(0.5, 0.2), -0.25, 0.30)  # where the weather has left them
    pores = step(s.noise(0.0115) + 0.5 * s.noise(0.007) + 0.45 * s.noise(0.35), 0.88, 1.30)
    shells = step(s.noise(0.055, 0.016) + 0.3 * grain, 0.80, 1.05)
    lichen = step(s.clouds(0.16, 0.07, 0.03) + 0.25 * s.noise(0.9), 0.26, 0.40)
    c = ones * [0.84, 0.82, 0.77] * (1 + 0.15 * cloud + 0.07 * grain + 0.05 * stroke * left)[..., None]
    c = mix(c, ones * [0.98, 0.93, 0.83], 0.45 * step(s.clouds(0.6, 0.25), 0.05, 0.5))
    c = mix(c, ones * [0.58, 0.56, 0.52], 0.50 * step(-cloud, 0.10, 0.45))
    c = mix(c, ones * [0.42, 0.38, 0.31], 0.75 * pores)
    c = mix(c, ones * [1.05, 1.02, 0.95], 0.40 * shells)
    c = mix(c, ones * [0.66, 0.68, 0.60], 0.42 * lichen)
    height = 0.0012 * stroke * left + 0.0050 * cloud + 0.0013 * grain - 0.0040 * pores + 0.0010 * shells
    return {"statue_stone": (toned(c, 0.78), True), "statue_stone_relief": (relief(height, s), False)}


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("which", nargs="*", default=["bronze", "stone"])
    p.add_argument("--png", type=Path, help="write PNG pictures here too")
    p.add_argument("--only-png", action="store_true")
    a = p.parse_args()
    for which in a.which or ["bronze", "stone"]:
        for name, (picture, colour) in {"bronze": bronze, "stone": stone}[which]().items():
            picture = np.uint8(np.clip(picture + 0.5 if picture.dtype != np.uint8 else picture, 0, 255))
            if not a.only_png:
                (OUT / f"{name}.ktx2").write_bytes(ktx2(picture, colour))
            if a.png:
                from PIL import Image
                a.png.mkdir(parents=True, exist_ok=True)
                Image.fromarray(picture).save(a.png / f"{name}.png")
            print(name, picture.shape, "mean", picture.reshape(-1, 3).mean(0).round())
