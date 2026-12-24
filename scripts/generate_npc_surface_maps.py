"""Sample the skin tone of each painted face.

The puppet's neck, arms and hands have to match whichever face the actor drew, so this samples the
face artwork (forehead + both cheeks + chin, medianed so a shadow or a beard cannot drag the tone)
and prints a ready-to-paste Rust `const` table for `src/smart_actors/body.rs`. It needs no API key.

    uv run scripts/generate_npc_surface_maps.py
"""

# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

FACE_COUNT = 38  # 24 originals and 14 local variants from derive_npc_portraits.py

#: Where to sample skin on a `reframe_faces.py`-framed portrait, as (x, y)
#: fractions of the image: forehead, both cheeks, chin. The head is cropped
#: tight and centred there, so these land on skin for every face.
SKIN_PATCHES = [(0.50, 0.26), (0.34, 0.55), (0.66, 0.55), (0.50, 0.76)]
SKIN_PATCH_FRACTION = 0.055


def repo_root() -> Path:
    here = Path(__file__).resolve()
    for parent in (here, *here.parents):
        if (parent / ".git").exists():
            return parent
    return here.parent


NPC_DIR = repo_root() / "assets" / "textures" / "npc"


def skin_tone(face: Image.Image) -> tuple[float, float, float]:
    """The actor's skin colour, medianed over four patches of the portrait."""
    arr = np.asarray(face.convert("RGB")).astype(np.float64) / 255.0
    size = arr.shape[0]
    half = max(2, round(size * SKIN_PATCH_FRACTION * 0.5))
    samples = []
    for fx, fy in SKIN_PATCHES:
        x, y = round(fx * size), round(fy * size)
        patch = arr[y - half : y + half, x - half : x + half].reshape(-1, 3)
        samples.append(np.median(patch, axis=0))
    tone = np.median(np.stack(samples), axis=0)
    return tuple(float(channel) for channel in tone)


def print_skin_table() -> None:
    tones = []
    for index in range(FACE_COUNT):
        path = NPC_DIR / f"face_{index:02d}.png"
        if not path.exists():
            raise SystemExit(f"missing {path}")
        tones.append(skin_tone(Image.open(path)))

    print()
    print("/// Skin tone of each painted face, sampled from the portrait's")
    print("/// forehead, cheeks and chin by `scripts/generate_npc_surface_maps.py`.")
    print("/// The neck and hands are untextured geometry, so they take their")
    print("/// colour from here and match whichever face the actor drew.")
    print(f"const FACE_SKIN_TONES: [[f32; 3]; FACE_COUNT] = [")
    for index, (r, g, b) in enumerate(tones):
        print(f"    [{r:.3f}, {g:.3f}, {b:.3f}], // face_{index:02d}")
    print("];")


if __name__ == "__main__":
    print_skin_table()
