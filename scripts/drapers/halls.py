"""The six halls. Four have a long open roof before them, two an arcade below their own floors."""
from math import cos, pi, sin

import numpy as np

import gallery
from gallery import OUTER, POST, Roof, floor, kerb, post, sill, tackle
from houses import gables, lights, sides
from kit import UP, vec
from reach import HALLS
from tools import BOARD, CREAM, DARK, DYES, GOLD, GREY, HEMP, IRON, MADDER, MOSS, NAVY, OAK, OAT, OCHRE, RUSSET, STONE, WINE, WOAD

WASH = {1: vec(0.93, 0.87, 0.76), 2: vec(0.98, 0.96, 0.90), 3: vec(0.86, 0.80, 0.68), 4: vec(0.96, 0.92, 0.82), 5: vec(0.84, 0.82, 0.78), 6: vec(0.94, 0.88, 0.74)}
TILE = {1: vec(0.98, 0.90, 0.84), 2: vec(0.88, 0.88, 0.84), 3: vec(1.0, 0.92, 0.86), 4: vec(0.92, 0.90, 0.88), 5: vec(0.84, 0.86, 0.80), 6: vec(1.02, 0.92, 0.84)}
NEW, SLATE = vec(1.42, 1.06, 0.84), vec(0.62, 0.72, 0.82)
FLOOR = 3.2
WALLING = STONE * 0.86
# How far a wall goes down: the street falls away from some of the houses.
DEEP = -0.9


def corner(k, w, x, high, side):
    """Dressed stones up the end of a wall."""
    y = DEEP
    n = 0
    while y < high - 0.05:
        h = min(k.r.uniform(0.30, 0.42), high - y)
        long = 0.56 if n % 2 else 0.32
        a, b = (x - 0.02, x + long) if side > 0 else (x - long, x + 0.02)
        k.block(w, (a, b), (y + 0.003, y + h - 0.004), (-0.2, 0.024), STONE * k.r.uniform(0.60, 0.76), 0.018, spread=0.04, skip="bud", worn=0.2)
        y += h
        n += 1


def house(k, h, front, door=None, blank=None, openings=None, open_front=False, dormers=(), chimney=0.7, eave=9.75, rise=None, loft=False, ends=(0.6, 0.6)):
    """The house behind the gallery, from `front` back to the wall of the plan. `door` is (wall, from, to)
    in the plain way of each wall, and `openings` are holes in its stone, by wall."""
    r = k.r
    wash, tile = WASH[h.n], TILE[h.n]
    m = h.f.on(0, 0, front)
    long, deep = h.L, h.W + front
    openings = openings or {}
    for name, (w, n) in sides(m, long, deep, (0, 0, 0, 0)).items():
        holes = list(openings.get(name, ()))
        if door and door[0] == name:
            holes.append((door[1], door[2], 0.0, 2.5))
        if name != "front" or not open_front:
            panes = []
            if name != "front":
                for x, b, y0, y1 in lights(k, n, FLOOR, gap=4.6, wide=(0.6, 0.8), foot=1.35, head=2.3, edge=1.6):
                    if not any(x0 - b < x < x1 + b for x0, x1, *_ in holes):
                        panes.append((x - b / 2, x + b / 2, y0, y1))
            k.panel(w, n, FLOOR, [*holes, *panes], WALLING, m=k.rubble, z=0.0, foot=DEEP, step=1.5)
            for x0, x1, y0, y1 in panes:
                k.beam(w.at(x0 - 0.16, y1 + 0.09, 0.0), w.at(x1 + 0.16, y1 + 0.09, 0.0), 0.16, 0.18, OAK * 0.8, chip=0.012)
                k.window(w, x0, x1, y0, y1, lit=r.random() < 0.3, deep=0.16, shutters=r.random() < 0.3, lead=False)
            if name != "back":
                corner(k, w, 0.0, FLOOR, 1)
                corner(k, w, n, FLOOR, -1)
        for storey, y in enumerate((FLOOR, FLOOR + 3.25)):
            high = 3.25 if storey == 0 else eave - y
            if name == "front" and not open_front and storey == 0:
                # The roof of the gallery hides most of it.
                k.panel(w.on(0, y, 0), n, high, (), wash * 0.86, step=2.4, z=0.0)
                continue
            rows = lights(k, n, high, gap=3.1 if name != "back" else 4.2, wide=(0.85, 1.2), foot=0.95, head=2.15, edge=1.0)
            if loft and storey == 1 and name == "front":
                rows = []
            if blank and storey == 0 and name == "front":
                rows = [q for q in rows if not blank[0] < q[0] < blank[1]]
            g = w.on(0, y, 0)
            k.frame_wall(g, n, high, rows, OAK * 0.85, wash, stud=1.35, lit=0.35, shutters=0.4 if storey == 0 else 0.15, braces=name != "back")
            if loft and storey == 1 and name == "front":
                loft_front(k, g, n, high)
    # Its roof, with the ridge along the street.
    rise = rise or deep / 2 * 0.72
    g = h.g
    span = (front - deep, front)
    end = h.f.on(0, 0, front)
    top = lambda x: max(0.0, rise * (1 - abs(x - deep / 2) / (deep / 2)))
    for name in ("left", "right"):
        w, n = sides(m, long, deep, (0, 0, 0, 0))[name]
        k.frame_wall(w.on(0, eave, 0), n, rise, [(n / 2, 1.2, 0.7, 2.0)], OAK * 0.85, wash * 0.96, top=top, stud=1.3, lit=ends[0 if name == "right" else 1], shutters=0, rail=0.25)
    k.gable_roof(g, span, (0, h.L), eave, rise, 0.55, 0.4, tile, OAK * 0.8, sag=0.12)
    mid = g.on((span[0] + span[1]) / 2, 0, 0)
    slope = lambda y: deep / 2 * (1 - (y - eave) / rise)
    for s, wide in dormers:
        k.dormer(mid, slope, s, wide, 1.25, y=eave + 0.65, side=1, base=tile, wash=wash, lit=r.random() < 0.5)
    k.chimney(mid, -1.4, h.L * chimney, (eave + rise - 2.2, eave + rise + 0.9))
    k.solid(g, span, (0, h.L), (-1.0, eave + rise * 0.55))


