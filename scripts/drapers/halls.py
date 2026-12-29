"""The six halls. Four have a long open roof before them, two an arcade below their own floors."""
from math import cos, pi, sin

import numpy as np

import gallery
import loft as lofty
from gallery import OUTER, POST, Roof, floor, kerb, post, quoin, sill, tackle
from houses import gables, lights, sides
from kit import UP, vec
from reach import HALLS
from tools import BLUE, BRICK, PLUM, SAFFRON  # noqa: F401
from tools import BOARD, CREAM, DARK, DYES, GOLD, GREY, GREYED, HEMP, IRON, MADDER, MOSS, NAVY, OAK, OAT, OCHRE, RUSSET, STONE, WINE, WOAD


def loose(make):
    """What such a function makes of oak is ware, and not a part of the house."""
    def made(k, *a, **more):
        with k.part("ware"):
            return make(k, *a, **more)
    return made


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
        k.block(w, (a, b), (y + 0.003, y + h - 0.004), (-0.2, 0.024), STONE * vec(1.04, 1.0, 0.90) * k.r.uniform(0.54, 0.68), 0.018, spread=0.04, skip="bud", worn=0.2)
        y += h
        n += 1


def house(k, h, front, **more):
    with k.remote():
        house_(k, h, front, **more)


def house_(k, h, front, door=None, blank=None, openings=None, open_front=False, dormers=(), chimney=0.7, eave=9.75, rise=None, loft=False, ends=(0.6, 0.6), ways=None):
    """The house behind the gallery, from `front` back to the wall of the plan. `door` is (wall, from, to)
    in the plain way of each wall, and `openings` are holes in its stone, by wall. `ways` are those in its
    timbered storeys, by wall and storey."""
    r = k.r
    wash, tile = WASH[h.n], TILE[h.n]
    m = h.f.on(0, 0, front)
    long, deep = h.L, h.W + front
    openings = openings or {}
    k.open_doors = bool(ways)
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
                k.panel(w.on(0, y, 0), n, high, (), wash * 0.60, step=2.4, z=0.0)
                k.beam(w.at(0, y, 0.05), w.at(n, y, 0.05), 0.16, 0.20, OAK, chip=0.015, cut=1.8)
                continue
            rows = lights(k, n, high, gap=3.1 if name != "back" else 4.2, wide=(0.85, 1.2), foot=0.95, head=2.15, edge=1.0)
            if loft and storey == 1 and name == "front":
                rows = []
            if blank and storey == 0 and name == "front":
                rows = [q for q in rows if not blank[0] < q[0] < blank[1]]
            inner = (ways or {}).get((name, storey), ())
            rows = [q for q in rows if not any(x0 - 0.35 < q[0] + q[1] / 2 and q[0] - q[1] / 2 < x1 + 0.35 for x0, x1, *_ in inner)]
            g = w.on(0, y, 0)
            k.leaded = storey == 0 and name != "back"
            # Its back looks into the yards. From far there is only the wall.
            k.plain_too = name != "back"
            k.frame_wall(g, n, high, rows, GREYED * 1.02, wash, stud=1.35 if name != "back" else 1.6, lit=0.35, shutters=0.4 if storey == 0 and name != "back" else 0.12, braces=name != "back", inner=inner)
            k.leaded, k.plain_too = False, True
            if loft and storey == 1 and name == "front":
                loft_front(k, g, n, high, bool(ways), n - lofty.LAMP if h.n == 6 and ways else None)
            if name == "back" and inner:
                louvres(k, g, inner)
    # Its roof, with the ridge along the street.
    rise = rise or deep / 2 * 0.72
    g = h.g
    span = (front - deep, front)
    end = h.f.on(0, 0, front)
    top = lambda x: max(0.0, rise * (1 - abs(x - deep / 2) / (deep / 2)))
    for name in ("left", "right"):
        w, n = sides(m, long, deep, (0, 0, 0, 0))[name]
        gable = w.on(0, eave, 0)
        peak = [(n / 2 - lofty.PEAK[0] / 2, n / 2 + lofty.PEAK[0] / 2, *lofty.PEAK[1:])] if ways else ()
        k.frame_wall(gable, n, rise, [(n / 2, 1.2, 0.7, 2.0)] if not ways else (), GREYED * 1.02, wash * 0.96, top=top, stud=1.3, lit=ends[0 if name == "right" else 1], shutters=0, rail=0.25, inner=peak)
        louvres(k, gable, peak)
    k.gable_roof(g, span, (0, h.L), eave, rise, 0.55, 0.4, tile, GREYED * 0.80, sag=0.12)
    mid = g.on((span[0] + span[1]) / 2, 0, 0)
    slope = lambda y: deep / 2 * (1 - (y - eave) / rise)
    # The roof of a dormer runs in under the tiles. In an open loft it would hang down below the boards.
    line = lambda d: eave + rise * (1 - (d - (span[0] + span[1]) / 2) / (deep / 2))
    over = (lambda p: p[1] - line(h.sd(p)[1]) + lofty.SINK + 0.06) if ways else None
    for s, wide in dormers:
        with k.only_over(over):
            k.dormer(mid, slope, s, wide, 1.25, y=eave + 0.65, side=1, base=tile, wash=wash, lit=r.random() < 0.5)
    k.chimney(mid, -1.4, h.L * chimney, (eave + rise - 2.2, eave + rise + 0.9))
    k.open_doors = False
    if ways:
        lofty.below(k, h, lofty.LOFTS[h.n])
        lofty.shell(k, h, lofty.LOFTS[h.n])
    else:
        k.solid(g, span, (0, h.L), (-1.0, eave + rise * 0.55))


