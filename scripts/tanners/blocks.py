"""Where the houses of Tanners' Slip stand, and how high the ground is before each.

A place at a house is (s, y, d): along its front from its left corner as one looks at it, up from its own floor, and
out from its front. The lane comes from the crossing at (-245.5, -183.6), turns at (-295.5, -213.6), and goes on to the
warehouses. South of its first stretch lies `S`, north of it `N`, east of the second `E`, and across its end `W`.
"""
import os
import sys
from math import atan2, degrees
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path[1:1] = [str(HERE.parent / "drapers")]
os.environ.setdefault("DRAPERS_GROUND", str(HERE / "ground.npz"))
import reach  # noqa: E402
from kit import Frame  # noqa: E402

START, BEND, END = np.array([-245.5, -183.6]), np.array([-295.5, -213.6]), np.array([-303.0, -266.0])
FIRST, SECOND = [(b - a) / np.linalg.norm(b - a) for a, b in ((START, BEND), (BEND, END))]
SOUTH = np.array([FIRST[1], -FIRST[0]])
EAST = np.array([-SECOND[1], SECOND[0]])


class Block:
    """A front with its left corner at `corner`, that looks towards `out`."""

    def __init__(self, corner, out, long, deep, ahead=0.8):
        self.place, self.long, self.deep = np.array(corner, float), long, deep
        self.w = Frame(0, 0, degrees(atan2(out[0], out[1])))
        # How far off it stands in the level city.
        self.level = np.zeros(2)
        self.lift = 0.0
        if reach._grid is not None:
            x, z = self.plan(long / 2, ahead)
            self.lift = float(reach.ground(x, z))

    def at(self, s, y, d):
        return self.w.at(s, y, d)

    def plan(self, s, d):
        return self.place + self.w.at(s, 0, d)[[0, 2]]

    def rise(self, p):
        """How high the street is there over the floor of the house, in the city that climbs."""
        return float(reach.ground(p[0] + self.place[0], p[2] + self.place[1])) - self.lift


def south(s, off, long, deep):
    return Block(START + FIRST * s + SOUTH * off, -SOUTH, long, deep)


def north(s, off, long, deep):
    """Here the left corner is the one farther on."""
    return Block(START + FIRST * (s + long) - SOUTH * off, SOUTH, long, deep)


def east(t, off, long, deep):
    return Block(BEND + SECOND * (t + long) + EAST * off, -EAST, long, deep)


# The wall that holds the street over the yard in the city that climbs, as in `crates/cathedral-sim/src/terrain/walls.tsv`. It
# is half a metre thick, and its parapet stands 1.3 m over the street. The houses at the bend stand on it with their ground
# floors.
TERRACE = np.array([-303.0, -197.0]), np.array([-304.0, -259.0])


def west(z, long, deep, before=0.5):
    """A front along the wall, so far before the middle of it that a door leaf hides its stones."""
    way = (TERRACE[1] - TERRACE[0]) / np.linalg.norm(TERRACE[1] - TERRACE[0])
    out = np.array([-way[1], way[0]])
    house = Block(TERRACE[0] + way * (TERRACE[0][1] - z) + out * before, out, long, deep, 2.4)
    # There is no wall in the level city, and people walk where it would be.
    house.level = -out * 1.15
    return house


BLOCKS = dict(
    # The open workroom, the wall that burned, the bark store with its hoist, and two houses that lean over the lane.
    S1=south(19.5, 4.6, 8.6, 4.4),
    S2=south(28.1, 3.0, 2.3, 7.4),
    S3=south(30.4, 4.3, 9.0, 6.6),
    S4=south(39.4, 3.1, 7.4, 7.6),
    S5=south(46.8, 3.1, 8.0, 5.6),
    # What hangs on the two houses that stand there.
    N1=north(17.4, 3.45, 9.6, 1.0),
    N2=north(30.2, 3.45, 8.2, 1.0),
    N3=north(43.6, 3.0, 7.6, 5.6),
    E1=east(2.6, 3.2, 8.0, 6.0),
    E2=east(10.8, 5.7, 9.4, 4.4),
    E3=east(20.2, 3.1, 4.2, 7.0),
    W1=west(-203.2, 14.0, 8.3),
    W2=west(-226.2, 13.0, 7.3),
)
