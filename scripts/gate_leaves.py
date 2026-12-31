"""Where the leaves of the Stone Gate and the River Gate go when they swing.

They are shut from 21 to 7, and swing in over the passage. The bake of the residents keeps their places out of there, and
from outside the leaves (`bake_resident_places.py`). `crates/cathedral-sim/src/gate_leaves.rs` has the same measures, and
its tests go through every place of both cities.
"""
import math

import numpy as np

ROOM_M = .5      # so far from the wood, for a body and some air
BESIDE_M = 1.0   # this near the passage is by the gate
BEFORE_M = 12.0  # and so far out before its leaves
# The plane of the shut leaves, the hinges on both sides, how long a leaf is, and which way along X the city is.
GATES = [(346.5, (82.5, 106.5), 11.92, -1), (-353.5, (-111.0, -78.0), 16.42, 1)]


def in_the_way(x, z):
    """Whether the leaves come near (x, z), or shut whoever stands there out. Numbers or arrays."""
    met = np.zeros(np.broadcast(x, z).shape, bool)
    for plane, hinges, long, inward in GATES:
        within = (x - plane) * inward
        passage = (z >= hinges[0] - BESIDE_M) & (z <= hinges[1] + BESIDE_M)
        swept = np.minimum(*(np.hypot(within, z - hinge) for hinge in hinges)) < long + ROOM_M
        met |= passage & ((within > -ROOM_M) & swept | (within >= -BEFORE_M) & (within <= 0))
    return met


def mask(grid):
    """The cells where nobody may stand for the leaves."""
    met = np.zeros((grid.h, grid.w), bool)
    for plane, hinges, long, _ in GATES:
        far = math.ceil(max(long, BEFORE_M)) + 2
        low = grid.cell(plane - far, hinges[0] - 2)
        high = grid.cell(plane + far, hinges[1] + 2)
        box = tuple(slice(max(0, a), b + 1) for a, b in zip(low, high))
        rows, cols = np.mgrid[box]
        x, z = grid.x0 + (cols + .5) * grid.cell_m, grid.z0 + (rows + .5) * grid.cell_m
        met[box] |= in_the_way(x, z)
    return met
