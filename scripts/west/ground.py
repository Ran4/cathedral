# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Measure the ground of the two plots in the city that climbs, for `place.py`.

    uv run --offline scripts/west/ground.py
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "terrain")]
sys.dont_write_bytecode = True

import make_city_ground as terrain  # noqa: E402
import place  # noqa: E402

field = terrain.Ground(terrain.OUT, (726, 832), (-368.0, -484.0))
xs, zs = (np.arange(a, b + 0.01, place.STEP) for a, b in zip(place.FROM, place.TO))
high = np.array([field.heights([(x, z) for z in zs]) for x in xs])
np.savez_compressed(place.GROUND, mm=np.round(high * 1000).astype(np.int16))
print(place.GROUND.name, high.shape, high.min().round(2), high.max().round(2))
