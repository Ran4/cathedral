"""The barrels, crates, sacks and firewood that stand beside the doors, for both bakes.

They stop nobody: the player walks through them, and they are in no `CollisionWorld`. But the
people of the city go round them. `assets/world/door_props.json` has the corners of each in plan,
written by `cargo test export_collision_footprints` from what the game draws.

A way comes before a thing. A thing that would shut an alley, or leave a door or a named place
without a way to it, is not put out in that city: its name goes into `cleared_props` of the streets,
and `build_street_props_for` in src/city/mod.rs leaves it out. Nor is one that would take the last
place where the people of a house can stand, for without them its door does not open. Those are in
`props_for_homes` as well, and yield in the next bake too, until somebody takes the name out of the
streets of that city. Every other thing is tried anew each time.
"""
import json
import math

import numpy as np
from scipy import ndimage

from bake_resident_places import segment_exact

# From the side of a thing to the middle of whoever goes by. The first where there is room for it,
# and the second, which is as near as they go to a wall, where there is not.
MARGINS = (0.5, 0.35)
# Two cats and the hen have a cask each that is always there. Where that leaves too little room, as
# in Gaunt Passage, people brush against it.
CASK, BRUSH_M = "cask.", 0.2
# So wide must a way be left for the middle of a body, of what was as wide before. With a wall on
# the other side that is 1.6 m from the thing to the wall.
LANE_M = 0.75
# These stand where something passes that the bake knows nothing of, or that cannot give way: the
# wheels of the wagons between the Lofts and the Draper's Reach and by the Stone Gate, and people
# between a house and the dung heap before it, and between two and the goods on Alder Moorings.
# With the last two Petronel would drive the pigs to Chain Well by another street of the terraced
# city, which is as long as hers but for a few centimetres. Two of the pigs would then run home into
# each other.
NOT_THERE = {"omb_i0253.0", "omb_f0065.1", "omb_i0320.1", "named_moorings_4.0", "omb_i0065.0", "omb_i0065.1"}
# Nobody chooses to stand nearer than this to where one cannot walk, and two stand by a house at the
# least (`bake_resident_places.py`). Those who stand together may stand closer
# (`bake_resident_groups.py`).
STANDING_M, CLOSE_M, PLACES = 0.5, 0.25, 2
# A thing further than this from all the places of a patch takes none of them, nor the sight between.
NEAR_M = 1.5
# So far round a thing its ways are looked at, and so much ground behind it is only a corner.
ROUND_M, CORNER_M2 = 4.0, 0.75


def things(root, terraced):
    """The name and the corners of every thing that the game would put out."""
    rows = json.loads((root / "assets/world/door_props.json").read_text())["props"]
    return [(row["name"], row["ring"]) for row in rows if row["terraces"] or not terraced]


def kept(root, grid, stands, doc):
    """The cells that somebody has to come to, whatever stands beside them: before the doors, at
    the places, under the roofs where people wait for the rain, at the doorsteps of the rooms, and
    where the cast begin the day."""
    points = list(stands)
    if doc:
        points += [doc["nodes"][at["node"]] for at in doc["places"] + doc["sites"]]
        roofs = json.loads((root / "assets/world/shelters.json").read_text())["shelters"]
        points += [doc["nodes"][roof["route_node"]] for roof in roofs]
    rooms = json.loads((root / "assets/world/rooms.json").read_text())["nodes"]
    points += [(node["at"][0], node["at"][2]) for node in rooms if node["at"][1] <= 0.99]
    for sheet in (root / "lore/characters").glob("*/*.json"):
        start = json.loads(sheet.read_text()).get("spawn_location")
        if start and start["y"] <= 0.99:
            # Between two cells one has to be able to stand in both.
            points += [(start["x"] + dx, start["z"] + dz) for dx in (-0.01, 0.01) for dz in (-0.01, 0.01)]
    return [cell for cell in (grid.cell(*point) for point in points) if grid.in_bounds(*cell)]


