# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Markens höjder i den klättrande staden för look.py --ground: hojder.py UT.npz X0 Z0 X1 Z1, i kartans meter."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "terrain"))
sys.dont_write_bytecode = True
import make_city_ground as terrain  # noqa: E402

out, (x0, z0, x1, z1), step = sys.argv[1], map(float, sys.argv[2:6]), 0.5
field = terrain.Ground(terrain.OUT, (726, 832), (-368.0, -484.0))
xs, zs = np.arange(x0, x1 + 0.01, step), np.arange(z0, z1 + 0.01, step)
np.savez_compressed(out, x0=x0, z0=z0, step=step, h=np.array([field.heights([(x, z) for z in zs]) for x in xs]))
print("wrote", out, len(xs), "by", len(zs))
