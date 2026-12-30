"""How light a material is on average, and what its colours have to be times when another does for it.

    uv run --with numpy --with pillow --with zstandard python scripts/tally/tints.py

From far away a picture is no more than its colour. `afar::dyed` (`src/city/afar.rs`) has the numbers, so that what has few faces
there goes into the mesh of its neighbour. The tints are those of `create_materials` (`src/city/mod.rs`) and of `Stuff::new`
(`src/city/tally.rs`), and the pictures are in Git LFS.
"""
from pathlib import Path
from struct import unpack_from

import numpy as np
import zstandard
from PIL import Image

PICTURES = Path(__file__).resolve().parents[2] / "assets/textures"


def linear(s):
    s = np.asarray(s, float)
    return np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4)


def picture(name):
    """The light of a picture on average."""
    file = PICTURES / name
    if file.suffix == ".png":
        colours = np.array(Image.open(file).convert("RGB"))
    else:
        data = file.read_bytes()
        (kind, _, wide, high), packed = unpack_from("<4I", data, 12), unpack_from("<I", data, 44)[0]
        at, long, whole = unpack_from("<3Q", data, 80)
        # Eight bits for each of four colours, and Zstandard over that.
        if (kind, packed, whole) != (43, 2, wide * high * 4):
            raise SystemExit(f"{name} is packed in another way")
        colours = np.frombuffer(zstandard.ZstdDecompressor().decompress(data[at:at + long], max_output_size=whole), "u1").reshape(high, wide, 4)
    return linear(colours[..., :3].reshape(-1, 3) / 255).mean(0)


LOOKS = dict(
    wall=picture("ombreval_limestone.png") * linear((0.90, 0.87, 0.80)),
    stone=picture("wall_stone.ktx2") * linear((0.72, 0.69, 0.65)),
    cut=picture("coswald_stone.ktx2") * (0.62, 0.60, 0.57),
    oak=picture("coswald_oak.ktx2") * (0.78, 0.82, 0.90),
    dark=np.array((0.08, 0.07, 0.06)),
)
for name, light in LOOKS.items():
    print(f"{name:6}", light.round(4))
for kind, into in (("dark", "oak"), ("dark", "wall"), ("cut", "wall"), ("stone", "wall")):
    print(f"{kind} in {into}:", (LOOKS[kind] / LOOKS[into]).round(3))