def by_the_ways(grid, ways):
    """The cells that a way goes over, and those that it nearly touches."""
    cells = set()
    for (ax, az), (bx, bz) in (stretch for way in ways for stretch in zip(way, way[1:])):
        run = math.dist((ax, az), (bx, bz))
        for k in range(math.ceil(run / 0.06) + 1):
            x, z = (a + (b - a) * min(1, k * 0.06 / run) for a, b in ((ax, bx), (az, bz)))
            cells |= {grid.cell(x + dx, z + dz) for dx in (-0.13, 0, 0.13) for dz in (-0.13, 0, 0.13)}
    return cells


class Ground:
    """What `segment_exact` asks of a surface."""

    def __init__(self, grid, main):
        self.grid, self.main = grid, main

    def walkable_cell(self, row, col):
        return self.grid.in_bounds(row, col) and bool(self.main[row, col])


class Households:
    """Where the people of every house stood in the streets of before, and how many of those places
    the ground of today leaves them."""

    def __init__(self, grid, main, was):
        self.grid, self.patches, self.of = grid, [], {}
        for patch in was["resident_places"]["patches"] if was else ():
            house = patch["home_building"]
            if house:
                room = CLOSE_M if patch["id"].startswith("rg_") else STANDING_M
                self.of.setdefault(house, []).append(len(self.patches))
                self.patches.append((house, room, [tuple(spot["xz"]) for spot in patch["spots"]]))
        ends = [(*np.min(places, 0), *np.max(places, 0)) for _, _, places in self.patches]
        self.ends = np.reshape(ends, (-1, 4))
        # As it is before anything is put out: a wall that is new can have taken some already.
        self.left = {k: self.standing(main, k) for k in range(len(self.patches))}

    def standing(self, main, k):
        """In how many places of a patch people can stand: with room round them, and in sight of the
        first of those, as `bake_resident_places` has it."""
        _, room, places = self.patches[k]
        cells = np.array([self.grid.cell(*place) for place in places])
        pad = math.ceil(1.0 / self.grid.cell_m)
        top, left = np.maximum(cells.min(0) - pad, 0)
        low, right = cells.max(0) + pad + 1
        free = np.pad(main[top:low, left:right], 1, "edge")
        free = ndimage.distance_transform_edt(free)[1:-1, 1:-1] * self.grid.cell_m >= room
        stay = [place for place, (r, c) in zip(places, cells) if free[r - top, c - left]]
        # A company stands there whole or not at all.
        if not stay or room == CLOSE_M and len(stay) < len(places):
            return 0
        return sum(segment_exact(Ground(self.grid, main), stay[0], place) for place in stay)

    def beside(self, main, ring):
        """How many places the patches round a thing have when this is the ground, or None if a house
        has lost its last by it, or a company its own."""
        (x0, z0), (x1, z1) = np.min(ring, 0) - NEAR_M, np.max(ring, 0) + NEAR_M
        near = (self.ends[:, 0] <= x1) & (self.ends[:, 2] >= x0) & (self.ends[:, 1] <= z1) & (self.ends[:, 3] >= z0)
        now = {int(k): self.standing(main, k) for k in np.flatnonzero(near)}
        # There are few companies, and they stand where the city would be empty without them.
        if any(self.patches[k][1] == CLOSE_M and self.left[k] and not n for k, n in now.items()):
            return None
        for house in {self.patches[k][0] for k in now}:
            mine = self.of[house]
            if max(self.left[k] for k in mine) >= PLACES > max(now.get(k, self.left[k]) for k in mine):
                return None
        return now


def round_about(grid, points, reach):
    """The cells within so many metres of any of the points."""
    near = np.zeros((grid.h, grid.w), bool)
    for x, z in points:
        row, col = grid.cell(x, z)
        k = math.ceil(reach / grid.cell_m)
        r, c = np.mgrid[max(0, row - k):min(grid.h, row + k + 1), max(0, col - k):min(grid.w, col + k + 1)]
        near[r, c] |= np.hypot(r - row, c - col) * grid.cell_m <= reach
    return near


def largest(ground):
    """The one piece of it that is the city."""
    parts, _ = ndimage.label(ground)
    return parts == 1 + np.argmax(np.bincount(parts.ravel())[1:])


