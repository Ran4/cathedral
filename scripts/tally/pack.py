"""Shade the corners of the Tally Bridge and pack it for the game.

    blender --background --threads 2 --python scripts/tally/pack.py [-- --draft]

Writes assets/places/tally.bin, which src/city/tally.rs and look.py read. `--draft` casts few
rays, for a quick look.
"""
import sys
from math import pi
from pathlib import Path
from struct import pack, unpack_from

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402

OUT = HERE.parents[1] / "assets/places/tally.bin"
MAGIC = b"TALLY001"
# Shade comes from what is this near, and from the ground only at the foot of things.
REACH, GROUND_REACH = 9.0, 1.2
# The largest colour that a corner can have.
BRIGHT = 4.0


def rays(n):
    """Directions over a half sphere, denser towards its top."""
    k = np.arange(n) + 0.5
    r, t = np.sqrt(k / n), pi * (1 + 5**0.5) * k
    return np.stack([r * np.cos(t), np.sqrt(1 - r * r), r * np.sin(t)], 1)


def shade(meshes, n, near=(), floor=0.0):
    """How much of the sky each corner sees. The game lights every place with the whole of it, also
    under an arch and in a hall, so the shade there has to be in the colours. `near` are other things that
    take light from it, as corners and triangles, and `floor` is where the ground lies, or a rule for it."""
    ground = floor if callable(floor) else lambda p: floor
    corners, faces, first = [], [], 0
    for name, a in meshes.items():
        if name in ("glow", "flame", "rope", "a_rope"):
            continue
        corners.append(a["p"])
        faces.append(a["i"] + first)
        first += len(a["p"])
    if not corners:
        return
    for p, i in near:
        corners.append(p)
        faces.append(i + first)
        first += len(p)
    tree = BVHTree.FromPolygons(np.concatenate(corners).tolist(), np.concatenate(faces).tolist())
    fan = rays(n)
    for name, a in meshes.items():
        if name in ("glow", "flame", "hearth"):
            continue
        # Corners at one place with one normal get the same light.
        places = a.get("s", a["p"])
        key = np.round(np.concatenate([places * 100, a["n"] * 12], 1)).astype(np.int64)
        _, at, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
        light = np.ones(len(at))
        turn = np.random.default_rng(5).uniform(0, 2 * pi, len(at))
        for k, v in enumerate(at):
            p, up = places[v].astype(float), a["n"][v].astype(float)
            soil = ground(p)
            if p[1] < soil - 0.25:
                light[k] = 0.4
                continue
            x = np.cross(up, (0.0, 1.0, 0.0) if abs(up[1]) < 0.9 else (1.0, 0.0, 0.0))
            x /= np.linalg.norm(x)
            z = np.cross(x, up)
            c, s = np.cos(turn[k]), np.sin(turn[k])
            x, z = x * c + z * s, z * c - x * s
            way = fan[:, :1] * x + fan[:, 1:2] * up + fan[:, 2:] * z
            # Plaster lies behind its timbers. Shade right beside them would make each panel look round.
            start = Vector(p + up * (0.16 if name == "plaster" else 0.012))
            dark = 0.0
            for d in way:
                far = tree.ray_cast(start, Vector(d), REACH)[3]
                own = 0.0 if far is None else (1 - far / REACH) ** 0.45
                if d[1] < -1e-3:
                    down = (p[1] - soil + 0.01) / -d[1]
                    if down < GROUND_REACH and (far is None or down < far):
                        own = 0.75 * (1 - down / GROUND_REACH) ** 0.7
                dark += own
            light[k] = max(0.0, 1 - dark / n)
        a["c"][:, :3] *= (0.11 + 0.89 * light[back.reshape(-1)] ** 1.3)[:, None].astype(np.float32)


# What nobody can look through, and which of it is looked over.
SOLID, BURIED = ("oak", "dark", "cut", "plaster", "tile", "sack", "clay"), ("oak", "dark", "cut", "plaster")
# A face lies against another if that is so near everywhere, seen from points so far apart.
AGAINST, POINTS = 0.012, 0.08
# One looks into a crack if a line goes out of it that far, leaning so little from its side. What one sees there
# is dark in any case if something is so near behind it, also for one who looks aslant.
OPEN, LEAN, BEHIND = 0.30, 0.06, 0.30


