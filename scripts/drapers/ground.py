# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Write the heights of the city that climbs round the Draper's Reach for form.py and look.py.

    uv run scripts/drapers/ground.py [FILE.npz]
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "scripts/terrain"))
sys.dont_write_bytecode = True
import make_city_ground as made  # noqa: E402

if __name__ == "__main__":
    town = made.Ground(made.OUT, (726, 832), (-368.0, -484.0))
    xs, zs = np.arange(-40, 290.1, 0.5), np.arange(60, 340.1, 0.5)
    x, z = np.meshgrid(xs, zs, indexing="ij")
    h = town.heights(np.stack([x.ravel(), z.ravel()], 1)).reshape(x.shape)
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "ground.npz"
    np.savez_compressed(out, x0=xs[0], z0=zs[0], step=0.5, h=h.astype(np.float32))
    print(out, h.min().round(2), h.max().round(2))
