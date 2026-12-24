# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "scikit-image", "scipy==1.18.1", "pillow"]
# ///
"""Say what lies where between the houses, for `street_ground.wgsl`.

    uv run --script scripts/gator/mask.py [--check] [--png DIRECTORY]

Writes `assets/city/streets_level.ktx2` and `streets_terraces.ktx2` from the plan of the
city, the doors in `navigation.json` and the walls between the terraces. Run it after a change
to any of them. It moves nothing: no height, node or solid is read or written.

A picture has one pixel to every half metre. X goes to the right and Z down, from CORNER.

* red: how far it is to the nearest wall of a house or a terrace, up to WALL_M.
* green: how far it is to the edge of the cobbled street, SIDE_M to either side. Less than a half
  is in the street.
* blue: how much of the ground is laid with stone. All of it is, from a street or a square to
  the houses along it, in the lanes between them and on the paths that people take. The rest of
  the yards is bare earth.
* opacity: whether that stone is cobbles or flags. Less than a half is flags, FLAG_M to either side
  of the joint between the two. Flags lie before the doors and round the squares.
"""
import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
from scipy import ndimage
from skimage.graph import MCP_Geometric

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/gator"))
sys.dont_write_bytecode = True
from paint import ktx2  # noqa: E402

F = np.float32
CORNER, SIZE, PIXEL_M = (-408.0, -504.0), (1600, 1792), 0.5
WALL_M, SIDE_M, FLAG_M = 4.0, 4.0, 2.0
# So far from a street or a square the stone goes on in open ground, and there it is all gone.
STONE_M, EARTH_M = 5.5, 9.0
# Half the breadth of a path that people walk between the houses. It is worth so many metres
# less than a street, so its stone ends sooner.
PATH_M, PATH_WORTH_M = 0.9, 4.6
# A door has flags so far to each side of its middle, and so far out.
DOOR_M = (1.35, 1.5)
# In front of a shop they lie along the whole wall.
SHOPS, SHOP_OUT_M = {"trade", "tavern", "lodging", "guild", "civic"}, 1.25
CUT_X, CUT_KERB_M, CUT_BANKS = -213.5, 5.0, (-225.2, -201.8)
# Passable below, as PASSABLE in src/city/street_ground.rs.
OVERHEAD = {"named_malt_house", "named_chain_bridge", "named_tally_bridge", "named_eel_bridge"}
# The cobbles that are left out between the terraces: NO_COBBLES in src/city/terrain_trial/land.rs.
NO_COBBLES = [
    [(-75.3, 184.0), (-73.9, 182.4), (-72.2, 182.2), (-69.6, 179.8), (-43.4, 203.9), (-47.7, 208.6)],
    [(-85.54, 193.9), (-84.66, 192.7), (-51.41, 216.9), (-52.29, 218.1)],
    [(-3.6, 153.4), (3.6, 153.4), (3.6, 157.0), (-3.6, 157.0)],
]


class Field:
    """Distances over the whole picture, each worked out only near what it is to."""

    def __init__(self, most):
        self.d, self.most = np.full(SIZE, most, F), most

    def window(self, points, reach):
        lo = np.floor((np.min(points, 0) - reach - CORNER) / PIXEL_M).astype(int)
        hi = np.ceil((np.max(points, 0) + reach - CORNER) / PIXEL_M).astype(int) + 1
        lo, hi = np.clip(lo, 0, SIZE), np.clip(hi, 0, SIZE)
        i, j = (np.arange(lo[k], hi[k]) for k in (0, 1))
        x = (CORNER[0] + (i + 0.5) * PIXEL_M)[:, None]
        z = (CORNER[1] + (j + 0.5) * PIXEL_M)[None]
        return (slice(lo[0], hi[0]), slice(lo[1], hi[1])), x, z

    def nearer(self, box, d):
        self.d[box] = np.minimum(self.d[box], d)

    def line(self, a, b, half):
        """A road or a wall, with round ends."""
        box, x, z = self.window([a, b], half + self.most)
        self.nearer(box, to_line(x, z, a, b) - half)

    def ring(self, ring):
        """The inside of a ring counts as less than nothing."""
        box, x, z = self.window(ring, self.most)
        self.nearer(box, to_ring(x, z, ring))