def spots(q):
    """The way out of the triangle `q`, and places all over it. One without a surface has none."""
    way = np.cross(q[1] - q[0], q[2] - q[0])
    size = np.linalg.norm(way)
    if size < 1e-9:
        return Vector(), []
    way = way / size
    n = int(min(60, np.ceil(max(np.linalg.norm(q[k] - q[k - 1]) for k in range(3)) / POINTS))) + 1
    middle, out = q.mean(0), []
    for i in range(n + 1):
        for j in range(n + 1 - i):
            p = q[0] + (q[1] - q[0]) * (i / n) + (q[2] - q[0]) * (j / n)
            # Up to its edges, but not on them.
            out.append(Vector(p + (middle - p) * min(0.05, 0.004 / max(np.linalg.norm(middle - p), 1e-9)) + way * 0.0004))
    return Vector(way), out


def lies_against(tree, q):
    """Whether something of `tree` lies against all of the triangle `q`."""
    way, places = spots(q)
    return all(tree.ray_cast(p, way, AGAINST)[0] is not None for p in places)


def seen_past(whole, rest, q, wall, out, ground):
    """Whether one who looks into the crack before the triangle `q` would see far past it if it were gone. All the
    faces are in `whole`, and in `rest` those that are left. The wall of the house is in neither. Nobody looks out
    through it at what is before it, nor up through the `ground`, which has a height at a place. A gate may stand
    open, with its leaves behind the wall."""
    way, places = spots(q)
    x = way.orthogonal().normalized()
    z = way.cross(x)
    fan = [(x * np.cos(t) + z * np.sin(t) + way * LEAN).normalized() for t in np.arange(24) * pi / 12]
    for p in places:
        soil, before = ground(p), (p - wall).dot(out) > -0.02
        if p.y < soil:
            continue
        # Straight from above or below one looks only at the end of a crack.
        for d in (d for d in fan if abs(d.y) < 0.97):
            end = p + d * OPEN
            if end.y < soil or (before and (end - wall).dot(out) < 0) or whole.ray_cast(p, d, OPEN)[0] is not None:
                continue
            at, far = p, 0.0
            while far < BEHIND:
                hit, normal, _, on = rest.ray_cast(at, -d, BEHIND - far)
                if hit is None:
                    return True
                # The game does not draw what turns its back.
                if normal.dot(d) > 0:
                    break
                at, far = hit - d * 0.0002, far + on + 0.0002
            else:
                return True
    return False


def bury(house, cities, meshes):
    """Leave out the faces that lie against others all over, as the back of a stud does on its wall. Gives how many."""
    import fronts

    wall, along, out = Vector(house.side.at(0, 0, 0)), Vector(house.side.at(1, 0, 0)) - Vector(house.side.at(0, 0, 0)), Vector(house.side.out)
    # What both cities have hangs over the street in both.
    ground = lambda p: min(house.foot((p - wall).dot(along), c) for c in (fronts.LEVEL, fronts.TERRACES) if cities & c)
    solid = {name: a for name, a in meshes.items() if name in SOLID}
    if not solid:
        return 0
    first = dict(zip(solid, np.cumsum([0] + [len(a["p"]) for a in solid.values()])))
    places = np.concatenate([a["p"] for a in solid.values()]).tolist()
    tree = lambda left: BVHTree.FromPolygons(places, np.concatenate([a["i"][left[name]] + first[name] for name, a in solid.items()]).tolist())
    faces = lambda name: enumerate(solid[name]["p"][solid[name]["i"]].astype(float))
    stays = {name: np.ones(len(a["i"]), bool) for name, a in solid.items()}
    whole = tree(stays)
    for name in solid:
        if name in BURIED:
            stays[name] = np.array([not lies_against(whole, q) for _, q in faces(name)], bool)
    # Two that face each other over a crack are both gone now. There one saw into the boards on both sides of it,
    # and out behind them, if nothing else closes it.
    rest = tree(stays)
    for name in solid:
        if name in BURIED:
            back = [k for k, q in faces(name) if not stays[name][k] and not lies_against(rest, q) and seen_past(whole, rest, q, wall, out, ground)]
            stays[name][back] = True
    gone = 0
    for name in solid:
        if name not in BURIED:
            continue
        a, kept = solid[name], solid[name]["i"][stays[name]]
        gone += len(a["i"]) - len(kept)
        corners, again = np.unique(kept, return_inverse=True)
        for key in list(a):
            if key != "i":
                a[key] = a[key][corners]
        a["i"] = again.reshape(-1, 3).astype(kept.dtype)
    return gone


