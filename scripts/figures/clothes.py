"""Bodies in their clothes: one mesh per class of dress and build, hung on the joints of the rig.

Millimetres from the root of a figure (the hip joints' height), x to the right of the picture
(the wearer's left), y up, f forward. The ground is at -910. The arms are modelled a little
raised and straight; `joints` tells the game where, so that it can lower them.
"""

import numpy as np

from field import capsule, carve, curve, ellipsoid, gradient, smoothstep, union
from surface import Mesh, face_normals, grid

GROUND = -910.0
WAIST = 120.0  # the joint of the chest
SHOULDER = np.array([160.0, 465.0, 0.0])
UPPER, FORE = 300.0, 260.0
HIP = np.array([93.0, -20.0, 0.0])
KNEE, ANKLE = -440.0, -830.0
RAISED = 0.55  # how far out from the body the arms are modelled, radians
BELT = 45.0
# The armhole, round the side of the chest: its middle, how far up, down and forward (radians) it
# goes, and how much of the way the cloth along its seam goes with the arm.
HOLE_Y, HOLE_UP, HOLE_DOWN, HOLE_WIDE = 412.0, 66.0, 78.0, 0.62
SEAM_SHARE = 0.25
# How an idle arm hangs, radians: tilt (a woman's, over wide skirts, and a man's), back, twist, elbow, roll.
EASE_TILT = (0.14, 0.06)
EASE = (0.04, 0.22, 0.20, 0.85)

JOINTS = ("pelvis", "torso", "l_upper", "r_upper", "l_fore", "r_fore", "l_thigh", "r_thigh", "l_shin", "r_shin", "l_foot", "r_foot", "skirt", "neck")
J = {name: k for k, name in enumerate(JOINTS)}
# What a part of the mesh is, so that the game can leave it out for the few who need their own.
PIECES = ("trunk", "l_arm", "r_arm", "skirt", "l_leg", "r_leg", "r_shin")
# Where its colour comes from: the picture, the first dye, the second, the skin, or the wearer's linen.
PLAIN, DYE_A, DYE_B, SKIN, LINEN, NAPE = range(6)
# What some wear and others of their class do not. The file holds every body with all of it on, and
# the game takes off what a cut does not have (`tailor` in figures.rs).
OPTIONS = ("always", "sleeves", "others", "apron", "cape", "collar", "belt", "rope", "sash", "pouch")
# What takes the other of its two colours: the sleeves, the skirt, the cape, the collar.
SWAPS = ("sleeves", "skirt", "cape", "collar")

SIZE = 1024
# Boxes in the picture, x0 y0 x1 y1.
BOXES = dict(
    skirt=(4, 4, 1020, 380), rope=(4, 388, 508, 404), sash=(516, 388, 1020, 404), trunk=(4, 412, 620, 676), sleeve=(628, 412, 852, 700), forearm=(860, 412, 1020, 560),
    leg=(4, 684, 200, 1020), shoe=(208, 684, 400, 860), belt=(208, 868, 620, 892), apron=(408, 708, 620, 860),
    cape=(628, 708, 1020, 900), shaft=(208, 900, 400, 1020), pouch=(408, 900, 520, 1020), roll=(628, 908, 852, 940),
    collar=(628, 948, 1020, 1020),
)


# A grown body, a child's under twelve, and a stout one.
SHAPES = ("grown", "child", "stout")


def cut(length, worn, swapped="", fall="plain"):
    return length, worn.split(), swapped.split(), FALLS[fall]


# How a skirt hangs otherwise than it was modelled, so that no two cuts of a class have the same folds
# (`drape`): how far its folds are drawn round and towards where (radians from the front, towards the
# wearer's left), how many new ones there are, how deep and where the first lies, how full it is behind,
# how much wider it is all round, and how high it is hitched up and at which hip. Millimetres at the hem.
FALLS = dict(
    plain=(0.0, 0.0, 0, 0, 0.0, 0, 0, 0, 0.0),
    pipes=(0.12, 1.2, 9, 17, 0.5, 0, 0, 0, 0.0),
    full=(0.0, 0.0, 6, 14, 2.0, 50, -15, 0, 0.0),
    flutes=(0.15, -2.0, 7, 22, 3.0, 0, 15, 0, 0.0),
    narrow=(0.25, -0.6, 3, 21, 0.0, 0, -29, 0, 0.0),
    drawn=(0.42, 2.0, 5, 18, 1.5, 15, 0, 0, 0.0),
    left=(-0.12, 0.3, 4, 16, 1.0, 0, -10, 95, 1.1),
    right=(0.14, -0.4, 5, 15, 4.0, 10, -8, 80, -1.2),
    # For the watch, who are meant to look alike, and for what has a stiff apron over it.
    near=(0.10, 1.0, 6, 9, 1.0, 0, 0, 0, 0.0),
    nigh=(-0.12, 2.0, 5, 10, 3.5, 12, 4, 0, 0.0),
)
# The file has whole numbers, so many to a radian or a millimetre.
FALL_STEPS = (100, 20, 1, 1, 20, 1, 1, 1, 20)


# What they have on their feet, men and women: laced shoes to the ankle, boots to the calf, low shoes,
# or low ones with a pointed toe. All are as long, for the game stands them on walls and stools.
SHOES = dict(
    cleric=("laced", "low"), merchant=("pointed", "pointed"), craftsman=("tall", "low"), laborer=("low", "low"),
    watch=("tall", "tall"), notable=("pointed", "pointed"), poor=("laced", "low"),
)
# How people of a class are dressed, for men and for women: how long the skirt is beside the one that
# was modelled, what is worn and what is of the other colour. Everybody has one of these for good. The
# first is the plainest and hangs as it was modelled: the few with a dress of their own wear it, and those
# who work sitting. Of the small and the stout there are only the first `FEW`.
FEW = 3
WORN = {
    "cleric": (
        (cut(1.0, "sleeves cape rope"),
         cut(0.98, "others rope", fall="narrow"),
         cut(1.0, "sleeves collar belt", fall="pipes"),
         cut(1.0, "sleeves cape belt", "cape", fall="full"),
         cut(0.96, "others cape rope", fall="drawn"),
         cut(0.98, "sleeves rope", fall="flutes")),
        (cut(1.0, "sleeves cape rope"),
         cut(0.97, "sleeves collar rope", fall="pipes"),
         cut(1.0, "others belt", fall="full"),
         cut(0.98, "sleeves cape belt", "cape", fall="narrow"),
         cut(1.0, "others cape rope", fall="flutes"),
         cut(0.96, "sleeves rope", fall="drawn")),
    ),
    "merchant": (
        (cut(1.0, "sleeves belt pouch"),
         cut(1.22, "sleeves cape belt pouch", fall="flutes"),
         cut(0.88, "others belt pouch", fall="narrow"),
         cut(1.10, "sleeves collar sash", "sleeves", fall="full"),
         cut(1.30, "sleeves collar belt pouch", "collar", fall="pipes"),
         cut(0.95, "others sash", fall="drawn")),
        (cut(1.0, "sleeves apron belt pouch"),
         cut(0.95, "sleeves collar sash", "skirt", fall="flutes"),
         cut(0.90, "others belt pouch", fall="full"),
         cut(0.98, "sleeves cape belt", "skirt", fall="drawn"),
         cut(0.93, "others apron belt", "skirt", fall="pipes"),
         cut(1.0, "sleeves belt pouch", "sleeves", fall="narrow")),
    ),
    "craftsman": (
        (cut(1.0, "sleeves apron belt"),
         cut(1.22, "others belt pouch", fall="pipes"),
         cut(0.88, "sleeves sash", fall="drawn"),
         cut(1.30, "others apron belt", "sleeves", fall="nigh"),
         cut(1.10, "sleeves cape belt pouch", fall="flutes"),
         cut(1.05, "others collar belt", fall="full")),
        (cut(1.0, "sleeves apron belt"),
         cut(0.93, "others collar belt", "skirt", fall="pipes"),
         cut(0.88, "sleeves sash", fall="full"),
         cut(0.97, "others apron sash", fall="left"),
         cut(0.92, "sleeves cape belt", "skirt", fall="flutes"),
         cut(0.95, "others belt pouch", "sleeves", fall="narrow")),
    ),
    "laborer": (
        (cut(1.0, "sleeves belt"),
         cut(1.16, "others rope", fall="drawn"),
         cut(1.12, "sleeves cape belt", fall="flutes"),
         cut(0.92, "sleeves sash", fall="narrow"),
         cut(1.30, "others belt pouch", "sleeves", fall="pipes"),
         cut(1.24, "sleeves apron rope", fall="near")),
        (cut(1.0, "sleeves apron belt"),
         cut(0.88, "others rope", "skirt", fall="right"),
         cut(0.95, "sleeves cape belt", fall="pipes"),
         cut(0.92, "sleeves sash", "skirt", fall="drawn"),
         cut(0.98, "others apron belt", fall="full"),
         cut(0.86, "sleeves rope", fall="left")),
    ),
    # The watch is meant to look alike.
    "watch": (
        (cut(1.0, "sleeves belt"),
         cut(1.12, "sleeves cape belt", fall="near"),
         cut(1.0, "sleeves belt pouch", fall="nigh"),
         cut(0.94, "sleeves belt", fall="near"),
         cut(1.0, "sleeves cape belt pouch", fall="nigh"),
         cut(1.12, "sleeves belt pouch", fall="near")),
        (cut(1.0, "sleeves belt"),
         cut(1.12, "sleeves cape belt", fall="nigh"),
         cut(1.0, "sleeves belt pouch", fall="near"),
         cut(0.94, "sleeves belt", fall="nigh"),
         cut(1.0, "sleeves cape belt pouch", fall="near"),
         cut(1.12, "sleeves belt pouch", fall="nigh")),
    ),
    "notable": (
        (cut(1.0, "sleeves cape belt"),
         cut(1.12, "others collar belt pouch", fall="full"),
         cut(1.18, "sleeves sash", fall="flutes"),
         cut(1.08, "others cape sash", "cape", fall="narrow"),
         cut(1.0, "sleeves collar belt", "collar", fall="drawn"),
         cut(1.22, "others cape belt pouch", fall="pipes")),
        (cut(1.0, "sleeves cape belt"),
         cut(0.97, "others collar sash", fall="flutes"),
         cut(0.98, "sleeves belt pouch", fall="drawn"),
         cut(1.0, "others cape belt", "cape", fall="full"),
         cut(0.95, "sleeves collar belt", "collar", fall="pipes"),
         cut(1.0, "others cape sash", "sleeves", fall="narrow")),
    ),
    "poor": (
        (cut(1.0, "sleeves cape belt"),
         cut(1.20, "others rope", fall="pipes"),
         cut(0.88, "sleeves rope", fall="flutes"),
         cut(1.12, "others cape rope", fall="drawn"),
         cut(1.28, "sleeves belt", "sleeves", fall="full"),
         cut(0.95, "sleeves cape rope", "cape", fall="narrow")),
        (cut(1.0, "sleeves cape belt"),
         cut(0.90, "others rope", fall="left"),
         cut(0.95, "sleeves apron rope", fall="narrow"),
         cut(0.88, "others cape rope", fall="right"),
         cut(1.0, "sleeves belt", "skirt", fall="drawn"),
         cut(0.92, "sleeves cape rope", "cape", fall="flutes")),
    ),
}
# The other sleeves of each class: their form, and whether they are a shirt's under a coat without.
OTHERS = dict(
    cleric=("wide", False), merchant=("long", True), craftsman=("long", False), laborer=("long", False),
    watch=None, notable=("long", False), poor=("rolled", True),
)


