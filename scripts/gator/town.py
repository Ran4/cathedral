"""The streets and houses of the city round a place, as src/city builds them, for look.py.

It follows `plan_facade_openings`, `jetty_bands`, `add_extruded_walls`, `add_timber_framing`
and `add_building_roof` in src/city/mod.rs, and src/city/gator.rs for what is new. Small
things that do not show from the street are left out."""
import json
from math import ceil, floor, hypot
from pathlib import Path

import numpy as np

from laid import laid

ROOT = Path(__file__).resolve().parents[2]
PLAN = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
DOORS = {d["building"]: d["edge"] for d in json.loads((ROOT / "assets/world/navigation.json").read_text())["doors"]}
FLOOR, JETTY, RAIL, UNDER_ROOF, PLATE = 3.15, 0.34, 0.075, 0.13, 0.13
U32 = 0xFFFFFFFF


def stable(text):
    h = 2166136261
    for b in text.encode():
        h = ((h ^ b) * 16777619) & U32
    return h


class Mesh:
    """Corners with place, normal, picture, second picture and colour."""

    def __init__(self):
        self.rows, self.colour, self.done = [], (1, 1, 1, 1), []

    def quad(self, points, normal, uvs, shades=(1, 1, 1, 1), seconds=((3, 0),) * 4):
        rows = [(*p, *normal, *uv, *b, *(c * s for c in self.colour[:3]), self.colour[3])
                for p, uv, s, b in zip(points, uvs, shades, seconds)]
        self.rows += [rows[k] for k in (0, 1, 2, 0, 2, 3)]

    def triangle(self, points, normal, uvs, seconds=((3, 0),) * 3):
        self.rows += [(*p, *normal, *uv, *b, *self.colour) for p, uv, b in zip(points, uvs, seconds)]

    def box(self, centre, half, along, tile=3.5):
        """add_oriented_box: `along` is the way of its length in the plan."""
        c, ax, az, ay = np.array(centre), np.array([along[0], 0, along[1]]), np.array([-along[1], 0, along[0]]), np.array([0, 1.0, 0])
        for n, r, u, hn, hr, hu in ((ax, az, ay, half[0], half[2], half[1]), (-ax, -az, ay, half[0], half[2], half[1]),
                                    (az, -ax, ay, half[2], half[0], half[1]), (-az, ax, ay, half[2], half[0], half[1]),
                                    (ay, ax, az, half[1], half[0], half[2]), (-ay, -ax, az, half[1], half[0], half[2])):
            f = c + n * hn
            self.quad([f - r * hr + u * hu, f + r * hr + u * hu, f + r * hr - u * hu, f - r * hr - u * hu], n,
                      [(0, hu / tile), (hr / tile, hu / tile), (hr / tile, 0), (0, 0)])

    def take(self):
        """What was built since the last time, as an array."""
        rows, self.rows = np.array(self.rows, np.float32).reshape(-1, 14), []
        return rows

    def array(self):
        return np.concatenate([*self.done, np.array(self.rows, np.float32).reshape(-1, 14)])


def lime_on_the_road(d, x, in_rut):
    """The share of white at `d` metres out from the arch and `x` to the side."""
    t = min(max((d - 12.0) / 13.5, 0.0), 1.0)
    patches = 0.80 + 0.45 * np.sin(d * 1.9 + x * 0.8) * np.sin(d * 0.73 - x * 1.7)
    return min((0.38 * patches + (0.42 if in_rut else 0.0)) * (1 - t * t * (3 - 2 * t)), 0.9)


def area(ring):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1])) / 2


