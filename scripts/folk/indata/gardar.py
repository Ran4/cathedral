"""Går någon för nära det som står på gatorna och gårdarna?  gardar.py [--flytta]

Samma mätning som provet what_stands_on_the_street_is_in_nobodys_way (src/city/fronts/tests.rs), men den stannar inte vid
det första: raderna "thing" i assets/places/*.tsv mot varje länk, plats och stig inom 20 m, var tjugonde centimeter.

En väg som är fri i nätets rutor kan ändå gå några centimeter för nära ett hörn. --flytta knuffar då en nod så lite som det
går, högst 30 cm, och skriver nätet. Kör sedan scripts/shut_streets.py utan att lägga tillbaka näten: den räknar om
bredderna och stigarna och lämnar resten. Kör till sist det här igen."""
from vag import ROT, HAR, ARB
import glob, json, math, sys
import numpy as np
LANE = 0.7

def rings(terraced):
    for path in sorted(glob.glob(ROT + "/assets/places/*.tsv")):
        for line in open(path):
            word, *rest = line.rstrip("\n").split("\t")
            if word == "thing" and int(rest[1]) & (2 if terraced else 1):
                v = list(map(float, rest[4:])); yield path.split("/")[-1][:-4], rest[0], np.array(list(zip(v[::2], v[1::2])))

def away(points, ring):
    """Avståndet från varje punkt till ringen, 0 inne i den."""
    best, inside = np.full(len(points), np.inf), np.zeros(len(points), bool)
    for a, b in zip(ring, np.roll(ring, -1, 0)):
        d = b - a; t = np.clip(((points - a) @ d) / (d @ d), 0, 1)
        best = np.minimum(best, np.hypot(*(points - a - t[:, None] * d).T))
        with np.errstate(all="ignore"):
            inside ^= ((a[1] > points[:, 1]) != (b[1] > points[:, 1])) & (points[:, 0] < (b[0] - a[0]) * (points[:, 1] - a[1]) / (b[1] - a[1]) + a[0])
    return np.where(inside, 0, best)

def check(doc, terraced):
    all_rings = list(rings(terraced)); starts = np.array([r[0] for *_, r in all_rings]); N = np.array(doc["nodes"]); wrong, seen = [], 0
    def clear(a, b, room, who):
        a, b = np.array(a, float), np.array(b, float)
        steps = max(1, math.ceil(math.dist(a, b) / 0.2)); points = a + (b - a) * (np.arange(steps + 1) / steps)[:, None]
        for name, house, ring in all_rings:
            if np.hypot(*(ring.mean(0) - (a + b) / 2)) < 12 + math.dist(a, b):
                free = away(points, ring); k = int(free.argmin())
                if free[k] < room: wrong.append((round(float(free[k]), 3), round(room, 3), who, tuple(round(float(v), 2) for v in points[k]), name + " " + house))
    near = lambda p: np.hypot(*(starts - p).T).min() < 20
    for a, b, wide in doc["edges"]:
        if near(N[a]) or near(N[b]):
            seen += 1; clear(N[a], N[b], LANE * max(wide - .35, 0) + .35, f"länk {a}-{b}")
    for patch in doc["resident_places"]["patches"]:
        spots = [s["xz"] for s in patch["spots"]]
        if near(np.array(spots[0])):
            for s in spots: clear(s, s, .4, patch["id"]); clear(spots[0], s, .36, patch["id"])
            for path in patch["graph_path"], patch["home_path"]:
                for p, q in zip(path, path[1:]): clear(p, q, .36, patch["id"] + " stig")
    return seen, len(all_rings), sorted(wrong)

def push(doc, terraced, wrong):
    """Flytta en nod så lite som möjligt för varje led som går för nära."""
    from nat import Nav
    sub = "terraces/" if terraced else ""; nav, N, W = Nav(sub), doc["nodes"], ROT + "/assets/world/"
    mine = {at["node"] for k in ("doors", "places", "sites") for at in doc[k]} | {doc["reference"]["forecourt"]}
    mine |= {r["route_node"] for r in json.load(open(W + "shelters.json"))["shelters"]} | {w["node"] for w in json.load(open(W + "places.json"))["wards"]}
    links = {}
    for a, b, w in doc["edges"]: links.setdefault(a, []).append((b, w)); links.setdefault(b, []).append((a, w))
    steps = sorted((math.hypot(i, k) * .05, i * .05, k * .05) for i in range(-6, 7) for k in range(-6, 7) if 0 < math.hypot(i, k) <= 6)
    done = set()
    for who in {row[2] for row in wrong if row[2].startswith("länk")}:
        a, b = map(int, who.split()[1].split("-")); best = None
        for n in {a, b} - mine - done:
            for far, dx, dz in steps:
                p = [round(N[n][0] + dx, 8), round(N[n][1] + dz, 8)]
                if best and far >= best[0]: break
                if not all(nav.seg(p, N[m]) for m, _ in links[n]): continue
                part = {"nodes": [p] + [N[m] for m, _ in links[n]], "edges": [[0, k + 1, w] for k, (_, w) in enumerate(links[n])], "resident_places": {"patches": []}}
                if not check(part, terraced)[2]: best = (far, n, p); break
        if best: print("   flyttar nod", best[1], "%.0f cm" % (best[0] * 100), [round(v, 3) for v in N[best[1]]], "->", best[2]); N[best[1]] = best[2]; done |= {best[1]}
        else: print("   ingen flytt på 30 cm räcker för", who)
    json.dump(doc, open(f"{W}{sub}navigation.json", "w"), separators=(",", ":")); open(f"{W}{sub}navigation.json", "a").write("\n")

if __name__ == "__main__":
    for t in ("", "terraces/"):
        doc = json.load(open(f"{ROT}/assets/world/{t}navigation.json")); seen, count, wrong = check(doc, bool(t))
        print("==", t or "platt", count, "hinder,", seen, "länkar intill | för nära:", len(wrong))
        for row in wrong: print("  ", *row)
        if wrong and "--flytta" in sys.argv: push(doc, bool(t), wrong)
