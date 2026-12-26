"""The houses of Tanners' Slip, one by one, and what lies before them."""
import numpy as np

from blocks import BLOCKS
from tanning import BARK, BOARD, BROWNS, BUFF, HEMP, IRON, LIMED, OAK, OLD, PALE, RAW, RUST, STONE, TANNED, UP, vec

# The oak is grey and nearly black here, and the lime has taken the colour of the bark.
POST, WEATHERED, BLACK = OAK * vec(0.60, 0.64, 0.69), vec(0.56, 0.50, 0.44), vec(0.40, 0.325, 0.265)
WALLING = STONE * 0.72
OCHRED, CHALKY, SMOKED = vec(0.62, 0.53, 0.40), vec(0.72, 0.65, 0.53), vec(0.53, 0.465, 0.375)
TILES = vec(0.96, 0.86, 0.78)
DEEP = -1.3
# The yard behind the houses at the bend lies so far below the lane in the city that climbs, at most.
YARD = -4.2


def sides(w, long, deep, out=0.0, y=0.0):
    """The frames of the two side walls and of the back, as one who stands before each sees it, with their lengths."""
    return dict(left=(w.on(0, y, -deep, turn=-90), deep + out), right=(w.on(long, y, out, turn=90), deep + out), back=(w.on(long, y, -deep, turn=180), long))


def shell(k, w, long, deep, high, out=0.0, y=0.0, wash=OCHRED, stone=False, skip=(), foot=DEEP, fine=()):
    """The other walls of a storey, that nobody comes near. Those that are `fine` one does come near."""
    for name, (f, n) in sides(w, long, deep, out, y).items():
        if name in fine and name not in skip:
            if stone:
                k.panel(f, n, high, ((n * 0.62, n * 0.62 + 0.75, 1.25, 2.15),), WALLING, m=k.rubble, z=0.0, foot=foot, step=0.9)
                k.window(f, n * 0.62, n * 0.62 + 0.75, 1.25, 2.15, base=POST, shutters=True)
            else:
                k.frame_wall(f, n, high, ((n * 0.27, 0.75, 0.95, 1.9), (n * 0.72, 0.75, 0.95, 1.9)), POST, wash, stud=0.9, lit=0.4, shutters=0.4)
    with k.remote():
        for name, (f, n) in sides(w, long, deep, out, y).items():
            if name in skip or name in fine:
                continue
            if stone:
                k.panel(f, n, high, (), WALLING, m=k.rubble, z=0.0, foot=foot if y == 0 else 0.0)
            else:
                k.frame_wall(f, n, high, (), POST, wash, stud=1.9, braces=True)


def jetty(k, w, long, y, back, out, base=POST, props=(), reach=0.95):
    """What bears a storey that stands `out` over the lane, from a wall that is `back` from the front line."""
    f = w.on(0, y, out)
    k.beam(w.at(0.02, y - 0.02, out - 0.10), w.at(long - 0.02, y - 0.02, out - 0.10), 0.24, 0.26, base, chip=0.03, cut=1.6)
    k.joists(f, (0.18, long - 0.18), -0.06, -0.10, out - back, base * 0.85, step=0.56, high=0.18)
    for x in (0.10, long - 0.10):
        k.beam(w.at(x, y - 0.03, back - 0.05), w.at(x, y - 0.03, out - 0.02), 0.20, 0.27, base, chip=0.02)
    for x in props:
        k.knee(w.at(x, y - reach, back + 0.05), w.at(x, y - 0.16, out - 0.16), base, 0.19, 0.22, bow=0.10)


def eaves(k, w, long, deep, out, eave, rise, tile=TILES, over=0.55, verge=0.35, timber=POST, gables=(True, True), wash=OCHRED):
    """A roof with its ridge along the front."""
    f = w.on(0, 0, 0, turn=90)
    k.gable_roof(f, (-out, deep), (0, long), eave, rise, over=over, verge=verge, base=tile, timber=timber, barge=True)
    mid, half = (deep - out) / 2, (deep + out) / 2
    top = lambda x: max(0.0, rise * (1 - abs(x - half) / half))
    with k.remote():
        for name, wanted in zip(("left", "right"), gables):
            if wanted:
                g, n = sides(w, long, deep, out, eave)[name]
                k.panel(g, n, rise, (), wash, top, step=2.4)
                for t in (0.30, 0.70):
                    k.batten(g, (n * t, 0.0), (n * t, top(n * t) - 0.1), 0.17, timber)
    return mid


def gabled(k, w, long, deep, out, eave, rise, tile=TILES, over=0.45, verge=0.75, timber=POST, wash=OCHRED, window=True):
    """A roof with its gable to the lane."""
    k.gable_roof(w, (0, long), (-deep, out), eave, rise, over=over, verge=verge, base=tile, timber=timber)
    half = long / 2
    top = lambda x: max(0.0, rise * (1 - abs(x - half) / half))
    k.frame_wall(w.on(0, eave, out), long, rise, ((half, 0.8, 0.55, 1.65),) if window else (), timber, wash, top=top, stud=1.2, braces=False, sill=False)
    with k.remote():
        k.panel(w.on(long, eave, -deep, turn=180), long, rise, (), wash, top, step=2.4)


def solid_house(k, w, long, deep, y=9.0, out=0.0, foot=DEEP):
    k.solid(w, (0, long), (-deep, out), (foot, y))


def lantern(k, w, s, y, d, size=0.17, strong=0.8):
    """It hangs from an iron arm."""
    k.pole(w.at(s, y, d - 0.85), w.at(s, y + 0.05, d + 0.04), 0.018, IRON, k.iron, 5, 1.0, ends=False)
    k.pole(w.at(s, y - 0.42, d - 0.85), w.at(s, y, d - 0.30), 0.013, IRON, k.iron, 5, 1.0, ends=False)
    k.lamp(w.on(s, y + 0.02, d), size, 7.5, strong)


