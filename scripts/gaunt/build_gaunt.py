"""Build the room under the old Gaunt house and pack it for the game. Run in Blender:

    blender -b -t 2 --python scripts/gaunt/build_gaunt.py -- [--samples N]

Writes assets/places/gaunt.bin: every batch with its corners. Each corner has how much of the
sky reaches it, for the game's light from the sky knows of no roof, and how much light of the
lanterns the walls throw back at it, for the game has no such light. Blender works both out.
The pictures come from paint.py. Nothing is downloaded.
"""
import argparse
import sys
from pathlib import Path
from struct import pack

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import plan as P  # noqa: E402
from lamps import DAYLIGHT, DAY_FILL, FILL, LAMPS  # noqa: E402
from shapes import Batch, unit  # noqa: E402

OUT = HERE.parents[1] / "assets/places/gaunt.bin"
FOOT = -0.45                # walls go down so far, for the ground is not level everywhere
OAK, DARK = (1.20, 1.22, 1.26), (0.62, 0.61, 0.62)
GREY = np.array([2.6, 3.0, 3.6])      # wood that has stood in salt and weather
IRON = (0.050, 0.048, 0.046)
SOOT = (0.012, 0.011, 0.010)            # the iron of a lantern


def house_tint(name):
    """The colour of the stone of a house, as `building_tint` and `house_stone` have it."""
    code = 2166136261
    for c in name.encode():
        code = (code ^ c) * 16777619 & 0xffffffff
    value, warmth = 0.86 + code % 61 / 60 * 0.20, 0.965 + (code >> 8) % 41 / 40 * 0.07
    return 3.5 * np.array([value * warmth, value, value / warmth])


HOUSE_TINT = house_tint("named_gaunt_house")
UP = np.array([0.0, 1, 0])
b = {name: Batch(name) for name in ("salt", "stone", "field", "floor", "timber", "slate", "cloth", "plain", "iron", "glass")}
rng = np.random.default_rng(77)


def wall(a, c, y, out, seed, rough=0.014, cell=0.24, holes=()):
    """An upright wall of rubble from `a` to `c` (x, z), not quite even, less rectangles
    (from, to, bottom, top) along it."""
    a, c = np.asarray(a, float), np.asarray(c, float)
    long = np.linalg.norm(c - a)
    way, out = (c - a) / long, unit((out[0], 0, out[1]))
    s_cuts = sorted({0, long, *(v for h in holes for v in h[:2])})
    y_cuts = sorted({y[0], y[1], *(v for h in holes for v in h[2:])})
    shift = np.random.default_rng(seed).uniform(0, 1, 2)
    for s0, s1 in zip(s_cuts, s_cuts[1:]):
        for y0, y1 in zip(y_cuts, y_cuts[1:]):
            if any(h[0] <= (s0 + s1) / 2 <= h[1] and h[2] <= (y0 + y1) / 2 <= h[3] for h in holes):
                continue
            s = np.linspace(s0, s1, max(2, int(np.ceil((s1 - s0) / cell)) + 1))
            t = np.linspace(y0, y1, max(2, int(np.ceil((y1 - y0) / cell)) + 1))
            ss, tt = np.meshgrid(s, t, indexing="ij")
            p = np.stack([a[0] + way[0] * ss, tt, a[1] + way[1] * ss], -1)
            p += (rough * P.lumps(ss + 3.1 * seed, tt, seed))[..., None] * out
            b["stone"].grid(p, np.stack([ss / 5 + shift[0], -tt / 5 + shift[1]], -1), out)


def semicircle(half, rise, n=22):
    """An arch from left to right over a middle at 0: (u, height over the springing)."""
    radius = (half * half + rise * rise) / (2 * rise)
    top = np.arcsin(min(1.0, half / radius)) if rise <= half else np.pi / 2
    turn = np.linspace(-top, top, n + 1)
    return np.stack([radius * np.sin(turn), radius * np.cos(turn) - (radius - rise)], 1), radius, rise - radius


