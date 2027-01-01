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
        "omb_f0014": (0.0, "cask"), "omb_f0012": (0.22, "basket"), "omb_f0010": (0.1, "bale"), "omb_f0007": (-0.2, "salt"),
        "omb_f0047": (0.22, "bale"), "omb_f0046": (-0.24, "basket"), "omb_f0044": (0.25, "cask"), "omb_f0041": (0.1, "bale"),
        "omb_f0039": (0.0, "basket"), "omb_f0037": (-0.1, "bale"),
    },
    signs={
        "omb_f0018": [(0.27, 1.55, (2, 1))], "omb_f0017": [(-0.27, 1.75, (1, 3))], "omb_f0016": [(-0.24, 1.55, (2, 2))],
        "omb_f0014": [(0.0, 1.0, (1, 2))], "omb_f0013": [(-0.36, -1.2, (2, 3))], "omb_f0012": [(-0.25, 0.9, (0, 1))],
        "omb_f0010": [(0.33, -1.3, (2, 0))], "omb_f0019": [(0.0, -1.15, (1, 0))], "omb_f0044": [(-0.3, 0.7, (0, 3))],
        "omb_f0041": [(-0.28, 0.9, (1, 1))],
    },
    # Two of the Common Bench live here, a dyer, a fishwife, an old waterman and three who make casks and tubs.
    # Sacks of salt go up to the merchant of it. She who keeps the pawnshop on the Tallage shows nothing:
    # one would take her home for another pawnshop.
    trades={
        "omb_f0048": "bench", "omb_f0006": "bench", "omb_f0008": "skeins", "omb_f0038": "fish", "omb_f0040": "oars",
        "omb_f0045": "tubs", "omb_f0015": "kegs",
    },
    # They are in the middle of the old picture.
    shops={"omb_f0045", "omb_f0046", "omb_f0038"},
    bare={"omb_f0047": 1},
    ajar="omb_f0047", full=True,
    # A block of stone with a grating stands before the wall here.
    taken={"omb_f0046": (-4.2, -2.9)},
    bridge=("omb_f0015", "omb_f0045", (-213.5, -119.0), 10.15),
    shores=[("omb_f0010", "omb_f0039", (-213.5, -48.2), 8.9, 48)],
)

# The Cut on the other side of the Tallage, down to the Shambles: eleven houses, and three of them have a
# single storey, whose gable alone goes out over the street. In the city that climbs those on the west side
# stand in a lane of their own, two to four metres under the street and behind its rail, so that one looks into
# their storeys. The ropewalk is behind the houses in the east.
_LANE = [f"omb_f{n:04}" for n in range(1, 6)]
_ROPE = [f"omb_f{n:04}" for n in range(31, 37)]
SHAMBLES = Street(
    "cut_to_shambles", (-213.5, 143.0), {name: 2 for name in reversed(_LANE)} | {name: 0 for name in reversed(_ROPE)},
    bank=0.28, dice=(6760, 61000, 62000, 6790, 6820),
    first=(1.0, 1.25), last=(1.15, 1.45), step=(0.4, 0.6), most=2.3, brow_most=2.6,
    rise=lambda h: (1.3, 1.5) if h.levels == 1 else (1.2 if h.levels == 2 else 0.6, 2.4 if h.id in _LANE else 1.7),
    dense=lambda h: False, rolls=0.7, grids=(1.6, 2.4), wares=0.5, lean=True, homes=0.6, few=0.2, stretch=90.0, far=95.0, boarded=0.12, limes=(0.3, 0.25, 0.17, 0.2, 0.08),
    high={"omb_f0035"},
    bays={"omb_f0002", "omb_f0005", "omb_f0036"},
    pents={"omb_f0004"},
    arms={
        "omb_f0005": (0.24, "bale"), "omb_f0002": (-0.24, "basket"), "omb_f0001": (0.25, "cask"),
        "omb_f0036": (0.24, "cask"), "omb_f0034": (-0.25, "bale"), "omb_f0033": (0.25, "coils"), "omb_f0031": (0.25, "coils"),
    },
    signs={
        "omb_f0002": [(0.25, 0.9, (1, 3))], "omb_f0003": [(0.2, 0.95, (2, 1))], "omb_f0035": [(-0.28, -1.0, (1, 2))],
        "omb_f0033": [(-0.33, 0.95, (0, 2))], "omb_f0032": [(0.0, -1.1, (2, 2))],
    },
    # The long wall that one sees from the Chain Bridge.
    beside={"omb_f0031": [(3,)]},
    # Sacks lie by these doors.
    taken={"omb_f0004": (1.3, 2.7), "omb_f0002": (1.2, 2.6)},
    shores=[("omb_f0005", "omb_f0035", (-213.5, 122.9), 8.3, 6048)],
    # Rohese Ashe deals in salt. Lise Copp in the last house keeps the pawnshop on the Tallage, and shows nothing.
    trades={"omb_f0004": "salt"},
    # Who lives in the lane. All of it stands by a wall, and nobody walks there.
    stands_in=(2,),
    stands=[
        ("omb_f0002", -1.33, 0.20, 0, "bench"),
        ("omb_f0001", 4.10, 0.40, 0, "cask"), ("omb_f0001", 4.82, 0.38, 0, "cask"), ("omb_f0001", 5.46, 0.32, 0, "small tub"),
        ("omb_f0004", -1.95, 3.50, 0, "cask"), ("omb_f0004", -1.24, 3.48, 0, "cask"), ("omb_f0004", -1.62, 2.93, 0, "small tub"),
        ("omb_f0005", -3.40, 3.58, 180, "wood"),
    ],
    wash={"omb_f0004": (1, 2), "omb_f0001": (1.25, 1)},
)

# From the Cut up to the Bellstand, eight metres from wall to wall. The fronts go out a metre and a half at
# the most, so the sky is a strip five metres broad.
_NORTH = {f"omb_f0{n}": 2 for n in (175, 176, 179, 180, 181, 186, 187, 188, 189, 195, 196, 197)}
_SOUTH = {f"omb_f0{n}": 0 for n in (177, 178, 182, 183, 184, 185, 190, 191, 192, 193, 194, 198, 199, 200)}
BELL = Street(
    "east_cut_to_bell", (-98.0, -150.0), _NORTH | _SOUTH, full=True,
    width=8.4, dice=(1760, 11000, 12000, 1790, 1820),
    last=(0.85, 1.1), first=(0.7, 0.95), step=(0.26, 0.42), most=1.5, brow=(0.18, 0.28), brow_most=1.7, halves=(0.22, 0.38),
    arm=3.3, rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.1), sail=(0.75, 1.0), board=(0.85, 1.0),
    carts=(1.6, 2.6), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.35, lean=True, stretch=84.0, far=90.0, boarded=0.06, limes=(0.34, 0.24, 0.12, 0.26, 0.04), homes=0.3,
    high={"omb_f0179", "omb_f0188", "omb_f0189", "omb_f0194"},
    bays={"omb_f0176", "omb_f0181", "omb_f0192", "omb_f0197", "omb_f0200", "omb_f0178"},
    pents={"omb_f0186", "omb_f0198", "omb_f0185", "omb_f0199"},
    arms={"omb_f0177": (0.0, "bale"), "omb_f0183": (-0.25, "cask"), "omb_f0184": (0.0, "bale"), "omb_f0189": (0.25, "cask"), "omb_f0193": (0.25, "basket")},
    signs={
        "omb_f0179": [(0.3, -1.2, (0, 1))], "omb_f0190": [(-0.3, 0.9, (2, 1))], "omb_f0191": [(0.28, -1.1, (1, 3))],
        "omb_f0194": [(-0.25, -1.0, (2, 2))], "omb_f0200": [(0.3, 0.8, (2, 0))], "omb_f0185": [(0.3, 1.0, (1, 2))],
    },
    # A cook, an old guard of the gate, a verger, a shoemaker's apprentice, a potter and a spicer.
    trades={"omb_f0186": "pans", "omb_f0192": "shield", "omb_f0176": "candles", "omb_f0199": "shoes", "omb_f0181": "pots", "omb_f0197": "spices"},
    kept={
        # The gallery over the street, and the signs of the two shops.
        "omb_f0180": [(2.3, 4.8, 4.3, 7.1)], "omb_f0183": [(-0.6, 1.9, 4.4, 7.2)],
        "omb_f0182": [(-0.1, 0.1, 2.4, 3.42)], "omb_f0187": [(-0.1, 0.1, 2.4, 3.42)],
    },
    # A wall of the terraces ends here.
    taken={"omb_f0186": (3.3, 4.2)},
    shores=[("omb_f0188", "omb_f0192", (-68.4, -152.7), 8.3, 147)],
)

# From the Bellstand down to the Harne Gate, ten metres from wall to wall. Its lower half has the low
# houses of traders, so there it is the awnings, the boards and the beams that fill the air. Four houses
# have a single storey, and nothing to carry out.
_NORTH = {f"omb_f0{n}": 2 for n in ("096", 100, 101, 102, 103, 104, 105, 106, 107, 115, 116, 117, 118, 119, 120)}
_SOUTH = {f"omb_f0{n}": 0 for n in ("097", "098", "099", 108, 109, 110, 111, 112, 121, 122, 123, 124, 126)}
HARNE = Street(
    "harne_road", (29.0, -311.0), _NORTH | _SOUTH, full=True,
    width=9.9, dice=(2760, 21000, 22000, 2790, 2820),
    last=(0.95, 1.25), first=(0.75, 1.0), step=(0.28, 0.45), most=1.7, brow=(0.2, 0.32), brow_most=1.95, halves=(0.25, 0.42),
    arm=3.8, rise=lambda h: (1.0 if h.levels == 2 else 0.5, 1.3), sail=(0.95, 1.25), board=(0.95, 1.1),
    carts=(1.8, 3.0), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.35, lean=True, stretch=98.0, far=95.0, boarded=0.06, limes=(0.34, 0.24, 0.12, 0.26, 0.04), homes=0.25,
    high={"omb_f0096", "omb_f0100", "omb_f0104", "omb_f0110"},
    bays={"omb_f0099", "omb_f0101", "omb_f0108", "omb_f0118", "omb_f0124", "omb_f0098", "omb_f0106", "omb_f0122"},
    pents={"omb_f0105", "omb_f0112", "omb_f0120", "omb_f0119"},
    arms={"omb_f0109": (-0.25, "bale"), "omb_f0104": (0.25, "cask"), "omb_f0111": (0.25, "basket"), "omb_f0123": (0.25, "bale"), "omb_f0117": (-0.25, "basket"), "omb_f0101": (0.0, "cask")},
    signs={
        "omb_f0102": [(0.28, -1.0, (2, 1))], "omb_f0107": [(-0.3, 0.8, (2, 2))], "omb_f0105": [(0.3, -0.9, (0, 1))], "omb_f0106": [(-0.3, 0.9, (1, 1))],
        "omb_f0111": [(-0.3, 1.0, (1, 2))], "omb_f0121": [(0.3, -0.8, (0, 3))], "omb_f0122": [(-0.28, 0.9, (1, 3))], "omb_f0116": [(0.3, -0.8, (2, 0))], "omb_f0119": [(0.28, -0.8, (0, 2))],
    },
    kept={
        # The signs of two shops, and the beam of a loft.
        "omb_f0110": [(-0.1, 0.1, 2.4, 3.42)], "omb_f0115": [(-0.1, 0.1, 2.4, 3.42)],
        "omb_f0097": [(-0.6, 0.6, 7.6, 9.4)],
    },
    shores=[("omb_f0096", "omb_f0099", (51.6, -240.7), 8.2, 71), ("omb_f0104", "omb_f0110", (37.2, -312.5), 7.9, 147)],
)

# The first street of dwellings in the east, seven metres from wall to wall. People live here, so there
# are few shops, and washing hangs over the way. The light must get down, and nothing goes out far.
_NORTH = {f"omb_{n}": 2 for n in ("f0377", "f0383", "f0384", "f0385", "f0386", "i0511", "f0391", "f0392", "f0393", "f0394")}
_SOUTH = {f"omb_f0{n}": 0 for n in (378, 379, 380, 381, 382, 387, 388, 389, 390, 395, 396, 397, 398)}
HOMES = Street(
    "east_residential_1", (163.0, -150.0), _NORTH | _SOUTH,
    width=7.2, dice=(3760, 31000, 32000, 3790, 3820),
    last=(0.7, 0.95), first=(0.55, 0.8), step=(0.2, 0.34), most=1.2, brow=(0.14, 0.22), brow_most=1.4, halves=(0.18, 0.3),
    arm=2.9, rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.0), sail=(0.6, 0.8), board=(0.75, 0.9),
    carts=(1.2, 2.2), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.35,
    lean=True, stretch=78.0, far=88.0, boarded=0.06, limes=(0.34, 0.24, 0.12, 0.26, 0.04), homes=0.12,
    high={"omb_f0383", "omb_f0395", "omb_f0398"},
    bays={"omb_f0378", "omb_f0381", "omb_f0386", "omb_f0390", "omb_f0394"},
    pents={"omb_f0382", "omb_f0396", "omb_f0377"},
    arms={"omb_f0395": (0.22, "bale"), "omb_f0386": (-0.24, "cask"), "omb_f0379": (0.0, "basket")},
    # A wheelwright's apprentice, a locksmith, a cutler, and three who sell eggs, milk and fruit.
    trades={"omb_f0377": "wheel", "omb_f0382": "keys", "omb_f0378": "knives", "omb_f0394": "eggs", "omb_f0393": "pails", "omb_f0380": "fruit"},
    signs={
        "omb_f0381": [(0.3, -1.1, (1, 1))], "omb_f0389": [(-0.3, 0.8, (2, 2))], "omb_f0392": [(-0.28, 0.8, (0, 3))], "omb_f0398": [(0.28, -1.0, (0, 1))],
    },
    kept={
        # The gallery over the street, the sign of a shop and the awning of another.
        "omb_f0385": [(0.55, 3.05, 3.9, 7.2)], "omb_f0388": [(2.9, 5.4, 4.3, 7.5)],
        "omb_f0383": [(-0.1, 0.1, 2.4, 3.42), (-3.28, -3.04, 3.9, 4.5)], "omb_f0384": [(-1.2, 1.2, 2.1, 2.8)],
        # The washing: where its lines are made fast in the two cities.
        "omb_f0377": [(-2.95, -2.71, 4.6, 5.2)], "omb_f0378": [(2.51, 2.75, 4.5, 6.2)], "omb_f0387": [(0.27, 0.51, 3.8, 5.1)],
        "omb_f0392": [(0.76, 1.0, 4.5, 5.1)], "omb_f0396": [(4.14, 4.38, 4.4, 6.4)], "omb_f0393": [(-0.34, -0.1, 3.6, 4.2)], "omb_f0397": [(4.89, 5.13, 3.5, 4.7)],
    },
    shores=[("omb_f0386", "omb_f0389", (152.3, -161.5), 7.3, 106)],
)