def hoist(k, w, s, y, d, low, back=1.9):
    """A beam under the gable with a wheel, a rope and a hook."""
    k.beam(w.at(s, y, d - back), w.at(s, y + 0.05, d + 0.95), 0.16, 0.19, POST, chip=0.015)
    k.beam(w.at(s, y - 0.95, d - 0.06), w.at(s, y - 0.12, d + 0.62), 0.12, 0.13, POST, chip=0.012)
    f = w.on(s, y - 0.10, d + 0.72, turn=90)
    k.rope([f.at(0, 0.18, 0.085), f.at(0, 0.02, 0.0), f.at(0, 0.18, -0.085)], 0.016, HEMP)
    k.pulley(f.on(0, -0.10, 0), 0.13, BOARD * 0.6)
    k.rope([f.at(0.12, -0.28, 0), f.at(0.12, low - y + 0.10, 0)], 0.017, HEMP)
    k.rope([f.at(-0.12, -0.28, 0), w.at(s + 0.7, 1.3, d - 0.35)], 0.014, HEMP)
    # The lower block hangs from the rope, as big as a head.
    g = f.on(0.12, low - y - 0.05, 0)
    for z in (-0.07, 0.07):
        k.plain(k.oak, g, (-0.11, 0.11), (-0.22, 0.16), (z - 0.018, z + 0.018), BOARD * 0.55, spread=0.05)
    k.pulley(g.on(0, -0.03, 0), 0.10, BOARD * 0.7)
    k.pole(g.at(0, -0.22, 0), g.at(0, -0.36, 0), 0.016, IRON, k.iron, 5, 1.0)
    k.pole(g.at(0, -0.36, 0), g.at(0.09, -0.42, 0), 0.016, IRON, k.iron, 5, 1.0)


