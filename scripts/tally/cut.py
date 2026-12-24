"""The fronts along the Cut: what the houses carry out over the banks of the street.

    uv run --no-project --with numpy python scripts/tally/cut.py

prints how much there is of it. No house gets higher: eaves and ridges are those of
`building_verticals` and `add_building_roof` in src/city/mod.rs. Nothing stands on the ground, where
people walk close along the walls. A front counts from the floor of its house, which the game lifts.

In the city that climbs, the houses on the west side lie below the street, behind a wall. Whatever
hangs over it begins a storey higher there, so such a house has a front for each city.
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

from bridge import RED, awning  # noqa: E402
from frame import DARK, LIME, OAK, OLD, Carpenter  # noqa: E402
from kit import Kit, Mason, Side, vec  # noqa: E402
from square import LINEN, SACKING, bundle  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
MIDDLE = -213.5
STOREY = 3.15
WEST = [f"omb_f{n:04}" for n in range(6, 20)]
EAST = [f"omb_f{n:04}" for n in range(37, 49)]
LEVEL, TERRACES = 1, 2
# Over this the game's roofs sail past their walls.
EAVES, VERGE = 0.42, 0.30
CLOTHS = [RED * vec(0.9, 0.8, 0.8), LINEN * 0.9, SACKING * 1.2, vec(0.30, 0.30, 0.29), vec(0.46, 0.36, 0.22)]


class House:
    """A house of the plan, by the wall it has on the street."""

    def __init__(self, plan):
        p = np.array(plan["polygon"], float)
        (x0, z0), (x1, z1) = p.min(0), p.max(0)
        self.id, self.levels, self.use = plan["id"], plan["levels"], plan["use"]
        self.west = (x0 + x1) / 2 < MIDDLE
        self.z, self.wide, self.deep = (z0, z1), z1 - z0, x1 - x0
        self.face = x1 if self.west else x0
        self.eave = self.levels * STOREY + 0.45
        self.rise = min(max(min(self.wide, self.deep) * 0.32 + 0.65, 1.25), 4.2)
        # The ridge goes along the longer side, so the gable is towards the street.
        assert self.wide <= self.deep, self.id
        self.mid = (z0 + z1) / 2
        way = 1 if self.west else -1
        # `u` runs along the street from the middle of the house, and `d` out over the bank.
        self.side = Side((self.face - MIDDLE, 0, self.mid), (0, 0, way), (way, 0, 0))


def houses():
    plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
    by_id = {b["id"]: b for b in plan["buildings"]}
    return [House(by_id[name]) for name in WEST + EAST]


def front(k, h, first, seed):
    """Everything that a house carries, from storey `first` up. A storey is its floor's number."""
    r = np.random.default_rng(seed)
    wood = Carpenter(k, Mason(k))
    s = h.side
    half = h.wide / 2 - 0.06
    top = h.levels
    if first >= top:
        return 0.0
    lime = LIME * r.uniform(0.72, 1.05) * vec(1, r.uniform(0.94, 1.0), r.uniform(0.82, 0.98))
    oak = OLD * r.uniform(0.72, 1.08)
    out = 0.0
    for storey in range(first, top):
        step = r.uniform(0.95, 1.30) if storey == first else r.uniform(0.38, 0.62)
        if out + step > 2.35:
            step = 0.0
        foot = STOREY * storey - 0.14
        head = STOREY * (storey + 1) - 0.14 if storey + 1 < top else h.eave
        wall = s.moved(out)
        if step:
            # Low knees where people walk under them, and long ones higher up.
            drop = 0.62 if storey == 1 else min(1.25, 0.7 + step * 0.45)
            wood.jetty(wall, (-half, half), foot, step, 1.05, base=oak * 0.92, high=0.22, drop=drop)
        out += step
        face = s.moved(out)
        openings(k, wood, h, face, (foot + 0.22, head), half, storey, r, oak, lime)
        for e, way in ((-half, -1), (half, 1)):
            end = Side(s.at(e, 0, 0), s.out, s.along * way)
            wood.framed(end, (0.0, out), (foot + 0.22, head), (), 1.1, base=oak, lime=lime, seed=int(r.integers(90)))
    gable(k, wood, h, half, out, r, oak, lime)
    return out