# The glaziers' row, nine metres from wall to wall. It is short, with four houses on one side and three on
# the other. Their workshops stand open to the street behind arches of stone (`glaziers.py`), so that one
# sees the fires from far down the row, and there is glass against every wall.
CINDER = Street(
    "cinder_row", (-91.0, 150.0), {"omb_f0137": 2, "omb_f0144": 2, "omb_f0145": 2, "omb_f0146": 2, "omb_f0142": 0, "omb_f0143": 0, "omb_f0147": 0},
    width=9.4, dice=(4760, 41000, 42000, 4790, 4820),
    last=(1.05, 1.3), first=(0.9, 1.15), step=(0.3, 0.45), most=1.65, brow=(0.2, 0.32), brow_most=1.9, halves=(0.25, 0.42),
    arm=3.6, rise=lambda h: (1.0 if h.levels == 2 else 0.5, 1.3), sail=(0.9, 1.15), board=(0.95, 1.1),
    carts=(1.8, 2.9), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.5, lean=True, stretch=70.0, far=90.0, boarded=0.05, limes=(0.42, 0.24, 0.06, 0.28, 0.0), homes=0.5,
    # Petronel of the Row has a seat on the Common Bench.
    trades={"omb_f0146": "bench"},
    high={"omb_f0147"}, bays={"omb_f0145", "omb_f0142"}, pents={"omb_f0137"},
    arms={"omb_f0147": (-0.24, "basket")},
    works={
        "omb_f0144": [(1.9, 1.45, 1.35, 1.2, 1.0), (-1.35, 0.9, 1.55, 0.8, 0.8)],
        "omb_f0145": [(3.3, 0.95, 2.3, 0.0, 0.25), (0.4, 1.05, 1.5, 0.95, 0.75), (-2.6, 0.9, 1.55, 0.8, 0.6)],
        "omb_f0143": [(-1.9, 1.2, 1.45, 1.05, 0.95), (1.5, 0.9, 2.25, 0.0, 0.35)],
    },
    smithies=[("omb_f0145", 0.4)],
    stands=[
        ("omb_f0144", 6.05, 0.78, -7, "table"), ("omb_f0144", -0.38, 0.0, 0, "panels"),
        ("omb_f0144", -3.52, 0.72, 4, "crates"), ("omb_f0144", -2.68, 0.33, 0, "tub"), ("omb_f0144", -3.8, 1.4, 20, "blocks"),
        ("omb_f0145", 4.6, 0.42, 0, "tub"), ("omb_f0145", 1.38, 0.0, 0, "panels"), ("omb_f0145", 2.25, 1.05, -5, "crates"), ("omb_f0145", 4.62, 1.15, 0, "coal"),
        ("omb_f0145", -1.6, 0.0, 0, "tall panels"), ("omb_f0145", -4.35, 0.0, 0, "panel"),
        ("omb_f0143", -0.62, 0.0, 0, "tall panels"), ("omb_f0143", 2.95, 0.55, -4, "crate"), ("omb_f0143", 3.75, 0.45, 0, "tub"),
        ("omb_f0147", 5.25, 0.5, 3, "crates"), ("omb_f0147", 4.35, 0.45, 0, "tub"), ("omb_f0147", 6.0, 1.08, 0, "coal"),
        ("omb_f0144", -2.0, 9.6, 105, "cart"),
        # Before the blind end of the first house, beside the table. A way to its door runs close to the wall.
        ("omb_f0144", 3.985, -1.75, 90, "rack"), ("omb_f0144", 5.55, -0.12, 82, "easel"), ("omb_f0144", 6.6, -1.55, 84, "crates"), ("omb_f0144", 7.2, -0.7, 0, "cask"), ("omb_f0144", 7.75, -1.1, 0, "tub"),
        # And more along the wall, all the way down.
        ("omb_f0146", -0.72, 0.46, 5, "low crate"), ("omb_f0145", -0.98, 0.52, 4, "low crate"), ("omb_f0145", -3.70, 0.27, 0, "small tub"), ("omb_f0145", 1.62, 0.95, 0, "small tub"),
        ("omb_f0146", 2.55, 0.32, 0, "wood"), ("omb_f0146", 3.75, 0.42, 0, "cask"), ("omb_f0146", 1.2, 0.45, -4, "crates"), ("omb_f0146", 0.28, 0.40, 0, "tub"), ("omb_f0146", -1.75, 0.0, 0, "tall panels"), ("omb_f0146", -2.75, 0.0, 0, "panel"),
    ],
    # The bowl hangs lower than the beam. Only handcarts come here.
    shores=[("omb_f0145", "omb_f0147", (-90.2, 147.9), 7.45, 47)], dish=1.9, over=(4.4, 4.2), stones=0.72,
)

# The narrowest lane of the city, between two houses on its way from the Wickmarket to the Tallage. Three
# metres lie between them at the street and half of that under the eaves. Its walls are in `alley.py`.
NEEDLE = Street(
    "needle", (-97.8, 180.4), {"omb_f0136": 2, "omb_f0137": 0},
    width=3.2, dice=(5760, 51000, 52000, 5790, 5820), lane=True, stones=0.5,
    last=(0.75, 0.85), first=(0.72, 0.85), step=(0.09, 0.15), most=1.02, brow=(0.06, 0.09), brow_most=1.10, halves=(0.10, 0.18),
    arm=3.2, carts=(1.2, 1.5), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), lean=True, stretch=40.0, far=60.0, boarded=0.12, limes=(0.18, 0.2, 0.34, 0.08, 0.2),
    pents={"omb_f0137"}, taken={"omb_f0136": (-9.0, 9.0), "omb_f0137": (-9.0, 9.0)},
)

# From the builders' quarter to the Bellstand, seven metres and a half from wall to wall, and people live over
# their trades. It turns hard at both its ends, so nobody sees out of it. Washing hangs over the way.
_NORTH = {f"omb_f0{n}": 2 for n in range(149, 157)}
_SOUTH = {f"omb_f0{n}": 0 for n in range(157, 165)}
CROOK = Street(
    "crookneck", (145.0, 14.0), _NORTH | _SOUTH,
    width=7.6, dice=(7760, 71000, 72000, 7790, 7820),
    last=(0.75, 1.0), first=(0.6, 0.85), step=(0.22, 0.36), most=1.3, brow=(0.15, 0.24), brow_most=1.5, halves=(0.2, 0.32),
    arm=3.0, rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.05), sail=(0.65, 0.85), board=(0.8, 0.95),
    carts=(1.3, 2.3), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=100.0, far=92.0, boarded=0.10, limes=(0.24, 0.30, 0.16, 0.20, 0.10), homes=0.6, few=0.5,
    # The noon sun has to come in under the last of them.
    high={"omb_f0149", "omb_f0159", "omb_f0160", "omb_f0164"},
    bays={"omb_f0151", "omb_f0156", "omb_f0163"},
    pents={"omb_f0154", "omb_f0158"},
    # A builder, a mender of bridges, a smith and a mason live here.
    arms={"omb_f0149": (0.0, "planks"), "omb_f0157": (0.0, "stone"), "omb_f0153": (0.0, "bale"), "omb_f0160": (0.25, "cask"), "omb_f0164": (-0.25, "basket")},
    trades={"omb_f0150": "planks", "omb_f0152": "tools"},
    signs={
        "omb_f0152": [(0.3, -1.1, (1, 2))], "omb_f0154": [(0.3, -1.0, (1, 0))], "omb_f0156": [(-0.3, 0.8, (1, 3))], "omb_f0161": [(0.28, -1.1, (2, 3))],
        "omb_f0163": [(-0.28, 0.9, (0, 3))], "omb_f0162": [(-0.3, -1.0, (0, 1))],
    },
    kept={
        # The gallery over the street, an awning, and where the washing is made fast in the two cities.
        "omb_f0164": [(-1.2, 1.2, 2.0, 2.8)], "omb_f0155": [(-0.51, 1.99, 4.1, 7.2)], "omb_f0162": [(2.77, 5.27, 4.3, 7.4)],
        "omb_f0150": [(-4.4, -4.16, 4.8, 5.3)], "omb_f0152": [(-3.2, -2.96, 3.2, 3.9), (2.54, 2.78, 4.0, 4.6)], "omb_f0153": [(0.92, 1.16, 4.7, 5.3)],
        "omb_f0156": [(0.73, 0.97, 3.2, 4.0)], "omb_f0159": [(-5.77, -5.53, 4.8, 5.3)], "omb_f0163": [(4.32, 4.56, 3.6, 5.0)],
        "omb_f0160": [(-5.81, -5.57, 3.9, 4.9), (-0.07, 0.17, 3.5, 4.1), (4.5, 4.74, 4.4, 6.1)],
    },
    # What the city has set down by the doors.
    # The last house belongs to a cat: she sleeps on the sill of a window there, and under the awning by the door.
    taken={"omb_f0151": (-2.3, -1.2), "omb_f0154": (-2.3, -1.3), "omb_f0158": (-2.9, 2.2), "omb_f0161": (-2.3, 2.7), "omb_f0164": (-5.5, 5.5)},
    shores=[("omb_f0151", "omb_f0159", (161.3, 24.7), 7.4, 7048)],
)

# Past the yard of the bellfounders to the wall in the east. Bells go this way to their towers, so there is
# room under everything. Workshops and stores are low here, and six houses have a single storey.
_NORTH = {f"omb_{n}": 2 for n in ("i0376", "f0318", "f0319", "f0323", "f0324", "f0325", "f0326", "f0327", "f0328")}
_SOUTH = {f"omb_f0{n}": 0 for n in (313, 314, 315, 316, 317, 320, 321, 322, 329, 330, 332, 333, 334, 335)}
SPUR = Street(
    "bellfounder_spur", (152.0, -368.0), _NORTH | _SOUTH,
    width=8.4, dice=(8760, 81000, 82000, 8790, 8820),
    last=(0.85, 1.1), first=(0.7, 0.95), step=(0.26, 0.42), most=1.5, brow=(0.18, 0.28), brow_most=1.7, halves=(0.22, 0.38), loft=(0.7, 0.95),
    arm=3.3, rise=lambda h: (1.2, 1.3) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.2), sail=(0.75, 1.0), board=(0.85, 1.0),
    carts=(1.8, 2.7), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.35, lean=True, stretch=84.0, far=92.0, boarded=0.22, limes=(0.20, 0.24, 0.22, 0.14, 0.20), homes=0.3,
    # The loft of the third has a beam of its own, which wants a metre of air before the gable.
    high={"omb_f0313", "omb_f0332", "omb_f0314"},
    bays={"omb_f0317", "omb_f0319", "omb_f0324", "omb_f0327"},
    pents={"omb_i0376", "omb_f0333", "omb_f0320"},
    arms={"omb_f0330": (0.0, "bell"), "omb_f0325": (0.25, "bale"), "omb_f0318": (0.0, "basket"), "omb_f0334": (-0.25, "bell"), "omb_f0321": (0.25, "cask")},
    # A sweeper of streets, the keeper of the well before the door, one who helps at a stall for food, the
    # First Seat of the Bench and a man of the militia. The keeper of the tubs has linen to dry.
    trades={"omb_i0376": "brooms", "omb_f0315": "ropes", "omb_f0319": "food", "omb_f0332": "banner", "omb_f0335": "shield"},
    wash={"omb_f0316": (0, 1)},
    signs={
        "omb_f0324": [(0.28, -1.0, (2, 0))], "omb_f0328": [(-0.28, 0.8, (1, 2))], "omb_f0322": [(0.3, 0.9, (1, 3))],
        "omb_f0326": [(0.3, 0.8, (2, 3))], "omb_f0314": [(0.3, -1.2, (0, 2))],
    },
    kept={
        # The gallery over the street, and the beam of a loft.
        "omb_f0325": [(-1.37, 1.13, 4.4, 7.2)], "omb_f0332": [(-6.6, -5.09, 4.3, 7.1)], "omb_f0314": [(-0.6, 0.6, 12.2, 13.9)],
    },
    taken={
        "omb_f0314": (-2.6, 2.7), "omb_f0316": (-2.7, 3.1), "omb_f0321": (1.2, 2.8), "omb_f0324": (1.3, 2.1), "omb_f0326": (-2.3, 2.3), "omb_f0328": (1.8, 2.7),
        "omb_f0330": (1.8, 3.1),
    },
)

# From the green of Saint Maren up to the Bellstand, between houses that get taller all the way.
_NORTH = {f"omb_f0{n}": 2 for n in (201, 202, 203, 204, 209, 210, 211, 212, 213)}
_SOUTH = {f"omb_f0{n}": 0 for n in (205, 206, 207, 208, 214, 215, 216, 217)}
MAREN = Street(
    "maren_to_bell", (-58.0, -224.0), _NORTH | _SOUTH,
    width=7.9, dice=(9760, 91000, 92000, 9790, 9820),
    last=(0.8, 1.05), first=(0.65, 0.9), step=(0.24, 0.38), most=1.4, brow=(0.16, 0.26), brow_most=1.6, halves=(0.2, 0.34),
    arm=3.1, rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.1), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.4, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=90.0, boarded=0.08, limes=(0.36, 0.22, 0.10, 0.28, 0.04), homes=0.5, few=0.5, gloom=0.6,
    high={"omb_f0211", "omb_f0213", "omb_f0216"},
    bays={"omb_f0201", "omb_f0208", "omb_f0212", "omb_f0217"},
    pents={"omb_f0207", "omb_f0204", "omb_f0214"},
    # A brewer, one who sets the hoops on casks, and a lamplighter.
    arms={"omb_f0201": (-0.25, "basket"), "omb_f0203": (0.25, "cask"), "omb_f0216": (0.0, "bale"), "omb_f0213": (0.25, "basket")},
    trades={"omb_f0206": "hoops", "omb_f0214": "lamps"},
    signs={
        "omb_f0203": [(-0.3, -1.0, (1, 0))],
        "omb_f0202": [(0.28, -0.9, (1, 1))], "omb_f0205": [(0.0, 0.8, (2, 1))], "omb_f0209": [(-0.28, 0.9, (0, 2))], "omb_f0215": [(-0.2, 0.9, (2, 2))],
    },
    kept={
        # The gallery over the street, the sign of the shop below it, and the washing.
        "omb_f0210": [(-1.33, 1.17, 4.4, 7.2), (-0.1, 0.1, 2.4, 3.42)], "omb_f0215": [(2.12, 4.62, 4.4, 7.2)],
        "omb_f0201": [(-3.93, -3.69, 3.3, 5.3)], "omb_f0202": [(-0.49, -0.25, 3.4, 4.4)], "omb_f0203": [(-0.61, -0.37, 4.1, 5.7)], "omb_f0209": [(-0.21, 0.03, 3.8, 4.9)],
        "omb_f0211": [(1.76, 2.0, 4.1, 4.9)], "omb_f0212": [(1.6, 1.84, 4.4, 5.1)], "omb_f0206": [(-3.91, -3.67, 3.7, 4.3), (5.43, 5.67, 3.2, 3.9)],
        "omb_f0208": [(-4.34, -4.1, 4.1, 4.7)], "omb_f0214": [(2.71, 2.95, 3.6, 4.3)], "omb_f0216": [(2.03, 2.27, 4.3, 4.9)], "omb_f0217": [(3.02, 3.26, 4.6, 5.2)],
    },
    taken={
        "omb_f0203": (-3.0, -1.9), "omb_f0204": (-3.0, 2.9), "omb_f0206": (-2.4, -1.3), "omb_f0210": (-2.2, -1.0), "omb_f0213": (-2.8, -1.6), "omb_f0215": (-2.6, -1.4),
        # A stair in the street ends here.
        "omb_f0205": (-4.2, -3.4),
    },
)

# The lane behind the bonded warehouse. In the city that climbs it goes up a stair and along the top of a wall,
# six metres over the street below. A merchant, a laundress and her father the miller live in the three
# houses up there. The other four stand below, across the lower street.
LANE = Street(
    "river_west_lane", (-303.0, 74.0),
    {"omb_f0361": 0, "omb_f0362": 0, "omb_f0363": 0, "omb_f0355": 2, "omb_f0356": 2, "omb_i0162": 1, "omb_i0198": 1},
    width=12.0, dice=(8760, 81000, 82000, 8790, 8820),
    last=(0.9, 1.15), first=(0.7, 0.95), step=(0.32, 0.46), most=1.6, brow=(0.2, 0.32), brow_most=1.9, halves=(0.22, 0.38),
    arm=3.6, rise=lambda h: (1.3, 1.5) if h.levels == 1 else (1.0 if h.levels == 2 else 0.5, 1.3), sail=(0.85, 1.1), board=(0.9, 1.05),
    carts=(1.6, 2.6), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.35, lean=True, stretch=60.0, far=90.0, boarded=0.10, limes=(0.34, 0.24, 0.14, 0.24, 0.04), homes=0.3,
    airy={"omb_f0362": (2, "linen")}, hoists={"omb_f0361": -0.9},
    bays={"omb_f0355"},
    arms={"omb_f0363": (0.0, "bale"), "omb_i0198": (0.25, "basket"), "omb_f0356": (0.0, "coils")},
    taken={"omb_f0361": (-9.0, 9.0), "omb_f0362": (-9.0, 1.2), "omb_f0363": (-0.7, 9.0)},
    kept={"omb_f0361": [(-2.6, 0.8, 2.4, 6.4)]},
    # What they who live there have by the wall. Nobody walks so near to it.
    stands=[
        ("omb_f0362", -1.35, 0.20, 0, "bench"), ("omb_f0362", -2.55, 0.42, 0, "tub"), ("omb_f0362", -3.30, 0.34, 0, "small tub"), ("omb_f0362", 3.30, 0.30, 0, "wood"),
        ("omb_f0363", -2.55, 0.42, 0, "cask"), ("omb_f0363", -1.83, 0.40, 0, "cask"), ("omb_f0363", -1.22, 0.32, 0, "small tub"),
    ],
)

