"""A gate in the streets that `scripts/tally/look.py` draws, from the file that the game reads.

    blender --background --threads 2 --python scripts/tally/look.py -- OUT VIEW .. --street river_cartway --gate river [--open 0.5]

`--open` is how far the leaves are open, or the grate is up, from 0 to 1. The bar lies in its place only when they are shut. The country before the River
Gate, with the sheds and the river, is only about as in the game, and so are the windows of the towers. `look.py` takes all of this
in where it has laid its streets, so its tools are known here.
"""
from struct import unpack_from as unpack

sys.path.append(str(ROOT / "scripts/gates"))
import json  # noqa: E402
import os  # noqa: E402

import gatehouse  # noqa: E402

GATE = gatehouse.ALL[OPT["gate"]].GATE
# From the plan of the gate to that of the city.
BACK = np.array([[cos(radians(-GATE.turn)), 0, sin(radians(GATE.turn))], [0, 1, 0], [-sin(radians(GATE.turn)), 0, cos(radians(-GATE.turn))]]).round(9)
SHUT = 1.0 - float(OPT["open"] or 1)
# Whether the wall still stands in the openings of the two gates that lie at a corner, as it did before the fifty-third build.
STUMPS = "GATES_STUMPS" in os.environ
AT = np.array((GATE.middle[0] - PLACE[0], float(ground(*GATE.middle)) - BASE, GATE.middle[1] - PLACE[1]))
city["slate"] = material("slate", linear((0.72, 0.75, 0.78)), T / "ombreval_slate.png", both=True)
STUFF = dict(wall=city["limestone"], cut=own["cut"], stone=city["fieldstone"], slate=city["slate"], oak=own["oak"], iron=own["iron"], dark=own["dark"], rope=own["rope"], sack=own["sack"], tile=own["tile"], plaster=city["plaster"], paving=city["paving"], lath=own["oak"])


def records(data):
    """Every part of every gate, as (name, place, [(material, corners, normals, picture, colours, faces)])."""
    at = 12
    for _ in range(unpack("<I", data, 8)[0]):
        name = data[at: at + 24].rstrip(b"\0").decode()
        x, z, count, _, _, flues = unpack("<2f4I", data, at + 24)
        at += 48
        rows = []
        for _ in range(count):
            kind = data[at: at + 8].rstrip(b"\0").decode()
            corners, indices, *low, step, span = unpack("<2I5f", data, at + 8)
            at += 36
            p = np.frombuffer(data, "<u2", corners * 4, at).reshape(-1, 4)[:, :3] * step + low
            n = np.frombuffer(data, "i1", corners * 4, at + corners * 8).reshape(-1, 4)[:, :3] / 127
            uv = np.frombuffer(data, "<i2", corners * 2, at + corners * 16).reshape(-1, 2) * span
            c = (np.frombuffer(data, "u1", corners * 4, at + corners * 20).reshape(-1, 4)[:, :3] / 255.0) ** 2 * 4
            i = np.frombuffer(data, "<u2", indices, at + corners * 24).reshape(-1, 3).astype(int)
            at += corners * 24 + indices * 2
            rows.append((kind, p, n, uv, c, i))
        at += 12 * flues
        yield name, (x, z), rows


def crate(x, y, z, m, tile=7.0, tint=(1, 1, 1)):
    """An upright box in the plan of the city, with its height over the foot of the gate."""
    out, uv, idx = [], [], []
    c = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    for f, (u, v) in zip(((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)), ((2, 1), (2, 1), (0, 2), (0, 2), (0, 1), (0, 1))):
        first = len(out)
        for e in f:
            out.append(np.array(c[e]) + (-PLACE[0], AT[1], -PLACE[1]))
            uv.append((c[e][u] / tile, -c[e][v] / tile))
        idx += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
    mesh("crate", np.array(out), None, np.array(uv), np.ones((len(out), 3)) * tint, np.array(idx), m)