def tangents(a):
    """Which way the picture runs over each corner, for its relief. The fourth number is the hand of it
    as the game has it, with the green of a relief towards the top of the picture."""
    p, uv, i = a["p"].astype(float), a["uv"].astype(float), a["i"]
    e1, e2 = p[i[:, 1]] - p[i[:, 0]], p[i[:, 2]] - p[i[:, 0]]
    d1, d2 = uv[i[:, 1]] - uv[i[:, 0]], uv[i[:, 2]] - uv[i[:, 0]]
    turn = np.sign(d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1])[:, None]
    along = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * turn
    down = (e2 * d1[:, :1] - e1 * d2[:, :1]) * turn
    t, b = np.zeros_like(p), np.zeros_like(p)
    for k in range(3):
        np.add.at(t, i[:, k], along)
        np.add.at(b, i[:, k], down)
    n = a["n"].astype(float)
    t -= n * (t * n).sum(1, keepdims=True)
    long = np.linalg.norm(t, axis=1, keepdims=True)
    side = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
    t = np.where(long > 1e-9, t / np.maximum(long, 1e-9), side / np.linalg.norm(side, axis=1, keepdims=True))
    hand = np.where((np.cross(n, t) * b).sum(1) > 0, -1.0, 1.0)
    return np.concatenate([t, hand[:, None]], 1)


def batches(meshes):
    out = []
    for name, a in meshes.items():
        out.append(name.encode().ljust(8, b"\0"))
        out.append(pack("<2I", len(a["p"]), a["i"].size))
        out.append(a["p"].astype("<f4").tobytes())
        for way in (np.pad(a["n"], ((0, 0), (0, 1))), tangents(a)):
            out.append(np.int8(np.round(way * 127)).tobytes())
        out.append(a["uv"].astype("<f4").tobytes())
        out.append(np.uint8(np.clip(a["c"] / BRIGHT * 255 + 0.5, 0, 255)).tobytes())
        out.append(a["i"].astype("<u4").tobytes())
    return out


def beside(house, city, made):
    """What stands round the piece of a house in a lane: the walls of both houses, and all that the other
    has there, by the floor of the first."""
    import fronts

    near, walls = [], {h.id: h for h, *_ in made}
    lift = lambda h: h.under["lift"] if city == fronts.TERRACES else 0.0
    for h in walls.values():
        up = np.float32((0, lift(h) - lift(house), 0))
        q = [h.side.at(u, y, 0.0) for u, y in ((-h.half, -6.0), (h.half, -6.0), (h.half, h.eave), (-h.half, h.eave))]
        near.append((np.float32(q) + up, np.array([(0, 1, 2), (0, 2, 3)])))
        for other, cities, meshes, *_ in made if h is not house else ():
            if other is h and cities & city:
                near += [(a["p"] + up, a["i"]) for name, a in meshes.items() if name not in ("glow", "flame")]
    return near


def on_the_map(street, word, numbers):
    """The numbers of a line of `Kit.told` with their places on the map. Until here they count from the middle
    of the street, as the meshes do."""
    x, z = street.middle
    if word in ("fire", "light", "lamp"):
        return [numbers[0] + x, numbers[1], numbers[2] + z, *numbers[3:]]
    # The foot and the top of a solid, and then its corners.
    return [*numbers[:2], *(e + (z if n % 2 else x) for n, e in enumerate(numbers[2:]))]


