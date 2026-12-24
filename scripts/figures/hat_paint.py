"""Paint the hats: one picture for all of them, 1024 x 1024, laid out in `hats.CELLS`.

Linen, wool and felt are painted in the same neutral grey as the clothes, for each person's hat has a
dye of its own. Straw, iron and leather carry their own colours. Everything is measured in millimetres
on the hat itself, so threads and stitches are as big as they should be wherever the sheet is stretched.
"""

import numpy as np

import hats
from cloth_paint import DARK_LEATHER, MUD, NEUTRAL
from field import smoothstep
from paint import blur, grain, resize

SIZE = hats.SIZE
STRAW = np.array([158, 134, 88.0])
IRON = np.array([88, 88, 91.0])
RUST = np.array([0.86, 0.62, 0.44])
SWEAT = np.array([0.88, 0.78, 0.60])


class Place:
    """One piece of the picture, and for every pixel how far it lies along and up the cloth, in mm."""

    def __init__(self, name, part, rows=None, long=600.0, wide=60.0):
        x0, y0, x1, y1 = hats.box(name, part)
        self.at = (x0, y0, x1, y1)
        self.h, self.w = y1 - y0, x1 - x0
        u = np.clip((np.arange(self.w) + 0.5 - 2) / (self.w - 4), 0, 1)
        v = np.clip((np.arange(self.h) + 0.5 - 2) / (self.h - 4), 0, 1)
        self.u, self.v = np.meshgrid(u, v)
        if rows is None:
            self.along, self.up = self.u * long, self.v * wide
            self.warp, self.weft, self.size = self.along, self.up, (long, wide)
            return
        # The sheet itself, brought to the pixels it will be painted with.
        m, n = rows.shape[:2]
        r = np.interp(v, hats.climb(rows), np.arange(m))
        c = u * (n - 1)
        i, j = np.minimum(r.astype(int), m - 2), np.minimum(c.astype(int), n - 2)
        a, b = (r - i)[:, None, None], (c - j)[None, :, None]
        I, J = np.meshgrid(i, j, indexing="ij")
        P = (rows[I, J] * (1 - a) + rows[I + 1, J] * a) * (1 - b) + (rows[I, J + 1] * (1 - a) + rows[I + 1, J + 1] * a) * b
        step = lambda axis: np.linalg.norm(np.diff(P, axis=axis, prepend=np.take(P, [0], axis)), axis=2)
        self.along, self.up = np.cumsum(step(1), 1), np.cumsum(step(0), 0)
        self.left = self.up[-1:] - self.up  # and what remains to the last row
        # The threads run as the sheet does, in straight rows from edge to edge.
        self.size = (np.percentile(self.along[:, -1], 80), self.up[-1].mean())
        self.warp, self.weft = self.u * self.size[0], self.v * self.size[1]
        # Whether the sheet is open in front there, round a face, or goes all the way round.
        self.open = smoothstep(4, 16, np.abs(P[:, :1, 0]))


def threads(r, p, pitch, strength):
    """Warp and weft, no two threads quite alike."""
    out = np.ones(p.along.shape)
    for s in (p.warp, p.weft):
        k = s / pitch
        tone = r.normal(0, 1, int(k.max()) + 3)
        i = k.astype(int)
        t = k - i
        t = t * t * (3 - 2 * t)
        out += strength * (tone[i] * (1 - t) + tone[i + 1] * t)
    return out


def clouds(r, p, size):
    """Uneven wear and fading in patches some `size` millimetres across."""
    tall, wide = (max(int(s / size), 1) + 2 for s in p.size[::-1])
    return resize(grain(r, tall * 2, wide * 2, 1.0), p.h, p.w)


def stitched(p, distance, along, step=5.2):
    """A sewn line where `distance` is 0, both in mm: a groove with the thread lying in it."""
    groove = 1 - 0.20 * np.exp(-((distance / 1.5) ** 2)) + 0.06 * np.exp(-(((np.abs(distance) - 3.0) / 1.3) ** 2))
    thread = np.exp(-((distance / 0.9) ** 2)) * smoothstep(0.0, 0.35, np.sin(along * 2 * np.pi / step))
    return groove * (1 + 0.24 * thread)


def stained(colour, how_much, tint=MUD):
    return colour * (1 - np.clip(how_much, 0, 0.85)[..., None] * (1 - tint))