def convex(ring):
    n, w = len(ring), np.sign(area(ring))
    cross = lambda a, b, c: (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
    return all(cross(ring[i], ring[(i + 1) % n], ring[(i + 2) % n]) * w >= -0.001 for i in range(n))


def offset(ring, far):
    n, w = len(ring), np.sign(area(ring))
    out, more = [], []
    unit = lambda v: v / max(np.hypot(*v), 1e-9)
    for i in range(n):
        a, b, c = (np.array(ring[k % n], float) for k in (i - 1, i, i + 1))
        din, dout = unit(b - a), unit(c - b)
        nin, nout = np.array([din[1], -din[0]]) * w, np.array([dout[1], -dout[0]]) * w
        m = unit(nin + nout)
        d = m @ nout
        if d < 0.4:
            return None
        out.append(tuple(b + m * far / d))
        more.append(-(m * far / d) @ dout)
    return out, more


def openings(house, door, eave):
    ring, h = house["polygon"], stable(house["id"])
    rows = [[] for _ in ring]
    if house["use"] == "bridge" or house["id"] == "named_malt_house":
        return rows
    shut = house["material"] in ("plaster", "half_timber", "stone_timber")
    for e, (a, b) in enumerate(zip(ring, ring[1:] + ring[:1])):
        long = hypot(b[0] - a[0], b[1] - a[1])
        if long < 3.2:
            continue
        if door == e:
            rows[e].append(dict(at=long / 2, y=1.25, w=1.35, h=2.5, kind="door", shut=False))
        count = int(min(4, max(1, floor((long - 1) / 4.2))))
        for f in range(int(min(4, max(1, floor(eave / FLOOR))))):
            y = 2.05 + f * FLOOR
            if y + 0.75 >= eave:
                continue
            for i in range(count):
                o = h ^ (e * 0x9E3779B9 & U32) ^ (f * 0x85EBCA6B & U32) ^ (i * 0xC2B2AE35 & U32)
                if o % 9 == 0:
                    continue
                at = min(long - 0.9, max(0.9, long * (i + 1) / (count + 1) + ((o >> 4) % 61 / 60 - 0.5) * 0.7))
                w, high = (0.78, 1.02) if f == 0 else (1.0, 1.35)
                if door == e and f == 0 and abs(at - long / 2) < (1.35 + w) / 2 + 0.3:
                    continue
                rows[e].append(dict(at=at, y=y, w=w, h=high, kind="window", shut=shut and f <= 1 and o % 100 < 42))
    return rows


class Town:
    """Everything within `far` of a place. `new` is with the work of gator.rs, and `land` the
    terraces of terraces.py, if the city stands on them."""

    def __init__(self, middle, far, new, land=None, limed=True):
        self.m, self.new, self.land = {}, new, land
        for house in PLAN["buildings"]:
            c = np.mean(house["polygon"], 0)
            size = np.max(np.hypot(*(np.array(house["polygon"]) - c).T))
            if np.hypot(*(c - middle)) < far + size and house["id"] != "named_lanthorn":
                self.house(house)
                self.stand(land.lift[house["id"]] if land else 0.0)
        self.streets(middle, far + 60)
        if hypot(middle[0] - 346.5, middle[1] - 94.5) < far:
            self.stone_gate(limed and new)
        for name, rows in (land.meshes(new) if land else {}).items():
            near = np.hypot(*(rows[::3, [0, 2]] - middle).T) < far
            self.mesh(name).done.append(rows[np.repeat(near, 3)])

    def mesh(self, name):
        return self.m.setdefault(name, Mesh())

    # ------------------------------------------------------------ the Stone Gate
    def stone_gate(self, limed):
        """What throws its shade in the gate, and the road outside as `lane` in src/city/rye/land.rs has it."""
        over = lambda x, z: self.land.ground(complex(x, z)) if self.land else 0.0
        self.mesh("limestone").box((346.5, 12.0 + over(346.5, 94.5), 94.5), (34, 3.5, 3.5), (0, 1))
        dust, rut, grass, white = (np.array(c) for c in ((2.28, 1.94, 1.43), (0.58, 0.43, 0.31), (0.47, 0.60, 0.26), (2.11, 2.49, 3.36)))
        lane, before = self.mesh("lane"), None
        for d in np.arange(0, 40) * 1.5:
            track, rough = 0.09 * np.sin(d * 0.31), 0.03 * np.cos(d * 1.76)
            wide = 2.64 + 0.17 * np.sin(d * 0.62) + 0.55 * max(1 - d / 22, 0) - 0.85 * max(1 - d / 3, 0)
            t = max(d - 12, 0) * 0.041
            bend = (4.8 * np.sin(t) + 1.4 * np.sin(t * 0.61)) * min(t, 1) ** 2 * (3 - 2 * min(t, 1))
            half = lambda s: [(s * 1.33, 0.006, dust), (s * 1.25, 0.008, dust * 0.71), (s * 1.21 - rough, -0.012, rut), (s * 1.0, -0.012, rut),
                              (s * 0.95, 0.006, dust * 0.71), (s * 0.83, 0.004, dust)]
            row = [(-wide - 0.73, -0.033, grass * 0.45), (-wide - 0.27, -0.014, grass), (-wide, -0.004, dust * 0.76),
                   *[(track + x, y, c) for x, y, c in half(-1)], (track, 0.008, dust * (0.82 + 0.13 * np.sin(d * 0.83))),
                   *[(track + x, y, c) for x, y, c in half(1)[::-1]], (wide, -0.004, dust * 0.76), (wide + 0.34, -0.014, grass), (wide + 0.81, -0.033, grass * 0.45)]
            now = []
            for x, y, c in row:
                if limed:
                    much = lime_on_the_road(d, x, abs(abs(x - track) - 1.1) < 0.13)
                    c = c * (1 - much) + white * much
                p = (346.5 + d, 94.5 + x + bend)
                now.append(((p[0], y + over(*p), p[1]), (p[0] / 4.5, p[1] / 4.5), c))
            for a, b, c, e in zip(before or [], (before or [])[1:], now[1:], now):
                lane.rows += [(*q[0], 0, 1, 0, *q[1], 3, 0, *q[2], 1) for q in (a, b, c, a, c, e)]
            before = now

    # ------------------------------------------------------------ houses
    def stand(self, lift):
        """Set the house that was just built on its floor. A wall knows how high it is over the street."""
        for name, mesh in self.m.items():
            rows = mesh.take()
            if self.land and len(rows):
                rows[:, 1] += lift
                if name in ("plaster", "fieldstone", "limestone"):
                    rows[:, 8] = rows[:, 1] - self.land.ground.many(rows[:, [0, 2]] + rows[:, [3, 5]] * 0.05)
            mesh.done.append(rows)

    def fit(self, house, ring, holes):
        """footings.rs: the openings as the ground lets them be, the top of the stone below the
        plaster, and the stone from the house down to the ground, in pieces of a wall."""
        ground, lift, landing = self.land.ground, self.land.lift[house["id"]], self.land.landing[house["id"]]
        top, stones = 0.65, []
        for e, a, d, n, long in self.edges(ring):
            land = lambda at: ground.many(a + np.outer(at, d) + n * 0.05) - lift
            holes[e] = [o for o in holes[e] if o["kind"] == "door" or (o["y"] - o["h"] / 2 - land([o["at"] + o["w"] * s for s in (-0.5, 0, 0.5)])).min() >= 0.6]
            for o in holes[e]:
                if o["kind"] == "door":
                    o.update(h=2.5 - landing, y=(2.5 + landing) / 2)
            doors = [(o["at"] - o["w"] / 2, o["at"] + o["w"] / 2, landing) for o in holes[e] if o["kind"] == "door" and landing < 0]
            at = np.unique(np.concatenate([np.linspace(0, long, max(int(long / 0.5), 1) + 1), *(door[:2] for door in doors)]))
            ys = land(at)
            top = max(top, ys.max() + 0.3)
            for x0, x1, y0, y1 in zip(at, at[1:], ys, ys[1:]):
                head = next((min(sill, -0.05) for lo, hi, sill in doors if lo < (x0 + x1) / 2 < hi), -0.05)
                if abs(y1 - y0) > 0.25:
                    y0 = y1 = min(y0, y1)
                feet = [min(y - 0.35, 0.0, head) for y in (y0, y1)]
                if head - min(feet) > 0.005:
                    stones.append((a, d, n, x0, x1, *feet, head))
        return top, stones

    def house(self, house):
        import gator
        ring = [tuple(p) for p in house["polygon"]]
        h, material = stable(house["id"]), house["material"]
        bridge = house["use"] == "bridge"
        eave = 9.0 if bridge else house["levels"] * FLOOR + 0.45
        base = 4.25 if bridge else 0.0
        if house["id"] == "named_malt_house":
            base, eave = 3.8, 11.2
        eave = {"named_bellstand_tower": 23.5, "named_old_sluice": 12.5, "named_saint_marens": 11.2}.get(house["id"], eave)
        value = 0.86 + h % 61 / 60 * 0.20
        warm = 0.965 + (h >> 8) % 41 / 40 * 0.07
        old = (value * warm, value, value / warm)
        look = gator.look(house) if self.new else None
        slate = house["use"] in ("ecclesiastical", "fortification", "civic", "guild", "bridge") or house["material"] == "limestone"
        roof = look and ([look["stone"][1] * v for v in (1.40, 1.10, 0.80)] if slate else look["roof"])
        paint = dict(
            plaster=(*look["wash"], look["age"]) if look else (*old, 0.5),
            fieldstone=tuple(3.5 * v for v in (look["stone"] if look else old)) + (look["age"] if look else 0.5,),
            limestone=(*(look["stone"] if look else old), look["age"] if look else 0.5),
            timber=(*look["oak"], 1) if look else (*old, 1),
            roof=(*roof, look["age"]) if look else (*old, 1))
        holes = openings(house, DOORS.get(house["id"]) if base < 0.1 else None, eave)
        plinth, stones = self.fit(house, ring, holes) if self.land and base < 0.1 else (0.65, [])
        for a, d, n, x0, x1, y0, y1, head in stones:
            self.mesh("fieldstone").colour = paint["fieldstone"]
            pts = [(*(a + d * x), y) for x, y in ((x0, y0), (x1, y1), (x1, head), (x0, head))]
            self.mesh("fieldstone").quad([(p[0], p[2], p[1]) for p in pts], (n[0], 0, n[1]), [(x / 7, y / 7) for x, y in ((x0, y0), (x1, y1), (x1, head), (x0, head))])
        timbered = material in ("half_timber", "stone_timber")
        bands = None
        if timbered and base < 0.1 and not house["named"] and len(ring) == 4 and convex(ring) and house["levels"] >= 2 and h % 10 < 8:
            bands = self.bands(ring, eave)
        top = ring
        if bands:
            for i, (poly, low, high, out, more) in enumerate(bands):
                scoped = [[dict(o, at=o["at"] + more[e]) for o in row if low < o["y"] < high] for e, row in enumerate(holes)]
                self.wall("fieldstone" if i == 0 else "plaster", poly, low, high, scoped, paint, eave, i + 1 == len(bands))
                self.fittings(poly, scoped, look)
                if i:
                    stepped = out > bands[i - 1][3] + 0.01
                    self.framing(poly, low, high, scoped, (h + i) & U32, paint, not stepped, i + 1 == len(bands))
                    if stepped:
                        self.soffit(bands[i - 1][0], poly, low, paint)
            top = bands[-1][0]
        else:
            if timbered and base < 0.1:
                cut = min(3.0, eave)
                self.wall("fieldstone", ring, base, cut, holes, paint, eave, False)
                if cut < eave:
                    self.wall("plaster", ring, cut, eave, holes, paint, eave, True)
                    self.framing(ring, cut, eave, holes, h, paint, True, True)
            elif material == "plaster" and base < 0.1:
                self.wall("fieldstone", ring, base, plinth, holes, paint, eave, False)
                self.wall("plaster", ring, plinth, eave, holes, paint, eave, True)
                if self.new:
                    self.course(ring, plinth, holes, paint)
            else:
                self.wall("plaster" if timbered else material, ring, base, eave, holes, paint, eave, True)
                if timbered:
                    self.framing(ring, base, eave, holes, h, paint, True, True)
            self.fittings(ring, holes, look)
        self.roof(top, eave, "slate" if slate else "terracotta", "plaster" if timbered else material, paint)

    def bands(self, ring, eave):
        out, low, storey = [], 0.0, 0
        while low < eave - 0.05:
            high = min(low + FLOOR, eave)
            if storey >= 2 and eave - high < 0.5:
                high = eave
            far = JETTY * min(storey, 2)
            poly, more = (ring, [0.0] * len(ring)) if far == 0 else (offset(ring, far) or (None, None))
            if poly is None:
                return None
            out.append((poly, low, high, far, more))
            low, storey = high, storey + 1
        return out if len(out) >= 2 else None

    def edges(self, ring):
        w = np.sign(area(ring))
        for e, (a, b) in enumerate(zip(ring, ring[1:] + ring[:1])):
            a, b = np.array(a, float), np.array(b, float)
            long = np.hypot(*(b - a))
            if long < 0.01:
                continue
            d = (b - a) / long
            yield e, a, d, np.array([d[1], -d[0]]) * w, long

    def wall(self, kind, ring, low, high, holes, paint, eave, last):
        import gator
        mesh = self.mesh(kind)
        mesh.colour = paint[kind]
        foot = low - 0.05 if low == 0 else low
        for e, a, d, n, long in self.edges(ring):
            cuts = [(o["at"] - o["w"] / 2, o["at"] + o["w"] / 2, max(foot, o["y"] - o["h"] / 2), min(high, o["y"] + o["h"] / 2), o["kind"])
                    for o in holes[e] if o["y"] + o["h"] / 2 > low + 0.01 and o["y"] - o["h"] / 2 < high - 0.01]
            if self.new:
                pieces, shift = gator.wall_pieces(long, foot, high, cuts, last), gator.shift(a, d)
            else:
                pieces, shift = gator.plain_pieces(long, foot, high, cuts), (0.0, 0.0)
            for (x0, x1, y0, y1), runs in pieces:
                pts = [(*(a + d * x), y) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
                grime = lambda y: 0.74 + 0.26 * min(1, max(0, y / 2.8))
                mesh.quad([(p[0], p[2], p[1]) for p in pts], (n[0], 0, n[1]),
                          [(x / 7 + shift[0], y / 7 + shift[1]) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))],
                          (1,) * 4 if self.new else [grime(y) for y in (y0, y0, y1, y1)],
                          list(zip((y0, y0, y1, y1), runs)))

    def course(self, ring, top, holes, paint):
        """`add_course` of gator.rs, without the ends beside a door."""
        mesh = self.mesh("fieldstone")
        profile, shades = [(0.0, -0.085), (0.045, -0.065), (0.045, -0.015), (0.0, 0.02)], (0.45, 0.95, 1.05)
        for e, a, d, n, long in self.edges(ring):
            gaps = sorted((o["at"] - o["w"] / 2, o["at"] + o["w"] / 2) for o in holes[e] if o["y"] - o["h"] / 2 < top < o["y"] + o["h"] / 2)
            for (_, x0), (x1, _) in zip([(0, 0.0)] + gaps, gaps + [(long, 0)]):
                for (p, y0), (q, y1), shade in zip(profile, profile[1:], shades):
                    mesh.colour = (*(shade * v for v in paint["fieldstone"][:3]), paint["fieldstone"][3])
                    pts = [a + d * (x0 - p) + n * p, a + d * (x1 + p) + n * p, a + d * (x1 + q) + n * q, a + d * (x0 - q) + n * q]
                    high = [top + y0, top + y0, top + y1, top + y1]
                    mesh.quad([(v[0], y, v[1]) for v, y in zip(pts, high)], (n[0] * (y1 - y0), p - q, n[1] * (y1 - y0)),
                              [(x / 7, y / 7) for x, y in zip((x0, x1, x1, x0), high)], (1,) * 4, [(y, 0) for y in high])

    def soffit(self, inner, outer, y, paint):
        mesh = self.mesh("plaster")
        c = paint["plaster"]
        mesh.colour = (c[0] * 0.5, c[1] * 0.5, c[2] * 0.5, c[3])
        beam = self.mesh("sills")
        beam.colour = paint["timber"] if self.new else (1, 1, 1, 1)
        for i in range(len(inner)):
            j = (i + 1) % len(inner)
            pts = [(outer[i][0], y, outer[i][1]), (outer[j][0], y, outer[j][1]), (inner[j][0], y, inner[j][1]), (inner[i][0], y, inner[i][1])]
            mesh.quad(pts, (0, -1, 0), [(p[0] / 7, p[2] / 7) for p in pts], seconds=((y, 0),) * 4)
            a, b = np.array(outer[i]), np.array(outer[j])
            long = np.hypot(*(b - a))
            if long > 0.4:
                m = (a + b) / 2
                beam.box((m[0], y + 0.09, m[1]), (long / 2, 0.1, 0.085), (b - a) / long)

    def member(self, mesh, o, d, n, a, b, half, proud, ends):
        at = lambda p: np.array([o[0] + d[0] * p[0], p[1], o[1] + d[1] * p[0]])
        N = np.array([n[0], 0, n[1]])
        axis = at(b) - at(a)
        long = np.linalg.norm(axis)
        axis /= long
        across = np.cross(N, axis)
        deep = (proud + 0.04) / 2
        s, e = at(a) + N * (proud - deep), at(b) + N * (proud - deep)
        w, t = across * half, N * deep
        # The grain goes along the piece: the picture has it upright.
        seed = (a[0] * 1.37 + a[1] * 0.71 + o[0] * 0.13) % 1.0
        def face(points, normal):
            u, v = np.linalg.norm(points[1] - points[0]) / 3.5, np.linalg.norm(points[2] - points[1]) / 3.5
            uv = [(seed, 0), (seed, u), (seed + v, u), (seed + v, 0)] if self.new else [(0, 0), (u, 0), (u, v), (0, v)]
            mesh.quad(points, normal, uv)
        face([s - w + t, e - w + t, e + w + t, s + w + t], N)
        face([s - w - t, e - w - t, e - w + t, s - w + t], -across)
        face([s + w + t, e + w + t, e + w - t, s + w - t], across)
        if ends:
            face([s - w - t, s - w + t, s + w + t, s + w - t], -axis)
            face([e - w - t, e + w - t, e + w + t, e - w + t], axis)

    def framing(self, ring, low, high, holes, h, paint, rail, last):
        tall = high - low
        if tall < 0.4:
            return
        mesh = self.mesh("framing")
        mesh.colour = paint["timber"]
        head = high - (UNDER_ROOF if last else 0)
        for e, a, d, n, long in self.edges(ring):
            if long < 0.6:
                continue
            eh = h ^ (e * 0x9E3779B9 & U32)
            foot = low + (RAIL - 0.01 - RAIL if rail else 0)
            mesh.box((a[0], (foot + head) / 2, a[1]), (0.11, (head - foot) / 2, 0.11), d)
            cuts = [o for o in holes[e] if o["y"] + o["h"] / 2 > low + 0.05 and o["y"] - o["h"] / 2 < high - 0.05]
            ys = [low + RAIL - 0.01] if rail else []
            line = (floor(low / FLOOR) + 1) * FLOOR
            while line < head - 0.45:
                if line > low + 0.45:
                    ys.append(line)
                line += FLOOR
            if last:
                ys.append(head - RAIL)
            for y in ys:
                self.member(mesh, a, d, n, (0.1, y), (long - 0.1, y), RAIL, PLATE, False)
            if tall < 1.1:
                continue
            at, k = 0.85 + eh % 37 / 60, 0
            while at < long - 0.7:
                if all(abs(at - o["at"]) > o["w"] / 2 + 0.17 for o in cuts):
                    self.member(mesh, a, d, n, (at, low + 0.06), (at, head - (0.06 if last else 0)), 0.055, 0.12, False)
                at += 1.2 + (eh ^ (k * 0x85EBCA6B & U32)) % 61 / 100
                k += 1
            rise = min(tall - 0.3, 2.35)
            run = rise * 0.55 + 0.35
            pick = (eh >> 6) % 3
            for v, (x0, x1) in enumerate(((0.16, 0.16 + run), (long - 0.16, long - 0.16 - run))):
                lo, hi = min(x0, x1), max(x0, x1)
                if pick in (2, v) and lo > 0.1 and hi < long - 0.1 and all(o["at"] + o["w"] / 2 + 0.15 < lo or o["at"] - o["w"] / 2 - 0.15 > hi for o in cuts):
                    self.member(mesh, a, d, n, (x0, low + 0.12), (x1, low + 0.12 + rise), 0.065, 0.115, True)

    def fittings(self, ring, holes, look):
        glass, sills, doors = self.mesh("glass"), self.mesh("sills"), self.mesh("doors")
        sills.colour = (*look["oak"], 1) if look else (1, 1, 1, 1)
        for e, a, d, n, long in self.edges(ring):
            N = (n[0], 0, n[1])
            for o in holes[e]:
                p = a + d * o["at"]
                def panel(mesh, back, w, h, y=o["y"]):
                    q = p - n * back
                    s = [(q[0] + d[0] * x, y + v, q[1] + d[1] * x) for x, v in ((-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2))]
                    mesh.quad(s, N, [(0, h / 3.5), (w / 3.5, h / 3.5), (w / 3.5, 0), (0, 0)])
                if o["kind"] == "door":
                    panel(doors, 0.10, o["w"], o["h"])
                else:
                    panel(glass, 0.15, o["w"] + 0.06, o["h"] + 0.06)
                    panel(sills, 0.12, 0.055, o["h"] - 0.08)
                    panel(sills, 0.12, o["w"] - 0.08, 0.055)
                    low = o["y"] - o["h"] / 2 - 0.04
                    sills.box((p[0] + n[0] * 0.05, low, p[1] + n[1] * 0.05), (o["w"] / 2 + 0.08, 0.045, 0.09), d)
                for side in (-1, 1):
                    q = p + d * side * o["w"] / 2 - n * 0.075
                    sills.box((q[0], o["y"], q[1]), (0.01, o["h"] / 2, 0.075), d)
                    if o["shut"]:
                        q = p + d * side * (o["w"] * 0.75 + 0.03) + n * 0.03
                        sills.box((q[0], o["y"], q[1]), (o["w"] / 4, o["h"] / 2, 0.02), d)
                sills.box((p[0] + n[0] * 0.03, o["y"] + o["h"] / 2 + 0.05, p[1] + n[1] * 0.03), (o["w"] / 2 + 0.06, 0.055, 0.07), d)

    def roof(self, ring, eave, kind, wall, paint):
        roof, gable = self.mesh(kind), self.mesh(wall)
        roof.colour = paint["roof"]
        if len(ring) != 4:
            return
        p = [np.array(v, float) for v in ring]
        s, t = np.hypot(*(p[1] - p[0])), np.hypot(*(p[2] - p[1]))
        rise = min(4.2, max(1.25, min(s, t) * 0.32 + 0.65))
        if s <= t:
            ra, rb, pairs, gables = (p[0] + p[1]) / 2, (p[2] + p[3]) / 2, [(p[0], p[3]), (p[1], p[2])], [(p[0], p[1], 0), (p[2], p[3], 1)]
        else:
            ra, rb, pairs, gables = (p[1] + p[2]) / 2, (p[3] + p[0]) / 2, [(p[1], p[0]), (p[2], p[3])], [(p[1], p[2], 0), (p[3], p[0], 1)]
        way = (rb - ra) / np.hypot(*(rb - ra))
        for near, far in pairs:
            out = (near + far) / 2 - (ra + rb) / 2
            half = max(np.hypot(*out), 0.05)
            out /= half
            drop = 0.55 * rise / half
            en, ef = near + out * 0.55 - way * 0.32, far + out * 0.55 + way * 0.32
            rn, rf = ra - way * 0.32, rb + way * 0.32
            pts = [np.array(v) for v in ((en[0], eave - drop, en[1]), (ef[0], eave - drop, ef[1]), (rf[0], eave + rise, rf[1]), (rn[0], eave + rise, rn[1]))]
            n = np.cross(pts[1] - pts[0], pts[3] - pts[0])
            n /= np.linalg.norm(n) * (1 if n[1] > 0 else -1)
            slope, ed = hypot(half + 0.55, rise + drop), (ef - en) / np.hypot(*(ef - en))
            u = lambda q: (q - en) @ ed / 7
            roof.quad(pts, n, [(u(en), 0), (u(ef), 0), (u(rf), -slope / 7), (u(rn), -slope / 7)])
        gable.colour = paint[wall]
        w = np.sign(area(list(ring)))
        for a, b, k in gables:
            r = (ra, rb)[k]
            d = (b - a) / np.hypot(*(b - a))
            pts = [(a[0], eave, a[1]), (b[0], eave, b[1]), (r[0], eave + rise, r[1])]
            gable.triangle(pts, (d[1] * w, 0, -d[0] * w), [(0, eave / 7), (np.hypot(*(b - a)) / 7, eave / 7), (np.hypot(*(r - a)) / 7, (eave + rise) / 7)],
                           [(q[1], 0.0) for q in pts])

    # ------------------------------------------------------------ the ground
    def streets(self, middle, far):
        sheets = {}
        flat = lambda name, pts, y, tile=6.0: sheets.setdefault((name, y, tile), []).append(pts)
        over = lambda x, z: self.land.ground(complex(x, z)) if self.land else 0.0
        x0, x1, z0, z1 = middle[0] - far, middle[0] + far, middle[1] - far, middle[1] + far
        for tri in (((x0, z0), (x0, z1), (x1, z1)), ((x0, z0), (x1, z1), (x1, z0))):
            flat("soil", tri, -0.035, 9.0)
        for site in PLAN["sites"]:
            ring = [tuple(q) for q in site["polygon"]]
            if site["id"] == "lanthorn_precinct" or min(hypot(q[0] - middle[0], q[1] - middle[1]) for q in ring) > far:
                continue
            name = "paving" if site["kind"] in ("square", "monument", "precinct") else "yard"
            for i, j, k in ears(ring):
                flat(name, (ring[i], ring[j], ring[k]), 0.012)
        for road, (breadth, points) in ((road, stretch) for road in PLAN["roads"] for stretch in laid(road)):
            name = "cut" if road["tier"] == "cut" else "cobbles"
            half, y = breadth / 2, 0.026 if name == "cut" else 0.024
            for a, b in zip(points, points[1:]):
                a, b = np.array(a, float), np.array(b, float)
                d = (b - a) / np.hypot(*(b - a))
                s = np.array([-d[1], d[0]]) * half
                for tri in ((a - s, a + s, b + s), (a - s, b + s, b - s)):
                    flat(name, tri, y)
            for q in points:
                for k in range(12):
                    t0, t1 = k * np.pi / 6, (k + 1) * np.pi / 6
                    flat(name, (q, (q[0] + half * np.cos(t0), q[1] + half * np.sin(t0)), (q[0] + half * np.cos(t1), q[1] + half * np.sin(t1))), y + 0.0002)
        # The raised banks of the Cut and its kerbs, without their openings.
        if abs(middle[0] + 213.5) < far:
            kerb = self.mesh("kerb")
            for lo, hi in ((105.0, 325.5), (-216.3, 23.8), (-422.0, -294.7)):
                for bank, line, wall in ((-1, -218.5, -225.2), (1, -208.5, -201.8)):
                    a, b = sorted((line + bank * 0.15, wall))
                    for tri in (((a, lo), (a, hi), (b, hi)), ((a, lo), (b, hi), (b, lo))):
                        flat("margin", tri, 0.28)
                    kerb.colour = (1, 1, 1, 0.5)
                    z = lo
                    while z < hi:
                        long = 1.0 + 0.6 * ((z * 7.31) % 1)
                        kerb.colour = (*(np.array([1, 1, 1]) * (0.72 + 0.3 * ((z * 3.17) % 1))), 0.7)
                        kerb.box((line, 0.10 + over(line - bank * 0.3, z + long / 2), z + long / 2), (0.15, 0.20, long / 2 - 0.008), (1, 0), 7)
                        z += long
        for (name, y, tile), triangles in sheets.items():
            t = np.array(triangles, float)
            edge = hem(t, middle) if name != "soil" else None
            if self.land:
                edge = edge and self.clear(*edge, middle)
                t = self.land.lay(t, middle, far)
                # The sheets lie farther from each other than they do in the game, for they are not quite as round as the ground.
                y = {"soil": -0.06, "paving": 0.002, "yard": 0.002}.get(name, y)
            p = t.reshape(-1, 2)
            high, normal = self.land.ground.many(p, True) if self.land else (np.zeros(len(p)), np.tile((0.0, 1.0, 0.0), (len(p), 1)))
            self.mesh(name).done.append(np.column_stack([p[:, 0], high + y, p[:, 1], normal, p / tile, np.tile((3.0, 0, 1, 1, 1, 1), (len(p), 1))]).astype(np.float32))
            if edge is not None and len(edge[0]):
                (p, out), n = edge, len(edge[0])
                high, normal = self.land.ground.many(p, True) if self.land else (np.zeros(n), np.tile((0.0, 1.0, 0.0), (n, 1)))
                q, deep = p + out, 0.9 * np.hypot(*out.T)
                self.mesh(name).done.append(np.column_stack([q[:, 0], high + y - deep, q[:, 1], normal, (p + 2 * out) / tile, np.tile((3.0, 0, 1, 1, 1, 1), (n, 1))]).astype(np.float32))

    def clear(self, places, outs, middle):
        """Those of the edges that lie where no wall and no stair is."""
        rings = self.land.walls.holes + [stair.outline for stair in self.land.stairs]
        p = (places + outs).reshape(-1, 6, 2).mean(1)
        p, taken = p[:, 0] + 1j * p[:, 1], np.zeros(len(p), bool)
        for ring in rings:
            if abs(ring[0] - complex(*middle)) < 90:
                turns = np.array([((b - a).conjugate() * (p - a)).imag for a, b in zip(ring, ring[1:] + ring[:1])])
                taken |= (turns >= 0).all(0) | (turns <= 0).all(0)
        keep = np.repeat(~taken, 6)
        return places[keep], outs[keep]