for name, _, rows in records(Path(os.environ.get("GATES_BIN", ROOT / "assets/places/gates.bin")).read_bytes()):
    which, part = name.split()
    if which != GATE.name:
        continue
    turn, by = 0.0, np.zeros(3)
    if part in ("south", "north"):
        side = 1 if part == "south" else -1
        turn, by = side * (1 - SHUT) * pi / 2, np.array((0, 0, -side * GATE.half))
    elif part == "grate":
        by = np.array((GATE.grate[0], (1 - SHUT) * (GATE.grate[1] - gatehouse.parts.FEET), 0))
    elif part == "bar":
        by = np.array((GATE.bar[0], GATE.bar[1] if SHUT < 1 else gatehouse.ALL[which].LOCKED, 0))
    c_, s_ = cos(turn), sin(turn)
    spin = np.array(((c_, 0, s_), (0, 1, 0), (-s_, 0, c_)))
    for kind, p, n, uv, c, i in rows:
        if kind.startswith("~") == (OPT["far"] == "yes"):
            if kind == "~oak":
                # From afar a grate is a sheet with its two sides in one plane. The game draws the one that faces the camera,
                # but a ray that goes through the back of the one skips the other too: hold them a little apart.
                p = p + n * 0.004
            o = mesh(f"{name} {kind}", (p @ spin.T + by) @ BACK.T + AT, n @ spin.T @ BACK.T, uv, c, i, STUFF[kind.lstrip("~")])
            o.visible_shadow = kind.lstrip("~") in ("wall", "stone", "slate", "oak", "lath", "tile", "plaster")

# The windows and the doors that the city hangs in the towers.
for tower, sides in gatehouse.openings(GATE).items():
    if tower == "hatch":
        continue
    ring = gatehouse.outline(GATE, tower)
    for e, row in enumerate(sides):
        a, b = np.array(ring[e]), np.array(ring[(e + 1) % 4])
        way = (b - a) / np.linalg.norm(b - a)
        out = np.array((way[1], -way[0]))
        out = out if out @ (a - np.mean(ring, 0)) > 0 else -out
        for u, y, w, h, kind in row:
            for (x0, x1, y0, y1), d, m, tone in (
                ((-w / 2, w / 2, -h / 2, h / 2), -0.19, own["oak"] if kind == "door" else own["glass"], 0.35 if kind == "door" else 0.7),
                *(() if kind == "door" else (((-0.028, 0.028, -h / 2, h / 2), -0.16, own["oak"], 0.4), ((-w / 2, w / 2, -0.028, 0.028), -0.16, own["oak"], 0.4),
                                             ((-w / 2 - 0.08, w / 2 + 0.08, -h / 2 - 0.09, -h / 2), 0.14, own["oak"], 0.5))),
                ((-w / 2 - 0.06, w / 2 + 0.06, h / 2, h / 2 + 0.11), 0.10, own["oak"], 0.5),
            ):
                q = [(*(a + way * (u + v) + out * d), y + t) for v, t in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
                p = np.array([(x, t, z) for x, z, t in q])
                back = np.cross(p[1] - p[0], p[2] - p[0]) @ (out[0], 0, out[1]) < 0
                p = p @ BACK.T + AT
                mesh(tower, p, None, np.array([(x0, -y0), (x1, -y0), (x1, -y1), (x0, -y1)]) / 0.9, np.full((4, 3), tone), np.array([(0, 2, 1), (0, 3, 2)] if back else [(0, 1, 2), (0, 2, 3)]), m)


# And their roofs, as it lays them.
for tower in GATE.towers:
    ring = [np.array(q, float) for q in gatehouse.outline(GATE, tower)]
    first = next(e for e in range(4) if gatehouse.parts.gable(ring, e))
    rise, (a, b, c, d) = gatehouse.parts.gable(ring, first), (ring[(first + j) % 4] for j in range(4))
    r0, r1 = (a + b) / 2, (c + d) / 2
    for near, far in ((a, d), (b, c)):
        half = np.linalg.norm((near + far) / 2 - (r0 + r1) / 2)
        out, along = ((near + far) / 2 - (r0 + r1) / 2) / half * 0.55, (r1 - r0) / np.linalg.norm(r1 - r0) * 0.32
        q = [(*(near + out - along), GATE.tower_eave - 0.55 * rise / half), (*(far + out + along), GATE.tower_eave - 0.55 * rise / half), (*(r1 + along), GATE.tower_eave + rise), (*(r0 - along), GATE.tower_eave + rise)]
        long, slope = np.linalg.norm(far - near), float(np.hypot(half, rise))
        mesh("roof", np.array([(x, y, z) for x, z, y in q]) @ BACK.T + AT, None, np.array([(0, 0), (long, 0), (long, -slope), (0, -slope)]) / 7, np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), city["slate"])


