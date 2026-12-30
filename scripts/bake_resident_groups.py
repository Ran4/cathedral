"""People who stand together along the way from the Wickmarket over the Gradine to Coswald's Yard,
and by the open booths of the Cut.

`bake_resident_places.py` puts the residents beside the long fronts, and there is hardly room for
that by the great stair and along Fabric Way: the walls are close, and what is open is the way. So
here they stand in threes, turned to each other, and in twos, one by the house and one before it.
Nobody stands in the way of those who walk, of the wagons or of the banners on Bellday, nor where
somebody on the stair looks up at the rose. Each group is the household of a door near by, and the
crowd fills these places first (`crates/cathedral-sim/src/crowd.rs`).

In the Cut there is room enough, but the booths in the middle and the south of it stood open with
nobody before them. There three talk, and beside them two look at what is sold (`BOOTHS`).
"""
import heapq
import json
import math
import re
import sys
from collections import defaultdict

import numpy as np
from scipy import ndimage

from bake_resident_places import (SPACING, collision_clearance_test, local_path, same_way, segment_exact,
                                  way_to_the_street)

CELL = 0.25
# The way, by points of it. It starts a little up from the market, where the stalls are.
WAY = [(-8.375, 205.875), (0.125, 157.125), (27.125, 127.125), (53.875, 132.875), (80.625, 66.625), (197.125, 75.125)]
# Below this point of it whoever goes up has the rose before them.
ROSE, UP_TO = (0.0, 78.83), (0.125, 131.125)
SIGHT_M = 4.2
# So many groups, spread over all of the way, and how far from the middle of it they stand.
# Two groups never stand nearer each other than this.
GROUPS, REACH_M, BETWEEN_M = 18, (1.2, 9.0), 7.0
# How many of the breadth of a link its walkers use (`NavData::offset_route`), and two bodies.
LANE, BODIES = 0.7, 0.75
DOOR_M, STEP_M, POST_M, WAGON_M, BANNER_M = 1.4, 2.0, 9.0, 2.2, 1.5
# Before the booths on the east side of the Cut, whose wall is at x -201.8: the middle of the group, and
# which way they look if they look at the wares. The booths are at z 112.2 and 117.0 (`omb_f0036`), 163.3
# (`omb_f0032`) and 169.5 (`omb_f0031`), as `rooms` in `tally/fronts.py` lays them. The kerb is at x -208.5,
# and between z 157 and 163 a stair goes down from the bank.
WARES = (1.0, 0.0)
BOOTHS = {
    "rg_cut_112": ((-205.25, 113.0), None),
    "rg_cut_117": ((-203.375, 117.0), WARES),
    "rg_cut_165": ((-205.25, 165.75), None),
    "rg_cut_169": ((-203.375, 169.5), WARES),
}
# How far such a group may move for want of room, and how near each other two of them may stand.
ASTRAY_M, BESIDE_M = 3.0, 2.0
# Where nobody stands about: what draws water or sells.
BUSY = ("well", "cistern", "three-curb", "needle", "bridge", "gate")


def off(p, a, b):
    """How far `p`, a place or many, is from the line between two others."""
    p, a, b = (np.asarray(v, float) for v in (p, a, b))
    way = b - a
    t = np.clip(((p - a) @ way) / max(way @ way, 1e-12), 0, 1)
    return np.hypot(*np.moveaxis(p - a - t[..., None] * way, -1, 0))


def route(doc, points):
    """The way through the graph past these points, as places."""
    nodes = doc["nodes"]
    links = defaultdict(list)
    for a, b, *_ in doc["edges"]:
        links[a].append(b)
        links[b].append(a)
    near = lambda p: min((k for k in links), key=lambda k: math.dist(nodes[k], p))
    line = []
    for start, end in zip(map(near, points), map(near, points[1:])):
        cost, came, heap = {start: 0.0}, {}, [(0.0, start)]
        while heap:
            far, k = heapq.heappop(heap)
            if k == end:
                break
            if far > cost[k]:
                continue
            for n in links[k]:
                more = far + math.dist(nodes[k], nodes[n])
                if more < cost.get(n, math.inf):
                    cost[n], came[n] = more, k
                    heapq.heappush(heap, (more, n))
        leg = [end]
        while leg[-1] != start:
            leg.append(came[leg[-1]])
        line += [nodes[k] for k in reversed(leg)]
    return line