# Maren's Slip from the Reed Postern up to the Alder Moorings, the way of the wharf hands and of the dead. Averil
# Skell smokes eels, Gile Tarn is a tanner with a bad hip, and Warin Underbridge carts for others and wants a cart
# of his own. The two houses at the turn are shops for the boatmen.
SLIP = Street(
    "reed_route", (-291.0, -344.0),
    {"omb_f0128": 2, "omb_f0129": 2, "omb_f0167": 3, "omb_f0130": 0, "omb_f0369": 2},
    width=6.9, dice=(8760, 81000, 82000, 8790, 8820),
    last=(0.75, 0.95), first=(0.6, 0.8), step=(0.26, 0.4), most=1.25, brow=(0.16, 0.26), brow_most=1.5, halves=(0.2, 0.34), loft=(0.75, 0.95),
    arm=3.0, rise=lambda h: (1.45, 1.55) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.15), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.2, 2.1), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.5, lean=True, stretch=60.0, far=90.0, boarded=0.16, limes=(0.22, 0.24, 0.24, 0.12, 0.18), homes=0.4,
    smoked={"omb_f0128": 0}, tanned={"omb_f0369": 1}, poled={"omb_f0129"},
    arms={"omb_f0167": (0.0, "wheel"), "omb_f0129": (0.0, "coils"), "omb_f0130": (-0.25, "basket")},
    shops={"omb_f0130"},
    # The poles hang there.
    kept={"omb_f0129": [(-4.0, 4.0, 2.66, 3.0)]},
    taken={"omb_f0128": (-9.0, 9.0), "omb_f0167": (-9.0, 9.0), "omb_f0369": (-9.0, 9.0), "omb_f0130": (-2.8, 1.2)},
    stands=[
        # Everybody goes close by her wall, so there is nothing on the ground.
        ("omb_f0128", -0.35, 0.0, 0, "eels"), ("omb_f0128", -4.35, 0.0, 0, "eels"), ("omb_f0128", 4.25, 0.0, 0, "eels"),
        ("omb_f0167", -2.50, 0.0, 0, "cart bed"), ("omb_f0167", -1.15, 0.17, 0, "wheel"),
        ("omb_f0369", 4.85, 0.22, 0, "bench"), ("omb_f0369", -5.85, 0.40, 0, "cask"), ("omb_f0369", -4.15, 0.0, 0, "hide"), ("omb_f0369", 0.95, 0.0, 0, "hide"),
    ],
)

# Along the north side of the Gradine. These are the finest of the houses with fronts:
# licensed lodgings for pilgrims and those who sell to them, dark oak with knobs, spires and banners. The row on
# the far side lies three metres under the Gradine, so that one looks into its storeys over the rail.
_ROW = {f"omb_f0{n}": 0 for n in (418, 419, 424, 425, 426, 427, 428, 429, 430)}
_NEAR = {f"omb_f0{n}": 2 for n in (416, 417, 420, 421, 422, 423)}
_FINE = dict(
    dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, boarded=0.0, washed=True,
    brow=(0.16, 0.26), carts=(1.2, 2.2), rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.0),
)
CHAPTER = Street(
    "fabric_south_cross", (50.0, 150.0), _ROW | _NEAR | {"omb_f0424/3": 3},
    width=7.0, dice=(10760, 101000, 102000, 10790, 10820),
    last=(0.8, 1.05), first=(0.62, 0.85), step=(0.22, 0.36), most=1.25, brow_most=1.45, halves=(0.2, 0.32),
    arm=2.9, sail=(0.6, 0.8), board=(0.8, 0.95), stretch=92.0, far=95.0, homes=0.4, few=0.5, carved=1, **_FINE,
    high={"omb_f0424", "omb_f0429"},
    bays={"omb_f0424", "omb_f0426", "omb_f0430", "omb_f0421", "omb_f0417"},
    spires={"omb_f0424", "omb_f0426", "omb_f0430"},
    pents={"omb_f0427"},
    # A bencher who sold food at the Wickmarket, a chandler, one who sells fish, and one who carries hides. She
    # who has the licensed beds sits on the Bench as well. A stone hangs where a worker of the quarry lives.
    trades={"omb_f0418": "bench", "omb_f0420": "candles", "omb_f0428": "fish", "omb_f0430": "hides", "omb_f0427": "badges", "omb_f0426": "bench"},
    slates={"omb_f0426": -1.55}, beside={"omb_f0417": [(1,), (3,)], "omb_f0418": [(1,), (3,)]},
    arms={"omb_f0429": (0.0, "stone"), "omb_f0417": (0.25, "bale")},
    signs={
        "omb_f0419": [(0.3, -1.0, (1, 0))], "omb_f0424": [(-0.32, -1.6, (0, 2))], "omb_f0425": [(0.3, -1.0, (2, 0))], "omb_f0426": [(0.34, -1.0, (2, 3))],
    },
    # Two here and two on the side of the square, and no more. The great banners of the old picture hang from poles
    # of their own along the stair.
    flags={"omb_f0425": [(-0.36, "red")], "omb_f0428": [(-0.42, "white")]},
    kept={
        # The gallery over the street, and where the washing is made fast.
        "omb_f0416": [(-1.53, 1.57, 3.9, 7.2)], "omb_f0419": [(-4.13, -1.03, 4.4, 7.8)],
        "omb_f0421": [(-3.25, -3.01, 3.9, 4.6)], "omb_f0428": [(1.39, 1.63, 4.3, 5.8)], "omb_f0423": [(1.86, 2.1, 4.7, 5.2)], "omb_f0430": [(6.2, 6.43, 4.9, 6.1)],
    },
    # What stands by the doors, and where a wall of the terraces ends at the house.
    taken={"omb_f0422": (-2.4, 2.9), "omb_f0428": (-2.2, -1.2), "omb_f0421": (-9.0, 9.0), "omb_f0426": (-2.1, -1.0)},
)

# The sides that other houses have towards the Gradine itself.
GRADINE = Street(
    "gradine", (36.0, 125.0), {"omb_f0423": 0, "omb_f0421": 0, "omb_f0421/3": 3, "omb_f0422/1": 1, "omb_f0423/1": 1},
    # Two metres before the lower ones is the wall of the terrace, and nobody walks farther out.
    width=3.8, dice=(11760, 111000, 112000, 11790, 11820),
    last=(0.8, 1.05), first=(0.6, 0.85), step=(0.22, 0.36), most=1.3, brow_most=1.5, halves=(0.2, 0.32),
    arm=2.9, sail=(0.8, 1.0), board=(0.8, 0.95), stretch=120.0, far=110.0, homes=0.4, few=0.5, carved=2, **_FINE,
    bays={"omb_f0423", "omb_f0421/3"}, spires={"omb_f0423", "omb_f0421/3"},
    # A stair of the city goes up all along the other wall of this one.
    beside={"omb_f0422/1": [(0, 6.0)]},
    # The house of the scales has its board over the door, and one more towards the square.
    trades={"omb_f0421": "badges"}, kept={"omb_f0421/3": [(-0.1, 0.1, 2.4, 3.42)]},
    signs={"omb_f0421": [(0.32, -1.4, (1, 3))]},
    flags={"omb_f0421": [(-0.40, "gold")], "omb_f0423": [(0.36, "blue")]},
    taken={"omb_f0423": (-9.0, 9.0), "omb_f0423/1": (-9.0, 9.0), "omb_f0421/3": (-2.2, -1.2)},
)

# The great stair, where every pilgrim comes up from the Wickmarket: the house at its foot, those that stand by
# the steps, and what they show the Gradine over the walls of the terrace. Nobody lives in them. They are
# workshops, and the one at the foot is a shop that sells candles to those who go up.
STAIR = Street(
    "great_stair", (0.0, 176.0), {"omb_f0059": 2, "omb_i0499": 2, "omb_f0059/1": 1, "omb_i0499/1": 1, "omb_f0060/1": 1, "omb_f0060": 0, "omb_f0416": 3, "omb_f0059/3": 3},
    # The steps rise nine metres past these walls, close by the one on the right.
    width=3.8, high={"omb_i0499", "omb_i0499/1", "omb_f0060"}, dice=(13760, 131000, 132000, 13790, 13820),
    last=(0.62, 0.8), first=(0.62, 0.72), step=(0.18, 0.3), most=1.15, brow_most=1.4, halves=(0.2, 0.3),
    # No cart comes here, so nothing has to hang higher than a head.
    arm=2.9, load=2.7, sail=(0.8, 1.0), board=(0.8, 0.95), stretch=120.0, far=76.0, homes=0.4, few=0.5, carved=2, **_FINE,
    bays={"omb_f0059", "omb_f0059/1", "omb_f0060/1", "omb_f0416", "omb_f0059/3"}, spires={"omb_f0059"},
    trades={"omb_f0059": "candles"}, signs={"omb_f0059": [(0.32, -1.4, (0, 2))]},
    # The city hangs a board over the door of this one.
    kept={"omb_f0416": [(-0.1, 0.1, 2.4, 3.42)]},
    # From the head of the stair one looks up at the rose, so no banner hangs here.
    taken={"omb_f0060": (-9.0, 9.0), "omb_f0060/1": (-9.0, 9.0), "omb_i0499": (-9.0, 9.0), "omb_i0499/1": (-9.0, 9.0), "omb_f0059/1": (-9.0, 9.0), "omb_f0059": (1.2, 2.0), "omb_f0416": (-3.35, -1.85)},
)

# The other end of the Cut, at the Chain Bridge, where one comes in from the Outer wards. Four who work with cloth
# live here, each in a house of their own: Osanne Pike weaves, and Rohese Brant, Havise Vell and Hamel Quern sew.
CHAIN = Street(
    "cut_to_chain_bridge", (-213.5, 250.0),
    {"omb_f0030": 0, "omb_f0029": 0, "omb_f0028": 0, "omb_i0326": 0, "omb_f0027": 0, "omb_f0026": 0, "omb_i0572": 3},
    bank=0.28, dice=(15760, 151000, 152000, 15790, 15820),
    first=(0.95, 1.2), last=(1.1, 1.4), step=(0.36, 0.54), most=2.1, brow_most=2.4,
    rise=lambda h: (1.1 if h.levels == 2 else 0.55, 1.7),
    dense=lambda h: False, rolls=0.7, grids=(1.6, 2.4), wares=0.5, lean=True, homes=0.6, few=0.3, stretch=120.0, far=100.0, boarded=0.10, washed=True,
    high={"omb_f0030"}, nearer=True,
    bays={"omb_f0029"},
    arms={"omb_f0030": (0.0, "bale"), "omb_f0029": (0.25, "basket"), "omb_i0326": (-0.24, "cask")},
    signs={"omb_f0029": [(-0.3, -1.0, (1, 3))], "omb_f0028": [(0.3, 0.9, (0, 1))]},
    woven={"omb_f0027": 0.12}, shops={"omb_f0027"},
    aired={"omb_f0026": (0.36, "shirts"), "omb_f0028": (-0.02, "blanket"), "omb_i0572": (-0.36, "hose")},
    beside={"omb_i0572": [(0,), (2,)], "omb_f0028": [(1,), (3,)]},
    # Boxes, a cask and firewood stand there.
    taken={"omb_i0326": (1.8, 2.8), "omb_i0572": (-2.2, 3.05), "omb_f0026": (1.7, 2.9)},
    # As the seventh in the row what plaster it had was mostly the dirty foot of it, and had not the colour of the house.
    # With these dice its storey is of boards.
    numbers={"omb_i0572": 44},
)

# The end of the Cut by the Old Sluice, from the square before Maren's Green, where the river trade comes in. Four taverns, stores for the boatmen, Gude who sells herbs, Sibbe Skell who threads eels on split reeds for her
# mother, and a labourer. Between the first three houses and the others is the Green.
_SLUICE_EAST = {f"omb_f00{n}": 0 for n in range(49, 57)}
_SLUICE_WEST = {f"omb_f00{n}": 2 for n in range(20, 26)}
SLUICE = Street(
    "cut_to_old_sluice", (-213.5, -300.0), _SLUICE_EAST | _SLUICE_WEST,
    bank=0.28, dice=(14760, 141000, 142000, 14790, 14820),
    first=(1.0, 1.25), last=(1.15, 1.45), step=(0.4, 0.6), most=2.3, brow_most=2.6, loft=(0.75, 1.05),
    rise=lambda h: (0.9, 1.05) if h.levels == 1 else (1.2 if h.levels == 2 else 0.6, 2.2 if h.id in _SLUICE_WEST else 1.7),
    dense=lambda h: False, rolls=0.7, grids=(1.6, 2.4), wares=0.5, lean=True, homes=0.6, few=0.3, stretch=90.0, far=95.0, boarded=0.14, washed=True,
    high={"omb_f0055"},
    bays={"omb_f0050", "omb_f0054", "omb_f0021"},
    pents={"omb_f0052"},
    arms={
        "omb_f0049": (0.24, "basket"), "omb_f0052": (0.0, "coils"), "omb_f0055": (0.24, "cask"), "omb_f0056": (-0.25, "bale"),
        "omb_f0025": (0.0, "cask"), "omb_f0022": (0.0, "cask"),
    },
    signs={
        "omb_f0050": [(-0.28, -1.0, (1, 0))], "omb_f0054": [(0.28, 0.9, (1, 1))], "omb_f0021": [(0.0, -1.1, (1, 0))], "omb_f0056": [(0.3, 0.9, (1, 3))],
    },
    trades={"omb_f0051": "simples", "omb_f0053": "reeds"}, dried={"omb_f0051"},
    # The ends of the two rows, that one sees from the Green.
    beside={"omb_f0050": [(1,)], "omb_f0021": [(3,)]},
    # A box and firewood by the door of the labourer, and there and before Sibbe's the city has a block of stone with
    # a grating (`CUT_FURNITURE` in `src/city/mod.rs`).
    taken={"omb_f0023": (-2.5, 3.75), "omb_f0053": (-3.2, -1.9)},
)

# The upper end of Fabric Way, before the cathedral: those who build it live here, and those who light it. The
# way in from the Stone Gate at its lower end is not ours.
_BUILDERS = {f"omb_f00{n}": 0 for n in range(75, 82)}
_OPPOSITE = {f"omb_f00{n}": 2 for n in (72, 73, 74)}
MASONS = Street(
    "fabric_way_upper", (120.0, 69.0), _BUILDERS | _OPPOSITE,
    width=10.4, dice=(12760, 121000, 122000, 12790, 12820),
    last=(0.95, 1.2), first=(0.75, 1.0), step=(0.28, 0.44), most=1.6, brow=(0.2, 0.32), brow_most=1.85, halves=(0.25, 0.4),
    arm=3.8, rise=lambda h: (1.0 if h.levels == 2 else 0.5, 1.3), sail=(0.9, 1.2), board=(0.95, 1.1),
    carts=(1.9, 3.1), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.45, lean=True, stretch=92.0, far=95.0, boarded=0.08, washed=True, homes=0.5, few=0.5,
    high={"omb_f0075", "omb_f0081"},
    bays={"omb_f0076", "omb_f0079", "omb_f0074"},
    pents={"omb_f0077"},
    # Two stonecutters, a mason, a worker of wax and one who tends a furnace. Stones hang over the way to them.
    trades={"omb_f0073": "moulds", "omb_f0074": "chisels", "omb_f0080": "plumbs", "omb_f0079": "cakes", "omb_f0081": "irons"},
    arms={"omb_f0074": (0.25, "stone"), "omb_f0078": (0.0, "bale"), "omb_f0075": (-0.2, "cask"), "omb_f0080": (0.28, "stone")},
    signs={"omb_f0072": [(0.28, -1.0, (1, 2))], "omb_f0076": [(-0.3, 0.9, (1, 3))]},
    taken={"omb_f0075": (1.4, 2.4), "omb_f0077": (1.5, 2.5)},
)

