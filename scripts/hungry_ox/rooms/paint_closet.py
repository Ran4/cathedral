"""Paint what the cupboard of the Hungry Ox has for its own: washed linen, straw that lies one way, and the clean wood of pails and handles.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_closet.py [--png DIRECTORY]

writes assets/textures/ox_clolin.ktx2, ox_clostr.ktx2 and ox_cloash.ktx2 with the tools of `paint.py`.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from paint import N, OUT, X, Y, field, ktx2, layers, lit, mix, strands  # noqa: E402


def clolin():
    """Linen that has been boiled and beaten some two hundred times: thin threads, slubs, and the creases of the press."""
    warp, weft = field(601, 190, stretch=(1, 14)), field(602, 190, stretch=(14, 1))
    fine = np.sin(2 * np.pi * X * 170) * 0.5 + np.sin(2 * np.pi * Y * 170) * 0.5
    c = mix((0.77, 0.72, 0.62), (0.89, 0.86, 0.79), layers(610, (3, 9, 30)))
    c = c * (1 + 0.10 * (warp - 0.5) + 0.11 * (weft - 0.5) + 0.018 * fine)[..., None]
    for seed, way in ((620, (22, 1)), (621, (1, 22))):
        slub = np.clip(field(seed, 90, 1.6, stretch=way) * 6 - 5.1, 0, 1)
        c = c * (1 + 0.07 * slub)[..., None]
    # Creases: a ridge where two soft fields cross their middle.
    ridge = sum(w * np.exp(-((field(s, n, stretch=st) - 0.5) / 0.05) ** 2) for s, n, st, w in ((630, 5, (1, 2.4), 1.0), (631, 6, (2.2, 1), 0.8), (632, 11, (1, 1), 0.35)))
    from_low = field(633, 7)
    soft = (ridge + np.roll(ridge, 1, 0) + np.roll(ridge, 1, 1) + np.roll(ridge, (1, 1), (0, 1))) / 4
    c = c * np.clip(lit(soft * 0.6 + from_low * 1.5, 0.35), 0.82, 1.13)[..., None]
    c = mix(c, c * (0.93, 0.83, 0.64), np.clip(layers(640, (4, 12)) * 3.4 - 2.35, 0, 0.28))
    return np.clip(c, 0, 1)


def clostr():
    """Rye straw as the sheaf has it, all one way, with the joints of the stalks."""
    c = strands(650, 2300, ((0.74, 0.60, 0.34), (0.82, 0.70, 0.45), (0.60, 0.46, 0.24), (0.66, 0.57, 0.35), (0.52, 0.38, 0.20)), (0.005, 0.0105), (0.22, 0.9), (0.085, 0.055, 0.025), 0.075)
    return np.clip(c * (0.86 + 0.28 * layers(651, (5, 20)))[..., None], 0, 1)


def cloash():
    """Ash and lime wood, riven and shaved: what a cooper and a turner have left, and hands since then. The grain runs along Y."""
    wave = field(660, 4, stretch=(1, 5)) * 2.6 + field(661, 14, stretch=(1, 9)) * 0.35
    ring = (X * 11 + wave) % 1
    late = np.clip((ring - 0.55) / 0.4, 0, 1) ** 1.5 * (ring < 0.97)
    pore = np.clip(field(662, 150, 1.4, stretch=(1, 26)) * 2.2 - 1.15, 0, 1)
    c = mix((0.75, 0.60, 0.43), (0.56, 0.395, 0.25), 0.75 * late + 0.25 * layers(663, (3, 12), stretch=(1, 4)))
    c = c * (1 - 0.38 * pore * (0.4 + 0.6 * (ring > 0.5)))[..., None]
    c = mix(c, (0.20, 0.135, 0.085), np.clip(layers(664, (3, 9, 40), stretch=(1, 3)) * 2.2 - 1.25, 0, 0.34))
    scratch = np.clip(field(665, 130, 1.0, stretch=(18, 1.5)) * 9 - 8.4, 0, 1)
    c = mix(c, (0.80, 0.68, 0.52), scratch * 0.35)
    crack = np.clip(field(666, 60, 2.0, stretch=(1, 30)) * 9 - 8.45, 0, 1)
    return np.clip(mix(c, (0.09, 0.055, 0.03), crack * 0.8), 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    for make in (clolin, clostr, cloash):
        rgb = np.clip(make(), 0, 1)
        assert rgb.shape[:2] == (N, N)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