class Cut:
    """The measures of one dress."""

    def __init__(self, name, male, shape="grown"):
        self.name, self.male, self.shape = name, male, shape
        self.seed = 17 * sorted(CUTS).index(name) + (0 if male else 7)
        spec = dict(hem=-300, flare=205, sleeves="long", apron=None, cape=None, collar="plain", shirt=False, two=False, ragged=0.0, quilt=False)
        spec.update(CUTS[name][0 if male else 1])
        if shape == "child":
            # Room to grow in: a coat to the knee or a gown to the calf, and nothing to carry.
            short = spec["hem"] > -600
            spec.update(hem=-385 if short else -690, flare=222 if short else 262)
        elif shape == "stout":
            spec["flare"] += 4
        cuts = WORN[name][0 if male else 1][: None if shape == "grown" else FEW]
        self.worn = {"always"} | {thing for _, worn, *_ in cuts for thing in worn}
        if shape == "child":
            self.worn -= {"apron", "pouch"}
        spec["apron"] = (spec["apron"] or "linen") if "apron" in self.worn else None
        spec["cape"] = (spec["cape"] or "short") if "cape" in self.worn else None
        self.others = OTHERS[name]
        self.__dict__.update(spec)
        self.long = self.hem < -600


CUTS = {
    "cleric": (
        dict(hem=-812, flare=262, cape="short"),
        dict(hem=-818, flare=268, cape="short"),
    ),
    "merchant": (
        dict(hem=-375, flare=222, collar="high"),
        dict(hem=-812, flare=285, two=True, apron="linen"),
    ),
    "craftsman": (
        dict(hem=-268, flare=200, sleeves="rolled", apron="leather", shirt=True),
        dict(hem=-790, flare=275, sleeves="rolled", apron="linen", two=True, shirt=True),
    ),
    "laborer": (
        dict(hem=-232, flare=196, sleeves="rolled", shirt=True),
        dict(hem=-770, flare=268, sleeves="rolled", apron="linen", two=True, shirt=True),
    ),
    "watch": (
        dict(hem=-312, flare=212, quilt=True, collar="high"),
        dict(hem=-330, flare=218, quilt=True, collar="high"),
    ),
    "notable": (
        dict(hem=-640, flare=255, cape="fur", collar="high", sleeves="wide"),
        dict(hem=-820, flare=300, cape="fur", sleeves="wide"),
    ),
    "poor": (
        dict(hem=-330, flare=206, cape="rag", ragged=26.0),
        dict(hem=-745, flare=262, cape="rag", ragged=30.0),
    ),
}


# --- Forms ---------------------------------------------------------------------------------------


def trunk(P, male, shape="grown"):
    """The clothed chest and hips, without folds."""
    x, y, f = P.T
    S = np.column_stack([np.abs(x), y, f])
    if shape == "child":  # neither waist nor bosom, and the belly first
        d = ellipsoid(P, (0, 340, 0), (142, 178, 101))
        d = union(d, ellipsoid(P, (0, 165, 6), (133, 150, 104)), 60)
        d = union(d, ellipsoid(P, (0, 120, 34), (104, 96, 88)), 50)
        d = union(d, ellipsoid(P, (0, 0, 2), (152, 122, 114)), 60)
    elif male:
        d = ellipsoid(P, (0, 345, 2), (158, 180, 111))
        d = union(d, ellipsoid(P, (0, 165, 6), (139, 150, 106)), 60)
        d = union(d, ellipsoid(P, (0, 0, 2), (160, 122, 117)), 60)
        d = union(d, ellipsoid(S, (66, 392, 52), (66, 58, 56)), 45)
    else:
        d = ellipsoid(P, (0, 350, -4), (146, 172, 100))
        d = union(d, ellipsoid(P, (0, 165, 2), (120, 150, 92)), 60)
        d = union(d, ellipsoid(P, (0, -5, 0), (170, 128, 121)), 70)
        # Wool bridges the bosom and falls from it. It does not creep in beneath.
        d = union(d, ellipsoid(S, (47, 350, 44), (68, 70, 60)), 48)
        d = union(d, ellipsoid(S, (34, 266, 12), (68, 96, 64)), 60)
    if shape == "stout":
        d = union(d - 5, ellipsoid(P, (0, 118, 44 if male else 38), (146, 122, 112 if male else 106)), 45)
    d = union(d, ellipsoid(S, (72, 415, -52), (66, 88, 47)), 45)
    # The shoulders fall from the neck in one line and round off over the joint, as shoulders do in
    # wool with nothing under it.
    if male:
        d = union(d, capsule(S, (84, 462, -10), (150, 428, -5), 46, 44), 45)
        d = union(d, capsule(S, (0, 532, -18), (104, 466, -13), 36, 32), 45)
    else:
        d = union(d, capsule(S, (78, 460, -10), (138, 426, -6), 42, 39), 45)
        d = union(d, capsule(S, (0, 530, -18), (96, 464, -13), 34, 30), 45)
    neck = 54 if male and shape != "child" else 50
    return union(d, capsule(P, (0, 500, -17), (0, 600 if shape == "child" else 575, -16), neck), 30)


def first_exit(field, origin, direction, far, steps=46, halvings=12):
    """From inside, out to where the field first ends."""
    n = len(origin)
    lo, hi = np.zeros(n), np.full(n, far)
    active = np.arange(n)
    for t in np.linspace(0, far, steps)[1:]:
        out = field(origin[active] + direction[active] * t) > 0
        hi[active[out]] = t
        lo[active[~out]] = t
        active = active[~out]
        if len(active) == 0:
            break
    for _ in range(halvings):
        mid = (lo + hi) / 2
        out = field(origin + direction * mid[:, None]) > 0
        hi, lo = np.where(out, mid, hi), np.where(out, lo, mid)
    return (lo + hi) / 2


def sewn(T, V, ring):
    """Triangles between a closed ring of new points and the hole that was cut for it in a mesh."""
    # The edges of the mesh: sides of triangles that no other triangle shares. The hole's is nearest.
    sides = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]])
    known = {(a, b) for a, b in sides.tolist()}
    after = {b: a for a, b in known if (b, a) not in known}
    rim = np.array(sorted(after))
    loop = [int(rim[np.linalg.norm(V[rim][:, None] - V[ring][None], axis=2).min(1).argmin()])]
    while (step := after[loop[-1]]) != loop[0]:
        loop.append(step)
        assert len(loop) <= len(rim)
    loop = np.array(loop)
    # Both the same way round, from the two points nearest to each other.
    middle = V[ring].mean(0)
    axis = np.cross(V[ring] - middle, np.roll(V[ring], -1, 0) - middle).sum(0)
    if np.cross(V[loop] - middle, np.roll(V[loop], -1, 0) - middle).sum(0) @ axis < 0:
        ring = ring[::-1]
    gap = np.linalg.norm(V[loop][:, None] - V[ring][None], axis=2)
    i, j = np.unravel_index(gap.argmin(), gap.shape)
    loop, ring = np.roll(loop, -i), np.roll(ring, -j)
    out, i, j, n, m = [], 0, 0, len(loop), len(ring)
    while i < n or j < m:
        a, b, c, d = loop[i % n], ring[j % m], loop[(i + 1) % n], ring[(j + 1) % m]
        if j == m or (i < n and np.linalg.norm(V[c] - V[b]) <= np.linalg.norm(V[d] - V[a])):
            out.append((a, c, b))
            i += 1
        else:
            out.append((a, d, b))
            j += 1
    return np.array(out)


def waves(turn, seed, counts, sharp=1.0):
    """Folds round a skirt: ridges broad and rounded, valleys narrow, no two alike."""
    r = np.random.default_rng(seed)
    out = np.zeros_like(turn)
    for n in counts:
        bend = 0.35 * np.sin(turn * r.integers(2, 4) + r.uniform(0, 6.3))
        s = np.sin(turn * n + r.uniform(0, 6.3) + bend)
        out += (np.sign(s) * np.abs(s) ** sharp) / len(counts) * r.uniform(0.8, 1.2)
    return out


