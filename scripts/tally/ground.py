# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "scipy", "shapely"]
# ///
"""Measure the ground before the walls of a street, in the city that climbs.

    uv run scripts/tally/ground.py the_cut

writes `ground/STREET.json` for `fronts.py`, with heights over the floor of each house: the highest
ground close to the wall, as far out as an awning goes and to the wall on the other side, the ground at
the foot of the wall from end to end, and the ground from side to side where something goes over the
street. It is the ground that the game has (`scripts/terrain`), with the bank of the street on it.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "terrain")]
sys.dont_write_bytecode = True

import make_city_ground as terrain  # noqa: E402
import streets  # noqa: E402
import ways  # noqa: E402
from fronts import House  # noqa: E402

ROOT = HERE.parents[1]


def main(name):
    street = streets.STREETS[name]
    field = terrain.Ground(terrain.OUT, (726, 832), (-368.0, -484.0))
    plan = {b["id"]: b for b in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["buildings"]}
    lifts = dict(line.split("\t")[:2] for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])
    doors = {(d["building"], d["edge"]) for d in json.loads((ROOT / "assets/world/navigation.json").read_text())["doors"]}
    street.land = {name: None for name in street.houses}
    made = {h.id: h for h in (House(street, plan[name.split("/")[0]], edge) for name, edge in street.houses.items())}
    # The bank is that of the plan, and the carts go between the two.
    bank = street.bank - 0.03
    out = {}
    for h in made.values():
        s, lift = h.side, float(lifts[h.house])
        width = street.width

        def high(u, d):
            """The ground over the floor of the house, at places along the wall and out from it."""
            at = [(s.at(a, 0, b)[0] + street.middle[0], s.at(a, 0, b)[2] + street.middle[1]) for a, b in zip(u, d)]
            return np.array(field.heights(at)) + np.where(np.abs(np.array(d) - width / 2) < street.carts[0], 0.0, bank) - lift

        def top(far):
            u, d = np.meshgrid(np.arange(-h.wide / 2 + 0.1, h.wide / 2 - 0.05, 0.5), np.arange(0.25, far + 0.01, 0.25))
            return round(max(street.bank, float(high(u.ravel(), d.ravel()).max())), 2)

        u = np.linspace(-h.wide / 2 + 0.1, h.wide / 2 - 0.1, 9)
        out[h.id] = dict(
            lift=lift, reach=top(min(2.9, width / 2, street.close.get(h.id, 9.0))), cloth=top(min(3.9, width / 2, street.close.get(h.id, 9.0))), street=top(min(8.0, width - 0.3)),
            door=(h.house, h.edge) in doors, foot=[round(float(y), 2) for y in high(u, [0.45] * 9)], over=[],
        )
        if h.id in street.own:
            us, ds = np.arange(-h.wide / 2 - 0.5, h.wide / 2 + 0.51, 0.5), np.arange(0.25, 6.6, 0.5)
            out[h.id]["yard"] = dict(u=[round(float(u), 2) for u in us], d=[round(float(d), 2) for d in ds], h=[[round(float(y), 2) for y in high([u] * len(ds), ds)] for u in us])
        places = [street.bridge[2]] if street.bridge and h.id == street.bridge[0] else []
        for place in places + [shore[2] for shore in [*street.shores, *(row[1:] for row in street.spanned)] if shore[0] == h.id]:
            d = np.arange(0.2, width - 0.1, 0.5)
            along = h.along(place)
            line = np.max([high([along + e] * len(d), d) for e in (-1.2, 0.0, 1.2)], 0)
            out[h.id]["over"].append(dict(along=round(along, 3), out=[round(float(x), 2) for x in d], high=[round(float(y), 2) for y in line]))
        print(h.id, {k: out[h.id][k] for k in ("reach", "cloth", "street", "door")}, out[h.id]["foot"])
    if street.site:
        # Of a place that lies between the houses, all of it, every metre and over the sea.
        x0, x1, z0, z1 = street.site
        xs, zs = np.arange(x0, x1 + 0.5), np.arange(z0, z1 + 0.5)
        high = np.array(field.heights([(x, z) for x in xs for z in zs])).reshape(len(xs), len(zs))
        out["site"] = dict(x0=x0, z0=z0, h=[[round(float(y), 3) for y in row] for row in high])
    # Under what the workshops have put out.
    if street.stands:
        out["stands"] = []
        for name_, u, d, *_ in street.stands:
            s = made[name_].side
            x, _, z = s.at(u, 0, d)
            at = [(x + street.middle[0] + e, z + street.middle[1] + f) for e in (-0.3, 0, 0.3) for f in (-0.3, 0, 0.3)]
            out["stands"].append(round(float(np.mean(field.heights(at)) + bank - out[name_]["lift"]), 2))
    # The floors of the workshops: over the land in them, and no more than a step over the street.
    if street.works:
        out["works"] = {}
        for name_, rooms in street.works.items():
            s, floors = made[name_].side, []
            for u, half, *_ in rooms:
                def land(us, ds):
                    at = [s.at(a, 0, b) for a in us for b in ds]
                    return np.array(field.heights([(x + street.middle[0], z + street.middle[1]) for x, _, z in at])) + bank - out[name_]["lift"]

                within = land(np.linspace(u - half - 0.3, u + half + 0.3, 7), np.arange(-1.6, 0.1, 0.2)).max()
                floors.append(round(float(min(within + 0.02, land((u - half, u, u + half), (0.3,)).min() + 0.17)), 3))
            out["works"][name_] = floors
        print("works", out["works"])
    # The wall of the terrace that carries the house of a hoist.
    if street.hoists:
        import lane
        h = made[next(iter(street.hoists))]
        a, b = (np.array(q, float) for q in lane.CROWN)
        side = np.array((-(b - a)[1], (b - a)[0])) / np.linalg.norm(b - a)
        out["crown"] = [[round(h.along(p), 3), round(max(float(field.heights([tuple(p + side * e)])[0]) for e in (-0.8, 0.8)) - out[h.id]["lift"], 2)] for p in (a + (b - a) * t for t in np.linspace(0, 1, 9))]
        print("crown", out["crown"])
    # The covered ways of the city from one of these houses to another.
    roads = [r for r in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["roads"] if r["id"] == (street.road or name)]
    found = [w for road in roads for w in ways.over(road, list(plan.values())) if set(w["homes"]) <= set(made)]
    if found:
        out["ways"] = found
        print("ways", found)
    (HERE / "ground").mkdir(exist_ok=True)
    (HERE / f"ground/{name}.json").write_text(json.dumps(out, indent=1) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