def trodden(X, Z):
    """The cobbles as the game has them at the gates, with earth between them where nobody drives."""
    from kit import noise

    at = np.stack([X.ravel(), Z.ravel(), 0 * X.ravel()], 1)
    share = np.clip(0.42 + 0.9 * noise(at * 0.13, 5) + 0.6 * noise(at * 0.55, 6) + 0.35 * noise(at * 1.6, 7), 0, 1)[:, None]
    return (1 - share) * np.array((1.12, 1.10, 1.06)) + share * np.array((0.88, 0.70, 0.48))


def laid(xs, zs, height):
    X, Z = np.meshgrid(xs, zs, indexing="ij")
    p = np.stack([X - PLACE[0], height(X, Z), Z - PLACE[1]], -1).reshape(-1, 3)
    k = np.arange(X.size).reshape(X.shape)
    a, b, c, d = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
    mesh("before the gate", p, None, np.stack([X, Z], -1).reshape(-1, 2) / 4.0, trodden(X, Z), np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)]), city["cobbles"])


def wall():
    """The wall of the city where the game has it (`build_fortifications`), with its towers, as far as one sees it from here."""
    ring = np.array(json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["wall_polygon_xz"], float)
    towers = list(ring)
    for i, a in enumerate(ring):
        b = ring[(i + 1) % len(ring)]
        long = np.hypot(*(b - a))
        way, count = (b - a) / long, int(long // 115) + 1
        towers += [a + (b - a) * j / count for j in range(1, count)]
        gaps = []
        for own_ in gatehouse.GATES.values():
            at, wide = np.array(own_.GATE.middle), dict(river=37.0, stone=28.0).get(own_.GATE.name, 18.0)
            u = (at - a) @ way
            if 0 <= u <= long and np.hypot(*(a + way * u - at)) <= 32:
                gaps.append((u - wide / 2, u + wide / 2))
            # What is left of the two that lie at a corner is cut out of the next side, by whole bays of eight metres.
            c = ring[i - 1]
            back, v = np.hypot(*(a - c)), (at - c) @ (a - c) / np.hypot(*(a - c))
            if not STUMPS and 0 <= v <= back < v + wide / 2 and np.hypot(*(c + (a - c) / back * v - at)) <= 32:
                bay = long / np.ceil(long / 8)
                gaps.append((0.0, np.ceil((v + wide / 2 - back) / bay) * bay))
        edges = [0.0, *(e for gap in sorted(gaps) for e in gap), long]
        for u0, u1 in zip(edges[::2], edges[1::2]):
            u0, u1 = max(u0, 0.0), min(u1, long)
            if u1 - u0 < 0.2:
                continue
            side = np.array((-way[1], way[0]))
            for half, y0, y1, m in ((1.6, -1.0, 14.0, "limestone"), (2.35, 14.0, 14.24, "paving")):
                q = [a + way * u0 - side * half, a + way * u1 - side * half, a + way * u1 + side * half, a + way * u0 + side * half]
                prism(q, y0, y1, city[m], 7.0 if m == "limestone" else 4.0)
    for k, at in enumerate(towers):
        if min(np.hypot(*(at - own_.GATE.middle)) for own_ in gatehouse.GATES.values()) < 23 or np.hypot(*(at - (-318.5, -374.5))) < 12:
            continue
        seed = 2166136261
        for letter in f"wall-tower-{k}".encode():
            seed = (seed ^ letter) * 16777619 & 0xFFFFFFFF
        r, high = 6 * 2**0.5, 18 + seed % 500 / 100
        prism([at + (0, -r), at + (r, 0), at + (0, r), at + (-r, 0)], -1.0, high, city["limestone"], 7.0)
        eaves, tip = [np.array((*(at + np.array(e) * 6.65 * 2**0.5), high - 0.4)) for e in ((0, -1), (1, 0), (0, 1), (-1, 0))], np.array((*at, high + 4.8))
        for p, q in zip(eaves, eaves[1:] + eaves[:1]):
            c = np.array([(e[0] - PLACE[0], e[2] + AT[1], e[1] - PLACE[1]) for e in (p, q, tip)])
            mesh("roof", c, None, np.array([(0, 0), (9.4, 0), (4.7, -7)]) / 7, np.ones((3, 3)), np.array([(0, 1, 2)]), city["slate"])


def prism(q, y0, y1, m, span):
    """A box of the plan. Its picture goes on round it."""
    for a, b in zip(q, q[1:] + q[:1]):
        if min(np.hypot(*(a - GATE.middle)), np.hypot(*(b - GATE.middle)), abs(np.cross(np.append(b - a, 0), np.append(np.array(GATE.middle) - a, 0))[2]) / max(np.hypot(*(b - a)), 1e-6)) > 160:
            continue
        p = np.array([(e[0] - PLACE[0], y + AT[1], e[1] - PLACE[1]) for e, y in ((a, y0), (b, y0), (b, y1), (a, y1))])
        long = np.hypot(*(b - a))
        mesh("wall of the city", p, None, np.array([(0, -y0), (long, -y0), (long, -y1), (0, -y1)]) / span, np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), m)
    p = np.array([(e[0] - PLACE[0], y1 + AT[1], e[1] - PLACE[1]) for e in q])
    mesh("wall of the city", p, None, np.array(q) / span, np.ones((4, 3)), np.array([(0, 2, 1), (0, 3, 2)]), m)


