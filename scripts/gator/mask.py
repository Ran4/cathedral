# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "scikit-image", "scipy==1.18.1", "pillow"]
# ///
"""Say what lies where between the houses, for `street_ground.wgsl`.

    uv run --script scripts/gator/mask.py [--check] [--png DIRECTORY]
    uv run --script scripts/gator/mask.py --plots

Writes `assets/city/streets_level.ktx2` and `streets_terraces.ktx2` from the plan of the
city, the doors in `navigation.json` and the walls between the terraces. Run it after a change
to any of them. It moves nothing: no height, node or solid is read or written.

A picture has one pixel to every half metre. X goes to the right and Z down, from CORNER.

* red: how far it is to the nearest wall of a house or a terrace, up to WALL_M.
* green: how far it is to the edge of the cobbled street, SIDE_M to either side. Less than a half
  is in the street.
* blue: how much of the ground is laid with stone. All of it is, from a street or a square to
  the houses along it, in the lanes between them and on the paths that people take. The rest of
  the yards and the land outside the town wall are bare earth, a fifth. Nothing at all says that
  another place has its own ground there, see `calm`.
* opacity: whether that stone is cobbles or flags. Less than a half is flags, FLAG_M to either side
  of the joint between the two. Flags lie before the doors and round the squares.

A second layer has the traffic:

* red: how far it is to the middle of the way that a wagon takes, up to WAY_M. The two cities have
  their own ways, from `round/cart_road.rs` in the simulation.
* green: how worn that way is: most in a tight bend, and least on a square, where the wheels do not go
  in one track. Where no wagon comes near, it says instead that this is open ground (`plots.tsv`): half is
  ground where no water stands, and all is dug.
* blue: where the ground is trodden to dark earth, before the great doors along the Cut.
* opacity: how far it is to the edge of Tanners' Slip, SLIP_M to either side. Less than a half is in it.
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

import numpy as np
from scipy import ndimage
from skimage.graph import MCP_Geometric

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/gator"))
sys.dont_write_bytecode = True
import plots  # noqa: E402
from laid import laid  # noqa: E402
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
WAY_M = 4.0
SLIP_M = 2.0
# From so far away nobody sees the ruts of a way, and how worn it is says nothing. What open ground is then.
RUTLESS, NO_WATER, DUG = 0.93, 0.5, 1.0
# How far to each side of its line open ground goes over into what lies beside it.
PLOT_EDGE_M = 0.35
# So worn is the way of the wagons on a square and in a straight street. It is worn most for some metres
# where they turn sharply, for there the wheels scrape.
ON_SQUARE, STRAIGHT, BEND_M, SCRAPED_M = 0.50, 0.85, 6.0, 5.0
# The runs of both wagons as `ways` in round/cart_road.rs has them: from where, by which bends and
# to where. The city that climbs has bends of its own where there are some.
STAND = (-214.0, 68.0)
RUNS = [("The Wool Gate", "WOOL_LOFTS", "Seven Lofts"), ("The Stone Gate", "STONE_LOFTS", "Seven Lofts"),
        ("The Stone Gate", "STONE_TALLAGE", STAND), (STAND, "TALLAGE_TURN", (-212.0, 83.0)),
        ("Seven Lofts", "LOFTS_DRAPERS", "The Draper's Reach"), ("The Draper's Reach", "DRAPERS_WOOL", "The Wool Gate"),
        ("The Draper's Reach", "DRAPERS_STONE", "The Stone Gate")]
# Through a gate they go straight, and a metre inside it they turn to their first bend (`days` there). The
# way goes on to where the ruts of the road outside have begun: WALL_OPENINGS in src/city/mod.rs and five
# metres out.
THROUGH = {"The Wool Gate": ((0.0, -1.0), (-24.5, 362.0)), "The Stone Gate": ((-1.0, 0.0), (351.5, 94.5))}
# The gates and the stalls along the Cut, from and to in Z, west and east, and how far out from the
# wall they have trodden the bank. The great gates have the most of it.
CUT_DOORS = [[(-9.8, -2.0), (-22.0, -18.6), (-15.2, -11.8), (-40.2, -32.1), (-49.3, -42.3), (-58.6, -53.4), (-69.9, -62.1),
              (-102.9, -96.6), (-115.1, -107.2), (-124.0, -117.6), (-137.2, -128.0), (-151.5, -139.7), (-164.7, -154.1),
              (114.3, 118.2), (127.2, 131.9), (137.7, 144.6), (147.1, 158.9), (161.3, 170.4)],
             [(-32.8, -25.8), (-43.2, -34.6), (-53.6, -46.9), (-66.3, -56.1), (-76.7, -69.3), (-86.1, -79.5), (-95.3, -88.4),
              (-100.7, -97.4), (-119.6, -111.2), (-133.3, -129.7), (-143.5, -136.1), (-170.8, -159.9),
              (110.1, 114.2), (115.2, 118.9), (121.0, 129.9), (133.7, 138.5), (141.2, 143.0), (148.5, 156.6), (159.0, 165.0),
              (167.4, 178.8)]]
GREAT_DOORS = [(-68.4, -113.6, 165.8), (-137.6, -48.4, 128.4)]
# In the lane west of the Cut, north of here, people go close along the wall.
DOOR_OUT_M, GREAT_OUT_M, LANE_OUT_M, LANE_FROM_Z = 1.5, 2.6, 1.0, 105.0
# The gates and stalls of three streets in the east, in doors.tsv: how far out the street is trodden before each
# and how much. These are streets of cobbles, and people go in the middle of them.
DOORS = {"great": (1.7, 0.95), "gate": (0.9, 0.6), "stall": (1.1, 0.7)}
# What falls from the loads under the hoists of the Cut, so far round each.
SPILLS, SPILL_M = [(-206.9, 109.8), (-206.9, 140.9), (-206.9, 147.7), (-206.9, 169.9)], 0.8
# Tanners' Slip is laid with large slabs from wall to wall, and is dry (src/city/tanners.rs). The way round it.
SLIP = [(-253.7, -192.3), (-256.9, -186.9), (-261.5, -186.9), (-265.0, -189.0), (-264.6, -189.7), (-272.0, -194.1),
        (-271.1, -195.5), (-273.1, -196.7), (-273.8, -195.6), (-281.5, -200.2), (-280.9, -201.2), (-294.1, -209.1),
        (-297.9, -206.0), (-303.4, -206.0), (-303.4, -239.2), (-296.3, -238.4), (-295.9, -238.2), (-295.3, -234.0),
        (-292.7, -234.4), (-291.4, -225.1), (-293.8, -224.5), (-292.7, -216.6), (-287.0, -217.4), (-285.1, -217.1),
        (-287.9, -212.5), (-281.3, -208.6), (-276.7, -206.3), (-269.6, -202.1), (-268.1, -201.1), (-257.1, -194.5)]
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


def wagon_ways(terraced):
    """Every run of the wagons as a line of places."""
    text = re.sub(r"//.*", "", (ROOT / "crates/cathedral-sim/src/round/cart_road.rs").read_text())
    bends = {name: [tuple(map(float, p)) for p in re.findall(r"\(\s*(-?[\d.]+),\s*(-?[\d.]+)\s*\)", body)]
             for name, body in re.findall(r"const (\w+): &\[Bend\] = &\[(.*?)\];", text, re.S)}
    folder = "world/terraces" if terraced else "world"
    graph = json.loads((ROOT / "assets" / folder / "navigation.json").read_text())
    places = {place["name"]: tuple(graph["nodes"][place["node"]]) for place in graph["places"]}
    own = lambda name: bends.get(f"TERRACED_{name}", bends[name]) if terraced else bends[name]
    if len(bends) != 7 + 4:
        sys.exit(f"round/cart_road.rs has other runs than RUNS here: {sorted(bends)}")

    def end(place):
        """From outside to where the way in the city begins."""
        if place not in THROUGH:
            return [places.get(place, place)]
        (dx, dz), outside = THROUGH[place]
        x, z = places[place]
        return [outside, (x, z), (x + dx, z + dz)]

    # Going out they need not go straight before the gate.
    return [[*end(a), *own(name), *[p for k, p in enumerate(reversed(end(b))) if b not in THROUGH or k > 0]] for a, name, b in RUNS]


def traffic(terraced, square):
    """The way of the wagons, how worn it is, and the trodden ground along the Cut."""
    way, wear = Field(WAY_M), np.zeros(SIZE, F)
    on = np.zeros(SIZE, bool)
    for line in wagon_ways(terraced):
        line = [np.array(p, float) for k, p in enumerate(line) if k == 0 or np.hypot(*np.subtract(p, line[k - 1])) > 0.01]
        for a, b in zip(line, line[1:]):
            way.line(a, b, 0.0)
        turns = []
        for a, b, c in zip(line, line[1:], line[2:]):
            into, out = b - a, c - b
            angle = abs(np.arctan2(into[0] * out[1] - into[1] * out[0], into @ out))
            # As far as a round bend through the three goes from its middle.
            if angle > 0.1 and min(np.hypot(*into), np.hypot(*out)) / (2 * np.tan(angle / 2)) < BEND_M:
                turns.append(b)
        for a, b in zip(line, line[1:]):
            for t in np.arange(0, 1, 0.2 / max(np.hypot(*(b - a)), 0.2)):
                p = a + (b - a) * t
                i, j = np.floor((p - CORNER) / PIXEL_M).astype(int)
                if not (0 <= i < SIZE[0] and 0 <= j < SIZE[1]):
                    continue
                most = ON_SQUARE if square[i, j] < 0 else STRAIGHT
                if any(np.hypot(*(p - turn)) < SCRAPED_M for turn in turns):
                    most += 1.0 - STRAIGHT
                wear[i, j], on[i, j] = max(wear[i, j], most), True
    beside = ndimage.distance_transform_edt(~on, return_distances=False, return_indices=True)
    wear = ndimage.gaussian_filter(wear[tuple(beside)], 4.0)
    x, z = (CORNER[k] + (np.arange(SIZE[k]) + 0.5) * PIXEL_M for k in (0, 1))
    trodden = np.zeros(SIZE, F)
    for wall, out, doors, great in zip(CUT_BANKS, (1, -1), CUT_DOORS, GREAT_DOORS):
        for low, high in doors:
            far, much = (GREAT_OUT_M, 1.0) if any(low - 1 < at < high + 1 for at in great) else (DOOR_OUT_M, 0.75)
            if out > 0 and low > LANE_FROM_Z:
                far = LANE_OUT_M
            off = np.maximum(np.maximum(low - z, z - high)[None], ((x - wall) * out - far)[:, None])
            here = ((x - wall) * out > -0.5)[:, None] & (off < 1.0)
            trodden = np.maximum(trodden, np.where(here, much * (1 - step(off, -0.6, 0.6)), 0))
    rows = (ROOT / "scripts/gator/doors.tsv").read_text().splitlines()
    for row in rows[1:]:
        _, _, kind, *numbers = row.split("\t")
        door_x, door_z, broad, out_x, out_z = map(float, numbers)
        far, much = DOORS[kind]
        out = (x - door_x)[:, None] * out_x + (z - door_z)[None] * out_z
        aside = np.abs((z - door_z)[None] * out_x - (x - door_x)[:, None] * out_z)
        off = np.maximum(aside - broad / 2, out - far)
        trodden = np.maximum(trodden, np.where((out > -0.5) & (off < 1.0), much * (1 - step(off, -0.6, 0.6)), 0))
    for at_x, at_z in SPILLS:
        trodden = np.maximum(trodden, 0.8 * (1 - step(np.hypot((x - at_x)[:, None], (z - at_z)[None]), 0.3, SPILL_M + 0.3)))
    slip = Field(SLIP_M)
    slip.ring(SLIP)
    return dict(way=way.d, wear=wear, trodden=trodden, slip=slip.d)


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
        for breadth, points in laid(road):
            for a, b in zip(points, points[1:]):
                (lane if road["tier"] == "wall_lane" else street).line(a, b, breadth / 2)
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
    # Where two streets met without a link one was laid later. People go over the earth there.
    unpaved = {frozenset(way) for way in graph.get("unpaved_ways", [])}
    for a, b, *_ in graph["edges"]:
        if frozenset((a, b)) not in unpaved:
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
    at = np.meshgrid(*[CORNER[k] + (np.arange(SIZE[k]) + 0.5) * PIXEL_M for k in range(2)], indexing="ij")
    theirs = calm(*at)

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
    made = dict(wall=wall.d, street=cobbles, stone=stone, flag=flag, houses=houses, theirs=theirs, **traffic(terraced, square.d))
    open_ground(made, "terraces" if terraced else "level", flags.d, streets(plan))
    return made


def streets(plan):
    """The name of each street, its breadth and where the game lays it, stretch by stretch, but for the Cut."""
    return [(road["id"], breadth, points) for road in plan["roads"] if road["tier"] != "cut" for breadth, points in laid(road)]


def plots_of(streets):
    rows, wrong = plots.check(streets)
    if wrong:
        sys.exit("\n".join(["scripts/gator/plots.tsv:", *wrong]))
    return rows


def open_ground(made, city, pads, streets):
    """End the stone, the gutter, the puddles and the ruts where there is a garden or a yard."""
    made["wear"] = np.where(made["way"] > RUTLESS * WAY_M, 0, made["wear"])
    for _, _, cities, ground, ring in plots_of(streets):
        if city not in cities:
            continue
        field = Field(1.0)
        box, x, z = field.window(ring, 1.0)
        within = 1 - step(to_ring(x, z, ring), -PLOT_EDGE_M, PLOT_EDGE_M)
        toward = lambda name, value: made[name].__setitem__(box, made[name][box] * (1 - within) + value * within)
        # The flags before a door stay.
        stone = made["stone"][box] * (1 - within) + (1.0 if ground == "stone" else 0.0) * within
        made["stone"][box] = np.where(pads[box] < 0, np.maximum(stone, made["stone"][box]), stone)
        for name, value in (("street", SIDE_M), ("way", WAY_M), ("wear", DUG if ground == "garden" else NO_WATER), ("trodden", 0.95 if ground == "trodden" else 0.0)):
            toward(name, value)


def calm(x, z):
    """Where Ilvane Chapel has its own flags over the ground, and Coswald's Yard its own mud
    (`src/city/ilvane/lane.rs`, `src/city/coswald.rs`). There this one keeps out of the way."""
    way = [(149.2, -79.5, 0.6), (147.9, -75.5, 1.7), (147.3, -70.0, 2.3), (147.3, -64.0, 2.2), (147.0, -58.0, 1.9),
           (145.2, -52.9, 2.4), (141.6, -50.4, 2.4), (140.6, -45.0, 1.5), (139.9, -39.6, 0.9)]
    out = np.full(x.shape, 9.0)
    for (ax, az, a), (bx, bz, b) in zip(way, way[1:]):
        t = np.clip(((x - ax) * (bx - ax) + (z - az) * (bz - az)) / ((bx - ax) ** 2 + (bz - az) ** 2), 0, 1)
        out = np.minimum(out, np.hypot(x - ax - t * (bx - ax), z - az - t * (bz - az)) - a - t * (b - a) - 0.55)
    corners, triangles = mud()
    for tri in triangles:
        a, b, c = corners[tri]
        lo, hi = corners[tri][:, :2].min(0) - 0.4, corners[tri][:, :2].max(0) + 0.4
        here = (x >= lo[0]) & (x <= hi[0]) & (z >= lo[1]) & (z <= hi[1])
        whole = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(whole) < 1e-6 or not here.any():
            continue
        u = ((x[here] - a[0]) * (c[1] - a[1]) - (z[here] - a[1]) * (c[0] - a[0])) / whole
        v = ((b[0] - a[0]) * (z[here] - a[1]) - (b[1] - a[1]) * (x[here] - a[0])) / whole
        inside = (u > -0.02) & (v > -0.02) & (u + v < 1.02)
        thick = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2])
        out[here] = np.where(inside & (thick > 0.4), -1.0, out[here])
    return 1 - step(out, -0.3, 0.3)


def mud():
    """The corners of Coswald's mud in the plan, with how thick it lies, and its triangles."""
    blob, at = (ROOT / "assets/places/coswald.bin").read_bytes(), 8
    if blob[:8] != b"COSWALD2":
        sys.exit("assets/places/coswald.bin: git lfs pull?")
    batches, _ = np.frombuffer(blob, "<u4", 2, at)
    at += 8
    for _ in range(batches):
        name = blob[at:at + 8].rstrip(b"\0")
        corners, indices = (int(v) for v in np.frombuffer(blob, "<u4", 2, at + 8))
        at += 16
        places = np.frombuffer(blob, "<f4", 3 * corners, at).reshape(-1, 3)
        # Normals and tangents of four bytes, and the places in the picture, two floats.
        colours = np.frombuffer(blob, "u1", 4 * corners, at + (12 + 4 + 4 + 8) * corners).reshape(-1, 4)
        faces = np.frombuffer(blob, "<u4", indices, at + 32 * corners).reshape(-1, 3)
        if name == b"mud":
            return np.column_stack([places[:, 0] + 207.8, places[:, 2] + 118.3, colours[:, 3] * 4 / 255]), faces
        at += 32 * corners + 4 * indices
    sys.exit("assets/places/coswald.bin has no mud")