def loft_front(k, w, long, high):
    """The tenter loft: louvres from end to end, with cloth that dries behind them."""
    bays = round(long / 2.6)
    for i in range(bays):
        x0, x1 = long * i / bays + 0.22, long * (i + 1) / bays - 0.22
        k.tint(k.oak, DARK * 0.35, 0.0)
        k.oak.quad(w.at(x0, 0.75, 0.012), w.at(x1, 0.75, 0.012), w.at(x1, 2.55, 0.012), w.at(x0, 2.55, 0.012), normal=w.z)
        k.slats(w.on(0, 0, 0.05), x0, x1, 0.80, 2.45, step=0.22, lean=0.09, base=OAK, wide=0.15)
        for x in (x0 - 0.04, x1 + 0.04):
            k.beam(w.at(x, 0.65, 0.06), w.at(x, 2.62, 0.06), 0.12, 0.14, OAK * 0.85, up=w.z, chip=0)
        for y in (0.68, 2.60):
            k.beam(w.at(x0 - 0.1, y, 0.06), w.at(x1 + 0.1, y, 0.06), 0.15, 0.12, OAK * 0.85, chip=0)


# What hangs, lies and stands in a gallery.


def along(h, s, d, y=0.0, turn=0.0):
    """A frame whose Z looks out to the street. Its X runs back along the hall, to the Wickmarket."""
    return h.g.on(d, y, s, turn=90 + turn)