class Figure:
    def __init__(self, cut, detail):
        self.cut, self.detail = cut, detail
        self.near = detail == "near"
        self.pick = lambda near, mid, far: near if detail == "near" else mid if detail == "mid" else far
        self.parts = []
        self.seams = {}
        self.option = "always"  # what the pieces now added belong to

    # Relief, also asked for by the painter, over the turn round the piece (radians from the
    # front, towards the wearer's left) and the height.

    def trunk_relief(self, turn, y):
        c = self.cut
        r = 9.0 - (2.0 if c.collar == "high" else 6.0) * smoothstep(500, 540, y)  # close round the neck
        r += 9.0 * np.exp(-(((y - 92) / 26) ** 2)) - 6.0 * np.exp(-(((y - BELT) / 20) ** 2))  # it sags over the belt
        r -= (16.0 if c.male else 26.0) * smoothstep(BELT + 4, BELT - 26, y)  # and goes inside the skirt
        blouse = smoothstep(260, 90, y) * smoothstep(30, 70, y)
        r += 5.0 * blouse * waves(turn, c.seed + 1, (7, 11, 16))
        if c.quilt:  # sewn channels
            r += 3.0 * np.abs(np.sin(turn * 13)) ** 0.6 * smoothstep(20, 60, y) * smoothstep(545, 500, y) + 4
        else:
            pull = np.exp(-(((np.abs(turn) - 1.25) / 0.5) ** 2)) * smoothstep(250, 420, y) * smoothstep(520, 450, y)
            r += 3.6 * pull * np.sin(y / 17 + np.abs(turn) * 5)
            r += 3.0 * smoothstep(120, 260, y) * smoothstep(520, 440, y) * waves(turn + y * 0.0012, c.seed + 2, (4, 6))
        return r

    def skirt_radius(self, turn, y):
        """Half width, half depth at a height, then the folds."""
        c = self.cut
        t = np.clip((BELT - y) / (BELT - c.hem), 0, 1)
        top = np.array([153.0, 121.0]) if c.male else np.array([146.0, 116.0])
        hip = np.array([175.0, 151.0]) if c.male else np.array([186.0, 161.0])
        if c.shape == "child":
            top, hip = np.array([148.0, 118.0]), np.array([172.0, 149.0])
        elif c.shape == "stout":
            top, hip = top + [13, 20], hip + ([5, 15] if c.male else [0, 13])
        at_hip = np.clip((BELT + 60) / (BELT - c.hem), 0.05, 0.9)
        width = curve([0, at_hip, 1], [top[0], hip[0], max(c.flare, hip[0] + 6)])
        depth = curve([0, at_hip, 1], [top[1], hip[1], max(c.flare * 0.93, hip[1] + 6)])
        deep = (4 + 25 * (1 if c.long else 0.66)) * t**0.8
        folds = deep * waves(turn, c.seed, (8, 11) if c.long else (7, 10), 0.75)
        gather = 3.0 * smoothstep(0.35, 0.03, t) * waves(turn, c.seed + 3, (19, 26))
        if c.quilt:
            folds = folds * 0.35 + 3.0 * np.abs(np.sin(turn * 13)) ** 0.6
        held = smoothstep(BELT - 18, BELT - 46, y)  # the belt presses all of them flat
        return width(t), depth(t), (folds + gather) * held

    def skirt_point(self, turn, y, out=0.0):
        a, b, folds = self.skirt_radius(turn, y)
        s, k = np.sin(turn), np.cos(turn)
        n = 2.25
        r = (np.abs(s / a) ** n + np.abs(k / b) ** n) ** (-1 / n) + folds + out
        return np.stack([r * s, y + 0 * turn, r * k], -1)

    def hem(self, turn):
        c = self.cut
        y = c.hem + 6 * np.sin(turn * 3 + c.seed) + 4 * np.sin(turn * 5 + 1)
        if c.ragged:
            r = np.random.default_rng(c.seed + 9)
            bites = np.interp((turn / (2 * np.pi) + 0.5) % 1, np.linspace(0, 1, 34), np.append(v := r.uniform(0, 1, 33), v[0]))
            y = y + c.ragged * (bites - 0.3)
        return y

    # --- Pieces ---------------------------------------------------------------------------------

    def add(self, P, T, uv, weights, piece, region, N=None, smooth=None):
        P = np.asarray(P, float)
        N = face_normals(P, T) if N is None else N
        w = np.zeros((len(P), len(JOINTS)))
        for name, value in weights.items():
            w[:, J[name]] = value
        self.parts.append((P, T, N, uv, w, piece, region, np.full(len(T), OPTIONS.index(self.option))))

    @staticmethod
    def picture(box, u, v):
        x0, y0, x1, y1 = BOXES[box]
        return np.stack([x0 + np.clip(u, 0, 1) * (x1 - x0), y0 + np.clip(v, 0, 1) * (y1 - y0)], -1) / SIZE

    def sheet(self, P, uv, weights, piece, region, flip=False):
        """A grid of points, rows by columns; the first and last column may be the same seam."""
        rows, cols = P.shape[:2]
        T = grid(rows, cols)
        if flip:
            T = T[:, ::-1]
        V = P.reshape(-1, 3)
        N = face_normals(V, T)
        if np.allclose(P[:, 0], P[:, -1], atol=1e-6):  # closed round: shade the seam as one
            n = N.reshape(rows, cols, 3)
            both = n[:, 0] + n[:, -1]
            n[:, 0] = n[:, -1] = both / np.maximum(np.linalg.norm(both, axis=1, keepdims=True), 1e-9)
            N = n.reshape(-1, 3)
        self.add(V, T, uv.reshape(-1, 2), {k: np.broadcast_to(v, (rows, cols)).ravel() for k, v in weights.items()}, piece, region, N)

    def body(self):
        c = self.cut
        self.trunk()
        self.neck()
        self.skirt()
        for side in (1, -1):
            self.leg(side)
        for option, make in (
            ("sleeves", lambda: [self.arm(side, c.sleeves, c.shirt) for side in (1, -1)]),
            ("others", lambda: [self.arm(side, *c.others) for side in (1, -1)]),
            ("apron", self.apron),
            ("belt", lambda: self.belt("belt")),
            ("rope", lambda: self.belt("rope")),
            ("sash", lambda: self.belt("sash")),
            ("pouch", self.pouch),
            ("cape", lambda: self.cape(c.cape)),
            ("collar", lambda: self.cape("collar")),
        ):
            if option in c.worn:
                self.option = option
                make()
        self.option = "always"
        return self

    def trunk(self):
        c = self.cut
        cols = self.pick(33, 19, 11)
        bosom = [215, 265, 315, 360, 400, 435] if c.male or c.shape == "child" else [215, 262, 302, 335, 365, 396, 432]
        ys = {
            "near": [-10, 20, 45, 66, 84, 102, 130, 170, *bosom, 465, 490, 512, 532, 548],
            "mid": [10, 45, 88, 150, 240, 330, 400, 455, 500, 545],
            "far": [20, 90, 260, 400, 470, 540],
        }[self.detail]
        turn = np.linspace(-np.pi, np.pi, cols)
        ys = np.array(ys, float)
        if c.shape == "child":  # whose large head sits close on the shoulders
            ys = ys + 26 * smoothstep(450, 540, ys)
        # The collar lies lower in front.
        Y = np.array(ys, float)[:, None] - smoothstep(470, 548, np.array(ys, float))[:, None] * 13 * (1 + np.cos(turn)) / 2
        A = np.broadcast_to(turn, Y.shape)
        D = np.stack([np.sin(A), 0 * A, np.cos(A)], -1).reshape(-1, 3)
        O = np.stack([0 * A, Y, -4 + 0 * A], -1).reshape(-1, 3)
        r = first_exit(lambda P: trunk(P, c.male, c.shape), O, D, 260).reshape(Y.shape) + self.trunk_relief(A, Y)
        P = O.reshape(*Y.shape, 3) + D.reshape(*Y.shape, 3) * r[..., None]
        P[:, 0] = P[:, -1] = (P[:, 0] + P[:, -1]) / 2
        body = len(ys)
        # The collar's edge, turned in, so that no one looks down an open tube.
        high = 4.0 if c.collar != "high" else 14.0 if c.shape == "child" else 22.0
        rim = P[-1] + np.array([0, high, 0])
        rim[:, [0, 2]] *= 0.97
        inner = rim * [0.88, 1, 0.88] + [0, -3, -1.5]
        deep = inner * [0.98, 1, 0.98] - [0, 40, 0]
        rows = [P, rim[None], inner[None], deep[None]] if self.detail != "far" else [P, inner[None]]
        P = np.concatenate(rows)
        v = 1 - np.clip((np.concatenate([np.minimum(Y, 548)] + [np.full((1, cols), 548.0 + k) for k in (12, 18, 24)][: len(rows) - 1]) + 10) / 590, 0, 1)
        u = np.broadcast_to((turn / np.pi + 1) / 2, v.shape)
        uv = self.picture("trunk", u, v).reshape(-1, 2)
        # Two armholes are cut in it. Their edges are the first rings of the sleeves (`arm`).
        rows = len(P)
        far = np.stack([self.from_armhole(side, A, Y) for side in (1, -1)])
        far = np.concatenate([far, np.full((2, rows - body, cols), 9.0)], 1).reshape(2, -1)
        T = grid(rows, cols)[:, ::-1]
        T = T[~(far[:, T] < 1.2).any(axis=(0, 2))]
        V = P.reshape(-1, 3)
        weights = {name: np.ravel(v) for name, v in self.trunk_weights(V).items()}
        for side in (1, -1):
            L, a, y = self.armhole(side)
            ring = np.arange(len(L)) + len(V)
            V = np.concatenate([V, L])
            uv = np.concatenate([uv, self.picture("trunk", (a / np.pi + 1) / 2, 1 - (y + 10) / 590)])
            on_seam = dict(pelvis=0, torso=1 - SEAM_SHARE, l_upper=SEAM_SHARE * (side > 0), r_upper=SEAM_SHARE * (side < 0))
            weights = {name: np.append(v, np.full(len(L), on_seam[name])) for name, v in weights.items()}
            T = np.concatenate([T, sewn(T, V, ring)])
            self.seams[side] = (len(self.parts), ring)
        N = face_normals(V, T)
        n = N[: rows * cols].reshape(rows, cols, 3)
        both = n[:, 0] + n[:, -1]
        n[:, 0] = n[:, -1] = both / np.maximum(np.linalg.norm(both, axis=1, keepdims=True), 1e-9)
        self.add(V, T, uv, weights, "trunk", DYE_A, N)

    def trunk_weights(self, P):
        turn, y = np.arctan2(P[..., 0], P[..., 2] + 4), P[..., 1]
        up = smoothstep(20, 190, y)
        left, right = (SEAM_SHARE * smoothstep(2.1, 1.0, self.from_armhole(side, turn, y)) for side in (1, -1))
        return dict(pelvis=1 - up, torso=up * (1 - left - right), l_upper=up * left, r_upper=up * right)

    def from_armhole(self, side, turn, y):
        """How far from the middle of an armhole, 1 on its seam."""
        return np.hypot((side * turn - np.pi / 2) / HOLE_WIDE, (y - HOLE_Y) / np.where(y > HOLE_Y, HOLE_UP, HOLE_DOWN))

    def armhole(self, side):
        """The seam between trunk and sleeve, one point for each column of the sleeve."""
        c = self.cut
        q = np.linspace(-np.pi, np.pi, self.pick(17, 11, 7))[:-1]
        turn = side * (np.pi / 2 - HOLE_WIDE * np.cos(q))
        y = HOLE_Y + np.where(np.sin(q) > 0, HOLE_UP, HOLE_DOWN) * np.sin(q)
        D = np.stack([np.sin(turn), 0 * turn, np.cos(turn)], -1)
        O = np.stack([0 * turn, y, 0 * turn - 4], -1)
        r = first_exit(lambda P: trunk(P, c.male, c.shape), O, D, 260) + self.trunk_relief(turn, y)
        return O + D * r[:, None], turn, y

    def neck(self):
        """What shows between the collar and the head when it nods far or leans on a wall."""
        cols = self.pick(13, 9, 0)
        if not cols:
            return
        turn = np.linspace(-np.pi, np.pi, cols)
        # Its foot stays in the collar and its top goes with the head, just inside the neck of that.
        # The last is how much of the way (`bend_neck` in body.rs).
        rings = [(478, 52, 40, -26, 0), (530, 48, 41, -25, 0.15), (554, 42, 39, -22, 0.50), (574, 38, 37, -18, 0.80), (592, 35, 34, -14, 1), (610, 31, 30, -11, 1)]
        if not self.near:
            rings = [rings[k] for k in (0, 2, 3, 5)]
        thin = 0 if self.cut.male and self.cut.shape != "child" else 6
        P = np.stack([np.stack([(h - thin) * np.sin(turn), np.full(cols, float(y)), f + (d - thin * 0.6) * np.cos(turn)], -1) for y, h, d, f, _ in rings])
        P[:, 0] = P[:, -1]
        u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
        goes = np.broadcast_to(np.array([ring[-1] for ring in rings], float)[:, None], P.shape[:2])
        self.sheet(P, self.picture("forearm", u, np.full(P.shape[:2], 0.02)), dict(torso=1 - goes, neck=goes), "trunk", NAPE, flip=True)

    @staticmethod
    def skirt_weights(P, hem):
        """Cloth is pushed by the thigh beneath it and hangs back from the belt. A long skirt is
        carried along by the shins as well: whoever wears one takes shorter steps (`body.rs`)."""
        x, y = P[..., 0], P[..., 1]
        t = np.clip((BELT - y) / (BELT + 440), 0, 1)
        long = hem < -600
        pushed = (0.80 if long else 0.62) * smoothstep(0.0, 0.85, t)
        left = smoothstep(-95, 95, x)
        low = smoothstep(KNEE + 60, KNEE - 200, y) * (0.72 if long else 0.45)
        return dict(
            skirt=1 - pushed,
            l_thigh=pushed * left * (1 - low), r_thigh=pushed * (1 - left) * (1 - low),
            l_shin=pushed * left * low, r_shin=pushed * (1 - left) * low,
        )

    def skirt(self):
        c = self.cut
        cols = self.pick(49 if c.long else 45, 27, 13)
        n = self.pick(11 if c.long else 8, 6 if c.long else 5, 3)
        turn = np.linspace(-np.pi, np.pi, cols)
        k = np.linspace(0, 1, n) ** 0.9
        end = self.hem(turn)
        Y = BELT + 14 + (end - BELT - 14) * k[:, None]
        A = np.broadcast_to(turn, Y.shape)
        P = self.skirt_point(A, Y)
        rows = [P]
        if self.detail != "far":
            # Further off the hem is turned in at once, and lies level so that both its sides are lit right.
            edge = self.skirt_point(turn, end - 3, -3.5) if self.near else self.skirt_point(turn, end - 1, -6.0)
            inside = self.skirt_point(turn, end + 4, -8.0)
            up = self.skirt_point(turn, end + (110 if c.long else 90), -11.0)
            # Closed over the lining, or whoever stands below on a stair looks right through it.
            roof = np.broadcast_to(up[:-1].mean(0) + [0, 25, 0], up.shape)
            rows += [edge[None], inside[None], up[None], roof[None]] if self.near else [edge[None], up[None], roof[None]]
        P = np.concatenate(rows)
        P[:, 0] = P[:, -1] = (P[:, 0] + P[:, -1]) / 2
        v = np.concatenate([np.broadcast_to(k[:, None], Y.shape) * 0.97] + [np.full((1, cols), q) for q in ((0.98, 0.99, 0.90, 0.90) if self.near else (0.98, 0.90, 0.90))[: len(rows) - 1]])
        u = np.broadcast_to((turn / np.pi + 1) / 2, v.shape)
        self.sheet(P, self.picture("skirt", u, v), self.skirt_weights(P, c.hem), "skirt", DYE_B if c.two else DYE_A)

    def belt(self, kind):
        """What holds the coat together: a leather belt, a cord, or a length of cloth wound round."""
        c = self.cut
        if self.detail == "far":
            return
        cols = self.pick(29, 17, 0)
        turn = np.linspace(-np.pi, np.pi, cols)
        rows = dict(
            belt=[(-17, 1.0), (-15, 5.5), (15, 5.5), (17, 1.0)],
            rope=[(-9, 0.5), (-5, 7.5), (5, 7.5), (9, 0.5)],
            sash=[(-27, 1.0), (-22, 6.5), (0, 8.5), (22, 6.5), (27, 1.0)] if self.near else [(-27, 1.0), (-20, 7.0), (20, 7.0), (27, 1.0)],
        )[kind]
        lie = 3.0 * np.cos(turn) - 2

        def beneath(y):
            """The outermost of what the belt lies on, at a height."""
            base = np.linalg.norm(self.skirt_point(turn, np.minimum(y, BELT + 14))[:, [0, 2]], axis=1)
            way = np.column_stack([np.sin(turn), 0 * turn, np.cos(turn)])
            chest = first_exit(lambda P: trunk(P, c.male, c.shape), np.column_stack([0 * turn, y, -4 + 0 * turn]), way, 260)
            chest = np.linalg.norm(chest[:, None] * way + [0, 0, -4], axis=1) + self.trunk_relief(turn, y)
            return np.maximum(base, chest) + (4.0 if c.apron else 1.5)

        r = beneath(BELT - lie)
        P = []
        for dy, o in rows:
            y = BELT + dy - lie
            q = np.maximum(beneath(y), r - 3) + o
            P.append(np.stack([q * np.sin(turn), y, q * np.cos(turn)], -1))
        P = np.array(P)
        P[:, 0] = P[:, -1]
        u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
        v = np.broadcast_to(np.linspace(1, 0, len(rows))[:, None], P.shape[:2])
        self.sheet(P, self.picture(kind, u, v), dict(skirt=1.0), "trunk", DYE_B if kind == "sash" else PLAIN, flip=True)
        if self.near:
            self.dangling(r, kind)

    def dangling(self, r, kind):
        """The end of the belt, those of the cord, or those of the sash where it is knotted at the side."""
        c = self.cut
        front = r[len(r) // 2]
        x, wide, long, shifts = dict(
            belt=(34.0, 11.0, 150.0, (0.0,)), rope=(26.0, 5.0, 330.0, (0.0, 14.0)), sash=(118.0, 20.0, 190.0, (0.0, 17.0)),
        )[kind]
        k = np.linspace(0, 1, 6)
        for shift in shifts:
            y = BELT + 6 - long * (1 - shift / 60) * k
            turn = np.arctan2(x + shift, front)
            mid = self.skirt_point(np.full(6, turn), np.maximum(y, c.hem + 20), 14.0 if c.apron else 12.0)
            mid[:, 1] = y
            if kind == "sash":  # it leaves the knot narrow and falls apart in folds
                breadth = wide * (0.45 + 0.75 * k**0.7)[:, None]
                along, deep = np.array([np.cos(turn), 0, -np.sin(turn)]), np.array([np.sin(turn), 0, np.cos(turn)])
                mid = mid + (shift * 1.2 + 6 * k)[:, None] * along
                P = np.stack([mid + q * breadth * along + z * deep for q, z in ((-1, 0.0), (-0.3, 6.0), (0.3, 1.0), (1, 5.0))], 1)
                uv = self.picture("sash", np.broadcast_to(0.1 + 0.3 * k[:, None], (6, 4)), np.broadcast_to([0.05, 0.35, 0.65, 0.95], (6, 4)))
                self.sheet(P, uv, self.skirt_weights(P, c.hem), "trunk", DYE_B)
                continue
            P = np.stack([mid + [-wide, 0, 0], mid + [0, 0, 4.0], mid + [wide, 0, 0]], 1)
            uv = self.picture(kind, np.broadcast_to(np.array([0.02, 0.03, 0.04]) + 0.03 * k[:, None], (6, 3)), np.broadcast_to([0.1, 0.5, 0.9], (6, 3)))
            self.sheet(P, uv, self.skirt_weights(P, c.hem), "skirt", PLAIN)

    def pouch(self):
        """For those who have something to put in it."""
        c = self.cut
        if self.near:
            turn = 0.95
            at = self.skirt_point(np.array(turn), np.array(BELT - 62.0), 22.0)
            a = np.linspace(0, 2 * np.pi, 11)
            b = np.array([0.0, 0.5, 1.0, 1.5, 2.1, 2.7, np.pi])
            B, A = np.meshgrid(b, a, indexing="ij")
            local = np.stack([44 * np.sin(B) * np.cos(A), 52 * np.cos(B) + 6 * np.cos(B) ** 2, 21 * np.sin(B) * np.sin(A)], -1)
            s, k = np.sin(turn), np.cos(turn)
            P = np.stack([local[..., 0] * k + local[..., 2] * s, local[..., 1], -local[..., 0] * s + local[..., 2] * k], -1) + at
            self.sheet(P, self.picture("pouch", A / (2 * np.pi), B / np.pi), self.skirt_weights(P, c.hem), "skirt", PLAIN, flip=True)

    # --- Limbs ----------------------------------------------------------------------------------

    def arm_frame(self, side):
        s, k = np.sin(RAISED), np.cos(RAISED)
        down = np.array([side * s, -k, 0.0])
        out = np.array([side * k, s, 0.0])
        return SHOULDER * [side, 1, 1], down, out

    def sleeve_relief(self, turn, s):
        """Creases: rings at the crook of the elbow, slanting folds from the armpit."""
        c = self.cut
        elbow = np.exp(-(((s - UPPER) / 62) ** 2)) * (0.55 + 0.45 * np.cos(turn))
        r = 5.0 * elbow * np.sin(s / 7.2 + 0.7 * np.sin(turn))
        r += 3.6 * smoothstep(-10, 60, s) * smoothstep(240, 140, s) * np.sin(s / 21 + 2.2 * turn + c.seed)
        r += 2.4 * smoothstep(400, 470, s) * np.sin(s / 9 + 0.8 * np.sin(turn + 1))
        if c.quilt:
            r = 0.4 * r + 2.6 * np.abs(np.sin(s / 13)) ** 0.6
        return r

    def turn_in(self, part, at, rings, side):
        """Fold the edge `at` of a piece in, over further rings of points."""
        V, T, N, uv, w, piece, region, option = self.parts[part]
        n, count = len(V), len(at)
        rows = np.concatenate([at] + [n + k * count + np.arange(count) for k in range(len(rings))]).reshape(-1, count)
        a, b = rows, np.roll(rows, -1, 1)
        band = np.concatenate([np.stack([a[:-1], a[1:], b[:-1]], -1).reshape(-1, 3), np.stack([b[:-1], a[1:], b[1:]], -1).reshape(-1, 3)])
        if side < 0:
            band = band[:, ::-1]
        new = np.concatenate(rings)
        shade = face_normals(np.concatenate([V, new]), band)
        N = np.concatenate([N, shade[n:]])
        again = np.tile(at, len(rings))
        option = np.append(option, np.full(len(band), OPTIONS.index(self.option)))
        self.parts[part] = (np.concatenate([V, new]), np.concatenate([T, band]), N, np.concatenate([uv, uv[again]]), np.concatenate([w, w[again]]), piece, region, option)

    def arm(self, side, sleeves, shirt):
        """A sleeve and what is seen of the arm. Those of a shirt come out from under a coat without any."""
        c = self.cut
        root, down, out = self.arm_frame(side)
        piece = "l_arm" if side > 0 else "r_arm"
        up, fore = ("l_upper", "l_fore") if side > 0 else ("r_upper", "r_fore")
        slim = {"grown": 1.0 if c.male else 0.88, "child": 0.92, "stout": 1.07 if c.male else 0.96}[c.shape]
        rolled = sleeves == "rolled"
        cols = self.pick(17, 11, 7)
        turn = np.linspace(-np.pi, np.pi, cols)

        def tube(s, r, relief, squash=0.96):
            """Rings along the arm; turn 0 is the front of it."""
            S = np.asarray(s, float)[:, None]
            R = np.asarray(r, float)[:, None] * slim + relief
            # The cloth sits a little inside the joint at the top, and is true to the bone at the elbow.
            inside = np.array([side * (9 if c.male else 17), 7, 0]) * smoothstep(UPPER - 20, 0, S)[..., None]
            return root - inside + S[..., None] * down + (R * np.sin(turn))[..., None] * out + (R * np.cos(turn) * squash)[..., None] * np.array([0, 0, 1.0])

        def weigh(P):
            low = smoothstep(UPPER - 46, UPPER + 46, (P - root) @ down)
            return {up: 1 - low, fore: low}

        end = 238.0 if rolled else 548.0
        s = {"near": [128, 166, 202, 232, 254, 268, 282, 296, 310, 324, 340, 362, 392, 428, 466, 504, 532, 548],
             "mid": [150, 230, 280, 310, 350, 430, 510, 548], "far": [150, 300, 430, 548]}[self.detail]
        s = np.array([v for v in s if v <= end] + ([end] if rolled else []), float)
        wide = curve([60, 150, 250, 300, 380, 470, 548], [53, 53, 49, 48, 45, 39, 35] if sleeves != "wide" else [57, 62, 62, 66, 78, 96, 112])
        P = tube(s, wide(s), self.sleeve_relief(turn[None], s[:, None]))
        # From the seam round the armhole each thread bends over the shoulder and down along the arm.
        # Under the arm there is no shoulder to go over.
        part, at = self.seams[side]
        L, chest = self.parts[part][0][at], self.parts[part][2][at]
        L, chest = np.concatenate([L, L[:1]]), np.concatenate([chest, chest[:1]])
        if shirt:  # linen comes out from under the edge of the coat, which is turned in
            wider = L - L[:-1].mean(0)
            wider -= (wider * chest).sum(1, keepdims=True) * chest  # along the cloth, back under it
            wider /= np.linalg.norm(wider, axis=1, keepdims=True)
            if self.detail != "far":
                self.turn_in(part, at, [(L - 2.0 * chest - 2.0 * wider)[:-1], (L - 8 * chest + 6 * wider)[:-1]], side)
            L = L + 8 * wider - 7 * chest
        chord = np.linalg.norm(P[0] - L, axis=1, keepdims=True)
        along = down - (chest @ down)[:, None] * chest
        over = smoothstep(-0.8, 0.2, np.sin(turn))[:, None]
        leave = over * along / np.linalg.norm(along, axis=1, keepdims=True) + (1 - over) * (P[0] - L) / chord
        k = np.array(self.pick([0.0, 0.10, 0.24, 0.40, 0.57, 0.74, 0.88], [0.0, 0.2, 0.45, 0.72], [0.0, 0.45]))[:, None, None]
        a, b = L + leave * chord * 0.42, P[0] - down * chord * 0.42
        cap = (1 - k) ** 3 * L + 3 * k * (1 - k) ** 2 * a + 3 * k**2 * (1 - k) * b + k**3 * P[0]
        top = -20 + (s[0] + 20) * k[:, 0, 0]
        out_from = cap - (root + ((cap - root) @ down)[..., None] * down)
        out_from /= np.maximum(np.linalg.norm(out_from, axis=2, keepdims=True), 1e-9)
        cap = cap + out_from * (self.sleeve_relief(turn[None], top[:, None]) * smoothstep(0.1, 0.5, k[..., 0]))[..., None]
        P = np.concatenate([cap, P])
        P[:, 0] = P[:, -1] = (P[:, 0] + P[:, -1]) / 2
        s = np.concatenate([top, s])
        # How much of the way it goes with the arm: on the seam as the chest does there.
        with_arm = np.concatenate([SEAM_SHARE + (1 - SEAM_SHARE) * smoothstep(0, 1, k[:, 0, 0]), np.ones(len(P) - len(k))])
        if self.detail != "far":  # the edge of the cuff
            lip = [(end + 2, wide(end) - 3), (end - 1, wide(end) - 7), (end - 26, wide(end) - 8)]
            if sleeves != "wide" and self.near:  # closed inside, or one sees through it when the wrist is bent
                lip.append((end - 32, 4))
            P = np.concatenate([P, tube(*map(list, zip(*lip)), 0 * turn[None])])
            with_arm = np.append(with_arm, np.ones(len(lip)))
        inner = len(lip) if self.detail != "far" else 0
        v = np.clip((np.concatenate([s, np.full(inner, 558.0)]) + 52) / 610, 0, 1)
        u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
        uv = self.picture("sleeve", u, np.broadcast_to(v[:, None], P.shape[:2]))
        weights = {name: v * with_arm[:, None] for name, v in weigh(P).items()}
        self.sheet(P, uv, dict(torso=1 - with_arm[:, None], **weights), piece, LINEN if shirt else DYE_A, flip=side < 0)
        if not shirt:  # one cloth: the light must not break along the seam
            n = self.parts[-1][2]
            both = chest + n[:cols]
            both /= np.linalg.norm(both, axis=1, keepdims=True)
            n[:cols], self.parts[part][2][at] = both, both[:-1]
        if sleeves == "wide":  # one sees far up it, so it is lined, and the shirt closes it
            lining, thin = [end + 1, 440, 330, 325], [wide(end) - 6, wide(440) - 8, 58, 34]
            if self.detail == "far":
                lining, thin = lining[::3], thin[::3]
            P = tube(lining, thin, 0 * turn[None])
            uv = self.picture("sleeve", np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2]), np.ones(P.shape[:2]))
            self.sheet(P, uv, weigh(P), piece, DYE_A, flip=side < 0)
        if rolled:
            if self.detail != "far":  # linen rolled up over the elbow
                b = np.linspace(-0.4, 2 * np.pi - 1.6, self.pick(7, 5, 0))
                ring = [tube([end - 14 + 17 * np.sin(q)], [wide(end) + 2 + 9 * np.cos(q)], 1.6 * np.sin(turn[None] * 5 + q)) for q in b]
                P = np.concatenate(ring)
                u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
                v = np.broadcast_to(np.linspace(0, 1, len(b))[:, None], P.shape[:2])
                self.sheet(P, self.picture("roll", u, v), weigh(P), piece, LINEN, flip=side < 0)
            s = np.array({"near": [215, 250, 280, 305, 330, 360, 400, 450, 500, 530, 552, 576], "mid": [215, 290, 340, 430, 545, 575], "far": [215, 320, 560]}[self.detail], float)
            # Bare: the swell of the muscle under the elbow, then lean to the wrist.
            # Flat at the wrist as the hand is, and it sinks into the hand so that no edge shows there.
            r = curve([215, 280, 300, 345, 400, 480, 520, 546, 562, 576], [43, 41, 42, 46, 43, 32, 26.5, 21.5, 19, 17])(s)
            flat = 6.5 * smoothstep(420, 545, s)[:, None] * np.abs(np.sin(turn[None])) ** 1.3 + 2.0 * np.exp(-(((s - 300) / 22) ** 2))[:, None] * np.maximum(-np.cos(turn[None]), 0)
            P = tube(s, r, flat, 0.93)
            u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
            v = np.broadcast_to(((s - 215) / 365)[:, None], P.shape[:2])
            self.sheet(P, self.picture("forearm", u, v), weigh(P), piece, SKIN, flip=side < 0)

    def leg(self, side):
        c = self.cut
        x0 = side * HIP[0]
        thigh, shin, foot = ("l_thigh", "l_shin", "l_foot") if side > 0 else ("r_thigh", "r_shin", "r_foot")
        cols = self.pick(15, 9, 7)
        turn = np.linspace(-np.pi, np.pi, cols)
        ys = {"near": [-40, -110, -190, -270, -340, -385, -415, -440, -465, -495, -540, -600, -670, -740, -800, -822],
              "mid": [-40, -180, -320, -420, -465, -560, -700, -815], "far": [-60, -300, -440, -590, -815]}[self.detail]
        if c.long:
            ys = [v for v in ys if v <= -380]
        y = np.array(ys, float)
        slim = {"grown": 1.0 if c.male else 0.94, "child": 0.96, "stout": 1.05 if c.male else 1.0}[c.shape]
        half = curve([-840, -790, -690, -560, -500, -440, -390, -280, -150, -40], [33, 34, 42, 53, 51, 50, 55, 63, 66, 64])(y) * slim
        deep = curve([-840, -790, -690, -560, -500, -440, -390, -280, -150, -40], [36, 37, 47, 62, 58, 55, 60, 72, 80, 80])(y) * slim
        back = curve([-840, -690, -560, -470, -430, -300, -40], [0, -6, -13, -4, 3, 4, 0])(y)
        knee = np.exp(-(((y + 432) / 30) ** 2))
        wrinkle = 1.7 * (np.exp(-(((y + 475) / 40) ** 2)) + np.exp(-(((y + 790) / 40) ** 2)))[:, None] * np.sin(y[:, None] / 7 + np.sin(turn) * 1.5)
        # Thinner where the coat always hides it, so that it stays in there when somebody stands on
        # the other leg.
        hidden = (13 * smoothstep(-330, -225, y) + 9 * smoothstep(-235, -195, y))[:, None]
        r = wrinkle - hidden + 4.5 * knee[:, None] * np.maximum(np.cos(turn), 0) ** 3
        P = np.stack([x0 + (half[:, None] + r) * np.sin(turn), np.broadcast_to(y[:, None], (len(y), cols)), back[:, None] + (deep[:, None] + r) * np.cos(turn)], -1)
        P[:, 0] = P[:, -1]
        u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
        v = np.broadcast_to(((-40 - y) / 790)[:, None], P.shape[:2])

        def weigh(P):
            y = P[..., 1]
            top = smoothstep(-150, 10, y) * 0.35
            low = smoothstep(KNEE + 48, KNEE - 48, y)
            toe = smoothstep(ANKLE + 34, ANKLE - 8, y)
            return dict(pelvis=top, **{thigh: (1 - top) * (1 - low), shin: low * (1 - toe), foot: low * toe})

        # Two pieces, cut at the knee: one man in the town has only the upper of the right.
        at = int(np.argmin(np.abs(y - KNEE)))
        for rows, name in ((slice(0, at + 1), "l_leg" if side > 0 else "r_leg"), (slice(at, None), "l_leg" if side > 0 else "r_shin")):
            if P[rows].shape[0] > 1:
                self.sheet(P[rows], self.picture("leg", u[rows], v[rows]), weigh(P[rows]), name, DYE_B if not (c.long and not c.male) else PLAIN)
        self.shoe(side, foot, shin)

    def shoe(self, side, foot, shin):
        c = self.cut
        name = "l_leg" if side > 0 else "r_shin"
        x0 = side * HIP[0]
        cols = self.pick(15, 9, 7)
        # Along the foot: how far forward, half width, the height of the instep over the ground,
        # and how the toe swings in towards the other foot.
        rows = [(-58, 21, 40, 0), (-52, 30, 62, 0), (-30, 38, 84, 0), (0, 41, 88, 0), (32, 42, 74, 0), (64, 45, 58, 1), (98, 47, 45, 2), (128, 43, 36, 5), (152, 32, 28, 9), (168, 14, 17, 12)]
        kind = SHOES[c.name][0 if c.male else 1]
        if kind == "pointed":
            rows[-4:] = [(98, 43, 42, 3), (126, 33, 31, 7), (150, 18, 21, 10), (168, 5, 12, 13)]
        if self.detail != "near":
            rows = [rows[k] for k in ((0, 2, 4, 7, 9) if self.detail == "mid" else (0, 3, 9))]
        a = np.linspace(0, 2 * np.pi, cols)
        P = []
        for f, half, high, swing in rows:
            s, k = np.sin(a), np.cos(a)
            x = half * np.sign(s) * np.abs(s) ** 0.72
            y = np.where(k > 0, high * np.abs(k) ** 0.80, 0.0)
            y = np.where(k > 0, np.maximum(y, 7 * (np.abs(s) > 0.3)), y)
            P.append(np.column_stack([x0 + x - side * swing, GROUND + y, np.full(cols, float(f))]))
        P = np.array(P)
        ends = [P[0].mean(0), P[-1].mean(0)]
        P = np.concatenate([np.tile(ends[0], (1, cols, 1)), P, np.tile(ends[1], (1, cols, 1))])
        P[0, :, 2], P[-1, :, 2] = -58, 168
        P[0, :, 1], P[-1, :, 1] = GROUND + 16, GROUND + 7
        u = np.broadcast_to(a / (2 * np.pi), P.shape[:2])
        v = np.broadcast_to(np.linspace(0, 1, len(P))[:, None], P.shape[:2])
        self.sheet(P, self.picture("shoe", u, v), {foot: 1.0}, name, PLAIN)
        if self.detail == "far" and kind != "tall":
            return
        # The shaft round the ankle, its top turned down.
        turn = np.linspace(-np.pi, np.pi, cols)
        rings = dict(
            laced=[(-846, 38, 46, 2), (-815, 38, 43, 0), (-785, 40, 45, -2), (-764, 43, 48, -4), (-757, 45, 50, -4), (-762, 48, 53, -4), (-782, 48, 53, -3)],
            tall=[(-846, 38, 46, 2), (-815, 38, 43, 0), (-745, 42, 49, -5), (-680, 49, 57, -11), (-622, 57, 66, -13), (-612, 60, 69, -13), (-650, 61, 70, -13)],
            low=[(-846, 38, 46, 2), (-830, 38, 44, 1), (-818, 38, 43, 0), (-811, 39, 44, 0), (-808, 41, 46, 0), (-811, 42, 47, 0), (-822, 42, 47, 0)],
            pointed=[(-846, 38, 46, 2), (-815, 38, 43, 0), (-785, 40, 45, -2), (-778, 41, 46, -3), (-774, 42, 47, -3), (-777, 44, 49, -3), (-792, 44, 49, -2)],
        )[kind]
        if not self.near:
            rings = [rings[k] for k in ((0, 2, 4) if self.detail == "mid" else (0, 4))]
        P = np.stack([np.stack([x0 + (h + 1.5 * np.sin(turn * 3 + y)) * np.sin(turn), np.full(cols, float(y)), f + (d + 1.5 * np.sin(turn * 2 + y)) * np.cos(turn)], -1) for y, h, d, f in rings])
        P[:, 0] = P[:, -1]
        low = smoothstep(ANKLE + 34, ANKLE - 8, P[..., 1])
        u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
        v = np.broadcast_to(np.linspace(1, 0, len(P))[:, None], P.shape[:2])
        self.sheet(P, self.picture("shaft", u, v), {shin: 1 - low, foot: low}, name, PLAIN, flip=True)

    # --- What is worn on top --------------------------------------------------------------------

    def front_radius(self, turn, y):
        """The outermost cloth of chest and skirt, for what lies upon it."""
        c = self.cut
        shape = np.broadcast(turn, y).shape
        A, Y = np.broadcast_to(turn, shape), np.broadcast_to(y, shape)
        D = np.stack([np.sin(A), 0 * A, np.cos(A)], -1).reshape(-1, 3)
        O = np.stack([0 * A, np.maximum(Y, -5), -4 + 0 * A], -1).reshape(-1, 3)
        chest = first_exit(lambda P: trunk(P, c.male, c.shape), O, D, 260).reshape(shape) + self.trunk_relief(A, Y)
        P = self.skirt_point(A, np.minimum(Y, BELT + 14))
        skirt = np.hypot(P[..., 0], P[..., 2])
        k = smoothstep(BELT + 26, BELT + 4, Y)
        return np.maximum(chest * (1 - k), skirt * k) * (k < 1) + skirt * (k >= 1)

    def apron(self):
        c = self.cut
        bib = c.apron == "leather"
        top = 372.0 if bib else BELT + 16
        foot = max(c.hem + (150 if c.long else -60), -640.0)
        rows, cols = self.pick(15 if bib else 11, 8 if bib else 6, 4), self.pick(13, 7, 5)
        y = np.linspace(top, foot, rows)
        if self.detail != "far":  # and where the belt holds it
            held = [BELT + 26, BELT + 3, BELT - 20] if self.near else [BELT]
            y = np.sort(np.concatenate([y[np.min(np.abs(y[:, None] - held), axis=1) > 9], held]))[::-1]
            y = y[y <= top]
            rows = len(y)
        half = np.interp(y, [-700, -300, 0, BELT, 120, 260, 372], [0.84, 0.92, 1.0, 1.0, 0.86, 0.66, 0.60])
        k = np.linspace(-1, 1, cols)
        A = half[:, None] * k
        Y = y[:, None] - 12 * (1 - np.abs(k) ** 3) * smoothstep(-100, foot, y)[:, None]
        # It spans the valleys of the cloth beneath and hangs straight below the hem.
        held = np.maximum(Y, c.hem + 4)
        spread_ = [self.front_radius(A + q, held) for q in (-0.16, 0.0, 0.16)]
        tied = np.exp(-(((Y - BELT) / 24) ** 2))  # flat under the belt
        r = np.max(spread_, axis=0) + 7 - 5 * tied + 2.2 * np.sin(A * 9 + 1) * smoothstep(0, -250, Y)
        P = np.stack([r * np.sin(A), Y, r * np.cos(A)], -1)
        uv = self.picture("apron", np.broadcast_to((k + 1) / 2, A.shape), np.broadcast_to(((top - y) / (top - foot))[:, None], A.shape))
        w = self.skirt_weights(P, c.hem)
        t = self.trunk_weights(P)
        up = smoothstep(BELT - 5, BELT + 40, P[..., 1])
        weights = {n: v * (1 - up) for n, v in w.items()}
        for n, v in t.items():
            weights[n] = weights.get(n, 0) + v * up
        self.sheet(P, uv, weights, "skirt", PLAIN)
        if self.detail != "far":  # and its back, for it hangs lower than a tunic
            self.sheet(P * [0.985, 1, 0.985], uv, weights, "skirt", PLAIN, flip=True)

    def laid_over(self, Q, deep=False):
        """Cloth laid on somebody whose arms hang goes where what is under it goes, or that would come
        through. Its weights, and where it is in the file, which holds everybody with raised arms.
        What reaches `deep` down the back lies still there when an arm goes forward, or it is drawn in
        between the ribs, and goes further with the arm in front of the shoulder."""
        worn = [p for p in self.parts if p[5] in ("trunk", "l_arm", "r_arm") and p[6] not in (SKIN, NAPE)]
        P, N, w = (np.concatenate([p[k] for p in worn]) for k in (0, 2, 4))
        ease = at_ease(self.cut.male)
        under = pose(P, N, w, **ease)[0]
        joints = ("torso", "l_upper", "r_upper")
        w = np.column_stack([w[:, J["torso"]] + w[:, J["pelvis"]], w[:, J["l_upper"]] + w[:, J["l_fore"]], w[:, J["r_upper"]] + w[:, J["r_fore"]]])
        flat = Q.reshape(-1, 3)
        gap = np.linalg.norm(flat[:, None] - under[None], axis=2)
        near = np.exp(-(((gap - gap.min(1, keepdims=True)) / 26) ** 2))
        w = near @ w / near.sum(1, keepdims=True)
        if deep:
            x, z = np.abs(flat[:, 0]), flat[:, 2]
            goes = 1 - smoothstep(0, -60, z) * smoothstep(170, 110, x)
            goes = goes * (1 + 0.45 * smoothstep(0, 60, z) * smoothstep(90, 150, x))
            w[:, 1:] *= np.minimum(goes, 1 / np.maximum(w[:, 1:].sum(1), 1e-6))[:, None]
            w[:, 0] = 1 - w[:, 1:].sum(1)
        # How each joint moves what goes with it, found by moving a corner and three edges.
        corner = np.concatenate([np.zeros((1, 3)), np.eye(3)])
        M, move = np.zeros((len(flat), 3, 3)), np.zeros((len(flat), 3))
        for k, name in enumerate(joints):
            one = np.zeros((4, len(JOINTS)))
            one[:, J[name]] = 1
            to = pose(corner, corner, one, **ease)[0]
            M += w[:, k, None, None] * (to[1:] - to[0]).T
            move += w[:, k, None] * to[0]
        P = np.linalg.solve(M, (flat - move)[..., None])[..., 0]
        return P.reshape(Q.shape), {name: w[:, k].reshape(Q.shape[:2]) for k, name in enumerate(joints)}

    def cape(self, kind):
        """What lies on the shoulders: a cape, or only a broad collar with two points."""
        c = self.cut
        collar = kind == "collar"
        cols, rows = self.pick(41, 23, 13), self.pick(5, 3, 2) if collar else self.pick(10, 6, 4)
        turn = np.linspace(-np.pi, np.pi, cols)
        k = np.linspace(0, 1, rows)
        root = [self.arm_frame(s) for s in (1, -1)]

        def under(P):
            d = trunk(P, c.male, c.shape) - 12
            for r, down, _ in root:
                # Over arms that hang, not over the raised ones they are modelled with.
                tilt = 0.10 + EASE_TILT[c.male]
                hang = np.array([np.sign(r[0]) * np.sin(tilt), -np.cos(tilt), 0.0])
                inside = r - [np.sign(r[0]) * (9 if c.male else 17), 16, 0]
                more = 9 if c.sleeves == "wide" or c.others and c.others[0] == "wide" else 0
                d = union(d, capsule(P, inside, inside + hang * 260, 57 + more, 70 + more), 40)
            return d

        # Laid along the slope of the shoulders: directions from the middle of the chest.
        high = np.array([0, 330.0, -6.0])
        if collar:  # open at the throat, with a point on each side of it
            throat, points = np.exp(-((turn / 0.20) ** 2)), np.exp(-(((np.abs(turn) - 0.42) / 0.20) ** 2))
            steep = np.radians(71.5 - k[:, None] * (15 - 12 * throat + 4 * points))
        else:
            steep = np.radians(np.interp(k, [0, 0.25, 0.5, 1.0], [71.5, 51, 26, -14]))[:, None]
            steep = steep - np.radians(6) * np.cos(turn) * (k[:, None] > 0.8)
        D = np.stack([np.cos(steep) * np.sin(turn), np.sin(steep) + 0 * turn, np.cos(steep) * np.cos(turn)], -1)
        O = np.tile(high, (D.size // 3, 1))
        r = first_exit(under, O, D.reshape(-1, 3), 420).reshape(D.shape[:2])
        # Round the neck it lies in an even line, whatever is under it.
        for row, most in ((0, 1.0), (1, 0.0 if collar else 0.6)):
            ring = r[row, :-1]
            even = np.max([np.roll(ring, q) for q in range(-2, 3)], axis=0) if self.near else ring
            for _ in range(self.pick(6, 3, 1)):
                even = (np.roll(even, 1) + 2 * even + np.roll(even, -1)) / 4
            r[row, :-1] += most * (even - ring)
            r[row, -1] = r[row, 0]
        fold = (3 + 9 * k[:, None]) * waves(turn, c.seed + 5, (7, 11), 0.8) * smoothstep(0.1, 0.7, k)[:, None]
        # Close at the neck, where a woman's linen may lie on it, and with room for the arms further out.
        r = r + (14 - 3 * k[:, None] if collar else 5 + 8 * smoothstep(0.3, 0.6, k[:, None]) + fold)
        P = high + D * r[..., None]
        if kind == "rag":
            r0 = np.random.default_rng(c.seed + 4)
            bites = np.interp(turn, np.linspace(-np.pi, np.pi, 24), np.append(v := r0.uniform(-1, 1, 23), v[0]))
            P[-1, :, 1] += 16 * bites
        P[:, 0] = P[:, -1] = (P[:, 0] + P[:, -1]) / 2
        # Rounded off at the neck and turned in, where it would stand up like two horns.
        P[0, :, 1] -= 9 * np.abs(np.sin(turn)) ** 3
        if self.detail != "far":
            if collar:
                back = [P[-1] - D[-1] * 4, P[-1] - D[-1] * 9 + [0, 14, 0]]
            else:
                high_up = -4 if self.near else -3
                back = [P[-1] - D[-1] * 5 - [0, 2, 0], P[-1] - D[-1] * 9 + [0, 16, 0], P[high_up] - D[high_up] * 13]
            P = np.concatenate([P, back])
        v = np.concatenate([k * 0.95, [0.98, 1.0, 1.0]])[: len(P)]
        if self.detail != "far":
            neck = np.stack([np.sin(turn), 0 * turn, np.cos(turn)], -1)
            under_it = [P[0] - 30 * neck - [0, 20, 0], P[0] - 5 * neck - [0, 0.5, 0]][: 2 if self.near else 1]
            P = np.concatenate([under_it, P])
            v = np.concatenate([np.zeros(len(under_it)), v])
        u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
        P, weights = self.laid_over(P, deep=not collar)
        box, region = ("collar", LINEN) if collar else ("cape", DYE_B)
        self.sheet(P, self.picture(box, u, np.broadcast_to(v[:, None], P.shape[:2])), weights, "trunk", region)
        if kind == "fur" and self.detail != "far":  # a roll of fur round the neck
            b = np.linspace(0, 2 * np.pi, self.pick(8, 5, 0))
            lie = 540 - 28 * (1 + np.cos(turn)) / 2
            ring = np.stack([(97 + 22 * np.cos(q)) * np.sin(turn) for q in b])
            deep = np.stack([-8 + (93 + 22 * np.cos(q)) * np.cos(turn) for q in b])
            tall = np.stack([lie + 17 * np.sin(q) for q in b])
            P = np.stack([ring, tall, deep], -1)
            u = np.broadcast_to((turn / np.pi + 1) / 2, P.shape[:2])
            v = np.broadcast_to(0.0 + 0.12 * np.linspace(0, 1, len(b))[:, None], P.shape[:2])
            self.sheet(P, self.picture("cape", u, v), dict(torso=1.0), "trunk", PLAIN, flip=True)

    def join(self):
        base = np.cumsum([0] + [len(p[0]) for p in self.parts])
        P = np.concatenate([p[0] for p in self.parts])
        T = np.concatenate([p[1] + b for p, b in zip(self.parts, base)])
        N = np.concatenate([p[2] for p in self.parts])
        uv = np.concatenate([p[3] for p in self.parts])
        w = np.concatenate([p[4] for p in self.parts])
        kind = np.concatenate([np.full(len(p[0]), PIECES.index(p[5]) * 8 + p[6]) for p in self.parts])
        option = np.concatenate([p[7] for p in self.parts])
        a, b, c = P[T[:, 0]], P[T[:, 1]], P[T[:, 2]]
        whole = np.linalg.norm(np.cross(b - a, c - a), axis=1) > 0.5
        # The triangles lie in the order of `OPTIONS`, so that a count of each is enough to find them.
        order = np.argsort(option[whole], kind="stable")
        return P, T[whole][order], N, uv, w / w.sum(1, keepdims=True), kind, np.bincount(option[whole], minlength=len(OPTIONS))


def slimmer(P, those):
    """Under a cape the upper arm is thinner than it would be, where no one sees it, so that it does not
    come through when it moves. It has its own size again at the elbow and at the seam."""
    P = P.copy()
    for side in (1, -1):
        mine = those & (P[:, 0] * side > 0)
        root, down = SHOULDER * [side, 1, 1], np.array([side * np.sin(RAISED), -np.cos(RAISED), 0])
        s = (P[mine] - root) @ down
        axis = root + s[:, None] * down
        P[mine] = axis + (P[mine] - axis) * (1 - 0.40 * smoothstep(0, 70, s) * smoothstep(290, 190, s))[:, None]
    return P


def tucked(P, those, hem):
    """Under a cape the chest is thinner as well, from a little over the hem of that up to the neck."""
    P = P.copy()
    y = P[those, 1]
    out = P[those] * [1, 0, 1]
    far = np.maximum(np.linalg.norm(out, axis=1), 1e-6)
    P[those] -= out / far[:, None] * (22 * smoothstep(hem + 30, hem + 90, y) * smoothstep(500, 440, y))[:, None]
    return P


def drape(fall, turn, t, y):
    """How a skirt hangs otherwise than it was modelled, at a turn round it, a part `t` of the way from the
    belt to the hem and a height: how far its folds are drawn round, how far it stands out, and how much
    higher it hangs."""
    draw, toward, count, depth, first, back, flare, lift, hip = fall
    loose = smoothstep(0.04, 0.34, t)
    shift = draw * smoothstep(0.05, 0.9, t) * (np.sin(turn - toward) + 0.35 * np.sin(2 * turn + toward))
    now = turn + shift
    # Rounded ridges, and narrower valleys between them.
    wave = 2 * np.abs(np.sin((count * now + first) / 2 + 0.3 * np.sin(2 * now + toward))) ** 1.2 - 1
    tucked_ = np.exp(-(((now - hip + np.pi) % (2 * np.pi) - np.pi) / 0.62) ** 2)
    push = loose * t * (depth * (0.4 + wave) + back * smoothstep(0.1, 1.0, -np.cos(now)) + flare + 0.28 * lift * tucked_ * (1 + np.sin(7 * now + 9 * t)))
    # The hands hang at the sides of whatever it is, and have as much room as before.
    hands = smoothstep(0.50, 0.85, np.abs(np.sin(now))) * smoothstep(-470, -380, y)
    push = np.where(push > 0, push * (1 - hands), push)
    # A fold that stands out takes its piece of the hem up with it.
    return shift, push, lift * t**1.6 * tucked_ + 0.35 * push * t


def let_fall(P, N, fall, hem):
    """The cloth below the belt as this fall has it. What lies upon a skirt goes with it."""
    x, y, f = P.T
    r, turn = np.hypot(x, f), np.arctan2(x, f)
    at = lambda a, h: np.stack(drape(fall, a, np.clip((BELT - h) / (BELT - hem), 0, 1.1), h))
    here = at(turn, y)
    by_turn, by_y = (at(turn + 0.01, y) - here) / 0.01, (at(turn, y + 2.0) - here) / 2.0
    thin = smoothstep(40, 130, r)  # the lid over the lining has its middle where no cloth is
    here, by_turn, by_y = here * thin, by_turn * thin, by_y * thin
    now, far = turn + here[0], r + here[1]
    out = np.column_stack([far * np.sin(now), y + here[2], far * np.cos(now)])
    # The normals go with the sides of a little field of the cloth.
    n = np.stack([N[:, 0] * np.sin(turn) + N[:, 2] * np.cos(turn), N[:, 0] * np.cos(turn) - N[:, 2] * np.sin(turn), N[:, 1]])
    R = np.maximum(r, 1)
    zero, one = np.zeros_like(r), np.ones_like(r)
    a = np.stack([one, zero, zero], 1)
    b = np.stack([by_turn[1] / R, far * (1 + by_turn[0]) / R, by_turn[2] / R], 1)
    c = np.stack([by_y[1], far * by_y[0], 1 + by_y[2]], 1)
    m = n[0][:, None] * np.cross(b, c) + n[1][:, None] * np.cross(c, a) + n[2][:, None] * np.cross(a, b)
    m /= np.maximum(np.linalg.norm(m, axis=1, keepdims=True), 1e-9)
    return out, np.column_stack([m[:, 0] * np.sin(now) + m[:, 1] * np.cos(now), m[:, 2], m[:, 0] * np.cos(now) - m[:, 1] * np.sin(now)])


def tailor(mesh, name, male, k=0):
    """Take off what cut k does not have, as `tailor` in figures.rs does it: for pictures and checks."""
    P, T, N, uv, w, kind, counts = mesh
    length, worn, swapped, fall = WORN[name][0 if male else 1][k]
    P, N, w, kind = P.copy(), N.copy(), w.copy(), kind.copy()
    piece, start, kept = kind // 8, 0, []
    for option, count in zip(OPTIONS, counts):
        part = T[start : start + count]
        start += count
        if option != "always" and option not in worn:
            continue
        kept.append(part)
        mine = np.zeros(len(P), bool)
        mine[part] = True
        sleeve, skirt = np.isin(piece, [1, 2]), piece == PIECES.index("skirt")
        turn = {
            "sleeves": sleeve & ("sleeves" in swapped), "others": sleeve & ("sleeves" in swapped),
            "always": skirt & ("skirt" in swapped), "cape": np.full(len(P), "cape" in swapped),
        }.get(option, np.zeros(len(P), bool))
        turn = mine & turn & np.isin(kind % 8, [DYE_A, DYE_B])
        kind[turn] = kind[turn] // 8 * 8 + (DYE_A + DYE_B - kind[turn] % 8)
        if option in ("sleeves", "others") and "cape" in worn:
            P = slimmer(P, mine & sleeve)
        if option == "always" and "cape" in worn:
            at = sum(counts[: OPTIONS.index("cape")])
            P = tucked(P, mine & (kind == DYE_A), P[T[at : at + counts[OPTIONS.index("cape")]], 1].min())
        if option == "collar" and "collar" in swapped:
            kind[mine] = kind[mine] // 8 * 8 + DYE_B
        if option in ("always", "apron") and length != 1:
            low = mine & skirt & (P[:, 1] < BELT)
            P[low, 1] = BELT + (P[low, 1] - BELT) * length
            N[low, 1] /= length
            N[low] /= np.linalg.norm(N[low], axis=1, keepdims=True)
            hang = Figure.skirt_weights(P, Cut(name, male).hem)
            w[low] = 0
            for joint, v in hang.items():
                w[low, J[joint]] = v[low]
    if any(fall):
        hem = P[(piece == PIECES.index("skirt")) & (kind % 8 != PLAIN), 1].min()
        hangs = (P[:, 1] < BELT) & ((piece == PIECES.index("skirt")) | ((piece == 0) & (w[:, J["l_thigh"]] + w[:, J["r_thigh"]] > 0)))
        P[hangs], N[hangs] = let_fall(P[hangs], N[hangs], fall, hem)
        hang = Figure.skirt_weights(P, Cut(name, male).hem)
        w[hangs] = 0
        for joint, v in hang.items():
            w[hangs, J[joint]] = v[hangs]
    T = np.concatenate(kept)
    used, T = np.unique(T, return_inverse=True)
    return P[used], T.reshape(-1, 3), N[used], uv[used], w[used], kind[used]


def turned(x=0.0, y=0.0, z=0.0):
    """Turns about the game's axes, in its own order Rz Ry Rx, for a picture's coordinates."""
    # The game's x and z point the other way from ours, so those two turns change sign.
    x, z = -x, -z
    a, b, c, d, e, f = np.cos(x), np.sin(x), np.cos(y), np.sin(y), np.cos(z), np.sin(z)
    Rx = np.array([[1, 0, 0], [0, a, -b], [0, b, a]])
    Ry = np.array([[c, 0, d], [0, 1, 0], [-d, 0, c]])
    Rz = np.array([[e, -f, 0], [f, e, 0], [0, 0, 1]])
    return Rz @ Ry @ Rx


def at_ease(male=True):
    """Arms that nobody is using: out from the hips, the elbow a little bent, the thumb turned
    forward. The game lays the same turns (`at_ease` in body.rs)."""
    turns = {}
    tilt = EASE_TILT[male]
    back, twist, elbow, roll = EASE
    for name, side in (("l", -1), ("r", 1)):
        turns[f"{name}_upper"] = turned(z=side * tilt) @ turned(x=-back) @ turned(y=side * twist)
        turns[f"{name}_fore"] = turned(x=elbow) @ turned(y=side * roll)
    return turns


def seat(P, w, kind):
    """The dress of someone who works sitting: all cloth below the belt goes with the legs, and lies
    on them. The game does the same when it reads the file (`figures.rs`)."""
    P, w = P.copy(), w.copy()
    cloth = kind // 8 == PIECES.index("skirt")
    y = P[:, 1]
    hem = y[cloth & (kind % 8 != PLAIN)].min() + 20
    deep = np.where((kind % 8 == PLAIN) & (y > hem), 102.0, 88.0)  # the thighs are 80
    # Pressed flat, but in order: what lay outside stays outside.
    press = lambda v, edge, give: np.sign(v) * (np.minimum(np.abs(v), edge) + give * np.maximum(np.abs(v) - edge, 0))
    # Over the outside of the thighs it falls away as they do; between them it spans.
    out = np.clip((np.abs(P[:, 0]) - HIP[0]) / 85, 0, 1)
    near = press(P[:, 2], deep * np.sqrt(1 - 0.93 * out**2), 0.12)
    P[:, 2] = np.where(cloth, P[:, 2] + (near - P[:, 2]) * smoothstep(BELT, BELT - 120, y), P[:, 2])
    P[:, 0] = np.where(cloth, P[:, 0] + (press(P[:, 0], 180, 0.3) - P[:, 0]) * smoothstep(BELT, BELT - 120, y), P[:, 0])
    t = smoothstep(BELT - 5, BELT - 90, y)
    left = smoothstep(-95, 95, P[:, 0])
    low = smoothstep(KNEE + 60, KNEE - 60, y)
    new = np.zeros_like(w)
    new[:, J["skirt"]] = 1 - t
    new[:, J["l_thigh"]], new[:, J["r_thigh"]] = t * left * (1 - low), t * (1 - left) * (1 - low)
    new[:, J["l_shin"]], new[:, J["r_shin"]] = t * left * low, t * (1 - left) * low
    w[cloth] = new[cloth]
    return P, w


def pose(P, N, w, **turns):
    """Move the mesh as the game does: for pictures and checks, never for the file.

    Each turn is a matrix from `turned`, laid on the joint's rest as the rig does.
    """
    parent = dict(pelvis=None, torso="pelvis", skirt="pelvis", neck="torso")
    at = dict(pelvis=np.zeros(3), torso=np.array([0, WAIST, 0]), skirt=np.zeros(3), neck=np.array([0, WAIST, 0]))
    rest = {k: np.eye(3) for k in at}
    bind = {k: np.eye(3) for k in at}
    spot = dict(at)
    for name, side in (("l", 1), ("r", -1)):
        S = SHOULDER * [side, 1, 1]
        out = np.array([side * np.sin(RAISED), -np.cos(RAISED), 0])
        parent.update({f"{name}_upper": "torso", f"{name}_fore": f"{name}_upper", f"{name}_thigh": "pelvis", f"{name}_shin": f"{name}_thigh", f"{name}_foot": f"{name}_shin"})
        at.update({f"{name}_upper": S, f"{name}_fore": S - [0, UPPER, 0], f"{name}_thigh": HIP * [side, 1, 1], f"{name}_shin": np.array([side * HIP[0], KNEE, 0]), f"{name}_foot": np.array([side * HIP[0], ANKLE, 0])})
        rest.update({f"{name}_upper": turned(z=-side * 0.10), f"{name}_fore": turned(x=0.16), f"{name}_thigh": turned(z=-side * 0.025), f"{name}_shin": np.eye(3), f"{name}_foot": np.eye(3)})
        a = side * RAISED
        lift = np.array([[np.cos(a), -np.sin(a), 0], [np.sin(a), np.cos(a), 0], [0, 0, 1]])
        bind.update({f"{name}_upper": lift, f"{name}_fore": lift, f"{name}_thigh": np.eye(3), f"{name}_shin": np.eye(3), f"{name}_foot": np.eye(3)})
        spot.update({f"{name}_upper": S, f"{name}_fore": S + out * UPPER, f"{name}_thigh": at[f"{name}_thigh"], f"{name}_shin": at[f"{name}_shin"], f"{name}_foot": at[f"{name}_foot"]})
    world = {}

    def place(name):
        if name not in world:
            R = rest[name] @ turns.get(name, np.eye(3))
            if parent[name] is None:
                world[name] = (R, turns.get("move", np.zeros(3)))
            else:
                Q, base = place(parent[name])
                world[name] = (Q @ R, base + Q @ (at[name] - at[parent[name]]))
        return world[name]

    out, shade = np.zeros_like(P), np.zeros_like(N)
    for name, k in J.items():
        R, base = place(name)
        M = R @ bind[name].T
        out += w[:, k : k + 1] * ((P - spot[name]) @ M.T + base)
        shade += w[:, k : k + 1] * (N @ M.T)
    head = place("torso")
    return out, shade / np.maximum(np.linalg.norm(shade, axis=1, keepdims=True), 1e-9), (head[0], head[1] + head[0] @ np.array([0, 445.0, 0]))


def build(name, male, detail, shape="grown"):
    return Figure(Cut(name, male, shape), detail).body().join()