def beside(grid, ring, reach, box):
    """Which cells of the box have their middle within `reach` of the thing, or in it."""
    r, c = np.mgrid[box]
    x, z = grid.x0 + (c + 0.5) * grid.cell_m, grid.z0 + (r + 0.5) * grid.cell_m
    away, sides = np.full(x.shape, np.inf), []
    for (ax, az), (bx, bz) in zip(ring, ring[1:] + ring[:1]):
        dx, dz = bx - ax, bz - az
        t = np.clip(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1)
        away = np.minimum(away, np.hypot(x - ax - t * dx, z - az - t * dz))
        sides.append(dx * (z - az) - dz * (x - ax) > 0)
    return (away < reach) | np.all(sides, 0) | ~np.any(sides, 0)


def shuts(was, now, least):
    """Does ground that hung together fall apart, or go?"""
    before, count = ndimage.label(was)
    after, _ = ndimage.label(now)
    for part in range(1, count + 1):
        of = before == part
        if of.sum() < least:
            continue
        sizes = np.bincount(after[of & now])[1:]
        if (sizes >= least).sum() != 1:
            return True
    return False


def put_out(main, grid, things, kept, was, log):
    """The ground that is left when the things stand on it, the names of those that cannot, and what
    has yielded to the people of a house: how near they go to it, or None if it is not put out.
    `was` are the streets of this city from before."""
    cell = grid.cell_m
    main, cleared = main.copy(), []
    least = round(CORNER_M2 / cell**2)
    lane = lambda ground: ndimage.distance_transform_edt(np.pad(ground, 1, "edge"))[1:-1, 1:-1] >= LANE_M / cell / 2 + 0.5
    pins = np.zeros(main.shape, bool)
    for row, col in kept:
        pins[row, col] = True
    pins &= main
    near = {margin: 0 for margin in (*MARGINS, BRUSH_M)}
    homes, before_this = Households(grid, main, was), (was or {}).get("props_for_homes", {})
    yielded = {}
    for name, ring in things:
        x, z = zip(*ring)
        lo, hi = grid.cell(min(x), min(z)), grid.cell(max(x), max(z))
        pad = math.ceil((ROUND_M + MARGINS[0]) / cell)
        box = np.s_[max(0, lo[0] - pad):min(grid.h, hi[0] + pad + 1), max(0, lo[1] - pad):min(grid.w, hi[1] + pad + 1)]
        before = main[box].copy()
        margins = (*MARGINS, BRUSH_M) if name.startswith(CASK) else MARGINS
        # The next bake finds people only where this one left them, and no longer sees what for.
        for_a_house, why = name in before_this, "the wheels of a wagon"
        if for_a_house:
            margins = [margin for margin in margins if margin <= (before_this[name] or 0)]
        for margin in margins if name not in NOT_THERE else ():
            now = before & ~beside(grid, ring, margin, box)
            # What the thing cuts off is a corner that nobody comes to.
            parts, _ = ndimage.label(now)
            small = np.bincount(parts.ravel()) < least
            small[0] = False
            alone = small[parts] & ~touches(parts)
            now &= ~alone
            if (pins[box] & ~now).any():
                why = "a door, a place or a way"
                continue
            if shuts(before, now, least):
                why = "an alley"
                continue
            if margin != BRUSH_M and shuts(lane(before), lane(now), least):
                why = "the room to get by"
                continue
            main[box] = now
            left = homes.beside(main, ring)
            if left is None:
                main[box] = before
                for_a_house, why = True, "the people of a house"
                continue
            homes.left.update(left)
            near[margin] += 1
            if for_a_house:
                yielded[name] = margin
            break
        else:
            if name.startswith(CASK):
                raise SystemExit(f"a cat or the hen has {name}, and it takes {why}")
            cleared.append(name)
            if for_a_house:
                yielded[name] = None
    log(f"things beside the doors: {near[MARGINS[0]]} with half a metre, {near[MARGINS[1]]} closer, "
        f"{near[BRUSH_M]} brushed against, {len(cleared)} not put out")
    log(f"of these, {len(yielded)} have yielded to the people of a house, "
        f"{sum(margin is None for margin in yielded.values())} of them altogether")
    return largest(main), cleared, yielded


def touches(parts):
    """The parts that go on past the edge of the box, whatever they are in it."""
    edge = np.unique(np.concatenate([parts[0], parts[-1], parts[:, 0], parts[:, -1]]))
    return np.isin(parts, edge[edge > 0])