def bay(k, h, s0, s1, d0, kind, dyes, tie):
    """One bay along the wall of a gallery."""
    r = k.r
    long, mid = s1 - s0, (s0 + s1) / 2
    # Never the same twice running, and more of what is not dyed than of any colour.
    k.turn = getattr(k, "turn", 0)

    def pick():
        k.turn += 1
        return dyes[k.turn % len(dyes)] * r.uniform(0.9, 1.1)

    rail = min(3.12, tie - 0.62)
    if kind == "empty":
        # A bay that nobody rents: its shutter is down, and there is a stool.
        f = along(h, s1 - 0.5, d0 + 0.03)
        with k.on(mid, d0 + 0.3):
            for x in np.arange(0, long - 1.0, 0.24):
                k.plain(k.oak, f, (x + 0.004, x + 0.236), (0.1, 2.3), (0, 0.045), BOARD * 0.42 * r.uniform(0.8, 1.2))
            for y in (0.55, 1.75):
                k.beam(f.at(-0.05, y, 0.07), f.at(long - 0.95, y, 0.07), 0.05, 0.12, BOARD * 0.4, chip=0.005)
        return
    with k.on(mid, d0 + 1.0):
        if "shelves" in kind:
            k.shelves(along(h, s1 - 0.3, d0 + 0.06), long - 0.6, 2.3, 0.6, dyes)
        if "hang" in kind:
            f = along(h, s1 - 0.25, d0 + 0.45)
            k.pole(f.at(-0.1, rail, 0), f.at(long - 0.4, rail, 0), 0.032, OAK * 0.7, n=6, thin=1.0)
            x = 0.05
            while x < long - 0.9:
                w = min(r.uniform(0.55, 1.05), long - 0.5 - x)
                k.hanging(f.on(x, 0, r.uniform(-0.03, 0.05)), w, rail - 0.02, r.uniform(0.28, 0.95), pick(), fold=r.uniform(0.14, 0.21))
                x += w + r.uniform(-0.05, 0.12)
        # From each post a length hangs across, so that the colours show from far down the hall.
        f = h.g.on(d0 + 0.30, 0, s0 + 0.18)
        k.pole(f.at(-0.1, rail + 0.10, 0), f.at(1.36, rail + 0.10, 0), 0.030, OAK * 0.7, n=6, thin=1.0)
        x, end = 0.0, 1.30
        for _ in range(2):
            w = r.uniform(0.52, 0.74)
            k.hanging(f.on(x, 0, r.uniform(-0.05, 0.05)), min(w, end - x), rail + 0.08, r.uniform(0.22, 0.60), pick(), fold=r.uniform(0.15, 0.22), deep=0.07)
            x += w - 0.03
        if r.random() < 0.4:
            # Linen that was only thrown over the rail.
            k.hanging(f.on(1.0, 0, 0.09), 0.34, rail + 0.12, rail - r.uniform(0.7, 1.2), CREAM * 0.9, fold=0.12, deep=0.05)
        if "table" in kind:
            t = along(h, mid + 0.12, d0 + 1.45)
            wide = long - 0.95
            high = r.uniform(0.78, 0.86)
            k.table(t, wide, 0.86, high, OAK * 0.8, solid=False, drips=False)
            x = -wide / 2 + 0.12
            if r.random() < 0.7:
                w = r.uniform(0.7, 1.0)
                k.drape(t.on(x, high, 0.43), w, 0.7, r.uniform(0.35, 0.62), pick())
                x += w * 0.4
            while x < wide / 2 - 0.4:
                if r.random() < 0.5:
                    n = int(r.integers(2, 4))
                    rr = r.uniform(0.085, 0.11)
                    for row in range(2):
                        for j in range(n - row):
                            k.bolt(t.on(x + rr * (1 + row) + j * 2.02 * rr, high + row * rr * 1.7, r.uniform(-0.03, 0.03), turn=90 + r.uniform(-2, 2)), 0.8, rr, pick(), flap=False)
                    x += n * 2 * rr + 0.12
                else:
                    w = r.uniform(0.44, 0.6)
                    k.stack(t.on(x + w / 2, high, 0.32), w, 0.6, int(r.integers(2, 6)), dyes, 0.07)
                    x += w + 0.08
        if "pile" in kind:
            f = along(h, mid + 0.1, d0 + 1.35)
            k.pile(f, 4, min(1.7, long - 1.1), 0.17, dyes, solid=False)
        if "bales" in kind:
            for j in range(2):
                k.bale(along(h, s0 + 0.95 + j * 1.35, d0 + 1.0, turn=r.uniform(-4, 4) + 90), 1.35, 0.95, 0.72)
            k.bale(along(h, s0 + 1.6, d0 + 0.95, 0.70, turn=r.uniform(-6, 6) + 90), 1.3, 0.92, 0.70)
        out = 1.92 if "table" in kind or "pile" in kind or "bales" in kind else 1.45 if "hang" in kind else 0.75
        k.solid(h.g, (d0, d0 + out), (s0 + 0.16, s1 - 0.10), (0, rail))


def rail(k, h, s0, s1, d, high=0.94):
    """Planks between two posts, for the bolts to lean on. They keep the carts out."""
    with k.on((s0 + s1) / 2, d):
        f = along(h, s1, d)
        long = s1 - s0
        k.beam(f.at(0, high - 0.05, 0), f.at(long, high - 0.05, 0), 0.20, 0.10, OUTER, chip=0.015, cut=1.3)
        for y in (0.30, 0.58):
            k.beam(f.at(0, y, 0), f.at(long, y, 0), 0.05, 0.22, OUTER * k.r.uniform(0.85, 1.05), chip=0.008, cut=1.3)
        for x in np.linspace(0.3, long - 0.3, 3):
            k.beam(f.at(x, 0.0, -0.05), f.at(x, high - 0.08, -0.05), 0.09, 0.08, OUTER * 0.9, up=f.z, chip=0.01)
        k.solid(f, (0, long), (-0.12, 0.12), (0, high))


def low_table(k, h, s, d, long, count, r, dyes, high=0.36):
    """Bolts in a heap on a low stand by the kerb, their ends to whoever comes from the Wickmarket."""
    with k.on(s, d):
        f = along(h, s, d)
        wide = 2 * r * count
        for x in (-long * 0.36, long * 0.36):
            for z in (-wide / 2 + 0.05, wide / 2 - 0.05):
                k.beam(f.at(x, 0, z), f.at(x, high - 0.08, z), 0.1, 0.1, OAK * 0.8, up=f.z, chip=0.012)
            k.beam(f.at(x, high - 0.06, -wide / 2 - 0.1), f.at(x, high - 0.06, wide / 2 + 0.1), 0.11, 0.12, OAK * 0.8, chip=0.015)
        for z in (-wide / 2, wide / 2):
            k.beam(f.at(-long * 0.42, high + 0.06, z), f.at(long * 0.42, high + 0.06, z), 0.05, 0.12, OAK * 0.8, chip=0.01)
        k.pile(f.on(0, high, 0), count, long, r, dyes, solid=False, wedge=False)
        k.solid(f, (-long / 2, long / 2), (-wide / 2 - 0.05, wide / 2 + 0.05), (0, high + r * (2 + 1.66 * (count - 1))))


