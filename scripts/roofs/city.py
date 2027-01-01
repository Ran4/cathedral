"""The houses of the plan with their roofs: who lives in each, which side has the door, and who stands too close."""
import json
import os
import re
import sys
import types
from functools import lru_cache
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.dont_write_bytecode = True
sys.path[:0] = [str(HERE), str(HERE.parent / "gator")]
import form  # noqa: E402
import town  # noqa: E402

TABLE = ROOT / "assets/places/roofs.tsv"
HOUSES = {b["id"]: b for b in town.PLAN["buildings"]}
TRADE = {f.name.split("_")[0]: f.parent.name for f in (ROOT / "lore/characters").glob("*/*.json")}
LIVE = {}
for who, home in json.loads((ROOT / "assets/world/homes.json").read_text())["homes"].items():
    LIVE.setdefault(home["building"], []).append(TRADE.get(who, ""))


# The close of the small church in the north east is told by two houses across the way as well, and the wall under the Dawn
# Bearer by the two houses that stand over it.
TOLD = "parish_close", "dawn_bearer_wall"


def fronts():
    """The walls with fronts, by house: the tables of scripts/tally, which say nothing else that is needed here. Those of a branch
    that is on its way go in as well, by their files in ROOFS_STREETS. What stands along the foot of the wall of the city is only told by a
    house across the lane, which the city builds as ever."""
    walls = {}
    for source in (ROOT / "scripts/tally/streets.py", *map(Path, filter(None, os.environ.get("ROOFS_STREETS", "").split(":")))):
        stand_in, known = types.ModuleType("fronts"), {}
        stand_in.Street = lambda name, middle, walls, *_, **more: types.SimpleNamespace(name=name, walls={} if name.startswith("wall_") else walls)
        kept, sys.modules["fronts"] = sys.modules.get("fronts"), stand_in
        exec(compile(source.read_text(), str(source), "exec"), known)
        sys.modules.pop("fronts")
        if kept:
            sys.modules["fronts"] = kept
        for street in known["STREETS"].values():
            if street.name in TOLD:
                continue
            for house, edge in street.walls.items():
                walls.setdefault(house.split("/")[0], set()).add(edge)
    return walls


FRONTS = fronts()
# The others with a name in a pack are all built by somebody else.
OWN = set()
for f in (ROOT / "assets/places").glob("*.bin"):
    if f.name.startswith("wall_"):
        # Told by a house, but not built on it.
        continue
    data = f.read_bytes()
    if data.startswith(b"version https://git-lfs"):
        # The cloth halls are told of in drapers.bin alone, and without it they got roofs of the city.
        raise SystemExit(f"{f} is only a pointer: git lfs pull --include 'assets/places/*.bin'")
    # What can be a name of a house, for to look for each of them in a whole pack took two minutes.
    names = b" ".join(re.findall(rb"(?:omb|named)_\w+", data))
    OWN |= {i for i in HOUSES if i.encode() in names and i not in FRONTS}
MIDDLE = {i: np.mean(b["polygon"], 0) for i, b in HOUSES.items()}
OWN -= {"omb_f0290", "omb_f0293", "omb_i0165"}  # Those of TOLD.


def ordinary(house):
    """The houses that nobody has built by hand: all with a number, and those with a name that still have the plain roof."""
    return len(house["polygon"]) == 4 and house["id"] not in OWN and (house["id"].startswith("omb_") or house["use"] in ("trade", "storage", "industrial", "workshop", "residential", "tavern", "lodging"))


def slate(house):
    return house["use"] in ("ecclesiastical", "fortification", "civic", "guild", "bridge") or house["material"] == "limestone"


def thatch(house):
    margin = house["district"] == "City wall" or "Reed" in house["district"] or "Sluice" in house["district"]
    return margin and house["levels"] <= 2 and form.stable(house["id"]) % 11 == 0 and house["id"] not in FRONTS


def outline(house):
    """The walls under the roof, which stand further out than the plan if the storeys do, and how high they are."""
    ring, eave = [tuple(p) for p in house["polygon"]], house["levels"] * town.FLOOR + 0.45
    timber = house["material"] in ("half_timber", "stone_timber")
    if timber and not house["named"] and len(ring) == 4 and town.convex(ring) and house["levels"] >= 2 and town.stable(house["id"]) % 10 < 8 and house["id"] not in FRONTS:
        bands = town.Town.bands(None, ring, eave)
        if bands:
            ring = [tuple(p) for p in bands[-1][0]]
    return ring, eave


