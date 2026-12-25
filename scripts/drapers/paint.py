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


def borrowed(place="coswald"):
    """The painter of another place, who has the same name."""
    sys.path.append(str(ROOT / "scripts" / place))
    spec = importlib.util.spec_from_file_location(place + "_paint", ROOT / "scripts" / place / "paint.py")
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
    light = tone * (0.80 + 0.20 * np.sin(np.pi * np.clip(t, 0, 1)) ** 0.7) * (1 - 0.62 * gap) * (1 + 0.05 * fuzz)
    light = np.where(far < 0.085, 0.10, light)
    rgb = np.float32([176, 171, 163]) * np.clip(light, 0.05, 1.2)[..., None]
    return rgb


def small(tools, n=512):
    """Four pictures in one: the wound end of a bolt, willow, the strands of a rope, and iron from the forge.
    pack.py knows which quarter is whose."""
    willow = borrowed("wickmarket").wicker()[0]
    willow = np.asarray(Image.fromarray(np.uint8(np.clip(willow, 0, 255))).resize((n, n), Image.LANCZOS), np.float32)
    y, x = np.mgrid[0:n, 0:n].astype(np.float32) / n
    fuzz = np.random.default_rng(9).standard_normal((n, n))
    fuzz = (fuzz + np.roll(fuzz, 1, 0) + np.roll(fuzz, 1, 1) + np.roll(fuzz, (1, 1), (0, 1))) / 2
    strand = np.abs(np.sin(np.pi * (x * 3 + y * 9))) ** 0.6
    rope = np.float32([205, 200, 190]) * ((0.62 + 0.38 * strand) * (1 + 0.05 * fuzz))[..., None]
    blow = sum(np.sin(2 * np.pi * (a * x + b * y) + c) for a, b, c in ((2, 1, 0.4), (1, 3, 2.0), (4, 2, 4.0), (3, 5, 1.0))) / 4
    iron = np.float32([224, 222, 220]) * (1 + 0.10 * blow + 0.05 * fuzz)[..., None]
    return np.concatenate([np.concatenate([wound(tools, n), willow], 1), np.concatenate([rope, iron], 1)], 0)


def oak(tools):
    """Hewn oak that has hung in smoke: a quiet grain, the marks of the adze, and here and there a check that
    follows the grain. It is pale, for the dark is in the corners of the mesh."""
    s, step, mix = tools.Sheet(1024, 2.6, 171), tools.step, tools.mix
    shift = (0.02 * s.noise(0.7, 1.5) * s.n / s.span * 0.6).astype(int)
    cols = (np.arange(s.n)[None, :] + shift) % s.n
    bent = lambda v: np.take_along_axis(v, cols, 1)
    grain = bent(s.noise(0.007, 0.36) * 0.6 + s.noise(0.022, 0.6) + s.noise(0.07, 1.0) * 0.9)
    grain /= grain.std()
    rgb = np.empty((s.n, s.n, 3), np.float32)
    rgb[:] = (150, 141, 130)
    rgb *= (1 + 0.050 * grain)[..., None]
    rgb = mix(rgb, (112, 103, 93), step(s.clouds(0.9, 0.4), 0.2, 2.2) * 0.40)
    rgb = mix(rgb, (168, 161, 151), step(-s.clouds(0.8, 0.3), 0.4, 2.2) * 0.35)
    # Each stroke of the adze took a shallow chip, broader than long.
    adze = np.abs(s.noise(0.085, 0.040))
    high = 0.0005 * grain + 0.0016 * adze + 0.0022 * s.noise(0.16, 0.34)
    rgb *= (0.955 + 0.055 * np.clip(adze, 0, 1.6))[..., None]
    check = bent(s.noise(0.010, 0.55)) + 0.6 * s.noise(0.4, 0.9)
    check = step(check, 2.05, 2.7)
    rgb = mix(rgb, (58, 50, 43), check * 0.75)
    high -= 0.003 * check
    return rgb, tools.relief(high, s)