def bench(k, h, s, d, long, dyes, high=0.80):
    """A stout bench by the kerb with cloth over it."""
    with k.on(s, d):
        f = along(h, s, d)
        k.table(f, long, 0.6, high, OAK * 0.85, drips=False)
        k.drape(f.on(-long / 2 + 0.15, high, 0.30), long * 0.45, 0.5, 0.4, dyes[0])
        k.stack(f.on(long * 0.2, high, 0.26), 0.55, 0.5, 4, dyes)


def lamps(k, h, spots, y, size=0.22, strong=0.55):
    for s, d in spots:
        k.lamp(h.g.on(d, y, s), size, 7.5, strong)


def wall_of(k, h, d0, long, doors, tie):
    """Doors and little windows of the counting rooms in the stone wall at the back of a gallery."""
    w = h.f.on(0, 0, d0 + 0.012)
    for s, kind in doors:
        x = h.L - s
        if kind == "door":
            for j in range(5):
                k.plain(k.oak, w, (x - 0.55 + j * 0.22 + 0.003, x - 0.55 + j * 0.22 + 0.217), (-0.3, 2.05), (0.0, 0.05), BOARD * 0.45 * k.r.uniform(0.85, 1.15))
            for y in (0.45, 1.6):
                k.beam(w.at(x - 0.55, y, 0.06), w.at(x + 0.4, y, 0.06), 0.015, 0.06, IRON, m=k.iron, chip=0)
            for q in (-0.64, 0.64):
                k.beam(w.at(x + q, -0.3, 0.05), w.at(x + q, 2.15, 0.05), 0.17, 0.16, OAK * 0.75, up=w.z, chip=0.012)
            k.beam(w.at(x - 0.78, 2.22, 0.05), w.at(x + 0.78, 2.22, 0.05), 0.18, 0.2, OAK * 0.75, chip=0.015)
        else:
            k.window(w.on(0, 0, 0.10), x - 0.6, x + 0.6, 2.25, 3.05, lit=True, deep=0.09, lead=True, base=OAK * 0.75)


BRIGHT = (WOAD, MADDER, OCHRE, CREAM, NAVY, OCHRE, WINE, OAT, GOLD, RUSSET, CREAM, WOAD, OAT, OCHRE, GREY, MADDER, MOSS)
PLAIN = (CREAM, OAT, GREY, RUSSET, OAT, MADDER)


def first(k, h):
    """The end at the Wickmarket. The waggon of Brede comes so near that its posts stand in the old wall."""
    d0, tie = -6.4, 3.85
    house(k, h, d0, door=("left", h.W - 8.175, h.W - 6.825), dormers=((6.0, 1.7), (17.0, 1.5)), rise=4.4)
    roof = Roof(k, h, 0.0, 24.0, d0, 0.0, tie, 7)
    roof.frame(stout=(5,))
    roof.tiles([(-9, 7.0, TILE[1]), (7.0, 10.4, NEW), (10.4, 99, TILE[1] * 0.92)], light=(13.0, 19.0))
    roof.gable(0.0, -1)
    roof.gable(24.0, 1)
    roof.solids()
    floor(k, h, (-0.7, 24.6), (d0, 0.32))
    kerb(k, h, (-0.7, 24.6), 0.48)
    for s in (-0.7, 24.6):
        sill(k, h, s, (d0, 0.48 - 0.17))
    wall_of(k, h, d0, h.L, ((8.6, "window"), (15.4, "door"), (18.8, "window")), tie)
    kinds = ("table hang", "shelves pile", "table hang", "shelves", "empty", "table hang", "bales")
    for s0, s1, kind in zip(roof.ss, roof.ss[1:], kinds):
        bay(k, h, s0, s1, d0, kind, PLAIN if "bales" in kind else BRIGHT, tie)
    low_table(k, h, 2.2, -1.25, 1.7, 4, 0.16, (WOAD, OAT, CREAM, MADDER, WINE))
    for n in (0, 2, 5):
        rail(k, h, roof.ss[n] + 0.17, roof.ss[n + 1] - 0.17, -0.2)
    bench(k, h, 9.0, -0.95, 2.0, (GOLD, CREAM, OAT))
    with k.on(13.4, -1.9):
        k.barrow(along(h, 13.4, -1.7, turn=6), (OAT, RUSSET, CREAM))
    lamps(k, h, ((roof.ss[1], -2.4), (roof.ss[3], -2.4), (roof.ss[5], -2.4)), tie - 0.2)
    tackle(k, h, 5.2, 0.32, tie - 0.05, 1.9)


