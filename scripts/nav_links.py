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
# An end of it that something has pushed aside is still the same end. Where it met the middle of a
# long link no node need be left, and then it is led to the nearest one in sight.
PUSHED_M, SIGHT_M = 2.0, 8.0
# Beside a front nobody gets a place as near a way as this (`exclusion_mask` in
# `bake_resident_places.py`). It is looked for a little further off, or its corners would follow the
# edge of every place.
TAKES_M, PEOPLE_M, LOOK_M = 1.85, 1.85, 2.05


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

    def past(self, start, ends):
        """How far it is to each of the ends, by none of the others."""
        far, heap = {start: 0.0}, [(0.0, start)]
        while heap:
            d, n = heapq.heappop(heap)
            if d > far[n] or n in ends and n != start:
                continue
            for m, run in self.near[n].items():
                if d + run < far.get(m, math.inf):
                    far[m] = d + run
                    heapq.heappush(heap, (d + run, m))
        return far

    def reached(self, start):
        seen, stack = {start}, [start]
        while stack:
            fresh = [m for m in self.near[stack.pop()] if m not in seen]
            seen.update(fresh)
            stack += fresh
        return seen


def chains(doc, own=None, fixed=()):
    """The links between the street's own nodes, each with the nodes along it. Those are the first
    of the nodes, `own` of them, and every crossing and end, and what else is `fixed`."""
    own = doc["endpoint_nodes"] if own is None else own
    near = defaultdict(list)
    for k, (a, b, _) in enumerate(doc["edges"]):
        near[a].append((b, k))
        near[b].append((a, k))
    joint = [n < own or len(near[n]) != 2 or n in fixed for n in range(len(doc["nodes"]))]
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


def ground_of(path, grid):
    """The ground as it lies in a file, or None if there is none that fits."""
    bits = np.unpackbits(np.fromfile(path, np.uint8)) if path.exists() else ()
    return bits[:grid.w * grid.h].reshape(grid.h, grid.w) > 0 if len(bits) >= grid.w * grid.h else None


class Before:
    """The streets of before, for asking how a door or a place was led to them."""

    def __init__(self, doc, grid):
        self.nodes, self.grid = doc["nodes"], grid
        self.near = Links(self.nodes, doc["edges"]).near
        self.at = {grid.cell(*self.nodes[n]): n for n in reversed(range(len(self.nodes)))}

    def way(self, cell, here, clear, limit):
        """The way from there by links that nothing shuts to the first of the cells `here`, by its
        corners, or None if it is over the limit."""
        start, came = self.at.get(cell), {}
        far, heap = {start: 0.0}, [(0.0, start)] if start is not None else []
        while heap:
            d, n = heapq.heappop(heap)
            if d > far[n]:
                continue
            end = self.grid.cell(*self.nodes[n])
            if n != start and end in here and math.dist(self.grid.world(*end), self.nodes[n]) < 1e-3:
                way = [n]
                while way[-1] != start:
                    way.append(came[way[-1]])
                return self.corners([self.nodes[n] for n in reversed(way)])
            for m, run in self.near[n].items():
                if d + run <= limit and d + run < far.get(m, math.inf) and clear(self.nodes[n], self.nodes[m]):
                    far[m], came[m] = d + run, n
                    heapq.heappush(heap, (d + run, m))
        return None

    def corners(self, way):
        """A long link has nodes along it, and they are not in the middle of any cell."""
        corners = [way[0]]
        for (px, pz), (qx, qz) in zip(way[1:], way[2:]):
            x, z = corners[-1]
            if abs((px - x) * (qz - z) - (pz - z) * (qx - x)) > 1e-5 * math.dist((x, z), (qx, qz)):
                corners.append((px, pz))
        cells = [self.grid.cell(*corner) for corner in (*corners, way[-1])]
        middles = all(math.dist(self.grid.world(*cell), p) < 1e-3 for cell, p in zip(cells, (*corners, way[-1])))
        return cells if middles else None