def workroom(k, b):
    """An open room under the house, where hides are trimmed and hung. It is the first thing on the left."""
    w, long, deep = b.w, b.long, b.deep
    high, OUT = 3.05, 0.62
    shell(k, w, long, deep, high + 0.2, stone=True, skip=("left", "right"))
    # Its near end is open as well, but for a piece of wall at the back.
    back = 1.9
    for f, n in ((w.on(0, 0, -deep, turn=-90), deep - back), (w.on(0.32, 0, -back, turn=90), deep - back), (w.on(0, 0, -back), 0.32)):
        k.panel(f, n, high + 0.2, (), WALLING, m=k.rubble, z=0.0, foot=DEEP, step=0.9)
    k.beam(w.at(0.16, high - 0.14, -deep), w.at(0.16, high - 0.14, 0.1), 0.30, 0.32, POST, chip=0.03, cut=1.5)
    k.beam(w.at(0.13, high + 0.12, -deep), w.at(0.13, high + 0.12, OUT - 0.1), 0.24, 0.28, POST, chip=0.02, cut=1.5)
    with k.near_only():
        k.panel(w.on(0, 0, -deep + 0.02), long, high, (), WALLING * 0.55, m=k.rubble, z=0.0, foot=DEEP)
        k.tint(k.core, BLACK * 0.5, 0.04)
        k.core.quad(w.at(0, high, -deep), w.at(long, high, -deep), w.at(long, high, OUT), w.at(0, high, OUT), normal=-UP)
    posts = (0.18, 2.9, 5.7, long - 0.18)
    for s in posts:
        with k.on(s, 0):
            k.block(w, (s - 0.24, s + 0.24), (-0.6, 0.16), (-0.24, 0.24), STONE * 0.55, 0.03, worn=0.4, skip="d")
        with k.heavy():
            k.beam(w.at(s, 0.1, 0), w.at(s, high - 0.12, 0), 0.30, 0.30, POST, up=w.z, chip=0.035)
        k.solid(w, (s - 0.17, s + 0.17), (-0.17, 0.17), (-0.6, high))
        for way in (-1, 1):
            if 0 < s + way < long:
                k.knee(w.at(s + 0.08 * way, high - 1.05, 0), w.at(s + 0.95 * way, high - 0.24, 0), POST, 0.18, 0.2, bow=0.12)
    k.beam(w.at(0, high - 0.14, 0), w.at(long, high - 0.14, 0), 0.30, 0.32, POST, chip=0.03, cut=1.5)
    jetty(k, w, long, high + 0.12, 0.0, OUT, props=posts, reach=1.0)
    # A bent prop that somebody put there when the beam gave.
    k.beam(w.at(0.02, 0, 1.12), w.at(0.24, high - 0.05, 0.16), 0.20, 0.21, WEATHERED * 0.8, up=w.z, chip=0.03, cut=1.0)
    up = w.on(0, high + 0.2, OUT)
    k.panel(up, long, 2.75, ((2.0, 2.8, 0.95, 1.95), (5.6, 6.4, 0.95, 1.95)), OCHRED, z=0.0, step=0.8)
    for x in (2.0, 5.6):
        k.window(up, x, x + 0.8, 0.95, 1.95, lit=x > 3, lead=True, base=POST, shutters=x < 3)
    for a, c in (((0.1, 0), (0.1, 2.75)), ((long - 0.1, 0), (long - 0.1, 2.75)), ((0, 2.66), (long, 2.66))):
        k.batten(up, a, c, 0.2, POST)
    shell(k, w, long, deep, 2.75, OUT, high + 0.2, SMOKED, fine=("left",))
    # A loft of upright boards over that, which leans out a little farther.
    loft, reach = high + 2.95, OUT + 0.38
    jetty(k, w, long, loft + 0.10, OUT, reach)
    k.planks(w.on(0, loft + 0.18, reach), long, 2.0, BOARD * vec(0.40, 0.40, 0.42), 0.26, battens=(0.1, 0.9))
    for x in (0.1, 2.9, 5.7, long - 0.1):
        k.batten(w.on(0, loft + 0.18, reach), (x, 0), (x, 2.0), 0.19, POST)
    shell(k, w, long, deep, 2.18, reach, loft, SMOKED)
    eaves(k, w, long, deep, reach, loft + 2.18, 2.9, TILES * 0.92)
    solid = lambda x, z, y: k.solid(w, x, z, y)
    solid((0, long), (-deep, -deep + 0.35), (DEEP, high))
    solid((0, 0.32), (-deep, -1.9), (DEEP, high))
    solid((-0.10, 0.14), (0.95, 1.22), (0, 0.9))
    solid((-0.04, 0.26), (0.42, 0.92), (0.9, 2.0))
    solid((0, long), (-deep, OUT + 0.38), (high, high + 5.1))
    # A lantern under the beam, where the hide is cut.
    k.lamp(w.on(2.05, high - 0.24, 0.34), 0.17, 7.5, 1.5)
    # Inside: two poles of hides, a rack, and a table with a hide that is being cut.
    k.pole_of_hides(w.on(0.45, 2.58, -0.36), 5.0, 6, (BUFF * 1.25, TANNED * 1.7, BUFF, RUST * 1.6, OLD * 1.5), (1.0, 1.75), 0.38)
    k.pole_of_hides(w.on(0.5, 2.62, -1.25), 5.4, 7, BROWNS, (0.95, 1.55), 0.40)
    k.pole_of_hides(w.on(0.7, 2.5, -2.4), 6.4, 8, (OLD, TANNED, RUST), (1.0, 1.5), 0.45)
    with k.on(7.1, -3.8):
        k.shelves(w.on(5.9, 0, -deep + 0.1), 2.4, 2.2, 0.6, (OLD, BUFF, TANNED, RAW))
    for x, z, r, y in ((5.2, -1.3, 0.31, 0.95), (7.7, -1.4, 0.30, 0.9)):
        with k.on(x, z):
            k.cask(w.on(x, 0, z), r, y)
    with k.on(1.9, 0.75):
        k.board(w.on(1.95, 0, 0.62), 2.6, 0.95, 0.88, BOARD * 0.5, solid=True)
        k.hide(w.on(1.70, 0.905, 0.72, pitch=-88, roll=8), 1.55, 1.5, RUST * 1.3, parts=(7, 12), curl=0.012)
        k.hide(w.on(2.85, 0.90, 0.42, pitch=-89, roll=-20), 1.3, 1.1, RAW, parts=(6, 9), curl=0.012)
        k.beam(w.at(1.35, 0.95, 0.85), w.at(1.77, 0.95, 0.77), 0.045, 0.012, IRON * 1.6, m=k.iron, chip=0)
    with k.on(4.6, 0.8):
        k.cask(w.on(3.72, 0, 0.66), 0.37, 1.04)
        k.tub_of_bark(w.on(4.55, 0, 0.95), 0.44, 0.60)
        k.cask(w.on(5.02, 0, 0.32), 0.30, 0.90)
        k.bark_sack(w.on(5.35, 0, 1.10), 0.29, 0.70)
        k.bark_sack(w.on(5.92, 0, 0.82), 0.28, 0.76)
        k.bark_sack(w.on(6.48, 0, 1.05), 0.27, 0.62)
        k.bark_sack(w.on(6.55, 0, 0.42), 0.27, 0.74, full=False)
        k.cask(w.on(7.35, 0, 0.55), 0.31, 0.88)
        k.hide(w.on(5.02, 0.93, 0.36, pitch=-84, roll=15), 0.95, 0.9, OLD, parts=(5, 8), curl=0.02)
    # What came yesterday stands before the house, where the lane begins.
    with k.on(-1.2, 1.0):
        k.tub_of_bark(w.on(-0.55, 0, 0.62), 0.44, 0.62)
        k.cask(w.on(-0.35, 0, -0.42), 0.36, 1.0)
        k.vat(w.on(-1.55, 0, -0.30), 0.62, 0.72, lid=False)
        k.bark_sack(w.on(-1.45, 0, 0.98), 0.30, 0.70)
        k.bark_sack(w.on(-2.05, 0, 0.72), 0.31, 0.62)
        k.bark_sack(w.on(-2.2, 0, 0.05), 0.28, 0.72, full=False)
        k.pile_of_hides(w.on(-3.45, 0, 0.35, turn=8), 1.45, 1.15, 17)
        k.cask(w.on(-2.45, 0, -0.75), 0.33, 0.95)


def sill(k, w, long):
    """The stone under a wall of boards. It shows at the end where the lane is lower than the floor."""
    k.panel(w, long, 0.07, (), WALLING * 0.7, m=k.rubble, z=0.01, foot=-0.9, step=2.4)


def rim(k, w, long, deep, y, last, out, tone):
    """What one sees between two courses of which one stands out farther: the under side of it, or the top of the other.
    In four strips, for the middle of a whole one is hidden, and then the packer leaves it out."""
    k.tint(k.curb, tone * 0.8, 0.05)
    a, b = min(last, out), max(last, out)
    way = -UP if out > last else UP
    corner = lambda n, o: w.at(*(((-o, y, o), (long + o, y, o), (long + o, y, -deep - o), (-o, y, -deep - o))[n % 4]))  # noqa: E731
    for n in range(4):
        k.curb.quad(corner(n, a), corner(n + 1, a), corner(n + 1, b), corner(n, b), normal=way)