def openings(k, wood, h, face, y, half, storey, r, oak, lime):
    """A storey of the front: a row of windows, or a great hatch for goods, and braces between."""
    foot, head = y
    tall = head - foot
    count = max(2, round(h.wide / 3.1))
    windows, at = [], []
    hatch = h.use in ("storage", "trade", "workshop", "industrial") and storey == 1 or r.random() < 0.10
    for i in range(count):
        u = -half + 2 * half * (i + 0.5) / count + r.uniform(-0.22, 0.22)
        big = hatch and i == count // 2
        w, high = (1.5, 1.75) if big else (r.choice([0.78, 0.95, 1.15]), r.choice([1.05, 1.25]))
        high = min(high, tall - 1.05)
        if high < 0.6:
            continue
        kind = "open" if big else r.choice(["lattice", "half", "lattice", "open"], p=[0.45, 0.25, 0.15, 0.15])
        windows.append((u, foot + (0.55 if big else 0.95), w, high, kind))
        at.append((u - w / 2, u + w / 2))
    braces = []
    edges = [-half, *(e for pair in at for e in pair), half]
    for a, b in zip(edges[::2], edges[1::2]):
        if b - a > 1.0 and r.random() < 0.75:
            lo, hi = a + 0.22, b - 0.22
            hi = min(hi, lo + 1.15)
            braces.append((lo, foot + 0.25, hi, head - 0.25) if r.random() < 0.5 else (hi, foot + 0.25, lo, head - 0.25))
            if r.random() < 0.35:
                x0, y0, x1, y1 = braces[-1]
                braces.append((x1, y0, x0, y1))
    wood.framed(face, (-half, half), (foot, head), windows, 1.15, mid=foot + 0.88 if r.random() < 0.7 else None, braces=braces, base=oak, lime=lime, seed=int(r.integers(90)))


def gable(k, wood, h, half, out, r, oak, lime):
    """The gable of the house, moved out with its roof."""
    s = h.side
    face = s.moved(out)
    peak = h.eave + h.rise
    slope = h.rise / (h.wide / 2)
    k.plaster.brush, k.plaster.shift = lime * 0.92, r.uniform(0, 1, 2)
    rows = 5
    for i in range(rows):
        y0, y1 = h.eave + h.rise * i / rows, h.eave + h.rise * (i + 1) / rows
        a, b = half * (1 - i / rows), half * (1 - (i + 1) / rows)
        ring = [(-a, y0), (a, y0), (b, y1), (-b, y1)] if b > 0.02 else [(-a, y0), (a, y0), (0, y1)]
        k.plaster.face([face.at(u, y, -0.055) for u, y in ring], s.out, [(u, -y) for u, y in ring])
    wood.stud(face, 0, (h.eave, peak - 0.25), 0.17, 0.16, oak)
    for way in (-1, 1):
        wood.brace(face, (way * half, h.eave + 0.05), (0, peak - 0.06), 0.2, 0.17, oak, 0.01)
        for t in (0.36, 0.68):
            wood.stud(face, way * half * t, (h.eave, peak - slope * half * t - 0.12), 0.15, 0.15, oak)
        wood.brace(face, (way * half * 0.66, h.eave + 0.08), (way * half * 0.1, h.eave + h.rise * 0.55), 0.13, 0.12, oak, -0.01)
        # The tiles go on from the roof behind, at its own pitch.
        e = way * (h.wide / 2 + EAVES)
        low = h.eave - EAVES * slope
        near, far = out + 0.55, VERGE - 0.12
        a, b = s.at(e, low + 0.05, near), s.at(e, low + 0.05, far)
        wood.slope(a, b, s.at(0, peak + 0.05, far), s.at(0, peak + 0.05, near), sag=0.02, seed=int(r.integers(90)), verge="l")
        wood.brace(face.moved(0.42), (e, low - 0.06), (0, peak - 0.05), 0.2, 0.05, oak * 0.9)
    wood.ridge(s.at(0, peak + 0.07, out + 0.55), s.at(0, peak + 0.07, VERGE - 0.12), sag=0.02)


