"""The foot of the city wall in the south, the west and the north-west corner, by those who live and work there. Whose each place is, and what
of it is read in the lore and what is guessed, stands in features/implemented/vertikalitet/M15B_murens_fot_soder.md. The parts are those of `wallfoot.py`.

`u` runs along the wall from the corner of the plan that the side begins at, and `d` from the inner face of the wall into the city.
"""
from math import cos, pi, radians, sin

import numpy as np

import far
import wares
from approach import MADDER, WOAD
from kit import UP, Mason, Side, noise, soiled, spread, stains, unit, vec
from wallfoot import (
    BARK, CUT, GREY, ROOFS, SPLIT, STONE, WALK, buttress, casks, cordwood, crown, faggots, fence, filled, hay, leaning, line, lumber,
    plain_roof, shed, stair, weeds,
)
from wallfoot import place as told_by


# What `wall_stone.ktx2`, which the game has for field stones, is to the picture that these tones were chosen for, on average.
RUBBLE_IS = vec(1.037, 0.995, 0.909)


def its_own_stone(k, h):
    """The game gives every field stone the tone of the house that a yard is told of (`Look::stone`), which stands across the lane here and has
    nothing to do with it. This takes that away again, and what the picture adds."""
    import importlib.util
    import json
    from pathlib import Path

    root = Path(__file__).resolve().parents[2]
    found = importlib.util.spec_from_file_location("gator_look", root / "scripts/gator/gator.py")
    gator = importlib.util.module_from_spec(found)
    found.loader.exec_module(gator)
    house = next(b for b in json.loads((root / "lore/places/ombreval_buildings.json").read_text())["buildings"] if b["id"] == h.id)
    # As they are on average, which is what the previews had.
    tone = vec(3.35, 3.35, 3.25) / (3.5 * np.array(gator.look(house)["stone"]) * RUBBLE_IS)
    batch = k.batches["stone"]
    # The file holds no more than four.
    batch.c = [(*np.minimum(np.asarray(c[:3], float) * tone, 3.98), *c[3:]) for c in batch.c]


def place(name, edge):
    """`wallfoot.place`, with field stones that look as they are painted here."""
    def told(make):
        def whole(k, foot, r):
            make(k, foot, r)
            its_own_stone(k, foot.h)
        told_by(name, edge)(whole)
        return make
    return told


RUST, OAKEN = vec(1.9, 1.25, 0.85), GREY * 1.15
# The old walls are of a paler stone than the houses, and were limed on their inner side.
RUBBLE, LIME = STONE * vec(1.75, 1.72, 1.70), STONE * vec(2.30, 2.40, 2.50)
RED, WHITE, BLUE = vec(2.6, 0.62, 0.38), vec(4.0, 3.9, 3.6), vec(0.75, 1.15, 1.9)
SACKING = vec(0.43, 0.30, 0.185)


# What several places have.


def cross(s, u, way=1):
    """The upright plane through a place across another one. Along it one goes out from the wall, and it looks along `u`, or back."""
    return Side(s.at(u, 0, 0), s.out, s.along * way)


def box(k, foot, s, u, y, d, tone, m=None, skip=""):
    """A box in a plane, near and far."""
    k.plain(m or k.oak, s.frame(), u, y, d, tone, skip=skip, spread=0.0 if foot.afar else 0.1)


def cuts(foot, u, holes=(), step=0.62):
    """Where the pieces of a wall begin and end, so that its head goes with its faces. From far away they are longer."""
    least = step if not foot.afar else 9.0 if u[1] - u[0] > 9 else 2.3
    return sorted({*(round(float(e), 4) for e in spread(*u, least)), *(e for h in holes for e in h[:2])})


def masonry(k, foot, s, u, top, tone, d=0.0, holes=(), seed=5, step=0.62):
    """One face of an old wall, from the ground up to `top(u)`, with square holes (u0, u1, y0, y1) in it. Their heights are over the floor."""
    us = cuts(foot, u, holes, step)
    low = lambda a: foot.under_side(s, a, d) - 0.35
    rows = sorted({*(e for h in holes for e in h[2:4]), *(() if foot.afar else np.arange(0.35, 6.4, step))})
    m, base = k.stone, np.asarray(tone, float)
    for a, b in zip(us, us[1:]):
        if b - a < 1e-3:
            continue
        ends = (low(a), low(b)), (top(a), top(b))
        inner = [y for y in rows if max(ends[0]) + 0.12 < y < min(ends[1]) - 0.12]
        levels = [ends[0], *((y, y) for y in inner), ends[1]]
        for p, q in zip(levels, levels[1:]):
            mid = (sum(p) + sum(q)) / 4
            if any(h[0] < (a + b) / 2 < h[1] and h[2] < mid < h[3] for h in holes):
                continue
            c = [(a, p[0]), (b, p[1]), (b, q[1]), (a, q[0])]
            at = np.array([s.at(x, y, d) for x, y in c])
            m.brush, m.shift = base * (vec(0.76, 0.74, 0.70) if foot.afar else 1.0), np.zeros(2)
            shade = None if foot.afar else list(soiled(stains(at, max(ends[1]), None, seed)))
            m.face(list(at), s.out, [(x, -y) for x, y in c], tones=shade, probes=far.probes(list(at), s.out) if foot.afar else None)


def old_wall(k, foot, s, u, thick, top, r, holes=(), inner=LIME, outer=RUBBLE, seed=5, stop=2.9):
    """A wall of field stones that has lost what stood on it: both its faces, what one sees in its holes, and its broken head. It goes back
    from the plane. What stops a body leaves the holes that reach the ground free, if `stop` says how high it is."""
    back = Side(s.o - s.out * thick, s.along, -s.out)
    masonry(k, foot, s, u, top, outer, holes=holes, seed=seed)
    masonry(k, foot, back, u, top, inner, holes=holes, seed=seed + 1)
    us = cuts(foot, u, holes)
    for a, b in zip(us, us[1:]):
        # Where it is broken nobody has limed it.
        k.stone.brush, k.stone.shift = RUBBLE * 0.92, np.zeros(2)
        k.stone.quad(s.at(a, top(a), 0), s.at(b, top(b), 0), s.at(b, top(b), -thick), s.at(a, top(a), -thick), normal=UP)
    for e, way in ((u[0], -1), (u[1], 1)):
        t = Side(s.at(e, 0, 0), -s.out, s.along * way)
        masonry(k, foot, t, (0.0, thick), lambda _, e=e: top(e), outer, seed=seed + 2)
    for u0, u1, y0, y1 in holes:
        for e, way in ((u0, 1), (u1, -1)):
            k.stone.brush, k.stone.shift = inner * 0.80, np.zeros(2)
            k.stone.quad(s.at(e, y0, 0), s.at(e, y0, -thick), s.at(e, y1, -thick), s.at(e, y1, 0), normal=s.along * way)
        k.stone.brush = inner * 0.55
        k.stone.quad(s.at(u0, y1, 0), s.at(u1, y1, 0), s.at(u1, y1, -thick), s.at(u0, y1, -thick), normal=-UP)
    if stop:
        at = u[0]
        # With the cut stones that stand out of it a little, and into the openings.
        for h in sorted(h for h in holes if h[3] - h[2] > 2.0):
            foot.stops(k, s, (at - 0.04, h[0] + 0.03), (-thick - 0.04, 0.07), stop)
            at = h[1]
        foot.stops(k, s, (at - 0.04, u[1] + 0.04), (-thick - 0.04, 0.07), stop)
    if foot.afar:
        return
    # Loose stones on the head of it, and grass where nobody has swept for twenty years.
    a = u[0] + 0.1
    while a < u[1] - 0.2:
        w, h, e = r.uniform(0.22, 0.50), r.uniform(0.08, 0.26), r.uniform(0.0, 0.12)
        if r.random() < 0.72:
            f = s.frame(a + w / 2, top(a + w / 2) - 0.05, -thick / 2).on(turn=r.uniform(-14, 14), roll=r.uniform(-5, 5))
            k.plain(k.stone, f, (-w / 2, w / 2), (0, h + 0.05), (-thick / 2 + e, thick / 2 - r.uniform(0.0, 0.14)), RUBBLE * r.uniform(0.72, 1.12), skip="d")
        a += w * r.uniform(0.9, 1.5)
    for _ in range(int((u[1] - u[0]) * 1.6)):
        a = r.uniform(*u)
        blades(k, s.at(a, top(a) - 0.02, -r.uniform(0.1, thick - 0.1)), r.uniform(0.14, 0.34), r)


def blades(k, p, tall, r, tone=vec(0.098, 0.102, 0.042) / vec(0.098, 0.070, 0.048), n=5):
    """A tuft of dry grass."""
    for i in range(n):
        t = 2 * pi * i / n + r.uniform(-0.5, 0.5)
        way = unit(vec(cos(t) * 0.45, 1.0, sin(t) * 0.45)) * tall * r.uniform(0.6, 1.1)
        side = vec(-sin(t), 0, cos(t)) * 0.012
        k.tint(k.oak, tone * r.uniform(0.7, 1.3), 0.06)
        for turn in (1, -1):
            k.oak.face([p - side, p + side, p + way], vec(cos(t), 0.2, sin(t)) * turn, [(0, 0), (0.02, 0), (0.01, -0.2)])


def dressed(k, foot, s, u0, u1, y0, y1, thick, tone=CUT, lintel=0.30):
    """Cut stones round a doorway, through the wall."""
    f = s.frame()
    if foot.afar:
        for a, b in ((u0 - 0.26, u0), (u1, u1 + 0.26)):
            k.plain(k.cut, f, (a, b), (y0, y1), (0.0, 0.03), tone, skip="lrdb", spread=0)
        k.plain(k.cut, f, (u0 - 0.34, u1 + 0.34), (y1, y1 + lintel), (0.0, 0.03), tone, skip="lrdb", spread=0)
        return
    for way, e in ((-1, u0), (1, u1)):
        y, i = y0, 0
        while y < y1 - 0.02:
            h = min(k.r.uniform(0.27, 0.41), y1 - y)
            h = y1 - y if y1 - y - h < 0.12 else h
            w = 0.36 if i % 2 else 0.23
            k.block(f, tuple(sorted((e - way * 0.012, e + way * w))), (y + 0.004, y + h - 0.004), (-thick - 0.02, 0.035), tone * k.r.uniform(0.85, 1.08), 0.016)
            y, i = y + h, i + 1
    k.block(f, (u0 - 0.36, u1 + 0.36), (y1, y1 + lintel), (-thick - 0.02, 0.045), tone * 0.95, 0.022)


def bars(k, foot, s, u, y, every=0.17, size=0.019, bands=(0.12, 0.42, 0.72, 0.95), tone=RUST, tips=0.0):
    """Iron bars that stand in an opening, and the flat ones that hold them."""
    n = max(2, round((u[1] - u[0]) / every))
    for i in range(1, n):
        if foot.afar and i % 2:
            continue
        a = u[0] + (u[1] - u[0]) * i / n
        k.pole(s.at(a, y[0], 0), s.at(a, y[1] + tips, 0), size * (1.5 if foot.afar else 1.0), tone, k.iron, n=3 if foot.afar else 5, thin=1.0, ends=False)
    for t in bands:
        a = y[0] + (y[1] - y[0]) * t
        if foot.afar:
            for way in (1, -1):
                far.flat(k.iron, Side(s.o, s.along, s.out * way), u, (a - 0.03, a + 0.03), 0.03, tone * 0.9)
        else:
            k.plain(k.iron, s.frame(0, a, 0), u, (-0.03, 0.03), (-0.030, 0.030), tone * 0.9)
    if foot.afar:
        # As the near form does: iron is drawn with what is dark and plain.
        far.fold(k, ("iron",))


def chain(k, points, tone=RUST * 0.85, link=0.105, thick=0.0095):
    """A chain from point to point, link by link, every other one on edge."""
    run, at = [], 0.0
    for a, b in zip(points, points[1:]):
        a, b = np.asarray(a, float), np.asarray(b, float)
        run.append((a, b, at, at + float(np.linalg.norm(b - a))))
        at = run[-1][3]
    for i in range(int(at / (link * 0.74))):
        c = (i + 0.5) * link * 0.74
        a, b, t0, t1 = next(e for e in run if e[2] <= c <= e[3] + 1e-6)
        p, way = a + (b - a) * (c - t0) / max(t1 - t0, 1e-6), unit(b - a)
        x = unit(np.cross(way, UP) if abs(way[1]) < 0.9 else vec(1, 0, 0))
        x = x if i % 2 else unit(np.cross(way, x))
        ring = [p + way * (link / 2) * cos(e) + x * (link * 0.30) * sin(e) for e in np.linspace(0, 2 * pi, 7)]
        for q, w in zip(ring, ring[1:]):
            k.pole(q, w, thick, tone, k.iron, n=3, thin=1.0, ends=False)


def lock(k, p, s, size=0.15):
    """A box lock with its bow."""
    f = s.frame()
    f.o = np.asarray(p, float)
    k.plain(k.iron, f, (-size / 2, size / 2), (-size * 1.25, 0), (-0.035, 0.035), RUST * 0.75)
    ring = [f.at(size * 0.34 * cos(t), size * 0.55 * sin(t), 0) for t in np.linspace(0, pi, 6)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.012, RUST * 0.8, k.iron, n=4, thin=1.0, ends=False)
    k.plain(k.dark, f, (-0.012, 0.012), (-size * 0.85, -size * 0.55), (0.035, 0.037), vec(0.1, 0.08, 0.07), skip="b")


def tag(k, foot, p, out, r, size=0.17):
    """What the toll ties to a thing that it keeps: a slip of parchment on a string, with a blob of red wax."""
    if foot.afar:
        return
    p, out = np.asarray(p, float), unit(np.asarray(out, float) * vec(1, 0, 1))
    side, down = np.cross(UP, out), 0.10
    k.rope([p, p + out * 0.03 - UP * down], 0.004, vec(0.62, 0.5, 0.36), n=3)
    a = p + out * 0.03 - UP * down
    turn = r.uniform(-0.25, 0.25)
    x, y = unit(side + UP * turn) * size * 0.72, unit(-UP + side * turn) * size * 1.35
    ring = [a - x / 2 * 0.5, a + x / 2 * 0.5, a + x / 2 + y * 0.14, a + x / 2 + y, a - x / 2 + y, a - x / 2 + y * 0.14]
    k.cloth.brush, k.cloth.shift = vec(1.05, 0.93, 0.68), np.zeros(2)
    k.cloth.face(ring, out, [((q - a) @ side, -((q - a) @ UP)) for q in ring])
    c = a + y * 0.80 + out * 0.004
    k.tint(k.oak, RED * 1.1, 0.02)
    k.oak.face([c + x * 0.24 * cos(t) + unit(y) * size * 0.17 * sin(t) for t in np.linspace(0, 2 * pi, 8)[:-1]], out, [(0.01 * cos(t), 0.01 * sin(t)) for t in np.linspace(0, 2 * pi, 8)[:-1]])


def cart(k, foot, f, r, big=0.70, wide=0.78, long=2.7, tone=OAKEN * 1.05, shafts=2.3, tilt=-9.0):
    """A cart with two wheels, its bed from behind to before along X. Without a horse it lies on its shafts, or on its tail."""
    g = f.on(0, big, 0, roll=tilt)
    if foot.afar:
        k.plain(k.oak, g, (-long / 2, long / 2), (0.12, 0.50), (-wide * 0.72, wide * 0.72), tone * 1.2, spread=0)
        for z in (-wide, wide):
            # A whole disc, as dark as a wheel is with what one sees between its spokes.
            k.pole(f.at(0, big, z - 0.05), f.at(0, big, z + 0.05), big, tone * 0.55, n=8, thin=1.0)
        return g
    for z in (-wide, wide):
        wares.wheel(k, f.on(0, big, z), big, tone, 16, 10)
    k.beam(f.at(0, big, -wide - 0.16), f.at(0, big, wide + 0.16), 0.12, 0.12, tone * 0.8, chip=0)
    half = wide * 0.74
    for z in (-half * 0.8, half * 0.8):
        k.beam(g.at(-long / 2, 0.10, z), g.at(long / 2 + shafts, 0.10 - 0.05 * shafts, z * 0.72), 0.085, 0.11, tone, chip=0.01, cut=1.6)
    for i in range(6):
        z = -half + 2 * half * (i + 0.5) / 6
        k.beam(g.at(-long / 2, 0.18, z), g.at(long / 2, 0.18, z), 2 * half / 6 - 0.012, 0.04, tone * 1.15, chip=0, spread=0.2)
    for z in (-1, 1):
        for x in np.linspace(-long / 2 + 0.08, long / 2 - 0.08, 6):
            k.beam(g.at(x, 0.16, z * half), g.at(x, 0.80, z * half * 1.16), 0.05, 0.05, tone, chip=0)
        for y in (0.42, 0.62, 0.81):
            k.beam(g.at(-long / 2 - 0.05, y, z * half * (1 + 0.2 * (y - 0.16))), g.at(long / 2 + 0.05, y, z * half * (1 + 0.2 * (y - 0.16))), 0.035, 0.085, tone * 1.1, chip=0)
    return g


def bale(k, foot, f, size, r, tone=1.0, cords=2):
    """Goods sewn in sacking, with cords round them."""
    w, h, d = size
    if foot.afar:
        k.plain(k.sack, f, (-w / 2, w / 2), (0, h), (-d / 2, d / 2), SACKING * 0.8 * tone, spread=0)
        return
    wares.sack(k, f, size, SACKING * 0.85 * tone * r.uniform(0.85, 1.1), r)
    for i in range(cords):
        x = w * ((i + 0.5) / cords - 0.5) * 0.86
        # They lie on it: this is the outline that `wares.sack` gives it.
        half = [(h * (0.5 - 0.5 * cos(pi * t)) + 0.006, d / 2 * sin(pi * t) ** 0.36 * 1.015 + 0.004) for t in (0.10, 0.30, 0.55, 0.78, 0.92)]
        k.rope([f.at(x, y, z) for y, z in half] + [f.at(x, y, -z) for y, z in half[::-1]], 0.012, vec(0.34, 0.25, 0.16), n=3)


