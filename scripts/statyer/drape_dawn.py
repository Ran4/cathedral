"""Dresses the Dawn Bearer: gown, cloak and the end of it over her left arm. Slow; kept in a file.

blender -b -t 2 --python scripts/statyer/drape_dawn.py -- FOLDER [gown] [cloak] [fall]
"""

import sys
from pathlib import Path

import bpy
import numpy as np

sys.path[:0] = [str(Path(__file__).resolve().parent)]

import body  # noqa: E402
import cloth  # noqa: E402
import dress  # noqa: E402
import volume  # noqa: E402

GROUND = np.array([[-900, 0, -900], [900, 0, -900], [900, 0, 900], [-900, 0, 900.0]])


def stage(solids):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    cloth.solid("ground", GROUND, [[0, 3, 2, 1]])
    for name, (V, T) in solids.items():
        cloth.solid(name, V, T)


def main(folder, wanted):
    folder = Path(folder)
    d = body.Dawn()
    V, T = volume.mesh(lambda P: np.minimum(d.under(P), d.feet(P)), (-330, -20, -330), (330, 2060, 330), 8.0, 0.4)
    if "gown" in wanted:
        stage({"body": (V, T)})
        cloth.wind((0.15, 0, -1), 6.5, 1.2)
        G, Q, held, _ = dress.gown(d, 208, 5, pleat_count=19, hem=200.0)
        np.savez(folder / "dawn-gown.npz", V=cloth.drape("gown", G, Q, held, 55, bend=0.5), Q=Q)
    gown = np.load(folder / "dawn-gown.npz")
    if "cloak" in wanted:
        stage({"body": (V, T), "gown": (gown["V"], gown["Q"])})
        cloth.wind((-0.35, 0.10, -1), 9.0, 2.5, 4)
        top = [(100, 1378, 52), (112, 1416, -6), (76, 1424, -76), (0, 1408, -104), (-74, 1436, -78), (-104, 1446, -10), (-86, 1420, 58)]
        C, Q, held = dress.mantle(top, dress.reach_of(gown["V"]), 190, 11)
        np.savez(folder / "dawn-cloak.npz", V=cloth.drape("cloak", C, Q, held, 60, mass=0.3, bend=0.8), Q=Q)
    if "fall" in wanted:
        cloak = np.load(folder / "dawn-cloak.npz")
        stage({"body": (V, T), "gown": (gown["V"], gown["Q"]), "cloak": (cloak["V"], cloak["Q"])})
        cloth.wind((-0.1, 0, -1), 4.0, 1.0, 2)
        F, Q, held = dress.fall([(236, 1162, -58), (240, 1160, 20), (232, 1128, 110), (222, 1106, 186)], (1, 0, 0.1), 640.0, 84, 7, 6, 15.0, 0.35)
        np.savez(folder / "dawn-fall.npz", V=cloth.drape("fall", F, Q, held, 45, bend=0.6), Q=Q)


main(sys.argv[sys.argv.index("--") + 1], sys.argv[sys.argv.index("--") + 2 :] or ["gown", "cloak", "fall"])