def linen(r, p, hem=11.0, sweat=0.35, seam=False):
    """Bleached on the grass, washed thin, yellow where it lies on the brow."""
    k = threads(r, p, 2.3, 0.013) * (1 + 0.020 * r.normal(0, 1, p.u.shape))
    k *= 1 + 0.045 * clouds(r, p, 40) + 0.03 * clouds(r, p, 14)
    # Creases from lying folded in the chest, and small ones from the wear.
    small = blur(clouds(r, p, 12), 1.2)
    k *= 1 + 0.10 * np.clip(small - blur(small, 5), -0.5, 0.5)
    if hem:
        k *= stitched(p, p.up - hem, p.along)
        k *= 1 + 0.05 * smoothstep(hem, hem - 2, p.up) - 0.16 * smoothstep(1.6, 0.0, p.up)
    if seam:
        k *= stitched(p, p.along - 1.0, p.up, 6.0)
    c = k[..., None] * np.full(3, NEUTRAL)
    front = smoothstep(0.62, 0.2, p.u)
    c = stained(c, sweat * smoothstep(30, 4, p.up) * front * (1 + 0.5 * clouds(r, p, 22)), SWEAT)
    return stained(c, 0.07 + 0.10 * np.clip(clouds(r, p, 34), 0, 1))


def wool(r, p, edge, hem=13.0, foot=None):
    """Thick fulled cloth: the threads all but gone, a nap on it, dust and rain in the folds."""
    k = threads(r, p, 3.4, 0.014) * (1 + 0.030 * r.normal(0, 1, p.u.shape))
    nap = blur(r.normal(0, 1, p.u.shape), 1.0) * 1.6 + blur(r.normal(0, 1, p.u.shape), 2.5) * 2.2
    k *= 1 + 0.045 * nap + 0.07 * clouds(r, p, 38) + 0.04 * clouds(r, p, 13)
    # Hemmed round the face, and sewn together over the crown and under the chin.
    k *= 1 + p.open * (stitched(p, edge - hem, p.up, 7.0) * (1 - 0.12 * smoothstep(2.0, 0.0, edge)) - 1)
    k *= 1 + (1 - p.open) * (stitched(p, edge - 1.0, p.up, 7.0) - 1)
    c = k[..., None] * np.full(3, NEUTRAL)
    worn = np.clip(clouds(r, p, 11) - 0.55, 0, 1)[..., None]
    c = c * (1 + 0.16 * worn)
    return stained(c, 0.10 + (0.35 * smoothstep(60, 0, foot) if foot is not None else 0) + 0.10 * np.clip(clouds(r, p, 26), 0, 1))


def felt(r, p, band_at, edge_at):
    """No threads at all, but matted hair; greasy at the band, bleached on top, a strap round the crown."""
    hair = blur(r.normal(0, 1, p.u.shape), 0.8) * 1.6 + blur(r.normal(0, 1, p.u.shape), 2.2) * 2.6
    k = 1 + 0.070 * hair + 0.10 * clouds(r, p, 30) + 0.06 * clouds(r, p, 10)
    k *= 1 + 0.16 * np.exp(-(((p.up - edge_at) / 5) ** 2))  # rubbed pale along the edge
    c = k[..., None] * np.full(3, NEUTRAL)
    above = p.up - band_at
    c = stained(c, 0.42 * np.exp(-((above - 10) / 16) ** 2) * (1 + 0.6 * clouds(r, p, 18)), np.array([0.50, 0.44, 0.38]))
    c = c * (1 + 0.14 * smoothstep(30, 80, above) + 0.05 * smoothstep(-8, -40, above))[..., None]
    dust = np.clip(clouds(r, p, 17) - 0.2, 0, 1) * smoothstep(0, 25, np.abs(above))
    c = c * (1 + 0.14 * dust[..., None] * np.array([1.0, 0.92, 0.78]))
    strap = smoothstep(1.0, 2.2, above) * smoothstep(14.5, 13.3, above)
    grip = 1 + 0.10 * grain(r, p.h, p.w, 2) - 0.30 * np.exp(-(((above - 2.6) / 0.9) ** 2)) - 0.30 * np.exp(-(((above - 12.9) / 0.9) ** 2))
    hide = DARK_LEATHER * 1.15 * grip[..., None] * stitched(p, above - 5.0, p.along, 6.0)[..., None]
    shade = 1 - 0.30 * np.exp(-(((above - 16) / 2.4) ** 2)) - 0.22 * np.exp(-((above / 1.6) ** 2))
    return c * shade[..., None] * (1 - strap[..., None]) + hide * strap[..., None]


def iron(r, p, brim):
    """Beaten, not polished: dents from the hammer, rust where the rain stands, rivets round the band."""
    dents = blur(clouds(r, p, 11), 0.8)
    k = 1 + 0.07 * np.clip(dents - blur(dents, 4), -0.7, 0.7) + 0.05 * clouds(r, p, 40) + 0.012 * r.normal(0, 1, p.u.shape)
    c = k[..., None] * IRON
    old = np.clip(clouds(r, p, 7) * 0.8 + clouds(r, p, 24) * 0.5 - 0.75, 0, 0.8) + 0.35 * smoothstep(7, 0, np.abs(p.up - brim)) * np.clip(clouds(r, p, 9) + 0.3, 0, 1)
    c = c * (1 - old[..., None] * 0.7 * (1 - RUST))
    ring = p.up - brim
    c = c * (1 - 0.35 * np.exp(-((ring / 1.8) ** 2)))[..., None]
    knob = np.hypot((p.along + 14) % 28 - 14, ring - 8)
    c = c * (1 + 0.35 * smoothstep(3.4, 2.2, knob) - 0.35 * np.exp(-(((knob - 4.2) / 1.0) ** 2)))[..., None]
    scratch = np.clip(blur(r.normal(0, 1, p.u.shape), 0.6) - 1.0, 0, 1)
    return c * (1 + 0.5 * scratch)[..., None]