# From the Wool Gate to the gate of wax at the Wickmarket. Here the pack trains are counted before they go on, and
# it is the first that a traveller sees of the city. The road is wide, so nothing goes over it, and the houses
# stand at an angle to one another. What comes from who lives there is in `YARDS` and `approach.py`.
WOOL = Street(
    "west_approach", (-20.0, 306.0), {"omb_i0245": 2, "omb_f0336": 3, "omb_f0057": 3, "omb_f0058": 3},
    width=20.0, dice=(10760, 101000, 102000, 10790, 10820),
    last=(1.0, 1.25), first=(0.8, 1.05), step=(0.32, 0.48), most=1.75, brow=(0.22, 0.34), brow_most=2.0, halves=(0.3, 0.45),
    arm=4.0, rise=lambda h: (1.0 if h.levels == 2 else 0.5, 1.35), sail=(0.95, 1.25), board=(0.95, 1.1),
    carts=(2.0, 3.2), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=80.0, far=95.0, boarded=0.08, limes=(0.30, 0.26, 0.14, 0.24, 0.06), homes=0.25,
    bays={"omb_f0057"}, oriels={"omb_f0057": (2.05, 1.0)}, numbers={"omb_f0057": 4, "omb_f0058": 5},
    arms={"omb_i0245": (0.0, "bale"), "omb_f0058": (0.0, "cask")},
    # Firewood lies by the door of the miller.
    taken={"omb_f0336": (1.5, 3.0)},
)

# What only those who live there would have, before four houses of the same road: the gallery of the inn, the eaves
# of the woman who dips candles, a wing of the mill, and the fleeces that are counted. The game sets this before
# houses that it builds as ever, so none of it is a front.
YARDS = Street(
    "wool_yards", (-20.0, 306.0), {"omb_i0245": 2, "omb_f0336": 3, "omb_f0230": 3, "omb_f0231": 2},
    width=20.0, dice=(10760, 101000, 102000, 10790, 10820), carts=(2.0, 3.2), lean=True, stretch=80.0, far=95.0,
    own={"omb_f0230": "inn", "omb_f0231": "dipper", "omb_f0336": "miller", "omb_i0245": "packs"},
)

# From the Stone Gate down to Coswald's Yard, the first of Fabric Way, ten metres and a half from wall to wall. Stone,
# lime and long timber come in here on heavy carts, so nothing hangs low over the middle. A mistress of lenses,
# a porter and one of the ward's two benchers live on the left as one comes in, and an old errand child and her
# daughter on the right. Nobody lives in the three workshops below them. The master of the masons does right
# behind, so they have what masons use.
# (Names of their own: what `rise` of the Cut looks up is looked up when it is called.)
_GATE_WEST = {f"omb_f{n:04}": 2 for n in range(61, 66)}
_GATE_EAST = {f"omb_f{n:04}": 0 for n in range(66, 72)}
PORT = Street(
    "fabric_way", (302.0, 98.4), _GATE_WEST | _GATE_EAST,
    width=10.4, dice=(10760, 101000, 102000, 10790, 10820),
    last=(0.95, 1.2), first=(0.75, 1.0), step=(0.28, 0.45), most=1.6, brow=(0.2, 0.32), brow_most=1.9, halves=(0.25, 0.42),
    arm=3.6, rise=lambda h: (1.5, 1.55) if h.levels == 1 else (1.0 if h.levels == 2 else 0.5, 1.3), sail=(0.75, 1.0), board=(0.95, 1.1),
    carts=(2.0, 3.1), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.35, lean=True, stretch=60.0, far=90.0, boarded=0.14, limes=(0.32, 0.26, 0.16, 0.22, 0.04), homes=0.5, few=0.6,
    past=0.35, glazed={"omb_f0061"}, ruined={"omb_f0064": 0}, vacant={"omb_f0067": -0.31}, lines=[("omb_f0066", "omb_f0068")],
    moulds={"omb_f0070": -2.45, "omb_f0071": 2.75},
    high={"omb_f0062", "omb_f0071"},
    arms={"omb_f0062": (0.0, "planks"), "omb_f0065": (0.0, "basket"), "omb_f0071": (0.0, "stone")},
    trades={"omb_f0061": "lenses", "omb_f0063": "packs", "omb_f0068": "baskets", "omb_f0069": "tools"},
    signs={"omb_f0069": [(-0.3, 1.0, (1, 2))]},
    shores=[("omb_f0063", "omb_f0069", (298.4, 98.4), 6.35, 10048)],
    # All of it on the side where nobody walks along the walls: a bench, and what the workshops have put out. Before
    # `omb_f0070` the men beside the horse of the Lantern Road come within half a metre of the wall.
    stands=[
        ("omb_f0066", 2.45, 0.22, 0, "bench"), ("omb_f0069", 3.25, 0.42, 3, "crates"), ("omb_f0070", 3.95, 0.20, 0, "blocks"), ("omb_f0071", 2.35, 0.30, 0, "small tub"),
        ("omb_f0071", 3.45, 0.42, 0, "wood"),
    ],
    # A chest, sacks and crates stand by these walls. The shores stand along the whole of Crake's, and nobody
    # opens anything at the house of the woman in the Stone House. The porters have nothing to sell.
    taken={"omb_f0061": (1.2, 2.5), "omb_f0065": (-2.3, 2.8), "omb_f0064": (-9.0, 9.0), "omb_f0067": (-9.0, 9.0), "omb_f0063": (-9.0, 9.0), "omb_f0070": (-3.9, -0.9), "omb_f0071": (1.2, 3.9)},
)

# The last stretch towards the Bellstand, from the arc in the north east: four houses round a narrow place, and two where
# one turns and has the tower before one. They stand at all angles, and each front knows only its own wall. In `omb_i0350`
# the edicts are copied before Jos Brant cries them. Ewart Bram, who makes locks, lodges with others in `omb_i0186`, and Sibbe
# Dask keeps doves and sells fowl in `omb_i0321`. Before the wall of `omb_f0094` stands the corner of another house.
TURN = Street(
    "bell_approach", (107.0, -137.0),
    {"omb_i0350": 3, "omb_i0047": 3, "omb_i0002": 0, "omb_i0186": 1, "omb_i0321": 3, "omb_i0020": 2},
    width=8.0, dice=(12760, 121000, 122000, 12790, 12820), walk=[(144, -105), (130, -113), (110, -128), (90, -142), (80, -147), (49, -143)], past=0.28,
    last=(0.66, 0.80), first=(0.65, 0.85), step=(0.26, 0.42), most=1.45, brow=(0.16, 0.28), brow_most=1.5, halves=(0.2, 0.34),
    arm=3.2, rise=lambda h: (1.45, 1.55) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.2), sail=(0.7, 0.9), board=(0.85, 1.0),
    carts=(1.4, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=90.0, boarded=0.10, limes=(0.30, 0.26, 0.16, 0.24, 0.04), homes=0.4, few=0.6,
    drying={"omb_i0350"}, posted={"omb_i0350": (-1.6, 3.2)}, doves={"omb_i0321": 1}, airy={"omb_i0186": (3, "linen")},
    high={"omb_i0047"}, hatches={"omb_i0047"}, shops={"omb_i0002"},
    arms={"omb_i0047": (0.0, "bale")},
    trades={"omb_i0186": "keys", "omb_i0321": "fowl"},
    taken={"omb_i0350": (-9.0, 9.0), "omb_i0186": (-9.0, 9.0), "omb_i0321": (-9.0, 9.0)},
)

# Behind the three workshops within the Stone Gate, with houses on hardly more than one side: the backs of the workshops are
# on the other, and past them one sees the crane of Coswald's Yard. Hamel Stott, warden of the masons, lives in `omb_f0372`,
# and the long low house before it is his shed for lime, where his daughter keeps the tallies. Segwin Thorn, nine years old,
# lives in `omb_f0370`. Both have their eaves so low over the street that no front has room there: they are in `SHED`, and the
# city builds them as ever. Nobody lives in the others. `omb_f0375` and `omb_f0376` belong to the way to Ilvane.
WARDEN = Street(
    "north_cross_2", (279.5, 61.8),
    {"omb_i0564": 2, "omb_f0372": 0, "omb_f0373": 0, "omb_f0374": 0},
    width=7.5, dice=(14760, 141000, 142000, 14790, 14820), past=0.30, washed=True,
    last=(0.80, 1.0), first=(0.65, 0.85), step=(0.26, 0.42), most=1.45, brow=(0.16, 0.28), brow_most=1.6, halves=(0.2, 0.34),
    arm=3.4, rise=lambda h: (1.45, 1.55) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.2), sail=(0.7, 0.9), board=(0.85, 1.0),
    carts=(1.4, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=90.0, boarded=0.10, limes=(0.30, 0.26, 0.16, 0.24, 0.04), homes=0.4, few=0.6,
    plumbed={"omb_f0372"}, corbelled={"omb_f0372": (-4.6, -3.0, -1.02, 1.02, 3.0, 4.6)},
    shops={"omb_f0373"}, arms={"omb_i0564": (0.0, "planks")},
    trades={"omb_f0373": "chisels", "omb_f0374": "ropes"},
    taken={"omb_f0372": (-9.0, 9.0), "omb_f0374": (-9.0, 3.7)},
)
SHED = Street(
    "north_cross_yards", (295.0, 58.0), {"omb_f0370": 0, "omb_f0371": 0},
    width=7.5, dice=(15760, 151000, 152000, 15790, 15820), carts=(1.4, 2.4), lean=True, stretch=60.0, far=90.0,
    own={"omb_f0370": "drawn", "omb_f0371": "shed"},
)

# Where the Cut comes to Maren's Green, across from the smokehouses: two houses with their backs to Tanners' Slip, and
# the home of a bencher of the Reed Ward, behind them. They stand at an angle to one another, as within the Wool Gate.
# The store of the smokehouses is beside them. Its gable over the Cut is in `SLUICE`, and the rest in `STORES`.
REEDS = Street(
    "cut_by_the_green", (-240.0, -212.0), {"omb_f0165": 2, "omb_f0166": 2, "omb_i0389": 3},
    width=20.0, dice=(11760, 111000, 112000, 11790, 11820),
    last=(1.0, 1.25), first=(0.8, 1.05), step=(0.32, 0.48), most=1.75, brow=(0.22, 0.34), brow_most=2.0, halves=(0.3, 0.45),
    arm=4.0, rise=lambda h: (0.5, 1.4), sail=(0.95, 1.25), board=(0.95, 1.1),
    carts=(2.0, 3.2), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=80.0, far=95.0, boarded=0.2, limes=(0.34, 0.30, 0.08, 0.24, 0.04), homes=0.0, washed=True,
    walk=[(-213.5, -120), (-213.5, -262)],
    # Hides dry over the yards of the tanners, and what they live by is behind this house.
    tanned={"omb_f0165": 0}, arms={"omb_f0166": (0.0, "bale")},
    bays={"omb_i0389"}, trades={"omb_i0389": "bench"},
    # Three poles of the dead of her family hang over her door (`src/city/reed_poles.rs`).
    kept={"omb_i0389": [(-2.75, 2.75, 2.6, 3.10)]},
    close={"omb_i0389": 2.6},
)

# And what stands and hangs there that is no front: the firewood for the smoke, along the store, with its lofts and
# the traps for the eels, and the hoops of the cooperage whose books the bencher keeps.
STORES = Street(
    "green_stores", (-240.0, -212.0), {"omb_f0020": 1, "omb_i0389": 2},
    width=20.0, dice=(11760, 111000, 112000, 11790, 11820), carts=(2.0, 3.2), lean=True, stretch=80.0, far=95.0,
    own={"omb_f0020": "store", "omb_i0389": "ledgers"},
)

# From Fabric Way to the Ilvane Chapel, between two workshops of the Wallwright Ward and past four houses that stand as
# they like. In three of them lives one who has nobody else there: a boy who runs errands, a pilgrim of two years, and
# a wick-priest with an infant.
ILVANE = Street(
    "way_to_ilvane", (190.0, 14.0), {"omb_f0376": 3, "omb_f0375": 1, "omb_i0022": 1, "omb_i0300": 3, "omb_i0001": 3},
    width=20.0, dice=(12760, 121000, 122000, 12790, 12820),
    last=(0.95, 1.15), first=(0.75, 1.0), step=(0.30, 0.46), most=1.6, brow=(0.22, 0.34), brow_most=1.85, halves=(0.28, 0.42),
    arm=3.8, rise=lambda h: (0.6, 1.4), sail=(0.85, 1.1), board=(0.9, 1.05),
    carts=(2.0, 3.2), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=95.0, boarded=0.12, limes=(0.32, 0.27, 0.13, 0.22, 0.06), homes=1.0, washed=True,
    walk=[(222, 80), (224, 42), (196, 12), (172, -8), (150, -28), (132, -50)],
    arms={"omb_f0376": (0.24, "stone"), "omb_f0375": (0.0, "planks"), "omb_i0300": (0.0, "cask")},
    trades={"omb_i0022": "kindling", "omb_i0001": "cloaks"}, bays={"omb_i0022"},
    # Nobody sells anything where the boy and the pilgrims live. There is a gate to the yard of theirs.
    taken={"omb_i0022": (-7.4, 7.4), "omb_i0001": (-5.7, 2.6), "omb_f0375": (-6.2, -1.6)},
)

# The fourth house comes within a step of the next one, so it has no front but a short gallery where there is room.
NURSERY = Street(
    "ilvane_nursery", (160.0, -14.0), {"omb_i0379": 0},
    width=20.0, dice=(12760, 121000, 122000, 12790, 12820), carts=(2.0, 3.2), lean=True, stretch=60.0, far=95.0,
    own={"omb_i0379": "nursery"},
)

# The yard behind those three houses of the lane, between them and the bonded warehouse, where all their doors are.
# The merchant has his goods in an open gallery there, and two of his casks stand by themselves under a sail. Ede
# Hobbe's husband went down the river two winters ago, and his boots and his oar are where he left them. The way
# goes close by the walls, so the rest lies flat on them.
YARD = Street(
    "bonded_yard", (-279.0, 66.0),
    {"omb_f0361": 2, "omb_f0362": 2, "omb_f0363": 2, "omb_f0451": 3},
    width=6.0, dice=(11760, 111000, 112000, 11790, 11820),
    last=(0.75, 0.95), first=(0.65, 0.85), step=(0.24, 0.36), most=1.15, brow=(0.16, 0.26), brow_most=1.4, halves=(0.16, 0.28), loft=(0.7, 0.9),
    arm=2.8, rise=lambda h: (1.3, 1.5) if h.levels == 1 else (0.5, 1.1), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.0, 1.8), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=90.0, boarded=0.22, limes=(0.24, 0.24, 0.24, 0.10, 0.18), homes=0.3, gloom=0.6,
    airy={"omb_f0361": (1, "goods")},
    # The line that goes over to the warehouse.
    kept={"omb_f0362": [(0.85, 1.09, 3.9, 4.9)]},
    taken={"omb_f0361": (-9.0, 9.0), "omb_f0362": (-9.0, 9.0), "omb_f0363": (-9.0, 9.0), "omb_f0451": (-9.0, 0.6)},
    stands=[
        ("omb_f0361", -5.97, 0.96, 0, "tuns"),
        ("omb_f0362", -1.14, 0.0, 0, "boots"), ("omb_f0362", 1.20, 0.0, 0, "oar"),
        ("omb_f0363", -1.75, 0.0, 0, "millstone"),
    ],
)

