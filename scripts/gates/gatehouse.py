"""The gates as the game gets them: the masonry, that stands, and the leaves, the grates and the bar, that move.

    uv run --no-project --with numpy python scripts/gates/gatehouse.py

counts the triangles of every gate, close by and from afar.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True

import afar  # noqa: E402
import parts  # noqa: E402
import harne  # noqa: E402
import river  # noqa: E402
import stone  # noqa: E402
import wool  # noqa: E402
from parts import ROOT, Carpenter, Mason, Works  # noqa: E402

sys.path.append(str(ROOT / "scripts/gator"))
import town  # noqa: E402

# Those that the game has, and those that are only drawn yet.
GATES = {gate.GATE.name: gate for gate in (river, stone, wool, harne)}
DRAFTS = {}
ALL = GATES | DRAFTS
HOUSES = {b["id"]: b for b in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["buildings"]}


def outline(gate, name):
    """A tower in the plan of the gate."""
    c, s = (round(float(f(np.radians(gate.turn))), 9) for f in (np.cos, np.sin))
    ring = [(x - gate.middle[0], z - gate.middle[1]) for x, z in HOUSES[name]["polygon"]]
    return [(x * c - z * s, x * s + z * c) for x, z in ring]


def openings(gate):
    """The windows and the doors that the city hangs in the towers, by tower and side. And the window in the north side of
    the passage, before the leaves: as (x, y, wide, high)."""
    out = {"hatch": []}
    for name in gate.towers:
        rows = town.openings(HOUSES[name], town.DOORS.get(name), gate.tower_eave)
        out[name] = [[(o["at"], o["y"], o["w"], o["h"], o["kind"]) for o in row] for row in rows]
        ring = outline(gate, name)
        for e, row in enumerate(out[name]):
            a, b = np.array(ring[e]), np.array(ring[(e + 1) % 4])
            if max(abs(a[1] - gate.half), abs(b[1] - gate.half)) < 1e-6:
                x = lambda u: float(a[0] + np.sign(b[0] - a[0]) * u)
                out["hatch"] += [(x(u), y, w, h) for u, y, w, h, kind in row if kind == "window" and y < 3 and -gate.deep < x(u) < gate.rebate]
    return out


def flues(name):
    """Where smoke comes out, if somebody has a fire on the wall."""
    return getattr(ALL[name], "flues", lambda gate: [])(ALL[name].GATE)


def made(k):
    return {name: b.arrays() for name, b in k.batches.items() if b.i}


def build(name):
    """By part: its meshes by material. What begins with `~` is for whoever is far away."""
    own = ALL[name]
    gate, holes = own.GATE, openings(own.GATE)
    city = [holes[tower] for tower in own.GATE.towers]
    # What the gate has of its own beside the windows of the city.
    for tower, more in getattr(own, "holes", lambda gate, rings: {})(gate, {tower: outline(gate, tower) for tower in gate.towers}).items():
        holes[tower] = [row + extra for row, extra in zip(holes[tower], more)]
    rings = [outline(gate, tower) for tower in gate.towers]
    count, out = {}, {}

    def part(what, *makes, seed=0):
        k = Works(gate.seed + seed)
        for label, make in makes:
            before = sum(len(b.i) for b in k.batches.values())
            make(k)
            count[f"{what} {label}"] = sum(len(b.i) for b in k.batches.values()) - before
        return made(k)

    wood = lambda k: Carpenter(k, Mason(k))
    held = parts.Gate(**{**gate.__dict__, "towers": tuple(zip(gate.towers, rings))})
    out["stone"] = part(
        "stone",
        ("arches", lambda k: parts.arches(k, gate, own.FIRES)), ("store", lambda k: getattr(own, "store", parts.store)(k, gate, wood(k))), ("towers", lambda k: parts.towers(k, held, holes)),
        ("sill", lambda k: parts.sill(k, gate)), ("own", lambda k: own.own(k, gate, holes)), *((("slots", lambda k: parts.slots(k, gate)),) if gate.bar else ()),
        *((("slot", lambda k: parts.slot(k, gate, holes["hatch"])),) if gate.grate else ()), *((("more", lambda k: own.more(k, gate)),) if hasattr(own, "more") else ()),
    )
    for finish in filter(None, (getattr(own, "finish", None),)):
        finish(gate, out["stone"])
    more = getattr(own, "own_afar", None)
    far = part("~stone", ("arches", lambda k: afar.masonry(k, gate)), ("store", lambda k: getattr(own, "store_afar", afar.store)(k, gate)), ("towers", lambda k: afar.towers(k, gate, rings, city)),
               *((("own", lambda k: more(k, gate)),) if more else ()))
    if hasattr(own, "finish"):
        own.finish(gate, far, afar=True)
    out["stone"] |= {"~" + m: a for m, a in far.items()}
    if gate.leaves:
        for side, label in ((1, "south"), (-1, "north")):
            more = getattr(own, "leaf", lambda k, gate, side: None)
            out[label] = part(label, ("leaf", lambda k: parts.leaf(k, gate, side, side == 1)), ("more", lambda k: more(k, gate, side)), seed=70 + side)
            if hasattr(own, "finish"):
                own.finish(gate, out[label], moving=True)
            far = part("~" + label, ("leaf", lambda k: afar.leaf(k, gate, side)))
            if hasattr(own, "finish"):
                own.finish(gate, far, moving=True, afar=True)
            out[label] |= {"~" + m: a for m, a in far.items()}
    if gate.grate:
        more = getattr(own, "caught", lambda k, gate: None)
        out["grate"] = part("grate", ("grate", lambda k: parts.portcullis(k, gate)), ("more", lambda k: more(k, gate)), seed=80)
        out["grate"] |= {"~" + m: a for m, a in part("~grate", ("grate", lambda k: afar.portcullis(k, gate))).items()}
    if gate.bar:
        out["bar"] = part("bar", ("bar", lambda k: parts.bar(k, gate, own.LOCKED)), seed=99)
        out["bar"] |= {"~" + m: a for m, a in part("~bar", ("bar", lambda k: afar.bar(k, gate))).items()}
    return out, count


if __name__ == "__main__":
    for name in ALL:
        meshes, count = build(name)
        for mark in ("", "~"):
            own = {what: n for what, n in count.items() if what.startswith("~") == bool(mark)}
            print(name, "afar" if mark else "near", sum(own.values()), own)
        print("  by material", {f"{part} {m}": len(a["i"]) for part, all_ in meshes.items() for m, a in all_.items() if not m.startswith("~")})
        print("  hatch", openings(ALL[name].GATE)["hatch"])