def arm(k, h, u, out, high, low, r):
    """A beam out over the street with a load that has stopped on its way up."""
    s = h.side
    reach = r.uniform(3.9, 4.8)
    k.beam(s.at(u, high, -0.6), s.at(u, high + 0.45, reach), 0.24, 0.28, OAK * 0.85, chip=0.025, cut=1.4)
    k.beam(s.at(u, high - 1.7, out + 0.05), s.at(u, high + 0.10, reach * 0.62), 0.16, 0.18, OAK * 0.8, chip=0.016)
    tip = s.frame(u, high + 0.28, reach - 0.3)
    k.pulley(tip, 0.19, OLD * 0.8)
    size = (r.uniform(0.95, 1.2), r.uniform(0.6, 0.75), r.uniform(0.8, 0.95))
    load = s.frame(u, low, reach - 0.3)
    bundle(k, load, size, SACKING * r.uniform(0.9, 1.3), int(r.integers(900)))
    knot = load.at(0, size[1] + 0.85, 0)
    for a in (-1, 1):
        for b in (-1, 1):
            k.rope([knot, load.at(a * size[0] * 0.5, size[1] * 0.92, b * size[2] * 0.5), load.at(a * size[0] * 0.5, 0.04, b * size[2] * 0.5)], 0.018)
    k.rope([tip.at(0, -0.3, 0), knot], 0.024)
    k.rope([tip.at(0, -0.1, -0.15), s.at(u, high - 0.9, out + 0.1)], 0.018, slack=0.1)


def ground():
    """How high the bank of the street lies over the floor of each house in the city that climbs, at
    the most: under what hangs over it (`reach`), and out to the middle of the bank (`street`)."""
    return json.loads((Path(__file__).resolve().parent / "cut_ground.json").read_text())


def build():
    """For each house its fronts: (house, cities, meshes by material)."""
    under = ground()
    made = []
    for n, h in enumerate(houses()):
        street = under[h.id]
        starts = {LEVEL: 1, TERRACES: 1 if street["reach"] < 0.45 else 2}
        for first in sorted(set(starts.values())):
            cities = sum(city for city, start in starts.items() if start == first)
            k = Kit(4000 + n)
            out = front(k, h, first, 700 + n)
            r = np.random.default_rng(900 + n)
            # Cloths hang from the wall under the front, where it begins low.
            if first == 1 and h.use != "residential":
                wide = h.wide * r.uniform(0.35, 0.6)
                u = r.uniform(-1, 1) * (h.wide / 2 - wide / 2 - 0.4)
                awning(k, h.side.moved(0.02), u - wide / 2, u + wide / 2, 2.98, 2.62, r.uniform(1.7, 2.2), CLOTHS[int(r.integers(len(CLOTHS)))])
            if h.levels >= 3 and (h.use in ("trade", "workshop", "storage") or n % 4 == 1):
                over = max(street["street"], 0.0) if cities & TERRACES else 0.28
                high = h.eave - 0.9
                low = max(over + 3.6, high - 3.4)
                if high - low > 2.0:
                    arm(k, h, r.uniform(-0.25, 0.25) * h.wide, out, high, low, r)
            made.append((h, cities, {name.rstrip("_"): b.arrays() for name, b in k.batches.items() if b.i}))
    return made


if __name__ == "__main__":
    whole = 0
    for h, cities, meshes in build():
        count = sum(len(a["i"]) for a in meshes.values())
        whole += count
        low = min(a["p"][:, 1].min() for a in meshes.values()) if meshes else 0
        far = max(abs(a["p"][:, 0] + MIDDLE - h.face).max() for a in meshes.values()) if meshes else 0
        print(f"{h.id} {'V' if h.west else 'O'} z {h.mid:7.1f} {h.wide:5.1f} x {h.deep:4.1f} m, {h.levels} floors, cities {cities}: {count:6} triangles, lowest {low:.2f}, out {far:.1f}")
    print("all", whole)
