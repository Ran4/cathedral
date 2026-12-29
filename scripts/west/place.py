"""Where everything stands on the two open plots inside the western wall, and how high the ground is there.

A plot has its own axes: X along the way past it, Z away from the way, and Y up from the ground right there, so that the
same form stands in the city that climbs and in the one on level ground.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "tally"), str(HERE.parent / "green"), str(HERE.parent / "terrain")]
sys.dont_write_bytecode = True

from kit import Frame  # noqa: E402

# The form counts from here on the map, and up from the ground of this place.
PLACE = (190.0, 300.0)


class Land:
    """The ground of a city over that of `PLACE`."""

    def __init__(self, city):
        self.field = None
        if city == "terraces":
            import make_city_ground as terrain
            self.field = terrain.Ground(terrain.OUT, (726, 832), (-368.0, -484.0))
            self.base = float(self.field.heights([PLACE])[0])

    def high(self, x, z):
        if self.field is None:
            return 0.0
        return float(self.field.heights([(x + PLACE[0], z + PLACE[1])])[0]) - self.base


class Plot:
    """Axes on the ground: `origin` on the map, and which way X goes, in degrees as in the game."""

    def __init__(self, land, origin, turn):
        self.land, self.f, self.turn = land, Frame(origin[0] - PLACE[0], origin[1] - PLACE[1], turn), turn

    def y(self, x, z):
        p = self.f.at(x, 0, z)
        return self.land.high(p[0], p[2])

    def at(self, x, y, z):
        """A place so high over the ground there."""
        p = self.f.at(x, 0, z)
        p[1] = self.land.high(p[0], p[2]) + y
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
    """The bridge that is being made. X goes along it towards the same crossing."""
    return Plot(land, (199.6, 275.5), 245.2)
