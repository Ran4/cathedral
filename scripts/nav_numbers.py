# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Keep the numbers of the street nodes through a bake.

The bake numbers its nodes in the order in which it finds them, so one new stone gives nearly
every node after it another number. Homes, places, shelters, tests and the ways round some
buildings name nodes by number. So the full bake in `bake_navigation.py` ends here: a node that
lies where one lay before takes its old number again, and only what has come or gone is new.

    nav_numbers.py OLD.json    what has another place in the city of today than in an older file
"""
import json
import math
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# A node that has only been pushed aside by something new is still the same one.
PUSHED_M = 1.0


def numbers(nodes, streets, old, old_streets):
    """The number of every node, from its place in the older file. The first `streets` nodes
    are the ends of streets and stay before the rest, which lie along the way."""
    number = [None] * len(nodes)
    for first, last, old_last in (0, streets, old_streets), (streets, len(nodes), len(old)):
        old_first = 0 if first == 0 else old_streets
        # A number counts only where its sort still has it.
        free = set(range(first, last))
        lay = defaultdict(list)
        for n in range(old_first, min(old_last, len(old))):
            if n in free:
                lay[tuple(old[n])].append(n)
        same = defaultdict(list)
        for k in range(first, last):
            same[tuple(nodes[k])].append(k)
        for place, here in same.items():
            for k, n in zip(here, lay.get(place, ())):
                number[k] = n
                free.remove(n)
        # Then the nearest first, among those of which nothing was left.
        gone = [n for n in sorted(free) if old_first <= n < min(old_last, len(old))]
        new = [k for k in range(first, last) if number[k] is None]
        near = ((math.dist(nodes[k], old[n]), n, k) for k in new for n in gone)
        for _, n, k in sorted(pair for pair in near if pair[0] <= PUSHED_M):
            if number[k] is None and n in free:
                number[k] = n
                free.remove(n)
        for k, n in zip((k for k in new if number[k] is None), sorted(free)):
            number[k] = n
        # Nodes in one place are told apart by their order alone, so keep that as well.
        for here in same.values():
            for k, n in zip(here, sorted(number[k] for k in here)):
                number[k] = n
    return number


def keep_numbers(doc, old):
    """Give the nodes of a new bake the numbers that they have in `old`, wherever they are
    named. A bake of an unchanged city comes out as it was."""
    number = numbers(doc["nodes"], doc["endpoint_nodes"], old["nodes"], old["endpoint_nodes"])
    nodes = [None] * len(number)
    for n, place in zip(number, doc["nodes"]):
        nodes[n] = place
    doc["nodes"] = nodes
    doc["edges"] = [[number[a], number[b], width] for a, b, width in doc["edges"]]
    for named in *doc["places"], *doc["sites"], *doc["doors"]:
        named["node"] = number[named["node"]]
    doc["reference"] = {name: number[n] for name, n in doc["reference"].items()}
    for patch in doc["resident_places"]["patches"]:
        patch["graph_node"] = number[patch["graph_node"]]


def moved(old, new):
    """The numbers that have another place in the new file, with how far off that is."""
    both = zip(old["nodes"], new["nodes"])
    away = {n: math.dist(a, b) for n, (a, b) in enumerate(both) if a != b}
    return away | {n: math.inf for n in range(len(new["nodes"]), len(old["nodes"]))}


def main():
    old = json.loads(Path(sys.argv[1]).read_text())
    new = json.loads((ROOT / "assets/world/navigation.json").read_text())
    away = moved(old, new)
    print(f"{len(old['nodes'])} nodes were, {len(new['nodes'])} are; {len(away)} numbers have another place")
    for roof in json.loads((ROOT / "assets/world/shelters.json").read_text())["shelters"]:
        if roof["route_node"] in away:
            print(f"shelters.json: {roof['id']} is reached by {roof['route_node']}, {away[roof['route_node']]:.2f} m from where it was")
    # Where the code names a node by its number. This finds more than nodes, so read the lines.
    found = subprocess.run(["git", "grep", "-nIE", r"(node|nav|NAV)", "--", "crates/*.rs", "src/*.rs"],
                           cwd=ROOT, capture_output=True, text=True, check=True).stdout
    for line in found.splitlines():
        where, row, text = line.split(":", 2)
        for n in sorted({int(n) for n in re.findall(r"(?<![\w.])\d{2,5}(?![\w.])", text)} & away.keys()):
            print(f"{where}:{row}: {n} is {away[n]:.2f} m from where it was: {text.strip()[:110]}")


if __name__ == "__main__":
    main()