# River Cartway, from the River Gate up to the Cut. Every load from the wharves comes up here. The warden of the
# watch lives by the gate, and across from him lodge men who came for the season. Then a retired fishwife, a man
# who sells meat, and a rope-walker, and between them the stores and shops that live off the carts.
_NORTH = {f"omb_f00{n}": 0 for n in (84, 85, 86, 90, 91, 92)}
_SOUTH = {"omb_f0082": 2, "omb_f0083": 2, "omb_i0177": 2, "omb_f0087": 2, "omb_f0088": 2, "omb_f0089": 2}
CARTWAY = Street(
    "river_cartway", (-288.0, -91.0), _NORTH | _SOUTH,
    width=12.0, dice=(10760, 101000, 102000, 10790, 10820),
    last=(0.95, 1.2), first=(0.75, 1.0), step=(0.32, 0.48), most=1.7, brow=(0.22, 0.34), brow_most=2.0, halves=(0.24, 0.40),
    arm=3.9, rise=lambda h: (0.9 if h.levels == 2 else 0.5, 1.4), sail=(0.95, 1.2), board=(1.0, 1.15),
    carts=(3.2, 4.6), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=92.0, boarded=0.14, limes=(0.28, 0.24, 0.20, 0.14, 0.14), homes=0.3, gloom=0.6,
    airy={"omb_f0085": (1, "beds")}, hanked={"omb_f0087"},
    bays={"omb_f0082", "omb_f0089"}, pents={"omb_f0092"},
    # The long side of the warden's house, that one sees first from the River Gate.
    beside={"omb_f0082": [(3,)]},
    shops={"omb_f0090", "omb_f0088", "omb_f0092"},
    trades={"omb_f0082": "lamps", "omb_f0084": "hoops", "omb_f0091": "tools", "omb_f0090": "food"},
    arms={"omb_f0090": (0.25, "beef"), "omb_f0084": (0.0, "cask"), "omb_f0086": (0.0, "bale"), "omb_f0083": (0.0, "bale"), "omb_f0088": (-0.25, "basket"), "omb_f0089": (0.0, "coils")},
    signs={"omb_f0086": [(0.3, -1.0, (2, 1))], "omb_f0092": [(-0.3, 0.8, (1, 1))]},
    # The smith's board.
    kept={"omb_f0091": [(-0.1, 0.1, 2.4, 3.42)]},
    taken={
        "omb_f0082": (-9.0, 9.0), "omb_f0085": (-9.0, 9.0), "omb_i0177": (-9.0, 9.0), "omb_f0087": (-9.0, 9.0), "omb_f0090": (1.2, 9.0),
    },
    stands=[
        ("omb_f0082", -2.85, 0.0, 0, "hand rope"), ("omb_f0082", 4.15, 0.0, 0, "halberds"), ("omb_f0082", 3.0, 0.0, 0, "roll"),
        ("omb_f0085", 2.35, 0.20, 0, "bench"), ("omb_i0177", 1.35, 0.30, 0, "last apple"), ("omb_i0177", 2.35, 0.28, 0, "creels"),
        ("omb_f0090", 3.30, 0.42, 0, "block"), ("omb_f0087", -4.72, 0.46, 0, "rope wheel"),
    ],
)

# From the Cut to the Wickmarket, four metres wide, the way between the two places where most is going on. At the turn
# one comes by the store of the glaziers' guild and has the long side of the house of Ansel before one, a teacher whom all
# call Magister. By the market live a lamplighter's boy, one who sells pies and one who sells in the street. The hall
# of the guild itself and the houses by the Cut are not ours. (`westway.py`.)
_TO_CUT = {"omb_f0440": 0, "omb_f0439": 0, "omb_f0438": 0, "omb_i0559": 0, "omb_f0437": 0, "omb_f0436": 0}
_TO_MARKET = {"omb_f0349": 2, "omb_f0435": 2, "omb_f0434": 2, "omb_f0433": 2, "omb_f0432": 2, "omb_f0431": 2}
WEST = Street(
    "cinder_west_cross", (-130.0, 206.0), _TO_CUT | _TO_MARKET | {"omb_f0435/1": 1},
    width=7.4, dice=(16760, 161000, 162000, 16790, 16820),
    last=(0.75, 0.95), first=(0.62, 0.82), step=(0.24, 0.38), most=1.3, brow=(0.16, 0.26), brow_most=1.5, halves=(0.2, 0.34),
    arm=3.1, rise=lambda h: (1.45, 1.55) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.15), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.3, 2.2), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.45, lean=True, stretch=66.0, far=90.0, boarded=0.10, washed=True, homes=0.4, few=0.5, gloom=0.6,
    airy={"omb_i0559": (1, "glass")}, oiled={"omb_f0435/1"},
    bays={"omb_f0435/1", "omb_f0437"},
    arms={"omb_i0559": (0.0, "panes"), "omb_f0349": (0.0, "bale"), "omb_f0438": (0.0, "coils"), "omb_f0436": (0.25, "cask")},
    trades={"omb_f0433": "pawned", "omb_f0440": "tools", "omb_f0436": "irons"},
    signs={"omb_f0434": [(-0.3, 0.9, (1, 2))]},
    shops={"omb_f0433", "omb_f0434"},
    # Everybody goes close by the walls, so all that they have there lies flat on them, and nothing stops a body.
    # The covered way comes into the wall of the teacher, and into that across from it.
    kept={"omb_f0435": [(1.74, 4.24, 4.5, 7.5)], "omb_f0437": [(-1.99, 0.51, 3.92, 6.92)], "omb_f0439": [(-0.1, 0.1, 2.4, 3.42)], "omb_f0434": [(-0.95, -0.71, 3.9, 4.6), (5.31, 5.55, 3.9, 4.6)], "omb_f0436": [(-4.79, -4.55, 3.9, 4.6), (1.47, 1.71, 3.9, 4.6)]},
    taken={
        "omb_f0435": (0.6, 4.68), "omb_f0435/1": (-9.0, 9.0), "omb_f0431": (-9.0, 9.0), "omb_f0432": (-9.0, 9.0), "omb_f0433": (1.9, 9.0), "omb_f0440": (-2.6, 2.2),
    },
    stands=[
        # The teacher has his school under the covered way, where it is dry.
        ("omb_f0435", 2.95, 0.0, 0, "letters"), ("omb_f0435", 1.75, 0.0, 0, "strap"),
        ("omb_f0433", 3.20, 0.0, 0, "pie board"), ("omb_f0432", 3.20, 0.0, 0, "lamp ladder"), ("omb_f0432", 0.60, 0.0, 0, "lamp row"),
        ("omb_f0431", -3.85, 0.0, 0, "tray"), ("omb_f0431", 2.90, 0.0, 0, "lost key"),
    ],
)

# The wall of the terrace under the Dawn Bearer, across the way from the hall of the glaziers' guild. Their masters' lights
# hang on it, and all of it is flat on the wall or over the heads of people. Only the city that climbs has it.
DAWN = Street(
    "dawn_bearer_wall", (-72.0, 209.0), {"omb_f0136": 3, "omb_i0165": 1},
    width=20.0, dice=(15760, 151000, 152000, 15790, 15820), carts=(2.0, 3.2), lean=True, stretch=30.0, far=95.0,
    # The two houses that stand over it, for the hall across the way has a longer name than a pack can hold.
    own={"omb_f0136": "guild wall", "omb_i0165": "chandlers' wall"},
)

# The houses about two open plots inside the western wall, where the way from the Stone Gate comes down (`scripts/west`). A
# bridge repairer lives here, a woman who works on scaffolds, a boy of eight, and a woman who sells food without leave
# and so has no sign out. The others are stores.
FIELD = Street(
    "west_field", (190.0, 300.0),
    {"omb_f0244": 2, "omb_f0244/1": 1, "omb_f0243": 2, "omb_f0242": 2, "omb_f0252": 2, "omb_f0252/3": 3, "omb_i0297": 0, "omb_f0251": 2, "omb_f0250": 2, "omb_i0319": 3},
    width=20.0, dice=(13760, 131000, 132000, 13790, 13820),
    last=(0.90, 1.15), first=(0.70, 0.95), step=(0.30, 0.46), most=1.55, brow=(0.22, 0.34), brow_most=1.85, halves=(0.28, 0.42),
    arm=3.8, rise=lambda h: (0.6, 1.4), sail=(0.85, 1.1), board=(0.9, 1.05),
    carts=(2.0, 3.2), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=95.0, boarded=0.14, limes=(0.30, 0.26, 0.14, 0.24, 0.06), homes=0.0, washed=True,
    walk=[(214, 254), (203, 281), (192, 304.5), (172, 311.8), (154, 318.5)],
    arms={"omb_f0252/3": (0.0, "basket"), "omb_i0297": (0.0, "bale"), "omb_f0250": (0.0, "planks")},
    trades={"omb_f0251": "tools", "omb_i0319": "ropes"},
    taken={"omb_f0243": (-2.95, -1.80)},
)

# Round the small church in the north east, where there was nothing but paving between the houses: a wall with hives, a
# roofed gate, an old tree, a shed for the wood of the poor, and two walls with a step between them that nobody has
# (`parish.py`). It is told by the walls of two houses across the way, that the city builds as ever.
PARISH = Street(
    "parish_close", (226.0, -234.0), {"omb_f0293": 0, "omb_f0290": 3},
    width=20.0, dice=(16760, 161000, 162000, 16790, 16820), carts=(2.0, 3.2), lean=True, stretch=80.0, far=110.0,
    own={"omb_f0293": "close", "omb_f0290": "strip"}, site=(200.0, 256.0, -278.0, -188.0),
    walk=[(266, -251), (257, -254), (238, -255), (214, -262), (204, -266)],
)

# Past the close to the town wall, between six houses where nobody in the cast lives: the plan has a workshop, four that trade
# and one home. The city is built for three times as many as it has, so two of the six are nailed up. The highest still
# stands on its feet because of the beam that holds it off the workshop across the way. It has one great gable, for with two
# there would be more dark ones in a row than `clerks` in `window_candles.rs` can light.
WALLSIDE = Street(
    "east_wall_road", (240.5, -277.0), {"omb_f0290": 2, "omb_f0291": 2, "omb_f0292": 2, "omb_f0293": 0, "omb_f0294": 0, "omb_f0295": 0},
    width=7.8, dice=(17760, 171000, 172000, 17790, 17820),
    last=(0.75, 1.0), first=(0.6, 0.85), step=(0.22, 0.36), most=1.35, brow=(0.15, 0.24), brow_most=1.55, halves=(0.2, 0.32), loft=(0.7, 0.95),
    arm=3.1, rise=lambda h: (1.2, 1.3) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.1), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.4, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=80.0, far=92.0, boarded=0.16, limes=(0.24, 0.26, 0.18, 0.18, 0.14), homes=0.5, few=0.6, washed=True,
    vacant={"omb_f0291": 0.0, "omb_f0294": 0.0},
    pents={"omb_f0290", "omb_f0293"},
    arms={"omb_f0295": (0.25, "cask"), "omb_f0290": (0.0, "basket")},
    whole={"omb_f0294"},
    # The usher of the court begins the day at the end of this street, so its papers hang on the empty house. The usher has a
    # blanket to dry as well.
    posted={"omb_f0294": (-4.15, -1.55)},
    wash={"omb_f0295": (0, 1)}, blankets={"omb_f0295"},
    # What the city has set down by the door. And nothing is for sale where nobody is.
    taken={"omb_f0295": (-2.3, 2.3), "omb_f0291": (-9.0, 9.0), "omb_f0294": (-9.0, 9.0)},
    shores=[("omb_f0290", "omb_f0294", (240.0, -270.0), 5.85, 17048)],
)


def wall_foot(name, middle, house, edge, site, walk):
    """A length of the ground along the foot of the city wall (`wallfoot.py`). It is told by a wall of a house across the lane, that the city
    builds as ever: `edge` is the number of that wall. `site` is where its ground is measured, from and to along X and along Z, `middle`
    is its middle on the map, and one walks along `walk` in the pictures. The piece with the same name builds it. No part of it is farther than 45
    metres from `middle`, and the simple form takes over so far from there as `far` says."""
    return Street(
        name, middle, {house: edge}, width=20.0, dice=(17760, 171000, 172000, 17790, 17820), carts=(2.0, 3.2), lean=True, stretch=80.0, far=95.0,
        own={house: name}, site=site, walk=walk,
    )


# All the parts side by side, which is not in the game.
PROOF = wall_foot("wall_proof", (-81.0, -455.0), "omb_i0519", 1, (-138.0, -28.0, -470.0, -432.0), [(-30, -447), (-133, -444.5)])

# The places in the north and the east (`wallfoot_north.py`).
NORTH_WALL = (
    wall_foot("wall_masons", (343.0, 165.0), "omb_f0246", 2, (328.0, 354.0, 126.0, 206.0), [(327, 215), (332.5, 150), (332.5, 110)]),
    wall_foot("wall_stone_gate", (341.0, 20.0), "omb_i0246", 3, (328.0, 354.0, -12.0, 54.0), [(332.5, 66), (332.5, -20)]),
    wall_foot("wall_wheels", (340.0, -40.0), "omb_i0037", 3, (326.0, 352.0, -58.0, -20.0), [(332, 0), (322, -100)]),
    wall_foot("wall_kiln", (337.0, -78.0), "omb_i0358", 2, (322.0, 349.0, -100.0, -56.0), [(327, -45), (318, -130)]),
    wall_foot("wall_sleeper", (328.0, -308.0), "omb_i0406", 3, (314.0, 337.0, -330.0, -284.0), [(309, -260), (305, -340)]),
    wall_foot("wall_fire", (258.0, -428.0), "omb_i0428", 2, (238.0, 278.0, -444.0, -410.0), [(290, -427), (220, -436)]),
    wall_foot("wall_moulds", (147.0, -460.0), "omb_i0204", 0, (128.0, 164.0, -474.0, -446.0), [(172, -442), (100, -446)]),
    wall_foot("wall_muster", (329.0, -152.0), "omb_i0566", 2, (310.0, 347.0, -204.0, -94.0), [(322, -90), (315, -154), (312, -210)]),
    wall_foot("wall_rakers", (86.0, -460.0), "omb_i0445", 1, (54.0, 118.0, -473.0, -444.0), [(125, -445), (40, -448)]),
    wall_foot("wall_bakers", (-38.0, -455.0), "omb_i0248", 1, (-62.0, -16.0, -470.0, -432.0), [(0, -448), (-80, -446)]),
    wall_foot("wall_leases", (-75.0, -455.0), "omb_i0525", 1, (-96.0, -54.0, -469.0, -432.0), [(-45, -447), (-140, -444)]),
    wall_foot("wall_low_leases", (-116.0, -455.0), "omb_i0166", 1, (-132.0, -98.0, -469.0, -440.0), [(-45, -447), (-140, -444)]),
    wall_foot("wall_river_gates", (-156.0, -455.0), "omb_i0357", 0, (-192.0, -126.0, -468.0, -440.0), [(-120, -445), (-185, -441)]),
)

# Those in the south, the west and the north-west corner (`wallfoot_south.py`).
SOUTH_WALL = (
    wall_foot("wall_reed", (-309.0, -427.0), "omb_i0303", 2, (-326.0, -285.0, -446.0, -410.0), [(-303, -443), (-309, -408)]),
    wall_foot("wall_boat", (-320.0, -327.0), "omb_f0369", 0, (-334.0, -304.0, -350.0, -304.0), [(-319, -347), (-324, -302)]),
    wall_foot("wall_bark", (-330.0, -230.5), "omb_i0007", 0, (-348.0, -304.0, -268.0, -192.0), [(-333, -262), (-336, -196)]),
    wall_foot("wall_watch", (-344.0, -153.0), "omb_f0367", 0, (-356.0, -330.0, -178.0, -130.0), [(-338, -176), (-343, -132)]),
    wall_foot("wall_river", (-341.5, -36.0), "omb_i0466", 0, (-360.0, -326.0, -60.0, -10.0), [(-336, -58), (-334, -12)]),
    wall_foot("wall_loads", (-344.0, -10.5), "omb_i0261", 0, (-360.0, -330.0, -34.0, 14.0), [(-334, -30), (-331, 12)]),
    wall_foot("wall_barrow", (-341.0, 30.0), "omb_i0520", 0, (-358.0, -322.0, 6.0, 58.0), [(-331, 8), (-342, 56)]),
    wall_foot("wall_yarn", (-341.0, 89.5), "omb_i0106", 0, (-354.0, -322.0, 62.0, 118.0), [(-337, 66), (-342, 116)]),
    wall_foot("wall_byre", (-337.0, 162.0), "omb_f0351", 0, (-350.0, -324.0, 138.0, 188.0), [(-337, 140), (-332, 186)]),
    wall_foot("wall_corner", (-326.0, 309.0), "omb_i0557", 0, (-342.0, -306.0, 284.0, 334.0), [(-324, 286), (-318, 330)]),
    wall_foot("wall_west", (-297.5, 333.0), "omb_i0298", 3, (-324.0, -262.0, 312.0, 344.0), [(-320, 330), (-270, 330)]),
    wall_foot("wall_mended", (-239.5, 333.0), "omb_i0361", 3, (-260.0, -218.0, 312.0, 344.0), [(-258, 330), (-220, 330)]),
    wall_foot("wall_alley", (-156.5, 333.0), "omb_i0429", 0, (-198.0, -114.0, 312.0, 344.0), [(-194, 331), (-116, 333)]),
    wall_foot("wall_ovens", (-79.5, 330.0), "omb_i0031", 0, (-98.0, -60.0, 312.0, 344.0), [(-96, 332), (-62, 332)]),
    wall_foot("wall_saddles", (52.5, 331.0), "omb_i0545", 2, (5.0, 100.0, 296.0, 344.0), [(8, 326), (96, 333)]),
    wall_foot("wall_shores", (166.0, 331.0), "omb_f0252", 0, (120.0, 212.0, 310.0, 344.0), [(124, 333), (210, 333)]),
    wall_foot("wall_stair", (276.0, 333.0), "omb_i0301", 0, (230.0, 328.0, 306.0, 344.0), [(232, 331), (322, 330)]),
    wall_foot("wall_slips", (327.5, 295.0), "omb_i0510", 3, (304.0, 347.0, 258.0, 336.0), [(320, 330), (319, 262)]),
    wall_foot("wall_sacks", (329.0, 244.0), "omb_i0016", 2, (302.0, 350.0, 198.0, 290.0), [(319, 288), (325, 202)]),
)