# The floor goes from the wall, at the top of the picture, out to the kerb: metres along and across.
FLOOR = (8.0, 7.8)


def flags():
    """Great slabs from the wall to the kerb. The rain blows in over the outer half: there they are worn smooth
    and wet, and water stands in the joints."""
    g = borrowed("gaunt")
    s = g.Sheet(2048, 2048, *FLOOR, 1311)
    joint, sid, count = s.stones((0.34, 0.50), (0.40, 0.78), 0.007)
    r, step, mix = s.r, g.step, g.mix
    grain, cloud = s.clouds(0.05, 0.02, 0.01), s.clouds(1.5, 0.5, 0.2)
    face = step(joint + 0.0025 * s.noise(0.05) + 0.002 * s.noise(0.02), 0.000, 0.008)
    light, warm = np.clip(r.normal(0, 0.085, count), -0.18, 0.2), np.clip(r.normal(0, 0.022, count), -0.05, 0.05)
    tone = np.array([108, 92, 76], np.float32) * (1 + light[:, None]) * np.stack([1 + warm, np.ones(count), 1 - warm], 1)
    rgb = tone[sid].astype(np.float32) * (1 + 0.13 * grain + 0.10 * cloud)[..., None]
    rgb = mix(np.array([54, 45, 36], np.float32) * (1 + 0.2 * grain)[..., None], rgb, face)
    dome = np.minimum(joint, 0.12) / 0.12
    height = 0.012 * np.sqrt(np.clip(dome, 0, 1)) + 0.002 * grain * face + r.normal(0, 0.003, count).astype(np.float32)[sid] * face
    height += (0.005 * s.noise(0.30) + 0.0025 * s.noise(0.10)) * face
    out = s.y[:, None] / s.high
    blown = step(out + 0.10 * s.clouds(1.4, 0.5), 0.42, 0.95)
    # Water lies along the joints and in what feet have hollowed out.
    low = 0.55 * (1 - dome) + 0.45 * step(cloud, 0.2, 1.4) + 0.12 * s.noise(0.12, 0.05)
    pool = step(low, 0.44, 0.60) * step(blown + 0.25 * step(cloud, 0.6, 1.6), 0.30, 0.85)
    rough = 0.66 - 0.26 * blown + 0.07 * grain + 0.06 * cloud
    rough = np.clip(rough * (1 - pool) + 0.10 * pool, 0.08, 0.92)
    height *= 1 - 0.75 * pool
    # Under a roof wet stone does not shine, it is dark.
    rgb *= (1 - 0.24 * blown - 0.38 * pool)[..., None]
    dirt = step(0.10 - out + 0.09 * s.clouds(0.7, 0.25), 0.0, 0.12)
    rgb = mix(rgb, np.array([86, 76, 62], np.float32) * (1 + 0.2 * grain)[..., None], 0.6 * dirt)
    wet = np.stack([np.full_like(rough, 255), rough * 255, np.zeros_like(rough)], -1)
    return rgb, g.relief(height, s, (True, False)), wet


if __name__ == "__main__":
    tools = borrowed()
    folder = Path(sys.argv[sys.argv.index("--png") + 1]) if "--png" in sys.argv else None
    face, relief = wool(tools)
    for name, picture, colour in (("drapers_wool", face, True), ("drapers_wool_relief", relief, False), ("drapers_small", small(tools), True),
                                  *zip(("drapers_oak", "drapers_oak_relief"), oak(tools), (True, False)), *zip(("drapers_flags", "drapers_flags_relief", "drapers_flags_wet"), flags(), (True, False, False))):
        picture = np.uint8(np.clip(picture + 0.5, 0, 255))
        print(name, picture.shape, "mean in linear light", ((picture / 255.0) ** 2.2).mean((0, 1)).round(3))
        if folder:
            folder.mkdir(parents=True, exist_ok=True)
            Image.fromarray(picture).save(folder / f"{name}.png")
        else:
            (OUT / f"{name}.ktx2").write_bytes(tools.ktx2(picture, colour))
