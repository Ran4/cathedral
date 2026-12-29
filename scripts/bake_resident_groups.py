"""People who stand together along the way from the Wickmarket over the Gradine to Coswald's Yard.

`bake_resident_places.py` puts the residents beside the long fronts, and there is hardly room for
that by the great stair and along Fabric Way: the walls are close, and what is open is the way. So
here they stand in threes, turned to each other, and in twos, one by the house and one before it.
Nobody stands in the way of those who walk, of the wagons or of the banners on Bellday, nor where
somebody on the stair looks up at the rose. Each group is the household of a door near by, and the
crowd fills these places first (`crates/cathedral-sim/src/crowd.rs`).
"""
import heapq
import json
import math
import re
from collections import defaultdict

import numpy as np
from scipy import ndimage

from bake_resident_places import SPACING, collision_clearance_test, local_path, segment_exact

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
DOOR_M, POST_M, WAGON_M, BANNER_M = 1.4, 9.0, 2.2, 1.5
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


def bake_groups(plan, surface, doc, root, also=None):
    """Patches like those of `bake_resident_places`, with two or three places each."""
    g, terraced = surface.grid, doc.get("ground") == "terraces"
    nodes = np.array(doc["nodes"])
    line = route(doc, WAY)
    lower = np.min(line, 0) - 15, np.max(line, 0) + 15
    within = lambda p: all(lower[0] <= p) and all(p <= lower[1])

    # Every cell about the way where one body can stand.
    r0, c0 = g.cell(*lower[0])
    r1, c1 = g.cell(*lower[1])
    box = np.s_[r0:r1, c0:c1]
    x, z = np.meshgrid(g.x0 + (np.arange(c0, c1) + 0.5) * CELL, g.z0 + (np.arange(r0, r1) + 0.5) * CELL)
    at = np.stack([x, z], -1)
    free = surface.main[box] & (ndimage.distance_transform_edt(surface.main)[box] * CELL >= 0.25)
    if also is not None:
        free &= ~also[box]
    for a, b, wide in doc["edges"]:
        if within(nodes[a]) or within(nodes[b]):
            free &= off(at, nodes[a], nodes[b]) >= LANE * max(wide - 0.35, 0) + BODIES
    buildings = {b["id"]: b for b in plan["buildings"]}
    for door in doc["doors"]:
        ring = buildings[door["building"]]["polygon"]
        step = np.mean([ring[door["edge"]], ring[(door["edge"] + 1) % len(ring)]], 0)
        if within(step):
            free &= off(at, step, nodes[door["node"]]) >= DOOR_M
    for place in doc["places"] + doc["sites"]:
        p = nodes[place["node"]]
        if within(p):
            busy = any(word in place["name"].lower() for word in BUSY)
            free &= np.hypot(*np.moveaxis(at - p, -1, 0)) >= (6.0 if busy else POST_M)
    for run in wagon_ways(root, terraced):
        for a, b in zip(run, run[1:]):
            free &= off(at, a, b) >= WAGON_M
    if terraced:
        up = line[: 1 + min(range(len(line)), key=lambda k: math.dist(line[k], UP_TO))]
        for a, b in zip(up, up[1:]):
            for t in np.linspace(0, 1, 1 + int(math.dist(a, b) / 4)):
                free &= off(at, np.array(a) + (np.array(b) - a) * t, ROSE) >= SIGHT_M
        for told in (root / "assets/places/stair_banners.tsv").read_text().splitlines():
            pole = tuple(map(float, told.split("\t")[:2]))
            free &= np.hypot(*np.moveaxis(at - np.array(pole), -1, 0)) >= BANNER_M

    solid = ~surface.main[box]
    wall, whose = ndimage.distance_transform_edt(solid == 0, return_indices=True)
    wall = wall * CELL
    clear = collision_clearance_test(root)

    def stands(p):
        r, c = g.cell(*p)
        inside = r0 <= r < r1 and c0 <= c < c1
        return inside and free[r - r0, c - c0] and clear(p)

    def snapped(points):
        return [tuple(map(float, g.world(*g.cell(*p)))) for p in points]

    def group(middle, out, three):
        """The places about a middle, and which way each looks. `out` goes from the wall."""
        turns = range(12) if three else (0,)
        for turn in turns:
            if three:
                angles = [math.radians(10 * turn + 120 * k) for k in range(3)]
                spots = [(middle[0] + 1.06 * math.cos(a), middle[1] + 1.06 * math.sin(a)) for a in angles]
            else:
                spots = [(middle[0] + s * 0.95 * out[0], middle[1] + s * 0.95 * out[1]) for s in (-1, 1)]
            spots = snapped(spots)
            apart = min(math.dist(a, b) for i, a in enumerate(spots) for b in spots[:i])
            if apart >= SPACING and all(map(stands, spots)) and all(segment_exact(surface, spots[0], p) for p in spots[1:]):
                heart = np.mean(spots, 0)
                return [(p, round(math.atan2(-(heart[0] - p[0]), -(heart[1] - p[1])), 6)) for p in spots]
        return None

    doors = [(nodes[d["node"]], d) for d in doc["doors"] if within(nodes[d["node"]])]
    apart = sum(math.dist(a, b) for a, b in zip(line, line[1:])) / GROUPS
    found, run, last = [], 0.0, -apart
    side = 1
    for a, b in zip(line, line[1:]):
        long = math.dist(a, b)
        for s in np.arange(0, long, 1.0):
            here = run + s
            if here - last < apart:
                continue
            middle = np.array(a) + (np.array(b) - a) * s / long
            along = (np.array(b) - a) / long
            left = np.array([-along[1], along[0]])
            made = None
            for turn in (side, -side):
                # By the wall rather than out in the open, and rather near the way than far from it.
                for away in np.arange(*REACH_M, 0.5):
                    heart = middle + left * turn * away
                    r, c = (int(v) for v in g.cell(*heart))
                    if not (r0 <= r < r1 and c0 <= c < c1) or not 0.6 <= wall[r - r0, c - c0] <= 3.0:
                        continue
                    br, bc = whose[:, r - r0, c - c0]
                    out = heart - at[br, bc]
                    out = out / max(np.hypot(*out), 1e-9)
                    for three in ((True, False) if len(found) % 3 else (False, True)):
                        made = group(heart, out, three)
                        if made:
                            break
                    if made:
                        break
                if made:
                    side = -turn
                    break
            if not made:
                continue
            anchor = made[0][0]
            far = max(math.dist(anchor, p) for p, _ in made)
            home = None
            for place, door in sorted(doors, key=lambda d: (math.dist(anchor, d[0]), d[1]["building"]))[:6]:
                path = local_path(surface, anchor, tuple(map(float, place)), 29.5 - far)
                if path:
                    home = door["building"], path
                    break
            # Whoever stands together lives together, and goes in at night.
            if not home:
                continue
            order = np.argsort(np.hypot(*(nodes - anchor).T), kind="stable")[:16]
            ways = ((int(n), local_path(surface, anchor, tuple(map(float, nodes[n])), 20)) for n in order)
            node, way = next(((n, w) for n, w in ways if w), (None, None))
            if way is None:
                continue
            name = f"rg_{len(found):02}"
            found.append({
                "id": name, "building": home[0],
                "description": f"with neighbours beside the street in {buildings[home[0]].get('district', 'the city')}",
                "capacity": len(made), "graph_node": node, "graph_path": way,
                "spots": [{"id": f"{name}_s{k}", "xz": list(p), "facing_yaw": yaw} for k, (p, yaw) in enumerate(made)],
                "home_building": home[0], "home_path": home[1]})
            # Where there is no room for a while the next one is not made to wait as well.
            last = max(here - apart / 2, last + apart)
            for p, _ in made:
                free &= np.hypot(*np.moveaxis(at - np.array(p), -1, 0)) >= BETWEEN_M
        run += long
    return found


if __name__ == "__main__":
    raise SystemExit("bake_navigation.py and terrain/bake_terrace_navigation.py use this")