def across(name, middle, houses, dice, **more):
    """Houses across the ring street from the places by the city wall (`opposite.py`). Each file goes with one place, or
    two that one sees together, so that it can be left out and measured with it."""
    look = dict(
        width=20.0, dice=(dice, dice * 10, dice * 10 + 1000, dice + 30, dice + 60),
        last=(0.90, 1.15), first=(0.70, 0.95), step=(0.30, 0.46), most=1.55, brow=(0.22, 0.34), brow_most=1.85, halves=(0.28, 0.42),
        arm=3.8, rise=lambda h: (0.6, 1.4), sail=(0.85, 1.1), board=(0.9, 1.05), carts=(2.0, 3.2), dense=lambda h: False,
        rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=95.0, boarded=0.0, limes=(0.30, 0.26, 0.14, 0.24, 0.06), homes=0.0, washed=True,
    )
    return Street(name, middle, houses, **(look | more))


ACROSS = (
    across("across_masons", (316.0, 162.0), {"omb_f0246": 1, "omb_f0246/2": 2}, 18760, walk=[(332.5, 215.0), (332.5, 110.0)], arms={"omb_f0246/2": (0.0, "buckets")}),
    across(
        "across_kiln", (306.0, -102.0), {"omb_i0358": 2, "omb_i0358/3": 3, "omb_i0240": 2, "omb_i0240/3": 3, "omb_i0566": 2, "omb_i0566/3": 3}, 18860, walk=[(332.5, 7.0), (315.0, -154.0), (313.0, -185.0)],
        arms={"omb_i0240": (0.0, "basket")}, airy={"omb_i0240": (1, "wood"), "omb_i0240/3": (1, "wood")},
        across={"omb_i0358": ("tiled",), "omb_i0358/3": ("tiled",), "omb_i0240": ("corner",), "omb_i0240/3": ("corner",), "omb_i0566": ("coats", 0.0), "omb_i0566/3": ("corner",)},
    ),
    across("across_moulds", (119.0, -435.0), {"omb_i0015": 0, "omb_i0015/1": 1}, 18960, walk=[(200.0, -438.6), (154.0, -444.5), (60.0, -446.8)], shops={"omb_i0015/1"}, taken={"omb_i0015": (-9.0, 9.0)}, across={"omb_i0015": ("odd",), "omb_i0015/1": ("odd",)}),
    across(
        "across_river_gates", (-138.0, -430.0), {"omb_i0088": 0, "omb_i0088/1": 1, "omb_i0254": 0, "omb_i0254/1": 1}, 19060, walk=[(-60.0, -446.2), (-133.0, -444.5), (-195.0, -439.8)],
        across={"omb_i0088": ("tavern", -0.22, 1), "omb_i0088/1": ("tavern", None, -1), "omb_i0254": ("sheets", (-0.30, 1, 3.4), (0.27, 2, 2.9), (0.10, 1, 2.8), (-0.12, 2, 3.3)), "omb_i0254/1": ("sheets", (-0.34, 2, 2.2))},
    ),
    across(
        "across_loads", (-322.0, 23.0), {"omb_i0261": 0, "omb_i0261/1": 1, "omb_i0520": 1, "omb_i0520/3": 3}, 19160, walk=[(-336.0, -60.0), (-336.0, -10.0), (-306.0, 75.0)],
        arms={"omb_i0261": (0.0, "bale")}, bays={"omb_i0520"}, across={"omb_i0261": ("stuffed",), "omb_i0261/1": ("corner",), "omb_i0520": ("watch", -0.30), "omb_i0520/3": ("corner",)},
        oriels={"omb_i0520": (1.45, 1.15)},
    ),
    across(
        "across_sacks", (318.0, 265.0), {"omb_i0263": 2, "omb_i0263/3": 3, "omb_i0016": 2, "omb_i0016/1": 1}, 19260, walk=[(318.5, 301.0), (326.0, 222.0), (330.0, 180.0)],
        arms={"omb_i0016": (0.0, "sacks")}, across={"omb_i0263": ("drawings",), "omb_i0263/3": ("corner",), "omb_i0016": ("trap", -0.02), "omb_i0016/1": ("ledge",)},
    ),
    across("across_bark", (-319.0, -195.0), {"omb_i0007": 0, "omb_i0007/1": 1}, 19360, walk=[(-334.0, -240.0), (-336.0, -154.0), (-336.0, -130.0)], arms={"omb_i0007": (0.0, "bark")}, across={"omb_i0007": ("stained",), "omb_i0007/1": ("stained",)}),
)

# The streets inside the western wall (`M10C_vastra_gatorna.md`). What six of the houses have of their own is in `westside.py`.
# The street lies more than a metre over the floor of `omb_f0219`, so the eaves of that house are at arm's length and it keeps its wall.
_WICK_NORTH = {f"omb_{n}": 0 for n in ("f0218", "f0220", "f0224", "f0225", "f0226", "f0228", "f0229", "i0535")}
_WICK_SOUTH = {f"omb_{n}": 2 for n in ("i0323", "f0221", "f0222", "i0459", "f0223", "i0562", "f0227")}
_NARROW = dict(
    width=8.0, last=(0.75, 1.0), first=(0.6, 0.85), step=(0.22, 0.36), most=1.35, brow=(0.15, 0.24), brow_most=1.55, halves=(0.2, 0.32), loft=(0.7, 0.95),
    arm=3.1, rise=lambda h: (1.2, 1.3) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.1), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.3, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, far=92.0, boarded=0.12, limes=(0.30, 0.26, 0.14, 0.24, 0.06), homes=0.3, few=0.6, washed=True,
)
WICK = Street(
    "wick_north", (84.0, 258.0), _WICK_NORTH | {"omb_i0448": 3, "omb_i0553": 2, "omb_i0553/1": 1} | _WICK_SOUTH, **_NARROW, dice=(19460, 201000, 202000, 19490, 19520), stretch=70.0,
    walk=[(-14.0, 272.0), (45.0, 278.0), (100.0, 266.0), (140.0, 246.0), (175.0, 214.0)],
    airy={"omb_f0222": (2, "wicks")}, across={"omb_f0220": ("oven",), "omb_f0222": ("wicks",), "omb_f0228": ("chamber", -0.27)},
    bays={"omb_f0226"}, pents={"omb_f0221"},
    arms={"omb_f0227": (0.0, "bale"), "omb_f0229": (0.0, "basket"), "omb_i0459": (0.0, "cask")},
    trades={"omb_f0220": "bench"},
    signs={"omb_f0218": [(0.0, 0.9, (1, 0))]},
    shops={"omb_f0223"},
    # What the city has set down by the doors.
    taken={"omb_f0228": (-2.2, 3.15), "omb_i0553": (1.2, 2.9), "omb_i0562": (-2.6, -1.2)},
)
RESERVE = Street(
    "west_residential_1", (106.0, 290.0), {"omb_i0467": 0, "omb_f0235": 3, "omb_f0233": 3, "omb_f0224/3": 3, "omb_i0459/3": 3, "omb_f0222/1": 1}, **_NARROW, dice=(19560, 211000, 212000, 19590, 19620), stretch=80.0,
    walk=[(101.5, 336.0), (103.5, 281.0), (100.0, 258.0)],
    airy={"omb_f0222/1": (2, "wicks")}, across={"omb_f0222/1": ("wicks",), "omb_i0467": ("horn", 1)},
    arms={"omb_f0235": (0.0, "cauldron"), "omb_f0224/3": (0.24, "parcel")},
    trades={"omb_f0224/3": "bench"},
    shops={"omb_i0467", "omb_f0233"},
    taken={"omb_f0235": (-2.3, 2.7), "omb_f0233": (-2.5, -1.2), "omb_f0224/3": (-2.8, 2.9), "omb_i0459/3": (-2.35, -1.2), "omb_f0222/1": (-2.6, 3.1)},
)
LOFTS = Street(
    "west_residential_2", (181.0, 262.0), {"omb_f0241": 1, "omb_f0241/2": 2}, **_NARROW, dice=(19666, 221000, 222000, 19690, 19720), stretch=60.0,
    walk=[(192.5, 329.0), (188.0, 285.0), (193.0, 258.0)], arms={"omb_f0241": (0.22, "bale")}, shops={"omb_f0241"}, taken={"omb_f0241": (-2.8, 2.4)},
)


def back(name, middle, houses, dice, **more):
    """The narrow back streets in the south and the west of the city (`backlanes.py`), seven and a half metres from wall to wall. All that they have
    hangs over the street or lies flat on the wall, so nobody has to go round anything."""
    look = dict(
        width=7.4, dice=(dice, dice * 10, dice * 10 + 1000, dice + 30, dice + 60),
        last=(0.72, 0.95), first=(0.60, 0.82), step=(0.24, 0.38), most=1.3, brow=(0.16, 0.26), brow_most=1.5, halves=(0.2, 0.34), loft=(0.7, 0.92),
        arm=3.1, rise=lambda h: (1.4, 1.5) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.15), sail=(0.7, 0.9), board=(0.8, 0.95), carts=(1.3, 2.2), dense=lambda h: False,
        rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=60.0, far=90.0, boarded=0.12, limes=(0.28, 0.26, 0.16, 0.20, 0.10), homes=0.3, few=0.6, gloom=0.6, washed=True,
    )
    return Street(name, middle, houses, **(look | more))


BACK = (
    # From the wall by the tanners to the houses of the Bellstand, across the Cut and Tanners' Slip. A guide who walks pilgrims to the Old Sluice, a
    # fuller, and three taverns, for this is where those who work on the Cut go in the evening.
    back(
        "reed_cross", (-230.0, -182.0), {"omb_f0452": 0, "omb_f0453": 0, "omb_f0454": 0, "omb_f0455": 2, "omb_f0456": 2}, 20760, homes=0.0,
        kept={"omb_f0453": [(-4.6, 4.6, 4.1, 6.4)], "omb_f0454": [(-1.75, 1.75, 4.0, 6.4)], "omb_f0455": [(1.6, 4.4, 6.9, 9.6)]},
        across={"omb_f0453": ("arches",), "omb_f0454": ("tun", 0.0), "omb_f0455": ("steps", 0.22), "omb_f0456": ("mugs",)},
        taken={"omb_f0456": (-9.0, -0.9)}, signs={"omb_f0456": [(-0.27, 0.9, (0, 2))]},
    ),
    # Along the inside of the wall in the west: a crier, a gravedigger and a wheelwright's apprentice between two stores.
    back(
        "river_east_lane", (-316.0, -146.0), {"omb_i0380": 0, "omb_f0365": 0, "omb_f0366": 0, "omb_f0367": 0, "omb_f0368": 0, "omb_f0364": 2}, 21760,
        # The beam of the city's own hoist, and the sign of the shop.
        kept={"omb_f0366": [(-1.25, 1.25, 4.2, 6.6)], "omb_f0364": [(-1.5, 1.5, 4.0, 9.6)], "omb_i0380": [(-1.32, -0.12, 6.9, 8.4)], "omb_f0365": [(-0.1, 0.1, 2.4, 3.42)]},
        taken={"omb_i0380": (1.85, 3.15), "omb_f0367": (-2.8, -1.55)},
        across={"omb_f0366": ("rims", 0.0), "omb_f0367": ("pulpit", 0.0), "omb_f0364": ("bier", 0.0), "omb_f0368": ("gallery", 2, True)},
        arms={"omb_f0365": (-0.25, "coils")}, pents={"omb_i0380"}, bays={"omb_f0365"}, airy={"omb_f0368": (2, "linen")},
    ),
    # The narrowest of them, from Maren's Slip to the Cut, past the back of the Hungry Ox. No cart comes here.
    back(
        "eelback", (-265.0, -345.0), {"omb_f0168": 2, "omb_f0169": 2, "omb_f0170": 0, "omb_f0171": 0}, 22760, width=4.4,
        last=(0.62, 0.78), first=(0.52, 0.68), step=(0.14, 0.24), most=0.98, brow=(0.08, 0.14), brow_most=1.1, halves=(0.12, 0.2), loft=(0.6, 0.75), arm=2.0, carts=(0.9, 1.4), over=(4.0, 3.8),
        kept={"omb_f0171": [(1.75, 2.5, 3.9, 6.1)]},
        across={"omb_f0169": ("both", ("pots", 0.36), ("ribs", (0.81, 5.0, 0.5), (-1.14, 5.05, 0.5))), "omb_f0168": ("ribs", (0.95, 4.9, 0.55))}, homes=0.0,
    ),
    # The row across from the church of the River Ward: a butcher, an old furnace hand and a boatwoman, and a store.
    back(
        "cut_south_mid", (-262.0, -12.0), {"omb_f0442": 3, "omb_i0368": 0, "omb_i0276": 0, "omb_i0476": 0, "omb_i0181": 0}, 23760, width=20.0,
        last=(0.90, 1.15), first=(0.70, 0.95), step=(0.30, 0.46), most=1.55, brow=(0.22, 0.34), brow_most=1.85, halves=(0.28, 0.42), arm=3.6, carts=(2.0, 3.2),
        # The stair of the city goes up along the last of them to a door in the second storey, so the front begins over that.
        kept={"omb_i0476": [(-2.9, -1.2, 2.2, 3.62)], "omb_i0181": [(0.5, 2.75, 2.9, 5.5)]}, high={"omb_i0181"},
        taken={"omb_i0476": (-9.0, -1.0), "omb_i0276": (-9.0, 9.0), "omb_i0181": (-9.0, 9.0)},
        # These dice leave the plaster by that door whole.
        numbers={"omb_i0181": 35},
        # The two stand askew, and their roofs would meet.
        tight={"omb_i0276": (0.42, 0.32), "omb_i0476": (0.32, 0.42)},
        across={"omb_i0276": ("horns",), "omb_i0476": ("henhouse", -5.05, -2.30), "omb_i0181": ("gallery", 2, True)},
        arms={"omb_i0368": (0.0, "bale")}, airy={"omb_i0181": (2, "linen")},
    ),
    # Down from the Tallage over the Cut to the River Ward. One who makes balances, and two with a bird of clay in the pocket.
    back(
        "river_ward_cross", (-190.0, -5.0), {"omb_i0158": 2, "omb_f0442": 2, "omb_f0443": 0, "omb_f0444": 2, "omb_f0445": 2, "omb_f0446": 2, "omb_i0232": 2, "omb_i0507": 2}, 24760,
        # Where a line with washing is made fast, here and in the two streets below.
        kept={"omb_f0444": [(1.16, 1.40, 4.4, 5.0)]},
        across={"omb_f0443": ("scales", 0.0), "omb_f0444": ("chute", -3.4, 3.2), "omb_i0232": ("birds", 1), "omb_i0507": ("birds",)},
        arms={"omb_f0445": (0.0, "cask"), "omb_i0158": (0.24, "bale")}, bays={"omb_i0232"}, high={"omb_f0446"}, hatches={"omb_f0444"}, numbers={"omb_f0443": 23},
    ),
    # Behind the houses on the west side of the Cut. One who lends money and one who weighs for the city in the north, and past the empty
    # plots a widow who sells fish, a slaughterer and a great store.
    back(
        "cut_south_west", (-270.0, 210.0), {"omb_f0450": 0, "omb_f0449": 0, "omb_i0472": 0, "omb_f0360": 2, "omb_f0359": 2, "omb_f0358": 2, "omb_i0028": 2, "omb_f0448": 0, "omb_f0447": 2}, 25760,
        kept={
            "omb_f0359": [(-1.2, 1.2, 6.8, 9.6)],
            "omb_f0448": [(-1.79, -1.55, 3.8, 4.4), (0.14, 0.38, 4.8, 5.4)], "omb_f0447": [(1.52, 1.76, 4.1, 4.7), (-0.40, -0.16, 4.9, 5.5)],
        },
        across={"omb_f0449": ("stripes",), "omb_f0359": ("chest", 0.0), "omb_f0447": ("shells",), "omb_f0448": ("gallery", 2)},
        arms={"omb_i0472": (0.0, "salt"), "omb_f0360": (0.25, "bale"), "omb_f0448": (-0.25, "basket")}, pents={"omb_f0358"}, airy={"omb_f0448": (2, "goods")},
    ),
    # From Fabric Way behind the Wickmarket to the Cut, by the works of the Sparrs and the church of the West Cut: a brewer and the baker she fell out
    # with, a chandler, a lamplighter, a miller, and past the church one who grinds lenses.
    back(
        "west_cut_link", (-130.0, 290.0),
        {"omb_f0336": 2, "omb_f0337": 2, "omb_f0339": 2, "omb_f0344": 2, "omb_f0345": 2, "omb_f0340": 0, "omb_f0341": 0, "omb_f0342": 0, "omb_f0346": 0, "omb_f0347": 2,
         "omb_f0338": 2, "omb_f0343": 2, "omb_i0281": 1, "omb_i0504": 3}, 26760, width=7.8,
        kept={
            "omb_f0339": [(-1.1, 1.1, 2.3, 3.86), (-1.40, -1.16, 4.2, 4.8)],
            "omb_f0340": [(-2.57, -2.33, 4.0, 4.6)], "omb_f0337": [(0.10, 0.34, 3.8, 4.4)], "omb_f0342": [(-1.97, -1.73, 4.2, 4.8)],
        },
        taken={"omb_f0337": (1.65, 2.9), "omb_f0339": (1.05, 2.25), "omb_f0343": (-1.3, 9.0)},
        across={"omb_f0337": ("flue", -0.36), "omb_f0339": ("vat",), "omb_f0347": ("plates",)}, slates={"omb_f0337": 1.55},
        arms={"omb_f0340": (0.25, "cask"), "omb_f0345": (0.0, "bale")}, bays={"omb_f0336", "omb_f0346"}, pents={"omb_f0342"}, trades={"omb_f0341": "lamps"},
        # The street lies a metre over the floors of these two.
        flush={"omb_f0338", "omb_f0343"}, hatches={"omb_i0504"},
    ),
)