def firebreak(k, b, top=12.4, seed=7, patch=((0.80, 0.30, 0.38, 0.12), (0.15, 0.62, 0.30, 0.07)), black=1.0):
    """A wall as thick as a room, that stopped the fire of F.157. It stands out before the houses on either side."""
    w, long, deep = b.w, b.long, b.deep
    k.burnt(w, long, top, DEEP, seed, patch, step=0.36, black=black)
    for name, (f, n) in sides(w, long, deep).items():
        if name != "back":
            k.burnt(f, n, top, DEEP, seed + 3 + (name == "right"), ((0.90 if name == "left" else 0.10, 0.44, 0.10, 0.10), (0.70 if name == "left" else 0.35, 0.72, 0.12, 0.07)), step=0.70, black=black)
        else:
            with k.remote():
                k.panel(f, n, top, (), WALLING * 0.6, m=k.rubble, z=0.0, foot=DEEP)
    # Quoins, some of them new, and a coping in steps.
    y = 0.0
    n = 0
    while y < top - 0.02:
        h = min(k.r.uniform(0.27, 0.36) * (1 if y < 6.5 else 1.5), top - y)
        for side in (0, 1):
            a, c = (0.52, 0.30) if (n + side) % 2 else (0.30, 0.52)
            tone = STONE * k.r.uniform(0.34, 0.50) if k.r.random() < 0.25 else vec(0.13, 0.118, 0.108) * k.r.uniform(0.8, 1.7)
            x = (-0.03, a) if side == 0 else (long - a, long + 0.03)
            if y < 3.4:
                k.block(w, x, (y, y + h - 0.012), (-c, 0.035), tone, 0.022, worn=0.35, skip="b")
            else:
                k.plain(k.stone, w, x, (y, y + h - 0.012), (-c, 0.035), tone, skip="bud")
        y += h
        n += 1
    # Its crown: three courses, each farther out than the one below, a necking, and the pots of the flues in it.
    y, last = top, 0.0
    for out, high, tone in ((0.07, 0.20, 0.13), (0.16, 0.20, 0.15), (0.25, 0.24, 0.19), (0.10, 0.34, 0.14), (0.19, 0.16, 0.22)):
        rim(k, w, long, deep, y, last, out, STONE * tone)
        k.plain(k.curb, w, (-out, long + out), (y, y + high), (-deep - out, out), STONE * tone, skip="ud")
        y, last = y + high, out
    k.tint(k.curb, STONE * 0.2, 0.05)
    k.curb.quad(w.at(-last, y, last), w.at(long + last, y, last), w.at(long + last, y, -deep - last), w.at(-last, y, -deep - last), normal=UP)
    for j in range(3):
        k.lathe(k.tile, w.on(long / 2, y, -deep * (0.18 + 0.32 * j)), [(0.21, 0.0), (0.16, 0.55), (0.20, 0.62), (0.20, 0.72), (0.13, 0.72), (0.13, 0.2)], 8)
    solid_house(k, w, long, deep, top)
    lantern(k, w, long * 0.5, 3.5, 0.95)


def bark_store(k, b):
    """Boards from the ground to the eaves, and a loft that hangs out with a hoist under its roof."""
    w, long, deep = b.w, b.long, b.deep
    low, high = 3.35, 3.0
    # The wall of the store: two wide doors and boards between.
    k.planks(w, long, low, BOARD * 0.46, 0.27, battens=(0.12, 0.62, 0.93))
    sill(k, w, long)
    for x in (0.12, 2.7, 3.1, 6.0, 6.4, long - 0.12):
        k.beam(w.at(x, 0, 0.06), w.at(x, low, 0.06), 0.24, 0.22, POST * 0.9, up=w.z, chip=0.025, cut=1.4)
    for x in (4.5, 5.0):
        k.beam(w.at(x, 1.2, 0.11), w.at(x, 1.35, 0.11), 0.05, 0.02, IRON, up=w.z, m=k.iron, chip=0)
    shell(k, w, long, deep, low + 0.2, stone=True)
    out = 1.75
    jetty(k, w, long, low + 0.12, 0.0, out, POST * 0.9, props=(0.35, 2.9, 6.2, long - 0.35), reach=1.35)
    up = w.on(0, low + 0.2, out)
    k.planks(up, long, high, BOARD * 0.58, 0.24, battens=(0.08, 0.5, 0.95))
    # What shuts the slit between the wall below and the floor above.
    k.tint(k.core, POST * 0.5, 0.02)
    k.core.quad(w.at(0, low - 0.05, -0.03), w.at(long, low - 0.05, -0.03), w.at(long, low + 0.35, -0.03), w.at(0, low + 0.35, -0.03), normal=w.z)
    for x in (0.1, 2.3, 4.5, 6.7, long - 0.1):
        k.batten(up, (x, 0), (x, high), 0.2, POST, z=0.0, thick=0.16)
    for a, c in ((0.2, 2.2), (6.8, long - 0.2)):
        k.batten(up, (a, 0.2), (c, high - 0.2), 0.17, POST, z=0.0, thick=0.13)
    # The hatch of the loft stands open.
    k.tint(k.core, BLACK * 0.25, 0.02)
    k.core.quad(up.at(3.35, 0.35, 0.05), up.at(4.35, 0.35, 0.05), up.at(4.35, 2.25, 0.05), up.at(3.35, 2.25, 0.05), normal=up.z)
    leaf = up.on(4.42, 0, 0.10, turn=62)
    k.planks(leaf.on(0, 0.35, 0), 0.95, 1.9, BOARD * 0.6, 0.24, battens=(0.2, 0.8))
    shell(k, w, long, deep, high, out, low + 0.2, SMOKED)
    eaves(k, w, long, deep, out, low + high + 0.2, 3.5, TILES * vec(0.92, 0.9, 0.88), over=0.75, wash=SMOKED)
    hoist(k, w, 3.0, low + high - 0.05, out, 2.95)
    solid_house(k, w, long, deep, low + 0.1)
    k.solid(w, (0, long), (-deep, out), (low, low + high + 0.3))
    with k.on(1.6, 0.8):
        k.leaning(w.on(0.35, 0, 0.12), 5, 2.4)
        k.cask(w.on(2.05, 0, 0.62), 0.36, 0.98)
        k.cask(w.on(2.75, 0, 0.55), 0.31, 0.86)
        k.hide(w.on(2.05, 1.02, 0.66, pitch=-86, roll=25), 0.95, 0.85, OLD, parts=(5, 8), curl=0.02)
    with k.on(4.4, 0.7):
        k.stretcher(w.on(4.55, 0, 0.16), 1.3, 1.95, 0.55, RAW)
        k.tub_of_bark(w.on(3.45, 0, 0.62), 0.40, 0.58)
    with k.on(6.9, 0.7):
        k.bark_sack(w.on(6.35, 0, 0.45), 0.29, 0.8, full=False)
        k.bark_sack(w.on(6.95, 0, 0.62), 0.27, 0.66)
        k.board(w.on(7.95, 0, 0.62), 1.5, 0.75, 0.84, BOARD * 0.55, solid=True)
        k.pile_of_hides(w.on(7.95, 0, 0.62), 1.2, 0.62, 5, BROWNS, foot=0.74, solid=False)


