"""The River Gate: the broadest of the city, for freight. "Paired leaves, a porter wicket, toll shelter, dung ruts, and room for
one cart to wait while another passes" (`lore/places/00_city_plan.md`).

Its hinges, its leaves, its bar and the outline of its store are where `src/city/gates.rs` has them.
"""
import numpy as np

from parts import CUT, OAK, RUST, Gate, Leaves, Side, vec

GATE = Gate(
    name="river", middle=(-353.5, -94.5), turn=0.0, half=16.5,
    outer=(2.95, 4.15), inner=(8.22, 2.75),
    leaves=Leaves(long=16.42, door=(10.55, 11.66, 0.30, 2.42)),
    bar=(0.58, 7.82), fell=((2, 3, 9), (1, 10)), hoist=5.5, lanes=(-4.3, 4.3),
    towers=("gate_river_1", "gate_river_2"),
)
# How high the bar lies when the gate is shut.
LOCKED = 3.25
# Where the watch had its fire, along the wall and in from the face towards the river. That was outside the leaves, and it
# stands within them now (`src/city/gate_fires.rs`), but the vault over the old place is still black.
FIRES = ((-15.65, -1.60),)


def own(k, gate, openings):
    """What the toll and the watch have in the two sides of the passage, on the river's side of the leaves."""
    # The city has a window there on the north side. It is the hatch of the toll, with a shelf that sparks are counted on.
    north = Side((0, 0, gate.half), (1, 0, 0), (0, 0, -1))
    for x, y, w, h in openings["hatch"]:
        k.block(north.frame(), (x - w / 2 - 0.26, x + w / 2 + 0.26), (y - h / 2 - 0.26, y - h / 2 - 0.10), (0.0, 0.135), CUT * 0.62, 0.02, skip="b")
        k.plain(k.cut, north.frame(), (x - w / 2 - 0.24, x + w / 2 + 0.24), (y + h / 2 + 0.12, y + h / 2 + 0.36), (0.0, 0.06), CUT * 0.92, skip="b")
        for u in np.linspace(x - w / 2 + 0.13, x + w / 2 - 0.13, 5):
            k.plain(k.iron, north.frame(u, y - h / 2, -0.05), (-0.012, 0.012), (0, h), (-0.012, 0.012), RUST, skip="bud")
        # What has been paid today, in chalk on a board beside it.
        a = x + w / 2 + 0.42
        k.plain(k.oak, north.frame(), (a, a + 0.42), (y - 0.22, y + 0.36), (0.0, 0.03), OAK * 0.30, skip="b")
        k.cut.brush, k.cut.shift = vec(1.15, 1.15, 1.1), np.zeros(2)
        for row, count in enumerate((5, 5, 4, 2)):
            for j in range(count):
                u, v = a + 0.06 + 0.055 * j, y + 0.20 - 0.12 * row
                k.cut.quad(*(north.at(u + e, v + f, 0.034) for e, f in ((0, 0), (0.010, 0), (0.018, 0.085), (0.008, 0.085))), normal=north.out)
    # High water, cut into the stone of the south side year by year.
    south = Side((0, 0, -gate.half), (1, 0, 0), (0, 0, 1))
    k.dark.brush = vec(0.30, 0.26, 0.21)
    for i, (y, long) in enumerate(((0.48, 0.5), (0.71, 0.34), (0.86, 0.62), (1.17, 0.42), (1.62, 0.8))):
        x = -1.78 + 0.07 * (i % 3)
        k.dark.quad(*(south.at(x + e, y + f, 0.004) for e, f in ((0, -0.012), (long, -0.012), (long, 0.012), (0, 0.012))), normal=south.out)
        k.dark.quad(*(south.at(x + e, y + f, 0.004) for e, f in ((0, -0.05), (0.02, -0.05), (0.02, 0.05), (0, 0.05))), normal=south.out)
