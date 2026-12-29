"""How far it is along the streets, for both bakes, and which ways of before they have lost."""
import heapq
import math
from collections import defaultdict

from scipy.spatial import cKDTree

# People had a way, and the streets of today lead them as much as this further round.
FURTHER_M, FURTHER = 10.0, 1.3
# It is laid again if the ground lets them go about as straight as they did.
ABOUT, ABOUT_M = 1.25, 3.0
# An end of it that something has pushed aside is still the same end.
PUSHED_M = 2.0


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


def chains(doc):
    """The links between the street's own nodes, each with the nodes along it."""
    near = defaultdict(list)
    for k, (a, b, _) in enumerate(doc["edges"]):
        near[a].append((b, k))
        near[b].append((a, k))
    joint = [n < doc["endpoint_nodes"] or len(near[n]) != 2 for n in range(len(doc["nodes"]))]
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


def keep_ways(old, nodes, edges, start, lay):
    """A link of the streets hangs on what one can see from its ends, so a barrel by a door can take
    one out where there is still room to walk. Lay such ways again, and return them. The next bake
    lays them first, so that it makes the same streets from the file that this one writes.

    `edges()` are the links between `nodes`, and `lay(p, q, limit)` adds the shortest way between two
    of them to both and tells how long it is, or adds nothing if that is over the limit."""
    if not old:
        return []
    kept = []

    def look():
        now = Links(nodes, edges())
        linked = sorted(now.reached(start))
        return now, linked, cKDTree([nodes[n] for n in linked])

    now, linked, tree = look()

    def node(point):
        away, k = tree.query(point)
        return linked[k] if away <= PUSHED_M else None

    def again(a, b, limit, is_lost):
        nonlocal now, linked, tree
        p, q = node(a), node(b)
        if p is None or q is None or p == q or not is_lost(p, q):
            return
        run = lay(p, q, limit)
        if run is not None:
            # It can go over nodes that were there, and has some of its own.
            now, linked, tree = look()
            kept.append([list(nodes[p]), list(nodes[q]), round(run, 3)])

    for a, b, run in old.get("kept_ways", []):
        again(a, b, run + 1.0, lambda p, q: True)
    places, rows = old["nodes"], []
    for chain in chains(old):
        run = sum(math.dist(places[a], places[b]) for a, b in zip(chain, chain[1:]))
        rows.append((run, places[chain[0]], places[chain[-1]]))
    for run, a, b in sorted(rows):
        limit = max(run + FURTHER_M, run * FURTHER)
        again(a, b, run * ABOUT + ABOUT_M, lambda p, q: now.between(p, q, limit) > limit)
    return kept
