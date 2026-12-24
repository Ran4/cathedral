"""Dresses the statues, one garment at a time. Slow, so each is kept in a file of its own.

blender -b -t 2 --python scripts/statyer/drape.py -- FOLDER dawn gown cloak fall
blender -b -t 2 --python scripts/statyer/drape.py -- FOLDER seraph gown sleeves veil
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


class Room:
    """An empty scene with the ground, the body and the garments that are done."""

    def __init__(self, folder, who, figure):
        self.folder, self.who = Path(folder), who
        self.body = volume.mesh(lambda P: np.minimum(figure.under(P), figure.feet(P)), (-330, -20, -330), (330, 2060, 330), 8.0, 0.4)

    def worn(self, name):
        z = np.load(self.folder / f"{self.who}-{name}.npz")
        return z["V"], z["Q"]

    def dress(self, *names):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        cloth.solid("ground", GROUND, [[0, 3, 2, 1]])
        cloth.solid("body", *self.body)
        for name in names:
            cloth.solid(name, *self.worn(name))

    def keep(self, name, V, Q):
        np.savez(self.folder / f"{self.who}-{name}.npz", V=V, Q=Q)


def dawn(folder, wanted):
    d = body.Dawn()
    room = Room(folder, "dawn", d)
    if "gown" in wanted:
        room.dress()
        cloth.wind((0.12, 0, -1), 6.0, 0.8)
        G, Q, held, _ = dress.gown(d, 200, 5, pleat_count=17, hem=200.0)
        room.keep("gown", cloth.drape("gown", G, Q, held, 50, mass=0.35, bend=3.0), Q)
    if "cloak" in wanted:
        room.dress("gown")
        cloth.wind((-0.10, 0.05, -1), 5.5, 1.2, 4)
        top = [(100, 1384, 52), (114, 1424, -6), (80, 1444, -72), (0, 1440, -98), (-78, 1454, -74), (-106, 1452, -10), (-86, 1424, 58)]
        C, Q, held = dress.mantle(top, dress.reach_of(room.worn("gown")[0]), 176, 11, folds=12, hem=202.0, open_from=112.0, open_to=250.0)
        room.keep("cloak", cloth.drape("cloak", C, Q, held, 55, mass=0.4, bend=4.0), Q)
    if "fall" in wanted:
        room.dress("gown", "cloak")
        cloth.wind((-0.1, 0, -1), 2.5, 0.5, 2)
        F, Q, held = dress.fall([(236, 1166, -58), (241, 1164, 20), (233, 1132, 110), (222, 1110, 186)], (1, 0, 0.1), 500.0, 60, 7, 3, 20.0, 0.30)
        room.keep("fall", cloth.drape("fall", F, Q, held, 36, mass=0.4, bend=20.0, tension=30.0), Q)


def seraph(folder, wanted):
    s = body.Seraph()
    room = Room(folder, "seraph", s)
    if "gown" in wanted:
        room.dress()
        cloth.wind((0, 0, -1), 1.0, 0.6, 3)
        G, Q, held, _ = dress.gown(s, 200, 21, pleat_count=16, hem=208.0)
        room.keep("gown", cloth.drape("gown", G, Q, held, 50, mass=0.35, bend=3.0), Q)
    if "sleeves" in wanted:
        room.dress("gown")
        V, F = [], []
        for k, (arm, seed) in enumerate(((s.LEFT, 5), (s.RIGHT, 9))):
            line = np.vstack([arm[0] + [0, 14, 0], arm[1], arm[1] * 0.12 + arm[2] * 0.88 + [0, 0, 4]])
            S, Q, held = dress.sleeve(line, [60, 64, 66, 72, 88], 56, seed, 4, 0.94, 8.0)
            F.append(Q + sum(len(v) for v in V))
            V.append(cloth.drape("sleeve", S, Q, held, 36, mass=0.4, bend=14.0, tension=30.0))
        room.keep("sleeves", np.concatenate(V), np.concatenate(F))
    if "veil" in wanted:
        room.dress("gown", "sleeves")
        cloth.wind((0, 0, -1), 1.6, 0.0, 6)
        V = np.concatenate([room.worn("gown")[0], room.worn("sleeves")[0]])
        cols = 150
        P, Q, held, cap = dress.veil(s, dress.reach_of(V[V[:, 1] > 1200]), cols, 17)
        P = cloth.drape("veil", P, Q, held, 45, mass=0.35, bend=1.0, apart=0.0025)
        P = np.concatenate([cap, P])
        room.keep("veil", P, cloth.sheet(len(P) // cols, cols, True))


{"dawn": dawn, "seraph": seraph}[sys.argv[sys.argv.index("--") + 2]](sys.argv[sys.argv.index("--") + 1], sys.argv[sys.argv.index("--") + 3 :])
