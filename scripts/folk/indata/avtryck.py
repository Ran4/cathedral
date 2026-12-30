"""Stadens avtryck, som checkpoint::geometry_fingerprint räknar det.  avtryck.py KOPIA [KOPIA …]"""
from vag import ROT, HAR, ARB
import json, math, struct, sys
from pathlib import Path
M = (1 << 64) - 1; WALK_Y = 0.91
class Fnv:
    def __init__(s): s.h = 0xCBF29CE484222325
    def __call__(s, raw):
        h = s.h
        for b in raw: h = ((h ^ b) * 0x1_0000_0000_01B3) & M
        s.h = h
u = lambda n: struct.pack("<Q", n); f = lambda v: struct.pack("<d", v)
flat = lambda v: json.dumps(v, separators=(",", ":"), ensure_ascii=False).encode()
def number(v): return float(v)
def areas(d):
    c = d["coordinate_system"]; p = lambda v: {k: float(v[k]) for k in "xyz"}
    return {"schema_version": d["schema_version"], "coordinate_system": {k: c[k] for k in ("units", "north", "east", "up")},
            "areas": [{"id": a["id"], "label": a["label"], "boxes": [{"min_m": p(b["min_m"]), "max_m": p(b["max_m"])} for b in a["boxes"]]} for a in d["areas"]]}
def shelter(s):
    return {"id": s["id"], "label": s["label"], "polygon_xz": [[float(x), float(z)] for x, z in s["polygon_xz"]], "route_node": s["route_node"], "access": s.get("access", "public"),
            "capacity": s.get("capacity", 12), "spread_radius_m": float(s.get("spread_radius_m", 2.0)), "cover": s["cover"], "offices": s.get("offices", [])}
def fingerprint(root, sub):
    w = root / "assets/world"; d = json.loads((w / sub / "navigation.json").read_text()); r = json.loads((w / "rooms.json").read_text()); g = d["grid"]
    raw = (w / sub / "navigation.bin").read_bytes(); nodes = [list(map(float, n)) for n in d["nodes"]]; baked = len(nodes); near = [[] for _ in nodes]
    for a, b, _ in d["edges"]: near[a].append(b); near[b].append(a)
    def cell(c, k): i = k * g["w"] + c; return 0 <= c < g["w"] and 0 <= k < g["h"] and raw[i >> 3] >> (7 - (i & 7)) & 1
    def clear(a, b):
        A, B = (((p[0] - g["x0"]) / g["cell_m"], (p[1] - g["z0"]) / g["cell_m"]) for p in (a, b)); t = [0., 1.]
        for s, e in zip(A, B):
            if abs(e - s) >= 1e-12: t += [q for q in ((l - s) / (e - s) for l in range(math.ceil(min(s, e)), math.floor(max(s, e)) + 1)) if 0 < q < 1]
        t.sort(); side = lambda v: (round(v) - 1, round(v)) if abs(v - round(v)) < 1e-8 else (math.floor(v),)
        return all(cell(c, k) for q in t + [(p + q) / 2 for p, q in zip(t, t[1:])] for c in side(A[0] + (B[0] - A[0]) * q) for k in side(A[1] + (B[1] - A[1]) * q))
    index = {n["id"]: i for i, n in enumerate(r["nodes"])}; pairs = [(baked + index[a], baked + index[b]) for a, b in r["edges"]]
    for i, n in enumerate(r["nodes"]):
        x, y, z = n["at"]
        if y > WALK_Y + .08: continue
        some = sorted((math.sqrt((x - p[0]) ** 2 + (y - WALK_Y) ** 2 + (z - p[1]) ** 2), k) for k, p in enumerate(nodes[:baked]) if abs(x - p[0]) <= 30 and abs(z - p[1]) <= 30)
        pairs.append((baked + i, next(k for q, k in some if q <= 30 and clear((x, z), nodes[k]))))
    for n in r["nodes"]: nodes.append([float(n["at"][0]), float(n["at"][2])]); near.append([])
    for a, b in pairs: near[a].append(b); near[b].append(a)
    h = Fnv(); h(u(len(nodes))); h(b"".join(f(v) for n in nodes for v in n))
    for p in d["places"]: h(p["name"].encode() + u(p["node"]))
    for p in d["doors"]: h(p["building"].encode() + u(p["node"]))
    home = d["resident_places"]
    for p in home["patches"]: h(p["id"].encode() + u(len(p["spots"])))
    h(u(len(home["shelter_spots"])))
    for n in r["nodes"]: h(f(float(n["at"][1])))
    for t in r["thresholds"]: h(t["id"].encode() + u(index[t["node"]]))
    for p in r["furniture"]: h(p["id"].encode() + b"\xff")
    if sub:
        rows = (root / "crates/cathedral-sim/src/terrain/walls.tsv").read_text().splitlines()[1:]
        h(b"".join(f(float(v)) for row in rows for c in row.split("\t") for v in c.split(",")))
        h(b"".join(u(a) + u(b) for a, to in enumerate(near) for b in to))
    h(flat(areas(json.loads((w / "areas.json").read_text()))))
    for s in json.loads((w / "shelters.json").read_text())["shelters"]: h(flat(shelter(s)))
    return h.h
for root in sys.argv[1:]:
    a, b = (fingerprint(Path(root), s) for s in ("", "terraces")); print(root.rsplit("/", 1)[-1], a, hex(a), b)