def under_floor(k, h, s0, s1, deep, ceiling, dark=0.55):
    """Joists and boards over an arcade."""
    g = h.g
    k.tint(k.oak, BOARD * dark * 0.55, 0.05)
    k.oak.quad(g.at(-deep, ceiling + 0.20, s0), g.at(0.05, ceiling + 0.20, s0), g.at(0.05, ceiling + 0.20, s1), g.at(-deep, ceiling + 0.20, s1), normal=-UP)
    for s in np.arange(s0 + 0.25, s1 - 0.1, 0.62):
        k.beam(g.at(-deep, ceiling + 0.10, s), g.at(0.10, ceiling + 0.10, s), 0.15, 0.2, POST * k.r.uniform(0.75, 1.05), chip=0.012, cut=2.0)


def arcade(k, h, s0, s1, deep, bays, ceiling=3.0, ends=(True, True)):
    """An open bay under the house: posts in the line of its wall, and a beam that bears the floors."""
    g = h.g
    spots = np.linspace(s0 + 0.2, s1 - 0.2, bays + 1)
    for n, s in enumerate(spots):
        post(k, h, s, -0.22, ceiling - 0.16, 0.34, OUTER * k.r.uniform(0.9, 1.1))
        for way in (-1, 1):
            if spots[0] - 0.1 < s + way < spots[-1] + 0.1:
                k.strut(g.at(-0.22, ceiling - 1.25, s + way * 0.10), g.at(-0.22, ceiling - 0.20, s + way * 1.15), 0.18, 0.24, OUTER, bow=0.18, ends=(False, False))
        k.strut(g.at(-0.34, ceiling - 1.1, s), g.at(-1.3, ceiling - 0.04, s), 0.16, 0.2, POST, bow=0.14, ends=(False, False), chip=0)
        k.beam(g.at(-deep, ceiling - 0.04, s), g.at(0.22, ceiling - 0.04, s), 0.28, 0.28, POST * 0.9, chip=0.03, cut=1.6)
    k.beam(g.at(-0.22, ceiling + 0.02, s0 - 0.1), g.at(-0.22, ceiling + 0.02, s1 + 0.1), 0.34, 0.36, POST, chip=0.035, cut=1.4)
    under_floor(k, h, s0, s1, deep, ceiling)
    # The end walls of the room, and its back.
    for s, way, wanted in ((s0, 1, ends[0]), (s1, -1, ends[1])):
        w = g.on(-deep, 0, s) if way > 0 else g.on(0, 0, s, turn=180)
        if wanted:
            k.panel(w, deep, ceiling + 0.2, (), WALLING * 0.9, m=k.rubble, z=0.0, foot=DEEP, step=1.5)
    k.panel(h.f.on(h.L - s1, 0, -deep), s1 - s0, ceiling + 0.2, (), WALLING * 0.9, m=k.rubble, z=0.0, foot=DEEP, step=1.5)
    floor(k, h, (s0 - 0.05, s1 + 0.05), (-deep, 0.30))
    return spots


def pillar_wall(k, h, s0, s1, ceiling, holes=()):
    """Stone in the line of the front, between two arcades."""
    w = h.f.on(h.L - s1, 0, 0)
    k.panel(w, s1 - s0, ceiling, holes, WALLING, m=k.rubble, z=0.0, foot=DEEP, step=1.2)
    corner(k, w, 0.0, ceiling, 1)
    corner(k, w, s1 - s0, ceiling, -1)


def second(k, h):
    """The bonded store, which kept the wool dry. The door with the shears stands in a wall of stone."""
    deep, ceiling = 5.0, 3.0
    house(k, h, 0.0, open_front=True, dormers=((13.5, 2.0),), rise=4.4)
    k.solids.pop()
    a, b = (0.55, 11.3), (15.9, 26.45)
    for (s0, s1), bays, kinds in ((a, 3, ("bales", "table hang", "shelves pile")), (b, 3, ("table hang", "bales", "shelves"))):
        spots = arcade(k, h, s0, s1, deep, bays, ceiling)
        for p, q, kind in zip(spots, spots[1:], kinds):
            bay(k, h, p, q, -deep, kind, PLAIN if "bales" in kind else BRIGHT, ceiling + 0.35)
        kerb(k, h, (s0, s1), 0.42)
    pillar_wall(k, h, a[1], b[0], FLOOR, ((b[0] - 14.175, b[0] - 12.825, 0.0, 2.5),))
    for s0, s1 in ((0.0, a[0]), (b[1], h.L)):
        w = h.f.on(h.L - s1, 0, 0)
        k.panel(w, s1 - s0, FLOOR, (), WALLING, m=k.rubble, z=0.0, foot=DEEP, step=1.2)
    band(k, h)
    lamps(k, h, ((3.6, -1.6), (18.0, -1.6)), ceiling - 0.05)
    k.solid(h.g, (-h.W, -deep), (0, h.L), (-1, 9.8))
    k.solid(h.g, (-deep, 0), (0, h.L), (3.3, 9.8))
    for s0, s1 in ((0.0, a[0]), (a[1], b[0]), (b[1], h.L)):
        k.solid(h.g, (-deep, 0), (s0, s1), (-1, 3.3))