def plaited(r, p, band_at):
    """Straw plaited in one long ribbon and sewn round and round, sun-bleached, broken here and there."""
    pitch = 9.0
    turn = p.up / pitch
    ribbon = turn - np.floor(turn)
    k = 1 - 0.34 * np.exp(-((np.minimum(ribbon, 1 - ribbon) / 0.10) ** 2))
    slant = np.where(ribbon < 0.5, ribbon, 1 - ribbon) * 9 + p.along
    k *= 1 + 0.13 * np.sin(slant * 2 * np.pi / 7.5) + 0.05 * r.normal(0, 1, p.u.shape)
    tone = r.normal(0, 1, int(turn.max()) + 2)[turn.astype(int)]
    k *= 1 + 0.05 * tone + 0.09 * clouds(r, p, 40)
    c = k[..., None] * STRAW * (1 + np.clip(clouds(r, p, 30), -1, 1)[..., None] * np.array([0.00, -0.03, -0.08]))
    above = p.up - band_at
    c = stained(c, 0.40 * np.exp(-((above - 6) / 12) ** 2), np.array([0.52, 0.42, 0.30]))
    cord = np.exp(-(((above - 5) / 3.2) ** 2))[..., None]
    return c * (1 - 0.75 * cord) + 0.75 * cord * np.array([70, 58, 46.0]) * (1 + 0.2 * np.sin(p.along * 1.4))[..., None]


class Picture:
    def __init__(self):
        self.out = np.full((SIZE, SIZE, 3), NEUTRAL)

    def put(self, place, colour):
        x0, y0, x1, y1 = place.at
        self.out[y0:y1, x0:x1] = colour


def turned_strip(r, name, kind):
    """What strings, knots and linings are painted with: hemmed along both sides."""
    p = Place(name, "scrap", long=600.0, wide=26.0)
    if kind == "linen":
        p.up = np.minimum(p.up, 26.0 - p.up)
        k = threads(r, p, 2.3, 0.013) * (1 + 0.020 * r.normal(0, 1, p.u.shape)) * (1 + 0.05 * clouds(r, p, 20))
        c = (k * (1 - 0.16 * smoothstep(3.0, 0.0, p.up)))[..., None] * np.full(3, NEUTRAL)
    else:
        k = (1 + 0.03 * r.normal(0, 1, p.u.shape)) * (1 + 0.07 * clouds(r, p, 14))
        c = 0.86 * k[..., None] * np.full(3, NEUTRAL)
    return p, stained(c, 0.08 + 0 * p.u)


def paint_hats():
    canvas = Picture()
    for index, (name, make) in enumerate(hats.HATS.items()):
        r = np.random.default_rng(7100 + index)
        p = Place(name, "sheet", make().sheet)
        kind = "linen"
        if name == "coif":
            c = linen(r, p, seam=True)
        elif name == "knotted":
            c = linen(r, p, hem=20.0, sweat=0.25)
        elif name == "wrapped":
            p.up, face = p.left, p.along  # its rows run from the crown down
            c = linen(r, p, hem=9.0, sweat=0.0)
            c = c * (1 + p.open * (stitched(p, face - 13.0, p.up) - 1))[..., None]
            c = stained(c, 0.22 * p.open * smoothstep(34, 4, face) * (1 + 0.5 * clouds(r, p, 22)), SWEAT)
            e = Place(name, "end", long=780.0, wide=70.0)
            canvas.put(e, stained(linen(r, e, hem=0, sweat=0.0) * (stitched(e, np.minimum(e.up, 70 - e.up) - 6, e.along) * stitched(e, 780 - e.along - 12, e.up))[..., None], 0.05 + 0 * e.u))
        elif name == "hood":
            kind = "wool"
            c = wool(r, p, p.along, foot=p.up)
        elif name == "veil":
            c = linen(r, p, hem=10.0, sweat=0.30)
        elif name == "rolled":
            kind = "wool"
            c = wool(r, p, p.along + 99)
        elif name == "straw":
            c = plaited(r, p, make().marks[0])
        elif name == "brim":
            kind = "wool"
            c = felt(r, p, *make().marks)
        else:
            kind = "iron"
            c = iron(r, p, make().marks[0])
        canvas.put(p, c)
        if name not in ("straw", "kettle"):
            canvas.put(*turned_strip(r, name, kind))
    return np.clip(canvas.out, 0, 255).astype(np.uint8)

