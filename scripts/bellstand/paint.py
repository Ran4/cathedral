# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "scipy"]
# ///
"""Make the stone of the Bellstand: large pale blocks of one bed, gone yellow, with rain run down them.

    uv run scripts/bellstand/paint.py [--png DIRECTORY]

Without `--png` it writes assets/textures/bellstand_stone.ktx2 and its relief. The courses are laid by
scripts/generate_ilvane_stone.py and written by scripts/coswald/paint.py. The picture is seamless both ways.
"""
import argparse
import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / "assets/textures"
f32 = np.float32


def tool(name, path):
    there = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(there)
    there.loader.exec_module(module)
    return module


sys.dont_write_bytecode = True
ilvane = tool("ilvane_stone", HERE.parent / "generate_ilvane_stone.py")
coswald = tool("coswald_paint", HERE.parent / "coswald/paint.py")


def stone(n=2048, span=6.4, seed=48090):
    c = ilvane.Cloth(n, seed)
    r, noise, lerp = c.r, c.noise, ilvane.lerp
    sid, count, joint, up, *_ = ilvane.masonry(c, span, [0.26, 0.30, 0.34, 0.38], [1.0, 1.4, 1.8, 2.3], 0.007, 0.026, 0.006)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    j = joint + 0.004 * noise(190) + 0.003 * noise(480)
    open_ = np.clip(1 - (j - 0.004) / 0.006, 0, 1)
    worn = np.clip(1 - (j - 0.003) / 0.030, 0, 1)
    lost = np.clip(noise(12) * 0.8 + noise(37) * 0.7 - 0.35, 0, 1)
    chip = np.clip(noise(60) * 0.6 + noise(150) * 0.6 - 0.48, 0, 1) * 2.2 * np.clip(1 - joint / 0.06, 0, 1)
    pits = np.clip(noise(260) * 0.6 + noise(640) * 0.6 - 0.40, 0, 1) * 2.0 * of(0.1, 1.0)
    gone = (of(0, 1) > 0.955) * np.clip(joint / 0.035, 0, 1)
    crumble = np.clip(noise(24) + 0.7 * noise(70) - 0.60, 0, 1) * 1.5
    high = of(-0.004, 0.004) + 0.003 * noise(20) + 0.0015 * noise(100) + 0.0011 * noise(512)
    high -= 0.005 * worn**2 + 0.007 * open_ * (0.5 + 1.4 * lost) + 0.004 * pits + 0.011 * chip + 0.007 * crumble + 0.012 * gone

    # The blocks come from one quarry: they are nearly of one tone.
    light = np.clip(r.normal(0, 0.050, count), -0.11, 0.11).astype(f32)[sid]
    hue = np.clip(r.normal(0.0, 0.020, count), -0.03, 0.04).astype(f32)[sid]
    rgb = np.array([188, 170, 138], f32) * (1 + light)[..., None] * np.stack([1 + hue, np.ones_like(hue), 1 - 1.6 * hue], 2)
    grain = 0.45 * noise(128) + 0.35 * noise(400) + 0.35 * noise(1024)
    deep = np.clip(ilvane.hollow(high, span, 0.02) / 0.009, -0.6, 1.4)
    shade = 1 + 0.07 * noise(14) + 0.05 * noise(40) + 0.08 * grain - 0.20 * deep - 0.10 * crumble - 0.12 * gone
    shade += 0.09 * np.clip(1 - np.abs(up - 0.016) / 0.014, 0, 1) * (1 - open_) * (0.5 + 0.5 * noise(30))
    rgb *= shade[..., None]
    lime = np.array([150, 133, 106], f32) * (1 + 0.12 * grain - 0.60 * np.clip(lost * 1.6, 0, 1))[..., None]
    rgb = rgb * (1 - open_[..., None]) + lime * open_[..., None]
    # What came later knows nothing of the stones: iron in the lime, soot that the rain drew down, lichen.
    rust = np.clip(0.7 * noise(5) + 0.5 * noise(13) + 0.2 * grain - 0.25, 0, 1)
    rgb = lerp(rgb, [164, 126, 80], np.clip(rust * 0.75, 0, 0.42))
    runs = np.clip(0.60 * noise(34, 2) + 0.45 * noise(73, 3) + 0.30 * noise(8, 2) + 0.10 * noise(150, 8) - 0.20, 0, 1)
    rgb = lerp(rgb, [92, 77, 58], np.clip(runs * 1.05, 0, 0.62))
    thin = np.clip(0.7 * noise(150, 4) + 0.5 * noise(60, 2) - 0.45, 0, 1)
    rgb = lerp(rgb, [84, 72, 56], np.clip(thin * 0.8, 0, 0.35))
    moss = np.clip(noise(9) * 0.6 + noise(33) * 0.6 + 0.4 * grain + 0.6 * open_ - 0.66, 0, 1)
    rgb = lerp(rgb, [116, 112, 74], np.clip(moss, 0, 0.4))
    return rgb, ilvane.relief(high, span, 1.3)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    rgb, way = stone()
    half = way.reshape(way.shape[0] // 2, 2, way.shape[1] // 2, 2, 3).mean((1, 3))
    half = half / np.linalg.norm(half, axis=2, keepdims=True) * 127.5 + 128
    for end, picture in (("", rgb), ("_relief", half)):
        picture = np.uint8(np.clip(picture + 0.5, 0, 255))
        name = f"bellstand_stone{end}"
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(picture).save(a.png / f"{name}.png")
        else:
            data = coswald.ktx2(picture, not end)
            (OUT / f"{name}.ktx2").write_bytes(data)
            print(len(data), "bytes", end=" ")
        print(name, picture.shape, "mean", picture.reshape(-1, 3).mean(0).round())
