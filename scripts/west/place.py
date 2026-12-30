"""Where everything stands on the two open plots inside the western wall, and how high the ground is there.

A plot has its own axes: X along the way past it, Z away from the way, and Y up from the ground right there, so that the
same form stands in the city that climbs and in the one on level ground.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "tally"), str(HERE.parent / "green")]
sys.dont_write_bytecode = True

from kit import Frame  # noqa: E402

# The form counts from here on the map, and up from the ground of this place.
PLACE = (190.0, 300.0)
# The ground of the city that climbs, every half metre from the first corner to the second. `ground.py` measures it.
GROUND = HERE / "ground.npz"
FROM, TO, STEP = (145.0, 250.0), (220.0, 330.0), 0.5
# So far under the height of a street the game lays the ground beside it (`src/city/paving.rs`). No plot has a street in it.
SOIL = 0.035


class Land:
    """The ground of a city over that of `PLACE`."""

    def __init__(self, city):
        self.field, self.base = None, 0.0
        if city == "terraces":
            self.field = np.load(GROUND)["mm"] / 1000
            self.base = self.high(0.0, 0.0)

    def high(self, x, z):
        if self.field is None:
            return 0.0
        u, v = (x + PLACE[0] - FROM[0]) / STEP, (z + PLACE[1] - FROM[1]) / STEP
        i, j = int(u), int(v)
        a, b, h = u - i, v - j, self.field
        assert u >= 0 and v >= 0, (x, z)
        return float((h[i, j] * (1 - a) + h[i + 1, j] * a) * (1 - b) + (h[i, j + 1] * (1 - a) + h[i + 1, j + 1] * a) * b) - self.base


class Plot:
    """Axes on the ground: `origin` on the map, and which way X goes, in degrees as in the game."""

    def __init__(self, land, origin, turn):
        self.land, self.f, self.turn = land, Frame(origin[0] - PLACE[0], origin[1] - PLACE[1], turn), turn

    def y(self, x, z):
        p = self.f.at(x, 0, z)
        return self.land.high(p[0], p[2]) - SOIL

    def at(self, x, y, z):
        """A place so high over the ground there."""
        p = self.f.at(x, 0, z)
        p[1] = self.land.high(p[0], p[2]) - SOIL + y
        return p

    def spot(self, x, z, turn=0.0):
        """Axes that stand on the ground there."""
        p = self.at(x, 0, z)
        return Frame(p[0], p[2], self.turn + turn, p[1])

    def own(self, x, z):
        """A place of the map in these axes."""
        d = np.array((x - PLACE[0], 0, z - PLACE[1])) - self.f.o * (1, 0, 1)
        return float(d @ self.f.x), float(d @ self.f.z)


def ruin(land):
    """The house that fell. X goes down the way from the Stone Gate, from where the way along the wall crosses it, and Z
    from the middle of that way towards the three houses behind it."""
    return Plot(land, (192.0, 304.5), 200.25)


def yard(land):
    """The bridge that is being made. X goes along it towards the same crossing, and Z away from the house of the man who
    makes it. The way from the Stone Gate goes down between the two."""
    return Plot(land, (199.4, 289.84), 229.4)


def logs(land):
    """Where the trunks lie that have come in by the Stone Gate, on the same side of the way as the bridge and before it."""
    return Plot(land, (203.7, 270.2), 245.8)


def poles(land):
    """Where a woman who builds scaffolds has her poles. X goes from the crossing to the wall of the city, along the way
    there, and Z towards the house beside it."""
    return Plot(land, (190.05, 305.0), -84.16)