def write_fronts(street, made):
    """The fronts of a street (`src/city/pack.rs`): where its meshes count from, its breadth and how far
    from its middle the carts go, and how far off the simple form takes over, or 0. Then for each piece
    the id of its house and of the one at its other end in 16 bytes each, the wall, the stretch of the
    street, the cities that have it and what it is, the middle of the wall and the way out, what the piece
    covers of the wall, its windows, its roofs and its storeys (`fronts.House`), and its meshes as in the
    other files, near and far. What a street tells beside that (`Kit.told`) goes in a list of its own: a word,
    the house, the cities and the numbers. They are places on the map, with heights over the floor of the house."""
    out = [b"FRONTS04", pack("<5f", *street.middle, street.width, street.carts[0], street.far), pack("<I", len(made))]
    first = np.array(made[0][0].middle)

    def name(text):
        if len(text.encode()) > 16:
            raise SystemExit(f"{text}: a pack has room for 16 letters")
        return text.encode().ljust(16, b"\0")

    for house, cities, meshes, covered, panes, tents, more in made:
        # One mesh of each material for so many metres.
        stretch = int(np.linalg.norm(house.middle - first) // street.stretch)
        rows = (covered, panes, tents, more["storeys"])
        out += [name(house.house), name(more["other"].split("/")[0]), pack("<10I", house.edge, stretch, cities, more["kind"], len(meshes), len(more["far"]), *map(len, rows))]
        out.append(pack("<4f", *house.middle, house.side.out[0], house.side.out[2]))
        out += [np.array(r, "<f4").tobytes() for r in rows]
        out += batches(meshes) + batches(more["far"])
    file = OUT.with_name(f"{street.name}.bin")
    file.write_bytes(b"".join(out))
    told = [(word, house.house, str(cities), *(f"{e:.4f}" for e in on_the_map(street, word, numbers))) for house, cities, *_, more in made for word, *numbers in more["told"] if word != "hook"]
    if told:
        file.with_suffix(".tsv").write_text("".join("\t".join(row) + "\n" for row in told))
    count = lambda which: sum(len(a["i"]) for piece in made for a in which(piece).values())
    print("packed", file.name, file.stat().st_size, "bytes,", count(lambda p: p[2]), "triangles and far away", count(lambda p: p[-1]["far"]))


def write_far(street, made):
    """New simple forms in the file of a street. All else in it stays as it is, to the byte."""
    file = OUT.with_name(f"{street.name}.bin")
    data, at = file.read_bytes(), 32
    out = [data[:at]]

    def past(count):
        nonlocal at
        for _ in range(count):
            corners, indices = unpack_from("<2I", data, at + 8)
            at += 16 + 32 * corners + 4 * indices

    for house, cities, *_, more in made:
        head, name = at, data[at:at + 16].rstrip(b"\0").decode()
        edge, _, has, kind, near, far, *rows = unpack_from("<10I", data, at + 32)
        if (name, edge, has, kind) != (house.house, house.edge, cities, more["kind"]):
            raise SystemExit(f"{file.name} has {name} where {house.house} stands now: pack all of it")
        at += 32 + 40 + 16 + 4 * sum(count * wide for count, wide in zip(rows, (4, 6, 7, 5)))
        past(near)
        out += [data[head:head + 52], pack("<I", len(more["far"])), data[head + 56:at], *batches(more["far"])]
        past(far)
    if at != len(data):
        raise SystemExit(f"{file.name} has more pieces than the street: pack all of it")
    file.write_bytes(b"".join(out))
    print("packed", file.name, file.stat().st_size, "bytes, far away", sum(len(a["i"]) for *_, more in made for a in more["far"].values()))


def write(meshes, solids):
    out = [MAGIC, pack("<2I", len(meshes), len(solids)), *batches(meshes)]
    for ring, low, high in solids:
        out.append(pack("<I2f", len(ring), low, high))
        out.append(np.array(ring, "<f4").tobytes())
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(b"".join(out))
    print("packed", OUT.stat().st_size, "bytes,", sum(len(a["i"]) for a in meshes.values()), "triangles")


if __name__ == "__main__" and "--market" in sys.argv:
    import market

    made = {}
    for name, (goods, board) in market.build().items():
        shade({name: goods, "board": board}, 12 if "--draft" in sys.argv else 72)
        goods["c"][:, :3] *= market.LIGHTER
        market.checks(name, goods)
        made[name] = goods
    file = OUT.with_name("market.bin")
    file.write_bytes(b"".join([b"MARKET01", pack("<2I", len(made), 0), *batches(made)]))
    print("packed", file.stat().st_size, "bytes,", {name: len(a["i"]) for name, a in made.items()}, "brightest", max(a["c"][:, :3].max() for a in made.values()))
elif __name__ == "__main__" and "--fronts" in sys.argv:
    import fronts
    import parish
    import streets

    street = streets.STREETS[sys.argv[sys.argv.index("--fronts") + 1]]
    made = [piece for piece in fronts.build(street) if piece[2]]
    # Only the forms for far away, after a change in `far.py`. The rest takes ten times as long.
    only_far = "--far" in sys.argv
    if street.full and not only_far:
        print("against others:", sum(bury(house, cities, meshes) for house, cities, meshes, *_ in made))
    for house, cities, meshes, *_, more in made:
        near, floor = (), 0.0
        if street.works or street.lane:
            city = fronts.TERRACES if cities & fronts.TERRACES else fronts.LEVEL
            if cities == city:
                floor = min(house.foot(u, city) for u in (-house.half, 0.0, house.half))
            near = beside(house, city, made) if street.lane else ()
        if street.site:
            floor = parish.Land(house, cities).under
        if not only_far:
            shade(meshes, 12 if "--draft" in sys.argv else 72, near, floor)
        if more["far"]:
            shade(more["far"], 12 if "--draft" in sys.argv else 24, floor=floor if street.site else 0.0)
    (write_far if only_far else write_fronts)(street, made)
elif __name__ == "__main__":
    meshes, solids = form.build()
    # The arm of the balance gets its shade where it hangs, and counts from its pivot.
    arm = {"a_" + name: a for name, a in form.swinging().items()}
    for a in arm.values():
        a["p"] += np.float32(form.PIVOT)
    meshes |= arm
    shade(meshes, 12 if "--draft" in sys.argv else 72)
    for a in arm.values():
        a["p"] -= np.float32(form.PIVOT)
    write(meshes, solids)