# The arc in the north east, from Fabric Way up to the last stretch before the Bellstand. By the way that the people of its eight
# homes live, a person is dressed here from head to foot as one comes up from the Stone Gate: caps, hose, a coat, and shoes
# (`northside.py`). The covered way, the three lines with washing and the stair in the yard of `omb_f0261` are those of the city.
_ARC = dict(
    width=8.0, past=0.28, washed=True,
    last=(0.70, 0.90), first=(0.62, 0.84), step=(0.24, 0.38), most=1.4, brow=(0.16, 0.28), brow_most=1.55, halves=(0.2, 0.34), loft=(0.75, 0.95),
    arm=3.2, rise=lambda h: (1.45, 1.55) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.2), sail=(0.7, 0.9), board=(0.85, 1.0),
    carts=(1.4, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=70.0, far=92.0, boarded=0.14, limes=(0.30, 0.26, 0.16, 0.20, 0.08), homes=0.3, few=0.6,
)
_RING = dict(width=14.0, past=0.32, arm=3.4, rise=lambda h: (1.45, 1.55) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.3), boarded=0.12, homes=0.25, few=0.6, stretch=90.0)
ARC = Street(
    "north_east_arc", (262.0, 6.0),
    {f"omb_{n}": 2 for n in ("f0253", "f0254", "f0255", "f0256", "i0551", "f0261", "f0262", "f0263", "f0264")}
    | {f"omb_f0{n}": 0 for n in (257, 258, 259, 260, 265, 266, 267)},
    dice=(19460, 194600, 195600, 19490, 19520), **_ARC,
    shops={"omb_f0256", "omb_f0265"}, high={"omb_f0267"}, hatches={"omb_f0261"}, pents={"omb_f0257", "omb_f0259"}, whole={"omb_f0257"},
    arms={"omb_f0261": (0.0, "bale"), "omb_f0260": (0.0, "planks"), "omb_f0267": (0.0, "bale")},
    signs={"omb_f0256": [(-0.3, 0.9, (0, 1))]},
    kept={"omb_f0263": [(-0.89, 1.61, 4.5, 7.5)], "omb_f0266": [(2.53, 5.03, 4.5, 7.5)]},
    across={"omb_f0255": ("caps",), "omb_i0551": ("stool", 0.18), "omb_f0258": ("leg", -0.20), "omb_f0263": ("quilt", -0.30, 3)},
    # What the city has set down by the doors.
    taken={"omb_f0253": (-2.4, 1.3), "omb_f0255": (-9.0, 9.0), "omb_f0262": (-2.8, 1.3), "omb_f0263": (-9.0, 9.0), "omb_f0264": (-9.0, 9.0), "omb_f0259": (-2.4, 1.3)},
)
ARC_UP = Street(
    "north_arc_upper", (180.0, -52.0),
    {f"omb_{n}": 2 for n in ("i0189", "f0268", "f0269", "f0270", "f0271", "i0548", "f0275")}
    | {f"omb_{n}": 0 for n in ("f0272", "f0273", "f0274", "f0276", "f0277", "f0278", "f0279", "i0347")},
    dice=(19560, 195600, 196600, 19590, 19620), walk=[(221.0, -15.0), (210.0, -21.0), (171.5, -57.4), (143.5, -105.0)], **_ARC,
    shops={"omb_f0272", "omb_f0276"}, high={"omb_f0277", "omb_f0269"}, pents={"omb_f0278"},
    arms={"omb_f0269": (0.0, "bale"), "omb_i0189": (0.0, "planks"), "omb_f0273": (0.0, "cask"), "omb_i0347": (0.0, "basket")},
    trades={"omb_f0268": "knives", "omb_f0275": "candles", "omb_f0279": "hides"},
    signs={"omb_f0272": [(0.3, 0.9, (1, 3))]}, across={"omb_f0274": ("unclaimed",)},
    kept={
        "omb_f0269": [(0.32, 0.56, 3.9, 5.9)], "omb_f0273": [(-3.69, -3.45, 3.9, 5.5)], "omb_f0270": [(1.57, 1.81, 3.6, 4.9)], "omb_f0274": [(-2.31, -2.07, 3.6, 4.9)],
        "omb_f0275": [(1.78, 2.02, 3.5, 4.6)], "omb_f0276": [(0.68, 0.92, 3.6, 4.9)], "omb_f0271": [(-0.1, 0.1, 2.4, 3.42)],
    },
    taken={"omb_f0269": (-2.4, 1.3), "omb_f0270": (-2.4, 1.3), "omb_f0271": (-9.0, 9.0)},
)

# The ring street in the east, inside the wall. On the other side of it are the places along the wall, and three of the houses have their front in
# `across_masons`, `across_kiln` and `across_sacks`. Each half is a file, since a street has no more than 45 meshes.
NORTH_RING = across(
    "north_inner_wall", (326.0, 90.0),
    {f"omb_{n}": e for n, e in (("i0510", 3), ("i0290", 2), ("i0421", 3), ("i0246", 3), ("i0404", 3), ("i0404/0", 0), ("i0037", 3), ("i0342", 2), ("i0491", 2), ("i0105", 2))},
    19667, **_RING, walk=[(318.5, 301.0), (332.5, 154.0), (332.5, 7.0), (322.0, -90.0)],
    shops={"omb_i0037"}, high={"omb_i0105"}, pents={"omb_i0491"}, bays={"omb_i0037"}, arms={"omb_i0510": (0.0, "bale")}, trades={"omb_i0342": "shoes"},
    across={"omb_i0404": ("patched",), "omb_i0404/0": ("patched",), "omb_i0246": ("walking", 0.0, 9), "omb_i0421": ("finds", 0.0)},
    taken={"omb_i0510": (-9.0, 9.0), "omb_i0290": (-2.1, 1.3), "omb_i0342": (-2.1, 1.3)},
)
NORTH_RING_LOW = across(
    "north_ring_lower", (309.0, -220.0),
    {f"omb_{n}": e for n, e in (("i0277", 3), ("i0523", 1), ("i0473", 1), ("i0171", 3), ("i0437", 1), ("i0425", 1), ("i0045", 3), ("i0199", 1), ("i0406", 3), ("i0084", 2), ("i0082", 0), ("i0234", 2))},
    19860, **_RING, walk=[(322.0, -90.0), (315.0, -154.0), (304.5, -339.5)],
    shops={"omb_i0171", "omb_i0045"}, high={"omb_i0082"}, hatches={"omb_i0277", "omb_i0473"}, pents={"omb_i0199", "omb_i0084"},
    arms={"omb_i0277": (0.0, "planks"), "omb_i0473": (0.0, "cask"), "omb_i0082": (0.0, "salt"), "omb_i0425": (0.0, "basket")},
    signs={"omb_i0171": [(0.28, 0.9, (0, 3))], "omb_i0045": [(-0.25, 0.9, (2, 1))]},
    taken={"omb_i0523": (-2.2, 1.3), "omb_i0437": (-9.0, 9.0), "omb_i0406": (-9.0, 9.0)},
)
# The ring street in the north, past the Harne Gate and the River Gates. `across_moulds` and `across_river_gates` have three of the houses. `omb_f0328` has another
# front on the bellfounders' spur.
EAST_RING = across(
    "east_inner_wall", (165.0, -435.0),
    {f"omb_{n}": e for n, e in (
        ("i0210", 2), ("i0271", 0), ("i0313", 2), ("i0428", 2), ("f0328", 0), ("i0080", 2), ("i0458", 2), ("i0207", 0), ("i0371", 2), ("i0140", 0), ("i0506", 2), ("i0126", 0), ("i0204", 0), ("i0445", 1),
    )}, 19760, **_RING, walk=[(290.5, -427.0), (154.0, -444.5), (30.0, -447.6)],
    shops={"omb_f0328", "omb_i0371", "omb_i0140"}, high={"omb_i0140"}, hatches={"omb_i0080"}, pents={"omb_i0313"},
    arms={"omb_i0080": (0.0, "bale"), "omb_i0204": (0.0, "cask")},
    trades={"omb_i0210": "shield", "omb_i0458": "herbs", "omb_i0445": "pans"}, signs={"omb_i0140": [(0.0, 0.9, (1, 3))]},
    across={"omb_i0506": ("cheeses",), "omb_i0207": ("barred", 0.3), "omb_i0271": ("pipes", 0.0), "omb_i0126": ("story", 0.0)},
    # A line over the lane begins on the wall of three of the houses here and in the other half, and the city has a sign on a fourth.
    kept={"omb_i0428": [(0.7, 1.5, 3.6, 5.2)]}, taken={"omb_i0210": (-1.3, 2.8)},
)
EAST_RING_LOW = across(
    "east_ring_lower", (-120.0, -443.0),
    {f"omb_{n}": e for n, e in (
        ("i0164", 1), ("f0127", 1), ("i0315", 1), ("i0549", 1), ("i0519", 1), ("i0166", 1), ("i0266", 0), ("i0469", 0), ("i0403", 1), ("i0573", 3), ("i0118", 1), ("i0244", 3), ("i0091", 1),
    )}, 19960, **_RING, walk=[(30.0, -447.6), (-133.0, -444.5), (-273.0, -434.0)],
    shops={"omb_i0403", "omb_i0118"}, hatches={"omb_i0244"}, pents={"omb_i0266", "omb_i0164"},
    arms={"omb_i0549": (0.0, "planks"), "omb_i0244": (0.0, "basket"), "omb_i0573": (0.0, "beef")},
    trades={"omb_i0315": "brooms", "omb_i0166": "cakes", "omb_i0469": "hides"}, signs={"omb_i0403": [(-0.25, 0.9, (1, 1))]},
    kept={"omb_i0519": [(-0.4, 0.4, 3.6, 5.2)], "omb_i0166": [(-0.4, 0.4, 3.6, 5.2)], "omb_f0127": [(-0.1, 0.1, 2.4, 3.42)]},
    taken={"omb_f0127": (-9.0, 9.0), "omb_i0549": (-9.0, 9.0)},
)

NORTHSIDE = (ARC, ARC_UP, NORTH_RING, NORTH_RING_LOW, EAST_RING, EAST_RING_LOW)

# Around the cathedral and from there to the Tallage (`M1E_runt_katedralen.md`). The lanes are narrow, but the houses stand well back from them, and behind
# many of them or before them the ground goes down or up a whole terrace. What is the house's own is in `precinct.py`.
def close(name, middle, houses, dice, **more):
    """The houses along the lanes round the cathedral. All that they have hangs over the street or lies flat on the wall, so nobody has to go round anything."""
    look = dict(
        width=12.0, last=(0.85, 1.10), first=(0.68, 0.90), step=(0.26, 0.40), most=1.5, brow=(0.18, 0.30), brow_most=1.75, halves=(0.24, 0.38), loft=(0.75, 0.95),
        arm=3.4, rise=lambda h: (1.4, 1.5) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.2), sail=(0.75, 0.95), board=(0.85, 1.0), carts=(1.5, 2.6),
        limes=(0.30, 0.26, 0.16, 0.20, 0.08), homes=0.25, stretch=70.0,
    )
    return back(name, middle, houses, dice, **(look | more))