def leaning_house(k, b, wash=CHALKY, storeys=(3.1, 2.75, 2.55), outs=(0.0, 1.0, 1.65), gable=True, door=True, rise=3.6, lit=0.4, fine=(), flakes=None, foot=DEEP):
    """Stone below, and two storeys of oak and plaster that each hang out over the one beneath."""
    w, long, deep = b.w, b.long, b.deep
    y = 0.0
    for n, (high, out) in enumerate(zip(storeys, outs)):
        f = w.on(0, y, out)
        if n == 0:
            holes = [(1.0, 2.15, 0.0, 2.35)] if door else []
            holes += [(long - 2.4, long - 1.6, 1.2, 2.2)]
            k.panel(f, long, high, holes, flakes if flakes is not None else WALLING, m=k.plaster if flakes is not None else k.rubble, z=0.0, foot=DEEP, step=0.8)
            if door:
                # The leaf goes on behind its posts, or one looks in past it from the side.
                k.planks(f.on(0.78, 0, -0.16), 1.59, 2.52, BOARD * 0.42, 0.23, battens=(0.18, 0.75))
                for a, c in (((0.94, 0), (0.94, 2.42)), ((2.21, 0), (2.21, 2.42))):
                    k.beam(f.at(*a, -0.02), f.at(*c, -0.02), 0.16, 0.22, POST, up=f.z, chip=0.02)
                k.beam(f.at(0.8, 2.46, -0.02), f.at(2.35, 2.46, -0.02), 0.22, 0.2, POST, chip=0.02)
            k.window(f, long - 2.4, long - 1.6, 1.2, 2.2, lit=k.r.random() < lit, base=POST, shutters=True)
            shell(k, w, long, deep, high, stone=True, fine=fine)
        else:
            jetty(k, w, long, y - 0.08, outs[n - 1], out, props=np.linspace(0.3, long - 0.3, 4) if n == 1 else (0.3, long - 0.3), reach=0.9)
            count = max(2, round(long / 2.6))
            spots = [(long * (j + 0.5) / count, k.r.uniform(0.7, 0.95), 0.95, 1.95) for j in range(count) if k.r.random() < 0.85]
            k.frame_wall(f, long, high, spots, POST, wash, stud=0.85, lit=lit, shutters=0.3)
            shell(k, w, long, deep, high, out, y, wash, fine=fine)
        y += high
    if gable:
        gabled(k, w, long, deep, outs[-1], y, rise, wash=wash)
    else:
        eaves(k, w, long, deep, outs[-1], y, rise, wash=wash)
    solid_house(k, w, long, deep, storeys[0], foot=foot)
    k.solid(w, (0, long), (-deep, outs[-1]), (storeys[0], y))


def S1(k, b):
    workroom(k, b)


def S2(k, b):
    firebreak(k, b)


def S3(k, b):
    bark_store(k, b)


def S4(k, b):
    leaning_house(k, b, CHALKY, gable=False, rise=3.4)


def S5(k, b):
    leaning_house(k, b, OCHRED, (3.1, 2.7, 2.6), (0.0, 0.95, 1.55), gable=True, rise=3.9)