def to_line(x, z, a, b):
    ex, ez = b[0] - a[0], b[1] - a[1]
    t = np.clip(((x - a[0]) * ex + (z - a[1]) * ez) / max(ex * ex + ez * ez, 1e-9), 0, 1)
    return np.hypot(x - a[0] - t * ex, z - a[1] - t * ez)


def to_ring(x, z, ring):
    d, inside = np.inf, np.zeros(np.broadcast(x, z).shape, bool)
    for a, b in zip(ring, [*ring[1:], ring[0]]):
        d = np.minimum(d, to_line(x, z, a, b))
        if a[1] != b[1]:
            crosses = (a[1] > z) != (b[1] > z)
            inside ^= crosses & (x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0])
    return np.where(inside, -d, d)


def step(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def way(costs, start, most):
    """How far it is on foot from where `start` is a number, round what costs less than nothing."""
    # Shut off by a frame, and begun with what each place starts with.
    ends = np.argwhere(np.isfinite(start))
    found = MCP_Geometric(costs.astype(np.float64) * PIXEL_M, fully_connected=True)
    out = np.full(SIZE, most, F)
    for value in np.unique(start[np.isfinite(start)]):
        here = ends[start[tuple(ends.T)] == value]
        cost, _ = found.find_costs(here)
        out = np.minimum(out, np.where(np.isfinite(cost), cost + value, most).astype(F))
    return out


def town(terraced):
    plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
    doors = {d["building"]: d["edge"] for d in json.loads((ROOT / "assets/world/navigation.json").read_text())["doors"]}

    wall, street, square, lane = Field(8.0), Field(8.0), Field(8.0), Field(8.0)
    for house in plan["buildings"]:
        if house["id"] not in OVERHEAD:
            wall.ring(house["polygon"])
    houses = wall.d < 0
    if terraced:
        rows = (ROOT / "crates/cathedral-sim/src/terrain/walls.tsv").read_text().splitlines()[1:]
        for row in rows:
            line = [tuple(map(float, p.split(","))) for p in row.split("\t")]
            for a, b in zip(line, line[1:]):
                wall.line(a, b, 0.25)
    for road in plan["roads"]:
        if road["tier"] == "cut":
            continue
        for a, b in zip(road["points"], road["points"][1:]):
            (lane if road["tier"] == "wall_lane" else street).line(a, b, road["width_m"] / 2)
    for site in plan["sites"]:
        if site["kind"] in ("square", "monument", "precinct"):
            square.ring(site["polygon"])
    square.ring([(CUT_BANKS[0], -422.0), (CUT_BANKS[1], -422.0), (CUT_BANKS[1], 325.5), (CUT_BANKS[0], 325.5)])
    cobbles = np.minimum(street.d, lane.d)
    if terraced:
        for ring in NO_COBBLES:
            box, x, z = street.window(ring, 1.0)
            out = -to_ring(x, z, ring)
            street.d[box], cobbles[box] = np.maximum(street.d[box], out), np.maximum(cobbles[box], out)

    # Where people walk between the houses there is a path, and a step to every door.
    folder = "world/terraces" if terraced else "world"
    graph = json.loads((ROOT / "assets" / folder / "navigation.json").read_text())
    path = Field(3.0)
    for a, b, *_ in graph["edges"]:
        path.line(graph["nodes"][a], graph["nodes"][b], PATH_M)

    # The stone goes on along the houses and through narrow lanes, and less far in the open.
    free = np.where(wall.d > 0.05, 0.5 + 0.5 * step(wall.d, 0.8, 3.2), -1.0)
    start = np.full(SIZE, np.nan)
    start[path.d < 0] = PATH_WORTH_M
    start[lane.d < 0] = 4.0         # the lanes inside the town wall are half earth
    start[street.d < 0] = 0.0
    from_street = way(free, start, 14.0)
    start = np.full(SIZE, np.nan)
    start[square.d < 0] = 0.0
    from_square = way(free, start, 14.0)
    stone = 1 - step(np.minimum(from_street, from_square), STONE_M, EARTH_M)
    outside = Field(3.0)
    outside.d[:] = to_ring(*np.meshgrid(CORNER[0] + (np.arange(SIZE[0]) + 0.5) * PIXEL_M,
                                       CORNER[1] + (np.arange(SIZE[1]) + 0.5) * PIXEL_M, indexing="ij"),
                           plan["wall_polygon_xz"])
    stone *= 1 - step(outside.d, 0.0, 6.0)
    # What nobody walks on takes the stone of its neighbours, so that it goes to the wall itself.
    beside = ndimage.distance_transform_edt(wall.d <= 0.05, return_distances=False, return_indices=True)
    stone = ndimage.gaussian_filter(stone[tuple(beside)], 0.8)

    flags = Field(4.0)
    for house in plan["buildings"]:
        edge = doors.get(house["id"])
        if edge is None or house["id"] in OVERHEAD:
            continue
        ring = np.array(house["polygon"], float)
        a, b = ring[edge], ring[(edge + 1) % len(ring)]
        long = np.hypot(*(b - a))
        along = (b - a) / long
        out = np.array([along[1], -along[0]])
        if np.sum(ring[:, 0] * np.roll(ring[:, 1], -1) - np.roll(ring[:, 0], -1) * ring[:, 1]) < 0:
            out = -out
        middle = (a + b) / 2
        side, far = DOOR_M
        pads = [(min(side, long / 2), far)]
        if house["use"] in SHOPS:
            pads.append((long / 2 + 0.3, SHOP_OUT_M))
        for side, far in pads:
            flags.ring([tuple(middle + along * s + out * o) for s, o in
                        ((-side, -0.6), (side, -0.6), (side, far), (-side, far))])
    # Between a street and a square the joint lies midway. In the street itself there are no flags.
    apart = (from_square - from_street)[tuple(beside)]
    flag = np.maximum(np.minimum(flags.d, apart), -street.d - 0.1)
    return dict(wall=wall.d, street=cobbles, stone=stone, flag=flag, houses=houses)


def picture(made):
    share = lambda v, most: np.clip(v / (2 * most) + 0.5, 0, 1)
    planes = [np.clip(made["wall"] / WALL_M, 0, 1), share(made["street"], SIDE_M), np.clip(made["stone"], 0, 1),
              share(made["flag"], FLAG_M)]
    return np.uint8(np.stack(planes, -1).transpose(1, 0, 2) * 255 + 0.5)


def show(made, path):
    """The same for people: cobbles dark, flags light, earth brown and houses black."""
    from PIL import Image
    stone, flag = made["stone"][..., None], made["flag"][..., None] < 0
    rgb = np.where(flag, np.array([176, 160, 132]), np.array([112, 108, 104]))
    rgb = np.where(made["street"][..., None] < 0, np.array([84, 84, 92]), rgb) * stone + np.array([126, 88, 48]) * (1 - stone)
    rgb = np.where(made["houses"][..., None], 0, rgb)
    Image.fromarray(np.uint8(rgb.transpose(1, 0, 2))).save(path)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--check", action="store_true", help="compare with the files, write nothing")
    p.add_argument("--png", type=Path, help="write pictures for people here too")
    a = p.parse_args()
    same = True
    for name, terraced in (("level", False), ("terraces", True)):
        made = town(terraced)
        out = picture(made)
        open_ = ~made["houses"] & (made["stone"] > 0)
        print(name, out.shape, "stone", round(float((made["stone"] * ~made["houses"]).sum() * PIXEL_M**2)), "m2, of it flags",
              round(float(((made["flag"] < 0) & open_).sum() * PIXEL_M**2)), "sha", hashlib.sha256(out.tobytes()).hexdigest()[:16])
        if a.png:
            from PIL import Image
            a.png.mkdir(parents=True, exist_ok=True)
            np.save(a.png / f"streets_{name}.npy", out)
            show(made, a.png / f"streets_{name}.png")
        path = ROOT / f"assets/city/streets_{name}.ktx2"
        made = ktx2([out], False)
        if a.check:
            same &= path.exists() and path.read_bytes() == made
        else:
            path.write_bytes(made)
            print(path.name, len(made))
    if not same:
        sys.exit("the streets in assets/city are not those of the plan: run scripts/gator/mask.py")


if __name__ == "__main__":
    main()