def arch(middle, along, half, spring, rise, faces, sides, y_top, ring=0.36, legs=(True, True), seed=0, stones=17, street=None):
    """A wall with an arch in it. `middle` (x, z) of the opening, `along` a unit vector;
    `faces` two offsets across the wall; `sides` how far the wall goes from the middle.
    `street` is the face that goes on in the wall of the house: which one, how far it goes to
    each side, and where along the wall of the plan a place is."""
    along = unit((along[0], 0, along[1]))
    through = np.cross(along, UP)
    mid = np.array([middle[0], 0, middle[1]], float)
    curve, radius, centre = semicircle(half, rise)
    r = np.random.default_rng(seed)
    at = lambda u, y, d: mid + along * u + UP * y + through * d
    def sheet(uu, yy, d, sign, outer):
        p = at(uu[..., None], yy[..., None], d)
        if outer:       # as `add_wall_face_with_holes` and `grime_shade` have it in src/city/mod.rs
            shade = 0.74 + 0.26 * np.clip(yy / 2.8, 0, 1)
            b["field"].grid(p, np.stack([street[2](p) / 7, yy / 7], -1), through * sign, shade[..., None] * HOUSE_TINT)
        else:
            b["stone"].grid(p, np.stack([uu / 5, -yy / 5], -1), through * sign)
    for d, sign in zip(faces, (-1, 1)):
        outer = street is not None and sign == street[0]
        reach = street[1] if outer else sides
        for u0, u1 in ((-reach[0], -half), (half, reach[1])):
            if u1 - u0 > 0.02:
                n = max(2, int((u1 - u0) / 0.25) + 1)
                uu, yy = np.meshgrid(np.linspace(u0, u1, n), np.linspace(FOOT, y_top, 18), indexing="ij")
                sheet(uu, yy, d, sign, outer)
        lo = spring + curve[:, 1]
        k = np.linspace(0, 1, 5)
        yy = lo[:, None] + (y_top - lo)[:, None] * k
        uu = np.repeat(curve[:, :1], 5, 1)
        sheet(uu, yy, d, sign, outer)
        cool = np.array([0.92, 1.0, 1.16]) if outer else 1.0        # among grey stone, greyer
        # The ring of cut stones stands a little out from the rubble.
        proud = d + sign * 0.022
        end = np.arcsin(min(1.0, half / radius)) if rise <= half else np.pi / 2
        cuts = np.linspace(-end, end, stones + 1)
        for i in range(stones):
            t0, t1 = cuts[i] + 0.006 / radius, cuts[i + 1] - 0.006 / radius
            deep = ring * (1.12 if i == stones // 2 else r.uniform(0.90, 1.05))
            tint = r.uniform(0.80, 1.12) * np.array([1.05, 1.0, 0.92]) * cool
            q = [(np.sin(t) * w, spring + centre + np.cos(t) * w) for t, w in ((t0, radius - 0.012), (t1, radius - 0.012), (t1, radius + deep), (t0, radius + deep))]
            push = proud + sign * r.uniform(-0.008, 0.012)
            front = [at(u, y, push) for u, y in q]
            back = [at(u, y, d - sign * 0.05) for u, y in q]
            shift = r.uniform(0, 1, 2)
            uv = [(u / 14 + shift[0], -y / 14 + shift[1]) for u, y in q]
            b["stone"].facet(front, through * sign, uv, tint)
            core = np.mean(front, 0)
            for j in range(4):
                m = (j + 1) % 4
                b["stone"].facet([front[j], front[m], back[m], back[j]], (front[j] + front[m]) / 2 - core, [uv[j], uv[m], uv[m], uv[j]], tint * 0.75)
        for leg, u in zip(legs, (-1, 1)):
            y0, i = FOOT, 0
            while leg and y0 < spring - 0.05:
                high = min(r.uniform(0.24, 0.36), spring - y0)
                wide = 0.42 if i % 2 else 0.27
                tint = r.uniform(0.80, 1.10) * np.array([1.04, 1.0, 0.93]) * cool
                b["stone"].block(at(u * (half - 0.012 + wide / 2), y0 + high / 2, d + sign * 0.0), (along, UP, through),
                                 (wide / 2, high / 2 - 0.006, 0.016 + r.uniform(0, 0.01)), 14.0, tint, 0.012, 0.004, int(r.integers(1e6)))
                y0, i = y0 + high, i + 1
    # Inside the opening.
    path = np.concatenate([[(-half, FOOT)], [(-half, spring * 0.5)], np.stack([curve[:, 0], curve[:, 1] + spring], 1),
                           [(half, spring * 0.5)], [(half, FOOT)]])
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    d = np.linspace(faces[0], faces[1], 6)
    p = np.array([[at(u, y, k) for k in d] for u, y in path])
    n_up = np.array([0, spring * 0.6, 0]) + mid
    uv = np.stack(np.meshgrid(run / 5, d / 5, indexing="ij")[::-1], -1)       # its courses go in under the arch
    for i in range(len(path) - 1):
        q = [p[i], p[i + 1]]
        inward = np.array(n_up + through * np.mean(faces)) - (p[i][2] + p[i + 1][2]) / 2
        b["stone"].grid(np.stack(q), uv[i:i + 2], inward, 0.92)


# ---------------------------------------------------------------- walls

def walls():
    z = np.linspace(*P.SALT, 131)
    p, up = P.right_wall(z, 50)
    u = P.salt_along(z)
    b["salt"].grid(p, np.stack([np.repeat(u[:, None], 50, 1), 1 - up / P.SALT_ARC], -1), (-1, 0, 0))
    z = np.linspace(P.SALT[1], P.BACK_Z, 170)
    p, up = P.right_wall(z, 26)
    b["stone"].grid(p, np.stack([np.repeat(z[:, None] / 3.0, 26, 1), -up / 3.0], -1), (-1, 0, 0))
    # The wing on the left, with a cellar door, and the pier that joins it to the next house.
    top = P.HOUSE
    door = (5.35, 6.45, FOOT, 1.98)
    wall((P.LEFT, P.ARCH_Z), (P.LEFT, P.WING_Z - 0.1), (FOOT, top), (1, 0), 3, holes=[door])
    corner = (float(P.ferrant_x(P.FERRANT[0][1])) + 0.035, P.FERRANT[0][1] + 0.02)
    wall((P.LEFT, P.WING_Z - 0.1), corner, (FOOT, top), (1, -1), 5, cell=0.2)
    wall((-161.95, P.WING_Z), (-161.95, -5.40), (FOOT, 4.0), (-1, 0), 6)
    z = np.linspace(corner[1], P.COVER_Z, 110)
    y = np.linspace(FOOT, top, 18)
    zz, yy = np.meshgrid(z, y, indexing="ij")
    x = P.ferrant_x(zz) + 0.035 + 0.010 * P.lumps(zz, yy, 12)
    b["stone"].grid(np.stack([x, yy, zz], -1), np.stack([zz / 5 + 0.4, -yy / 5 + 0.2], -1), (1, 0, 0))
    end = float(P.ferrant_x(P.COVER_Z))
    b["stone"].facet([(end - 0.02, FOOT, P.COVER_Z), (end + 0.045, FOOT, P.COVER_Z), (end + 0.045, top, P.COVER_Z), (end - 0.02, top, P.COVER_Z)],
                     (0, 0, 1), [(0, 0), (0.01, 0), (0.01, -0.8), (0, -0.8)])
    # Its door: planks on ledges in a deep reveal, under a lintel.
    z0, z1 = P.ARCH_Z + door[0], P.ARCH_Z + door[1]
    back = P.LEFT - 0.20
    for zc, out in ((z0, 1), (z1, -1)):
        b["stone"].facet([(P.LEFT + 0.01, FOOT, zc), (back, FOOT, zc), (back, door[3], zc), (P.LEFT + 0.01, door[3], zc)], (0, 0, out),
                         [(0, 0), (0.05, 0), (0.05, -0.5), (0, -0.5)], 0.8)
    for i in range(5):
        w = (z1 - z0) / 5
        b["timber"].block((back + 0.02, (FOOT + door[3]) / 2, z0 + w * (i + 0.5)), np.eye(3), (0.03, (door[3] - FOOT) / 2, w / 2 - 0.004), 2.4,
                          np.array(OAK) * rng.uniform(0.75, 1.0), 0.008, 0.002, 40 + i)
    b["timber"].facet([(back - 0.02, FOOT, z0), (back - 0.02, FOOT, z1), (back - 0.02, door[3], z1), (back - 0.02, door[3], z0)], (1, 0, 0), [(0, 0)] * 4, (0.1, 0.1, 0.1))
    for y in (0.35, 1.10, 1.70):
        b["iron"].block((back + 0.055, y, (z0 + z1) / 2 - 0.08), np.eye(3), (0.008, 0.028, (z1 - z0) / 2 - 0.12), 1, IRON, 0.003)
    b["iron"].rope([(back + 0.07 + 0.03 * np.sin(t), 1.02 - 0.07 * np.cos(t), z1 - 0.2 + 0.07 * np.sin(t)) for t in np.linspace(0, 2 * np.pi, 13)], 0.009, 1, IRON, 5, True)
    b["stone"].block(((P.LEFT + back) / 2 + 0.02, -0.02, (z0 + z1) / 2), np.eye(3), (0.14, 0.05, (z1 - z0) / 2), 14, (0.9, 0.87, 0.8), 0.015)
    b["timber"].beam((P.LEFT + 0.02, door[3] + 0.10, z0 - 0.28), (P.LEFT + 0.02, door[3] + 0.10, z1 + 0.28), 0.16, 0.24, colour=OAK, seed=9)
    # The arch to the street, and the one from the yard.
    middle, half, spring = P.ARCH
    arch((middle, 0), (1, 0), half, spring, half, (P.STREET_Z, P.ARCH_Z), (middle + 162.0, P.RIGHT - middle), P.HOUSE, seed=21,
         street=(-1, (middle - P.YARD_X - 4.9, P.YARD_X + 8.6 - middle), lambda p: p[..., 0] - P.YARD_X))
    z0, z1 = float(P.ferrant_z(P.YARD_X)) + 0.02, 27.20
    arch((0, (z0 + z1) / 2), (0, 1), (z1 - z0) / 2, 2.35, 0.78, (-P.GATE_X, -P.YARD_X), ((z1 - z0) / 2, P.BACK_Z + 0.06 - (z0 + z1) / 2), P.HOUSE,
         ring=0.32, legs=(False, True), seed=22, stones=13, street=(1, ((z1 - z0) / 2, 27.28 - (z0 + z1) / 2), lambda p: 32.1 - p[..., 2]))
    b["slate"].facet([(P.YARD_X - 0.12, 3.96, z0 - 0.06), (P.GATE_X + 0.12, 3.96, z0 - 0.06), (P.GATE_X + 0.12, 3.96, P.BLOCK_Z), (P.YARD_X - 0.12, 3.96, P.BLOCK_Z)],
                     UP, [(0, 0), (0.3, 0), (0.3, 0.3), (0, 0.3)])
    for x, out in ((P.YARD_X - 0.12, -1), (P.GATE_X + 0.12, 1)):
        b["stone"].facet([(x, 3.84, z0 - 0.02), (x, 3.96, z0 - 0.02), (x, 3.96, P.BLOCK_Z), (x, 3.84, P.BLOCK_Z)], (out, 0, 0), [(0, 0), (0.02, 0), (0.02, 0.2), (0, 0.2)], 0.9)
    wall((-156.7, P.BACK_Z), (P.GATE_X, P.BACK_Z), (FOOT, top), (0, -1), 8)


# ---------------------------------------------------------------- timber

BEAMS = [-13.5, -11.35, -9.1, -6.95, -4.75, -2.4, -0.15, 2.05, 4.45, 6.8, 9.2, 11.6, 14.0, 16.3, 18.5, 20.35]


def left_x(z):
    return P.LEFT if z < P.WING_Z else float(P.ferrant_x(z))


def timber():
    t = b["timber"]
    for i, z in enumerate(BEAMS):
        x0, x1 = left_x(z) - 0.02, float(P.right_x(z)) + 0.15
        high = BOARDS_TO_BEAM + rng.uniform(-0.015, 0.02)
        t.beam((x0, P.BOARDS - high / 2, z + rng.uniform(-0.05, 0.05)), (x1, P.BOARDS - high / 2, z + rng.uniform(-0.05, 0.05)),
               rng.uniform(0.27, 0.33), high, colour=np.array(OAK) * rng.uniform(0.75, 1.0), seed=100 + i, ends=False)
        # Corbels in the left wall, and curved braces where there is head room.
        if z < 9.0:
            s = left_x(z) + 0.035
            curve = [(s + 0.03 + 0.80 * k**1.6, 2.72 + (P.BEAMS - 2.72) * k**0.75, z) for k in np.linspace(0, 1, 6)]
            for q, w in zip(curve, curve[1:]):
                t.beam(q, w, 0.15, 0.13, colour=np.array(OAK) * 0.85, seed=140 + i, wane=0.004, ends=False)
            t.block((s + 0.05, 2.74, z), np.eye(3), (0.06, 0.16, 0.10), 2.4, np.array(OAK) * 0.8, 0.015, 0.004, 160 + i)
    # Joists over them, and boards.
    for k, x in enumerate((-160.6, -159.5, -158.6, -157.0, -156.3)):
        z1 = P.COVER_Z if x > -159.4 else (6.5 if x < -160 else 14.0)
        lo = P.ARCH_Z if x < -160 or x > -158 else P.ARCH_Z
        if x < -160:
            z1 = -4.7
        t.beam((x, P.BOARDS - 0.055, lo), (x + rng.uniform(-0.05, 0.05), P.BOARDS - 0.055, z1), 0.10, 0.11, colour=np.array(DARK) * 1.1, seed=180 + k, ends=False)
    def boards(x0, x1, z0, z1, seed, slant=None):
        r = np.random.default_rng(seed)
        x = x0
        while x < x1 - 0.02:
            w = min(r.uniform(0.17, 0.30), x1 - x)
            z = np.linspace(z0, z1, max(2, int((z1 - z0) / 0.5) + 1))
            y = P.BOARDS + r.uniform(-0.008, 0.010)
            left = np.full(len(z), x + 0.004)
            q = np.stack([np.stack([left, np.full(len(z), y), z], -1), np.stack([left + w - 0.008, np.full(len(z), y), z], -1)], 1)
            u = r.uniform(0, 1)
            t.grid(q, np.stack([np.stack([np.full(len(z), u), z / 2.4], -1), np.stack([np.full(len(z), u + w / 2.4), z / 2.4], -1)], 1), (0, -1, 0),
                   np.array(DARK) * r.uniform(0.7, 1.15))
            x += w
    boards(P.LEFT - 0.6, float(P.right_x(0)) + 0.1, P.ARCH_Z - 0.02, P.COVER_Z, 60)
    boards(P.GAUNT_X, -156.6, P.COVER_Z, P.BACK_Z, 61)
    boards(P.GATE_X - 0.05, P.GAUNT_X, P.BLOCK_Z, P.BACK_Z, 62)
    # The house above is a shell without a floor, and the sun comes in under its eaves. These are
    # of the stone, for the boards throw no shadow. The rooms that are painted behind the windows
    # up there begin at 3.775, and between the boards one would see them shine.
    for x0, x1, z0, z1 in ((-162.1, P.GAUNT_X, P.STREET_Z, P.WING_Z), (P.GAUNT_X, -155.4, P.STREET_Z, P.BACK_Z + 0.2), (P.YARD_X, P.GAUNT_X, P.BLOCK_Z, P.BACK_Z + 0.2)):
        b["stone"].facet([(x0, SHEET, z0), (x1, SHEET, z0), (x1, SHEET, z1), (x0, SHEET, z1)], -UP, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)], (0.02, 0.02, 0.02))
    # Under the slates it is dark, or the day would show between the boards.
    z0, z1 = P.WING_Z, P.COVER_Z + 0.15
    b["stone"].facet([(float(P.ferrant_x(z0)) - 1.1, SHEET, z0), (P.GAUNT_X, SHEET, z0), (P.GAUNT_X, SHEET, z1), (float(P.ferrant_x(z1)) - 0.02, SHEET, z1)], -UP, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)], (0.02, 0.02, 0.02))
    # What carries the wall of the house over the room.
    t.beam((P.GAUNT_X + 0.17, 3.62, P.ARCH_Z), (P.GAUNT_X + 0.17, 3.62, 26.45), 0.34, 0.50, colour=np.array(OAK) * 0.9, seed=70, wane=0.016)
    t.beam((P.GAUNT_X + 0.34, 3.62, P.BLOCK_Z + 0.17), (P.GATE_X - 0.1, 3.62, P.BLOCK_Z + 0.17), 0.34, 0.50, colour=np.array(OAK) * 0.9, seed=71, wane=0.016)
    # Posts: `src/city/gaunt.rs` has a solid for each.
    for i, (x, z, half) in enumerate(POSTS):
        t.beam((x, FOOT, z), (x, 3.45, z), 2 * half, 2 * half, colour=np.array(OAK) * rng.uniform(0.85, 1.0), up=(0, 0, 1), seed=80 + i, wane=0.010)
        b["stone"].block((x, -0.05, z), np.eye(3), (half + 0.07, 0.17, half + 0.07), 14, (0.8, 0.78, 0.72), 0.02, 0.006, 90 + i)
    x, z, _ = POSTS[0]
    t.beam((x - 0.04, 2.80, z), (x - 0.72, P.BEAMS + 0.02, z), 0.14, 0.16, colour=OAK, seed=95, ends=False)
    x, z, _ = POSTS[2]
    t.beam((x, 2.55, z - 0.05), (x, P.BEAMS + 0.02, z - 1.0), 0.16, 0.18, colour=OAK, seed=97, ends=False)
    t.beam((x - 0.05, 2.55, z), (x - 1.0, P.BEAMS + 0.02, z), 0.16, 0.18, colour=OAK, seed=98, ends=False)
    # The roof over the lane, and the board that closes its end.
    z = np.array([P.WING_Z, -5.45, 0, 5, 10, 15, P.COVER_Z + 0.25])
    lo = np.where(z < -5.46, -161.95, P.ferrant_x(np.maximum(z, -5.491)) - 0.0)
    p = np.stack([np.stack([lo, np.full(7, 3.99), z], -1), np.stack([np.full(7, P.GAUNT_X), np.full(7, 4.36), z], -1)], 1)
    b["slate"].grid(p, np.stack([np.stack([z / 5, np.zeros(7)], -1), np.stack([z / 5, (P.GAUNT_X - lo) / 5], -1)], 1), UP)
    end = float(P.ferrant_x(P.COVER_Z))
    b["timber"].facet([(end, 3.42, P.COVER_Z + 0.18), (P.GAUNT_X, 3.42, P.COVER_Z + 0.18), (P.GAUNT_X, 4.34, P.COVER_Z + 0.18), (end, 3.97, P.COVER_Z + 0.18)],
                      (0, 0, 1), [(0, 0), (0, 0.7), (0.38, 0.7), (0.23, 0)], np.array(OAK) * 0.8)