def oriel(k, b, y0, storeys, out, wash, tile=TILES):
    """Upper rooms that were hung on a house of stone, on corbels, with a lean-to roof against its wall."""
    w, long = b.w, b.long
    # Corbels of stone, and knees that stand on them.
    for x in np.linspace(0.35, long - 0.35, 5):
        k.block(w, (x - 0.16, x + 0.16), (y0 - 1.25, y0 - 0.95), (-0.02, 0.34), STONE * k.r.uniform(0.34, 0.48), 0.05, worn=0.5, skip="b")
        k.knee(w.at(x, y0 - 0.95, 0.16), w.at(x, y0 - 0.2, out - 0.18), POST, 0.2, 0.22, bow=0.10)
    jetty(k, w, long, y0 - 0.08, 0.0, out)
    y = y0
    for high in storeys:
        f = w.on(0, y, out)
        count = max(2, round(long / 2.7))
        k.frame_wall(f, long, high, [(long * (j + 0.5) / count, 0.8, 0.95, 1.9) for j in range(count)], POST, wash, stud=0.8, lit=0.4, shutters=0.35)
        for name, (g, n) in sides(w, long, 0.0, out, y).items():
            if name != "back":
                k.frame_wall(g, n, high, (), POST, wash, stud=1.2, braces=False)
        y += high
    roof = w.on(0, 0, 0, turn=90)
    k.slope(roof, (-out - 0.5, y - 0.22), (0.02, y + 0.78), (-0.25, long + 0.25), tile, sag=0.04)
    k.rafters(roof, (-out - 0.5, y - 0.22), (0.02, y + 0.78), (-0.1, long + 0.1), POST)
    for s in (0.0, long):
        k.tint(k.plaster, wash, 0.03)
        k.plaster.face([w.at(s, y - 0.02, 0), w.at(s, y - 0.02, out), w.at(s, y + 0.72, 0)], w.x * (1 if s else -1), [(0, 0), (out, 0), (0, -0.7)])
    k.solid(w, (0, long), (0, out), (y0 - 0.2, y + 0.8))


def skim(k, b, wash, high=3.3):
    """The stone of the house that stands there, under old plaster that is coming off."""
    k.flaking(b.w, b.long, high, wash, foot=DEEP)


def shallow(k, b, spots):
    """What leans or hangs against a wall where people stand close."""
    w = b.w
    for kind, s in spots:
        with k.on(s, 0.3):
            if kind == "hides":
                k.pole_of_hides(w.on(s, 1.98, 0.24), 2.7, 4, (BUFF, RUST, RAW, TANNED, LIMED), (0.72, 1.35), 0.0)
            elif kind == "planks":
                k.leaning(w.on(s, 0, 0.05), 6, 2.1, lean=0.38)
            elif kind == "heap":
                k.pile_of_hides(w.on(s, 0, 0.32), 1.5, 0.50, 20)
            elif kind == "trestle":
                # A low pole on two pairs of legs, with hides thrown over it.
                for x in (0.12, 1.98):
                    for z in (0.06, 0.50):
                        k.beam(w.at(s + x, 0, z), w.at(s + x, 1.20, 0.28), 0.07, 0.08, POST, chip=0.01)
                k.pole_of_hides(w.on(s, 1.22, 0.28), 2.1, 3, (RUST * 1.4, LIMED, TANNED * 1.3, RAW), (0.98, 1.9), 0.46)
                k.solid(w, (s, s + 2.1), (0.03, 0.52), (0, 1.25))
            elif kind == "frame":
                k.stretcher(w.on(s, 0, 0.04), 1.25, 1.95, 0.36, LIMED, solid=False)


def N1(k, b):
    skim(k, b, OCHRED * 0.92)
    oriel(k, b, 3.35, (2.7,), 1.55, OCHRED)
    shallow(k, b, (("planks", 0.35), ("frame", 2.7), ("hides", 3.6), ("trestle", 6.5), ("heap", 9.45)))
    lantern(k, b.w, 1.2, 3.0, 1.45, strong=0.8)
    lantern(k, b.w, 6.2, 2.95, 1.05, strong=0.8)


def N2(k, b):
    skim(k, b, CHALKY * 0.9)
    oriel(k, b, 3.35, (2.7, 2.5), 1.65, CHALKY)
    shallow(k, b, (("hides", 0.5), ("frame", 4.2), ("planks", 5.2), ("frame", 7.3)))


def N3(k, b):
    leaning_house(k, b, OCHRED, (3.1, 2.7, 2.6), (0.0, 1.0, 1.65), gable=True, rise=3.6, fine=("left", "right"))
    with k.on(5.4, 0.3):
        k.leaning(b.w.on(3.4, 0, 0.03), 4, 2.0, lean=0.16)


def E1(k, b):
    leaning_house(k, b, SMOKED, (3.1, 2.7, 2.6), (0.0, 1.0, 1.6), gable=False, rise=3.4, fine=("right",))
    # The corner between this house and the next, where the lane turns: hides on frames, and a heap of them.
    w = b.w
    with k.on(b.long + 0.9, -2.0):
        g = w.on(b.long, 0, 0, turn=90)
        k.stretcher(g.on(1.2, 0, 0.05), 1.35, 2.0, 0.42, RAW)
        k.stretcher(g.on(2.75, 0, 0.05), 1.25, 1.9, 0.42, LIMED)
        k.pile_of_hides(g.on(4.5, 0, 0.75, turn=-6), 1.3, 1.0, 13)
        k.bark_sack(g.on(5.5, 0, 0.5), 0.28, 0.72)
        lantern(k, g, 2.65, 2.95, 0.75, strong=0.9)