def louvres(k, w, holes):
    """Louvres in the back wall of the loft, plainer than those to the street."""
    for x0, x1, y0, y1 in holes:
        k.pane.brush = np.ones(3)
        k.pane.quad(w.at(x0, y0, 0.018), w.at(x1, y0, 0.018), w.at(x1, y1, 0.018), w.at(x0, y1, 0.018), normal=w.z)
        with k.part("slats"):
            k.slats(w.on(0, 0, 0.05), x0, x1, y0 + 0.05, y1 - 0.10, step=0.22, lean=0.09, base=OAK * 0.9, wide=0.15)


def loft_front(k, w, long, high, open_=False, lamp=None):
    """The tenter loft: louvres from end to end, with cloth that dries behind them. Of an `open_` one somebody may be
    within: from there the dark behind the louvres is not seen, and they let the sun in between them. After dark a
    `lamp` is seen behind them, at a place along the wall."""
    bays = round(long / 2.6)
    for i in range(bays):
        x0, x1 = long * i / bays + 0.22, long * (i + 1) / bays - 0.22
        near = lamp is not None and x0 - 0.3 < lamp < x1 + 0.3
        dark = (k.lit if near else k.pane) if open_ else k.core
        k.tint(dark, OAK * 0.42 if not open_ else (1, 1, 1), 0.0)
        dark.quad(w.at(x0, 0.75, 0.018), w.at(x1, 0.75, 0.018), w.at(x1, 2.55, 0.018), w.at(x0, 2.55, 0.018), normal=w.z)
        # Those before the lamp are seen from as far as its light.
        with k.part(("core" if near else "slats") if open_ else "oak"):
            k.slats(w.on(0, 0, 0.05), x0, x1, 0.80, 2.45, step=0.22, lean=0.09, base=OAK, wide=0.15)
        for x in (x0 - 0.04, x1 + 0.04):
            k.beam(w.at(x, 0.65, 0.06), w.at(x, 2.62, 0.06), 0.12, 0.14, OAK * 0.85, up=w.z, chip=0)
        for y in (0.68, 2.60):
            k.beam(w.at(x0 - 0.1, y, 0.06), w.at(x1 + 0.1, y, 0.06), 0.15, 0.12, OAK * 0.85, chip=0)


# What hangs, lies and stands in a gallery.


def along(h, s, d, y=0.0, turn=0.0):
    """A frame whose Z looks out to the street. Its X runs back along the hall, to the Wickmarket."""
    return h.g.on(d, y, s, turn=90 + turn)


def bright(dye):
    """Some light has to come back from a dark dye, for this lies in the shade by the wall."""
    return dye * max(1.45, 0.62 / max(dye))


def goods(k, t, wide, deep, high, strong, dyes, thrown_dye=None):
    """What lies on a counter: bolts with their ends to the buyer, folded cloth, and a length that is being
    looked at, in `thrown_dye` if that is given. Most of it was never dyed."""
    r = k.r
    x = -wide / 2 + 0.10
    thrown = r.random() < 0.6
    while x < wide / 2 - 0.35:
        left = wide / 2 - 0.05 - x
        if thrown and r.random() < 0.45:
            w = min(left, r.uniform(0.7, 1.05))
            ridge, dye = r.uniform(0.07, 0.14), strong()
            k.rumple(t.on(x + w / 2, high, 0.02), w, deep - 0.06, ridge, bright(dye if thrown_dye is None else thrown_dye), over=r.uniform(0.25, 0.55) if r.random() < 0.7 else 0.0)
            thrown, x = False, x + w + 0.04
        elif r.random() < 0.5:
            rr = r.uniform(0.070, 0.105)
            n = min(int(r.integers(2, 5)), int(left / (2.05 * rr)))
            for row in range(2 if n > 2 else 1):
                for j in range(n - row):
                    k.bolt(t.on(x + rr * (1 + row) + j * 2.06 * rr, high + row * rr * 1.72, r.uniform(-0.05, 0.05), turn=90 + r.uniform(-3, 3)), (deep - 0.04) * r.uniform(0.85, 1.1), rr, (PLUM, BLUE, SAFFRON, BRICK)[int(r.integers(4))] if r.random() < 0.55 else dyes[int(r.integers(len(dyes)))], n=10, flap=False)
            x += n * 2.06 * rr + 0.07
        else:
            w = min(left, r.uniform(0.38, 0.62))
            k.stack(t.on(x + w / 2, high, deep / 2 - r.uniform(0.06, 0.16)), w, deep * r.uniform(0.6, 0.8), int(r.integers(2, 6)), (*dyes, PLUM, BLUE, SAFFRON, strong()), 0.065)
            x += w + r.uniform(0.03, 0.12)


# What a dyer has left over is dear, and most people wear what the sheep had.
FELT = (vec(0.42, 0.33, 0.24), BRICK, vec(0.50, 0.47, 0.42), BLUE, vec(0.30, 0.24, 0.19), PLUM)
LEGS = (BLUE, vec(0.52, 0.46, 0.36), BRICK, vec(0.36, 0.40, 0.30), PLUM, vec(0.44, 0.40, 0.35), SAFFRON)