# The blue of bare earth. What has less of it belongs to another place.
EARTH = 0.2


def picture(made):
    share = lambda v, most: np.clip(v / (2 * most) + 0.5, 0, 1)
    planes = [np.clip(made["wall"] / WALL_M, 0, 1), share(made["street"], SIDE_M),
              (EARTH + (1 - EARTH) * np.clip(made["stone"], 0, 1)) * (1 - made["theirs"]),
              share(made["flag"], FLAG_M)]
    return np.uint8(np.stack(planes, -1).transpose(1, 0, 2) * 255 + 0.5)


def second(made):
    planes = [np.clip(made["way"] / WAY_M, 0, 1), made["wear"], made["trodden"], np.clip(made["slip"] / (2 * SLIP_M) + 0.5, 0, 1)]
    return np.uint8(np.stack(planes, -1).transpose(1, 0, 2) * 255 + 0.5)


def show(made, path):
    """The same for people: cobbles dark, flags light, earth brown and houses black."""
    from PIL import Image
    stone, flag = made["stone"][..., None], made["flag"][..., None] < 0
    rgb = np.where(flag, np.array([176, 160, 132]), np.array([112, 108, 104]))
    rgb = np.where(made["street"][..., None] < 0, np.array([84, 84, 92]), rgb) * stone + np.array([126, 88, 48]) * (1 - stone)
    rgb = np.where(made["trodden"][..., None] > 0.3, np.array([70, 46, 26]), rgb)
    rgb = np.where(np.abs(made["way"][..., None] - 1.1) < 0.35, rgb * (1 - 0.8 * made["wear"][..., None]) + np.array([220, 60, 40]) * 0.8 * made["wear"][..., None], rgb)
    rgb = np.where(made["theirs"][..., None] > 0.5, np.array([60, 110, 150]), rgb)
    rgb = np.where(made["houses"][..., None], 0, rgb)
    Image.fromarray(np.uint8(rgb.transpose(1, 0, 2))).save(path)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--check", action="store_true", help="compare with the files, write nothing")
    p.add_argument("--png", type=Path, help="write pictures for people here too")
    p.add_argument("--plots", action="store_true", help="only look through plots.tsv, write nothing")
    a = p.parse_args()
    if a.plots:
        for name, owner, cities, ground, ring in plots_of(streets(json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text()))):
            print(f"{owner}: {name}, {ground}, {' and '.join(cities)}, {len(ring)} corners")
        return
    same = True
    for name, terraced in (("level", False), ("terraces", True)):
        made = town(terraced)
        out = np.stack([picture(made), second(made)])
        open_ = ~made["houses"] & (made["stone"] > 0)
        print(name, out.shape, "stone", round(float((made["stone"] * ~made["houses"]).sum() * PIXEL_M**2)), "m2, of it flags",
              round(float(((made["flag"] < 0) & open_).sum() * PIXEL_M**2)), "sha", hashlib.sha256(out.tobytes()).hexdigest()[:16])
        if a.png:
            from PIL import Image
            a.png.mkdir(parents=True, exist_ok=True)
            np.save(a.png / f"streets_{name}.npy", out)
            show(made, a.png / f"streets_{name}.png")
        path = ROOT / f"assets/city/streets_{name}.ktx2"
        made = ktx2(list(out), False)
        if a.check:
            same &= path.exists() and path.read_bytes() == made
        else:
            path.write_bytes(made)
            print(path.name, len(made))
    if not same:
        sys.exit("the streets in assets/city are not those of the plan: run scripts/gator/mask.py")


if __name__ == "__main__":
    main()
