"""The barrels, crates, sacks and firewood that stand beside the doors, for both bakes.

They stop nobody: the player walks through them, and they are in no `CollisionWorld`. But the
people of the city go round them. `assets/world/door_props.json` has the corners of each in plan,
written by `cargo test export_collision_footprints` from what the game draws.

A way comes before a thing. A thing that would shut an alley, or leave a door or a named place
without a way to it, is not put out in that city: its name goes into `cleared_props` of the streets,
and `build_street_props_for` in src/city/mod.rs leaves it out. Nor is one that would take the last
place where the people of a house can stand, for without them its door does not open. What was left
out for that is left out by the next bake too, which no longer sees why.
"""
import json
import math

import numpy as np
from scipy import ndimage

# From the side of a thing to the middle of whoever goes by. The first where there is room for it,
# and the second, which is as near as they go to a wall, where there is not.
MARGINS = (0.5, 0.35)
# Two cats and the hen have a cask each that is always there. Where that leaves too little room, as
# in Gaunt Passage, people brush against it.
CASK, BRUSH_M = "cask.", 0.2
# So wide must a way be left for the middle of a body, of what was as wide before. With a wall on
# the other side that is 1.6 m from the thing to the wall.
LANE_M = 0.75
# The wheels of the wagon between the Lofts and the Draper's Reach come within 15 cm of this one.
UNDER_WHEELS = {"omb_i0253.0"}
# Nobody chooses to stand nearer than this to where one cannot walk, and two stand by a house at the
# least (`bake_resident_places.py`).
STANDING_M, PLACES = 0.5, 2
# So far round a thing its ways are looked at, and so much ground behind it is only a corner.
ROUND_M, CORNER_M2 = 4.0, 0.75


def things(root, terraced):
    """The name and the corners of every thing that the game would put out."""
    rows = json.loads((root / "assets/world/door_props.json").read_text())["props"]
    return [(row["name"], row["ring"]) for row in rows if row["terraces"] or not terraced]


def kept(root, grid, stands, doc):
    """The cells that somebody has to come to, whatever stands beside them: before the doors, at
    the places, under the roofs where people wait for the rain, and at the doorsteps of the rooms."""
    points = list(stands)
    if doc:
        points += [doc["nodes"][at["node"]] for at in doc["places"] + doc["sites"]]
        roofs = json.loads((root / "assets/world/shelters.json").read_text())["shelters"]
        points += [doc["nodes"][roof["route_node"]] for roof in roofs]
    rooms = json.loads((root / "assets/world/rooms.json").read_text())["nodes"]
    points += [(node["at"][0], node["at"][2]) for node in rooms if node["at"][1] <= 0.99]
    return [grid.cell(*point) for point in points]


def by_the_ways(grid, ways):
    """The cells that a way goes over, and those that it nearly touches."""
    cells = set()
    for (ax, az), (bx, bz) in (stretch for way in ways for stretch in zip(way, way[1:])):
        run = math.dist((ax, az), (bx, bz))
        for k in range(math.ceil(run / 0.06) + 1):
            x, z = (a + (b - a) * min(1, k * 0.06 / run) for a, b in ((ax, bx), (az, bz)))
            cells |= {grid.cell(x + dx, z + dz) for dx in (-0.13, 0, 0.13) for dz in (-0.13, 0, 0.13)}
    return cells


class Households:
    """Where the people of every house stand, in the streets of before."""

    def __init__(self, grid, was):
        self.grid, self.places, self.of = grid, {}, {}
        for patch in was["resident_places"]["patches"] if was else ():
            house = patch["home_building"]
            if house:
                self.places[patch["id"]] = {grid.cell(*spot["xz"]) for spot in patch["spots"]}
                self.of.setdefault(house, []).append(patch["id"])
        self.house = {patch: house for house, patches in self.of.items() for patch in patches}

    def without(self, now, box):
        """What is left of the places if this is the ground in the box, by patch, or None if a
        house has lost its last."""
        top, left = box[0].start, box[1].start
        room = ndimage.distance_transform_edt(np.pad(now, 1, "edge"))[1:-1, 1:-1] * self.grid.cell_m >= STANDING_M
        within = lambda r, c: 0 <= r - top < now.shape[0] and 0 <= c - left < now.shape[1]
        less = {}
        for patch, cells in self.places.items():
            stay = {(r, c) for r, c in cells if not within(r, c) or room[r - top, c - left]}
            if len(stay) < len(cells):
                less[patch] = stay
        for house in {self.house[patch] for patch in less}:
            had = max(len(self.places[patch]) for patch in self.of[house])
            has = max(len(less.get(patch, self.places[patch])) for patch in self.of[house])
            if had >= PLACES > has:
                return None
        return less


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
    """The ground that is left when the things stand on it, and the names of those that cannot. `was`
    are the streets of this city from before."""
    cell = grid.cell_m
    main, cleared = main.copy(), []
    least = round(CORNER_M2 / cell**2)
    lane = lambda ground: ndimage.distance_transform_edt(np.pad(ground, 1, "edge"))[1:-1, 1:-1] >= LANE_M / cell / 2 + 0.5
    pins = np.zeros(main.shape, bool)
    for row, col in kept:
        pins[row, col] = True
    pins &= main
    near = {margin: 0 for margin in (*MARGINS, BRUSH_M)}
    homes, gone = Households(grid, was), {*UNDER_WHEELS, *((was or {}).get("cleared_props", ()))}
    for name, ring in things:
        x, z = zip(*ring)
        lo, hi = grid.cell(min(x), min(z)), grid.cell(max(x), max(z))
        pad = math.ceil((ROUND_M + MARGINS[0]) / cell)
        box = np.s_[max(0, lo[0] - pad):min(grid.h, hi[0] + pad + 1), max(0, lo[1] - pad):min(grid.w, hi[1] + pad + 1)]
        before = main[box]
        margins = () if name in gone else (*MARGINS, BRUSH_M) if name.startswith(CASK) else MARGINS
        for margin in margins:
            now = before & ~beside(grid, ring, margin, box)
            # What the thing cuts off is a corner that nobody comes to.
            parts, _ = ndimage.label(now)
            small = np.bincount(parts.ravel()) < least
            small[0] = False
            alone = small[parts] & ~touches(parts)
            now &= ~alone
            if (pins[box] & ~now).any() or shuts(before, now, least):
                continue
            if margin != BRUSH_M and shuts(lane(before), lane(now), least):
                continue
            left = homes.without(now, box)
            if left is None:
                continue
            homes.places.update(left)
            main[box] = now
            near[margin] += 1
            break
        else:
            if name.startswith(CASK):
                raise SystemExit(f"a cat or the hen has {name}, and it shuts the way")
            cleared.append(name)
    log(f"things beside the doors: {near[MARGINS[0]]} with half a metre, {near[MARGINS[1]]} closer, "
        f"{near[BRUSH_M]} brushed against, {len(cleared)} not put out")
    return largest(main), cleared


def touches(parts):
    """The parts that go on past the edge of the box, whatever they are in it."""
    edge = np.unique(np.concatenate([parts[0], parts[-1], parts[:, 0], parts[:, -1]]))
    return np.isin(parts, edge[edge > 0])
