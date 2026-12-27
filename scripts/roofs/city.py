"""The houses of the plan with their roofs: who lives in each, which side has the door, and who stands too close."""
import json
import os
import sys
import types
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.dont_write_bytecode = True
sys.path[:0] = [str(HERE), str(HERE.parent / "gator")]
import form  # noqa: E402
import town  # noqa: E402

HOUSES = {b["id"]: b for b in town.PLAN["buildings"]}
TRADE = {f.name.split("_")[0]: f.parent.name for f in (ROOT / "lore/characters").glob("*/*.json")}
LIVE = {}
for who, home in json.loads((ROOT / "assets/world/homes.json").read_text())["homes"].items():
    LIVE.setdefault(home["building"], []).append(TRADE.get(who, ""))


def fronts():
    """The walls with fronts, by house: the tables of scripts/tally, which say nothing else that is needed here."""
    source = Path(os.environ.get("ROOFS_STREETS", ROOT / "scripts/tally/streets.py"))
    stand_in, known, walls = types.ModuleType("fronts"), {}, {}
    stand_in.Street = lambda name, middle, walls, **more: types.SimpleNamespace(name=name, walls=walls)
    kept, sys.modules["fronts"] = sys.modules.get("fronts"), stand_in
    exec(compile(source.read_text(), str(source), "exec"), known)
    sys.modules.pop("fronts")
    if kept:
        sys.modules["fronts"] = kept
    for street in known["STREETS"].values():
        for house, edge in street.walls.items():
            walls.setdefault(house.split("/")[0], set()).add(edge)
    return walls


FRONTS = fronts()
# The others with a name in a pack are all built by somebody else.
OWN = set()
for f in (ROOT / "assets/places").glob("*.bin"):
    data = f.read_bytes()
    OWN |= {i for i in HOUSES if i.encode() in data and i not in FRONTS}
MIDDLE = {i: np.mean(b["polygon"], 0) for i, b in HOUSES.items()}


def ordinary(house):
    """The houses that nobody has built by hand: all with a number, and those with a name that still have the plain roof."""
    return len(house["polygon"]) == 4 and (house["id"].startswith("omb_") or house["id"] not in OWN and house["use"] in ("trade", "storage", "industrial", "workshop", "residential", "tavern", "lodging"))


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


def turns(ring):
    """Which edge is which: the two long sides, and the two ends of the ridge."""
    first = np.hypot(*np.subtract(ring[1], ring[0])) <= np.hypot(*np.subtract(ring[2], ring[1]))
    return ({3: -1, 1: 1}, {0: 0, 2: 1}) if first else ({0: -1, 2: 1}, {1: 0, 3: 1})


def roof(house, ring, eave, old=False):
    if house["id"] == "named_gaunt_house":
        return form.lid(ring, eave) if old else form.sunk(house, ring, eave)
    if house["id"] == "named_bonded_warehouse" and not old:
        return form.rows(house, ring, eave, 3)
    if old or not ordinary(house):
        return form.before(house, ring, eave)
    k = form.Roof(ring, eave)
    sides, ends = turns(ring)
    walls = FRONTS.get(house["id"], ())
    return form.plan(
        house, k, LIVE.get(house["id"], ()), sides.get(town.DOORS.get(house["id"]), 0), free(house), house["id"] in OWN,
        {ends[e] for e in walls if e in ends}, {sides[e] for e in walls if e in sides})


def count(k, far=False):
    return sum(len(p["points"]) - 2 for p in k.pieces if not (far and p["small"]))
