"""The cloth of the Draper's Reach: fulled wool that repeats, and the wound end of a bolt. The dye is in the
corners of the mesh.

    uv run --no-project --with numpy --with pillow python scripts/drapers/paint.py [--png DIRECTORY]

writes assets/textures/drapers_*.ktx2, or with `--png` the same for look.py.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/textures"


def borrowed():
    """The painter of Coswald's Yard, who has the same name."""
    spec = importlib.util.spec_from_file_location("coswald_paint", ROOT / "scripts/coswald/paint.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def wool(tools):
    """Broadcloth, fulled until the weave hardly shows, with the marks of how it lay folded."""
    s, step, mix = tools.Sheet(1024, 1.1, 41), tools.step, tools.mix
    a = (s.x + s.y) * 150 / s.span + 0.5 * s.noise(0.03)
    twill = np.sin(np.pi * (a % 1)) ** 0.8
    nap = s.noise(0.004, 0.0025) * 0.6 + s.noise(0.010, 0.006) * 0.5
    crease = np.zeros_like(a)
    for wide, high, deep in ((0.07, 0.34, 0.0022), (0.30, 0.09, 0.0016), (0.14, 0.22, 0.0014)):
        # Soft backs, and only here and there.
        crease += deep * step(1 - np.abs(s.noise(wide, high)), -0.2, 1.0) * step(s.noise(0.25), -0.6, 1.4)
    fold = sum(np.exp(-(((s.y - at + 0.004 * s.noise(0.2)) / 0.006) ** 2)) for at in (0.21, 0.76)) * step(s.noise(0.3), -0.8, 0.8)
    high = 0.00016 * twill + 0.00010 * nap + crease + 0.0012 * fold + 0.003 * s.noise(0.25)
    rgb = np.empty((s.n, s.n, 3), np.float32)
    rgb[:] = (180, 176, 169)
    rgb *= (1 + 0.040 * nap + 0.030 * (twill - 0.6))[..., None]
    rgb *= (1 + 0.030 * s.clouds(0.4, 0.16, 0.06))[..., None]
    rgb = mix(rgb, (150, 143, 132), step(s.clouds(0.5, 0.2), 0.8, 2.6) * 0.4)
    # Where it was folded the nap is rubbed off, and light gets in.
    rgb *= (1 + 0.10 * fold + 0.06 * crease / crease.max())[..., None]
    return rgb, tools.relief(high, s)


def wound(tools, n=512):
    """The end of a bolt, by its layers from the core outwards. No two lie equally tight."""
    r = np.random.default_rng(7)
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    x, y = (x + 0.5) / n * 2 - 1, (y + 0.5) / n * 2 - 1
    far, angle = np.hypot(x, y), np.arctan2(y, x) / (2 * np.pi) % 1
    wave = 0.012 * np.sin(2 * np.pi * angle * 2 + 1.0) + 0.008 * np.sin(2 * np.pi * angle * 5 + far * 9)
    # Pressed flat by what lay on it, and looser on one side than on the other.
    squeeze = 1 + 0.07 * np.cos(2 * np.pi * (angle * 2 - 0.45)) * (1 - far) + 0.05 * np.cos(2 * np.pi * (angle - 0.2)) * np.sin(np.pi * np.clip(far, 0, 1))
    turns = 9.5
    layer = (far * squeeze + wave * far) * turns - angle
    k, t = np.floor(layer), layer % 1
    # Along the cloth from the core on, so that nothing jumps where a turn begins.
    run = (k + angle + 2) * 5
    along = lambda low, high: np.interp(run, np.arange(80), r.uniform(low, high, 80))
    tone = along(0.74, 1.10)
    gap = np.exp(-((np.minimum(t, 1 - t) / along(0.06, 0.26)) ** 2)) * along(0.25, 1.0)
    fuzz = np.random.default_rng(8).standard_normal((n, n))
    fuzz = (fuzz + np.roll(fuzz, 1, 0) + np.roll(fuzz, 1, 1) + np.roll(fuzz, (1, 1), (0, 1))) / 2
    light = tone * (0.72 + 0.28 * np.sin(np.pi * np.clip(t, 0, 1)) ** 0.7) * (1 - 0.80 * gap) * (1 + 0.05 * fuzz)
    light = np.where(far < 0.085, 0.10, light)
    rgb = np.float32([176, 171, 163]) * np.clip(light, 0.05, 1.2)[..., None]
    return rgb


if __name__ == "__main__":
    tools = borrowed()
    folder = Path(sys.argv[sys.argv.index("--png") + 1]) if "--png" in sys.argv else None
    face, relief = wool(tools)
    for name, picture, colour in (("drapers_wool", face, True), ("drapers_wool_relief", relief, False), ("drapers_roll", wound(tools), True)):
        picture = np.uint8(np.clip(picture + 0.5, 0, 255))
        print(name, picture.shape, "mean in linear light", ((picture / 255.0) ** 2.2).mean((0, 1)).round(3))
        if folder:
            folder.mkdir(parents=True, exist_ok=True)
            Image.fromarray(picture).save(folder / f"{name}.png")
        else:
            (OUT / f"{name}.ktx2").write_bytes(tools.ktx2(picture, colour))