def hem(triangles, middle, near=45.0):
    """The edge of the stone all round a sheet, down into the next (`hem` in terrain_trial/land.rs): the
    corners of its triangles on the sheet, and how far out each of them is."""
    name = lambda p, q: tuple(sorted((tuple(np.round(p, 4)), tuple(np.round(q, 4)))))
    sides, places, outs = {}, [], []
    for t in triangles:
        for k in range(3):
            sides.setdefault(name(t[k], t[(k + 1) % 3]), []).append((t[k], t[(k + 1) % 3], t[(k + 2) % 3]))
    for used in sides.values():
        a, b, c = used[0]
        long = np.hypot(*(b - a))
        if len(used) > 1 or long < 1e-6:
            continue
        n = np.array([a[1] - b[1], b[0] - a[0]]) / long
        n *= -np.sign(n @ (c - a)) * 0.1
        cuts = [a + (b - a) * k / ceil(long) for k in range(ceil(long) + 1)]
        for p, q in zip(cuts, cuts[1:]):
            if np.hypot(*(p - middle)) < near:
                places += [p, q, q, p, q, p]
                outs += [0 * n, 0 * n, n, 0 * n, n, n]
    return np.array(places).reshape(-1, 2), np.array(outs).reshape(-1, 2)


def ears(ring):
    """The triangles of a ring, by its corners."""
    left = list(range(len(ring))) if area(ring) > 0 else list(range(len(ring)))[::-1]
    cross = lambda a, b, c: (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    out = []
    while len(left) > 3:
        for k in range(len(left)):
            i, j, l = left[k - 1], left[k], left[(k + 1) % len(left)]
            a, b, c = ring[i], ring[j], ring[l]
            if cross(a, b, c) <= 1e-4:
                continue
            if any(min(cross(a, b, ring[q]), cross(b, c, ring[q]), cross(c, a, ring[q])) >= -1e-4 for q in left if q not in (i, j, l)):
                continue
            out.append((i, j, l))
            left.pop(k)
            break
        else:
            break
    return out + [tuple(left[:3])]