def band(k, h, gap=None):
    """The beam at the foot of the timbered storeys, along the front. The map of the roads hangs in the gap."""
    ends = (-0.02, *(gap or ()), h.L + 0.02)
    for a, b in zip(ends[::2], ends[1::2]):
        k.beam(h.g.at(0.03, FLOOR + 0.04, a), h.g.at(0.03, FLOOR + 0.04, b), 0.26, 0.3, OAK * 0.9, chip=0.025, cut=1.8)


def third(k, h):
    """Where cloth is measured. The iron ell stands under the first bays, for everybody to use."""
    d0, d1, tie = -3.0, 3.4, 4.1
    house(k, h, d0, door=("right", 7.325 - 3.0, 8.675 - 3.0), dormers=((8.0, 1.7), (20.0, 1.9)), rise=4.7)
    k.turn = -1
    roof = Roof(k, h, 0.2, 26.6, d0, d1, tie, 8)
    roof.frame(stout=(3, 6))
    roof.tiles([(-9, 9.9, TILE[3]), (9.9, 13.2, SLATE), (13.2, 20.0, TILE[3] * 0.95), (20.0, 99, NEW * 0.92)], light=(3.8, 9.6))
    roof.gable(0.2, -1)
    roof.gable(26.6, 1)
    roof.solids()
    floor(k, h, (-0.5, 27.1), (d0, d1 + 0.05))
    kerb(k, h, (-0.5, 27.1), d1 + 0.2)
    for s in (-0.5, 27.1):
        sill(k, h, s, (d0, d1 + 0.2 - 0.17))
    wall_of(k, h, d0, h.L, ((5.2, "window"), (16.7, "window"), (22.0, "door")), tie)
    kinds = ("hang", "shelves", "table hang", "table hang", "shelves pile", "table hang", "empty", "bales")
    for s0, s1, kind in zip(roof.ss, roof.ss[1:], kinds):
        bay(k, h, s0, s1, d0, kind, PLAIN if "bales" in kind else BRIGHT, tie)
    low_table(k, h, 5.0, 2.45, 1.9, 4, 0.165, (WOAD, OAT, CREAM, MADDER, WINE, MADDER))
    with k.on(4.6, -0.75):
        f = along(h, 4.5, -0.80, turn=14)
        k.ell(f)
        k.drape(f.on(-0.52, 0.935, 0.17), 1.30, 0.30, 0.62, OAT)
        k.drape(f.on(0.78, 0.935, -0.17, turn=180), 1.30, 0.02, 0.55, OAT)
    with k.on(9.4, 2.35):
        k.barrow(along(h, 9.6, 2.4, turn=3), (CREAM, OAT, WOAD))
    bench(k, h, 16.4, 2.62, 1.8, (MADDER, CREAM, OAT))
    low_table(k, h, 19.9, 2.50, 1.6, 3, 0.16, (RUSSET, CREAM, GREY))
    bench(k, h, 2.35, 2.62, 1.5, (OAT, CREAM, GREY), high=0.72)
    for n in (1, 5):
        rail(k, h, roof.ss[n] + 0.17, roof.ss[n + 1] - 0.17, d1 - 0.2)
    lamps(k, h, ((roof.ss[1], 0.2), (roof.ss[3], 0.2), (roof.ss[5], 0.2), (roof.ss[7], 0.2)), tie - 0.2)
    for s in (6.4, 12.0):
        tackle(k, h, s, d1 + 0.12, tie - 0.05, 2.0)
    for n in (2, 4):
        k.tally(h.g.on(d1 - 0.2 - 0.18, 1.85, roof.ss[n], turn=-90), 3)


def fourth(k, h):
    """The hall with the map of the roads. An arcade on either side of it."""
    deep, ceiling = 5.0, 3.0
    house(k, h, 0.0, open_front=True, blank=(h.L - 18.6, h.L - 10.4), dormers=((5.0, 1.8), (24.0, 1.8)), rise=4.4,
          openings=dict(right=((1.5, 4.0, 0.0, 2.75),), left=((h.W - 4.0, h.W - 1.5, 0.0, 2.75),)), door=("back", h.L - 15.175, h.L - 13.825))
    k.solids.pop()
    a, b = (0.4, 10.0), (19.0, 28.6)
    for (s0, s1), bays, kinds, ends in ((a, 3, ("shelves", "table hang", "shelves pile"), (False, True)), (b, 3, ("table hang", "table hang", "bales"), (True, False))):
        spots = arcade(k, h, s0, s1, deep, bays, ceiling, ends)
        for p, q, kind in zip(spots, spots[1:], kinds):
            bay(k, h, p, q, -deep, kind, PLAIN if "bales" in kind else BRIGHT, ceiling + 0.35)
        kerb(k, h, (s0, s1), 0.42)
    pillar_wall(k, h, a[1], b[0], FLOOR)
    for s0, s1 in ((0.0, a[0]), (b[1], h.L)):
        k.panel(h.f.on(h.L - s1, 0, 0), s1 - s0, FLOOR, (), WALLING, m=k.rubble, z=0.0, foot=DEEP, step=1.2)
    band(k, h, (11.2, 17.8))
    lamps(k, h, ((3.4, -1.6), (22.2, -1.6)), ceiling - 0.05)
    k.solid(h.g, (-h.W, -deep), (0, h.L), (-1, 9.8))
    k.solid(h.g, (-deep, 0), (0, h.L), (3.3, 9.8))
    k.solid(h.g, (-deep, 0), (a[1], b[0]), (-1, 3.3))
    for s0, s1 in ((0.0, a[0]), (b[1], h.L)):
        k.solid(h.g, (-1.5, 0), (s0, s1), (-1, 3.3))
        k.solid(h.g, (-deep, -4.0), (s0, s1), (-1, 3.3))