BOARDS_TO_BEAM = P.BOARDS - P.BEAMS
SHEET = P.BOARDS + 0.016    # just over the highest of the boards
# x, z, half the width: by the bellies, in the lane, at the corner, along the arcade, on the
# left, and where the wing meets the next house.
POSTS = [(-156.03, -4.30, 0.11), (-156.12, 2.05, 0.14), (-157.58, 26.32, 0.17), (-162.0, 26.30, 0.15), (-161.21, -6.95, 0.15), (-161.20, -6.10, 0.16)]


# ---------------------------------------------------------------- things

def lantern(at, size, hook):
    """An iron lantern with its flame at `at`, hung from `hook`."""
    at = np.asarray(at, float)
    s, iron = size, b["iron"]
    turn = np.linspace(0, 2 * np.pi, 13)
    # The flame alone: panes would hide it, for nothing here is seen through.
    b["glass"].turned(at - UP * 0.115, UP, [(0.0, 0.0), (0.012, 0.012), (0.017, 0.032), (0.009, 0.066), (0.0, 0.092)], 8, colour=(1.6, 1.6, 1.6))
    b["plain"].turned(at - UP * 0.33 * s, UP, [(0.022, 0.0), (0.022, 0.33 * s - 0.122), (0.0, 0.33 * s - 0.117)], 8, colour=(0.75, 0.68, 0.52))
    for y, r in ((-0.33, 0.150), (-0.15, 0.160), (0.03, 0.172), (0.21, 0.185)):
        ring = [at + UP * y * s + s * r * np.array([np.cos(t), 0, np.sin(t)]) for t in turn]
        iron.rope(ring, 0.011 * s, 1, SOOT, 5, True)
    for t in turn[:-1]:
        way = np.array([np.cos(t), 0, np.sin(t)])
        iron.rope([at + way * 0.140 * s - UP * 0.33 * s, at + way * 0.180 * s + UP * 0.21 * s], 0.009 * s, 1, SOOT, 4)
    iron.turned(at + UP * 0.20 * s, UP, [(0.215 * s, 0.0), (0.205 * s, 0.03 * s), (0.10 * s, 0.13 * s), (0.055 * s, 0.17 * s), (0.055 * s, 0.22 * s), (0.02 * s, 0.25 * s)], 6, colour=SOOT)
    iron.turned(at - UP * 0.36 * s, UP, [(0.0, -0.02 * s), (0.10 * s, 0.0), (0.165 * s, 0.02 * s), (0.165 * s, 0.045 * s), (0.0, 0.05 * s)], 6, colour=SOOT)
    hook = np.asarray(hook, float)
    top = at + UP * 0.45 * s
    n = max(3, int(np.linalg.norm(hook - top) / 0.05))
    for i in range(n):      # the links of its chain
        q, w = top + (hook - top) * i / n, top + (hook - top) * (i + 1) / n
        side = np.array([1, 0, 0]) if i % 2 else np.array([0, 0, 1])
        mid, way = (q + w) / 2, (w - q)
        iron.rope([mid + way * 0.62 * np.cos(t) + side * 0.014 * np.sin(t) for t in np.linspace(0, 2 * np.pi, 9)], 0.004, 1, IRON, 4, True)


SALTED = np.array([1.05, 1.42, 2.85])       # the canvas is yellow, and salt is not
HIDE = np.array([0.17, 0.18, 0.29])


