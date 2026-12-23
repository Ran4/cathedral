# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Give a square PNG picture its mip chain, so that it does not shimmer far off. A picture
whose side is no power of two is scaled down to the next one."""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image

from generate_lanthorn_limestone import ktx2

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("picture", type=Path)
    p.add_argument("out", type=Path)
    a = p.parse_args()
    picture = Image.open(a.picture).convert("RGB")
    side = 1 << (picture.width.bit_length() - 1)
    if side != picture.width:
        picture = picture.resize((side, side), Image.LANCZOS)
    a.out.write_bytes(ktx2(np.asarray(picture)))
    print("bytes", a.out.stat().st_size)
