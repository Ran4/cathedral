"""What the things in the rooms are drawn with: a picture from assets/textures on each mesh, and the colour that lies over it.

`KINDS` says which mesh a material of the kit goes into, and what its brush is laid over. With a picture of one's own
(`paint.py`) the brush is the colour that the thing has in the light, as a share of what it gives back. The older ones
have the numbers that the public room has. Meshes that have no picture are all in one, `plain`.
"""
import struct
from functools import cache
from pathlib import Path

import numpy as np

TEXTURES = Path(__file__).resolve().parents[3] / "assets/textures"
FILES = dict(oak="ox_oak", board="ox_board", lime="wickmarket_plaster", stone="coswald_stone", tile="wickmarket_tile", sack="tally_sacking", wicker="wickmarket_wicker")
OWN = ("brick", "copper", "forged", "linen", "hay", "hide", "crust", "earthen")
FILES.update({name: "ox_" + name for name in OWN})
# The material of the kit: the mesh, and the tint that its brush is multiplied by. None is `1 / what the picture gives back`.
LINEN, CANVAS = np.array([0.383, 0.338, 0.231]), np.array([0.36, 0.245, 0.099])
KINDS = dict(
    oak=("board", (1.244, 1.468, 1.940)), plaster=("lime", (0.95, 0.94, 0.95)), stone=("stone", (0.56, 0.555, 0.57)),
    rope=("plain", LINEN), cloth=("plain", CANVAS), clay=("plain", (1, 1, 1)), straw=("plain", (1, 1, 1)), wax=("plain", (0.8, 0.8, 0.8)),
    iron=("plain", (0.016, 0.0125, 0.010)), pane=("plain", (0.05, 0.06, 0.07)), tile=("tile", (1, 1, 1)), sacking=("sack", None), wicker=("wicker", (0.8, 0.8, 0.8)),
    **{name: (name, None) for name in OWN})
SHINING = dict(glow=(2.6, 1.30, 0.39), lit=(3.0, 1.68, 0.60))
# How many metres of a thing one picture covers.
TILES = dict(tile=1.6, sacking=0.9, wicker=0.5, brick=0.62, copper=0.55, forged=0.5, linen=0.45, hay=0.55, hide=0.5, crust=0.4, earthen=0.5)
# The longest side of a triangle when the light is worked out, in metres.
FINE = dict(stone=0.25, lime=0.34, oak=0.40, board=0.40, plain=0.30)


def add(name, metres):
    """Another picture, `assets/textures/ox_NAME.ktx2`, that covers so many metres. It becomes a material `k.NAME`. A room calls
    this at the top of its file, and has a `paint_ROOM.py` beside it that makes the picture."""
    assert len(name) <= 7, name
    FILES[name], KINDS[name], TILES[name] = "ox_" + name, (name, None), metres


@cache
def picture(name):
    """A picture in linear light, from the largest level of its file."""
    if name not in FILES:
        return np.ones((1, 1, 3))
    import zstandard

    data = (TEXTURES / (FILES[name] + ".ktx2")).read_bytes()
    if data[:4] != b"\xabKTX":
        raise SystemExit(f"{FILES[name]}.ktx2 is not here: git lfs pull --include 'assets/textures/{FILES[name]}.ktx2'")
    kind, _, wide, high = struct.unpack("<4I", data[12:28])
    assert kind == 43, name
    at, long, whole = struct.unpack("<3Q", data[80:104])
    raw = zstandard.ZstdDecompressor().decompress(data[at:at + long], max_output_size=whole)
    c = np.frombuffer(raw, np.uint8).reshape(high, wide, 4)[:, :, :3] / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


@cache
def even(name):
    """What a picture gives back on the whole."""
    return picture(name).mean((0, 1))


def tint(kind):
    mesh, by = KINDS[kind]
    return np.asarray(by, float) if by is not None else 1 / even(mesh)