def wagon_ways(root, terraced):
    """The runs of the wagons, as the corners in `round/cart_road.rs`."""
    code = (root / "crates/cathedral-sim/src/round/cart_road.rs").read_text()
    runs = {m[1]: [tuple(map(float, p)) for p in re.findall(r"\((-?[\d.]+), (-?[\d.]+)\)", m[2])]
            for m in re.finditer(r"const (\w+): &\[Bend\] = &\[(.*?)\];", code, re.S)}
    assert len(runs) > 7, "the runs in cart_road.rs are written another way now"
    own = {name for name in runs if not name.startswith("TERRACED_")}
    return [runs["TERRACED_" + name if terraced and "TERRACED_" + name in runs else name] for name in sorted(own)]


class Stretch:
    """The ground about a part of the streets: where one body can stand, and who can live there."""

    def __init__(self, plan, surface, doc, root, also, lower, upper):
        g = self.grid = surface.grid
        self.surface, self.doc = surface, doc
        nodes = self.nodes = np.array(doc["nodes"])
        within = lambda p: all(lower <= p) and all(p <= upper)
        self.r0, self.c0 = g.cell(*lower)
        self.r1, self.c1 = g.cell(*upper)
        box = np.s_[self.r0:self.r1, self.c0:self.c1]
        x, z = np.meshgrid(g.x0 + (np.arange(self.c0, self.c1) + 0.5) * CELL,
                           g.z0 + (np.arange(self.r0, self.r1) + 0.5) * CELL)
        at = self.at = np.stack([x, z], -1)
        free = surface.main[box] & (ndimage.distance_transform_edt(surface.main)[box] * CELL >= 0.25)
        if also is not None:
            free &= ~also[box]
        for a, b, wide in doc["edges"]:
            if within(nodes[a]) or within(nodes[b]):
                free &= off(at, nodes[a], nodes[b]) >= LANE * max(wide - 0.35, 0) + BODIES
        self.buildings = {b["id"]: b for b in plan["buildings"]}
        for door in doc["doors"]:
            ring = self.buildings[door["building"]]["polygon"]
            step = np.mean([ring[door["edge"]], ring[(door["edge"] + 1) % len(ring)]], 0)
            if within(step):
                free &= off(at, step, nodes[door["node"]]) >= DOOR_M
                free &= np.hypot(*np.moveaxis(at - nodes[door["node"]], -1, 0)) >= STEP_M
        for place in doc["places"] + doc["sites"]:
            p = nodes[place["node"]]
            if within(p):
                busy = any(word in place["name"].lower() for word in BUSY)
                free &= np.hypot(*np.moveaxis(at - p, -1, 0)) >= (6.0 if busy else POST_M)
        for run in wagon_ways(root, doc.get("ground") == "terraces"):
            for a, b in zip(run, run[1:]):
                free &= off(at, a, b) >= WAGON_M
        self.free = free
        solid = ~surface.main[box]
        wall, self.whose = ndimage.distance_transform_edt(solid == 0, return_indices=True)
        self.wall = wall * CELL
        self.clear = collision_clearance_test(root)
        self.doors = [(nodes[d["node"]], d) for d in doc["doors"] if within(nodes[d["node"]])]
        self.by_name = {door["building"]: door["node"] for door in doc["doors"]}

    def stands(self, p):
        r, c = self.grid.cell(*p)
        inside = self.r0 <= r < self.r1 and self.c0 <= c < self.c1
        return inside and self.free[r - self.r0, c - self.c0] and self.clear(p)

    def together(self, spots):
        return all(map(self.stands, spots)) and all(segment_exact(self.surface, spots[0], p) for p in spots[1:])

    def snapped(self, points):
        return [tuple(map(float, self.grid.world(*self.grid.cell(*p)))) for p in points]

    def group(self, middle, out, three):
        """The places about a middle, and which way each looks. `out` goes from the wall."""
        turns = range(12) if three else (0,)
        for turn in turns:
            if three:
                angles = [math.radians(10 * turn + 120 * k) for k in range(3)]
                spots = [(middle[0] + 1.06 * math.cos(a), middle[1] + 1.06 * math.sin(a)) for a in angles]
            else:
                spots = [(middle[0] + s * 0.95 * out[0], middle[1] + s * 0.95 * out[1]) for s in (-1, 1)]
            spots = self.snapped(spots)
            apart = min(math.dist(a, b) for i, a in enumerate(spots) for b in spots[:i])
            if apart >= SPACING and self.together(spots):
                heart = np.mean(spots, 0)
                return [(p, round(math.atan2(-(heart[0] - p[0]), -(heart[1] - p[1])), 6)) for p in spots]
        return None

    def buyers(self, middle, looks):
        """Two beside each other, who both look the same way."""
        spots = self.snapped((middle[0] - s * 0.875 * looks[1], middle[1] + s * 0.875 * looks[0]) for s in (-1, 1))
        if math.dist(*spots) >= SPACING and self.together(spots):
            return [(p, round(math.atan2(-looks[0], -looks[1]), 6)) for p in spots]
        return None

    def around(self, heart):
        """Which way it is from the wall, if there is one near enough to stand by."""
        r, c = (int(v) for v in self.grid.cell(*heart))
        r, c = r - self.r0, c - self.c0
        if not (0 <= r < self.r1 - self.r0 and 0 <= c < self.c1 - self.c0) or not 0.6 <= self.wall[r, c] <= 3.0:
            return None
        br, bc = self.whose[:, r, c]
        out = heart - self.at[br, bc]
        return out / max(np.hypot(*out), 1e-9)

    def patch(self, name, made, was=None):
        """What the file says of a group, or None if it has no home or no way to the street."""
        surface, doc = self.surface, self.doc
        anchor = made[0][0]
        far = max(math.dist(anchor, p) for p, _ in made)
        home = None
        if was and was["home_building"] in self.by_name:
            door = doc["nodes"][self.by_name[was["home_building"]]]
            same = same_way(surface, was["home_path"], anchor, door)
            path = was["home_path"] if same else local_path(surface, anchor, door, 29.5 - far)
            home = path and (was["home_building"], path)
        near = sorted(self.doors, key=lambda d: (math.dist(anchor, d[0]), d[1]["building"]))[:6]
        for place, door in () if home else near:
            path = local_path(surface, anchor, tuple(map(float, place)), 29.5 - far)
            if path:
                home = door["building"], path
                break
        # Whoever stands together lives together, and goes in at night.
        if not home:
            return None
        near = map(int, np.argsort(np.hypot(*(self.nodes - anchor).T), kind="stable")[:16])
        node, way = way_to_the_street(surface, doc, anchor, was, near)
        if way is None:
            return None
        return {
            "id": name, "building": home[0],
            "description": f"with neighbours beside the street in {self.buildings[home[0]].get('district', 'the city')}",
            "capacity": len(made), "graph_node": node, "graph_path": way,
            "spots": [{"id": f"{name}_s{k}", "xz": list(p), "facing_yaw": yaw} for k, (p, yaw) in enumerate(made)],
            "home_building": home[0], "home_path": home[1]}

    def room_for(self, made, between):
        for p, _ in made:
            self.free &= np.hypot(*np.moveaxis(self.at - np.array(p), -1, 0)) >= between