PRECINCT = (
    # Along the south side, from the forecourt: the master of the ringers, the daughter who is to be one, the one who counts the candles, and across from them an old
    # painter, a housekeeper, a forwarder and one who smells of mint.
    close(
        "south_service", (-75.0, 30.0),
        {"omb_f0148": 2, "omb_i0330": 2, "omb_i0068": 2, "omb_i0447": 2, "omb_i0193": 2, "omb_i0497": 0, "omb_i0279": 0, "omb_i0275": 0, "omb_i0224": 0}, 27760,
        # The street is a storey over the floor of the first, behind a wall a good metre from it.
        high={"omb_f0148", "omb_i0275"}, close={"omb_i0068": 2.3, "omb_i0193": 2.9}, taken={"omb_f0148": (-9.0, 9.0), "omb_i0275": (-9.0, 9.0)},
        # Where the own thing of a house is, and nothing else may come.
        kept={"omb_i0497": [(0.62, 4.02, 6.2, 9.5)], "omb_i0275": [(-3.2, 3.2, 6.3, 9.2), (0.5, 2.9, 2.9, 5.5)], "omb_i0447": [(0.02, 3.20, 3.8, 6.6)], "omb_i0193": [(-0.55, 0.60, 3.7, 12.9)]},
        across={
            "omb_i0497": ("bell_wheel", 2.32), "omb_i0224": ("ropes", (-2.78, 4, 0.46), (3.32, 3, 0.48)), "omb_i0275": ("candles", 0.0, 2.75), "omb_i0330": ("mint",),
            "omb_i0068": ("altar", -0.04, 1.16), "omb_i0447": ("crate", 1.60), "omb_i0193": ("sewn", 0.0),
        },
        arms={"omb_f0148": (0.0, "bale")}, shops={"omb_i0279"}, signs={"omb_i0279": [(0.0, 0.9, (1, 2))]},
    ),
    # And on behind the transept: two of the same name who are not related, and one who mends shoes.
    close(
        "south_service_low", (-76.0, -75.0), {"omb_i0337": 2, "omb_i0560": 1, "omb_i0353": 0, "omb_i0382": 0}, 28760, close={"omb_i0560": 2.2},
        kept={"omb_i0382": [(0.70, 4.20, 6.2, 9.6)]},
        across={"omb_i0353": ("sunburst", 2.73, 7.75, 2.15), "omb_i0382": ("badge", 2.45), "omb_i0560": ("boots", -3.20)},
        shops={"omb_i0337"}, signs={"omb_i0337": [(0.0, 0.9, (0, 2))]},
    ),
    # The north side: a house for pilgrims, two workshops, a clerk, and the Praelucent.
    close(
        "north_service", (76.0, -15.0), {"omb_i0540": 2, "omb_i0411": 2, "omb_i0412/1": 1, "omb_i0136": 0, "omb_i0396": 0, "omb_i0145": 3}, 29760, stretch=80.0,
        close={"omb_i0136": 1.7, "omb_i0396": 1.3, "omb_i0145": 2.8}, high={"omb_i0136", "omb_i0396"}, taken={"omb_i0136": (-9.0, 9.0), "omb_i0396": (-9.0, 9.0)},
        kept={"omb_i0396": [(1.95, 4.85, 6.2, 12.9)], "omb_i0136": [(-0.9, 0.9, 6.2, 9.8), (-0.2, 2.1, 2.9, 5.5)]},
        across={"omb_i0136": ("coat",), "omb_i0396": ("petitions", 3.40), "omb_i0411": ("gallery", 2)},
        airy={"omb_i0411": (2, "beds")}, arms={"omb_i0540": (0.0, "planks"), "omb_i0145": (0.0, "basket")}, bays={"omb_i0412/1"},
    ),
    close(
        "weigh_north_lane", (-126.0, 82.0), {"omb_i0035": 3, "omb_f0441": 0, "omb_i0302": 0, "omb_i0480": 0, "omb_f0172": 1}, 30760, close={"omb_f0172": 2.3},
        # The roof of the forwarder next door goes in under this one.
        tight={"omb_i0480": (0.40, 0.42)}, drips={"omb_i0480": (0.12, 0.0)},
        kept={"omb_i0480": [(-1.35, 1.75, 4.2, 9.2)]}, across={"omb_i0480": ("hammers", 0.05)},
        arms={"omb_i0302": (0.0, "bale"), "omb_i0035": (-0.28, "cask")}, hatches={"omb_i0302"}, shops={"omb_f0441"},
    ),
    close(
        "tallage_to_gradine", (-95.0, 105.0), {"omb_f0172/2": 2, "omb_i0495": 3, "omb_f0173": 0, "omb_i0536": 2, "omb_f0174": 0}, 31760,
        kept={"omb_f0174": [(-1.5, 1.5, 6.2, 12.9)]}, across={"omb_f0174": ("fire_hooks", 0.0)},
        arms={"omb_f0173": (0.0, "bale"), "omb_i0495": (-0.26, "basket")}, pents={"omb_i0536"},
    ),
    # The lower end of The Needle, where the walls stand three metres apart between two stores.
    close(
        "needle_foot", (-152.0, 122.0), {"omb_f0138": 2, "omb_f0139": 2, "omb_f0141": 2, "omb_f0140": 0}, 32760, width=3.2,
        last=(0.50, 0.66), first=(0.46, 0.56), step=(0.11, 0.14), most=0.80, brow=(0.06, 0.09), brow_most=0.90, halves=(0.08, 0.15), loft=(0.5, 0.6), arm=2.0, carts=(0.6, 1.2), homes=0.0,
        walk=[(-91.0, 189.0), (-113.4, 161.0), (-157.5, 112.0), (-178.5, 88.5)],
        kept={"omb_f0139": [(-4.1, -1.7, 6.3, 8.9)], "omb_f0140": [(-5.4, -3.0, 6.3, 8.9)]}, across={"omb_f0139": ("stuck", -2.90, 7.55, 2.50)},
        arms={"omb_f0141": (0.0, "bale")}, numbers={"omb_f0138": 21},
    ),
    # Behind the choir.
    close(
        "apse_lane", (0.0, -118.0), {"omb_i0483": 2, "omb_i0109": 2, "omb_f0093": 0, "omb_i0412": 0}, 33760, stretch=90.0, close={"omb_i0483": 2.2, "omb_i0109": 2.2, "omb_f0093": 1.25},
        kept={"omb_i0109": [(0.2, 3.7, 4.2, 6.1), (-3.7, 0.3, 6.3, 9.6)]}, across={"omb_i0109": ("arrows", (1.75, 5.08, 3.3, -7), (-1.75, 7.85, 3.7, 152), (1.95, 9.05, 2.9, 4))},
    ),
)

# The last houses without a front in the east, on the way down from the small church to the wall and along it (features/vertikalitet/M5D_ostra_muren.md).
# What those who live there have of their own is in `eastside.py`. The road along the wall is two files, since a street has no more than 45 meshes:
# `WALLSIDE` has the six houses between its halves.
# The colours of their awnings.
_MADDER, _WOAD, _WELD, _WHITE = (0.235, 0.070, 0.050), (0.085, 0.130, 0.200), (0.330, 0.235, 0.075), (0.330, 0.300, 0.235)
_WALLWARD = dict(
    width=7.8, washed=True,
    last=(0.75, 1.0), first=(0.6, 0.85), step=(0.22, 0.36), most=1.35, brow=(0.15, 0.24), brow_most=1.55, halves=(0.2, 0.32), loft=(0.7, 0.95),
    arm=3.1, rise=lambda h: (1.2, 1.3) if h.levels == 1 else (0.9 if h.levels == 2 else 0.5, 1.1), sail=(0.7, 0.9), board=(0.8, 0.95),
    carts=(1.4, 2.4), dense=lambda h: False, rolls=0.7, grids=(2.0, 3.0), wares=0.4, lean=True, stretch=80.0, far=92.0, boarded=0.16, limes=(0.24, 0.26, 0.18, 0.18, 0.14), homes=0.0, few=0.6,
)
PARISH_ROAD = Street(
    "east_residential_2", (212.0, -266.0),
    {f"omb_{n}": 2 for n in ("f0399", "f0400", "f0401", "f0405", "f0406", "f0409", "f0410", "f0411", "f0412", "i0335")}
    | {f"omb_f0{n}": 0 for n in (402, 403, 404, 407, 408, 413, 414, 415)},
    dice=(20160, 201600, 202600, 20190, 20220), **_WALLWARD | dict(width=7.2, arm=3.0),
    shops={"omb_f0400", "omb_f0401", "omb_f0411"}, high={"omb_f0414"}, hatches={"omb_f0407", "omb_f0415", "omb_i0335"}, pents={"omb_f0410"}, bays={"omb_f0401"}, oriels={"omb_f0401": (1.25, 0.55, -0.12)}, airy={"omb_f0412": (1, "linen")},
    dyes={"omb_f0400": (_WELD, _WHITE), "omb_f0401": (_MADDER, _WHITE), "omb_f0411": (_WOAD, _WHITE)},
    arms={"omb_f0407": (0.0, "cask"), "omb_f0415": (0.0, "salt"), "omb_i0335": (0.0, "bale"), "omb_f0405": (0.25, "planks")},
    signs={"omb_f0401": [(0.28, 0.9, (1, 0))]}, trades={"omb_f0413": "cakes"},
    across={
        "omb_f0399": ("gloves",), "omb_f0402": ("goose", -0.16, -1), "omb_f0404": ("sundial",), "omb_f0409": ("net", 0.0),
        "omb_f0406": ("lozenges", "madder", "weld", "lime"),
    },
    kept={
        # Two galleries over the street, and the washing: where its lines are made fast in the two cities.
        "omb_f0403": [(0.47, 2.97, 4.3, 7.7)], "omb_f0401": [(3.04, 5.54, 3.7, 7.2)], "omb_f0400": [(-5.40, -4.90, 3.7, 7.3)], "omb_f0411": [(-5.55, -3.05, 4.3, 7.2)], "omb_f0415": [(-5.23, -2.73, 4.3, 7.2)],
        "omb_f0399": [(-3.91, -3.67, 4.5, 5.0)], "omb_f0402": [(-0.04, 0.20, 4.4, 4.9)], "omb_f0409": [(-0.59, -0.35, 3.5, 4.0)], "omb_f0413": [(-3.58, -3.34, 3.5, 4.1)],
    },
    shores=[("omb_f0409", "omb_f0413", (171.65, -277.14), 6.5, 20161)],
    taken={"omb_f0406": (-2.4, 2.1), "omb_f0410": (-2.3, -1.6), "omb_f0411": (-2.1, 3.1)},
)
WALL_ROAD = Street(
    "east_wall_upper", (265.0, -140.0),
    {f"omb_{n}": 2 for n in ("f0280", "f0281", "f0282", "f0283", "f0284", "f0289")} | {f"omb_{n}": 0 for n in ("f0285", "f0286", "f0287", "f0288", "i0099")},
    dice=(20260, 202600, 203600, 20290, 20320), walk=[(294.0, -105.0), (252.0, -157.5), (231.0, -210.0)], road="east_wall_road", **_WALLWARD,
    shops={"omb_f0285"}, high={"omb_f0288"}, hatches={"omb_f0287"}, whole={"omb_f0283"}, bays={"omb_f0285"}, oriels={"omb_f0285": (1.35, 0.50, -0.14)},
    dyes={"omb_f0285": (_WOAD, _WELD)},
    arms={"omb_f0287": (0.0, "cask"), "omb_f0282": (-0.25, "planks")},
    across={"omb_f0280": ("hayloft",), "omb_f0283": ("ledger",), "omb_f0289": ("baskets",)},
    kept={
        # The gallery over the street, and where the washing is made fast in the two cities.
        "omb_f0282": [(3.96, 6.46, 4.0, 7.2)], "omb_f0281": [(-4.75, -4.15, 4.0, 7.3)], "omb_f0286": [(0.04, 2.54, 4.3, 7.4)],
        "omb_f0280": [(-5.53, -5.29, 4.0, 4.5)], "omb_f0284": [(3.49, 3.73, 3.0, 3.7)], "omb_f0285": [(1.98, 2.22, 4.4, 4.9)], "omb_f0288": [(5.29, 5.53, 3.2, 3.9)],
    },
    taken={"omb_f0281": (1.4, 2.1), "omb_f0282": (-2.7, 2.9), "omb_f0283": (-9.0, 9.0)},
)
WALL_ROAD_LOW = Street(
    "east_wall_lower", (267.0, -352.0),
    {f"omb_f0{n}": 0 for n in range(304, 313)} | {f"omb_{n}": e for n, e in (("f0296", 2), ("f0297", 2), ("f0298", 2), ("f0299", 2), ("f0300", 2), ("f0301", 2), ("f0302", 2), ("f0303", 2), ("i0419", 2), ("i0187", 3))},
    dice=(20360, 203600, 204600, 20390, 20420), walk=[(245.0, -301.0), (287.0, -392.0)], road="east_wall_road", **_WALLWARD,
    shops={"omb_f0305", "omb_f0296", "omb_f0303"}, high={"omb_f0298"}, hatches={"omb_f0306", "omb_f0301", "omb_f0312"}, pents={"omb_f0310"}, bays={"omb_f0302"}, airy={"omb_i0187": (1, "linen")},
    dyes={"omb_f0305": (_WELD, _MADDER), "omb_f0296": (_WOAD, _WHITE), "omb_f0303": (_MADDER, _WHITE)},
    arms={"omb_f0306": (0.0, "bale"), "omb_f0301": (0.0, "cask"), "omb_f0312": (0.0, "salt"), "omb_f0299": (0.0, "basket")},
    across={"omb_f0304": ("button",), "omb_f0300": ("kite",), "omb_i0419": ("alarm", 0.0), "omb_f0308": ("lozenges", "woad", "madder", "weld")},
    spanned=[("sail", "omb_f0305", "omb_f0296", (251.5, -315.2), 20361)],
    kept={
        # The washing in the two cities, and the sign of a shop.
        "omb_f0309": [(0.36, 0.60, 4.2, 4.7)], "omb_f0311": [(4.82, 5.06, 4.3, 4.8)], "omb_f0301": [(2.93, 3.17, 4.4, 4.9)], "omb_f0303": [(-0.1, 0.1, 2.4, 3.42), (-2.66, -2.42, 4.6, 5.1)],
    },
    taken={"omb_f0309": (-2.6, 2.5), "omb_f0302": (1.3, 2.5), "omb_f0303": (-2.5, 2.2)},
)
EASTSIDE = (PARISH_ROAD, WALL_ROAD, WALL_ROAD_LOW)

# The last six lanes between the quarters that had bare walls (`sixlanes.py`). `west_cut_link` is among those above, and has its last four houses there.
SIXLANES = (
    # From Maren's Slip past the church, where the sexton lives, to the houses by the northern wall: one who came here not long ago, one who works by the
    # season, and a porter whose house one sees from far down the lane.
    back(
        "maren_north_lane", (-123.0, -262.0),
        {"omb_f0457": 2, "omb_f0458": 2, "omb_f0460": 2, "omb_f0461": 2, "omb_f0462": 2, "omb_i0475": 3, "omb_f0459": 0, "omb_f0463": 0, "omb_f0464": 0, "omb_f0465": 0}, 27760,
        across={"omb_f0460": ("graves",), "omb_f0461": ("dial", (9, 10, 11, 12)), "omb_f0462": ("hands", 0.30, -0.30), "omb_i0475": ("basket", 0.0)},
        whole={"omb_f0461", "omb_f0462", "omb_i0475"}, taken={"omb_f0460": (-9.0, 9.0), "omb_f0461": (-9.0, 9.0), "omb_f0458": (-9.0, 2.6), "omb_f0462": (-9.0, 9.0), "omb_f0463": (-9.0, 0.6), "omb_f0465": (-9.0, 3.2)},
        kept={"omb_i0475": [(-1.75, 1.75, 3.0, 6.6)]},
        arms={"omb_f0457": (0.22, "bale"), "omb_f0464": (-0.2, "cask")}, bays={"omb_f0459"}, airy={"omb_f0458": (3, "linen")}, hatches={"omb_f0465"}, shops={"omb_f0457", "omb_f0464"},
    ),
    # From the yards by the Wool Gate to the eastern wall, below the Seven Lofts.
    back(
        "loft_lane", (165.0, 265.0), {"omb_f0232": 2, "omb_f0234": 2, "omb_f0238": 2, "omb_f0239": 2, "omb_f0240": 2, "omb_f0236": 0, "omb_f0237": 0, "omb_f0245": 0,
                                            "omb_f0235": 0, "omb_f0242": 0, "omb_f0243": 0, "omb_f0244": 0, "omb_f0233": 2}, 28760, width=8.4,
        across={"omb_f0236": ("wheel", 0.0), "omb_f0239": ("shades",)}, flush={"omb_f0236"},
        arms={"omb_f0234": (0.0, "sacks"), "omb_f0238": (0.2, "bale"), "omb_f0240": (-0.2, "sacks")}, hatches={"omb_f0238", "omb_f0245"}, bays={"omb_f0237"}, pents={"omb_f0232"}, whole={"omb_f0245"},
        shops={"omb_f0239", "omb_f0232"},
    ),
    # Up from Fabric Way to the Seven Lofts.
    back(
        "stone_west_spur", (288.0, 156.0), {"omb_f0247": 0, "omb_f0248": 0, "omb_f0249": 0, "omb_i0552": 0}, 29760, width=7.8,
        across={"omb_f0247": ("ell", 0.16), "omb_i0552": ("hide", 0.0)}, arms={"omb_f0248": (0.2, "planks")}, airy={"omb_f0249": (1, "goods")}, kept={"omb_f0247": [(0.55, 2.5, 3.0, 9.9)]}, taken={"omb_f0249": (-9.0, 3.7)},
    ),
    # From the Old Sluice down to the wall.
    back(
        "sluice_lane", (-188.0, -380.0), {"omb_f0466": 0, "omb_f0467": 0, "omb_f0468": 0}, 30760,
        across={"omb_f0466": ("blinds",), "omb_f0468": ("pike",)}, airy={"omb_f0466": (2, "blinds")}, whole={"omb_f0468"}, arms={"omb_f0467": (0.0, "basket")}, bays={"omb_f0467"},
    ),
    # From the crossing behind Cinder Row to the Cut.
    back(
        "shambles_lane", (-165.0, 229.0), {"omb_f0350": 0, "omb_i0569": 2, "omb_f0348": 2, "omb_f0349": 0}, 31768, width=8.4,
        across={"omb_i0569": ("toothache",)}, whole={"omb_i0569"}, taken={"omb_i0569": (-1.9, 1.9)}, bays={"omb_i0569"}, arms={"omb_f0350": (0.2, "wheel")}, hatches={"omb_f0350"}, pents={"omb_f0348"}, shops={"omb_f0348"},
    ),
)

STREETS = {street.name: street for street in (CUT, SHAMBLES, BELL, HARNE, HOMES, CINDER, NEEDLE, CROOK, SPUR, MAREN, LANE, SLIP, CHAPTER, GRADINE, STAIR, MASONS, WOOL, YARDS, PORT, TURN, CHAIN, SLUICE, WARDEN, SHED, REEDS, STORES, ILVANE, NURSERY, YARD, CARTWAY, PARISH, WALLSIDE, FIELD, WEST, DAWN, PROOF, *NORTH_WALL, *SOUTH_WALL, *ACROSS, WICK, RESERVE, LOFTS, *BACK, *NORTHSIDE, *PRECINCT, *EASTSIDE, *SIXLANES)}