wall()

if GATE.name == "river":
    deck = 0.0
    if grid is not None:
        deck = -0.445
        laid(np.arange(-362.0, -338.9, 0.5), np.arange(-165.0, -29.9, 0.5), lambda X, Z: ground(X, Z) - BASE - 0.021)
        slope = lambda X: np.clip((X + 379.0) / 13.5, 0, 1)
        laid(np.arange(-404.5, -361.0, 0.75), np.arange(-200.0, 20.1, 2.0), lambda X, Z: AT[1] + deck * (1 - slope(X) ** 2 * (3 - 2 * slope(X))) - 0.02)
    crate((-414.0, -404.0), (deck - 0.3, deck), (-200.0, 20.0), city["timber"], tint=(0.55, 0.5, 0.45))
    for n in range(2, 8):
        z, wood = 66.5 - 38.0 * n, n % 2 == 0
        crate((-409.6, -385.6), (deck, deck + 6.0), (z - 13.5, z + 13.5), city["timber"] if wood else city["fieldstone"], tint=(0.45, 0.42, 0.40) if wood else (3.2, 3.2, 3.2))
        ring = [(-410.7, z - 14.5), (-384.5, z - 14.5), (-384.5, z + 14.5), (-410.7, z + 14.5)]
        tip = [(-397.6, z - 1.4), (-397.6, z + 1.4)]
        for q in ((ring[0], ring[1], tip[0]), (ring[1], ring[2], tip[1], tip[0]), (ring[2], ring[3], tip[1]), (ring[3], ring[0], tip[0], tip[1])):
            p = np.array([(x - PLACE[0], AT[1] + deck + (5.8 if j < 2 else 8.8), w - PLACE[1]) for j, (x, w) in enumerate(q)], float)
            mesh("shed", p, None, np.array([(0, 0), (4, 0), (2.4, -2), (1.6, -2)][: len(q)], float), np.ones((len(q), 3)), np.array([(0, 1, 2), (0, 2, 3)][: len(q) - 2]), city["terracotta"])
    crate((-900.0, -404.0), (deck - 3, deck - 1.35), (-700.0, 500.0), material("river", (0.030, 0.045, 0.050), rough=0.22, both=True))