def caps(k, t, wide, deep, high):
    """The table of a capper. At the back her caps sit on heads of wood, where one sees them over the others. Those in front
    lie as they were put down, and some lean on the next. Beside them is the felt that they are cut from."""
    r = k.r
    k.stack(t.on(-wide / 2 + 0.34, high, deep / 2 - 0.12), 0.50, deep * 0.72, 5, FELT, 0.05)
    x, n = -wide / 2 + 0.82, 0
    while x < wide / 2 - 0.16:
        head = t.on(x + r.uniform(-0.02, 0.02), high, -deep * 0.24, turn=r.uniform(-30, 30))
        tall = r.uniform(0.0, 0.07)
        k.tint(k.oak, BOARD * 0.95, 0.06)
        k.lathe(k.oak, head, [(0.080, 0.0), (0.080, 0.025), (0.034, 0.045), (0.034, 0.10 + tall), (0.066, 0.13 + tall), (0.092, 0.22 + tall), (0.094, 0.30 + tall)], 9)
        k.cap(head.on(0, 0.27 + tall, 0, roll=r.uniform(-7, 7)), bright(FELT[(2 * n + 3) % len(FELT)]), slump=r.uniform(8, 20))
        for j in range(1 + (n % 3 != 1)):
            lie = t.on(x + 0.10 * j + r.uniform(-0.02, 0.02), high + 0.045 * j, deep * 0.20 + r.uniform(-0.03, 0.05), turn=r.uniform(0, 360) if not j else 0, roll=0 if not j else -r.uniform(14, 22))
            k.cap(lie, bright(FELT[(n + 2 * j) % len(FELT)]), slump=r.uniform(12, 26))
        x += r.uniform(0.32, 0.36)
        n += 1


def hoses(k, t, wide, deep, high):
    """The table of a hosier: hose in pairs with their feet over the edge, a pile that is folded, and her shears."""
    r = k.r
    k.stack(t.on(wide / 2 - 0.30, high, deep / 2 - 0.14), 0.44, deep * 0.70, 6, LEGS, 0.045)
    x, n = -wide / 2 + 0.22, 0
    while x < wide / 2 - 0.72:
        dye, over = bright(LEGS[n % len(LEGS)]), r.uniform(0.20, 0.38)
        for side in (-1, 1):
            k.hose(t.on(x + side * 0.075, high + 0.004 * (side + 1), deep / 2 + 0.01, turn=r.uniform(-3, 3)), r.uniform(0.92, 1.0), over + r.uniform(-0.03, 0.03), dye, side)
        x += r.uniform(0.33, 0.38)
        n += 1
    for side in (-1, 1):
        k.beam(t.at(wide / 2 - 0.62 + 0.03 * side, high + 0.012, -0.10), t.at(wide / 2 - 0.62 - 0.02 * side, high + 0.012, 0.16), 0.022, 0.008, IRON * 1.4, m=k.iron, chip=0)


@loose
def heap(k, f, count, long, r, dyes, solid=False):
    """Bolts on two bearers, with stakes at the ends that hold them."""
    half = count * r * 1.03
    for x in (-long * 0.32, long * 0.32):
        k.beam(f.at(x, 0.05, -half - 0.12), f.at(x, 0.05, half + 0.12), 0.11, 0.10, OAK, chip=0.012)
        for z in (-half - 0.05, half + 0.05):
            k.beam(f.at(x, 0.05, z), f.at(x, 0.10 + r * (count + 0.6), z), 0.05, 0.06, OAK * 1.1, up=f.z, chip=0.006)
    k.pile(f.on(0, 0.10, 0), count, long, r, dyes, solid=solid, wedge=False)