def tun(k, foot, f, r, wide=0.40, high=1.02, tone=1.0, plain=False):
    if foot.afar:
        return k.plain(k.oak, f, (-wide * 0.9, wide * 0.9), (0.0, high), (-wide * 0.9, wide * 0.9), GREY * 1.2 * tone, skip="d", spread=0)
    if not plain:
        return k.barrel(f, wide, high, GREY * r.uniform(1.15, 1.5) * tone, n=12, solid=False)
    # One of many: its staves, its head, and three hoops of which one sees the outside.
    g = f.on(turn=r.uniform(0, 40))
    k.tint(k.oak, GREY * r.uniform(1.15, 1.5) * tone, 0.08)
    k.lathe(k.oak, g, [(wide * 0.93, 0.0), (wide * 1.02, high * 0.5), (wide * 0.93, high), (wide * 0.84, high), (wide * 0.82, high * 0.94), (0.0, high * 0.94)], 9)
    for y, a in ((0.15, 0.965), (0.38, 1.01), (0.84, 0.965)):
        k.tint(k.iron, (1.6, 1.3, 1.1), 0.1)
        k.lathe(k.iron, g, [(wide * a + 0.006, high * y - 0.025), (wide * a + 0.012, high * y + 0.025)], 9)


# 1. "The old shell still stands by the water."


HOUSE, DEEP, WALLS, HIGH = (39.3, 54.5), 7.8, 0.70, 3.05
# The last wall leaves the strokes on the city wall, that somebody counted days with, in the cell with the bed.
ROOMS = (39.3, 44.55, 48.05, 54.5)
DOORS = ((46.3, 47.5), (51.2, 52.4))
GRILLE = (40.35, 43.65, 2.62)


def ragged(seed, high, more=0.0, reach=1.3, dip=()):
    """The head of a broken wall: how high it is at a place. Towards the city wall, where it was tied in, more of it stands."""
    def top(a):
        n = float(noise([(a * 0.62, 0.0, 1.0)], seed)[0]) * 0.34 + float(noise([(a * 1.9, 3.0, 1.0)], seed + 1)[0]) * 0.16
        steps = round(more * np.exp(-((a / reach) ** 2)) / 0.38) * 0.38
        low = sum(deep * np.exp(-(((a - at) / wide) ** 2)) for at, wide, deep in dip)
        return high + n + steps - low
    return top


def stone_house(k, foot, r):
    """The first Stone House. The hail condemned it, its upper floor was taken down, and custody moved across the city. What the toll holds sits in its cells now."""
    s = foot.side()
    g = max(foot.under_side(s, a, d) for a in HOUSE for d in (0.3, DEEP))
    door = [(a, b, g - 0.6, g + 2.12) for a, b in DOORS]
    front = Side(s.at(0, 0, DEEP), s.along, s.out)
    # Before, with two doors, and the opening that they broke for carts. The corner away from the gate has fallen.
    old_wall(k, foot, front, HOUSE, WALLS, lambda a: g + ragged(31, HIGH + 0.18, dip=((54.6, 1.5, 1.25), (49.0, 0.7, 0.35)))(a), r, [(*GRILLE[:2], g - 0.6, g + GRILLE[2]), *door])
    # The gable that looks at the gate, with the small window of a cell in it.
    gable = cross(s, HOUSE[0], -1)
    old_wall(k, foot, gable, (0.35, DEEP - WALLS), WALLS, lambda a: g + ragged(35, HIGH + 0.20, 2.65, 1.5)(a), r, [(3.9, 4.5, g + 1.55, g + 2.15)])
    bars(k, foot, gable.moved(-0.12), (3.9, 4.5), (g + 1.55, g + 2.15), 0.15, bands=(0.5,))
    old_wall(k, foot, cross(s, HOUSE[1], 1), (0.35, DEEP - WALLS), WALLS, lambda a: g + ragged(39, HIGH - 0.25, 1.55, 1.2, ((7.2, 1.6, 0.9),))(a), r)
    for i, a in enumerate(ROOMS[1:3]):
        old_wall(k, foot, cross(s, a + 0.25, 1), (0.35, DEEP - WALLS), 0.50, lambda b, i=i: g + ragged(43 + 3 * i, HIGH - 0.40, 1.2, 1.0, ((4.5 + i, 1.4, 0.55),))(b), r, outer=LIME)
    for a, b in DOORS:
        dressed(k, foot, front, a, b, g - 0.1, g + 2.12, WALLS)
        bars(k, foot, front.moved(-0.30), (a, b), (g + 0.05, g + 2.10), 0.15, bands=(0.03, 0.5, 0.97))
        foot.stops(k, front, (a - 0.05, b + 0.05), (-WALLS - 0.04, 0.07), 2.9)
        if not foot.afar:
            lock(k, front.at(b - 0.17, g + 1.18, -0.25), front, 0.13)
    if not foot.afar:
        Mason(k).quoins(front, HOUSE[0], (g - 0.1, g + HIGH + 0.1), 1, CUT * 0.95)
    # A beam over the opening, and the bars. They are as thick as a thumb.
    for d in (-0.17, -0.53):
        k.beam(front.at(GRILLE[0] - 0.40, g + GRILLE[2] + 0.13, d), front.at(GRILLE[1] + 0.42, g + GRILLE[2] + 0.13, d), 0.33, 0.29, OAKEN * 0.85, chip=0 if foot.afar else 0.03, cut=0 if foot.afar else 1.8)
    cage = front.moved(-0.26)
    bars(k, foot, cage, GRILLE[:2], (g - 0.05, g + GRILLE[2]), 0.236, 0.022, (0.06, 0.36, 0.68, 0.95))
    foot.stops(k, cage, (GRILLE[0] - 0.05, GRILLE[1] + 0.05), (-0.50, 0.33), 2.9)
    # Of the floor above there are a few joists left, in the holes that they had in the city wall.
    for x, end in ((-5.08, DEEP - 0.1), (-4.22, 3.3), (-1.64, DEEP - 0.1), (-0.78, DEEP - 0.1), (1.80, 2.2), (4.38, DEEP - 0.1), (5.24, 4.1)):
        a = 47.0 + x
        whole = end > DEEP - 1
        # The city wall has its holes for them three metres and five centimetres over its own line, which goes with the ground.
        hole = crown(foot, a) - WALK + HIGH
        k.beam(s.at(a, hole, -0.05), s.at(a, (g + HIGH - 0.05) if whole else hole - 0.20, end), 0.20, 0.23, OAKEN * (0.80 if whole else 0.62), chip=0 if foot.afar else 0.025, cut=0 if foot.afar else 2.3, ends=not foot.afar)
    held(k, foot, s, g, cage, r)
    if not foot.afar:
        weeds(k, foot, (39.0, 54.8), (DEEP + 0.03, DEEP + 0.45), 46, r)


def held(k, foot, s, g, cage, r):
    """What is held. A cart is chained by its wheel to the bars."""
    # It has been tipped back on its tail, with the shafts in the air. It has high wheels and pale wood, for behind the bars it is in the shade.
    big, lean = 0.95, 43.0
    a, d = 41.85, DEEP - 0.26 - 0.20 - 0.80
    f = s.frame(a, foot.under_side(s, a, d), d)
    c = cart(k, foot, f, r, big, long=2.9, tone=OAKEN * vec(1.62, 1.56, 1.46), tilt=lean, shafts=1.5)
    foot.stops(k, s, (a - 1.75, a + 2.85), (d - 1.10, d + 0.95), 2.75)
    for x, y, size in ((-0.78, 0.20, (1.02, 0.66, 1.00)), (0.34, 0.20, (1.05, 0.62, 1.00))):
        bale(k, foot, c.on(x, y, 0), size, r, 0.95)
    if not foot.afar:
        for x in (-0.95, 0.12):
            k.rope([c.at(x, 0.30, 0.62), c.at(x + 0.05, 0.86, 0.46), c.at(x + 0.12, 0.90, -0.40), c.at(x, 0.30, -0.62)], 0.014, vec(0.62, 0.47, 0.30), n=4)
        w = lambda x, y, e=0.0: cage.at(a + x, g + y, e)
        # From the rim, round three bars, and back through the spokes.
        chain(k, [w(0.60, 1.52, -0.24), w(0.53, 1.50, -0.05), w(0.54, 1.49, 0.06), w(1.17, 1.42, 0.06), w(1.21, 1.41, -0.05), w(0.95, 1.25, -0.30), w(0.49, 1.29, -0.34), w(0.60, 1.52, -0.24)])
        chain(k, [w(0.86, 1.455, 0.065), w(0.87, 1.22, 0.075)])
        lock(k, w(0.87, 1.22, 0.08), cage, 0.21)
        tag(k, foot, w(-0.557, 1.66, 0.05), cage.out, r, 0.26)
    # Three tuns with no mark on them, and a bed. Somebody had not paid for that either.
    for a, d in ((46.0, 1.3), (47.0, 1.05), (46.55, 2.15)):
        h = s.frame(a, foot.under_side(s, a, d), d)
        tun(k, foot, h, r)
        tag(k, foot, h.at(0.0, 0.86, 0.42), s.out, r)
    foot.stops(k, s, (45.5, 47.5), (0.6, 2.6), 1.2)
    b = s.frame(51.6, foot.under_side(s, 51.6, 2.6), 2.6)
    wood = OAKEN * vec(0.80, 0.66, 0.56)
    for z, high in ((-1.05, 1.35), (1.05, 0.85)):
        for x in (-0.62, 0.62) if not foot.afar else ():
            box_ = (x - 0.05, x + 0.05)
            k.plain(k.oak, b, box_, (0, high), (z - 0.05, z + 0.05), wood)
        k.plain(k.oak, b, (-0.6, 0.6), (0.0 if foot.afar else 0.34, high - 0.12), (z - 0.022, z + 0.022), wood * 1.1)
    for x in (-0.62, 0.62) if not foot.afar else ():
        k.plain(k.oak, b, (x - 0.03, x + 0.03), (0.32, 0.50), (-1.05, 1.05), wood)
    if foot.afar:
        k.plain(k.sack, b, (-0.58, 0.58), (0.40, 0.66), (-1.0, 1.0), SACKING * 1.1, spread=0)
    else:
        wares.sack(k, b.on(0, 0.38, 0.05), (1.22, 0.30, 1.96), SACKING * 1.35, r)
        tag(k, foot, b.at(0.30, 0.86, 1.09), s.out, r, 0.22)
    foot.stops(k, s, (50.9, 52.3), (1.5, 3.75), 1.4)


def pound(k, foot, r):
    """The yard before the cells, for what they had no room for."""
    s = foot.side()
    fence(k, foot, [(39.45, DEEP + 0.05), (39.45, 13.8), (54.35, 13.8), (54.35, DEEP + 0.05)], "rails", 1.10, gate=(13.6, 3.0, 78), r=r, inside=-1, thick=0.26)
    at = lambda a, d, turn=0.0: s.frame(a, foot.under_side(s, a, d), d).on(turn=turn)
    # A copper from a brewhouse, on its side, large enough to hide in.
    f = at(52.9, 11.7).on(0, 0.62, 0, turn=34, pitch=78)
    copper = lambda r_, g_, b_: wares.colour((r_, g_, b_))
    if foot.afar:
        for rings, dye in (([(0.0, -0.62), (0.54, -0.42), (0.66, -0.12), (0.70, 0.34)], copper(0.115, 0.055, 0.034)), ([(0.70, 0.34), (0.0, -0.50)], copper(0.030, 0.020, 0.015))):
            k.tint(k.dark, dye, 0.0)
            k.lathe(k.dark, f, rings, 6)
    else:
        # Black where the fire was, brown over that, and bright only at the lip, where hands and ladles have been. Inside it is dull.
        for rings, dye in (([(0.0, -0.62), (0.30, -0.58), (0.46, -0.50)], copper(0.018, 0.015, 0.013)), ([(0.46, -0.50), (0.55, -0.40), (0.62, -0.25)], copper(0.036, 0.024, 0.018)),
                           ([(0.62, -0.25), (0.66, -0.10)], copper(0.080, 0.042, 0.027)), ([(0.66, -0.10), (0.665, 0.06), (0.645, 0.22), (0.70, 0.31)], copper(0.118, 0.056, 0.033)),
                           ([(0.70, 0.31), (0.71, 0.335), (0.685, 0.340)], copper(0.190, 0.088, 0.048)), ([(0.685, 0.340), (0.62, 0.300), (0.59, 0.05)], copper(0.058, 0.035, 0.025)),
                           ([(0.59, 0.05), (0.52, -0.28), (0.30, -0.46), (0.0, -0.50)], copper(0.030, 0.021, 0.016))):
            k.tint(k.dark, dye, 0.0)
            k.lathe(k.dark, f, rings, 24)
        # A seam with rivets, and two ears of iron to lift it by.
        for i in range(20):
            w = 2 * pi * i / 20
            k.plain(k.dark, f.on(0.664 * cos(w), 0.02, 0.664 * sin(w), turn=90 - 180 * w / pi), (-0.013, 0.013), (-0.013, 0.013), (-0.006, 0.012), copper(0.200, 0.095, 0.052), skip="b", spread=0)
        for w in (0.35, 0.35 + pi):
            ear = [f.at((0.655 + e) * cos(w + t), y, (0.655 + e) * sin(w + t)) for t, e, y in ((-0.17, 0.0, 0.14), (-0.15, 0.10, 0.12), (0.0, 0.135, 0.11), (0.15, 0.10, 0.12), (0.17, 0.0, 0.14))]
            for p, q in zip(ear, ear[1:]):
                k.pole(p, q, 0.014, RUST, k.iron, n=5, thin=1.0, ends=False)
    tag(k, foot, f.at(0.0, 0.34, 0.70), s.out - s.along * 0.6, r, 0.22)
    foot.stops(k, s, (51.8, 54.0), (10.6, 12.8), 1.5)
    # Bales with cloth in them, and a chest.
    for i, (a, d, y, turn, size) in enumerate(((50.3, 10.6, 0, 4, (1.15, 0.62, 0.85)), (49.2, 10.8, 0, -7, (1.05, 0.60, 0.82)), (49.8, 10.65, 0.60, 9, (1.10, 0.56, 0.80)))):
        h = at(a, d, turn).on(0, y, 0)
        bale(k, foot, h, size, r, (0.9, 1.2, 1.0)[i])
        if i != 1:
            tag(k, foot, h.at(0.2, 0.55, size[2] * 0.53), s.out, r)
    foot.stops(k, s, (48.6, 51.0), (10.1, 11.3), 1.3)


STALL, BAY, BAYS, FRONT = 59.3, 5.0, 6, 7.0


def stall(k, foot, r):
    """Room for loads along the wall, let by the week: a roof on posts, with six bays. The third is empty, and has been let three times."""
    s, wide = foot.side(), BAY * BAYS
    low, g = foot.spans(s, (STALL, STALL + wide), (0.0, FRONT))
    back, front, reach = g + 4.75, g + 3.20, 0.55
    fall = (back - front) / FRONT
    line_ = lambda d: back - fall * d
    ground = lambda a, d: foot.under_side(s, a, d)
    # It sags between the posts, and one half of it is newer than the other.
    for a, b, kind, tone in ((STALL - 0.3, STALL + 15.0, "boards", 0.95), (STALL + 15.0, STALL + wide + 0.3, "boards", 1.25)):
        ring = [s.at(a, line_(FRONT + reach) + 0.12, FRONT + reach), s.at(b, line_(FRONT + reach) + 0.12, FRONT + reach), s.at(b, back + 0.12, 0.02), s.at(a, back + 0.12, 0.02)]
        make, dye = ROOFS[kind]
        if foot.afar:
            plain_roof(k, *ring, dye * tone, 0.12)
        else:
            make(k, *ring, r, tone)
    foot.dry(s, (STALL - 0.3, STALL + wide + 0.3), (0.0, FRONT + reach), (back + line_(FRONT + reach)) / 2)
    wood = OAKEN * 0.88
    chip = 0 if foot.afar else 0.02
    for i in range(BAYS + 1):
        a = STALL + BAY * i
        for d in (0.35, FRONT):
            k.beam(s.at(a, ground(a, d) - 0.3, d), s.at(a, line_(d) - 0.16, d), 0.24, 0.24, wood * (1.0 if d == FRONT else 0.8), up=s.out, chip=chip, ends=False)
            foot.stops(k, s, (a - 0.12, a + 0.12), (d - 0.12, d + 0.12), 3.0)
        k.beam(s.at(a, line_(0.1) - 0.10, 0.1), s.at(a, line_(FRONT + reach - 0.05) - 0.10, FRONT + reach - 0.05), 0.17, 0.20, wood * 0.85, chip=0)
        if foot.afar:
            continue
        k.block(s.frame(a, ground(a, FRONT), FRONT), (-0.25, 0.25), (-0.25, 0.14), (-0.25, 0.25), CUT * 0.85, 0.04, skip="d")
        k.beam(s.at(a, ground(a, FRONT) + 2.76, 0.35), s.at(a, ground(a, FRONT) + 2.76, FRONT), 0.15, 0.17, wood * 0.8, chip=0, cut=2.4)
        for way in (-1, 1):
            if 0 <= i + way <= BAYS:
                k.beam(s.at(a, line_(FRONT) - 0.58, FRONT), s.at(a + way * 0.62, line_(FRONT) - 0.24, FRONT), 0.12, 0.14, wood * 0.85, up=s.out, chip=0, ends=False)
    for d in (0.35, FRONT):
        for i in range(BAYS):
            a = STALL + BAY * i
            k.beam(s.at(a - (0.35 if i == 0 else 0), line_(d) - 0.29, d), s.at(a + BAY + (0.35 if i == BAYS - 1 else 0), line_(d) - 0.29, d), 0.18, 0.22, wood, chip=chip if d == FRONT else 0, cut=0 if foot.afar else 1.7)
    # Between the bays there are boards to the breast. The end towards the gate is shut, and so is the bay with the hay.
    for i in range(BAYS + 1):
        a, t = STALL + BAY * i, cross(s, STALL + BAY * i, -1 if i == 0 else 1)
        high = (lambda d: line_(d) - 0.18) if i <= 1 else (lambda d, a=a: ground(a, d) + 1.35)
        d = 0.5
        while d < 6.0:
            e = 6.0 if foot.afar or 6.0 - d < 0.35 else d + r.uniform(0.18, 0.30)
            for way in (1, -1):
                ring = [t.at(x, y, 0.028 * way) for x, y in ((d + 0.004, ground(a, d) - 0.05), (e - 0.004, ground(a, e) - 0.05), (e - 0.004, high(e)), (d + 0.004, high(d)))]
                k.tint(k.oak, wood * (0.85 if foot.afar else r.choice([0.72, 0.9, 1.0, 1.15])), 0.0 if foot.afar else 0.06)
                k.oak.face(ring, t.out * way, [((p - t.o) @ t.along, -p[1]) for p in ring], tones=[0.6, 0.6, 1.0, 1.0], probes=far.probes(ring, t.out * way) if foot.afar else None)
            d = e
        foot.stops(k, s, (a - 0.05, a + 0.05), (0.45, 6.05), 1.45 if i > 1 else 3.0)
    if foot.afar:
        # It is dark in there.
        far.flat(k.dark, s, (STALL + 0.2, STALL + wide - 0.2), (low, line_(0.4) - 0.3), 0.30, vec(0.75, 0.66, 0.55))
    bay = lambda i: (STALL + BAY * i + 0.35, STALL + BAY * (i + 1) - 0.35)
    # Hay for the oxen of those who wait.
    hay(k, foot, s, bay(0), (0.8, 4.6), 2.05, r)
    foot.stops(k, s, (bay(0)[0] - 0.15, bay(0)[1] + 0.15), (0.5, 5.1), 2.3)
    # Tuns, two high.
    u = bay(1)
    for j, (n, y, d) in enumerate(((5, 0.0, 1.5), (5, 0.0, 2.45), (4, 1.02, 1.75))):
        for c in range(n):
            a = u[0] + 0.45 + c * 0.86 + (0.43 if j == 2 else 0.0)
            tun(k, foot, s.frame(a, ground(a, d) + y, d), r, 0.41, 1.02, (0.9, 1.05, 1.0)[j], True)
    foot.stops(k, s, (u[0] - 0.06, u[1] + 0.06), (0.9, 3.0), 2.15)
    # A load under a sail, with a rope over it.
    covered(k, foot, s, bay(3), (1.1, 5.0), 1.75, r)
    # Nothing, and the names of three who have paid for it. The miller waits there in the morning.
    names(k, foot, s, STALL + BAY * 2 + 0.42, line_(FRONT) - 0.42, r)
    foot.stops(k, s, (STALL + BAY * 2 - 0.30, STALL + BAY * 2 + 1.15), (FRONT + 0.05, FRONT + 0.26), 3.0)
    # Boards, and sacks.
    lumber(k, foot, bay(4), (1.0, 3.2), 1.35, r)
    u = bay(5)
    for row, (n, y) in enumerate(((4, 0.0), (4, 0.44), (3, 0.88), (2, 1.30))):
        for c in range(n):
            a, d = u[0] + 0.55 + c * 1.02 + 0.5 * (row % 2) * (n < 4), 2.0 + 0.10 * ((c + row) % 2)
            h = s.frame(a, ground(a, d) + y, d)
            if foot.afar:
                k.plain(k.sack, h, (-0.5, 0.5), (0, 0.46), (-0.42, 0.42), SACKING * 0.75, spread=0)
            else:
                wares.sack(k, h.on(turn=r.uniform(-6, 6)), (1.0, 0.46, 0.84), SACKING * r.uniform(0.6, 0.95), r, n=9, m=4)
    foot.stops(k, s, (u[0] - 0.05, u[1] + 0.05), (1.3, 2.8), 1.95)