if GATE.name == "stone":
    # The road out through the fields, and the ground before the ditch.
    p = np.array([(333.0, -0.05, -300.0), (333.0, -0.05, 500.0), (420.0, -0.05, 500.0), (420.0, -0.05, -300.0), (900.0, 16.0, 500.0), (900.0, 16.0, -300.0)]) + (-PLACE[0], AT[1], -PLACE[1])
    mesh("fields", p, None, np.array([(0, 0), (80, 0), (80, 9), (0, 9), (80, 57), (0, 57)], float), np.full((6, 3), (0.62, 0.72, 0.40)), np.array([(0, 1, 2), (0, 2, 3), (3, 2, 4), (3, 4, 5)]), city["yard_ground"])
    # The road is of earth and lime beyond the towers.
    xs, zs = np.arange(358.0, 420.1, 1.0), np.arange(78.0, 111.1, 1.0)
    X, Z = np.meshgrid(xs, zs, indexing="ij")
    k = np.arange(X.size).reshape(X.shape)
    a, b, c, d = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
    p = np.stack([X - PLACE[0], np.full(X.shape, AT[1] - 0.03), Z - PLACE[1]], -1).reshape(-1, 3)
    dust = np.exp(-(((Z - 94.5) / 9.0) ** 2)).ravel()[:, None] * np.exp(-np.maximum(X - 360, 0) / 45).ravel()[:, None]
    mesh("road", p, None, np.stack([X, Z], -1).reshape(-1, 2) / 7.0, (1 - dust) * np.array((0.95, 0.88, 0.72)) + dust * np.array((1.9, 1.86, 1.75)), np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)]), city["yard_ground"])
    laid(np.arange(333.0, 358.6, 0.75), np.arange(80.0, 109.1, 0.75), lambda X, Z: np.full(np.shape(X), AT[1] - 0.02))
elif GATE.name in ("wool", "harne"):
    # The same, on the side that the gate has them.
    (mx, mz), out = GATE.middle, 1 if GATE.name == "wool" else -1
    laid(np.arange(mx - 7.6, mx + 7.7, 0.5), np.arange(mz - 14.0, mz + 14.1, 0.5), lambda X, Z: np.full(np.shape(X), AT[1] - 0.02))
    near, far, end = mz + out * 12.5, mz + out * 90.0, mz + out * 560.0
    p = np.array([(mx - 400, -0.05, near), (mx + 400, -0.05, near), (mx + 400, -0.05, far), (mx - 400, -0.05, far), (mx + 400, 16.0, end), (mx - 400, 16.0, end)]) + (-PLACE[0], AT[1], -PLACE[1])
    faces = np.array([(0, 1, 2), (0, 2, 3), (3, 2, 4), (3, 4, 5)])
    mesh("fields", p, None, np.array([(0, 0), (80, 0), (80, 9), (0, 9), (80, 57), (0, 57)], float), np.full((6, 3), (0.62, 0.72, 0.40)), faces if out < 0 else faces[:, ::-1], city["yard_ground"])
    q = np.array([(mx - 6, -0.03, near), (mx + 6, -0.03, near), (mx + 4, -0.03, far), (mx - 4, -0.03, far)]) + (-PLACE[0], AT[1], -PLACE[1])
    mesh("road", q, None, np.array([(0, 0), (1.7, 0), (1.5, 11), (0.2, 11)], float), np.full((4, 3), (1.0, 0.92, 0.76)), np.array([(0, 1, 2), (0, 2, 3)])[:, :: 1 if out < 0 else -1], city["yard_ground"])
