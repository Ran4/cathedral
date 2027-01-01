"""The long white room of the Hungry Ox. Only its shell so far."""
from loft import lantern
from shell import *  # noqa: F403


def make(r):
    r.shell(floor="boards", wall="lime")
    w = r.w["front"]
    lantern(r, w.f, w.long * 0.5, r.high - 0.25, 400_000)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict()