def covered(k, foot, s, u, d, high, r, floor=None):
    """A load that somebody has drawn a sail over and tied down. It lies on the ground, or on a floor."""
    ground = (lambda a, b: foot.under_side(s, a, b)) if floor is None else (lambda a, b: floor)
    n, m = (3, 3) if foot.afar else (11, 9)
    lump = lambda x, y: 0.0 if foot.afar else 0.13 * float(noise([(x * 2.3, y * 2.3, 2.0)], 87)[0]) + 0.05 * float(noise([(x * 6.0, y * 6.0, 2.0)], 88)[0])
    at = {}
    for i in range(n + 1):
        for j in range(m + 1):
            # From far away it has the same shoulders in fewer faces.
            x, y = [(-1, -0.72, 0.72, 1)[e] for e in (i, j)] if foot.afar else (2 * i / n - 1, 2 * j / m - 1)
            e = max(abs(x), abs(y)) ** 7
            a, b = (u[0] + u[1]) / 2 + (u[1] - u[0]) / 2 * x * (0.90 + 0.08 * e), (d[0] + d[1]) / 2 + (d[1] - d[0]) / 2 * y * (0.90 + 0.08 * e)
            h = high * (1.10 if foot.afar else 1.0) * (1 - 0.92 * e) * (0.80 + 0.20 * cos(1.1 * x + 0.6)) * (1.0 if y < 0.3 else 0.86)
            at[i, j] = s.at(a, ground(a, b) + max(h + lump(a, b) * (1 - e), 0.02), b)
    sail = vec(0.205, 0.150, 0.095)
    for i in range(n):
        for j in range(m):
            p = [at[i, j], at[i + 1, j], at[i + 1, j + 1], at[i, j + 1]]
            way = np.cross(p[1] - p[0], p[3] - p[0])
            way = way if way[1] > 0 else -way
            k.sack.brush, k.sack.shift = sail * (3.7 if not foot.afar else 3.1), np.zeros(2)
            k.sack.face(p, way, [((q - s.o) @ s.along, -((q - s.o) @ s.out)) for q in p], normals=None)
    if floor is None:
        foot.stops(k, s, (u[0] - 0.08, u[1] + 0.08), (d[0] - 0.08, d[1] + 0.08), high * 1.15)
    if not foot.afar:
        for i in (3, 8):
            k.rope([at[i, j] + UP * 0.02 for j in range(m + 1)], 0.014, vec(0.62, 0.47, 0.30), n=4)
        k.rope([at[i, 4] + UP * 0.02 for i in range(n + 1)], 0.014, vec(0.62, 0.47, 0.30), n=4)


def names(k, foot, s, u, y, r):
    """Three boards, one under the other, each with the mark of somebody who has paid for the bay."""
    for i, (dye, turn, mark) in enumerate(((RED, -3, "arrow"), (WHITE * 0.72, 5, "wheel"), (BLUE, -9, "cross"))):
        f = s.frame(u + 0.06 * (i - 1), y - 0.02 - 0.46 * i, FRONT + 0.13).on(roll=turn)
        k.plain(k.oak, f, (-0.62, 0.62), (-0.36, 0.0), (0.0, 0.035), dye * 0.55, spread=0.03)
        if foot.afar:
            continue
        ink = WHITE * 0.85 if mark != "wheel" else vec(0.35, 0.25, 0.2)
        stroke = lambda a, b, w=0.045: k.beam(f.at(*a, 0.038), f.at(*b, 0.038), w, 0.006, ink, up=f.z, chip=0, spread=0)
        if mark == "arrow":
            stroke((-0.36, -0.18), (0.34, -0.18)); stroke((0.34, -0.18), (0.14, -0.07)); stroke((0.34, -0.18), (0.14, -0.29))
        elif mark == "cross":
            stroke((-0.17, -0.04), (0.17, -0.32)); stroke((-0.17, -0.32), (0.17, -0.04)); stroke((-0.40, -0.18), (-0.24, -0.18)); stroke((0.24, -0.18), (0.40, -0.18))
        else:
            ring = [(0.135 * cos(t), -0.18 + 0.135 * sin(t)) for t in np.linspace(0, 2 * pi, 11)]
            for a, b in zip(ring, ring[1:]):
                stroke(a, b, 0.032)
            stroke((-0.13, -0.18), (0.13, -0.18), 0.03); stroke((0, -0.05), (0, -0.31), 0.03)
        for x in (-0.52, 0.52):
            if i == 0 or x < 0:
                k.rope([f.at(x, -0.02, 0.018), f.at(x, 0.16, 0.0)], 0.010, vec(0.62, 0.47, 0.30), n=3)


def boom(k, foot, r):
    """The bar of the ground before the stalls. It stands up all day, and is let down at the Snuffing."""
    s, u, d, high = foot.side(), 59.35, 13.85, 1.85
    g = foot.under_side(s, u, d)
    t = Side(s.at(u, 0, d), s.along, s.out)
    wood, tilt = OAKEN * 0.9, radians(41)
    for e in (-0.17, 0.17):
        k.beam(t.at(0, g - 0.4, e), t.at(0, g + high + 0.28, e), 0.17, 0.13, wood, up=t.along, chip=0 if foot.afar else 0.015)
    foot.stops(k, t, (-0.15, 0.95), (-0.28, 0.28), high + 0.3)
    p = t.at(0, g + high, 0)
    way = s.way(cos(tilt), sin(tilt), 0)
    k.pole(p - way * 1.35, p + way * 6.3, 0.105, wood * 0.9, n=5 if foot.afar else 9, thin=0.52)
    butt = p - way * 1.15
    foot.stops(k, t, (-1.45, -0.40), (-0.42, 0.42), 1.6)
    # A basket of stones hangs from its short end, a hand over the ground.
    f = s.frame()
    f.o = butt - UP * 0.98
    if foot.afar:
        k.plain(k.oak, f, (-0.32, 0.32), (0, 0.55), (-0.32, 0.32), wood * 0.7, spread=0)
        return
    k.pole(t.at(0, g + high, -0.27), t.at(0, g + high, 0.27), 0.03, RUST, k.iron, n=6, thin=1.0)
    k.lathe(k.oak, f, [(0.0, 0.0), (0.30, 0.0), (0.36, 0.26), (0.37, 0.52), (0.33, 0.52), (0.30, 0.40)], 12)
    for i in range(9):
        a, q = 2 * pi * i / 8, 0.17 if i < 8 else 0.0
        w = r.uniform(0.09, 0.14)
        k.plain(k.stone, f.on(q * cos(a), 0.44 + r.uniform(0, 0.07), q * sin(a), turn=r.uniform(0, 90), roll=r.uniform(-25, 25)), (-w, w), (-0.08, 0.10), (-w * 0.8, w * 0.8), STONE * r.uniform(0.7, 1.1))
    for i in range(4):
        a = pi / 4 + pi / 2 * i
        k.rope([f.at(0.35 * cos(a), 0.50, 0.35 * sin(a)), butt], 0.013, vec(0.62, 0.47, 0.30), n=4)
    tip = p + way * 6.15
    k.rope([tip, tip - UP * 1.6 + s.along * 0.05, tip - UP * 3.05], 0.013, vec(0.62, 0.47, 0.30), n=4)


def waiting(k, foot, r):
    """On the other side of the lane: a trough of stone, two racks of hay and a rail to tie beasts to."""
    s = foot.side()
    a0, a1, d0, d1 = 37.6, 41.8, 20.1, 20.95
    g = foot.spans(s, (a0, a1), (d0, d1))[1]
    f = s.frame(0, g, 0)
    if foot.afar:
        k.plain(k.cut, f, (a0, a1), (-0.3, 0.56), (d0, d1), CUT * 0.8, skip="d", spread=0)
    else:
        for i in range(3):
            a, b = a0 + (a1 - a0) * i / 3, a0 + (a1 - a0) * (i + 1) / 3
            for z in ((d0, d0 + 0.15), (d1 - 0.15, d1)):
                k.block(f, (a + 0.004, b - 0.004), (-0.3, 0.56 + r.uniform(-0.015, 0.015)), z, CUT * r.uniform(0.72, 0.9), 0.03, skip="d")
        for z in ((a0, a0 + 0.15), (a1 - 0.15, a1)):
            k.block(f, z, (-0.3, 0.55), (d0 + 0.15, d1 - 0.15), CUT * 0.8, 0.02, skip="d")
        k.dark.brush, k.dark.shift = vec(0.62, 0.66, 0.60), np.zeros(2)
        k.dark.quad(f.at(a0 + 0.1, 0.42, d0 + 0.1), f.at(a1 - 0.1, 0.42, d0 + 0.1), f.at(a1 - 0.1, 0.42, d1 - 0.1), f.at(a0 + 0.1, 0.42, d1 - 0.1), normal=UP)
    foot.stops(k, s, (a0 - 0.03, a1 + 0.03), (d0 - 0.03, d1 + 0.03), 0.62)
    import approach
    for a in (44.0, 46.6):
        h = s.frame(a, foot.under_side(s, a, 20.6), 20.6)
        if foot.afar:
            k.plain(k.oak, h, (-1.1, 1.1), (0.5, 1.7), (-0.34, 0.34), vec(1.6, 1.3, 0.75), spread=0)
        else:
            approach.manger(k, h, r, 2.3)
        foot.stops(k, s, (a - 1.3, a + 1.3), (19.95, 21.25), 2.1)
    posts = (54.0, 57.0, 60.0, 63.0)
    for a in posts:
        k.beam(s.at(a, foot.under_side(s, a, 19.8) - 0.3, 19.8), s.at(a, foot.under_side(s, a, 19.8) + 1.12, 19.8), 0.15, 0.15, OAKEN * 0.9, up=s.out, chip=0 if foot.afar else 0.02)
    for a, b in zip(posts, posts[1:]):
        k.pole(s.at(a - 0.2, foot.under_side(s, a, 19.8) + 1.02, 19.88), s.at(b + 0.2, foot.under_side(s, b, 19.8) + 1.02, 19.88), 0.06, OAKEN * 1.2, n=4 if foot.afar else 7)
    foot.stops(k, s, (posts[0] - 0.2, posts[-1] + 0.2), (19.7, 19.95), 1.15)


@place("wall_river", 5)
def river(k, foot, r):
    stone_house(k, foot, r)
    pound(k, foot, r)
    waiting(k, foot, r)


@place("wall_loads", 5)
def loads(k, foot, r):
    stall(k, foot, r)
    boom(k, foot, r)


# 2. "Small productive gardens survive along the inner wall where defense and poor ground prevented full building. They are narrow leases."


LOTS = (37.1, 49.3, 61.5, 73.7), (92.6, 104.8, 117.0, 129.2)
ENDS = 13.2, 12.8
# How wide a gate has to be, so that one gets in past its posts and its leaf: what a fence stops goes on over its ends.
GATES = dict(pales=1.4, wattle=1.4, rails=1.7, stones=1.8)
# A blue as clear as that of the sky shone in the dusk, when the light itself is blue. Flax is greyer.
FLAX, FLOWER, STEM = vec(0.075, 0.105, 0.045), vec(0.090, 0.135, 0.225), vec(0.085, 0.120, 0.040)
STRAW = vec(0.190, 0.165, 0.080) / vec(0.098, 0.070, 0.048)
PAPER, OAK_IS = vec(0.48, 0.44, 0.34), vec(0.098, 0.070, 0.048)


def stalk(k, a, b, r, tone):
    """A stem or a stake among plants, of the same stuff as they."""
    from parish import PLASTER

    k.pole(a, b, r, np.asarray(tone, float) * OAK_IS / PLASTER, k.plaster, n=3, thin=1.0, ends=False)


def leaf_of(k, p, tone, normal, points, probes=None, tones=None):
    """A flat piece of something green, from both sides."""
    from parish import PLASTER

    k.plaster.brush, k.plaster.shift = np.asarray(tone, float) / PLASTER, np.zeros(2)
    k.plaster.face(points, normal, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)][: len(points)], probes=probes, tones=tones)


def label(k, foot, s, u, d, r, tall=0.95):
    """A stake with a slip on it, that says what is sown there."""
    g = foot.under_side(s, u, d)
    stalk(k, s.at(u, g - 0.1, d), s.at(u + r.uniform(-0.03, 0.03), g + tall, d), 0.018, SPLIT * 0.8)
    f = s.frame(u, g + tall - 0.24, d + 0.025).on(roll=r.uniform(-7, 7))
    leaf_of(k, None, PAPER * r.uniform(0.85, 1.0), f.z, [f.at(-0.19, 0, 0), f.at(0.19, 0, 0), f.at(0.19, 0.25, 0), f.at(-0.19, 0.25, 0)])
    for i, long in enumerate((0.26, 0.20, 0.23)):
        y = 0.18 - 0.065 * i
        leaf_of(k, None, vec(0.04, 0.03, 0.025), f.z, [f.at(-0.14, y, 0.006), f.at(-0.14 + long, y, 0.006), f.at(-0.14 + long, y + 0.02, 0.006), f.at(-0.14, y + 0.02, 0.006)])