def bake_booths(plan, surface, doc, root, also, was):
    """The groups of `BOOTHS`. Each stays where it was, or stands as near to its middle as there is
    room. The places of `bake_resident_places` make way for them."""
    middles = np.array([middle for middle, _ in BOOTHS.values()])
    here = Stretch(plan, surface, doc, root, also, middles.min(0) - 15, middles.max(0) + 15)
    n = int(ASTRAY_M / CELL)
    steps = [(i * CELL, k * CELL) for i in range(-n, n + 1) for k in range(-n, n + 1) if math.hypot(i, k) <= n]
    steps.sort(key=lambda step: (math.hypot(*step), step))
    found = []
    for name, (middle, looks) in BOOTHS.items():
        before = was[name] if name in was else None
        made = before and [(tuple(s["xz"]), s["facing_yaw"]) for s in before["spots"]]
        told = made and here.together([p for p, _ in made]) and here.patch(name, made, before)
        for step in () if told else steps:
            heart = np.array(middle) + step
            made = here.buyers(heart, looks) if looks else here.group(heart, None, True)
            told = made and here.patch(name, made)
            if told:
                break
        if told:
            found.append(told)
            here.room_for(made, BESIDE_M)
        else:
            print(f"  {name}, a company by a booth, has no room", file=sys.stderr)
    return found