@loose
def bay(k, h, s0, s1, d0, kind, dyes, tie, thrown_dye=None):
    """One bay along the wall of a gallery."""
    r = k.r
    long, mid = s1 - s0, (s0 + s1) / 2
    # Never the same twice running, and more of what is not dyed than of any colour.
    k.turn = getattr(k, "turn", 0)

    def pick():
        k.turn += 1
        return dyes[k.turn % len(dyes)] * r.uniform(0.9, 1.1)

    top = min(3.14, tie - 0.62)
    if kind == "door":
        with k.on(mid, d0 + 0.6):
            corner_goods(k, h, s0 + 0.75, d0 + 0.45)
        return
    if kind == "empty":
        # A bay that nobody rents: its shutter is down.
        f = along(h, s1 - 0.5, d0 + 0.03)
        with k.on(mid, d0 + 0.3):
            for x in np.arange(0, long - 1.0, 0.24):
                k.plain(k.oak, f, (x + 0.004, x + 0.236), (0.1, 2.3), (0, 0.045), BOARD * 0.42 * r.uniform(0.8, 1.2))
            for y in (0.55, 1.75):
                k.beam(f.at(-0.05, y, 0.07), f.at(long - 0.95, y, 0.07), 0.05, 0.12, BOARD * 0.4, chip=0.005)
            k.chest(along(h, mid - 0.4, d0 + 0.42, turn=4), 1.0, 0.52, 0.5)
            k.barrel(along(h, mid + 0.75, d0 + 0.45), 0.29, 0.78, BOARD * 0.9)
        return
    with k.on(mid, d0 + 1.0):
        if "shelves" in kind:
            # Their ends stay clear of the cloth on the arm by the first post.
            k.shelves(along(h, s1 - 0.12, d0 + 0.06), long - 0.6, 2.3, 0.6, (*PLAIN, *PLAIN[:4], *BRIGHT[:6]))
        if "hang" in kind:
            f = along(h, s1 - 0.12, d0 + 0.45)
            k.pole(f.at(0, top, 0), f.at(long - 0.24, top, 0), 0.034, OAK, n=6, thin=1.0)
            x = 0.10
            while x < long - 0.75:
                w = min(r.uniform(0.50, 0.95), long - 0.35 - x)
                way = r.choice(["hooks", "hooks", "hooks", "thrown", "rag"])
                foot = r.uniform(0.25, 0.85) if way != "rag" else top - r.uniform(0.8, 1.4)
                k.hanging(f.on(x, 0, r.uniform(-0.05, 0.06)), w, top - 0.03, foot, pick() if way != "rag" else CREAM * 0.92, way, rows=5, fine=3.6)
                x += w - r.uniform(-0.03, 0.14)
        # From each post an arm reaches out with cloth on it, so that the colours show from far down the
        # hall. A rope from the tie beam bears its end.
        f = h.g.on(d0 + 0.10, 0, s0 + 0.24)
        y = top + 0.12
        k.pole(f.at(0, y, 0), f.at(1.58, y, 0), 0.034, OAK, n=6, thin=1.0)
        k.rope([f.at(1.50, y, 0), f.at(1.50, tie - 0.12, -0.24)], 0.013, HEMP)
        k.pole(f.at(0.02, y - 0.42, 0), f.at(0.44, y - 0.02, 0), 0.02, IRON, k.iron, 5, 1.0)
        x, n = 0.10, 0
        while x < 1.15:
            w = r.uniform(0.40, 0.72)
            way = "hooks" if n % 3 != 2 else "thrown"
            k.hanging(f.on(x, 0, r.uniform(-0.06, 0.06)), min(w, 1.52 - x), y - 0.04, r.uniform(0.18, 0.75), pick(), way)
            x += w - r.uniform(0.02, 0.12)
            n += 1
        if r.random() < 0.5:
            k.hanging(f.on(1.10, 0, 0.10), 0.36, y + 0.03, y - r.uniform(0.8, 1.3), CREAM * 0.92, "rag")
        if "table" in kind:
            t = along(h, mid + 0.17, d0 + 1.42)
            # Clear of the cloth on the arm by the first post.
            wide, high = long - 0.56, r.uniform(0.78, 0.88)
            k.board(t, wide, 0.84, high)
            trade = next((make for name, make in (("caps", caps), ("hoses", hoses)) if name in kind), None)
            if trade:
                # The dice fall for the rest of the hall as they did when bolts lay here.
                with k.aside():
                    goods(k, t, wide, 0.84, high, pick, PLAIN, thrown_dye)
                dice, k.r = k.r, np.random.default_rng(4100 + int(mid * 10))
                trade(k, t, wide, 0.84, high)
                k.r = dice
            else:
                goods(k, t, wide, 0.84, high, pick, PLAIN, thrown_dye)
            if r.random() < 0.7:
                k.basket(t.on(r.uniform(-0.5, 0.5), 0, 0.02), 0.24, 0.32, full=None)
            else:
                k.chest(t.on(r.uniform(-0.4, 0.4), 0, 0), 0.8, 0.42, 0.42, solid=False)
        if "pile" in kind:
            heap(k, along(h, mid + 0.1, d0 + 1.32), 3, min(2.1, long - 0.7), 0.15, [(BLUE, OAT, PLUM, GREY, SAFFRON, OAT), (OAT, BRICK, SAFFRON, BLUE, OAT, PLUM), (SAFFRON, PLUM, OAT, OAT, BLUE, BRICK)][k.turn % 3])
            k.barrel(along(h, s0 + 0.55, d0 + 1.0), 0.25, 0.72, BOARD * 0.9, solid=False)
        if "bales" in kind:
            for j in range(2):
                k.bale(along(h, s0 + 0.95 + j * 1.35, d0 + 1.0, turn=r.uniform(-4, 4) + 90), 1.35, 0.95, 0.72)
            k.bale(along(h, s0 + 1.6, d0 + 0.95, 0.70, turn=r.uniform(-6, 6) + 90), 1.3, 0.92, 0.70)
        out = 1.90 if "table" in kind or "pile" in kind or "bales" in kind else 1.72
        k.solid(h.g, (d0, d0 + out), (s0 + 0.16, s1 - 0.10), (0, top))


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


@loose
def low_table(k, h, s, d, long, count, r, dyes, high=0.42):
    """Long bolts on a low stand by the kerb, their ends to whoever comes from the Wickmarket."""
    with k.on(s, d):
        f = along(h, s, d)
        wide = 2 * r * count + 0.1
        for x in (-long * 0.34, long * 0.34):
            for z in (-wide / 2 + 0.05, wide / 2 - 0.05):
                k.beam(f.at(x, 0, z), f.at(x, high - 0.08, z), 0.1, 0.1, OAK, up=f.z, chip=0.012)
            k.beam(f.at(x, high - 0.06, -wide / 2 - 0.1), f.at(x, high - 0.06, wide / 2 + 0.1), 0.11, 0.12, OAK, chip=0.015)
        for z in (-wide / 2, wide / 2):
            k.beam(f.at(-long * 0.40, high + 0.05, z), f.at(long * 0.40, high + 0.05, z), 0.05, 0.10, OAK, chip=0.01)
        k.pile(f.on(0, high, 0), count, long, r, dyes, solid=False, wedge=False)
        k.solid(f, (-long / 2, long / 2), (-wide / 2 - 0.05, wide / 2 + 0.05), (0, high + r * (2 + 1.7 * (count - 1))))


@loose
def bench(k, h, s, d, long, dyes, high=0.80, deep=0.62):
    """A stout bench by the kerb, and cloth that somebody has thrown over it."""
    with k.on(s, d):
        f = along(h, s, d)
        k.board(f, long, deep, high, BOARD * 0.7)
        k.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high + 0.35))
        w = long * k.r.uniform(0.55, 0.68)
        k.rumple(f.on(-long / 2 + w / 2 + 0.06, high, 0, turn=180), w, deep - 0.04, 0.10, dyes[0], over=0.42)
        k.stack(f.on(long / 2 - 0.36, high, deep / 2 - 0.06), 0.52, deep * 0.8, 4, dyes)


@loose
def corner_goods(k, h, s, d, turn=0.0, tall=True):
    """A cask, a chest and a basket that stand together by a post."""
    with k.on(s, d):
        f = along(h, s, d, turn=turn)
        k.chest(f, 0.85, 0.46, 0.46, solid=False)
        k.solid(f, (-0.425, 0.425), (-0.23, 0.23), (0, 0.75))
        k.stack(f.on(0.05, 0.47, 0.18), 0.5, 0.36, 3, (OAT, GREY, CREAM))
        if tall:
            k.barrel(f.on(0.72, 0, 0.02), 0.25, 0.74, BOARD * 0.9)