def shed(k, b):
    """A roof on posts before the place where three men scrape, with beams, frames and vats beneath it."""
    w, long, deep = b.w, b.long, b.deep
    high = 3.2
    with k.near_only():
        k.planks(w.on(0, 0, -deep + 0.05), long, high + 1.2, BOARD * 0.5, 0.26)
    shell(k, w, long, deep, high, stone=True, skip=("left", "right"))
    for x in (0.15, 3.0, 6.0, long - 0.15):
        with k.on(x, 0):
            k.block(w, (x - 0.22, x + 0.22), (-0.6, 0.14), (-0.22, 0.22), STONE * 0.55, 0.03, worn=0.4, skip="d")
        with k.heavy():
            k.beam(w.at(x, 0.08, 0), w.at(x, high, 0), 0.26, 0.26, POST, up=w.z, chip=0.03)
        k.solid(w, (x - 0.15, x + 0.15), (-0.15, 0.15), (-0.6, high))
        k.beam(w.at(x, high + 1.3, -deep), w.at(x, high - 0.05, 0.6), 0.15, 0.18, POST, chip=0.015)
        k.beam(w.at(x, high + 0.02, -deep), w.at(x, high + 0.02, 0.1), 0.2, 0.22, POST, chip=0.02)
    k.beam(w.at(0, high - 0.02, 0), w.at(long, high - 0.02, 0), 0.24, 0.26, POST, chip=0.025, cut=1.6)
    roof = w.on(0, 0, 0, turn=90)
    k.slope(roof, (-0.95, high + 0.0), (deep + 0.1, high + 1.55), (-0.3, long + 0.3), TILES * 0.9, sag=0.06)
    k.rafters(roof, (-0.95, high + 0.0), (deep + 0.1, high + 1.55), (-0.1, long + 0.1), POST, step=0.7, inner=4.6)
    k.solid(w, (0, long), (-deep, -deep + 0.4), (DEEP, high + 1.4))
    k.solid(w, (-0.3, long + 0.3), (-deep, 0.9), (high, high + 0.6))
    k.lamp(w.on(3.55, high - 0.10, 0.42), 0.17, 7.5, 1.5)
    k.pole_of_hides(w.on(0.3, 2.75, -0.35), 2.5, 4, PALE, (0.95, 1.5), 0.42)
    k.pole_of_hides(w.on(6.1, 2.75, -0.35), 2.6, 4, BROWNS, (0.95, 1.5), 0.42)
    for x, z, turn, tone in ((1.4, -1.85, 6, RAW), (3.6, -1.8, -8, LIMED), (5.45, -1.9, 4, BUFF)):
        with k.on(x, z):
            k.beam_and_hide(w.on(x, 0, z, turn=turn), tone)
    # Between the table and the next post one walks in, and round the beams.
    with k.on(4.05, 0.1):
        k.board(w.on(4.05, 0, 0.10), 1.7, 0.72, 0.86, BOARD * 0.5, solid=True)
        k.hide(w.on(3.95, 0.885, 0.16, pitch=-88, roll=4), 1.2, 1.35, BUFF, parts=(6, 10), curl=0.012)
    with k.on(1.55, -0.05):
        k.pile_of_hides(w.on(1.55, 0, -0.05), 1.15, 0.85, 12, light=True)
    with k.on(7.4, -0.25):
        k.tub_of_bark(w.on(7.4, 0, -0.25), 0.42, 0.6)
    for x, z, r, y in ((7.7, -1.7, 0.72, 0.78), (7.5, -3.3, 0.70, 0.74)):
        with k.on(x, z):
            k.vat(w.on(x, 0, z), r, y)
    for x, wide, y, lean, tone in ((1.2, 1.35, 2.0, 0.4, RAW), (2.9, 1.3, 1.95, 0.45, LIMED)):
        with k.on(x, -deep + 0.4):
            k.stretcher(w.on(x, 0, -deep + 0.12), wide, y, lean, tone)
    for x, z, r, y in ((4.15, -3.9, 0.28, 0.76), (4.72, -3.85, 0.27, 0.66)):
        with k.on(x, z):
            k.bark_sack(w.on(x, 0, z), r, y)


def E2(k, b):
    shed(k, b)


def E3(k, b):
    firebreak(k, b, 8.8, 21, ((0.35, 0.40, 0.42, 0.16),), black=0.9)


def W1(k, b):
    """What one sees at the end: two high houses side by side, with their feet in the yard below."""
    w = b.w
    half = b.long / 2
    for x, wash, outs, storeys, rise in ((0.0, CHALKY, (0.0, 0.45, 0.75), (3.0, 2.8, 2.6), 4.0), (half, SMOKED, (0.0, 0.3, 0.6), (3.3, 2.9, 2.7), 4.4)):
        sub = type(b).__new__(type(b))
        sub.__dict__.update(b.__dict__)
        sub.w, sub.long = w.on(x, 0, 0), half
        leaning_house(k, sub, wash, storeys, outs, gable=True, rise=rise, lit=0.6, foot=YARD)
    with k.remote():
        for name, (f, n) in sides(w, b.long, b.deep).items():
            # The walls of the two reach down to `DEEP`.
            k.panel(f, n, DEEP, (), WALLING, m=k.rubble, z=0.0, foot=YARD)


def W2(k, b):
    """The long store along the yard, and the gallery that joins it to the houses at the bend."""
    w, long, deep = b.w, b.long, b.deep
    k.planks(w.on(0, 0, 0), long, 3.2, BOARD * 0.44, 0.28, battens=(0.12, 0.6, 0.93))
    sill(k, w, long)
    for x in np.linspace(0.12, long - 0.12, 7):
        k.beam(w.at(x, 0, 0.05), w.at(x, 3.2, 0.05), 0.24, 0.2, POST * 0.9, up=w.z, chip=0.02, cut=1.5)
    shell(k, w, long, deep, 3.4, stone=True, foot=-4.2)
    jetty(k, w, long, 3.3, 0.0, 0.6, props=np.linspace(0.3, long - 0.3, 5), reach=1.0)
    f = w.on(0, 3.4, 0.6)
    k.frame_wall(f, long, 2.7, [(long * (j + 0.5) / 5, 0.8, 0.95, 1.9) for j in range(5)], POST, SMOKED, stud=0.9, lit=0.3, shutters=0.4)
    shell(k, w, long, deep, 2.7, 0.6, 3.4, SMOKED)
    eaves(k, w, long, deep, 0.6, 6.1, 3.6, TILES * 0.94, wash=SMOKED)
    solid_house(k, w, long, deep, 6.0, 0.0, YARD)
    over_the_gate(k, w, -9.1, 0.0)