def flax(k, foot, u, d, r, tall=0.62):
    """Flax in flower: a field that is blue till noon."""
    s = foot.side()
    n, m = (2, 1) if foot.afar else (max(3, round((u[1] - u[0]) / 0.55)), max(4, round((d[1] - d[0]) / 0.70)))
    # Its outermost stalks stand free, or it would be a box. So high is the green under them at the edge, and at the next two corners of it.
    under = (0.26, 0.42, 1 - 0.17 / tall)
    at, deep, inside = {}, {}, 0.0 if foot.afar else 0.16
    for i in range(n + 1):
        for j in range(m + 1):
            a, b = u[0] + inside + (u[1] - u[0] - 2 * inside) * i / n, d[0] + (d[1] - inside - d[0]) * j / m
            w = 0.0 if foot.afar else 0.11 * float(noise([(a * 0.9, b * 0.9, 1.0)], 95)[0]) + 0.05 * float(noise([(a * 3, b * 3, 1.0)], 96)[0])
            # Near by it bows down along its sides, where there are fewer of them, and the outermost stalks hide the rest.
            low = min(i, n - i, m - j)
            # It is in tufts: in between them one looks down into the dark.
            down = 0.0 if foot.afar else r.uniform(0.0, 0.13) if low else r.uniform(0.0, 0.05)
            at[i, j] = s.at(a, foot.under_side(s, a, b) + (tall if foot.afar else tall * under[low] if low < 2 else tall - 0.17 + w) - down, b)
            deep[i, j] = 1.0 if foot.afar else (1.30 - 7.0 * down) * (0.36, 0.48, 0.80)[min(low, 2)]
    for i in range(n):
        for j in range(m):
            p = [at[i, j], at[i + 1, j], at[i + 1, j + 1], at[i, j + 1]]
            # What one sees between the stalks. Smooth and blue it would be a pond.
            haze = 0.34 if foot.afar else 0.05
            green_ = (FLAX * (1 - haze) * 0.85 + vec(0.064, 0.094, 0.114) * haze) * (1.0 if foot.afar else 0.62 + 0.30 * float(noise([p[0] / 0.8], 97)[0]))
            leaf_of(k, None, green_, UP, p, tones=[deep[i, j], deep[i + 1, j], deep[i + 1, j + 1], deep[i, j + 1]])
    for t, a, b in ((s, (u[0] + inside, u[1] - inside), d[1] - inside), (cross(s, u[0], -1), (d[0], d[1] - inside), -inside), (cross(s, u[1], 1), (d[0], d[1] - inside), -inside)):
        # Near by it is what one sees behind the outermost stalks.
        es = spread(*a, 20.0 if foot.afar else 2.0)
        for e0, e1 in zip(es, es[1:]):
            g, high = [foot.under_side(t, e, b) for e in (e0, e1)], tall if foot.afar else tall * under[0]
            p = [t.at(e0, g[0], b), t.at(e1, g[1], b), t.at(e1, g[1] + high, b), t.at(e0, g[0] + high, b)]
            leaf_of(k, None, FLAX * (0.75 if foot.afar else 0.22), t.out, p, far.probes(p, t.out) if foot.afar else None)
    if foot.afar:
        return
    # Stalks along its edges, and the flowers on it.
    edge = [(a, d[1], s.out) for a in np.arange(u[0], u[1], 0.055)] + [(u[0], b, -s.along) for b in np.arange(d[0], d[1], 0.085)] + [(u[1], b, s.along) for b in np.arange(d[0], d[1], 0.085)]
    for e, (a, b, out) in enumerate(edge):
        # In two rows, and they fall out over the path, each its own way.
        along, behind = np.cross(UP, out), 0.13 * (e % 2)
        a, b = a + r.uniform(-0.05, 0.05), b + r.uniform(-0.05, 0.05)
        p = s.at(a, foot.under_side(s, a, b), b) - out * behind
        side, high = along * r.uniform(0.022, 0.034), tall * r.uniform(0.70, 1.28)
        tip = p + UP * high + out * (r.uniform(-0.04, 0.10) + 0.22 * r.random() ** 3) + along * r.uniform(-0.17, 0.17)
        leaf_of(k, None, STEM * r.uniform(0.6, 1.35), out, [p - side, p + side, tip], [p + UP * 0.35 + out * 0.2] * 3)
        if e % 3 == 0:
            w = r.uniform(0.040, 0.058)
            leaf_of(k, None, FLOWER * r.uniform(0.7, 1.15), unit(out + UP), [tip - along * w, tip + along * w * 1.1 - UP * w * 0.4, tip + UP * w * 1.3 + out * w * 0.4])
    at_sun = float(np.arctan2(s.out[2], s.out[0]))
    # It stands in rows, in tufts as thin as hair, and has its flowers at the tips.
    many = int((u[1] - u[0]) * (d[1] - d[0]) * 11.6)
    for e in range(many):
        a, b = u[0] + 0.12 + 0.27 * int(r.uniform(0, (u[1] - u[0] - 0.12) / 0.27)) + r.uniform(-0.05, 0.05), r.uniform(*d)
        # More than its share stands in the outermost metre, where one looks down between them from the fence.
        rim = e % 20 < 9
        if rim:
            a, b = ((a, d[1] - r.uniform(0.05, 1.1)), (u[0] + r.uniform(0.05, 1.1), b), (u[1] - r.uniform(0.05, 1.1), b))[(e * 7) % 3]
        g, turn = foot.under_side(s, a, b), r.uniform(0, 3)
        side, tip = vec(cos(turn), 0, sin(turn)) * (0.031 if rim else 0.024), tall + r.uniform(0.00, 0.16)
        lean = vec(r.uniform(-0.06, 0.06), 0, r.uniform(-0.06, 0.06))
        # From where the green under it is, which is lower by the sides.
        edge_ = min((a - u[0] - inside) / ((u[1] - u[0] - 2 * inside) / n), (u[1] - inside - a) / ((u[1] - u[0] - 2 * inside) / n), (d[1] - inside - b) / ((d[1] - inside - d[0]) / m))
        p = s.at(a, g + tall * float(np.interp(edge_, (0, 1, 2), under)) - 0.05, b)
        leaf_of(k, None, FLAX * r.uniform(0.75, 1.45 if rim else 1.20), vec(-sin(turn), 0.6, cos(turn)), [p - side, p + side, s.at(a, g + tip, b) + side * r.uniform(-0.8, 0.8) + lean])
        if e % 10 == 9 or rim and e % 4:
            continue
        p = s.at(a, g + tip + 0.01, b) + lean
        # They look to the sun, which is over the lane, so that one has them before one from there.
        w, turn = r.uniform(0.040, 0.062), r.uniform(0, 3)
        x, z = vec(cos(turn), 0, sin(turn)) * w - UP * w * 0.75 * cos(turn - at_sun), vec(-sin(turn), 0, cos(turn)) * w + UP * w * 0.75 * sin(turn - at_sun)
        leaf_of(k, None, FLOWER * r.uniform(0.7, 1.15), UP, [p - x, p + z * 1.2, p + x * 1.1 - z * 0.6])


def sheaves(k, foot, u, d, r):
    """Flax that was pulled while it was still green, for the finest thread, tied and set up against each other."""
    s = foot.side()
    if foot.afar:
        k.plain(k.oak, s.frame(u, foot.under_side(s, u, d), d), (-0.24, 0.24), (0, 0.84), (-0.24, 0.24), STRAW * 0.8, skip="d", spread=0)
        return
    for i in range(4):
        w = pi / 4 + pi / 2 * i
        a, b = u + 0.23 * cos(w), d + 0.23 * sin(w)
        f = s.frame(a, foot.under_side(s, a, b) - 0.01, b).on(roll=16 * cos(w), pitch=-16 * sin(w))
        k.tint(k.oak, STRAW * r.uniform(0.62, 0.95), 0.12)
        k.lathe(k.oak, f, [(0.135, 0.0), (0.060, 0.50), (0.125, 0.86), (0.0, 0.80)], 7)
        k.tint(k.oak, STRAW * 0.5, 0.0)
        k.lathe(k.oak, f, [(0.070, 0.47), (0.070, 0.53)], 7)
    foot.stops(k, s, (u - 0.42, u + 0.42), (d - 0.42, d + 0.42), 1.0)


def rows(k, foot, u, d, crops, r, wide=0.95, path=0.42):
    """Beds like those of `wallfoot.beds`, with a tenth of the leaves: here are eight and twenty in one place."""
    from wallfoot import BEAN, CABBAGE, LEEK, SOIL, crop, green, soil

    if foot.afar:
        # So few leaves let the earth through, and between the poles one sees what is behind. Of what one does see of those, half is wood.
        s, plaster = foot.side(), vec(0.378, 0.306, 0.182)
        for i, what in enumerate(crops):
            if what is None:
                continue
            a = u + (wide + path) * i
            mid = a + wide / 2
            soil(k, foot, s, (a, a + wide), d)
            up = lambda b, y: s.at(mid, foot.under_side(s, mid, b) + 0.12 + y, b)
            if what == "beans":
                tone, faces = BEAN * 0.8 + GREY * 1.6 * vec(0.098, 0.070, 0.048) * 0.7, [(up(b - 0.12, 0), up(b + 0.12, 0), up(b, 1.85)) for b in np.arange(d[0] + 0.4, d[1] - 0.2, 0.93)]
            elif what == "bare":
                continue
            else:
                tone, faces = CABBAGE * 0.65 + SOIL * 0.45, [(up(d[0] + 0.2, 0), up(d[1] - 0.2, 0), up(d[1] - 0.2, 0.24), up(d[0] + 0.2, 0.24))]
            for p in faces:
                for way in (1, -1):
                    q = [e + s.along * way * 0.03 for e in p]
                    k.plaster.brush, k.plaster.shift = tone / plaster, np.zeros(2)
                    k.plaster.face(q, s.along * way, [(0, 0)] * len(q), probes=[e + s.along * way * 0.3 + UP * 0.1 for e in q])
        return
    s = foot.side()
    for i, what in enumerate(crops):
        a = u + (wide + path) * i
        if what is None:
            continue
        soil(k, foot, s, (a, a + wide), d)
        mid = a + wide / 2
        ground = lambda x, b: s.at(x, foot.under_side(s, x, b) + 0.12, b)
        if what == "leek":
            for b in np.arange(d[0] + 0.2, d[1] - 0.1, 0.27):
                for x in (mid - 0.17, mid + 0.17):
                    p, turn = ground(x, b + r.uniform(-0.04, 0.04)), r.uniform(0, 6)
                    for e in range(3):
                        w = turn + e * 2.1
                        out = vec(cos(w), 0, sin(w))
                        side = np.cross(UP, out) * 0.026
                        leaf_of(k, None, LEEK * r.uniform(0.8, 1.3), out + UP * 0.3, [p - side, p + side, p + UP * r.uniform(0.34, 0.50) + out * r.uniform(0.10, 0.24)], [p + UP * 0.4] * 3)
        elif what == "beans":
            places = np.arange(d[0] + 0.4, d[1] - 0.2, 0.80)
            top = lambda b: ground(mid, b) + UP * 1.75
            foot.stops(k, s, (mid - 0.40, mid + 0.40), (places[0] - 0.25, places[-1] + 0.25), 2.2)
            stalk(k, top(places[0]) - s.out * 0.2, top(places[-1]) + s.out * 0.2, 0.018, GREY * 1.6)
            for b in places:
                for way in (-1, 1):
                    p, q = ground(mid + way * 0.33, b), top(b) + UP * r.uniform(0.05, 0.22) - s.along * way * 0.05
                    stalk(k, p, q, 0.015, GREY * 1.6)
                    for t in np.arange(0.10, 0.95, 0.15):
                        w = r.uniform(0, 2 * pi)
                        green(k, p + (q - p) * t, vec(cos(w), 0, sin(w)), r.uniform(0.15, 0.24), r.uniform(0.18, 0.28), BEAN * r.uniform(0.7, 1.35), r.uniform(-0.8, 0.4))
        elif what in ("cabbage", "kale"):
            tall = 0.0 if what == "cabbage" else 0.36
            for b in np.arange(d[0] + 0.35, d[1] - 0.2, 0.60):
                p, turn, size = ground(mid + r.uniform(-0.05, 0.05), b), r.uniform(0, 6), r.uniform(0.85, 1.15)
                if tall:
                    stalk(k, p - UP * 0.05, p + UP * tall, 0.02, GREY * 1.4)
                for e in range(5):
                    w = turn + e * 2.45
                    green(k, p + UP * (tall * (0.5 + 0.1 * e) + 0.02 * e), vec(cos(w), 0, sin(w)), 0.27 * size, (0.31 - 0.02 * e) * size, CABBAGE * (vec(0.72, 0.85, 0.70) if tall else 1.0) * (0.75 + 0.10 * e), 0.25 + 0.17 * e if not tall else r.uniform(-0.2, 0.6))
        elif what == "fallow":
            crop(k, foot, s, (a, a + wide), d, what, r)


def squares(k, foot, u, d, r, n=4, wide=2.05, gap=0.62):
    """Sixteen beds, each exactly as large as the others, with nine heads of cabbage in each."""
    from wallfoot import CABBAGE, crop, green, soil

    s = foot.side()
    for i in range(n):
        for j in range(n):
            a, b = u + i * (wide + gap), d + j * (wide + gap)
            g = foot.under_side(s, a + wide / 2, b + wide / 2)
            f = s.frame(a, g, b)
            k.plain(k.dark, f, (0.03, wide - 0.03), (-0.1, 0.08), (0.03, wide - 0.03), vec(0.92, 0.76, 0.60), skip="dlrbf" if foot.afar else "d", spread=0)
            for x, z in (((0, wide), (-0.02, 0.03)), ((0, wide), (wide - 0.03, wide + 0.02)), ((-0.02, 0.03), (0, wide)), ((wide - 0.03, wide + 0.02), (0, wide))):
                if not foot.afar:
                    k.plain(k.oak, f, x, (-0.1, 0.13), z, SPLIT * 1.15, skip="d", spread=0.05)
            if foot.afar:
                k.plain(k.plaster, f, (0.5, wide - 0.5), (0.1, 0.32), (0.5, wide - 0.5), CABBAGE * 0.9 / vec(0.378, 0.306, 0.182), skip="d", spread=0)
                continue
            for x in (0.40, wide / 2, wide - 0.40):
                for z in (0.40, wide / 2, wide - 0.40):
                    p = f.at(x, 0.07, z)
                    for e in range(4):
                        w = e * 2.45 + i + j
                        green(k, p + UP * 0.012 * e, vec(cos(w), 0, sin(w)), 0.24, 0.29 - 0.014 * e, CABBAGE * (0.85 + 0.08 * e), 0.25 + 0.13 * e)