def lamps(k, h, spots, y, size=0.16, strong=0.85):
    """They hang to the side, by the counters, where somebody has to see what is cut."""
    for s, d in spots:
        k.lamp(h.g.on(d, y, s), size, 7.5, strong)


def corners(k, h, s, d):
    """Where the kerb turns at both ends."""
    for at in s:
        quoin(k, h, at, d)


@loose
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


BRIGHT = (NAVY, WOAD, MADDER, OCHRE, GOLD, CREAM, WINE, OCHRE, OAT, WOAD, OCHRE, MADDER, RUSSET, CREAM, OCHRE, MOSS, GREY, MADDER, GOLD)
PLAIN = (CREAM, OAT, GREY, OAT, CREAM, RUSSET)


def roofs(k, h, d0, d1, tie, high, low, stout=()):
    """Two roofs in a row on the same posts. The hail broke the second, and it was built up again lower, so that
    the sky shines in through the louvres of the gable between them. `high` and `low` are (from, to, bays,
    pitch)."""
    a, cut, n, pitch = high
    _, b, m, less = low
    spots = np.linspace(a + 0.25, cut - 0.15, n + 1)
    one = Roof(k, h, a, cut, d0, d1, tie, n, pitch, spots)
    one.frame(stout=stout)
    two = Roof(k, h, cut + 0.02, b, d0, d1, tie, m, less, [spots[-1], *np.linspace(spots[-1], b - 0.25, m + 1)[1:]])
    two.frame(stout=[s - n for s in stout])
    one.gable(a, -1)
    one.gable(cut, 1, foot=0.70, verge=0.22)
    one.solids()
    two.solids()
    return one, two, [*spots, *two.ss[1:]]


def first(k, h):
    """The end at the Wickmarket. The waggon of Brede comes so near that its posts stand in the old wall."""
    d0, tie = -6.4, 3.85
    house(k, h, d0, door=("left", h.W - 8.175, h.W - 6.825), dormers=((6.0, 1.7), (17.0, 1.5)), rise=4.4)
    k.turn = 1
    one, two, ss = roofs(k, h, d0, 0.0, tie, (0.0, 13.9, 4, 0.98), (13.9, 24.0, 3, 0.66), stout=(2, 5))
    one.tiles([(-9, 7.0, TILE[1]), (7.0, 10.4, NEW), (10.4, 13.9, TILE[1] * 0.92)], ends=(0.45, 0.22))
    two.tiles([(13.9, 99, TILE[1] * 1.08)], ends=(0.0, 0.45), light=(17.0, 21.0))
    two.gable(24.0, 1)
    floor(k, h, (-0.7, 24.6), (d0, 0.32))
    kerb(k, h, (-0.5, 24.4), 0.48)
    for s in (-0.7, 24.6):
        sill(k, h, s, (d0, 0.30))
    corners(k, h, (-0.7, 24.6), 0.48)
    wall_of(k, h, d0, h.L, ((8.6, "window"), (15.6, "door"), (18.8, "window")), tie)
    kinds = ("table hang", "shelves pile", "table hang", "shelves table", "door", "table hang", "bales")
    for s0, s1, kind in zip(ss, ss[1:], kinds):
        bay(k, h, s0, s1, d0, kind, PLAIN if "bales" in kind else BRIGHT, tie)
    low_table(k, h, 2.6, -1.15, 2.2, 3, 0.135, (PLUM, OAT, BLUE, SAFFRON, PLUM, OAT))
    for n in (0, 2, 5):
        rail(k, h, ss[n] + 0.17, ss[n + 1] - 0.17, -0.2)
    bench(k, h, 8.8, -0.85, 2.0, (GOLD, CREAM, OAT))
    corner_goods(k, h, 6.2, -0.80)
    with k.on(13.4, -1.6):
        k.barrow(along(h, 13.4, -1.45, turn=6), (BLUE, BRICK, OAT, SAFFRON))
    with k.on(17.6, -1.2):
        heap(k, along(h, 18.4, -1.15), 3, 1.9, 0.14, (BRICK, OAT, BLUE, SAFFRON, OAT, PLUM), solid=True)
    lamps(k, h, ((ss[2], d0 + 2.3), (ss[5], d0 + 2.3)), tie - 0.2)
    tackle(k, h, 5.2, 0.0, tie, 1.9)
    tackle(k, h, 16.6, 0.0, tie, 1.7, load=True)


def under_floor(k, h, s0, s1, deep, ceiling, dark=0.55):
    """Joists and boards over an arcade."""
    g = h.g
    k.tint(k.core, BOARD * dark * 0.35, 0.05)
    k.core.quad(g.at(-deep, ceiling + 0.20, s0), g.at(0.05, ceiling + 0.20, s0), g.at(0.05, ceiling + 0.20, s1), g.at(-deep, ceiling + 0.20, s1), normal=-UP)
    for s in np.arange(s0 + 0.25, s1 - 0.1, 0.62):
        k.beam(g.at(-deep, ceiling + 0.10, s), g.at(0.10, ceiling + 0.10, s), 0.15, 0.2, POST * k.r.uniform(0.75, 1.05), chip=0.012, cut=2.0)


