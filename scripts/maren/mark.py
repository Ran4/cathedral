"""Marken i den klattrande staden kring varje plats, for look.py och spegel.py: scripts/maren/ut/mark-GATA.npz."""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "terrain"))
sys.dont_write_bytecode = True
import make_city_ground as m  # noqa: E402

(HERE / "ut").mkdir(exist_ok=True)
g = m.Ground(m.OUT, (726, 832), (-368.0, -484.0))
for name, (cx, cz) in dict(across_masons=(316, 162), across_kiln=(306, -102), across_moulds=(119, -435), across_river_gates=(-138, -430), across_loads=(-322, 23), across_sacks=(318, 265), across_bark=(-319, -195), west_field=(190, 273)).items():
    xs, zs = np.arange(max(-367, cx - 100), min(356, cx + 100), 0.5), np.arange(max(-483, cz - 100), min(346, cz + 100), 0.5)
    h = np.array([g.heights([(x, z) for z in zs]) for x in xs])
    np.savez_compressed(HERE / f"ut/mark-{name}.npz", x0=xs[0], z0=zs[0], step=0.5, h=h)
    print(name, h.shape, round(float(h.min()), 2), round(float(h.max()), 2))
