"""The streets whose houses carry fronts, and what is special to each. `fronts.py` makes them all.

A new street is a new table here: its houses with the wall that each has on it, how far they may reach,
and what hangs on them. Then `ground.py NAME` measures the ground by the walls, `fronts.py NAME` counts
and tries the rules, and `pack.py -- --fronts NAME` writes assets/places/NAME.bin.
"""
from fronts import Street

# The west side is the lower one in the city that climbs, so there the beams reach up for the height that
# the houses lack, and most of the painted boards hang there.
_WEST = [f"omb_f{n:04}" for n in range(6, 20)]
_EAST = [f"omb_f{n:04}" for n in range(37, 49)]
CUT = Street(
    "the_cut", (-213.5, 0.0), {name: 2 for name in _WEST} | {name: 0 for name in _EAST},
    bank=0.28,
    rise=lambda h: (1.3 if h.levels == 2 else 0.9, 2.6) if h.id in _WEST else (1.0 if h.levels == 2 else 0.45, 1.55),
    dense=lambda h: -168 < h.middle[1] < -95,
    high={"omb_f0007", "omb_f0012", "omb_f0014", "omb_f0019", "omb_f0039", "omb_f0043", "omb_f0047"},
    bays={"omb_f0008", "omb_f0010", "omb_f0011", "omb_f0013", "omb_f0037", "omb_f0041", "omb_f0043", "omb_f0039"},
    pents={"omb_f0009", "omb_f0011", "omb_f0042", "omb_f0043", "omb_f0019"},
    arms={
        "omb_f0018": (-0.24, "cask"), "omb_f0017": (0.25, "basket"), "omb_f0016": (0.24, "basket"), "omb_f0013": (0.0, "bale"),
        "omb_f0012": (0.22, "cask"), "omb_f0010": (0.1, "bale"), "omb_f0007": (-0.2, "basket"),
        "omb_f0047": (0.22, "bale"), "omb_f0046": (-0.24, "basket"), "omb_f0044": (0.25, "cask"), "omb_f0041": (0.1, "bale"),
        "omb_f0039": (0.0, "basket"), "omb_f0037": (-0.1, "bale"),
    },
    signs={
        "omb_f0018": [(0.27, 1.55, (2, 1))], "omb_f0017": [(-0.27, 1.75, (1, 3))], "omb_f0016": [(-0.24, 1.55, (2, 2))],
        "omb_f0014": [(0.0, 1.0, (2, 3))], "omb_f0013": [(-0.36, -1.2, (1, 2))], "omb_f0012": [(-0.25, 0.9, (0, 1))],
        "omb_f0010": [(-0.33, -1.3, (2, 0))], "omb_f0019": [(0.0, -1.15, (1, 0))], "omb_f0044": [(-0.3, 0.7, (0, 3))],
        "omb_f0041": [(-0.28, 0.9, (1, 1))],
    },
    # They are in the middle of the old picture.
    shops={"omb_f0045", "omb_f0046", "omb_f0038"},
    bare={"omb_f0047": 1},
    ajar="omb_f0047",
    # A block of stone with a grating stands before the wall here.
    taken={"omb_f0046": (-4.2, -2.9)},
    # As it was delivered to build 43. Set it to True when the street is opened again: its bales have no
    # underside, and one sees up into them.
    sewn=False,
    bridge=("omb_f0015", "omb_f0045", (-213.5, -119.0), 10.15),
    shores=[("omb_f0010", "omb_f0039", (-213.5, -48.2), 8.9, 48)],
)

# From the Cut up to the Bellstand, eight metres from wall to wall. The fronts go out a metre and a half at
# the most, so the sky is a strip five metres broad.
_NORTH = {f"omb_f0{n}": 2 for n in (175, 176, 179, 180, 181, 186, 187, 188, 189, 195, 196, 197)}
_SOUTH = {f"omb_f0{n}": 0 for n in (177, 178, 182, 183, 184, 185, 190, 191, 192, 193, 194, 198, 199, 200)}
BELL = Street(
    "east_cut_to_bell", (-98.0, -150.0), _NORTH | _SOUTH,
    width=8.4, dice=(1760, 11000, 12000, 1790, 1820),
    last=(0.85, 1.1), first=(0.7, 0.95), step=(0.26, 0.42), most=1.5, brow=(0.18, 0.28), brow_most=1.7, halves=(0.22, 0.38),
    arm=3.3, rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.1), sail=(0.75, 1.0), board=(0.85, 1.0),
    carts=(1.6, 2.6), dense=lambda h: False, rolls=0.62, grids=(2.0, 3.0), wares=0.45, lean=True, homes=0.3,
    high={"omb_f0179", "omb_f0188", "omb_f0189", "omb_f0194"},
    bays={"omb_f0176", "omb_f0181", "omb_f0192", "omb_f0197", "omb_f0200", "omb_f0178"},
    pents={"omb_f0186", "omb_f0198", "omb_f0185", "omb_f0199"},
    arms={"omb_f0177": (0.0, "bale"), "omb_f0183": (-0.25, "cask"), "omb_f0184": (0.0, "bale"), "omb_f0189": (0.25, "cask"), "omb_f0193": (0.25, "basket")},
    signs={
        "omb_f0179": [(0.3, -1.2, (0, 1))], "omb_f0190": [(-0.3, 0.9, (2, 1))], "omb_f0191": [(0.28, -1.1, (1, 3))],
        "omb_f0194": [(-0.25, -1.0, (2, 2))], "omb_f0200": [(0.3, 0.8, (2, 0))], "omb_f0185": [(0.3, 1.0, (1, 2))],
    },
    kept={
        # The gallery over the street, and the signs of the two shops.
        "omb_f0180": [(2.3, 4.8, 4.3, 7.1)], "omb_f0183": [(-0.6, 1.9, 4.4, 7.2)],
        "omb_f0182": [(-0.1, 0.1, 2.4, 3.42)], "omb_f0187": [(-0.1, 0.1, 2.4, 3.42)],
    },
    # A wall of the terraces ends here.
    taken={"omb_f0186": (3.3, 4.2)},
)

STREETS = {street.name: street for street in (CUT, BELL)}