def bake_groups(plan, surface, doc, root, also=None, was=()):
    """Patches like those of `bake_resident_places`, with two or three places each. Those that there
    `was` stay where they can, or move a few steps, and no others are looked for but the `BOOTHS`."""
    terraced = doc.get("ground") == "terraces"
    line = route(doc, WAY)
    here = Stretch(plan, surface, doc, root, also, np.min(line, 0) - 15, np.max(line, 0) + 15)
    at, free = here.at, here.free
    if terraced:
        up = line[: 1 + min(range(len(line)), key=lambda k: math.dist(line[k], UP_TO))]
        for a, b in zip(up, up[1:]):
            for t in np.linspace(0, 1, 1 + int(math.dist(a, b) / 4)):
                free &= off(at, np.array(a) + (np.array(b) - a) * t, ROSE) >= SIGHT_M
        for told in (root / "assets/places/stair_banners.tsv").read_text().splitlines():
            pole = tuple(map(float, told.split("\t")[:2]))
            free &= np.hypot(*np.moveaxis(at - np.array(pole), -1, 0)) >= BANNER_M
    booths = bake_booths(plan, surface, doc, root, also, was)

    # Those that were there stay where they can, or else as near as there is room.
    old = {name: [(tuple(s["xz"]), s["facing_yaw"]) for s in was[name]["spots"]]
           for name in was if name.startswith("rg_") and name not in BOOTHS}
    stayed = {}
    for name, made in old.items():
        if here.together([p for p, _ in made]):
            stayed[name] = here.patch(name, made, was[name])
    for name in stayed:
        if stayed[name]:
            here.room_for(old[name], BETWEEN_M)
    others = [spot["xz"] for name in was if not name.startswith("rg_") for spot in was[name]["spots"]]
    clear_of = lambda made: all(math.dist(p, q) >= SPACING for p, _ in made for q in others)
    steps = [(i * 0.5, k * 0.5) for i in range(-12, 13) for k in range(-12, 13) if math.hypot(i, k) <= 12]
    for name, made in old.items():
        if stayed.get(name):
            continue
        middle = np.mean([p for p, _ in made], 0)
        for step in sorted(steps, key=lambda step: (math.hypot(*step), step)):
            out = here.around(middle + step)
            made = out is not None and (here.group(middle + step, out, True) or here.group(middle + step, out, False))
            stayed[name] = made and clear_of(made) and here.patch(name, made, was[name])
            if stayed[name]:
                here.room_for(made, BETWEEN_M)
                break
        print(f"  {name}, a company, has {'moved' if stayed.get(name) else 'no room left'}", file=sys.stderr)
    if old:
        return [stayed[name] for name in old if stayed.get(name)] + booths

    apart = sum(math.dist(a, b) for a, b in zip(line, line[1:])) / GROUPS
    found, run, last = [], 0.0, -apart
    side = 1
    for a, b in zip(line, line[1:]):
        long = math.dist(a, b)
        for s in np.arange(0, long, 1.0):
            along_way = run + s
            if along_way - last < apart:
                continue
            middle = np.array(a) + (np.array(b) - a) * s / long
            along = (np.array(b) - a) / long
            left = np.array([-along[1], along[0]])
            made = None
            for turn in (side, -side):
                # By the wall rather than out in the open, and rather near the way than far from it.
                for away in np.arange(*REACH_M, 0.5):
                    heart = middle + left * turn * away
                    out = here.around(heart)
                    if out is None:
                        continue
                    for three in ((True, False) if len(found) % 3 else (False, True)):
                        made = here.group(heart, out, three)
                        if made:
                            break
                    if made:
                        break
                if made:
                    side = -turn
                    break
            if not made:
                continue
            told = here.patch(f"rg_{len(found):02}", made)
            if not told:
                continue
            found.append(told)
            # Where there is no room for a while the next one is not made to wait as well.
            last = max(along_way - apart / 2, last + apart)
            here.room_for(made, BETWEEN_M)
        run += long
    return found + booths


if __name__ == "__main__":
    raise SystemExit("bake_navigation.py and terrain/bake_terrace_navigation.py use this")