def from_people(grid, main, was):
    """How far every cell of the ground is from the nearest place where somebody stood before. The
    streets of before went clear of them all, however near, and count as far away."""
    free = np.ones(main.shape, bool)
    places = was["resident_places"]["patches"] if was else ()
    for spot in (spot for patch in places for spot in patch["spots"]):
        free[grid.cell(*spot["xz"])] = False
    if free.all():
        return np.full(main.shape, np.inf, np.float32)
    away = (ndimage.distance_transform_edt(free) * grid.cell_m).astype(np.float32)
    ends = np.array([[was["nodes"][n] for n in edge[:2]] for edge in was["edges"]])
    for a, b in ends:
        along = np.linspace(a, b, max(2, math.ceil(math.dist(a, b) / 0.01)))
        cells = ((along - (grid.x0, grid.z0)) / grid.cell_m).astype(int)
        away[cells[:, 1], cells[:, 0]] = np.inf
    return away


def over_people(grid, people, way):
    """Would a way take a place where somebody stood? None of the ways of before does."""
    for a, b in zip(way, way[1:]):
        along = np.linspace(a, b, max(2, math.ceil(math.dist(a, b) / 0.1)))
        cells = ((along - (grid.x0, grid.z0)) / grid.cell_m).astype(int)
        if (people[cells[:, 1], cells[:, 0]] < TAKES_M).any():
            return True
    return False


def straight(points, clear):
    """The fewest of the corners of a way that see one another."""
    way, anchor = [points[0]], 0
    for k in range(1, len(points)):
        if k > anchor + 1 and not clear(points[anchor], points[k]):
            anchor = k - 1
            way.append(points[anchor])
    return way + [points[-1]] if points[-1] != way[-1] else way


def keep_ways(old, nodes, edges, start, find, lay, sees, log):
    """A link of the streets hangs on what one can see from its ends, so a barrel by a door can take
    one out where there is still room to walk. Lay such ways again, and return them, each by its
    length before and its corners. The next bake tries them first and lays them just so, and makes
    the same streets from the file that this one writes.

    `edges()` are the links between `nodes`. `find(p, q, limit, far, way)` gives the corners of a
    way between two of them: `way`, if the ground still lets it be, or else a short one. That may be
    as long as `far` if it keeps off the people, and None is over the limit. `lay(p, q, way)` adds it to both, and `sees(a, b)` tells if one can go straight
    from one place to another."""
    if not old:
        return []
    kept, lost, gone = [], [], []

    def look():
        now = Links(nodes, edges())
        linked = sorted(now.reached(start))
        return now, linked, cKDTree([nodes[n] for n in linked])

    now, linked, tree = look()

    def node(point):
        """How far it is to the end of a way that was here, and its nodes: where two ways cross, each
        can have one in the same place."""
        away, near = tree.query(point, k=min(24, len(linked)), distance_upper_bound=SIGHT_M)
        near = sorted((round(float(d), 6), linked[k]) for d, k in zip(away, near) if k < len(linked))
        shut = not sees(point, point)
        for d, n in near:
            if d == 0 or (d <= PUSHED_M if shut else sees(point, nodes[n])):
                return d, [m for e, m in near if e == d and math.dist(nodes[m], nodes[n]) < 1e-6]
        return 0.0, []

    def again(run, a, b, way=None):
        nonlocal now, linked, tree
        (from_a, ps), (from_b, qs) = node(a), node(b)
        run += from_a + from_b
        round_m = max(run + FURTHER_M, run * FURTHER)
        if set(ps) & set(qs) or any(now.between(p, q, round_m) <= round_m for p in ps for q in qs):
            return
        if not ps or not qs:
            gone.append((run, a, b))
            return
        way = find(ps[0], qs[0], run * ABOUT + ABOUT_M, round_m, way)
        if not way:
            lost.append((run, a, b))
            return
        lay(ps[0], qs[0], way)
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
    # Where a crossing is gone as well, the ways that met there are one from each of the crossings
    # round it to the next.
    crossings, gone = Links([], []), [(run, tuple(a), tuple(b)) for run, a, b in gone]
    for run, a, b in gone:
        crossings.add(a, b, run)
    left = sorted(point for point in crossings.near if node(point)[1])
    through = []
    for k, a in enumerate(left):
        far = crossings.past(a, set(left))
        through += [(far[b], a, b) for b in left[k + 1:] if b in far]
    lost += [row for row in gone if len(crossings.reached(row[1]) & set(left)) < 2]
    gone = []
    for row in sorted(through):
        again(*row)
    log(f"ways of before that were laid again: {len(kept)}, with {len(through)} looked for past a crossing "
        f"that is gone, and lost: {len(lost) + len(gone)}")
    lost += gone
    for run, a, b in lost:
        log("  lost: %.0f m from (%.1f, %.1f) to (%.1f, %.1f)" % (run, *a, *b))
    return kept