def over_the_gate(k, w, a, c):
    """What shuts the view where the lane turns: a gate to the yard below, a gallery over it, and rooms above that."""
    long = c - a
    g = w.on(a, 0, 0)
    k.panel(g, long, 3.4, (), WALLING, m=k.rubble, z=-0.16, foot=-4.2, step=1.2)
    for x0, x1 in ((0.75, 4.05), (5.05, 8.35)):
        k.planks(g.on(x0, 0, -0.08), x1 - x0, 2.9, BOARD * 0.40, 0.27, battens=(0.14, 0.5, 0.88))
        k.beam(g.at(x0 - 0.2, 3.02, -0.02), g.at(x1 + 0.2, 3.02, -0.02), 0.26, 0.28, POST, chip=0.03, cut=1.6)
        for x in (x0 - 0.06, x1 + 0.06):
            k.beam(g.at(x, 0, -0.02), g.at(x, 2.9, -0.02), 0.2, 0.24, POST, up=w.z, chip=0.025, cut=1.5)
    # The same wall and its gates from the yard, and the boards under the rooms, which lie on beams between the two houses.
    back = g.on(long, 0, -0.55, turn=180)
    k.panel(back, long, 3.4, (), WALLING, m=k.rubble, z=0.0, foot=-4.2)
    for x0, x1 in ((0.75, 4.05), (5.05, 8.35)):
        k.planks(back.on(long - x1, 0, 0.05), x1 - x0, 2.9, BOARD * 0.36, 0.33)
    k.tint(k.core, BOARD * 0.4, 0.03)
    k.core.quad(g.at(0, 3.5, -4.6), g.at(long, 3.5, -4.6), g.at(long, 3.5, 0), g.at(0, 3.5, 0), normal=-UP)
    # No chink over the last beam.
    k.core.quad(g.at(long, 3.34, -4.585), g.at(0, 3.34, -4.585), g.at(0, 3.85, -4.585), g.at(long, 3.85, -4.585), normal=-w.z)
    for z in (-1.4, -3.0, -4.5):
        k.beam(g.at(-0.05, 3.42, z), g.at(long + 0.05, 3.42, z), 0.22, 0.24, POST * 0.8, chip=0, ends=False)
    y, out = 3.5, 0.6
    jetty(k, g, long, y, 0.0, out, props=np.linspace(0.35, long - 0.35, 5), reach=0.95)
    k.tint(k.core, BOARD * 0.4, 0.03)
    k.core.quad(g.at(0, y + 0.1, -1.1), g.at(long, y + 0.1, -1.1), g.at(long, y + 0.1, out), g.at(0, y + 0.1, out), normal=UP)
    k.frame_wall(g.on(0, y + 0.1, -1.0), long, 2.35, ((1.7, 0.8, 0.9, 1.85), (4.6, 0.95, 0.05, 2.0), (7.3, 0.8, 0.9, 1.85)), POST, SMOKED, stud=0.95, lit=0.6, shutters=0.3)
    for x in np.linspace(0.12, long - 0.12, 6):
        k.beam(g.at(x, y + 0.1, out - 0.12), g.at(x, y + 2.45, out - 0.12), 0.18, 0.18, POST, up=w.z, chip=0.02)
        for way in (-1, 1):
            if 0 < x + way * 0.7 < long:
                k.knee(g.at(x + 0.05 * way, y + 1.75, out - 0.12), g.at(x + 0.62 * way, y + 2.36, out - 0.12), POST, 0.12, 0.14, bow=0.08)
    k.beam(g.at(0, y + 1.12, out - 0.12), g.at(long, y + 1.12, out - 0.12), 0.11, 0.12, POST, chip=0.012)
    for x in np.arange(0.3, long - 0.2, 0.22):
        k.slab(g.at(x, y + 0.1, out - 0.12), g.at(x, y + 1.08, out - 0.12), 0.05, 0.045, POST * 0.9, up=-w.z, ends=(False, False))
    k.pole_of_hides(g.on(5.6, y + 2.2, 0.2), 2.8, 4, BROWNS, (0.85, 1.25), 0.42)
    top = y + 2.5
    k.tint(k.core, BLACK * 0.6, 0.03)
    k.core.quad(g.at(0, top, -1.1), g.at(long, top, -1.1), g.at(long, top, out), g.at(0, top, out), normal=-UP)
    # Behind the beam over it, up to the sill of the rooms.
    k.core.quad(g.at(0, top - 0.02, out - 0.19), g.at(long, top - 0.02, out - 0.19), g.at(long, top + 0.45, out - 0.19), g.at(0, top + 0.45, out - 0.19), normal=w.z)
    k.beam(g.at(0, top + 0.1, out - 0.05), g.at(long, top + 0.1, out - 0.05), 0.24, 0.26, POST, chip=0.02, cut=1.8)
    f = g.on(0, top + 0.2, out)
    k.frame_wall(f, long, 2.4, [(long * (j + 0.5) / 4, 0.8, 0.9, 1.85) for j in range(4)], POST, CHALKY, stud=0.85, lit=0.5, shutters=0.4)
    deep = 4.6
    shell(k, g, long, deep, 2.4, out, top + 0.2, CHALKY)
    with k.remote():
        k.frame_wall(g.on(long, y + 0.1, -deep, turn=180), long, 2.5, (), POST, SMOKED, stud=1.9)
    eaves(k, g, long, deep, out, top + 2.6, 3.1, TILES * 0.97, gables=(True, True))
    k.solid(g, (0, long), (-0.75, 0.02), (YARD, 3.4))
    k.solid(g, (0, long), (-deep, out), (3.4, top + 2.7))


ALL = {name: globals()[name] for name in BLOCKS}