def fifth(k, h):
    """The long hall before the tenter loft, with the widest roof."""
    d0, d1, tie = -3.0, 4.6, 4.1
    house(k, h, d0, door=("left", h.W - 8.675, h.W - 7.325), loft=True, dormers=((13.5, 2.2),), rise=4.9, ends=(0, 1))
    roof = Roof(k, h, 0.2, 26.8, d0, d1, tie, 8, pitch=0.86)
    roof.frame(stout=(4, 5))
    roof.tiles([(-9, 6.6, TILE[5]), (6.6, 13.4, TILE[5] * 1.12), (13.4, 20.2, NEW), (20.2, 99, TILE[5] * 0.94)], light=(16.0, 24.0))
    roof.gable(0.2, -1)
    roof.gable(26.8, 1, slats=False)
    roof.solids()
    floor(k, h, (-0.5, 27.4), (d0, d1 + 0.05))
    kerb(k, h, (-0.5, 27.4), d1 + 0.2)
    for s in (-0.5, 27.4):
        sill(k, h, s, (d0, d1 + 0.2 - 0.17))
    wall_of(k, h, d0, h.L, ((8.5, "window"), (11.9, "door"), (21.9, "window")), tie)
    kinds = ("table hang", "shelves pile", "table hang", "empty", "table hang", "shelves", "table hang", "table hang")
    for s0, s1, kind in zip(roof.ss, roof.ss[1:], kinds):
        bay(k, h, s0, s1, d0, kind, BRIGHT, tie)
    low_table(k, h, 3.4, 3.45, 1.8, 4, 0.16, (MADDER, WOAD, CREAM, OAT))
    bench(k, h, 8.5, 3.75, 2.1, (WOAD, OAT, CREAM))
    with k.on(15.3, 3.0):
        k.barrow(along(h, 15.2, 3.2, turn=-4), (MADDER, OAT, WINE))
    low_table(k, h, 18.4, 3.40, 1.7, 3, 0.17, (OAT, GREY, CREAM))
    for n in (1, 4):
        rail(k, h, roof.ss[n] + 0.17, roof.ss[n + 1] - 0.17, d1 - 0.2)
    lamps(k, h, ((roof.ss[1], 0.8), (roof.ss[3], 0.8), (roof.ss[5], 0.8), (roof.ss[7], 0.8)), tie - 0.2)
    for s in (5.2, 18.4):
        tackle(k, h, s, d1 + 0.12, tie - 0.05, 2.0)


def sixth(k, h):
    """The end at Coswald's Yard. A stair goes up to the loft, and its louvres look over to the yard."""
    d0, d1, tie = -4.4, 2.4, 4.4
    house(k, h, d0, door=("back", h.L - 12.175, h.L - 10.825), loft=True, dormers=((7.0, 1.7),), rise=4.6, ends=(1, 1))
    roof = Roof(k, h, 0.6, 22.8, d0, d1, tie, 7)
    roof.frame(stout=(2,))
    roof.tiles([(-9, 9.0, TILE[6]), (9.0, 12.4, SLATE), (12.4, 99, TILE[6] * 0.94)], light=(4.0, 8.4))
    roof.gable(0.6, -1, slats=False)
    roof.gable(22.8, 1)
    roof.solids()
    floor(k, h, (-0.4, 23.1), (d0, d1 + 0.05))
    kerb(k, h, (-0.4, 23.1), d1 + 0.2)
    for s in (-0.4, 23.1):
        sill(k, h, s, (d0, d1 + 0.2 - 0.17))
    wall_of(k, h, d0, h.L, ((5.0, "window"), (11.4, "window")), tie)
    kinds = ("table hang", "shelves pile", "table hang", "shelves", "bales")
    for s0, s1, kind in zip(roof.ss, roof.ss[1:], kinds):
        bay(k, h, s0, s1, d0, kind, PLAIN if "bales" in kind else BRIGHT, tie)
    stair(k, h, roof.ss[5] + 0.4, 22.3, d0, tie)
    bridge(k, h, HALLS[5])
    low_table(k, h, 3.6, -1.0, 1.7, 3, 0.17, (WOAD, CREAM, OAT))
    lamps(k, h, ((roof.ss[1], -1.0), (roof.ss[4], -1.0), (roof.ss[6], -1.0)), tie - 0.2)


