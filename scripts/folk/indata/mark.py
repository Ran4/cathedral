"""Marken runt varje stånd: gångbart i båda städerna, gatunätets länkar, vagnarnas spår, tak, diskar.  mark.py UT.png"""
from vag import ROT, HAR, ARB
import json, math, re, sys
import numpy as np
from PIL import Image, ImageDraw
W = ROT+""; J = lambda p: json.load(open(f"{W}/{p}"))
food, sh = J("assets/world/food.json"), J("assets/world/shelters.json")["shelters"]
src = open(W + "/crates/cathedral-sim/src/round/cart_road.rs").read()
RUN = {m[1]: [tuple(map(float, q)) for q in re.findall(r"\((-?[\d.]+), (-?[\d.]+)\)", m[2])] for m in re.finditer(r"const (\w+): &\[Bend\] = &\[(.*?)\];", src, re.S)}
class City:
    def __init__(s, sub):
        d = J(f"assets/world/{sub}navigation.json"); s.N, s.E, g = d["nodes"], d["edges"], d["grid"]
        s.B = np.unpackbits(np.fromfile(f"{W}/assets/world/{sub}navigation.bin", "u1"))[:g["w"] * g["h"]].reshape(g["h"], g["w"]).astype(bool); s.g = g
        s.at = {}
        for q in d["sites"]: s.at.setdefault(q["name"], s.N[q["node"]]); s.at.setdefault(q["id"], s.N[q["node"]])
        for q in d["places"]: s.at[q["name"]] = s.N[q["node"]]
        T = lambda n: RUN["TERRACED_" + n] if sub and "TERRACED_" + n in RUN else RUN[n]
        G, S, L, D, K = (s.at[n] for n in ("The Wool Gate", "The Stone Gate", "Seven Lofts", "The Draper's Reach", "The Tallage")); K = (-214., 68.)
        s.ways = [[G, *T("WOOL_LOFTS"), L], [L, *T("LOFTS_DRAPERS"), D], [D, *T("DRAPERS_WOOL"), G], [S, *T("STONE_LOFTS"), L], [D, *T("DRAPERS_STONE"), S], [S, *T("STONE_TALLAGE"), K], [K, *T("TALLAGE_TURN"), T("STONE_TALLAGE")[-1]]]
    def op(s, x, z):
        g = s.g; i, j = int((z - g["z0"]) // g["cell_m"]), int((x - g["x0"]) // g["cell_m"]); return 0 <= i < g["h"] and 0 <= j < g["w"] and bool(s.B[i, j])
if __name__ == "__main__":
    C = [City(""), City("terraces/")]; solids = J("assets/world/collision_footprints.json"); rings = solids if isinstance(solids, list) else next(v for v in solids.values() if isinstance(v, list))
    rings = [r.get("polygon") or r.get("ring") or r.get("points") if isinstance(r, dict) else r for r in rings]
    S = [(s["name"], *(C[0].at[s["site"]][k] + s["pitch_offset"][k] for k in (0, 1)), C[0].at[s["site"]]) for s in food["stalls"]]
    views = {"wick": (-14, 251, 22), "bell": (32, -178, 15), "ox": (-231, -326, 15), "tallage": (-214, 64, 13), "green": (-214, -253, 16), "gradine": (2, 132, 13), "yard": (223, 109, 13)}
    for name, (cx, cz, R) in views.items():
        P = 1100; k = P / (2 * R); im = Image.new("RGB", (P, P), (70, 60, 55)); d = ImageDraw.Draw(im); X = lambda x, z: ((x - cx + R) * k, (z - cz + R) * k)
        n = int(2 * R / .25)
        for a in range(n):
            for b in range(n):
                x, z = cx - R + (a + .5) * .25, cz - R + (b + .5) * .25; o = (C[0].op(x, z), C[1].op(x, z))
                if any(o): d.rectangle([*X(x - .125, z - .125), *X(x + .125, z + .125)], fill=(225, 222, 210) if all(o) else (240, 200, 160) if o[0] else (170, 200, 235))
        for q in sh:
            if q["cover"] == "canvas" or q["capacity"] <= 12: d.polygon([X(*p) for p in q["polygon_xz"]], outline=(150, 90, 200))
        for r in rings:
            if r and all(abs(p[0] - cx) < R + 30 and abs(p[1] - cz) < R + 30 for p in r): d.polygon([X(*p[:2]) for p in r], outline=(20, 20, 20))
        for c, col in ((C[0], (90, 160, 90)), (C[1], (60, 90, 200))):
            for e in c.E:
                a, b = c.N[e[0]], c.N[e[1]]
                if min(abs(a[0] - cx), abs(b[0] - cx)) < R and min(abs(a[1] - cz), abs(b[1] - cz)) < R: d.line([X(*a), X(*b)], fill=col, width=2)
            for w in c.ways: d.line([X(*p) for p in w], fill=(200, 60, 40), width=5)
        for (nm, x, z, node) in S:
            if abs(x - cx) < R and abs(z - cz) < R: d.ellipse([*X(x - .3, z - .3), *X(x + .3, z + .3)], fill=(220, 30, 30)); d.text(X(x + .4, z - .5), nm.replace("The ", ""), fill=(120, 0, 0)); d.ellipse([*X(node[0] - .2, node[1] - .2), *X(node[0] + .2, node[1] + .2)], fill=(0, 0, 0))
        for g in range(int(cx - R), int(cx + R) + 1):
            if g % 5 == 0: d.text(X(g, cz - R + .2), str(g), fill=(255, 255, 0)); d.line([X(g, cz - R), X(g, cz - R + .5)], fill=(255, 255, 0))
        for g in range(int(cz - R), int(cz + R) + 1):
            if g % 5 == 0: d.text(X(cx - R + .2, g), str(g), fill=(255, 255, 0))
        im.save(ARB+f"/mark-{name}.png")
