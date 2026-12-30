"""How far it is along the streets, for both bakes, and which ways of before they have lost."""
import heapq
import math
from collections import defaultdict

import numpy as np
from scipy import ndimage
from scipy.spatial import cKDTree

# People had a way, and the streets of today lead them as much as this further round.
FURTHER_M, FURTHER = 10.0, 1.3
# It is laid again if the ground lets them go about as straight as they did.
ABOUT, ABOUT_M = 1.25, 3.0
# An end of it that something has pushed aside is still the same end.
PUSHED_M = 2.0
# Nobody chooses to stand as near a way as this (`exclusion_mask` in `bake_resident_places.py`). It
# is looked for a little further off, or its corners would follow the edge of every place.
PEOPLE_M, LOOK_M = 1.65, 1.85


class Links:
    """Lengths between nodes, for asking how far it is from one to another."""

    def __init__(self, nodes, edges):
        self.near = defaultdict(dict)
        for a, b, *_ in edges:
            self.add(a, b, math.dist(nodes[a], nodes[b]))

    def add(self, a, b, run):
        self.near[a][b] = self.near[b][a] = min(run, self.near[a].get(b, math.inf))

    def between(self, a, b, limit):
        far, heap = {a: 0.0}, [(0.0, a)]
        while heap:
            d, n = heapq.heappop(heap)
            if n == b:
                return d
            if d > far[n]:
                continue
            for m, run in self.near[n].items():
                if d + run <= limit and d + run < far.get(m, math.inf):
                    far[m] = d + run
                    heapq.heappush(heap, (d + run, m))
        return math.inf

    def reached(self, start):
        seen, stack = {start}, [start]
        while stack:
            fresh = [m for m in self.near[stack.pop()] if m not in seen]
            seen.update(fresh)
            stack += fresh
        return seen


def chains(doc, own=None):
    """The links between the street's own nodes, each with the nodes along it. Those are the first
    of the nodes, `own` of them, and every crossing and end."""
    own = doc["endpoint_nodes"] if own is None else own
    near = defaultdict(list)
    for k, (a, b, _) in enumerate(doc["edges"]):
        near[a].append((b, k))
        near[b].append((a, k))
    joint = [n < own or len(near[n]) != 2 for n in range(len(doc["nodes"]))]
    seen = set()
    for a in range(len(doc["nodes"])):
        for b, k in near[a] if joint[a] else ():
            if k in seen:
                continue
            chain = [a, b]
            seen.add(k)
            while not joint[chain[-1]]:
                b, k = next(e for e in near[chain[-1]] if e[1] not in seen)
                chain.append(b)
                seen.add(k)
            yield chain


def from_people(grid, main, was):
    """How far every cell of the ground is from the nearest place where somebody stood before."""
    free = np.ones(main.shape, bool)
    places = was["resident_places"]["patches"] if was else ()
    for spot in (spot for patch in places for spot in patch["spots"]):
        free[grid.cell(*spot["xz"])] = False
    if free.all():
        return np.full(main.shape, np.inf, np.float32)
    return (ndimage.distance_transform_edt(free) * grid.cell_m).astype(np.float32)


def straight(points, clear):
    """The fewest of the corners of a way that see one another."""
    way, anchor = [points[0]], 0
    for k in range(1, len(points)):
        if k > anchor + 1 and not clear(points[anchor], points[k]):
            anchor = k - 1
            way.append(points[anchor])
    return way + [points[-1]] if points[-1] != way[-1] else way


def keep_ways(old, nodes, edges, start, find, lay):
    """A link of the streets hangs on what one can see from its ends, so a barrel by a door can take
    one out where there is still room to walk. Lay such ways again, and return them, each by its
    length before and its corners. The next bake tries them first and lays them just so, and makes
    the same streets from the file that this one writes.

    `edges()` are the links between `nodes`. `find(p, q, limit, way)` gives the corners of a way
    between two of them: `way`, if the ground still lets it be, or else a short one, or None if that
    is over the limit. `lay(p, q, way)` adds it to both."""
    if not old:
        return []
    kept = []

    def look():
        now = Links(nodes, edges())
        linked = sorted(now.reached(start))
        tree = cKDTree([nodes[n] for n in linked])
        # Where two ways cross, each can have a node in the same place.
        for a, b in tree.query_pairs(1e-6):
            now.add(linked[a], linked[b], 0.0)
        return now, linked, tree

    now, linked, tree = look()

    def node(point):
        away, k = tree.query(point)
        return linked[k] if away <= PUSHED_M else None

    def again(run, a, b, way=None):
        nonlocal now, linked, tree
        p, q, round_m = node(a), node(b), max(run + FURTHER_M, run * FURTHER)
        if p is None or q is None or p == q or now.between(p, q, round_m) <= round_m:
            return
        way = find(p, q, run * ABOUT + ABOUT_M, way)
        if way:
            lay(p, q, way)
            # It can go over nodes that were there, and has some of its own.
            now, linked, tree = look()
            kept.append([run, *(list(map(float, corner)) for corner in way)])

    for run, *way in old.get("kept_ways", []):
        again(run, way[0], way[-1], way)
    places, rows = old["nodes"], []
    # What was laid after these, to a room or to a place that nothing led to, is not there yet.
    links = Links(places, old["edges"]).near
    late = lambda n: n >= old.get("laid", len(places)) or n >= old["endpoint_nodes"] and len(links[n]) == 1
    # A node that no link needed has been put in the middle of another, and is no end of a way.
    for chain in chains(old, 0):
        if not late(chain[0]) and not late(chain[-1]):
            way = [places[n] for n in chain]
            rows.append((sum(math.dist(a, b) for a, b in zip(way, way[1:])), way[0], way[-1]))
    for row in sorted(rows):
        again(*row)
    return kept