def hanging(x, z, bottom, long, wide, seed):
    """A hide hung by its tail to drain. It has a rolled hem and is choked with salt, and the
    brine runs from the middle of it in threads."""
    r = np.random.default_rng(seed)
    tie = bottom + long
    share = np.array([0, 0.02, 0.045, 0.06, 0.10, 0.20, 0.32, 0.46, 0.60, 0.73, 0.84, 0.92, 0.97, 1.0, 1.05, 1.12])
    radius = np.array([0.93, 1.05, 1.05, 0.95, 0.93, 1.0, 0.99, 0.89, 0.73, 0.54, 0.36, 0.22, 0.155, 0.17, 0.27, 0.31]) * wide
    phase, folds = r.uniform(0, 6.28, 4), int(r.integers(6, 9))

    def dent(t, s):
        high = s * 1.12
        deep = 0.05 + 0.20 * np.clip((high - 0.08) / 0.55, 0, 1)
        fold = -deep * np.abs(np.sin(0.5 * folds * t + phase[0] + 0.7 * high)) + 0.5 * deep
        return 1 + fold + 0.07 * np.sin(2 * t + phase[1] + 3 * high) + 0.05 * np.sin(4 * t + 8 * high + phase[2])
    tone = HIDE * r.uniform(0.85, 1.3)
    salt = np.clip(1 - share / 0.42, 0, 1)[:, None]**1.2
    colour = tone * (1 - 0.6 * salt) + SALTED * 0.26 * salt
    lean = unit((r.uniform(-0.20, 0.20), 1, r.uniform(-0.20, 0.20)))
    foot = np.array([x, tie, z]) - lean * long
    b["cloth"].turned(foot, lean, np.stack([radius, share * long], 1), 32, 0.5, colour, dent)
    # The lump of salt in its mouth.
    deep = r.uniform(0.035, 0.06)
    lump = [(0.0, -deep), (0.22 * wide, -0.95 * deep), (0.45 * wide, -0.80 * deep), (0.68 * wide, -0.25 * deep), (0.84 * wide, 0.0), (0.90 * wide, 0.03)]
    grey = np.array([0.40, 0.385, 0.35]) * r.uniform(0.85, 1.1)
    b["plain"].turned(foot, lean, lump, 26, 1, grey, lambda t, s: 1 + 0.22 * np.sin(3 * t + phase[3]) * np.sin(3.1 * s) + 0.14 * np.sin(7 * t + 9 * s) + 0.09 * np.sin(13 * t + 5 * s))
    for _ in range(5):      # knobs of it round the hem
        t, w = r.uniform(0, 6.28), wide * r.uniform(0.35, 0.98)
        k = r.uniform(0.010, 0.024)
        b["plain"].turned(foot + np.array([w * np.cos(t), -1.4 * k, w * np.sin(t)]), UP, [(0.0, 0.0), (0.7 * k, 0.5 * k), (k, 1.4 * k), (0.7 * k, 2.4 * k)], 6, 1, grey * r.uniform(0.9, 1.3))
    for k in range(3):
        b["cloth"].rope([np.array([x, tie - 0.03 + 0.016 * k, z]) + 0.175 * wide * np.array([np.cos(t), 0, np.sin(t)]) for t in np.linspace(0, 2 * np.pi, 13)], 0.010, 0.25, (0.32, 0.30, 0.32), 5, True)
    b["cloth"].rope([(x, tie, z), (x + r.uniform(-0.02, 0.02), (tie + P.BOARDS) / 2, z), (x, P.BOARDS, z)], 0.013, 0.25, (0.32, 0.30, 0.32), 6)
    for k in range(int(r.integers(5, 8))):
        t, w = r.uniform(0, 6.28), 0.45 * wide * r.random()**0.5
        q = foot - lean * deep * (1 - 1.1 * w / wide) + np.array([w * np.cos(t), 0.02, w * np.sin(t)])
        length = r.uniform(0.30, 0.52)
        b["plain"].turned(q - UP * length, UP, [(0.0008, 0.0), (0.0016, 0.35 * length), (0.0022, 0.8 * length), (0.005, length)], 5, 1, (0.78, 0.77, 0.73))
        for _ in range(3):      # and it falls in drops
            length += r.uniform(0.03, 0.10)
            b["plain"].turned(q - UP * length, UP, [(0.0, 0.0), (0.0028, 0.004), (0.0, 0.013)], 5, 1, (0.78, 0.77, 0.73))


LINEN = np.array([1.08, 1.42, 2.75])        # so the canvas is bleached and dirty, not yellow


def sack(at, half, turn, seed, colour=LINEN * 0.6, tile=0.9, fine=(27, 25)):
    """A full sack lying down. It sags to the sides, has creases and is drawn together at both
    ends, so that nothing sticks out."""
    r = np.random.default_rng(seed)
    a, s = np.meshgrid(np.linspace(0, 2 * np.pi, fine[0]), np.linspace(-1, 1, fine[1]), indexing="ij")
    ph = r.uniform(0, 6.28, 8)
    girth = np.clip(1 - np.abs(s)**2.7, 0, 1)**0.55 + 0.02
    power = lambda v, e: np.sign(v) * np.abs(v)**e
    up, out = power(np.sin(a), 0.92) * girth, power(np.cos(a), 0.86) * girth
    # The salt has gone to one end and to the sides, and the cloth hangs in folds between.
    slump = 1 + 0.10 * s * np.sin(ph[0]) - 0.13 * np.clip(np.sin(a), 0, 1) * np.cos(1.7 * s + ph[1])**2
    groove = lambda v, w: np.exp(-(np.sin(v) / w)**2)
    folds = groove(2.1 * s + 0.9 * np.cos(a) + ph[2], 0.16) + 0.8 * groove(3.3 * s - 1.3 * np.sin(a) + ph[3], 0.13) + 0.6 * groove(1.5 * a + 2.6 * s + ph[4], 0.12)
    crease = -0.075 * np.minimum(folds, 1.4) + 0.045 * np.sin(3 * a + 2.2 * s + ph[3])
    pleat = 0.050 * np.sin(11 * a + ph[4]) * np.clip(np.abs(s) * 2.2 - 1.2, 0, 1)
    dent = slump * (1 + crease + pleat)
    up, out = up * dent, out * dent
    up = np.where(up < 0, up * 0.62, up)
    x = s * half[0] * (1 + 0.05 * np.cos(a + ph[5]))
    y = (0.62 + up) * half[1] - 0.16 * half[1] * np.abs(s)**2
    z = (out + 0.09 * np.sin(2.4 * s + ph[6])) * half[2]
    cos, sin = np.cos(turn), np.sin(turn)
    p = np.stack([at[0] + x * cos + z * sin, at[1] + np.maximum(y, 0.0), at[2] - x * sin + z * cos], -1)
    uv = np.stack([a / (2 * np.pi) * max(1, round(2.6 * (half[1] + half[2]) / tile)), s * half[0] / tile], -1)
    # Dirt below and in the folds.
    tone = 0.62 + 0.42 * np.clip(up, 0, 1) - 0.34 * np.minimum(folds, 1.3) + 0.10 * np.sin(5 * s + 2 * a + ph[7]) + 0.07 * np.sin(9 * s - 5 * a + ph[5])
    middle = np.stack([at[0] + x * cos, np.full_like(x, at[1] + 0.62 * half[1]), at[2] - x * sin], -1)
    b["cloth"].grid(p, uv, middle, np.asarray(colour) * np.clip(tone, 0.22, 1.15)[..., None], close=True)
    for e in (0, -1):
        b["cloth"].facet(p[:-1, e], (p[:, e] - middle[:, fine[1] // 2]).mean(0), uv[:-1, e], np.asarray(colour) * 0.6)


def slumped(at, radius, high, seed, colour, lean=(0, 0)):
    """A big sack that has sunk down on its own foot. The salt has settled low and to one side, the cloth
    lies in deep folds from the cord that shuts it, and a ruff of cloth stands up over the cord. As a round
    dome with shallow creases it looked like an egg."""
    r = np.random.default_rng(seed)
    ph = r.uniform(0, 6.28, 6)
    # From the foot up to the cord, and then the ruff, which opens again.
    rough = np.array([(0.0, 0.0), (0.86, 0.0), (1.02, 0.05), (1.10, 0.15), (1.09, 0.27), (0.99, 0.39), (0.83, 0.50), (0.63, 0.60),
                      (0.42, 0.68), (0.25, 0.74), (0.14, 0.79), (0.115, 0.82), (0.17, 0.88), (0.25, 0.95), (0.29, 1.0), (0.22, 0.97), (0.08, 0.86), (0.0, 0.84)])
    fine = np.linspace(0, len(rough) - 1, 2 * len(rough) - 1)
    profile = np.stack([np.interp(fine, np.arange(len(rough)), rough[:, k]) for k in (0, 1)], 1)
    cord = 22                                   # the ring of the profile where the cord is
    turn, k = np.meshgrid(np.linspace(0, 2 * np.pi, 47), np.arange(len(profile)) / cord, indexing="ij")
    # Seven or eight deep folds fan out from the cord. They are sharp in the hollows and round on the backs.
    fan = turn + 0.35 * np.sin(2 * turn + ph[4]) + 0.25 * np.sin(k * 2.6 + ph[0])
    hollow = np.abs(np.sin(3.5 * fan + ph[1]))**0.55
    hollow = np.where(turn > np.pi, np.abs(np.sin(4.0 * fan + ph[2]))**0.55, hollow)
    seam = np.clip(np.minimum(np.abs(turn - np.pi), np.minimum(turn, 2 * np.pi - turn)) / 0.25, 0, 1)
    hollow = 1 - (1 - hollow) * seam
    deep = np.interp(k, [0.0, 0.25, 0.62, 0.9, 1.0, 1.3], [0.0, 0.10, 0.30, 0.42, 0.25, 0.45])
    # And two where it has buckled under its weight, that run round it.
    groove = lambda v, w: np.exp(-(v / w)**2)
    buckle = groove(k - 0.30 - 0.07 * np.sin(turn + ph[3]) - 0.03 * np.sin(3 * turn + ph[0]), 0.040) * np.clip(np.sin(turn + ph[5]) * 2 + 0.6, 0, 1) \
        + groove(k - 0.47 - 0.08 * np.sin(turn + ph[2]), 0.045) * np.clip(-np.sin(turn + ph[5]) * 2 + 0.4, 0, 1)
    body = np.clip((1 - k) / 0.35, 0, 1)
    size = 1 - deep * (1 - hollow) - 0.12 * buckle + body * (0.13 * np.sin(turn + ph[5]) + 0.08 * np.sin(2 * turn + ph[2] + 1.5 * k))
    # The two corners of the seam at the foot stand out like ears.
    for corner in (ph[3], ph[3] + 2.7):
        off = np.abs((turn - corner + np.pi) % (2 * np.pi) - np.pi)
        size += 0.20 * np.exp(-(off / 0.20)**2) * np.exp(-((profile[None, :, 1] - 0.05) / 0.075)**2)
    size[-1] = size[0]
    wide, up = profile[None, :, 0] * radius * size, profile[:, 1] * high
    # The neck hangs over to the side that it leans to, the more the higher up.
    over = profile[:, 1]**1.7 * high
    axis = np.asarray(at, float) + UP * up[:, None] + np.array([lean[0], 0, lean[1]]) * over[:, None]
    p = axis + np.stack([wide * np.cos(turn), 0 * wide, wide * np.sin(turn)], -1)
    p[..., 1] -= 0.10 * high * body * np.clip(k * 3, 0, 1) * (0.5 + 0.5 * np.sin(turn + ph[5] + 2.0))
    p[..., 1] = np.maximum(p[..., 1], at[1])
    tone = 0.62 + 0.50 * np.clip(profile[None, :, 1] * 1.6, 0, 1) - 0.62 * np.clip(deep * 2.2, 0, 1) * (1 - hollow) - 0.34 * buckle + 0.06 * np.sin(5 * turn + 9 * k + ph[3])
    run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(profile * np.array([radius, high]), axis=0).T))])
    uv = np.stack([turn / (2 * np.pi) * 3, np.broadcast_to(run / 0.9, turn.shape)], -1)
    b["cloth"].grid(p, uv, np.asarray(at, float) + UP * 0.40 * high, np.asarray(colour) * np.clip(tone, 0.2, 1.2)[..., None], close=True)
    # Three turns of cord.
    a = np.linspace(0, 6.28 * 3, 40)
    about = axis[cord]
    b["cloth"].rope([about + np.array([np.cos(t) * 0.135 * radius, (i / 39 - 0.5) * 0.030, np.sin(t) * 0.135 * radius]) for i, t in enumerate(a)], 0.008, 0.25, (0.45, 0.42, 0.44), 5)


