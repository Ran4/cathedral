"""Talen som en bakning ändrar i proven: före -> efter.  tal.py [FÖRE]

Talet "före" ska vara det som står i provet i dag. Är det inte det räknar det här skriptet fel, och inte provet. Efter bygge
54 är de 988, 931, (6830, 24) och 1312. Nycklarna nedan heter efter talen i bygge 53."""
from vag import ROT, HAR, ARB
import json, math, re, sys
import numpy as np
R = ROT+"/".rstrip("/"); F = sys.argv[1] if len(sys.argv) > 1 else ARB+"/fore"
plan = json.load(open(R + "/lore/places/ombreval_buildings.json")); poly = {b["id"]: b["polygon"] for b in plan["buildings"]}
oven = re.search(r'BUILDING: &str = "([^"]+)"', open(R + "/src/city/oven.rs").read())[1]
NONE = {oven, "named_ilvane_chapel", "named_anchorhold", "gate_stone_1", "gate_river_1", "gate_river_2"}
src = open(R + "/crates/cathedral-sim/src/street_surface/tests/city.rs").read()
ROOMS = [(m[1], int(m[2])) for m in re.finditer(r'\("(\w+)", (\d+)\),', src[src.index("const ROOMS"):src.index("];", src.index("const ROOMS"))])]

def inside(x, z, ring):
    hit = np.zeros(x.shape, bool)
    for (ax, az), (bx, bz) in zip(ring, ring[1:] + ring[:1]):
        if az != bz: hit ^= ((az > z) != (bz > z)) & (x < (bx - ax) * (z - az) / (bz - az) + ax)
    return hit

def numbers(world, homes, sub):
    d = json.load(open(f"{world}/{sub}navigation.json")); g = d["grid"]; N = d["nodes"]
    live = {p["home_building"] for p in d["resident_places"]["patches"] if p["home_building"]}
    door = {q["building"]: q for q in d["doors"]}; points = [tuple(N[q["node"]]) for q in d["doors"]]
    own = {h["building"] for h in homes.values() if (q := door.get(h["building"])) and (q["edge"], q["node"]) == (h["edge"], h["door_node"]) and N[q["node"]] == h["point"]}
    open_ = {b for b in (own | live) - NONE if b in door and points.count(tuple(N[door[b]["node"]])) == 1}
    spots = [(s["xz"], p["home_building"]) for p in d["resident_places"]["patches"] if p["home_building"] for s in p["spots"]]
    bits = np.unpackbits(np.fromfile(f"{world}/{sub}navigation.bin", np.uint8), count=g["w"] * g["h"]).reshape(g["h"], g["w"]) > 0
    rooms = {}
    for name, _ in ROOMS:
        ring = np.array(poly[name]); (c0, r0), (c1, r1) = (((v - (g["x0"], g["z0"])) / g["cell_m"]).astype(int) for v in (ring.min(0) - 1, ring.max(0) + 2))
        r, c = np.mgrid[r0:r1, c0:c1]; rooms[name] = int((bits[r0:r1, c0:c1] & inside(g["x0"] + (c + .5) * g["cell_m"], g["z0"] + (r + .5) * g["cell_m"], poly[name])).sum())
    return {"dörrar som öppnas (988)": len(open_), "av dem med extra boende (931)": len({door[b]["node"] for b in open_ & live}),
            "egna platser (7091, 26)": (len(spots), sum(math.dist(at, N[door[h]["node"]]) > 20 for at, h in spots)), "rum": rooms}

for sub in ("", "terraces/"):
    old, new = (numbers(w, json.load(open(w + "/homes.json"))["homes"], sub) for w in (F + "/assets/world", R + "/assets/world"))
    print("==", sub or "platt")
    for k in old: print("  ", k, old[k], "->", new[k]) if k != "rum" else print("   rum", {n: (old[k][n], new[k][n]) for n in old[k] if old[k][n] != new[k][n]}, "| i provet", dict(ROOMS), "| förr räknat", old[k])
