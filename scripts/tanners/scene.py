"""Where Tanners' Slip is, for scripts/drapers/look.py: its houses, the eyes, and who stands there."""
from math import atan2, degrees

import numpy as np

from blocks import BEND, BLOCKS, EAST, FIRST, SECOND, SOUTH, START

HOUSES = BLOCKS
MIDDLE = (-290.0, -212.0)
EXTENT = (-348, -222, -338, -152)


def eye(here, there, pitch=3.0, fov=58, high=1.62):
    return np.array(here), degrees(atan2(here[0] - there[0], here[1] - there[1])), pitch, fov, high


def first(s, d):
    """A place along the first stretch, and how far to the south of its middle."""
    return START + FIRST * s + SOUTH * d


def second(t, d):
    """The same along the second one, and how far to the east."""
    return BEND + SECOND * t + EAST * d


VIEWS = {
    # As in the picture of the lore: into the lane from the crossing, with the bend at its end.
    "lore": eye(first(15.6, 0.1), first(50, -0.5), 4.5, 56),
    "enter": eye(first(4.0, -0.5), first(50, 0.5), 5.0, 62),
    "middle": eye(first(33.0, 0.6), first(60, -1.5), 6.0, 62),
    "bend": eye(first(52.0, -0.6), second(20, 2.5), 5.0, 66),
    "court": eye(second(5.0, -2.6), second(16.5, 6.5), 2.0, 66),
    "back": eye(second(30.0, -0.5), second(-6, 0.0), 5.0, 62),
    "return": eye(first(50.0, 0.2), first(10, 0.4), 5.0, 62),
    "yard": eye((-320.0, -219.0), (-300.0, -220.0), 6.0, 66),
    "above": eye(first(8.0, 6.0), first(55, 0), -20.0, 60, 19.0),
}
# Three tanners and a scavenger have their places here. The others are on their way.
FOLK = [(-295.29, -228.24, 1.4), (-296.76, -226.78, 1.8), (-294.9, -230.77, 1.2), (-299.88, -227.62, 0.4),
        (*first(31.0, 0.7), 2.1), (*first(43.0, -0.9), None), (*first(50.5, 0.4), None), (*first(56.0, -0.3), None), (*first(24.6, 3.4), 0.55)]