def sacks(k, foot, u, d, r, n=8, high=4.42, seed=1):
    """A line over the lane, with sacks of the Seven Lofts on it: washed, hung up by the hem, with seven strokes on each."""
    s, tall = foot.side(), high + 0.18
    ends = [s.at(u, foot.under_side(s, u, b) + high, b) for b in d]
    for e, b in zip(ends, d):
        k.pole(e - UP * (high + 0.4), e + UP * 0.18, 0.085, GREY * 1.1, n=4 if foot.afar else 7, thin=0.75)
        foot.stops(k, s, (u - 0.12, u + 0.12), (b - 0.12, b + 0.12), tall)
    a, b = ends
    sag, dice = 0.30, np.random.default_rng(seed)
    at = lambda t: a + (b - a) * t - UP * sag * 4 * t * (1 - t)
    long = float(np.linalg.norm(b - a))
    # A stay from the outer post, against the pull.
    out = s.out * 1.35
    k.pole(b - UP * 1.0, b - UP * high + out - UP * 0.1, 0.045, GREY * 1.05, n=3 if foot.afar else 5, ends=not foot.afar)
    if not foot.afar:
        k.rope([at(t) for t in np.linspace(0, 1, 9)], 0.013, vec(0.62, 0.47, 0.30), n=4)
        foot.stops(k, s, (u - 0.07, u + 0.07), (d[1], d[1] + 1.40), 2.75)
        k.rope([a - UP * 0.1, a - UP * high - s.out * 1.2 + UP * 0.05], 0.012, vec(0.62, 0.47, 0.30), n=4)
    from approach import CANVAS

    # Coarse stuff, brown where it has not been washed often, and each hangs as its two pegs let it.
    sacking = vec(0.330, 0.245, 0.145) / CANVAS
    for i in range(n):
        t = 0.06 + 0.88 * (i + 0.5) / n
        wide, down = 0.66 + 0.05 * cos(i * 3.7), 1.08 + 0.09 * cos(i * 2.1)
        tone, blow, phase = sacking * dice.uniform(0.70, 1.25) * vec(1.0, *(dice.uniform(0.97, 1.10, 2))), dice.uniform(-0.10, 0.22), dice.uniform(0, 6)
        skew, marked = dice.uniform(-0.05, 0.05), 1 if dice.random() < 0.72 else -1
        p, q = at(t - wide / 2 / long), at(t + wide / 2 / long)
        nx, ny = (1, 1) if foot.afar else (4, 3)
        # Drawn in at the pegs and slack between them, and its two lower corners hang like ears.
        droop = lambda x, y: 0.0 if foot.afar else 0.075 * sin(pi * x) * (1 - y) + 0.055 * abs(2 * x - 1) ** 2 * y + skew * (x - 0.5) * y
        spot = lambda x, y, way: p + (q - p) * (0.5 + (x - 0.5) * (0.88 + 0.16 * y)) - UP * (down * y + 0.015 + droop(x, y)) + s.along * (way * (0.012 + (0.0 if foot.afar else 0.055 * sin(pi * x) * sin(pi * min(y * 1.1, 1)))) + blow * y * y + (0.0 if foot.afar else 0.035 * y * sin(5 * x + phase)))
        for way in (1, -1):
            for ix in range(nx):
                for iy in range(ny):
                    c = [(ix / nx, iy / ny), ((ix + 1) / nx, iy / ny), ((ix + 1) / nx, (iy + 1) / ny), (ix / nx, (iy + 1) / ny)]
                    k.cloth.brush, k.cloth.shift = tone * (0.90 if foot.afar else 0.80 + 0.20 * (1 - iy / ny)), np.zeros(2)
                    k.cloth.face([spot(*e, way) for e in c], s.along * way, [(e[0] * wide, -e[1] * down) for e in c])
            if foot.afar or way != marked:
                continue
            for e in range(7):
                # Three, and three, and one below.
                x, y = (0.32 + 0.18 * (e % 3), 0.42 + 0.17 * (e // 3)) if e < 6 else (0.50, 0.76)
                g = [spot(x + dx, y + dy, way * 1.0) + s.along * way * 0.012 for dx, dy in ((-0.035, -0.055), (0.035, -0.055), (0.035, 0.055), (-0.035, 0.055))]
                k.cloth.brush = vec(0.150, 0.042, 0.028) / CANVAS * (0.55 + 0.45 * ((e * 5 + i) % 3) / 2)
                k.cloth.face(g, s.along * way, [(0, 0), (0.05, 0), (0.05, 0.1), (0, 0.1)])


def wash_place(k, foot, u, d, r):
    """Two tubs, a bench to beat on, and those that are still white with meal."""
    s = foot.side()
    at = lambda a, b, turn=0.0: s.frame(a, foot.under_side(s, a, b), b).on(turn=turn)
    for a, b, wide in ((u, d, 0.62), (u + 1.6, d + 0.25, 0.55)):
        f = at(a, b)
        if foot.afar:
            k.plain(k.oak, f, (-wide, wide), (0, 0.55), (-wide, wide), GREY, spread=0)
            continue
        k.barrel(f, wide, 0.58, GREY * 1.35, n=11, solid=False)
        k.dark.brush, k.dark.shift = vec(1.5, 1.6, 1.5), np.zeros(2)
        k.lathe(k.dark, f, [(wide * 0.92, 0.47), (0.0, 0.48)], 14)
    foot.stops(k, s, (u - 0.7, u + 2.2), (d - 0.65, d + 0.85), 0.75)
    foot.stops(k, s, (u + 0.35, u + 2.1), (d + 0.9, d + 1.95), 0.6)
    if foot.afar:
        return
    f = at(u + 3.3, d + 0.1)
    k.plain(k.oak, f, (-0.75, 0.75), (0.62, 0.69), (-0.22, 0.22), SPLIT * 0.7)
    for x in (-0.6, 0.6):
        for z in (-0.16, 0.16):
            k.pole(f.at(x * 1.1, 0, z * 1.3), f.at(x, 0.63, z), 0.03, GREY, n=5)
    k.beam(f.at(-0.3, 0.72, -0.1), f.at(0.25, 0.72, 0.12), 0.11, 0.05, SPLIT * 0.9, chip=0)
    foot.stops(k, s, (u + 2.5, u + 4.1), (d - 0.2, d + 0.4), 0.75)
    for i in range(3):
        g = at(u + 0.8 + 0.40 * i, d + 1.35 + 0.1 * (i % 2), 20 * i)
        wares.sack(k, g.on(0, 0.12 * (i % 2), 0), (0.62, 0.16 + 0.05 * (i % 3), 0.5), vec(1.05, 1.0, 0.9) * r.uniform(0.85, 1.1), r, n=8, m=3)


def plots(k, foot, row, end, kinds, r, open_side=False):
    """The fences of three leases beside each other. Each has its own kind in front, with a gate, and between them there are rails. With
    `open_side` the last of them has fallen away at its corner, and it has no gate, for nobody goes there."""
    for i, (a, b) in enumerate(zip(row, row[1:])):
        last, high = i == len(row) - 2, 1.10 if kinds[i] != "stones" else 0.85
        gone = open_side and last
        fence(k, foot, [(a, end), (b if not gone else b - 4.0, end)], kinds[i], high, gate=(b - a - 1.8, GATES[kinds[i]], 90) if not gone else None, r=r, inside=-1)
        fence(k, foot, [(a, 0.62), (a, end)], kinds[i] if kinds[i] == "pales" and i == 0 else "rails", 1.0, r=r, inside=-1)
        if last:
            fence(k, foot, [(b, end if not gone else 5.0), (b, 0.62)], "rails", 1.0, r=r, inside=-1)


@place("wall_slips", 0)
def slips(k, foot, r):
    """Three leases in the corner. The tutor has a slip at both ends of every row, the binder grows flax for thread, and the accountant has
    sixteen beds of the same size."""
    s, first = foot.side(), LOTS[0]
    shed(k, foot, 14.4, 8.0, 4.6, back=4.1, front=2.62, roof="shakes", sides=("boards", "boards"), before="low", within=filled("tools", share=0.6), r=r)
    plots(k, foot, first, ENDS[0], ("pales", "wattle", "stones"), r)
    weeds(k, foot, (first[0], first[3]), (ENDS[0] + 0.05, ENDS[0] + 0.35), 40, r)
    rows(k, foot, first[0] + 0.7, (1.6, ENDS[0] - 1.5), ("leek", "kale", "cabbage", "leek", "beans", "cabbage", "leek", "kale"), r)
    if not foot.afar:
        for i in range(8):
            # But for the outer one of the last, which would stand in the gate.
            for d in (1.3, ENDS[0] - 1.2)[: 1 if i == 7 else 2]:
                label(k, foot, s, first[0] + 0.7 + 0.475 + 1.37 * i, d, r)
    # The second field is shorter, for the gate opens there.
    for u, end in (((first[1] + 4.1, first[1] + 7.5), ENDS[0] - 0.9), ((first[1] + 8.2, first[2] - 0.6), ENDS[0] - 2.9)):
        flax(k, foot, u, (1.2, end), r)
    for d in (4.1, 5.5):
        sheaves(k, foot, first[1] + 1.1, d, r)
    shed(k, foot, first[1] + 0.35, 3.1, 2.5, back=3.4, front=2.65, roof="thatch", sides=("boards", "boards"), within=filled("tools"), r=r)
    squares(k, foot, first[2] + 0.95, 1.35, r)


@place("wall_sacks", 0)
def lofts(k, foot, r):
    """The sacks of the Seven Lofts, washed and hung over the lane, and three leases of people who work there. One nobody has touched."""
    second = LOTS[1]
    plots(k, foot, second, ENDS[1], ("rails", "pales", "rails"), r, True)
    rows(k, foot, second[0] + 0.8, (1.6, ENDS[1] - 1.5), ("beans", "beans", "leek", "beans", "cabbage", "beans", "leek", "bare"), r)
    rows(k, foot, second[1] + 5.4, (1.6, ENDS[1] - 1.5), ("cabbage", "leek", "bare", "kale", "cabbage"), r)
    shed(k, foot, second[1] + 1.6, 3.2, 2.5, back=3.4, front=2.65, roof="shakes", sides=("boards", "low"), r=r)
    rows(k, foot, second[2] + 0.8, (1.6, ENDS[1] - 2.5), ("fallow", None, "fallow", None, None, "fallow"), r)
    weeds(k, foot, (second[2] + 0.3, second[3] + 0.6), (0.6, ENDS[1] + 0.3), 80, r, (0.30, 0.80))
    for i, u in enumerate((61.22, 68.72, 76.22, 83.72, 91.22)):
        sacks(k, foot, u, (13.62, 22.7), r, seed=20 + i)
    wash_place(k, foot, 78.6, 19.9, r)


# 3. Bark for twelve pits.


RAW_BARK, GROUND_BARK = vec(0.125, 0.068, 0.036) / vec(0.098, 0.070, 0.048), vec(0.190, 0.092, 0.045)
MILL, ROOFED = (250.2, 17.2), 5.3


def cone(k, foot, c, radius, low, high, r, tone=1.0, sides=32):
    """A round roof of long shingles, that falls to all sides."""
    wood = GREY * vec(1.35, 1.38, 1.40) * tone
    ring = lambda q, y, n: [c + vec(cos(2 * pi * i / n) * q, y, sin(2 * pi * i / n) * q) for i in range(n + 1)]
    if foot.afar:
        a = ring(radius, low, 8)
        for p, q in zip(a, a[1:]):
            k.oak.brush, k.oak.shift = wood * 0.85, np.zeros(2)
            way = (p + q) / 2 - c
            k.oak.face([p, q, c + UP * high], unit(way * vec(1, 0, 1)) + UP, [(0, 0), (4, 0), (2, 5)])
            k.oak.brush = wood * 0.3
            k.oak.face([p - UP * 0.1, q - UP * 0.1, c + UP * (high - 0.1)], -UP, [(0, 0), (4, 0), (2, 5)])
        return
    rows = 9
    for j in range(rows):
        t0, t1 = j / rows, (j + 1.18) / rows
        q0, q1 = radius * (1 - t0), max(radius * (1 - t1), 0.12)
        y0, y1 = low + (high - low) * t0, min(low + (high - low) * t1, high)
        n = max(9, round(2 * pi * q0 / 0.80))
        turn = r.uniform(0, 1)
        for i in range(n):
            a, b = 2 * pi * (i + turn) / n, 2 * pi * (i + turn + 0.985) / n
            slip = r.uniform(0.02, 0.10) if r.random() < 0.10 else r.uniform(0, 0.02)
            e = lambda q, y, w: c + vec(cos(w) * q, y, sin(w) * q)
            lift = r.uniform(0.04, 0.06)
            p = [e(q0 + slip, y0 + lift - slip * 0.4, a), e(q0 + slip, y0 + lift - slip * 0.4, b), e(q1, y1 + 0.012, b), e(q1, y1 + 0.012, a)]
            way = unit(vec(cos((a + b) / 2), radius / (high - low), sin((a + b) / 2)))
            k.tint(k.oak, wood * (r.choice([0.72, 0.9, 1.0, 1.12]) if r.random() > 0.05 else vec(1.9, 1.5, 1.1)), 0.08)
            k.oak.quad(*p, normal=way)
            k.oak.face([p[0], p[1], p[1] - UP * 0.035, p[0] - UP * 0.035], way * vec(1, 0, 1), [(0, 0), (0.5, 0), (0.5, 0.03), (0, 0.03)], tones=[0.45] * 4)
            if j == 0:
                # The lowest row reaches out over what is under it, and one stands lower than it does: without this its edge hung in the sky.
                k.oak.brush = wood * 0.33
                k.oak.quad(*(q - UP * 0.034 for q in p), normal=-way)
    a = ring(radius - 0.02, low, sides)
    for p, q in zip(a, a[1:]):
        k.tint(k.oak, wood * 0.33, 0.05)
        k.oak.face([p, q, c + UP * (high - 0.03)], -UP, [(0, 0), (2, 0), (1, 5)])
    k.pole(c + UP * (high - 0.25), c + UP * (high + 0.42), 0.10, wood * 0.8, n=7, thin=0.5)


def bark_mill(k, foot, r):
    """A stone on edge that an ox draws round in a trough of stone, under a round roof. The ox is not there."""
    s, (u, d) = foot.side(), MILL
    g = max(foot.under_side(s, u + ROOFED * cos(t), d + ROOFED * sin(t)) for t in np.linspace(0, 2 * pi, 9))
    c = s.at(u, g, d)
    spot = lambda q, t, y=0.0: s.at(u + q * cos(t), g + y, d + q * sin(t))
    wood, chip = OAKEN * 0.95, 0 if foot.afar else 0.02
    # Eight posts, the beam on them, and one in the middle that everything turns about.
    head = 2.80
    for i in range(8):
        t, v = 2 * pi * (i + 0.5) / 8, 2 * pi * (i + 1.5) / 8
        p = spot(ROOFED, t)
        low = foot.under_side(s, u + ROOFED * cos(t), d + ROOFED * sin(t))
        k.beam(p + UP * (low - g - 0.3), p + UP * head, 0.23, 0.23, wood, up=s.out, chip=chip, ends=False)
        foot.stops(k, s, (u + ROOFED * cos(t) - 0.13, u + ROOFED * cos(t) + 0.13), (d + ROOFED * sin(t) - 0.13, d + ROOFED * sin(t) + 0.13), 2.7)
        k.beam(p + UP * head, spot(ROOFED, v, head), 0.20, 0.24, wood * 0.9, chip=chip, cut=0 if foot.afar else 2.0)
        if foot.afar:
            continue
        k.beam(p + UP * (head + 0.1), c + UP * 5.10, 0.12, 0.16, wood * 0.7, chip=0, ends=False)
        k.block(Side(p, s.along, s.out).frame(0, low - g, 0), (-0.24, 0.24), (-0.25, 0.12), (-0.24, 0.24), CUT * 0.85, 0.04, skip="d")
        for w in (0.18, -0.18):
            q = p + (spot(ROOFED, t + w * 4.4) - p) * 0.24
            k.beam(p + UP * (head - 0.72), q + UP * (head - 0.08), 0.10, 0.12, wood * 0.85, up=s.out, chip=0, ends=False)
    cone(k, foot, c, ROOFED + 0.85, head - 0.02, 5.20, r)
    for along, out in (((u - 2.35, u + 2.35), 5.68), ((u - 4.35, u - 2.35), 4.35), ((u + 2.35, u + 4.35), 4.35), ((u - 5.68, u - 4.35), 2.35), ((u + 4.35, u + 5.68), 2.35)):
        foot.dry(s, along, (d - out, d + out), g + 4.0)
    k.pole(c - UP * 0.3, c + UP * 4.9, 0.19, wood * 1.1, n=6 if foot.afar else 10, thin=0.85, ends=False)
    # The trough: two rings of stone with the bark between them.
    n, stone = 8 if foot.afar else 22, CUT * vec(0.92, 0.86, 0.80)
    for q0, q1, y in ((1.42, 1.72, 0.44), (2.48, 2.88, 0.50)):
        for i in range(n):
            a, b = 2 * pi * i / n, 2 * pi * (i + (1.0 if foot.afar else 0.985)) / n
            tone = stone * (1.0 if foot.afar else r.uniform(0.82, 1.10))
            k.cut.brush, k.cut.shift = tone, np.zeros(2) if foot.afar else r.uniform(0, 1, 2)
            y1 = y + (0.0 if foot.afar else r.uniform(-0.02, 0.02))
            for q, way in ((q1, 1), (q0, -1)):
                out = spot(1, (a + b) / 2) - c
                k.cut.quad(spot(q, a, -0.35), spot(q, b, -0.35), spot(q, b, y1), spot(q, a, y1), normal=out * way)
            k.cut.brush = tone * 1.12
            k.cut.quad(spot(q0, a, y1), spot(q1, a, y1), spot(q1, b, y1), spot(q0, b, y1), normal=UP)
    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        k.dark.brush, k.dark.shift = wares.colour(GROUND_BARK * (1.0 if foot.afar else r.uniform(0.75, 1.2))), np.zeros(2)
        k.dark.quad(spot(1.70, a, 0.27), spot(2.50, a, 0.30), spot(2.50, b, 0.30), spot(1.70, b, 0.27), normal=UP)
    foot.stops(k, s, (u - 2.10, u + 2.10), (d - 2.90, d + 2.90), 2.3)
    foot.stops(k, s, (u - 2.90, u + 2.90), (d - 2.10, d + 2.10), 2.3)
    # The runner, on its beam. The yoke hangs at the end of that.
    at, big, thick = radians(118), 0.80, 0.34
    way, hub = unit(spot(1, at) - c), spot(2.10, at, 0.28 + 0.80)
    side = np.cross(UP, way)
    f = s.frame()
    f.o, f.x, f.y, f.z = hub, side, UP, way
    m = 10 if foot.afar else 26
    turn = [2 * pi * i / m for i in range(m + 1)]
    k.tint(k.cut, stone * 1.05, 0.04)
    for a, b in zip(turn, turn[1:]):
        p = [f.at(big * cos(a), big * sin(a), -thick / 2), f.at(big * cos(b), big * sin(b), -thick / 2), f.at(big * cos(b), big * sin(b), thick / 2), f.at(big * cos(a), big * sin(a), thick / 2)]
        k.cut.brush = stone * (0.72 if foot.afar else 0.70 + 0.12 * sin(5 * a))
        k.cut.face(p, f.way(cos(a), sin(a), 0), [(a * big, 0), (b * big, 0), (b * big, thick), (a * big, thick)])
    for e in (-1, 1):
        k.cut.brush = stone * 1.08
        k.cut.face([f.at(big * cos(a), big * sin(a), e * thick / 2) for a in turn[:-1]], f.z * e, [(big * cos(a), big * sin(a)) for a in turn[:-1]])
        k.plain(k.oak, f, (-0.17, 0.17), (-0.17, 0.17), tuple(sorted((e * thick / 2, e * (thick / 2 + 0.07)))), wood * 0.8, spread=0)
    foot.stops(k, Side(c, way, side), (0.0, 4.85), (-0.95, 0.95), 1.6)
    k.beam(c + UP * 1.08 - way * 0.35, spot(4.55, at, 1.13), 0.16, 0.18, wood * 1.15, chip=chip, cut=0 if foot.afar else 1.5)
    if not foot.afar:
        yoke(k, spot(4.35, at, 1.06), way, side, wood)
        # Where it goes, the ground is worn into a ring. It lies on what the plan has there, which is the yard of the tanners.
        from parish import EARTH, laid

        def worn(q, t):
            a, b = u + q * cos(t), d + q * sin(t)
            p = s.at(a, 0, b)
            return s.at(a, foot.under_side(s, a, b) + laid(*(p[[0, 2]] + foot.middle)) - EARTH + 0.018, b)

        for q0, q1, tone in ((3.15, 3.55, 0.80), (3.55, 4.45, 0.55), (4.45, 4.85, 0.80)):
            for i in range(28):
                a, b = 2 * pi * i / 28, 2 * pi * (i + 1) / 28
                p = [(q0, a), (q1, a), (q1, b), (q0, b)]
                k.dark.brush = wares.colour(vec(0.085, 0.064, 0.044) * tone * r.uniform(0.9, 1.1))
                k.dark.quad(*(worn(q, t) for q, t in p), normal=UP)
        # What has been ground, in tubs and sacks, and a shovel.
        for a, b, w in ((u - 0.95, d + 5.75, 0.42), (u - 0.02, d + 5.85, 0.36)):
            h = s.frame(a, foot.under_side(s, a, b), b)
            k.barrel(h, w, 0.66, GREY * 1.25, wares.colour(GROUND_BARK) * vec(0.26, 0.27, 0.30), n=12, solid=False)
        a, b = u - 1.52, d + 5.95
        low = foot.under_side(s, a, b)
        k.pole(s.at(a, low + 0.05, b), s.at(u - 1.18, low + 1.28, d + 5.72), 0.020, SPLIT * 0.75, n=5)
        k.plain(k.oak, s.frame(a, low, b), (-0.11, 0.11), (0.0, 0.30), (-0.014, 0.014), GREY * 1.1)
        foot.stops(k, s, (u - 1.78, u + 0.45), (d + 5.25, d + 6.25), 1.35)
        for a, b, t in ((u + 0.78, d + 5.72, 8), (u + 1.45, d + 5.85, -12), (u + 1.10, d + 5.75, 30)):
            h = s.frame(a, foot.under_side(s, a, b) + (0.40 if t == 30 else 0.0), b).on(turn=t)
            wares.sack(k, h, (0.72, 0.42, 0.55), SACKING * 0.62, r, n=9, m=4)
        foot.stops(k, s, (u + 0.35, u + 1.90), (d + 5.35, d + 6.25), 0.95)


def yoke(k, p, way, side, wood):
    """A yoke for two, hung over the end of the beam by its strap."""
    q = p - UP * 0.42
    line_ = [q + side * x + UP * (0.10 * cos(x * 5.2) - 0.02) for x in np.linspace(-0.78, 0.78, 9)]
    for a, b in zip(line_, line_[1:]):
        k.beam(a, b, 0.13, 0.15, wood * 1.35, chip=0, ends=False)
    k.rope([q + UP * 0.12, p + UP * 0.22, q + UP * 0.12 + way * 0.05], 0.022, vec(0.34, 0.22, 0.14), n=5)
    for c in (-0.48, 0.48):
        bow = [q + side * (c + 0.19 * cos(t)) + UP * (-0.06 - 0.52 * sin(t)) for t in np.linspace(0, pi, 9)]
        for a, b in zip(bow, bow[1:]):
            k.pole(a, b, 0.021, wood * 1.5, n=5, thin=1.0, ends=False)


def half_round(k, a, b, size, out, tone):
    """The outer half of a round piece: what one sees of it in a pile."""
    k.tint(k.oak, tone, 0.10)
    axis, long = unit(b - a), float(np.linalg.norm(b - a))
    up = unit(np.cross(out, axis))
    rim = [out * cos(t) * size + up * sin(t) * size for t in (-1.35, -0.45, 0.45, 1.35)]
    for i, (p, q) in enumerate(zip(rim, rim[1:])):
        k.oak.face([a + p, b + p, b + q, a + q], p + q, [(0.08 * i, 0), (0.08 * i, -long), (0.08 * i + 0.08, -long), (0.08 * i + 0.08, 0)], [p, p, q, q])


def ridge(k, s, u, mid, top, half, rise, r, tone, thick=0.27):
    """The boards along the ridge of a roof of straw whose halves meet at `top`, and the straw under them. Between the halves, which are so thick,
    there is a notch, and through that one would see the sky from the gable."""
    from wallfoot import THATCH

    slant = float(np.hypot(half, rise))
    sin_, cos_ = rise / slant, half / slant
    peak = top + thick / cos_
    for way in (1, -1):
        down, up = s.out * way * cos_ - UP * sin_, s.out * way * sin_ + UP * cos_
        a, b = (s.at(e, peak, mid) + down * 0.13 + up * 0.035 for e in (u[0] - 0.05, u[1] + 0.05))
        k.beam(a, b, 0.30, 0.09, tone * r.uniform(0.9, 1.1), up=up, chip=0.01, cut=2.6)
    for e, way in ((u[0] - 0.004, -1), (u[1] + 0.004, 1)):
        k.oak.brush, k.oak.shift = THATCH * 0.70, np.zeros(2)
        ring = [(mid, top - 0.03), (mid + thick * sin_ + 0.02, top + thick * cos_ - 0.02), (mid, peak + 0.02), (mid - thick * sin_ - 0.02, top + thick * cos_ - 0.02)]
        k.oak.face([s.at(e, y, x) for x, y in ring], s.along * way, [(x, -y) for x, y in ring])


def rick(k, foot, u, d, high, r, legs=1.10, show=(-1, 1)):
    """Bark in long curled pieces, stacked under straw. It stands on stones, for they know the river here."""
    from wallfoot import thatch, THATCH

    s = foot.side()
    g = foot.spans(s, u, d)[1]
    # As far as its eaves, which are lower than a tall person.
    foot.stops(k, s, (u[0] - 0.45, u[1] + 0.45), (d[0] - 0.55, d[1] + 0.55), legs + high + 0.9)
    wood = OAKEN * 0.8
    mid, floor = (d[0] + d[1]) / 2, g + legs
    for a in np.linspace(u[0] + 0.45, u[1] - 0.45, 4):
        for b in (d[0] + 0.40, d[1] - 0.40):
            low = foot.under_side(s, a, b)
            f = s.frame(a, low, b)
            if foot.afar:
                k.plain(k.cut, f, (-0.16, 0.16), (-0.1, floor - low), (-0.16, 0.16), CUT * 0.8, skip="ud", spread=0)
                continue
            # A pillar and its hat, that no rat gets round.
            k.lathe(k.cut, f, [(0.20, -0.2), (0.13, floor - low - 0.18)], 6)
            k.tint(k.cut, CUT * r.uniform(0.75, 0.95), 0.05)
            k.lathe(k.cut, f, [(0.12, floor - low - 0.20), (0.31, floor - low - 0.17), (0.26, floor - low - 0.01)], 8)
    for b in (d[0] + 0.40, d[1] - 0.40):
        k.beam(s.at(u[0], floor + 0.07, b), s.at(u[1], floor + 0.07, b), 0.17, 0.18, wood, chip=0 if foot.afar else 0.015)
    y0, y1 = floor + 0.17, floor + 0.17 + high
    if foot.afar:
        k.plain(k.oak, s.frame(), (u[0] + 0.05, u[1] - 0.05), (y0, y1), d, RAW_BARK * 0.62, spread=0)
    else:
        k.plain(k.oak, s.frame(), (u[0] + 0.12, u[1] - 0.12), (y0, y1), (d[0] + 0.12, d[1] - 0.12), RAW_BARK * 0.30, skip="d", spread=0)
        for b, way in ((d[1] - 0.08, 1), (d[0] + 0.08, -1)):
            y = y0 + 0.07
            while y < y1:
                a = u[0] + r.uniform(-0.05, 0.10)
                while a < u[1] - 0.2:
                    e = min(a + (r.uniform(1.2, 2.6) if way > 0 else 9.0), u[1] + 0.06)
                    size = r.uniform(0.075, 0.115)
                    p, q = s.at(a, y + r.uniform(-0.02, 0.02), b + way * r.uniform(-0.03, 0.05)), s.at(e - 0.02, y + r.uniform(-0.03, 0.03), b + way * r.uniform(-0.03, 0.05))
                    half_round(k, p, q, size, s.out * way, RAW_BARK * r.choice([0.6, 0.85, 1.0, 1.25]))
                    a = e
                y += 0.165
        for a, way in ((u[0] + 0.08, -1), (u[1] - 0.08, 1)):
            # Their ends, curled in on themselves. Between two ricks nobody stands.
            fine = way in show
            y = y0 + 0.09
            while y < y1:
                b = d[0] + 0.15
                while b < d[1] - 0.1:
                    # No two are as wide, and none lies quite where the one under it would have it.
                    f = cross(s, a, way).frame(b + (0.10 if int(round((y - y0) / 0.19)) % 2 else 0.0) + r.uniform(-0.025, 0.025), y + r.uniform(-0.028, 0.028), r.uniform(-0.05, 0.06))
                    q, w = r.uniform(0.070, 0.122) * (1.0 if fine else 1.45), r.uniform(0, 6)
                    k.oak.brush = RAW_BARK * r.uniform(0.62, 1.45) * vec(1.0, r.uniform(0.94, 1.02), r.uniform(0.85, 1.05))
                    k.oak.face([f.at(q * cos(w + t), q * sin(w + t), 0.03) for t in np.linspace(0, 2 * pi, 7)[:-1]], f.z, [(0.1 * cos(t), 0.1 * sin(t)) for t in np.linspace(0, 2 * pi, 7)[:-1]])
                    # The hollow of it, and where it does not quite close.
                    k.oak.brush = RAW_BARK * r.uniform(0.12, 0.30)
                    if fine:
                        thin, wide_ = r.uniform(0.62, 0.84), r.uniform(0.80, 1.04)
                        k.oak.face([f.at(q * e * cos(w + t), q * e * sin(w + t), 0.034) for e, t in ((thin, 0.5), (thin * 1.06, 1.9), (thin * 0.92, 3.3), (wide_, 4.8), (1.03, 5.7))], f.z, [(0, 0)] * 5)
                    b += 0.215 if fine else 0.34
                y += 0.19 if fine else 0.27
    # Straw over it, down over both its long sides.
    top, over = y1 + 0.95, 0.42
    for b, way in ((d[1], 1), (d[0], -1)):
        ring = [s.at(u[0] - 0.3, y1 - 0.18, b + way * over), s.at(u[1] + 0.3, y1 - 0.18, b + way * over), s.at(u[1] + 0.3, top, mid), s.at(u[0] - 0.3, top, mid)]
        if foot.afar:
            # The straw lies on what this ring tells, a hand and a half thick.
            plain_roof(k, *(q + UP * 0.26 for q in ring), THATCH * 0.92, 0.26)
        else:
            thatch(k, *ring, r, 1.0)
    if not foot.afar:
        ridge(k, s, (u[0] - 0.3, u[1] + 0.3), mid, top, d[1] + over - mid, top - y1 + 0.18, r, OAKEN * 1.1)
    foot.dry(s, (u[0] - 0.3, u[1] + 0.3), (d[0] - over, d[1] + over), (y1 + top) / 2)
    for a, way in ((u[0] - 0.05, -1), (u[1] + 0.05, 1)):
        t = cross(s, a, way)
        k.oak.brush, k.oak.shift = THATCH * 0.55, np.zeros(2)
        k.oak.face([t.at(d[0], y1 - 0.1, 0), t.at(d[1], y1 - 0.1, 0), t.at(mid, top, 0)], t.out, [(0, 0), (3, 0), (1.5, 1)])


@place("wall_bark", 4)
def bark(k, foot, r):
    bark_mill(k, foot, r)
    rick(k, foot, (247.0, 253.0), (1.7, 5.0), 1.15, r, show=(-1,))
    rick(k, foot, (254.7, 261.0), (1.7, 5.0), 1.30, r, show=(1,))
    rick(k, foot, (220.6, 227.0), (11.6, 16.6), 1.35, r, show=(-1,))
    rick(k, foot, (228.8, 235.0), (11.6, 16.6), 0.95, r, show=(1,))
    buttress(k, foot, 203.1, r, time="old")


# 4. Shoring, and what was agreed about it.


RUDDLE, RINGS = vec(0.150, 0.036, 0.022), ((0.95, 1.11), (1.18, 1.23))
SHORES = ((475.8, "omb_i0319", 4.55, 3), (478.1, "omb_i0319", 4.70, 5), (480.9, "omb_i0319", 4.50, 2), (502.4, "omb_f0252", 4.65, 5), (505.7, "omb_f0252", 4.50, 4))


def house_face(foot, u, name):
    """How far from the city wall the nearest wall of a house is, at a place along it."""
    import json
    from pathlib import Path

    plan = json.loads((Path(__file__).resolve().parents[2] / "lore/places/ombreval_buildings.json").read_text())
    ring = np.array(next(b["polygon"] for b in plan["buildings"] if b["id"] == name), float)
    o, x, z = (np.array(foot.xz(*at)) for at in ((0, 0), (1, 0), (0, 1)))
    ring = np.stack([(ring - o) @ (x - o), (ring - o) @ (z - o)], 1)
    hits = [a[1] + (b[1] - a[1]) * (u - a[0]) / (b[0] - a[0]) for a, b in zip(ring, np.roll(ring, -1, 0)) if (a[0] - u) * (b[0] - u) < 0]
    return min(hits)


def agreement(k, foot, f, n, r):
    """What was agreed, on a small board under a roof of its own, and a new board for every time that it was put off."""
    wood = GREY * 1.35
    if foot.afar:
        k.plain(k.oak, f, (-0.24, 0.24), (-0.20 * n, 0.12), (0.0, 0.05), wood, spread=0)
        return
    for i in range(n):
        # The first is grey, and the last is as good as new.
        t = i / max(n - 1, 1)
        g = f.on(r.uniform(-0.02, 0.02), -0.205 * (i + 1), 0.0, roll=r.uniform(-4, 4))
        k.plain(k.oak, g, (-0.20, 0.20), (0.0, 0.185), (0.0, 0.022), GREY * (1 - t) * 1.2 + SPLIT * t * 1.05, spread=0.03)
        for j in range(3):
            k.plain(k.cloth, g, (-0.15, 0.15 - 0.07 * ((i + j) % 3)), (0.135 - 0.045 * j, 0.148 - 0.045 * j), (0.0, 0.024), vec(0.13, 0.12, 0.13), skip="lrudb", spread=0)
        k.tint(k.dark, wares.colour(RUDDLE), 0.0)
        k.dark.face([g.at(0.13 + 0.030 * cos(w), 0.045 + 0.030 * sin(w), 0.025) for w in np.linspace(0, 2 * pi, 7)[:-1]], g.z, [(0, 0)] * 6)
    for z, y0, y1 in ((0.20, 0.05, 0.17), (-0.06, 0.05, 0.17)):
        k.oak.brush = wood * 0.9
        p = [f.at(-0.30, y0, z), f.at(0.30, y0, z), f.at(0.30, y1, 0.07), f.at(-0.30, y1, 0.07)]
        k.oak.quad(*p, normal=f.way(0, 1, np.sign(z - 0.07)))
        k.oak.brush = wood * 0.4
        k.oak.quad(*(q - UP * 0.015 for q in p), normal=-f.way(0, 1, np.sign(z - 0.07)))


def prop(k, foot, u, house, high, n, r):
    """A timber between the city wall and a house that has begun to lean, over the heads of all who pass. The two rings are the mark of Ede Nett, on all
    that is lent out from that yard."""
    end = house_face(foot, u, house)
    g = foot.spans(foot.side(), (u - 0.2, u + 0.2), (0.2, end - 0.2))[1]
    a, b = foot.p(u, 0.0, 0.0), foot.p(u, end, 0.0)
    a, b = vec(a[0], g + high, a[2]), vec(b[0], g + high - 0.05, b[2])
    # Each has a colour of its own, the same from near and from far.
    way, wood, chip = unit(b - a), OAKEN * np.random.default_rng(int(u * 10)).uniform(0.95, 1.25), 0 if foot.afar else 0.02
    side = np.cross(UP, way)
    k.beam(a, b, 0.21, 0.25, wood, chip=chip, cut=0 if foot.afar else 1.9)
    for e, out in ((a, way), (b, -way)):
        k.beam(e + out * 0.05 - UP * 1.05, e + out * 0.05 + UP * 1.05, 0.30, 0.09, wood * 0.8, up=out, chip=0)
    for e, out in ((a, way), (b, -way)):
        for y in (0.88, -0.80):
            if y < 0 and foot.afar:
                continue
            k.beam(e + out * 0.10 + UP * y, e + out * 1.25 + UP * np.sign(y) * 0.12, 0.13, 0.15, wood * 0.9, up=side, chip=0, ends=False)
    if foot.afar:
        return
    # Wedges, and the mark: the same two rings as on the poles in the field to the west (`scripts/west/poles.py`).
    for y in (0.17, -0.19):
        k.beam(b - way * 0.13 + UP * y - side * 0.24, b - way * 0.13 + UP * y + side * 0.24, 0.13, 0.05, SPLIT * 0.9, chip=0)
    f = Side(a, way, side).frame()
    for e0, e1 in RINGS:
        k.plain(k.dark, f, (e0 + 0.45, e1 + 0.45), (-0.129, 0.129), (-0.109, 0.109), wares.colour(RUDDLE) * r.uniform(0.85, 1.1), skip="lr", spread=0)
    middle = a + (b - a) * 0.52 - UP * 0.10
    for out in (1, -1):
        h = Side(middle + side * out * 0.112, way * out, side * out).frame()
        agreement(k, foot, h, n, np.random.default_rng(n))


@place("wall_shores", 6)
def shores(k, foot, r):
    for u, house, high, n in SHORES:
        prop(k, foot, u, house, high, n, r)
    free_shed(k, foot, (457.1, 464.1), (8.4, 11.4), 3.3, "boards", r, filled("casks", share=0.7))
    lumber(k, foot, (531.1, 540.1), (1.2, 2.8), 1.3, r)


# 5. The dry room of Renn.


BOAT = (136.5, 148.5), (7.8, 11.4)
PITCH = vec(0.62, 0.55, 0.50)
SIGNS = dict(
    arrow=[((-0.36, 0), (0.34, 0)), ((0.34, 0), (0.14, 0.11)), ((0.34, 0), (0.14, -0.11))], cross=[((-0.17, 0.14), (0.17, -0.14)), ((-0.17, -0.14), (0.17, 0.14))],
    fork=[((-0.3, 0), (0.05, 0)), ((0.05, 0), (0.28, 0.12)), ((0.05, 0), (0.28, -0.12)), ((0.05, 0), (0.30, 0))], ladder=[((-0.25, 0.08), (0.25, 0.08)), ((-0.25, -0.08), (0.25, -0.08)), ((-0.1, 0.08), (-0.1, -0.08)), ((0.1, 0.08), (0.1, -0.08))],
    house=[((-0.14, -0.12), (-0.14, 0.03)), ((-0.14, 0.03), (0, 0.13)), ((0, 0.13), (0.14, 0.03)), ((0.14, 0.03), (0.14, -0.12))], three=[((-0.12, -0.12), (-0.12, 0.12)), ((0, -0.12), (0, 0.12)), ((0.12, -0.12), (0.12, 0.12))],
)


def sign(k, f, what, ink, size=1.0, wide=0.035):
    """A mark in paint on a plane: along X and Y of a frame, seen from Z."""
    k.cloth.brush, k.cloth.shift = np.asarray(ink, float), np.zeros(2)
    for a, b in SIGNS[what]:
        a, b = np.array(a) * size, np.array(b) * size
        w = np.array((-(b - a)[1], (b - a)[0])) / np.linalg.norm(b - a) * wide * size / 2
        k.cloth.face([f.at(*p, 0.004) for p in (a - w, b - w, b + w, a + w)], f.z, [(0, 0), (0.1, 0), (0.1, 0.03), (0, 0.03)])


def boat(k, foot, r):
    """A river boat, keel up on eight legs. Half the floor is laid. Each of its boards came off something that belonged to somebody else."""
    s, (u, d) = foot.side(), BOAT
    g = foot.spans(s, u, d)[1]
    foot.stops(k, s, (u[0] - 0.15, u[1] + 0.15), (d[0] - 0.25, d[1] + 0.30), 4.9)
    floor, rim, deep, mid, long = g + 2.15, g + 2.95, 1.55, sum(d) / 2, (u[1] - u[0]) / 2
    c, wood, chip = sum(u) / 2, OAKEN * 0.95, 0 if foot.afar else 0.015
    half = lambda t: 1.74 * max(1 - abs(t) ** 2.6, 0.0) ** 0.72
    low = lambda t: rim - 0.34 * t * t
    top = lambda t: rim + deep * (1 - 0.34 * abs(t) ** 3.2)
    at = lambda t, q, side, out=0.0: s.at(c + t * long * (1 - 0.035 * sin(pi / 2 * q) * (abs(t) > 0.99)), low(t) + (top(t) - low(t)) * sin(pi / 2 * q) ** 0.92 + out * 0.6 * q, mid + side * (half(t) * max(cos(pi / 2 * q), 0.0) ** 0.85 + out))
    n, m = (4, 2) if foot.afar else (12, 7)
    ts = np.array((-1.0, -0.8, -0.35, 0.35, 0.8, 1.0)) if foot.afar else np.linspace(-1, 1, n + 1)
    for side in (-1, 1):
        for j in range(m):
            new = r.random() < 0.12 and not foot.afar
            tone = PITCH * (r.uniform(0.80, 1.15) if not foot.afar else 0.95) if not new else SPLIT * 0.75
            shift = r.uniform(0, 1, 2)
            for t0, t1 in zip(ts, ts[1:]):
                q0, q1 = j / m, min((j + 1) / m, 0.995)
                p = [at(t0, q0, side, 0.0), at(t1, q0, side, 0.0), at(t1, q1, side, 0.032), at(t0, q1, side, 0.032)]
                way = unit(np.cross(p[1] - p[0], p[3] - p[0]) + 1e-9)
                want = s.out * side + UP * (0.2 + q0)
                k.oak.brush, k.oak.shift = tone, shift
                k.oak.face(p, way if way @ want > 0 else -way, [((t0 + 1) * long * 0.02, (t0 + 1) * long), ((t0 + 1) * long * 0.02, (t1 + 1) * long), (0.25, (t1 + 1) * long), (0.25, (t0 + 1) * long)])
                if foot.afar or j == m - 1:
                    continue
                # The edge of each strake stands out over the next.
                k.oak.brush = tone * 0.5
                k.oak.face([p[3], p[2], at(t1, q1, side, 0.0), at(t0, q1, side, 0.0)], UP * 0.8 + s.out * side * 0.3, [(0, 0), (0, 1), (0.03, 1), (0.03, 0)])
        # Its inside, dark, with a few ribs.
        for t0, t1 in zip(ts, ts[1:]):
            for q0, q1 in ((0.0, 0.35), (0.35, 0.7), (0.7, 0.99)):
                p = [at(t0, q0, side, -0.03), at(t1, q0, side, -0.03), at(t1, q1, side, -0.03), at(t0, q1, side, -0.03)]
                k.oak.brush, k.oak.shift = PITCH * 0.42, np.zeros(2)
                way = unit(np.cross(p[1] - p[0], p[3] - p[0]) + 1e-9)
                k.oak.face(p, way if way @ (s.out * side + UP * 0.4) < 0 else -way, [(q0, t0 * long), (q0, t1 * long), (q1, t1 * long), (q1, t0 * long)])
        # The gunwale.
        for t0, t1 in zip(ts, ts[1:]):
            k.beam(at(t0, 0.0, side, 0.015), at(t1, 0.0, side, 0.015), 0.09, 0.12, wood * 0.8, chip=0, ends=False)
    for t0, t1 in zip(ts, ts[1:]):
        k.beam(s.at(c + t0 * long, top(t0) + 0.05, mid), s.at(c + t1 * long, top(t1) + 0.05, mid), 0.11, 0.17, wood * 0.75, chip=0, ends=False)
    for t in (-1, 1):
        k.beam(s.at(c + t * long, low(t) - 0.22, mid), s.at(c + t * (long - 0.06), top(t) + 0.12, mid), 0.12, 0.16, wood * 0.75, up=s.out, chip=0)
    # The legs, two plates, and what the floor lies on.
    legs = [c + x for x in (-4.5, -1.5, 1.5, 4.5)]
    for a in legs:
        for e in (-1, 1):
            b = mid + e * 1.36
            k.pole(s.at(a, foot.under_side(s, a, b) - 0.3, b), s.at(a, low((a - c) / long) + 0.10, mid + e * (half((a - c) / long) - 0.12)), 0.105, BARK * 1.7, n=4 if foot.afar else 7, thin=0.85, ends=False)
        k.beam(s.at(a, floor - 0.13, mid - 1.62), s.at(a, floor - 0.13, mid + 1.62), 0.13, 0.16, wood * 0.8, chip=0)
    for e in (-1.36, 1.36):
        k.beam(s.at(u[0] + 0.9, floor - 0.04, mid + e), s.at(u[1] - 0.9, floor - 0.04, mid + e), 0.12, 0.10, wood * 0.85, chip=0)
    # The floor. From below one reads whose they were.
    a, i, names_ = u[0] + 1.0, 0, list(SIGNS)
    # Their paint has been in the river and in the sun.
    dyes = (vec(0.95, 0.42, 0.32), SPLIT * 0.8, vec(0.50, 0.66, 0.92), GREY * 1.5, SPLIT * 1.1, WHITE * 0.32, GREY * 0.9, vec(0.62, 0.82, 0.52), vec(0.72, 0.36, 0.28), OAKEN * 1.3)
    if foot.afar:
        k.plain(k.oak, s.frame(), (a, c + 0.4), (floor, floor + 0.05), (mid - 1.5, mid + 1.5), GREY * 1.1, spread=0)
    while a < c + 0.3 and not foot.afar:
        wide = r.uniform(0.20, 0.42)
        reach = r.uniform(1.45, 1.85), r.uniform(1.45, 1.95)
        f = s.frame(a, floor, mid)
        k.plain(k.oak, f, (0.0, wide - 0.015), (0.01, 0.045 + r.uniform(0, 0.02)), (-reach[0], reach[1]), dyes[i % len(dyes)], grain=1, spread=0.05)
        if i % 5 != 3:
            # On its underside, and it reads out from under the boat.
            h = Side(s.at(a + wide / 2, floor + 0.006, mid + 0.75 - 0.5 * (i % 3)), s.out, -UP).frame()
            h.y, h.z = s.along * 1.0, -UP
            sign(k, h, names_[i % len(names_)], WHITE * 0.55 if i % 2 else vec(0.16, 0.13, 0.13), min(1.0, wide / 0.30))
        a, i = a + wide, i + 1
    # Those that are not laid yet stand against a leg.
    for x, dye in ((0.0, dyes[7]), (0.32, dyes[0]), (0.62, dyes[3])):
        p = legs[3] - 0.9 + x
        k.beam(s.at(p, foot.under_side(s, p, mid + 1.95) + 0.02, mid + 1.72), s.at(p + 0.1, floor + 0.55, mid + 1.47), 0.26, 0.035, dye, up=s.out, chip=0, ends=not foot.afar)
    if not foot.afar:
        k.ladder(s.at(c + 0.75, foot.under_side(s, c + 0.75, mid + 2.05), mid + 2.05), s.at(c + 0.75, floor + 0.75, mid + 1.25), 0.46, GREY * 1.5)
        for t in (-0.55, -0.2, 0.2, 0.55):
            for side in (-1, 1):
                rib = [at(t, q, side, -0.06) for q in (0.0, 0.4, 0.8, 0.99)]
                for p, q in zip(rib, rib[1:]):
                    k.beam(p, q, 0.07, 0.07, wood * 0.6, up=s.along, chip=0, ends=False)
    # And something large, that nobody has asked about.
    covered(k, foot, s, (u[0] + 1.3, c - 0.7), (mid - 1.15, mid + 1.15), 1.42, r, floor + 0.05)


@place("wall_boat", 4)
def bank(k, foot, r):
    boat(k, foot, r)
    buttress(k, foot, 122.1, r, time="hammering")


# 6. Saddles of those who came in by the Wool Gate.


# The lane turns round a tower to the south of it, and comes close to the corner of the roof.
RAIL, BARE = (345.4, 362.4), (366.1, 384.1)
STRIPES = ("MADDER", "WOAD", "UNDYED")


def saddle(k, foot, f, dyes, r):
    """A pack saddle over a rail that runs along X: a striped blanket, two boards and two crosses of wood."""
    path = [(-0.47, -0.52), (-0.33, -0.06), (0.0, 0.12), (0.33, -0.06), (0.47, -0.52)]
    wide, n = 0.92, 1 if foot.afar else 6
    for i in range(n):
        x0, x1 = -wide / 2 + wide * i / n, -wide / 2 + wide * (i + 1) / n
        k.cloth.brush, k.cloth.shift = np.asarray(dyes[i % len(dyes)], float) * (1.0 if foot.afar else r.uniform(0.85, 1.1)), np.zeros(2)
        for (z0, y0), (z1, y1) in zip(path, path[1:]):
            k.cloth.face([f.at(x0, y0, z0), f.at(x1, y0, z0), f.at(x1, y1, z1), f.at(x0, y1, z1)], f.way(0, abs(z1 - z0) + 0.1, (z0 + z1)), [(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
    if foot.afar:
        return
    wood = OAKEN * r.uniform(1.35, 2.0)
    for z in (-1, 1):
        k.beam(f.at(-0.34, 0.005, z * 0.30), f.at(0.34, 0.005, z * 0.30), 0.035, 0.20, wood, up=f.way(0, 0.85, -z * 0.5), chip=0)
    for x in (-0.24, 0.24):
        for z in (-1, 1):
            k.beam(f.at(x, -0.06, z * 0.36), f.at(x + 0.03 * z, 0.47, -z * 0.15), 0.055, 0.07, wood * 0.9, up=f.x, chip=0)


def halter(k, p, out, r, dye):
    """A halter on its hook, with bells."""
    side = np.cross(UP, out)
    k.pole(p - out * 0.16, p + UP * 0.03, 0.012, RUST, k.iron, n=4, thin=1.0)
    loop = [p + side * x - UP * y for x, y in ((0.0, 0.0), (-0.13, 0.22), (-0.10, 0.52), (0.09, 0.55), (0.13, 0.24), (0.0, 0.0))]
    k.rope(loop, 0.016, dye, n=3)
    k.rope([loop[1], loop[4]], 0.014, dye, n=3)
    for i in (2, 3):
        b = Side(loop[i] - UP * 0.075, side, out).frame()
        k.tint(k.dark, wares.colour((0.270, 0.171, 0.054)), 0.1)
        k.lathe(k.dark, b, [(0.047, 0.0), (0.040, 0.055), (0.0, 0.075)], 6)


@place("wall_saddles", 6)
def saddles(k, foot, r):
    """A long low roof with a saddle for every beast that is in the city. There is a hook for each of them with its halter, and a stroke over it for
    every journey. Under one halter the rail is bare: that beast did not come back. All that one reads is on the side of the city wall, for the lane goes there: on the other
    side, in the city that climbs, there is the rail of a terrace."""
    from parish import PLASTER
    from wallfoot import MADDER, THATCH, WOAD, thatch

    s, (d0, d1), high = foot.side(), (6.6, 9.4), 2.95
    g = foot.spans(s, RAIL, (d0, d1))[1]
    # In the shade of the roof the timber has to be paler than what stands in the open.
    wood, mid, bays = OAKEN * 1.75, (d0 + d1) / 2, 5
    white, red, blue = vec(1.55, 2.0, 3.6), MADDER / vec(0.37, 0.25, 0.10) if MADDER.max() < 0.6 else MADDER, WOAD / vec(0.37, 0.25, 0.10) if WOAD.max() < 0.6 else WOAD
    for i in range(bays + 1):
        a = RAIL[0] + 0.3 + (RAIL[1] - RAIL[0] - 0.6) * i / bays
        for d, y in ((d0 + 0.15, high - 0.30), (d1 - 0.15, high - 0.30)):
            k.beam(s.at(a, foot.under_side(s, a, d) - 0.3, d), s.at(a, g + y, d), 0.17, 0.17, wood, up=s.out, chip=0 if foot.afar else 0.015, ends=False)
        k.beam(s.at(a, g + high - 0.38, d0), s.at(a, g + high - 0.38, d1), 0.12, 0.15, wood * 0.8, chip=0)
    for d in (d0 + 0.15, d1 - 0.15):
        k.beam(s.at(RAIL[0], g + high - 0.24, d), s.at(RAIL[1], g + high - 0.24, d), 0.15, 0.16, wood * 0.9, chip=0, cut=0 if foot.afar else 2.6)
    top = g + high + 0.75
    for d, over in ((d1, 0.42), (d0, -0.42)):
        ring = [s.at(RAIL[0] - 0.25, g + high - 0.27, d + over), s.at(RAIL[1] + 0.25, g + high - 0.27, d + over), s.at(RAIL[1] + 0.25, top, mid), s.at(RAIL[0] - 0.25, top, mid)]
        if foot.afar:
            plain_roof(k, *(q + UP * 0.26 for q in ring), THATCH * 0.83, 0.26)
        else:
            thatch(k, *ring, r, 0.9)
    if not foot.afar:
        ridge(k, s, (RAIL[0] - 0.25, RAIL[1] + 0.25), mid, top, (d1 - d0) / 2 + 0.42, top - g - high + 0.27, r, wood * 0.8)
    foot.dry(s, (RAIL[0] - 0.25, RAIL[1] + 0.25), (d0 - 0.42, d1 + 0.42), g + high + 0.25)
    foot.stops(k, s, RAIL, (d0, d1), 2.9)
    # Under the straw there are reeds, side by side and still yellow, for one sees them from the lane and not the straw.
    under = np.linspace(*RAIL, 2 if foot.afar else 2 * bays + 1)
    for a, b in zip(under, under[1:]):
        for e, way in ((d0, 1), (d1, -1)):
            k.oak.brush, k.oak.shift = vec(0.205, 0.142, 0.070) / OAK_IS * (1.6 if foot.afar else r.uniform(1.45, 1.75)), np.zeros(2) if foot.afar else r.uniform(0, 1, 2)
            y = lambda d: g + high - 0.30 + (top - g - high + 0.24) * (d - e - way * -0.42) * way / ((d1 - d0) / 2 + 0.42)
            k.oak.quad(s.at(a, y(e), e), s.at(b, y(e), e), s.at(b, y(mid), mid), s.at(a, y(mid), mid), normal=-UP)
    # The rail, and the board with the hooks over it.
    k.pole(s.at(RAIL[0] + 0.3, g + 1.16, mid), s.at(RAIL[1] - 0.3, g + 1.16, mid), 0.12, BARK * 1.7, n=5 if foot.afar else 8, thin=0.95)
    for i in range(bays + 1):
        a = RAIL[0] + 0.3 + (RAIL[1] - RAIL[0] - 0.6) * i / bays
        k.beam(s.at(a, foot.under_side(s, a, mid) - 0.2, mid), s.at(a, g + 1.10, mid), 0.14, 0.14, wood * 0.85, up=s.out, chip=0, ends=False)
    if not foot.afar:
        # Limed, so that one can count the strokes on it.
        k.plain(k.oak, s.frame(0, g + 2.18, 0), (RAIL[0] + 0.3, RAIL[1] - 0.3), (0.0, 0.32), (mid - 0.02, mid + 0.02), SPLIT * 1.6)
        for a, b in zip(under, under[1:]):
            k.plaster.brush, k.plaster.shift = vec(0.52, 0.47, 0.37) / PLASTER * r.uniform(0.9, 1.05), np.zeros(2)
            k.plaster.quad(*(s.at(max(min(e, RAIL[1] - 0.32), RAIL[0] + 0.32), g + y, mid - 0.0205) for e, y in ((a, 2.19), (b, 2.19), (b, 2.49), (a, 2.49))), normal=-s.out)
        for i in range(bays + 1):
            a = RAIL[0] + 0.3 + (RAIL[1] - RAIL[0] - 0.6) * i / bays
            k.beam(s.at(a, g + 1.2, mid), s.at(a, g + high + 0.4, mid), 0.11, 0.11, wood * 0.8, up=s.out, chip=0, ends=False)
    else:
        for way in (1, -1):
            k.plaster.brush, k.plaster.shift = vec(0.48, 0.44, 0.35) / PLASTER, np.zeros(2)
            k.plaster.quad(*(s.at(e, g + y, mid + 0.02 * way) for e, y in ((RAIL[0] + 0.3, 2.18), (RAIL[1] - 0.3, 2.18), (RAIL[1] - 0.3, 2.50), (RAIL[0] + 0.3, 2.50))), normal=s.out * way)
    n, empty = 11, 7
    looks = ((red, white, red, blue, red, white), (blue, white, blue, white, blue, red), (white, red, white, red, white, blue), (red, blue, red, blue, red, white))
    for i in range(n):
        a = RAIL[0] + 1.15 + (RAIL[1] - RAIL[0] - 2.3) * i / (n - 1)
        if i != empty:
            f = s.frame(a, g + 1.29, mid)
            saddle(k, foot, f, looks[(i * 3) % 4] if not foot.afar else ((red * 9 + white * 8 + blue * 7) / 24 * 0.95,), r)
        if foot.afar:
            continue
        p = s.at(a, g + 2.22, mid - 0.18)
        halter(k, p, -s.out, r, (vec(0.62, 0.47, 0.30), vec(1.1, 0.28, 0.16), vec(0.30, 0.42, 0.55))[i % 3] * 1.7)
        for j in range(3 + (i * 5) % 6):
            k.plain(k.dark, s.frame(a + 0.27 - 0.078 * j, g + 2.29, mid - 0.0215), (-0.016, 0.016), (0.0, 0.17), (-0.002, 0.0), vec(0.25, 0.2, 0.17), skip="lrudf", spread=0)
    # A rail in the open, with the collars of those who draw.
    d = 7.6
    posts = np.linspace(BARE[0] + 0.3, BARE[1] - 0.3, 6)
    for a in posts:
        k.beam(s.at(a, foot.under_side(s, a, d) - 0.3, d), s.at(a, foot.under_side(s, a, d) + 1.62, d), 0.16, 0.16, wood, up=s.out, chip=0 if foot.afar else 0.015)
    for a, b in zip(posts, posts[1:]):
        k.pole(s.at(a - 0.15, foot.under_side(s, a, d) + 1.50, d - 0.12), s.at(b + 0.15, foot.under_side(s, b, d) + 1.50, d - 0.12), 0.07, BARK * 1.7, n=4 if foot.afar else 7, thin=0.95)
    foot.stops(k, s, BARE, (d - 0.45, d + 0.35), 1.95)
    for i in range(13):
        a = BARE[0] + 1.0 + (BARE[1] - BARE[0] - 2.0) * i / 12 + (0.0 if foot.afar else r.uniform(-0.12, 0.12))
        if i in (4, 9):
            continue
        y, dye = foot.under_side(s, a, d) + 1.60, (OAKEN * 1.4, vec(0.95, 0.40, 0.28), GREY * 1.6)[i % 3]
        f = Side(s.at(a, 0, d - 0.24), -s.along, -s.out).frame(0, y, 0)
        if foot.afar:
            for way in (1, -1):
                far.flat(k.oak, Side(f.o, s.along, s.out * way), (-0.16, 0.16), (-0.74, 0.16), 0.03, dye * 0.8)
            continue
        for x in (-1, 1):
            bow = [f.at(x * w, h, 0.02) for w, h in ((0.05, 0.16), (0.17, 0.0), (0.25, -0.26), (0.20, -0.55), (0.06, -0.74))]
            for p, q in zip(bow, bow[1:]):
                k.beam(p, q, 0.075, 0.055, dye, up=f.z, chip=0, ends=False)
        k.rope([f.at(-0.10, 0.09, 0.03), f.at(0.10, 0.09, 0.03)], 0.018, vec(0.34, 0.22, 0.14), n=4)
        k.rope([f.at(-0.05, -0.74, 0.02), f.at(0.05, -0.74, 0.02), f.at(0.07, -1.0, 0.04)], 0.016, vec(0.34, 0.22, 0.14), n=3)
    # Beside the church there is a seat under a roof, and what the bell-ringer grows.
    free_shed(k, foot, (407.1, 415.1), (6.6, 9.2), 3.2, "shakes", r, bench, sides=("low", "boards"))
    fence(k, foot, [(418.1, 9.7), (418.1, 7.4), (425.6, 7.4), (425.6, 9.7)], "pales", 1.0, r=r, inside=-1)
    rows(k, foot, 418.6, (7.7, 9.7), ("leek", "cabbage", "kale", "leek", "cabbage"), r)


# 7. A house for a barrow.


HUT = (100.3, 103.9), (12.8, 15.6)


def barrow_house(k, foot, r):
    """The only barrow of the lane has a house of its own. Whoever built that measured the barrow without its shafts, so it stands with its wheels
    over the threshold. It has been mended five times, and never by the same hand."""
    s, (u, d), mid = foot.side(), HUT, sum(HUT[1]) / 2
    g = foot.spans(s, u, d)[1]
    wood, eaves, top = OAKEN * 1.05, g + 1.95, g + 2.95
    for e, way in ((d[0], -1), (d[1], 1)):
        t = Side(s.at(0, 0, e), s.along, s.out * way)
        planking(k, foot, t, u, lambda a: eaves + 0.05, r, wood)
        ring = [s.at(u[0] - 0.35, eaves - 0.16, e + way * 0.30), s.at(u[1] + 0.25, eaves - 0.16, e + way * 0.30), s.at(u[1] + 0.25, top, mid), s.at(u[0] - 0.35, top, mid)]
        if foot.afar:
            plain_roof(k, *ring, GREY * 1.45, 0.08)
        else:
            ROOFS["shakes"][0](k, *ring, r, 1.1)
    foot.dry(s, (u[0] - 0.35, u[1] + 0.25), (d[0] - 0.3, d[1] + 0.3), (eaves + top) / 2)
    planking(k, foot, cross(s, u[1], 1), d, lambda b: top - 0.1 - abs(b - mid) * (top - eaves) / 1.4, r, wood * 0.95)
    # Its eaves are so low that one would run into them, and there is no room for anybody in it.
    foot.stops(k, s, (u[0] - 0.42, u[1] + 0.35), (d[0] - 0.42, d[1] + 0.42), 3.1)
    for e in d:
        k.beam(s.at(u[0], foot.under_side(s, u[0], e) - 0.2, e), s.at(u[0], eaves + 0.05, e), 0.13, 0.13, wood * 0.8, up=s.out, chip=0, ends=False)
    k.beam(s.at(u[0], eaves + 0.02, d[0] + 0.06), s.at(u[0], eaves + 0.02, d[1] - 0.06), 0.12, 0.14, wood * 0.8, chip=0)
    for way in (-1, 1):
        k.beam(s.at(u[0], eaves + 0.08, mid + way * 1.3), s.at(u[0], top - 0.10, mid), 0.10, 0.12, wood * 0.8, up=s.along, chip=0, ends=False)
    # The barrow, with its shafts towards the street.
    a, b = u[0] + 0.02, mid
    f = Side(s.at(a, 0, b), -s.along, -s.out).frame(0, foot.under_side(s, a, b), 0)
    c = cart(k, foot, f, r, 0.52, 0.62, 2.3, OAKEN * 1.35, 1.35, -11.5)
    if not foot.afar:
        # One shaft is lashed and the other has a strap of iron, a board and a spoke are new, and one board is from somebody's door. What is on
        # a side is on that to the lane.
        k.lashing(c.at(1.55, 0.05, -0.291), c.x, 0.078, 0.20)
        k.plain(k.iron, c, (1.82, 1.98), (-0.020, 0.108), (0.228, 0.338), RUST)
        k.beam(c.at(-0.20, 0.62, -0.540), c.at(1.21, 0.62, -0.540), 0.035, 0.105, SPLIT * 1.15, chip=0)
        k.beam(f.at(0.02, 0.56, -0.655), f.at(-0.09, 1.00, -0.655), 0.060, 0.040, SPLIT * 1.25, up=f.z, chip=0)
        k.beam(c.at(-0.35, 0.42, -0.521), c.at(1.18, 0.42, -0.521), 0.035, 0.110, RED * 0.55, chip=0)
    foot.stops(k, s, (a - 2.65, a + 1.4), (b - 0.80, b + 0.80), 1.3)
    if not foot.afar:
        # A cloth hangs over the shaft.
        k.cloth.brush, k.cloth.shift = vec(0.62, 0.95, 2.1), np.zeros(2)
        for (y0, z0), (y1, z1), way in (((0.114, 0.236), (0.114, 0.348), c.y), ((0.114, 0.348), (-0.14, 0.362), c.z), ((0.114, 0.236), (-0.11, 0.224), -c.z)):
            k.cloth.quad(c.at(1.36, y0, z0), c.at(1.66, y0, z0), c.at(1.67, y1, z1), c.at(1.35, y1 - 0.02, z1), normal=way)
    # What did not get in, and has to be taken off first.
    for (a, b, w), what in (((98.6, 17.2, 1.6), "bales"), ((102.3, 17.4, 1.8), "crates")):
        h = s.frame(a, foot.under_side(s, a, b), b)
        if what == "bales":
            for x, y, z in ((-0.40, 0, 0), (0.42, 0, 0.05), (0.0, 0.50, 0)):
                bale(k, foot, h.on(x, y, z, turn=8 * x), (0.80, 0.52, 1.15), r, 1.0, 1)
        else:
            for x, y, z, high in ((-0.45, 0, 0, 0.62), (0.45, 0, 0.05, 0.55), (-0.35, 0.65, 0, 0.45)):
                if foot.afar:
                    k.plain(k.oak, h, (x - 0.4, x + 0.4), (y, y + high), (z - 0.4, z + 0.4), GREY * 0.75, spread=0)
                else:
                    wares.crate(k, h.on(x, y, z, turn=10 * x), (0.80, high, 0.80), r, "lid")
        foot.stops(k, s, (a - w / 2 - 0.05, a + w / 2 + 0.05), (b - 0.68, b + 0.68), 1.3)


@place("wall_barrow", 5)
def barrow(k, foot, r):
    barrow_house(k, foot, r)
    buttress(k, foot, 132.4, r, time="rains")
    over_lane(k, foot, 117.8, "omb_i0520", 116.3, r, hung="wash", seed=4)
    over_lane(k, foot, 122.7, "omb_i0520", 124.3, r, hung="wash", seed=8)


def planking(k, foot, t, u, top, r, tone):
    """Boards side by side, seen from both sides."""
    a = u[0]
    while a < u[1] - 0.02:
        b = u[1] if foot.afar else min(a + r.uniform(0.18, 0.30), u[1])
        b = u[1] if u[1] - b < 0.08 else b
        c = (a + b) / 2
        low = min(foot.under_side(t, e, 0.0) for e in (a, b)) - 0.05
        k.tint(k.oak, tone * (0.85 if foot.afar else r.choice([0.75, 0.92, 1.0, 1.18])), 0.0 if foot.afar else 0.06)
        peak = [(c, top(c))] if foot.afar and top(c) > max(top(a), top(b)) + 0.1 else []
        for way in (1, -1):
            ring = [(a + 0.004, low), (b - 0.004, low), (b - 0.004, top(b)), *peak, (a + 0.004, top(a))]
            at = [t.at(x, y, 0.02 * way) for x, y in ring]
            k.oak.face(at, t.out * way, [(x, -y) for x, y in ring], tones=[0.6, 0.6] + [1.0] * (len(ring) - 2), probes=far.probes(at, t.out * way) if foot.afar else None)
        a = b


# What stands between them, and belongs to those who live across the lane.


def free_shed(k, foot, u, d, high, roof, r, within=None, sides=("boards", "boards"), before="open"):
    """A shed that leans on nothing: where a tower stands out of the wall, the lane goes behind it."""
    s = foot.side(u[0], d[0], 0.0)
    wide = u[1] - u[0]
    planking(k, foot, Side(s.at(0, 0, 0.04), s.along, s.out), (0.0, wide), lambda a: foot.spans(s, (0.0, wide), (0.0, d[1] - d[0]))[1] + high - 0.05, r, GREY * 1.15)
    shed(k, foot, 0.0, wide, d[1] - d[0], back=high, front=high - 0.85, roof=roof, sides=sides, before=before, within=within, r=r, s=s)


def bench(k, foot, s, u, d, high, r):
    """A seat of one plank on two logs, and what is left of a game on it."""
    a, b, y = (u[0] + u[1]) / 2, d[1] - 0.9, max(foot.under_side(s, e, d[1] - 0.9) for e in u)
    k.beam(s.at(a - 1.5, y + 0.46, b), s.at(a + 1.5, y + 0.46, b), 0.32, 0.07, SPLIT * 0.7, chip=0)
    for x in (-1.2, 1.2):
        k.pole(s.at(a + x, foot.under_side(s, a + x, b) - 0.1, b), s.at(a + x, y + 0.43, b), 0.15, BARK * 1.6, n=4 if foot.afar else 7, thin=1.0)
    if not foot.afar:
        for i in range(5):
            f = s.frame(a - 0.5 + 0.13 * i + r.uniform(-0.03, 0.03), y + 0.497, b + r.uniform(-0.08, 0.08))
            k.lathe(k.oak, f, [(0.028, 0.0), (0.028, 0.02), (0.0, 0.02)], 6)


def over_lane(k, foot, u, house, end, r, hung="yarn", seed=3, high=4.3, out=1.75, dye=None):
    """A line from a house to a post by the wall. It stands so far `out` that its stay does not go into the wall, or close to the wall, which then
    holds the stay, where people have to get by."""
    d = house_face(foot, u, house)
    line(k, foot, foot.xz(u, d), (end, out), r, high=high, hung=hung, tall=4.6, seed=seed, dye=dye)


def limed_shed(k, foot, u, wide, deep, back, front, r, **more):
    """A shed whose first gable is limed. It is the first that one sees of it from the lane, and in the shade of the wall it would be black."""
    from parish import PLASTER

    s, g = shed(k, foot, u, wide, deep, back=back, front=front, sides=(None, "low"), r=r, **more)
    t, low = Side(s.at(u, 0, 0), s.out, -s.along), foot.spans(s, (u - 0.1, u + 0.1), (0.0, deep))[0]
    top = lambda d: g + back - (back - front) / (deep - 0.02) * (d - 0.02) - 0.08
    us = [0.05, deep] if foot.afar else [0.10, *np.cumsum(r.uniform(0.17, 0.27, 40)) + 0.10]
    for a, b in zip(us, us[1:]):
        b = min(b, deep - (0.0 if foot.afar else 0.08))
        if b - a < 0.05:
            break
        # Darker at the foot, where the wet gets into the boards.
        k.plaster.brush, k.plaster.shift = vec(0.55, 0.52, 0.45) / PLASTER * (0.76 if foot.afar else r.uniform(0.82, 1.06)), np.zeros(2) if foot.afar else r.uniform(0, 1, 2)
        k.oak.brush, k.oak.shift = GREY * 0.8, np.zeros(2)
        for kind, d, way in ((k.plaster, 0.028, 1), (k.oak, 0.0, -1)):
            ring = [(a + 0.005, low - 0.05), (b - 0.005, low - 0.05), (b - 0.005, top(b)), (a + 0.005, top(a))]
            p = [t.at(x, y, d) for x, y in ring]
            kind.face(p, t.out * way, [(x, -y) for x, y in ring], tones=[0.55, 0.55, 1.0, 1.0], probes=far.probes(p, t.out * way) if foot.afar else None)


@place("wall_reed", 4)
def reed(k, foot, r):
    shed(k, foot, 22.6, 7.0, 4.8, back=4.2, front=2.5, roof="thatch", sides=("wattle", "boards"), within=filled("casks", start=0.1, share=0.8), r=r)
    cordwood(k, foot, (35.0, 43.0), (0.9, 2.05), 1.65, r)
    weeds(k, foot, (22.0, 43.0), (0.7, 1.6), 24, r)


@place("wall_watch", 4)
def watch(k, foot, r):
    """The first of the two stairs on this side, and a shed with the spades that the watch clears the walk with."""
    stair(k, foot, 296.0, r)
    shed(k, foot, 317.0, 8.0, 4.6, back=4.0, front=2.4, roof="boards", sides=("boards", "low"), within=filled("tools"), r=r)


@place("wall_yarn", 5)
def yarn(k, foot, r):
    lumber(k, foot, (154.3, 162.3), (1.5, 3.1), 1.35, r)
    leaning(k, foot, (163.4, 167.0), 7, 6.0, r)
    # From one vat each: the one line is blue, and the other red.
    over_lane(k, foot, 181.3, "omb_i0106", 182.7, r, seed=5, dye=WOAD)
    over_lane(k, foot, 193.4, "omb_i0439", 191.8, r, seed=11, dye=MADDER)


@place("wall_byre", 5)
def byre(k, foot, r):
    """Brushwood, and a shed with hay in it whose beasts are out by day."""
    faggots(k, foot, (231.3, 239.3), (0.7, 2.1), 2, r)
    fence(k, foot, [(251.3, 0.6), (251.3, 6.6), (263.3, 6.6), (263.3, 0.6)], "rails", 1.15, gate=(16.5, 2.3, 75), r=r, inside=-1)
    shed(k, foot, 253.3, 6.2, 4.0, back=3.9, front=2.35, roof="thatch", sides=("wattle", "wattle"), before="low", within=filled("hay", up=0.8), r=r)


@place("wall_corner", 5)
def corner(k, foot, r):
    fence(k, foot, [(376.3, 0.6), (376.3, 6.8), (391.3, 6.8), (391.3, 0.6)], "pales", 1.15, gate=(18.6, 2.3, 70), r=r, inside=-1)
    shed(k, foot, 378.0, 7.2, 4.4, back=4.1, front=2.4, roof="shakes", sides=("boards", "low"), within=filled("wood", share=0.8), r=r)
    faggots(k, foot, (405.3, 412.3), (0.7, 2.1), 2, r)


@place("wall_west", 6)
def west(k, foot, r):
    limed_shed(k, foot, 14.4, 7.0, 4.6, 4.0, 2.4, r, roof="thatch")
    shed(k, foot, 56.2, 7.6, 4.8, back=4.2, front=2.5, roof="boards", sides=("boards", "boards"), before="low", r=r)


@place("wall_mended", 6)
def mended(k, foot, r):
    """A pier that went up in the Hammering, and boards for the next that has to be mended."""
    buttress(k, foot, 80.2, r, time="hammering")
    # Beside the pier: farther on the tower would hide them from one side of the lane.
    lumber(k, foot, (84.7, 92.2), (1.5, 3.1), 1.6, r)


@place("wall_alley", 6)
def alley(k, foot, r):
    """Wood for the winter, bought while it is cheap, and washing over the narrow place."""
    # Of the one pile there is hardly anything left.
    cordwood(k, foot, (141.1, 144.9), (0.9, 2.1), 1.9, r)
    cordwood(k, foot, (146.3, 150.1), (0.9, 2.1), 0.6, r)
    buttress(k, foot, 180.2, r, time="old", high=7.6, wide=2.2)
    over_lane(k, foot, 210.1, "omb_i0492", 210.4, r, hung="wash", seed=7, out=0.5)


@place("wall_ovens", 6)
def ovens(k, foot, r):
    # By the oven that they share: the brushwood of one baker, the casks of the other, and a fence between that both have paid for.
    # Before the brushwood it is so low that one sees what lies there.
    for line_, kind, high in (([(241.1, 12.3), (241.1, 7.4)], "wattle", 1.15), ([(241.1, 7.4), (249.7, 7.4)], "wattle", 0.75), ([(253.1, 7.3), (253.1, 12.6)], "pales", 1.75),
                              ([(256.5, 7.4), (265.6, 7.4), (265.6, 12.4)], "rails", 1.25)):
        fence(k, foot, line_, kind, high, r=r, inside=-1)
    faggots(k, foot, (242.4, 248.0), (10.0, 11.4), 3, r)
    s = foot.side()
    casks(k, foot, s, (257.6, 262.6), (10.0, 11.6), 1.0, r)
    foot.stops(k, s, (257.6, 262.6), (10.6, 11.6), 1.0)


@place("wall_stair", 6)
def up(k, foot, r):
    cordwood(k, foot, (567.1, 575.1), (0.9, 2.1), 1.7, r)
    stair(k, foot, 587.1, r)
    fence(k, foot, [(611.1, 0.6), (611.1, 8.0), (625.1, 8.0), (625.1, 0.6)], "wattle", 1.15, gate=(16.8, 1.4, 90), r=r, inside=-1)
    shed(k, foot, 615.1, 7.0, 4.2, back=4.0, front=2.4, roof="thatch", sides=("boards", "wattle"), within=filled("casks", share=0.5), r=r)
    rows(k, foot, 612.0, (4.9, 7.4), ("kale", "leek"), r)
    rows(k, foot, 622.6, (1.4, 7.2), ("beans",), r)
    buttress(k, foot, 649.2, r, time="rains")