def wheel(at, radius, seed):
    at = np.asarray(at, float)
    t, axis = b["timber"], np.array([1.0, 0, 0])
    tone = GREY * 0.85
    turn = np.linspace(0, 2 * np.pi, 29)
    for lo, hi, half, batch, c in ((radius - 0.100, radius - 0.008, 0.034, t, tone), (radius - 0.010, radius, 0.034, b["iron"], np.array(IRON) * 1.3)):
        ring = [(lo, -half), (hi, -half), (hi, half), (lo, half), (lo, -half)]
        for (r0, d0), (r1, d1) in zip(ring, ring[1:]):
            p = np.array([[at + axis * d + r * (np.cos(a) * UP + np.sin(a) * np.array([0, 0, 1])) for r, d in ((r0, d0), (r1, d1))] for a in turn])
            m = np.array([(r0 + r1) / 2 - (lo + hi) / 2, (d0 + d1) / 2])
            for i in range(len(turn) - 1):
                a = (turn[i] + turn[i + 1]) / 2
                out = axis * m[1] + m[0] * (np.cos(a) * UP + np.sin(a) * np.array([0, 0, 1]))
                batch.grid(p[i:i + 2], [[(0.02 * i, 0), (0.02 * i, 0.03)], [(0.02 * i + 0.02, 0), (0.02 * i + 0.02, 0.03)]], out, c)
    t.turned(at - axis * 0.13, axis, [(0.0, 0.0), (0.065, 0.0), (0.075, 0.05), (0.115, 0.07), (0.115, 0.19), (0.075, 0.21), (0.065, 0.26), (0.0, 0.26)], 14, 2.4, tone)
    for k in range(10):
        a = 2 * np.pi * k / 10 + seed
        way = np.cos(a) * UP + np.sin(a) * np.array([0, 0, 1])
        t.beam(at + way * 0.09, at + way * (radius - 0.08), 0.052, 0.040, colour=tone * rng.uniform(0.85, 1.1), up=axis, seed=200 + k, wane=0.002, ends=False)


CART = (-157.22, -6.75)      # its middle; src/city/gaunt/solids.rs has its solid
CART_TURN = np.radians(17)   # its tail towards who comes from the yard


def cart():
    x, z = CART
    marks = {name: batch.mark() for name, batch in b.items()}
    cart_parts(x, z)
    for name, batch in b.items():
        batch.turn(marks[name], CART, CART_TURN)


def cart_parts(x, z):
    t, iron = b["timber"], b["iron"]
    lo, long, wide = 0.82, 1.34, 0.60
    for k, (zz, radius) in enumerate(((z - 0.84, 0.52), (z + 0.80, 0.61))):
        for s in (-1, 1):
            wheel((x + s * 0.70, radius, zz), radius, 0.2 * k + 0.3 * s)
        t.beam((x - 0.68, radius, zz), (x + 0.68, radius, zz), 0.10, 0.11, colour=GREY * 0.7, seed=210 + k)
        t.block((x, (radius + lo) / 2, zz), np.eye(3), (0.50, (lo - radius) / 2, 0.07), 2.4, GREY * 0.75, 0.01, 0.003, 212 + k)
    for s in (-0.42, 0.42):
        t.beam((x + s, lo - 0.02, z - long - 0.05), (x + s, lo - 0.02, z + long + 0.05), 0.08, 0.10, colour=GREY * 0.8, seed=215)
    for i in range(6):
        t.block((x - 0.5 + 0.2 * i, lo + 0.05, z), np.eye(3), (0.098, 0.015, long), 2.4, GREY * rng.uniform(0.7, 0.95), 0.004, 0.002, 220 + i)
    # Two boards to a side, with a gap between them and edges that were never straight.
    for j in range(2):
        y = lo + 0.155 + 0.225 * j
        for s in (-1, 1):
            t.beam((x + s * wide, y + rng.uniform(-0.01, 0.01), z - long), (x + s * wide, y + rng.uniform(-0.01, 0.012), z + long), 0.044, 0.205, colour=GREY * rng.uniform(0.85, 1.15), seed=230 + 2 * j + s, wane=0.007)
            t.beam((x - wide, y + rng.uniform(-0.01, 0.01), z + s * long), (x + wide, y + rng.uniform(-0.01, 0.012), z + s * long), 0.044, 0.205, colour=GREY * rng.uniform(0.9, 1.2), seed=236 + 2 * j + s, wane=0.007)
    for s in (-1, 1):
        for k in (-1, 1):
            t.block((x + s * (wide + 0.045), lo + 0.24, z + k * (long - 0.04)), np.eye(3), (0.032, 0.27, 0.045), 2.4, GREY * 0.95, 0.01, 0.005, int(240 + 5 * k + s))
            t.block((x + k * (wide - 0.10), lo + 0.23, z + s * (long + 0.045)), np.eye(3), (0.045, 0.25, 0.030), 2.4, GREY * 0.95, 0.01, 0.005, int(260 + 5 * k + s))
        t.block((x + s * (wide + 0.040), lo + 0.20, z), np.eye(3), (0.026, 0.22, 0.040), 2.4, GREY * 0.9, 0.01, 0.005, 280 + s)
        for j in (0.155, 0.38):
            for k in (-1, 1):
                iron.block((x + s * (wide + 0.080), lo + j, z + k * (long - 0.04)), np.eye(3), (0.006, 0.013, 0.013), 1, IRON, 0.003)
    # Sacks of salt that have sunk into each other, highest towards the front.
    heap = [(-0.27, 0.10, -0.86, 1.55), (0.27, 0.10, -0.84, 1.60), (-0.27, 0.10, 0.02, 1.60), (0.27, 0.10, 0.04, 1.54), (-0.27, 0.10, 0.82, 1.58), (0.27, 0.10, 0.82, 1.55),
            (-0.14, 0.34, -0.92, 0.50), (0.12, 0.36, -0.52, -0.42), (-0.12, 0.35, -0.10, 0.36), (0.10, 0.33, 0.32, -0.30), (-0.08, 0.31, 0.72, 0.22), (0.20, 0.52, -0.80, 1.20), (-0.14, 0.54, -0.36, 1.75)]
    for i, (dx, dy, dz, a) in enumerate(heap):
        half = (0.46, 0.21, 0.27) if i < 6 else (0.45, 0.17, 0.27)
        sack((x + dx, lo + dy, z + dz), half, a, 270 + i, LINEN * rng.uniform(0.92, 1.12), fine=(17, 15) if i < 6 else (27, 25))
    coil = [np.array([x + 0.30 + (0.17 + 0.014 * np.sin(5 * a)) * np.cos(a), lo + 0.50 + 0.012 * a / 6.28 * 2.2 + 0.014 * np.sin(3.3 * a), z + 1.10 + 0.17 * np.sin(a)]) for a in np.linspace(0, 6.28 * 5, 90)]
    hemp = (0.62, 0.62, 0.70)
    b["cloth"].rope(coil, 0.019, 0.25, hemp, 6)
    b["cloth"].rope([coil[-1], (x + 0.45, lo + 0.53, z + 1.33), (x + 0.47, lo + 0.34, z + 1.40), (x + 0.44, lo + 0.05, z + 1.40)], 0.019, 0.25, hemp, 6)
    r = np.random.default_rng(299)
    for _ in range(70):     # straw over the tail
        at = np.array([x + r.uniform(-0.5, 0.5), lo + r.uniform(0.44, 0.50), z + r.uniform(1.0, 1.36)])
        way = unit(r.normal(0, 1, 3) * (1, 0.45, 1)) * r.uniform(0.06, 0.13)
        b["cloth"].rope([at - way, at + way], 0.0025, 0.25, (0.8, 0.8, 0.8), 3)
    for s in (-1, 1):       # the shafts, down on the setts
        t.beam((x + s * 0.40, lo - 0.06, z - long), (x + s * 0.30, 0.10, z - long - 1.35), 0.07, 0.08, colour=GREY * 0.9, seed=290 + s)


