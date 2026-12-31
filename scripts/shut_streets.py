# /// script
# requires-python = ">=3.12"
# dependencies = ["numba==0.68.1", "numpy==2.5.5", "pillow==13.0.0", "scipy==1.18.1"]
# ///
"""Lead people round something new in both cities, and leave the rest of the streets as they lie.

    shut_streets.py            write navigation.json and .bin of the level city and of the terraces
    shut_streets.py --check    compare them with what it would write

A full bake makes the streets anew, and then a barrel by one door can change which street the next
is led to. This takes the streets as they are and lays again only the links that something shuts,
as near to where they were as there is room. No other link and no number changes, so that people go
where they went. New nodes come last. Where two streets of the level city meet without a link it lays
one, as the full bake of the terraces does there. A way through ground that has been opened is not looked for:
that, and a door that has to move, wants the full bakes ("After a change" in
scripts/terrain/README.md).

All four files are sources as well as made. Take back all of them before another try.
"""
import hashlib
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts/terrain")]

import numpy as np  # noqa: E402

import bake_navigation as level  # noqa: E402
import bake_terrace_navigation as terraces  # noqa: E402
import door_props  # noqa: E402
from bake_resident_places import bake_resident_places, segment_exact, without_people  # noqa: E402
from bake_route_clearance import corridor  # noqa: E402
from nav_links import TAKES_M, Links, ground_of  # noqa: E402
from scipy.spatial import cKDTree  # noqa: E402

# Two streets meet without a link where a node of the one is so near a node of the other, over open ground, and it
# is farther than so to walk from one to the other.
NEAR_M, ROUND_M = 12.0, 90.0
# No link may give people another way between these two places of the level city. On the first one the pigs are
# driven home, and turn off at the alleys that src/smart_actors/pigs/route.rs names. The second goes through The
# Needle, where whoever passes covers an eye (src/smart_actors/body/needle.rs).
KEPT = ("The River Gate", "Chain Well"), ("Cinder Row", "Dawn Bearer statue")


def close_gaps(graph, surface, people, kept):
    """Link the streets where they meet, the nearest first, until nobody is sent round for a few metres. Not over the
    place of anybody: nobody stands in a street, and a house would lose those who stand before it. Nor where
    one would have a shorter way between two nodes in `kept`. Gives the links."""
    count, runs, old = 0, 0, {frozenset(edge) for edge in graph.edges}

    def takes(p, q):
        p, way = np.array(p), np.subtract(q, p)
        along = np.clip((people - p) @ way / (way @ way), 0.0, 1.0)
        return np.hypot(*(people - p - along[:, None] * way).T).min() < TAKES_M

    def ends_of(links):
        """How far it is from both ends of every way that is kept, and from the one to the other."""
        far = [[links.past(end, ()) for end in way] for way in kept]
        return [(here, there, here[way[1]]) for (here, there), way in zip(far, kept)]

    def shorter(a, b, run):
        return any(min(here[a] + there[b], here[b] + there[a]) + run < long - 1e-6 for here, there, long in ways)

    while True:
        now, before = Links(graph.nodes, graph.edges), count
        ways = ends_of(now)
        on = sorted(now.near)
        places = [graph.nodes[n] for n in on]
        near = cKDTree(places).query_pairs(NEAR_M)
        near = sorted((math.dist(places[i], places[j]), on[min(i, j)], on[max(i, j)]) for i, j in near)
        for run, a, b in near:
            ends = graph.nodes[a], graph.nodes[b]
            if now.between(a, b, ROUND_M) <= ROUND_M or not segment_exact(surface, *ends):
                continue
            if takes(*ends) or shorter(a, b, run):
                continue
            now.add(a, b, run)
            graph.lay(a, b, ends)
            count, runs = count + 1, runs + run
            ways = ends_of(now)
        # What lies on the new links can be near another street in its turn.
        if count == before:
            break
    level.log(f"places where two streets met without a link: {count}, {runs:.0f} m")
    return sorted(sorted(edge) for edge in {frozenset(edge) for edge in graph.edges} - old)


def level_city():
    plan = json.loads(level.PLAN_PATH.read_text())
    grid = level.Grid(plan)
    doc, old = (json.loads(level.OUT_JSON.read_text()) for _ in range(2))
    if hashlib.sha256(level.OUT_BIN.read_bytes()).hexdigest() != old["grid"]["bitset_sha256"]:
        raise SystemExit("the ground is not that of the streets; take back the files of both cities")
    stood_on = ground_of(level.OUT_BIN, grid)
    main, shut, told = level.with_things(plan, grid, level.stands_of(doc), doc)
    streets = level.Surface(grid, main)
    streets.ways = []
    level.log(f"ground that has been opened, and is not made use of: {(main & ~stood_on).sum()} cells")
    solid = level.collision_footprints() + level.not_exported(False) + level.whole_houses(plan)
    outside = level.build_walkable(plan, grid, footprints=solid)
    outside = level.Surface(grid, door_props.largest(outside & main))
    graph = terraces.lay_shut(doc, streets, outside)
    # The pictures of what lies on the streets have a path along every link but these (scripts/gator/mask.py).
    people = np.array([spot["xz"] for patch in old["resident_places"]["patches"] for spot in patch["spots"]])
    named = {place["name"]: place["node"] for place in doc["places"]}
    unpaved = close_gaps(graph, outside, people, [[named[name] for name in way] for way in KEPT])
    terraces.see_rooms(graph)
    for a, b in graph.edges:
        assert segment_exact(streets, graph.nodes[a], graph.nodes[b]), (a, b)
    doc["edges"] = terraces.as_before(doc, graph, corridor(streets))
    doc["nodes"] = [list(p) for p in graph.nodes]
    now = {frozenset(edge) for edge in graph.edges}
    doc["unpaved_ways"] = [way for way in doc.get("unpaved_ways", []) if frozenset(way) in now] + unpaved
    raw, hashes = level.walkable_bitset(plan, grid, shut)
    doc["grid"].update(hashes)
    doc.update(told)
    doc["resident_places"] = bake_resident_places(plan, streets, doc, ROOT, old=old, before=stood_on)
    level.log(f"houses that have lost their people: {', '.join(without_people(old, doc)) or 'none'}")
    patches = doc["resident_places"]["patches"]
    level.log(f"{len(doc['nodes'])} nodes, {len(doc['edges'])} edges, {len(patches)} resident patches "
              f"with {sum(p['capacity'] for p in patches)} spots")
    return terraces.files(doc, raw)


def main():
    check, wrong = "--check" in sys.argv[1:], []
    # Nothing is written before both are made. The second only reads where the doors and the places
    # are in the file of the first, and those stay.
    both = (level.OUT_JSON.parent, level_city()), (terraces.OUT, terraces.bake(shut_only=True))
    for folder, made in both:
        for name, raw in made.items():
            if not check:
                (folder / name).write_bytes(raw)
            elif (folder / name).read_bytes() != raw:
                wrong.append(str(folder / name))
    sys.exit(f"not what the script makes: {wrong}" if wrong else 0)


if __name__ == "__main__":
    main()
