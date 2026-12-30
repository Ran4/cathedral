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
where they went. New nodes come last. A way through ground that has been opened is not looked for:
that, and a door that has to move, wants the full bakes ("After a change" in
scripts/terrain/README.md).

All four files are sources as well as made. Take back all of them before another try.
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts/terrain")]

import bake_navigation as level  # noqa: E402
import bake_terrace_navigation as terraces  # noqa: E402
import door_props  # noqa: E402
from bake_resident_places import bake_resident_places, segment_exact, without_people  # noqa: E402
from bake_route_clearance import corridor  # noqa: E402
from nav_links import ground_of  # noqa: E402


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
    terraces.see_rooms(graph)
    for a, b in graph.edges:
        assert segment_exact(streets, graph.nodes[a], graph.nodes[b]), (a, b)
    doc["edges"] = terraces.as_before(doc, graph, corridor(streets))
    doc["nodes"] = [list(p) for p in graph.nodes]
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