# The ways through the end walls of the fourth hall: how far in they begin and end, and how high they are.
GATE = (1.5, 4.0, 2.75)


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
            continue
        # The wall of the house has a way through it, and this is its inside, with the sides of the way. The dice
        # fall for what lies in the hall as they did before it was there.
        near, far, top = GATE
        dice = k.r.bit_generator.state
        k.panel(w, deep, ceiling + 0.2, ((deep - far, deep - near, 0.0, top) if way > 0 else (near, far, 0.0, top),), WALLING * 0.9, m=k.rubble, z=0.0, foot=DEEP, step=2.6)
        a, b = (0.0, s) if way > 0 else (s, h.L)
        k.tint(k.rubble, WALLING * 0.9, 0.04)
        for d, look in ((-near, -g.x), (-far, g.x)):
            k.rubble.quad(g.at(d, DEEP, a), g.at(d, DEEP, b), g.at(d, top, b), g.at(d, top, a), normal=look)
        k.rubble.quad(g.at(-far, top, a), g.at(-near, top, a), g.at(-near, top, b), g.at(-far, top, b), normal=-UP)
        k.r.bit_generator.state = dice
    k.panel(h.f.on(h.L - s1, 0, -deep), s1 - s0, ceiling + 0.2, (), WALLING * 0.9, m=k.rubble, z=0.0, foot=DEEP, step=1.5)
    # Where an end is open one walks in over the foot of the old wall.
    floor(k, h, (s0 - 0.05 if ends[0] else -0.1, s1 + 0.05 if ends[1] else h.L + 0.1), (-deep, 0.30))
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
        k.beam(h.g.at(0.03, FLOOR + 0.04, a), h.g.at(0.03, FLOOR + 0.04, b), 0.26, 0.3, GREYED * 0.80, chip=0.025, cut=1.8)


def third(k, h):
    """Where cloth is measured. The iron ell stands under the first bays, for everybody to use."""
    d0, d1, tie = -3.0, 3.4, 4.1
    house(k, h, d0, door=("right", 7.325 - 3.0, 8.675 - 3.0), dormers=((8.0, 1.7), (20.0, 1.9)), rise=4.7)
    k.turn = -1
    one, two, ss = roofs(k, h, d0, d1, tie, (0.2, 13.4, 4, 0.98), (13.4, 26.6, 4, 0.64), stout=(3, 6))
    one.tiles([(-9, 9.9, TILE[3]), (9.9, 13.4, SLATE)], ends=(0.45, 0.22))
    two.tiles([(13.4, 20.0, TILE[3] * 0.95), (20.0, 99, NEW * 0.92)], ends=(0.0, 0.45))
    two.gable(26.6, 1)
    floor(k, h, (-0.5, 27.1), (d0, d1 + 0.05))
    kerb(k, h, (-0.3, 26.9), d1 + 0.2)
    for s in (-0.5, 27.1):
        sill(k, h, s, (d0, d1 + 0.02))
    corners(k, h, (-0.5, 27.1), d1 + 0.2)
    wall_of(k, h, d0, h.L, ((5.2, "window"), (15.0, "window"), (21.4, "door")), tie)
    kinds = ("hang table", "shelves table", "table hang", "table hang", "shelves pile", "table hang", "door", "bales hang")
    for s0, s1, kind in zip(ss, ss[1:], kinds):
        # The cloth on the first table lies in front as one comes in, and in its shade a wine red is black.
        bay(k, h, s0, s1, d0, kind, PLAIN if kind == "bales" else BRIGHT, tie, OAT if s0 == ss[0] else None)
    # As one comes in from the Wickmarket: linen on a table, bolts that point down the hall, and the ell.
    bench(k, h, 2.35, 2.62, 1.6, (CREAM * 0.9, PLUM, OAT, BLUE), high=0.74, deep=0.72)
    low_table(k, h, 5.15, 2.42, 2.4, 3, 0.135, (PLUM, OAT, SAFFRON, PLUM, CREAM, BLUE))
    with k.on(4.6, -0.70):
        f = along(h, 4.5, -0.55, turn=14)
        k.ell(f)
        # A length of pale cloth lies under the iron, and hangs down before the beam. The rest of it is behind.
        k.drape(f.on(-0.60, 0.948, 0.20), 1.36, 0.34, 0.62, CREAM * 1.25)
        k.bolt(f.on(-0.05, 0.94, -0.17), 1.30, 0.085, CREAM)
    with k.on(9.4, 2.35):
        k.barrow(along(h, 9.6, 2.45, turn=3), (OAT, BLUE, PLUM, SAFFRON))
    corner_goods(k, h, 13.9, 2.75)
    bench(k, h, 16.4, 2.62, 1.8, (MADDER, CREAM, OAT))
    low_table(k, h, 19.9, 2.50, 1.9, 3, 0.13, (BLUE, OAT, BRICK, SAFFRON, GREY, PLUM))
    for n in (1, 5):
        rail(k, h, ss[n] + 0.17, ss[n + 1] - 0.17, d1 - 0.2)
    lamps(k, h, ((ss[2], d0 + 2.25), (ss[5], d0 + 2.25)), tie - 0.2)
    tackle(k, h, 7.4, d1 - 0.05, tie, 2.0)
    tackle(k, h, 18.6, d1 - 0.05, tie, 1.8, load=True)
    for n in (2, 4):
        k.tally(h.g.on(d1 - 0.2 - 0.18, 1.85, ss[n], turn=-90), 3)
    # The house goes on past the last post. In the city that climbs there is no street under it, so the floor
    # has to go on as well, but only within the old wall: the wool carts stand before it.
    end = h.L + 0.4
    floor(k, h, (27.1, end), (d0, 0.05), kerb_at=d1 + 0.05)
    kerb(k, h, (27.3, end - 0.2), 0.2)
    sill(k, h, end, (d0, 0.02))
    corners(k, h, (end,), 0.2)