def hull(ring, far):
    """The corners of a ring, each moved out to where two sides that lie `far` further out meet."""
    grown = town.offset([tuple(q) for q in ring], far)
    return np.array(grown[0] if grown else ring, float)


def apart(a, b):
    """Whether two rings without hollows have a line between them."""
    for ring in (a, b):
        for p, q in zip(ring, np.roll(ring, -1, 0)):
            n = np.array((q[1] - p[1], p[0] - q[0]))
            x, y = a @ n, b @ n
            if x.max() <= y.min() or y.max() <= x.min():
                return True
    return False


EAVES = {i: hull(b["polygon"], form.EAVES + (town.JETTY * 2 if b["material"] in ("half_timber", "stone_timber") and b["levels"] > 1 else 0)) for i, b in HOUSES.items()}


def free(house):
    near = [EAVES[i] for i, m in MIDDLE.items() if i != house["id"] and np.hypot(*(m - MIDDLE[house["id"]])) < 60]
    return lambda ring: all(apart(np.array(ring), other) for other in near)


def gap(a, b):
    """How far the walls of two houses are from each other, near enough."""
    far = np.inf
    for one, other in ((a, b), (b, a)):
        for p, q in zip(other, np.roll(other, -1, 0)):
            t = np.clip((one - p) @ (q - p) / max((q - p) @ (q - p), 1e-9), 0, 1)
            far = min(far, np.hypot(*(one - p - np.outer(t, q - p)).T).min())
    return far


def neighbours(houses, far=9.0):
    """The houses next to each, and how far off they are."""
    names = list(HOUSES)
    middle, rings = np.array([MIDDLE[i] for i in names]), [np.array(HOUSES[i]["polygon"], float) for i in names]
    size = np.array([np.hypot(*(r - m).T).max() for r, m in zip(rings, middle)])
    out = {}
    for h in houses:
        k = names.index(h)
        close = np.flatnonzero(np.hypot(*(middle - middle[k]).T) < size + size[k] + far)
        gaps = [(names[i], gap(rings[k], rings[i])) for i in close if i != k and names[i] != "named_lanthorn"]
        out[h] = [(i, g) for i, g in gaps if g < far]
    return out


def open_side(house, k):
    """The long side of a house with the most room before it."""
    near = [np.array(HOUSES[i]["polygon"], float) for i, m in MIDDLE.items() if i != house["id"] and np.hypot(*(m - MIDDLE[house["id"]])) < 60]
    room = []
    for w in (0, 1):
        far = 0
        while far < 12:
            ring = np.array([k.at(s, w, 1 + reach / k.half[w])[[0, 2]] for s, reach in ((0, 0.1), (k.long, 0.1), (k.long, far + 1), (0, far + 1))])
            if not all(apart(ring, other) for other in near):
                break
            far += 1
        room.append(far)
    return int(room[1] > room[0])


def turns(ring):
    """Which edge is which: the two long sides, and the two ends of the ridge."""
    first = np.hypot(*np.subtract(ring[1], ring[0])) <= np.hypot(*np.subtract(ring[2], ring[1]))
    return ({3: 0, 1: 1}, {0: 0, 2: 1}) if first else ({0: 0, 2: 1}, {1: 0, 3: 1})


@lru_cache
def table():
    """What `plan.py` has written: the lines of every house."""
    houses, lines = {}, None
    for line in TABLE.read_text().splitlines():
        word, *rest = line.split()
        if word == "house":
            lines = houses[rest[0]] = []
        elif word != "#":
            lines.append((word, *rest))
    return houses


def roof(house, ring, eave, old=False):
    if old and house["id"] == "named_gaunt_house":
        return form.lid(ring, eave)
    if old or house["id"] not in table():
        return form.before(house, ring, eave)
    return form.build(table()[house["id"]], ring, eave)


def count(k, far=False):
    return sum(len(p["points"]) - 2 for p in k.pieces if not (far and p["small"]))