def tub(at, radius, high, seed):
    at = np.asarray(at, float)
    n = 14
    r = np.random.default_rng(seed)
    for k in range(n):
        a = 2 * np.pi * (k + 0.5) / n
        way = np.array([np.cos(a), 0, np.sin(a)])
        side = np.cross(way, UP)
        lean = unit(UP + way * 0.10)
        b["timber"].block(at + way * (radius * 0.95) + UP * high / 2 + way * 0.0, (way, lean, side), (0.018, high / 2 + r.uniform(-0.01, 0.01), radius * np.tan(np.pi / n) * 0.98), 2.4,
                          np.array(OAK) * r.uniform(0.75, 1.1), 0.005, 0.002, seed * 31 + k)
    b["plain"].turned(at + UP * high * 0.62, UP, [(0.0, 0.02), (radius * 0.5, 0.03), (radius * 0.95, 0.0)], 14, 1, (0.58, 0.56, 0.51))
    for y in (0.18, 0.78):
        w = radius * 0.95 + 0.022 + (y - 0.5) * 0.10 * high
        b["iron"].turned(at + UP * (y * high - 0.02), UP, [(w, 0.0), (w + 0.006, 0.0), (w + 0.006, 0.04), (w, 0.04)], 20, 1, np.array(IRON) * 1.2)


GRATE_Z = 10.1


def grate():
    x = float(P.right_x(GRATE_Z))
    z, y0, y1, w = GRATE_Z, 0.78, 1.72, 0.60
    front = x - 0.075
    for zz in (z - w - 0.11, z + w + 0.11):
        b["stone"].block((x - 0.02, (y0 + y1) / 2, zz), np.eye(3), (0.075, (y1 - y0) / 2 + 0.02, 0.11), 14, (0.85, 0.82, 0.76), 0.015, 0.005, int(zz * 10))
    b["stone"].block((x - 0.02, y1 + 0.13, z), np.eye(3), (0.095, 0.12, w + 0.30), 14, (0.9, 0.86, 0.8), 0.02, 0.006, 301)
    b["stone"].block((x - 0.02, y0 - 0.09, z), np.eye(3), (0.115, 0.09, w + 0.27), 14, (0.95, 0.92, 0.86), 0.02, 0.006, 302)
    b["iron"].facet([(x - 0.045, y0, z - w), (x - 0.045, y0, z + w), (x - 0.045, y1, z + w), (x - 0.045, y1, z - w)], (-1, 0, 0), [(0, 0)] * 4, (0.004, 0.004, 0.004))
    for k in range(7):
        zz = z - w + 2 * w * (k + 0.5) / 7
        b["iron"].rope([(front, y0 - 0.01, zz), (front, y1 + 0.01, zz)], 0.013, 1, np.array(IRON) * 1.6, 6)
    for y in (y0 + 0.24, y1 - 0.24):
        b["iron"].block((front - 0.004, y, z), np.eye(3), (0.007, 0.022, w), 1, np.array(IRON) * 1.6, 0.003)


def drift():
    """The salt that has run down the wall lies along its foot."""
    z, s = np.linspace(P.ARCH_Z + 0.05, -4.65, 230), np.linspace(0, 1, 18)
    zz, ss = np.meshgrid(z, s, indexing="ij")
    wide = 0.62 + 0.20 * P.lumps(zz, 0 * zz, 51) + 0.10 * P.lumps(5 * zz, 0 * zz, 57)
    under = np.max([np.exp(-((zz - c) / (0.9 * a))**2) for c, _, a, _, d in P.BELLIES[:5]], 0)
    high = (0.018 + 0.040 * under) * (1 + 0.55 * P.lumps(2 * zz, ss, 52))
    y = high * (1 - ss)**1.9 + 0.016 * P.lumps(6 * zz, 6 * wide * ss, 53) * (0.3 + ss) + 0.009 * P.lumps(17 * zz, 17 * wide * ss, 55) + 0.002 - 0.034 * ss**1.4
    x = P.right_x(zz) - 0.02 - wide * ss
    # White by the wall, trodden and dirty farther out.
    tone = 0.44 - 0.27 * ss + 0.12 * P.lumps(3 * zz, 3 * wide * ss, 54) + 0.08 * P.lumps(11 * zz, 11 * wide * ss, 56)
    warm = np.stack([np.ones_like(ss), 0.97 - 0.05 * ss, 0.90 - 0.14 * ss], -1)
    b["plain"].grid(np.stack([x, y, zz], -1), np.zeros((*zz.shape, 2)), UP, np.clip(tone, 0.12, 0.7)[..., None] * warm)


GATE_Z = -15.45


def gate():
    """Two leaves of thin bars, shut: the eye goes through and nobody else."""
    middle, half, spring = P.ARCH
    iron = b["iron"]
    tone = np.array(IRON) * 1.2
    top = lambda u: spring + np.sqrt(max(half * half - u * u, 0))
    n = 20
    for k in range(1, n):
        u = -half + 2 * half * k / n
        if k == n // 2:
            continue
        iron.rope([(middle + u, 0.06, GATE_Z), (middle + u, top(u) - 0.01, GATE_Z)], 0.0095, 1, tone, 5)
    for s in (-1, 1):
        iron.rope([(middle + s * 0.022, 0.05, GATE_Z), (middle + s * 0.022, top(0.02) - 0.01, GATE_Z)], 0.016, 1, tone, 6)
        iron.rope([(middle + s * (half - 0.03), 0.03, GATE_Z), (middle + s * (half - 0.03), spring + 0.25, GATE_Z)], 0.018, 1, tone, 6)
        for y in (0.13, 0.98, spring):
            iron.block((middle + s * half / 2, y, GATE_Z), np.eye(3), (half / 2 - 0.015, 0.016, 0.012), 1, tone, 0.003)
    a = np.linspace(0, np.pi, 25)
    iron.rope([(middle + (half - 0.02) * np.cos(t), spring + (half - 0.02) * np.sin(t), GATE_Z) for t in a], 0.014, 1, tone, 5)
    # The chain of the toll-house, round a bar on each side, and a lock that hangs in it.
    span, sag = 2 * half / n, 0.075
    path = lambda k: np.array([middle + span * k, 1.20 - sag * (1 - k * k), GATE_Z + 0.030 - 0.012 * k**4])
    fine = np.array([path(k) for k in np.linspace(-1, 1, 400)])
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(fine, axis=0), axis=1))])
    count = round(run[-1] / 0.030)
    at = np.stack([np.interp(np.linspace(0, run[-1], count + 1), run, fine[:, k]) for k in range(3)], 1)
    turn = np.linspace(0, 2 * np.pi, 11)
    for k in range(count):      # each goes through the next, a quarter turn from it
        way = unit(at[k + 1] - at[k])
        flat = np.cross(way, (0, 0, 1.0))
        side = flat if k % 2 else np.array([0, 0, 1.0])
        mid = (at[k] + at[k + 1]) / 2
        iron.rope([mid + way * 0.0225 * np.cos(c) + side * 0.0115 * np.sin(c) for c in turn], 0.0040, 1, tone * 1.4, 4, True)
    for s in (-1, 1):
        iron.rope([(middle + s * span + 0.021 * np.cos(c), 1.20 + 0.006 * np.sin(c), GATE_Z + 0.021 * np.sin(c)) for c in turn], 0.0045, 1, tone * 1.4, 5, True)
    low = path(0)
    iron.rope([low + (x, y, 0.004) for x, y in ((-0.022, -0.075), (-0.022, -0.022), (-0.012, -0.004), (0.012, -0.004), (0.022, -0.022), (0.022, -0.075))], 0.0055, 1, tone * 1.3, 6)
    iron.block(low + (0, -0.115, 0.004), np.eye(3), (0.044, 0.050, 0.017), 1, tone * 1.3, 0.006)
    iron.block(low + (0, -0.122, 0.022), np.eye(3), (0.007, 0.015, 0.003), 1, tone * 0.4, 0.002)