def fourth(k, h):
    """The hall with the map of the roads. An arcade on either side of it."""
    deep, ceiling = 5.0, 3.0
    house(k, h, 0.0, open_front=True, blank=(h.L - 18.6, h.L - 10.4), dormers=((5.0, 1.8), (24.0, 1.8)), rise=4.4,
          openings=dict(right=((GATE[0], GATE[1], 0.0, GATE[2]),), left=((h.W - GATE[1], h.W - GATE[0], 0.0, GATE[2]),)), door=("back", h.L - 15.175, h.L - 13.825))
    k.solids.pop()
    a, b = (0.4, 10.0), (19.0, 28.6)
    for (s0, s1), bays, kinds, ends in ((a, 3, ("shelves", "table hang", "shelves pile"), (False, True)), (b, 3, ("table caps hang", "table hoses hang", "bales"), (True, False))):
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
    up = lofty.LOFTS[5]
    form = dict(door=("left", h.W - 8.675, h.W - 7.325), loft=True, dormers=((13.5, 2.2),), rise=4.9, ends=(0, 1))
    anew(k, lambda: house(k, h, d0, **form), lambda: house(k, h, d0, **form, ways=lofty.ways(5, h.L, h.W + d0), openings=dict(front=((h.L - up.door[1], h.L - up.door[0], lofty.LAND, lofty.HEAD),))))
    k.turn = 2
    one, two, ss = roofs(k, h, d0, d1, tie, (0.2, 13.4, 4, 0.92), (13.4, 26.8, 4, 0.62), stout=(4, 5))
    one.tiles([(-9, 6.6, TILE[5]), (6.6, 13.4, TILE[5] * 1.12)], ends=(0.45, 0.22))
    two.tiles([(13.4, 20.2, NEW), (20.2, 99, TILE[5] * 0.94)], ends=(0.0, 0.45))
    two.gable(26.8, 1, slats=False)
    floor(k, h, (-0.5, 27.4), (d0, d1 + 0.05))
    kerb(k, h, (-0.3, 27.2), d1 + 0.2)
    for s in (-0.5, 27.4):
        sill(k, h, s, (d0, d1 + 0.02))
    corners(k, h, (-0.5, 27.4), d1 + 0.2)
    wall_of(k, h, d0, h.L, ((8.5, "window"), (11.6, "door"), (21.9, "window")), tie)
    kinds = ("table hang", "shelves pile", "table hang", "door", "table hang", "shelves table", "table hang", "table hang")
    for s0, s1, kind in zip(ss, ss[1:], kinds):
        if s0 == ss[0]:
            # The way up to the loft is where the first table was.
            with k.aside():
                bay(k, h, s0, s1, d0, kind, BRIGHT, tie)
            continue
        bay(k, h, s0, s1, d0, kind, BRIGHT, tie)
    low_table(k, h, 3.6, 3.55, 2.3, 3, 0.135, (BRICK, OAT, BLUE, PLUM, SAFFRON, OAT))
    bench(k, h, 8.5, 3.75, 2.1, (WOAD, OAT, CREAM))
    with k.on(15.3, 3.0):
        k.barrow(along(h, 15.2, 3.35, turn=-4), (SAFFRON, OAT, PLUM, BLUE))
    low_table(k, h, 18.4, 3.50, 2.0, 3, 0.14, (BLUE, GREY, PLUM, OAT, SAFFRON, CREAM))
    with k.on(23.6, 3.4):
        heap(k, along(h, 24.0, 3.45), 3, 1.8, 0.14, (OAT, PLUM, SAFFRON, BLUE, OAT, BRICK), solid=True)
    for n in (1, 4):
        rail(k, h, ss[n] + 0.17, ss[n + 1] - 0.17, d1 - 0.2)
    # They stretch and shear in the middle of the longest hall.
    for s, turn in ((5.6, 4), (18.9, -5)):
        with k.on(s, -0.15):
            t = along(h, s, -0.10, turn=turn)
            k.board(t, 2.0, 0.8, 0.84)
            k.solid(t, (-1.0, 1.0), (-0.4, 0.4), (0, 1.2))
            goods(k, t, 2.0, 0.8, 0.84, lambda: (GOLD, WOAD, MADDER)[int(k.r.integers(3))], PLAIN)
    lamps(k, h, ((ss[2], d0 + 2.25), (ss[5], d0 + 2.25)), tie - 0.2)
    tackle(k, h, 6.2, d1 - 0.05, tie, 2.0)
    tackle(k, h, 21.4, d1 - 0.05, tie, 1.8, load=True)
    lofty.way_up(k, h, up)


def sixth(k, h):
    """The end at Coswald's Yard. A stair goes up to the loft, and its louvres look over to the yard."""
    d0, d1, tie = -4.4, 2.4, 4.4
    up = lofty.LOFTS[6]
    form = dict(door=("back", h.L - 12.175, h.L - 10.825), loft=True, dormers=((7.0, 1.7),), rise=4.6, ends=(1, 1))
    anew(k, lambda: house(k, h, d0, **form), lambda: house(k, h, d0, **form, ways=lofty.ways(6, h.L, h.W + d0), openings=dict(front=((h.L - up.door[1], h.L - up.door[0], lofty.LAND, lofty.HEAD),))))
    roof = Roof(k, h, 0.6, 22.8, d0, d1, tie, 7)
    roof.frame(stout=(2,))
    roof.tiles([(-9, 9.0, TILE[6]), (9.0, 12.4, SLATE), (12.4, 99, TILE[6] * 0.94)], light=(4.0, 8.4))
    k.turn = 4
    roof.gable(0.6, -1, slats=False)
    roof.gable(22.8, 1)
    roof.solids()
    floor(k, h, (-0.4, 23.1), (d0, d1 + 0.05))
    kerb(k, h, (-0.2, 22.9), d1 + 0.2)
    for s in (-0.4, 23.1):
        sill(k, h, s, (d0, d1 + 0.02))
    corners(k, h, (-0.4, 23.1), d1 + 0.2)
    wall_of(k, h, d0, h.L, ((5.0, "window"), (11.4, "window")), tie)
    kinds = ("table hang", "shelves pile", "table hang", "shelves table", "bales hang")
    for s0, s1, kind in zip(roof.ss, roof.ss[1:], kinds):
        bay(k, h, s0, s1, d0, kind, PLAIN if "bales" in kind else BRIGHT, tie)
    anew(k, lambda: stair(k, h, roof.ss[5] + 0.4, 22.3, d0, tie), lambda: lofty.way_up(k, h, up))
    anew(k, lambda: bridge(k, h, HALLS[5]), lambda: bridge(k, h, HALLS[5], y=lofty.FLOOR, open_=True))
    low_table(k, h, 3.6, -0.62, 2.1, 3, 0.135, (PLUM, SAFFRON, OAT, BLUE, OAT, PLUM))
    with k.on(9.6, -0.9):
        k.barrow(along(h, 9.8, -0.9, turn=5), (BRICK, OAT, BLUE, SAFFRON))
    corner_goods(k, h, 13.4, -0.4)
    lamps(k, h, ((roof.ss[2], d0 + 2.3), (roof.ss[5], d0 + 2.3)), tie - 0.2)
    # Where the long stair was.
    with k.on(roof.ss[5] + 1.5, d0 + 0.6):
        loose(k.shelves.__func__)(k, along(h, roof.ss[6] - 0.12, d0 + 0.06), roof.ss[6] - roof.ss[5] - 0.6, 2.3, 0.6, (*PLAIN, *PLAIN[:4], *BRIGHT[:6]))
        k.solid(h.g, (d0, d0 + 0.72), (roof.ss[5] + 0.16, roof.ss[6] - 0.10), (0, 3.0))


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
                # Up to the rail: the loft is shut, and nobody climbs it yet.
                k.solid(foot, (-0.6, 0.6), (z - run * 3, z + (0.1 if j == 0 else 0)), (0, rise * (j + 3) + 1.05))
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