def stair(k, h, s0, s1, d0, top):
    """Steps along the wall, up to a door under the roof."""
    n = 16
    foot = h.g.on(d0 + 0.62, 0, s1 - 0.1)
    rise, run = (top - 0.75) / n, (s1 - s0 - 1.1) / n
    with k.between(s1, d0 + 0.6, top - 0.5):
        for j in range(n):
            y, z = rise * (j + 1), -run * j
            k.plain(k.oak, foot, (-0.52, 0.52), (y - 0.05, y), (z - run - 0.03, z), BOARD * 0.6)
            if j % 3 == 0:
                k.solid(foot, (-0.6, 0.6), (z - run * 3, z), (0, rise * (j + 3)))
        for x in (-0.55, 0.55):
            k.beam(foot.at(x, 0.0, 0.05), foot.at(x, rise * n, -run * n), 0.07, 0.28, OAK * 0.8, chip=0.01, cut=1.5)
        for j in range(0, n + 1, 3):
            k.beam(foot.at(0.55, rise * j, -run * j), foot.at(0.55, rise * j + 1.0, -run * j), 0.06, 0.06, OAK * 0.8, up=foot.z, chip=0.006)
        k.beam(foot.at(0.55, 1.0, 0), foot.at(0.55, rise * n + 1.0, -run * n), 0.07, 0.08, OAK * 0.85, chip=0.01, cut=1.5)
    end = foot.on(0, rise * n, -run * n)
    k.plain(k.oak, end, (-0.6, 0.6), (-0.08, 0.0), (-1.15, 0), BOARD * 0.6)
    k.beam(end.at(0.55, 0, -1.1), end.at(0.55, 1.0, -1.1), 0.07, 0.07, OAK * 0.8, up=end.z, chip=0)
    k.beam(end.at(0.55, 1.0, 0), end.at(0.55, 1.0, -1.1), 0.07, 0.08, OAK * 0.8, chip=0)
    k.beam(end.at(0.5, -0.08, -1.05), end.at(0.5, -rise * n - 0.4, -1.05), 0.14, 0.14, OAK * 0.75, up=end.z, chip=0.01)


def bridge(k, h, other, d=-6.3, wide=2.1, y=3.62, high=2.35):
    """The bridge from the loft of this hall to that of the one before it, over the lane between them."""
    here = h.at(0.0, 0, d)
    q = other.plan(other.L, -5.6) - h.place
    there = vec(q[0], 0, q[1])
    way = there - here
    long = float(np.linalg.norm(way)) + 0.2
    # X runs over the lane, and Z out to the street.
    f = h.g.on(d, y, 0.1, turn=90)
    turn = float(np.degrees(np.arctan2(-(way @ f.z), way @ f.x)))
    f = f.on(0, 0, 0, turn=turn)
    wash = WASH[6] * 0.95
    for z in (-wide / 2, wide / 2):
        k.beam(f.at(-0.1, -0.14, z), f.at(long + 0.1, -0.14, z), 0.24, 0.30, OAK, chip=0.03, cut=1.2)
        for x, back in ((0.15, 1), (long - 0.15, -1)):
            k.strut(f.at(x, -1.35, z), f.at(x + back * 1.0, -0.26, z), 0.18, 0.22, OAK, bow=0.14, ends=(False, False))
    for x in np.arange(0.1, long, 0.26):
        k.plain(k.oak, f, (x - 0.125, x + 0.125), (-0.05, 0.0), (-wide / 2, wide / 2), BOARD * 0.5, spread=0.2)
    for turn, z in ((0, wide / 2), (180, -wide / 2)):
        w = f.on(0 if turn == 0 else long, 0, z, turn=turn)
        k.frame_wall(w, long, high, [(long / 2, min(1.5, long - 1.2), 0.95, 1.9)], OAK * 0.9, wash, lit=1.0, shutters=0, braces=True, stud=0.8)
    for side in (-1, 1):
        k.slope(f.on(0, 0, 0, turn=-90), (side * (wide / 2 + 0.35), high - 0.22), (0, high + 0.95), (-0.05, long + 0.05), TILE[6], sag=0.02, thick=0.06, boards=0.3)
    k.ridge(f.on(0, 0, 0, turn=-90), 0, high + 0.97, (0, long), sag=0.0)
    k.solid(f, (0.05, long - 0.25), (-wide / 2 - 0.1, wide / 2 + 0.1), (-0.3, high + 0.6))


ALL = {1: first, 2: second, 3: third, 4: fourth, 5: fifth, 6: sixth}
