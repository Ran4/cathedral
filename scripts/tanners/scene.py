"""Where Tanners' Slip is, for scripts/drapers/look.py: its houses, the eyes, and who stands there."""
from math import atan2, degrees

import numpy as np

from blocks import BEND, BLOCKS, EAST, FIRST, SECOND, SOUTH, START, TERRACE

HOUSES = BLOCKS
# The parapet over the yard, from where to where, how thick and how high.
PARAPETS = [(*TERRACE, 0.5, 1.3)]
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


def reach(name):
    """From how far to how far a mesh is drawn, by its name."""
    return (70, 1e9) if name.startswith("~") else (0, 55) if name in ("ware", "small") else (0, 70)


VIEWS = {
    # As in the picture of the lore: into the lane from the crossing, with the bend at its end.
    "lore": eye(first(12.4, 0.6), first(50, -0.2), 4.0, 55),
    "enter": eye(first(4.0, -0.5), first(50, 0.5), 5.0, 62),
    "middle": eye(first(33.0, 0.6), first(60, -1.5), 6.0, 62),
    "bend": eye(first(52.0, -0.6), second(20, 2.5), 5.0, 66),
    "court": eye((-300.9, -221.5), (-290.4, -229.6), 1.0, 64),
    "back": eye(second(30.0, -0.5), second(-6, 0.0), 5.0, 62),
    "return": eye(first(50.0, 0.2), first(10, 0.4), 5.0, 62),
    "yard": eye((-320.0, -219.0), (-300.0, -220.0), 6.0, 66),
    # The two heaps of hides at the mouth of the lane, the one in the shed, and the gallery over the gate.
    "heaps": eye(first(12.8, 0.2), first(18.5, 0.5), -13.0, 66),
    "shed": eye(BLOCKS["E2"].plan(2.6, 2.3), BLOCKS["E2"].plan(1.9, -0.4), -14.0, 62),
    "gallery": eye(first(57.0, 0.5), BLOCKS["W2"].plan(-5.0, 0.0), 17.0, 40),
    # From here on the plain form is drawn.
    "afar": eye((-222.0, -150.0), (-286.0, -211.0), -13.0, 38, 25.0),
    "above": eye(first(8.0, 6.0), first(55, 0), -20.0, 60, 19.0),
}
# Three tanners and a scavenger have their places here. The others are on their way.
FOLK = [(-295.29, -228.24, 1.4), (-296.76, -226.78, 1.8), (-294.9, -230.77, 1.2), (-299.88, -227.62, 0.4),
        (*first(31.0, 0.7), 2.1), (*first(43.0, -0.9), None), (*first(50.5, 0.4), None), (*first(56.0, -0.3), None), (*first(24.6, 3.4), 0.55)]