def anew(k, old, new):
    """Something was made otherwise before. The dice fall for all that comes after it as they did then."""
    before, turn, count = k.r.bit_generator.state, getattr(k, "turn", 0), (len(k.lights), len(k.flues))
    with k.aside():
        old()
    after, then = k.r.bit_generator.state, getattr(k, "turn", 0)
    del k.lights[count[0]:], k.flues[count[1]:]
    k.r.bit_generator.state, k.turn = before, turn
    new()
    k.r.bit_generator.state, k.turn = after, then


def bridge(k, h, other, d=-6.3, wide=2.1, y=3.62, high=2.35, open_=False):
    """The bridge from the loft of this hall to that of the one before it, over the lane between them. One that is
    `open_` has its insides, and holes in the place of its windows."""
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
    # An open one ends within the outer wall of the loft. It comes to it askew, and its posts stood out of the limewash.
    skip = 0.06 if open_ else 0.0
    span = long - skip
    # One reads its floor by day without a lamp, though no sky is seen from it.
    planks = BOARD * (1.9 if open_ else 0.5)
    for z in (-wide / 2, wide / 2):
        k.beam(f.at(0.02 if open_ else -0.1, -0.14, z), f.at(long + 0.1, -0.14, z), 0.24, 0.30, OAK, chip=0.03, cut=1.2)
        for x, back in ((0.15, 1), (long - 0.15, -1)):
            k.strut(f.at(x, -1.35, z), f.at(x + back * 1.0, -0.26, z), 0.18, 0.22, OAK, bow=0.14, ends=(False, False))
    for x in np.arange(0.1, long, 0.26):
        k.plain(k.oak, f, (x - 0.125, x + 0.125), (-0.05, 0.0), (-wide / 2, wide / 2), planks, spread=0.2)
    for turn, z in ((0, wide / 2), (180, -wide / 2)):
        w = f.on(skip if turn == 0 else long, 0, z, turn=turn)
        hole = (span / 2, min(1.5, long - 1.2), 0.95, 1.9)
        if open_:
            hole = (hole[0] - hole[1] / 2, hole[0] + hole[1] / 2, *hole[2:])
            k.frame_wall(w, span, high, (), OAK * 0.9, wash, shutters=0, braces=True, stud=0.8, inner=(hole,))
            k.panel(w.on(span, 0, -0.10, turn=180), span, high + 0.1, ((span - hole[1], span - hole[0], *hole[2:]),), wash * 0.8, z=0.0)
            for x in hole[:2]:
                k.beam(w.at(x, hole[2] - 0.08, -0.03), w.at(x, hole[3] + 0.08, -0.03), 0.09, 0.16, OAK * 0.8, up=w.z, chip=0)
            for v in hole[2:]:
                k.beam(w.at(hole[0], v, -0.03), w.at(hole[1], v, -0.03), 0.16, 0.09, OAK * 0.8, chip=0)
            continue
        k.frame_wall(w, long, high, [hole], OAK * 0.9, wash, lit=1.0, shutters=0, braces=True, stud=0.8)
    for side in (-1, 1):
        k.slope(f.on(0, 0, 0, turn=90), (side * (wide / 2 + 0.35), high - 0.22), (0, high + 0.95), (0.04, long + 0.05), TILE[6], sag=0.02, thick=0.06, boards=0.3)
    k.ridge(f.on(0, 0, 0, turn=90), 0, high + 0.97, (0, long), sag=0.0)
    if not open_:
        k.solid(f, (0.05, long - 0.25), (-wide / 2 - 0.1, wide / 2 + 0.1), (-0.3, high + 0.6))
        return
    k.solid(f, (-0.05, long - 0.05), (-wide / 2 - 0.1, wide / 2 + 0.1), (-0.3, 0.0))
    k.solid(f, (-0.05, long - 0.05), (-wide / 2 - 0.1, wide / 2 + 0.1), (high - 0.05, high + 0.6))
    for side in (-1, 1):
        k.solid(f, (-0.05, long - 0.05), tuple(sorted((side * (wide / 2 - 0.11), side * (wide / 2 + 0.1)))), (0.0, high))


ALL = {1: first, 2: second, 3: third, 4: fourth, 5: fifth, 6: sixth}