# Their lamps, in lamps.py, burn a hand beside them, or the iron would stand in their light.
LANTERNS = [(-156.12, 2.00, -3.25), (-160.94, 1.74, -6.95), (-157.15, 2.80, 8.2), (-157.35, 2.80, 25.2)]


def things():
    lamp = [np.array(v) for v in LANTERNS]
    # One on a hook in the wall, one roped to the post on the left.
    x, y, z = lamp[0]
    hook = [(P.RIGHT + 0.02, y + 0.46, z), (x + 0.05, y + 0.50, z), (x - 0.01, y + 0.47, z), (x, y + 0.42, z), (x + 0.03, y + 0.44, z)]
    b["iron"].rope(hook, 0.011, 1, SOOT, 6)
    b["iron"].block((P.RIGHT - 0.012, y + 0.44, z), np.eye(3), (0.012, 0.09, 0.03), 1, SOOT, 0.004)
    lantern(lamp[0], 0.60, (x, y + 0.42, z))
    x, y, z = lamp[1]
    lantern(lamp[1], 0.50, (x - 0.09, y + 0.42, z))
    px, pz, half = POSTS[4]
    for k in range(4):
        w = half + 0.012
        ring = [(px + sx * w, y + 0.40 + 0.022 * k + 0.012 * sx * sz, pz + sz * w) for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        b["cloth"].rope(ring + ring[:1], 0.011, 0.25, (0.45, 0.42, 0.44), 5)
    lantern(lamp[2], 0.75, (lamp[2][0], P.BOARDS, lamp[2][2]))
    lantern(lamp[3], 0.75, (lamp[3][0], P.BOARDS, lamp[3][2]))
    for i, (x, z, low, long, wide) in enumerate(((-157.32, -3.00, 2.76, 0.72, 0.14), (-157.30, -4.10, 2.72, 0.76, 0.16), (-157.58, -3.90, 2.88, 0.66, 0.14),
                                                 (-157.62, -5.35, 2.70, 0.78, 0.15), (-157.45, -7.70, 2.66, 0.80, 0.16), (-157.25, 5.6, 2.62, 0.74, 0.17))):
        hanging(x, z, low, long, wide, 320 + i)
    cart()
    # By the post: full sacks, a shovel and a plank against the wall, a tub.
    slumped((-156.38, 0.0, -3.12), 0.42, 0.74, 340, np.array([0.52, 0.585, 0.96]), (-0.30, 0.16))
    slumped((-156.98, 0.0, -3.52), 0.27, 0.48, 341, np.array([0.56, 0.635, 1.04]), (-0.30, -0.24))
    tub((-156.28, 0.0, -2.10), 0.30, 0.46, 5)
    tub((-161.02, 0.0, -7.52), 0.27, 0.42, 6)
    t = b["timber"]
    t.block((-156.22, 0.62, -5.05), (unit((0.24, 1, 0.06)), (0, 0, 1), unit((1, -0.24, 0))), (0.66, 0.085, 0.014), 2.4, np.array(OAK) * 1.05, 0.005, 0.003, 350)
    t.beam((-156.62, 0.12, -5.42), (-156.08, 1.42, -5.28), 0.035, 0.035, colour=np.array(OAK) * 1.3, seed=351, wane=0.002)
    b["iron"].block((-156.66, 0.13, -5.43), (unit((0.38, 1, 0.1)), (0, 0, 1), unit((1, -0.38, 0))), (0.17, 0.11, 0.006), 1, np.array(IRON) * 2.0, 0.003)
    b["cloth"].rope([(left_x(-4.4) + 0.12 + 0.05 * np.sin(a * 2.1), 3.0 + 0.16 * np.cos(a), -4.4 + 0.10 * np.sin(a)) for a in np.linspace(0, 6.28 * 4, 60)], 0.012, 0.25, (0.45, 0.42, 0.44), 5)
    drift()
    grate()
    gate()


def floor():
    def patch(xs, zs, uv):
        xx, zz = xs, np.broadcast_to(zs[:, None], xs.shape)
        y = -0.005 - 0.004 * (1 + P.lumps(xx, zz, 31)) / 2
        b["floor"].grid(np.stack([xx, y, zz], -1), uv(xx, zz), UP)
    z = np.linspace(P.STREET_Z - 0.02, P.BLOCK_Z, 170)
    left = np.where(z < P.ARCH_Z, P.ARCH[0] - P.ARCH[1] - 0.05, np.where(z < -5.45, P.LEFT - 0.05, P.ferrant_x(np.maximum(z, -5.49)) - 0.02))
    right = np.where(z < P.ARCH_Z, P.ARCH[0] + P.ARCH[1] + 0.05, P.right_x(z) + 0.05)
    s = np.linspace(0, 1, 22)
    xs = left[:, None] + (right - left)[:, None] * s
    patch(xs, z, lambda x, z: np.stack([z / 20, (P.RIGHT - x) / 5.6 + 0.01], -1))
    # The arm to the west: it goes on under the arch to the yard.
    x = np.linspace(P.YARD_X - 0.02, P.GAUNT_X, 40)
    north = np.where(x < -158.7, P.ferrant_z(np.minimum(x, -158.776)) - 0.02, 24.4)
    zs = np.stack([north + (P.BACK_Z + 0.05 - north) * k for k in np.linspace(0, 1, 9)], 1)
    xx = np.repeat(x[:, None], 9, 1)
    y = -0.006 - 0.004 * (1 + P.lumps(xx, zs, 31)) / 2
    b["floor"].grid(np.stack([xx, y, zs], -1), np.stack([-xx / 20 + 0.3, (P.BACK_Z - zs) / 5.6 + 0.36], -1), UP)
    x = np.linspace(P.GAUNT_X, -156.65, 5)
    z = np.linspace(P.BLOCK_Z, P.BACK_Z + 0.05, 6)
    xx, zz = np.meshgrid(x, z, indexing="ij")
    b["floor"].grid(np.stack([xx, np.full_like(xx, -0.007), zz], -1), np.stack([zz / 20, (P.RIGHT - xx) / 5.6 + 0.01], -1), UP)


# ---------------------------------------------------------------- Blender

def light(batches, samples):
    """For every corner: how much of an even sky reaches it, bounces and all, 1 in the open. Then
    how bright a white thing there is in cd/m2 from the light of the lanterns that has bounced,
    and from the day that comes in through the arch at noon."""
    scene = bpy.context.scene
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.max_bounces = scene.cycles.diffuse_bounces = 5
    scene.cycles.sample_clamp_indirect = 0      # or Blender cuts off what is brighter than 10
    scene.render.threads_mode, scene.render.threads = "FIXED", 2
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (1, 1, 1, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 1.0
    tones = {"salt": 0.36, "stone": 0.26, "field": 0.2, "floor": 0.20, "timber": 0.10, "slate": 0.1, "cloth": 0.35, "plain": 0.6, "iron": 0.05, "glass": 0.5, "house": 0.35, "ground": 0.25}

    def mesh(name, p, t, tone):
        m = bpy.data.meshes.new(name)
        q = np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
        m.from_pydata(q.tolist(), [], t.tolist())
        o = bpy.data.objects.new(name, m)
        scene.collection.objects.link(o)
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        nodes = mat.node_tree.nodes
        nodes.clear()
        d, out = nodes.new("ShaderNodeBsdfDiffuse"), nodes.new("ShaderNodeOutputMaterial")
        d.inputs[0].default_value = (tone, tone, tone, 1)
        mat.node_tree.links.new(d.outputs[0], out.inputs[0])
        m.materials.append(mat)
        return o

    for name, p, t in surroundings():
        mesh(name, p, t, tones[name.split()[0]])
    objects = {}
    for batch in batches:
        p, n, _, _, t = batch.arrays()
        o = mesh(batch.name, p, t, tones[batch.name])
        o.data.normals_split_custom_set_from_vertices(np.stack([n[:, 0], -n[:, 2], n[:, 1]], 1).tolist())
        o.data.color_attributes.new("sky", "FLOAT_COLOR", "POINT")
        o.data.color_attributes.active_color_index = 0
        objects[batch.name] = o
    bake = scene.render.bake
    bake.use_pass_direct = bake.use_pass_indirect = True
    bake.use_pass_color = False
    bake.target = "VERTEX_COLORS"
    result = {name: [] for name in objects}
    # The lanterns themselves shine in the game. The fill is only ever here.
    both = {"DIRECT", "INDIRECT"}
    for what, parts, lamps, soft in (("sky", both, [], 0), ("glow", {"INDIRECT"}, [v[:2] for v in LAMPS], 0.06), ("fill", both, FILL, 0.6), ("day", both, DAYLIGHT, 0), ("sky in the day", both, DAY_FILL, 0.6)):
        if what != "sky":
            world.node_tree.nodes["Background"].inputs[1].default_value = 0.0
        for old in [o for o in scene.objects if o.type == "LIGHT"]:
            bpy.data.objects.remove(old)
        for (x, y, z), lumens in lamps:
            lamp = bpy.data.lights.new("lamp", "AREA" if what == "day" else "POINT")
            lamp.energy = lumens
            o = bpy.data.objects.new("lamp", lamp)
            o.location = (x, -z, y)
            if what == "day":       # as large as the arch, facing in and a little down
                lamp.shape, lamp.size, lamp.size_y = "RECTANGLE", 2.5, 2.6
                o.rotation_euler = (np.radians(-82), 0, 0)
            else:
                lamp.shadow_soft_size = soft
            scene.collection.objects.link(o)
        for name, o in objects.items():
            bpy.ops.object.select_all(action="DESELECT")
            o.select_set(True)
            bpy.context.view_layer.objects.active = o
            bpy.ops.object.bake(type="DIFFUSE", pass_filter=parts, target="VERTEX_COLORS")
            data = np.empty(len(o.data.vertices) * 4, np.float32)
            o.data.color_attributes["sky"].data.foreach_get("color", data)
            value = data.reshape(-1, 4)[:, :3].mean(1)
            # The eye gets used to the dark in there, and the game's camera does not.
            # Right by the arch it is brighter than a picture can show.
            most = 50000 if what == "day" else 6000
            result[name].append(np.clip(value, 0, 1)**0.7 if what == "sky" else value * most / (most + value) if what == "day" else np.clip(value, 0, most))
            print(what, name, len(value), "mean", round(float(value.mean()), 3), "most", round(float(value.max()), 2), flush=True)
    baked = {name: np.stack([sky, glow + fill, day + more], 1) for name, (sky, glow, fill, day, more) in result.items()}
    for batch in batches:
        if batch.name != "floor":
            p, n, *_ = batch.arrays()
            baked[batch.name] = under_the_floor(p, n, baked[batch.name])
    return baked | {
        # It goes on in the wall of the house, which has all of the sky.
        "field": np.tile([1.0, 0.0, 0.0], (len(result["field"][0]), 1))}


def under_the_floor(p, n, lit):
    """What goes down under the floor has the light of the wall just above it. The baker saw the sky
    from below there, and where the floor of the city that climbs lies a little lower, the foot of
    the wall shone."""
    low = np.nonzero(p[:, 1] < 0.02)[0]
    high = np.nonzero((p[:, 1] >= 0.02) & (p[:, 1] < 0.8))[0]
    if not len(high):
        return lit
    lit = lit.copy()
    for part in np.array_split(low, len(low) // 400 + 1):
        away = np.linalg.norm(p[part][:, None, [0, 2]] - p[high][None, :, [0, 2]], axis=2) + 0.5 * p[high][None, :, 1]
        away = away + 9.0 * (n[part] @ n[high].T < 0.5)
        near = away.argmin(1)
        # A thing that ends at the floor has nothing over it.
        found = away[np.arange(len(part)), near] < 0.7
        lit[part[found]] = lit[high[near[found]]]
    return lit


def surroundings():
    """The two houses less the room, and the ground, to shut the sky out."""
    def prism(ring, y0, y1):
        ring = np.asarray(ring, float)
        n = len(ring)
        p = np.concatenate([np.insert(ring, 1, y, 1) for y in (y0, y1)])
        t = [(i, (i + 1) % n, n + (i + 1) % n) for i in range(n)] + [(i, n + (i + 1) % n, n + i) for i in range(n)]
        t += [(n, n + i, n + i + 1) for i in range(1, n - 1)] + [(0, i + 1, i) for i in range(1, n - 1)]
        return p, np.array(t)
    ferrant = [(-178.824, -4.236), (-160.868, -5.491), (-158.776, 24.436), (-176.732, 25.691)]
    yield ("house ferrant", *prism(ferrant, -1, 11.5))
    box = lambda x0, x1, z0, z1, y0, y1: prism([(x0, z0), (x1, z0), (x1, z1), (x0, z1)], y0, y1)
    yield ("house over", *box(-157.8, -121.8, -15.9, 32.1, 3.905, 13.1))
    yield ("house wing", *box(-166.8, -157.8, -15.9, -5.9, 3.905, 13.1))
    yield ("house block", *box(-166.8, -157.8, 26.1, 32.1, 3.905, 13.1))
    yield ("house behind", *box(-155.0, -121.8, -15.9, 32.1, -1, 3.9))
    yield ("house left", *box(-166.8, -162.2, -15.9, -5.9, -1, 3.9))
    yield ("house south", *box(-166.8, -155.0, 28.0, 32.1, -1, 3.9))
    yield ("house across", *prism([(-176.827, -31.937), (-167.495, -35.27), (-163.34, -23.636), (-172.672, -20.303)], -1, 13))
    yield ("house next", *prism([(-158.2, -38.2), (-149.8, -41.2), (-145.7, -30.0), (-154.3, -27.0)], -1, 11))
    yield ("ground", np.array([(-300.0, -0.04, -150), (-20, -0.04, -150), (-20, -0.04, 150), (-300, -0.04, 150)]), np.array([(0, 2, 1), (0, 3, 2)]))


def tangents(p, n, uv, t):
    """Along the picture to the right at every corner, and which way is up in it."""
    q, w = p[t], uv[t]
    e1, e2, d1, d2 = q[:, 1] - q[:, 0], q[:, 2] - q[:, 0], w[:, 1] - w[:, 0], w[:, 2] - w[:, 0]
    det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]
    ok = np.abs(det) > 1e-14
    k = np.where(ok, 1 / np.where(ok, det, 1), 0)[:, None]
    along, down = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * k, (e2 * d1[:, :1] - e1 * d2[:, :1]) * k
    ta, do = np.zeros_like(p), np.zeros_like(p)
    for i in range(3):
        np.add.at(ta, t[:, i], along)
        np.add.at(do, t[:, i], down)
    ta = ta - n * (ta * n).sum(1, keepdims=True)
    bad = np.linalg.norm(ta, axis=1) < 1e-9
    ta[bad] = np.cross(n[bad], (0.31, 0.52, 0.80))
    ta = unit(ta)
    up = np.where((np.cross(n, ta) * -do).sum(1) >= 0, 1.0, -1.0)
    return np.concatenate([ta, up[:, None]], 1)


def write(batches, lit):
    """GAUNT, the number of batches, then for each its name in 8 bytes, how many corners and
    triangles, the corners as f32 (place 3, normal 3, tangent 4, picture 2, colour 3, sky, glow,
    day) and the triangles as u32."""
    data = b"GAUNT\x03\0\0" + pack("<I", len(batches))
    for batch in batches:
        p, n, uv, c, t = batch.arrays()
        rows = np.concatenate([p, n, tangents(p, n, uv, t), uv, c, lit[batch.name]], 1).astype("<f4")
        data += batch.name.encode().ljust(8, b"\0") + pack("<II", len(p), len(t)) + rows.tobytes() + t.astype("<u4").tobytes()
        print("batch", batch.name, "corners", len(p), "triangles", len(t), flush=True)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(data)
    print("wrote", OUT, len(data), "bytes")


if __name__ == "__main__":
    q = argparse.ArgumentParser(description=__doc__)
    q.add_argument("--samples", type=int, default=128)
    options = q.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    walls()
    timber()
    things()
    floor()
    done = [batch for batch in b.values() if batch.count]
    write(done, light(done, options.samples))
