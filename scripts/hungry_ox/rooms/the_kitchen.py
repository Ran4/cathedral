"""The kitchen of the Hungry Ox: a great hearth with a bread oven beside it against the outer wall, one long table in the
middle, and round the other walls the dresser, the counter under the hatch, the place to wash up and the benches for bread and roots.

What is made here is made for this room. `put` lays a surface into the mesh of a material, and `turned`, `tube`, `skin` and `loft` make
surfaces: what was thrown or turned, what is long and bent, what is thin, and what has another shape at each end. The food and the ware
have their pictures on two sheets (`paint_kitchen.py`), and `FOOD` and `WARE` say where each of them lies there.
"""
from math import cos, sin

from shell import *  # noqa: F403

import drape
import pictures

# Where each small picture lies on the two sheets of paint_kitchen.py: x, y, and how wide and high it is, of 1024.
FOOD = dict(
    fish=(0, 0, 384, 192), herring=(0, 192, 384, 128), ham=(384, 0, 256, 256), hamcut=(640, 0, 128, 128), crumb=(640, 128, 128, 128), loaf=(768, 0, 256, 256),
    bacon=(0, 320, 256, 192), cheese=(256, 320, 256, 128), cheesecut=(256, 448, 128, 64), sausage=(384, 448, 128, 64), roast=(512, 256, 256, 128),
    fowl=(512, 384, 128, 128), stew=(640, 384, 128, 128), cabbage=(768, 256, 256, 256), onion=(0, 512, 128, 128), turnip=(128, 512, 128, 128),
    carrot=(256, 512, 128, 128), leek=(384, 512, 128, 128), apple=(512, 512, 128, 128), dough=(640, 512, 128, 128), bark=(768, 512, 256, 256),
    split=(0, 640, 256, 128), endgrain=(256, 640, 128, 128), raw=(384, 640, 128, 128), garlic=(512, 640, 128, 128), down=(384, 256, 128, 64), herb=(640, 640, 128, 128), birch=(0, 768, 256, 256),
    block=(256, 768, 256, 256), stock=(512, 768, 256, 128), ash=(512, 896, 256, 128), straw=(768, 768, 256, 256),
)
WARE = dict(
    glaze=(0, 0, 256, 256), soot=(256, 0, 256, 256), buff=(512, 0, 256, 256), slip=(768, 0, 256, 256), wood=(0, 256, 256, 256), pewter=(256, 256, 256, 256),
    wicker=(512, 256, 256, 128), border=(512, 384, 256, 64), towel=(768, 256, 256, 256), apron=(0, 512, 256, 256), sacking=(256, 512, 256, 256),
    leather=(512, 512, 128, 128), rope=(640, 512, 64, 128), blade=(704, 512, 64, 128), steel=(768, 512, 128, 128), tinned=(896, 512, 128, 128),
    green=(0, 768, 256, 256), stave=(256, 768, 256, 256), brick=(512, 768, 512, 256), copper=(512, 640, 256, 128), iron=(768, 640, 256, 128),
)
pictures.add("kitfood", 1.0)
pictures.add("kitware", 1.0)
pictures.add("kitlime", 2.3)
SHEETS = {name: ("kitfood", cell) for name, cell in FOOD.items()} | {name: ("kitware", cell) for name, cell in WARE.items()}
# The light is worked out closer than in other rooms: much stands on the tables and the floor, and has its shade there.
# A kitchen with a fire that always burns and white walls is lighter than a room with two dips.
TONE = dict(always=2.5, day=560.0, glare=3.0, even=0.050, about=1.55)
FILL = [((12.6, 1.6, 14.4), 10_500), ((15.6, 1.9, 14.4), 6_000)]
FINE = dict(stone=0.20, plaster=0.20, oak=0.30, kitlime=0.18)
# Over how many metres the light of a corner is made one with that of those about it, so that no shadow has teeth.
SOFT = dict(kitlime=0.085, stone=0.06, plaster=0.24)
# Where things stand against a wall or on the floor the faces are small, for the shade of each has to have an edge.
TOUCHES = [(HOUSE.at(*p), about, small, of) for p, about, small, of in (
    ((11.14, 1.55, 13.7), 0.75, 0.060, "kitlime"), ((11.14, 1.55, 14.9), 0.75, 0.060, "kitlime"), ((11.14, 1.45, 16.5), 0.60, 0.060, "kitlime"),
    ((15.6, 1.75, 11.12), 0.75, 0.060, "kitlime"), ((17.3, 1.60, 11.12), 0.75, 0.060, "kitlime"), ((18.9, 1.0, 11.12), 0.70, 0.070, "kitlime"),
    ((18.8, 1.6, 17.78), 0.60, 0.060, "kitlime"), ((16.46, 0.0, 13.2), 0.70, 0.080, "stone"), ((16.46, 0.0, 14.4), 0.70, 0.080, "stone"), ((16.46, 0.0, 15.6), 0.70, 0.080, "stone"),
    ((12.9, 0.0, 14.6), 0.60, 0.080, "stone"), ((17.9, 0.0, 16.3), 0.60, 0.080, "stone"), ((11.9, 0.0, 16.7), 0.60, 0.080, "stone"))]
# What a brush of 1 gives back in the materials that are older than these rooms.
on_stone = lambda c: np.asarray(c, float) / vec(0.319, 0.285, 0.232)
# The fire, the two windows, and where most people stand: metal shines towards them.
SHINE = ((18.45, 0.75, 14.75, 1.0), (19.3, 2.05, 11.75, 0.8), (19.3, 2.05, 16.64, 0.8), (16.45, 2.1, 14.4, 0.6))
EYE = (15.0, 1.6, 14.6)
# What a brush of 1 gives back in the picture of the beams, and so what the tints of boards are counted from.
BOARD = vec(0.319, 0.247, 0.180)
# The eight kinds of wood in `ox_board`.
CLEFT, SAWN, GREY, PINE, SMOKED, SILVER, ASH, ELM = range(8)
METAL = dict(copper=0.28, iron=0.27)
# How much the glaze on a pot throws back, and the fat on one that stands by the fire.
GLAZED = dict(glaze=0.20, green=0.22, slip=0.12, soot=0.08, onion=0.15, apple=0.25)
STEEL, DARK = vec(0.10, 0.095, 0.088), vec(0.040, 0.034, 0.030)
COPPER, BRASS = vec(0.34, 0.155, 0.082), vec(0.36, 0.215, 0.065)


def world(f, p):
    p = np.asarray(p, float)
    return f.o + p[..., :1] * f.x + p[..., 1:2] * f.y + p[..., 2:] * f.z


def bent(points, n):
    """A soft line through some points, in n pieces between each two."""
    p = np.asarray(points, float)
    q = np.concatenate([2 * p[:1] - p[1:2], p, 2 * p[-1:] - p[-2:-1]])
    out = []
    for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
        for t in np.arange(n) / n:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.array([*out, p[-1]])


class Cook:
    """The hands that make this room: `k` is its kit, and `r` its dice."""

    def __init__(self, room):
        self.room, self.k, self.r = room, room.k, room.k.r

    # --------------------------------------------------------------------------------------------- surfaces
    def brush(self, what, tint=1.0, spread=0.0):
        """The mesh of a picture of ours or of a material, and the colour for it. With a picture of ours `tint` is laid over
        it, and with a material it is the share of the light that it gives back."""
        tint = np.broadcast_to(np.asarray(tint, float), 3) * (1 + self.r.uniform(-spread, spread))
        if what in SHEETS:
            # The pictures of copper and iron are grey: the metal is in the tint, so that the same one does for brass.
            return self.k.batches[SHEETS[what][0]], pictures.even(SHEETS[what][0]) * tint / METAL.get(what, 1.0)
        by = {"oak": on_oak, "stone": on_stone, "plaster": on_lime}.get(what, lambda c: c)
        return self.k.batches[what], by(tint)

    def put(self, what, p, faces, uv, tint=1.0, tones=None, up=None, shine=0.0, spread=0.0, flat=False):
        """Corners in space and faces of three or four of them. It looks the way `up`, or as its corners go round if that is a word, or out of itself. `tones` are for each corner."""
        m, colour = self.brush(what, np.asarray(tint) * self.dull if what == "iron" else tint, spread)
        p = np.asarray(p, float).reshape(-1, 3)
        faces = np.asarray(faces, int)
        tri = faces if faces.shape[1] == 3 else np.concatenate([faces[:, (0, 1, 2)], faces[:, (0, 2, 3)]])
        uv = np.asarray(uv, float).reshape(-1, 2)
        if flat:
            p, uv = p[tri.ravel()], uv[tri.ravel()]
            tones = None if tones is None else np.broadcast_to(np.asarray(tones, float).reshape(len(tones), -1), (len(tones), 3))[tri.ravel()]
            tri = np.arange(len(p)).reshape(-1, 3)
        a, b, c = (p[tri[:, k]] for k in range(3))
        n = np.cross(b - a, c - a)
        ok = np.linalg.norm(n, axis=1) > 1e-10
        tri, n, a = tri[ok], n[ok], a[ok]
        if not len(tri):
            return
        way = 1 if isinstance(up, str) else (n @ np.asarray(up, float)).sum() if up is not None else ((a - p.mean(0)) * n).sum()
        if way < 0:
            tri, n = tri[:, ::-1], -n
        _, same = np.unique(np.round(p / 2e-5), axis=0, return_inverse=True)
        same = np.arange(len(p)) if flat else same.ravel()
        out = np.zeros((same.max() + 1, 3))
        for k in range(3):
            np.add.at(out, same[tri[:, k]], n)
        out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-12)
        out = out[same]
        c = np.broadcast_to(colour, p.shape).copy()
        if tones is not None:
            tones = np.asarray(tones, float)
            c *= tones.reshape(len(p), -1)
        shine = shine or GLAZED.get(what, 0.0)
        if shine:
            c *= self.gloss(p, out, shine)[:, None]
        first = len(m.p)
        if what == "oak":
            # `grain.py` lays it on one of the eight kinds of wood, and wants to know which corners are one board.
            m.faces += 1
            m.shifts.append(uv.min(0))
            m.kinds.append(m.kind)
            m.own += [len(m.shifts) - 1] * len(p)
            m.side += [m.faces] * len(p)
        m.p += list(p)
        m.n += list(out)
        m.uv += list(uv)
        m.c += list(c)
        m.i += [tuple(t) for t in (tri + first).tolist()]
        m.w += [self.k.piece] * len(p)

    def gloss(self, p, n, much):
        """How the light lies on metal: bright where it throws a lamp to most eyes, and dark beside that."""
        eye = HOUSE.at(*EYE) - p
        eye /= np.linalg.norm(eye, axis=1, keepdims=True)
        out = np.full(len(p), 1 - 0.28 * min(much, 1.0))
        for *at, strong in SHINE:
            way = HOUSE.at(*at) - p
            way /= np.linalg.norm(way, axis=1, keepdims=True)
            half = way + eye
            half /= np.maximum(np.linalg.norm(half, axis=1, keepdims=True), 1e-9)
            d = np.clip((n * half).sum(1), 0, 1)
            out += much * strong * (1.5 * d**26 + 0.45 * d**5)
        return out

    def spot(self, what, s, t):
        """Where a place in a picture of ours lies on its sheet, from 0 to 1 across and down."""
        x, y, w, h = SHEETS[what][1]
        edge = 3.0
        s, t = np.clip(s, 0, 1), np.clip(t, 0, 1)
        return np.stack([x + edge + (w - 2 * edge) * s, y + edge + (h - 2 * edge) * t], -1) / 1024

    def lay(self, what, s, t, size, shift=None):
        """The same for a material whose picture repeats: `size` are the metres across and down."""
        if what in SHEETS:
            return self.spot(what, s, t)
        tile = self.k.batches[what].tile
        shift = self.r.uniform(0, 1, 2) if shift is None else shift
        return np.stack([np.asarray(s) * size[0] / tile + shift[0], np.asarray(t) * size[1] / tile + shift[1]], -1)

    def grid(self, what, p, s, t, size=(1, 1), **more):
        """A net of corners, `p[row][column]`."""
        p = np.asarray(p, float)
        rows, cols = p.shape[:2]
        k = np.arange(rows * cols).reshape(rows, cols)
        faces = np.stack([k[:-1, :-1], k[:-1, 1:], k[1:, 1:], k[1:, :-1]], -1).reshape(-1, 4)
        if "tones" in more and more["tones"] is not None:
            e = np.asarray(more["tones"], float)
            more["tones"] = (np.broadcast_to(e, (rows, cols)) if e.ndim == 2 or e.ndim == 0 else np.broadcast_to(e, (rows, cols, 3))).reshape(rows * cols, -1)
        self.put(what, p.reshape(-1, 3), faces, self.lay(what, np.broadcast_to(s, (rows, cols)), np.broadcast_to(t, (rows, cols)), size), **more)

    def scraps(self, what, f, x, y, there, high, size=(2.3, 2.3), tones=None, **more):
        """A skin over the face of a frame, where `there(x, y)` is over 0. Its edge goes where that is 0, straight across each of the squares
        between the lines `x` and `y`. It lies `high(x, y)` over the face."""
        gx, gy = np.meshgrid(x, y)
        v = there(gx, gy)
        pts, faces = [], []
        for j in range(len(y) - 1):
            for i in range(len(x) - 1):
                c = [(x[a], y[b], v[b, a]) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))]
                if max(q[2] for q in c) <= 0:
                    continue
                ring = []
                for q, w in zip(c, c[1:] + c[:1]):
                    if q[2] > 0:
                        ring.append(q[:2])
                    if (q[2] > 0) != (w[2] > 0):
                        e = float(np.clip(q[2] / (q[2] - w[2]), 0.04, 0.96))
                        ring.append((q[0] + (w[0] - q[0]) * e, q[1] + (w[1] - q[1]) * e))
                n = len(pts)
                pts += ring
                faces += [(n, n + a, n + a + 1) for a in range(1, len(ring) - 1)]
        p = np.array(pts)
        tone = np.ones(len(p)) if tones is None else tones(p[:, 0], p[:, 1])
        self.put(what, world(f, np.stack([p[:, 0], p[:, 1], high(p[:, 0], p[:, 1])], 1)), faces, np.stack([p[:, 0] / size[0], -p[:, 1] / size[1]], 1), tones=tone, up=f.z, **more)

    def turned(self, what, f, rings, n=16, rough=0.0, top=False, by=None, times=1, tones=None, turn=None, oval=1.0, over=False, **more):
        """Rings of (radius, height) about the Y of a frame, from below on the outside over the brim and down within. With `top` its picture is seen
        from above; otherwise it goes round it `times` times, back and forth, and from the top down. `rough` is how far off the round it is. `by` has for
        each ring how far down in the picture it is, if it is not its height. With `over` the picture lies round a loaf like a cloth."""
        rings = np.asarray(rings, float)
        if n >= 7 and rings[:, 0].max() > 0.018:
            n = round(n * 1.25)
        turn = self.r.uniform(0, 2 * pi) if turn is None else turn
        a = np.linspace(0, 2 * pi, n + 1)
        c, s = np.cos(a), np.sin(a)
        rad = np.broadcast_to(rings[:, :1], (len(rings), n + 1)).copy()
        if rough:
            seed = int(self.r.integers(1 << 20))
            q = np.stack([np.broadcast_to(c * 1.3, rad.shape), rings[:, 1:] * 9 + 0 * rad, np.broadcast_to(s * 1.3, rad.shape)], -1)
            rad *= 1 + rough * noise(q.reshape(-1, 3), seed).reshape(rad.shape)
        rad[:, -1] = rad[:, 0]
        p = np.stack([rad * c, rings[:, 1:] + 0 * rad, rad * s * oval], -1)
        long = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(rings, axis=0).T))])
        if top:
            far = (long[-1] - long)[:, None] / long[-1] if over else rad / rings[:, 0].max()
            x, z = far * np.cos(a + turn), far * np.sin(a + turn)
            s_, t_, size = 0.5 + 0.492 * x, 0.5 + 0.492 * z, (1, 1)
        else:
            s_ = np.broadcast_to((a / (2 * pi) + (0 if what in SHEETS else turn)), rad.shape)
            if what in SHEETS:
                s_ = np.abs((s_ * times + 1) % 2 - 1) if times != 1 else s_
            lo, hi = rings[:, 1].min(), rings[:, 1].max()
            v = (hi - rings[:, 1]) / max(hi - lo, 1e-9) if by is None else np.asarray(by, float)
            t_ = np.broadcast_to((v if what in SHEETS else -long)[:, None], rad.shape)
            size = (2 * pi * rings[:, 0].max() * max(times, 1), 1)
        if tones is not None:
            tones = np.broadcast_to(np.asarray(tones, float)[:, None], rad.shape) if np.ndim(tones) == 1 else tones
        # What stands on something is darkest at its foot.
        up_ = rings[:, 1] - rings[:, 1].min()
        if up_.max() > 0.025 and np.argmin(rings[:, 1]) <= 1:
            foot = 1 - 0.5 * np.exp(-((up_ / min(0.03, up_.max() * 0.3)) ** 2))
            foot[np.argmax(up_):] = 1
            tones = (1.0 if tones is None else tones) * np.broadcast_to(foot[:, None], rad.shape)
        if "up" not in more:
            # It looks to the right of the way the rings go, whichever way that is: a dish within looks up, however deep it is.
            more["up"] = "so"
            if np.cross(f.x, f.y) @ f.z > 0:
                p, s_, t_ = p[:, ::-1], np.broadcast_to(s_, rad.shape)[:, ::-1], np.broadcast_to(t_, rad.shape)[:, ::-1]
                tones = tones if tones is None else np.broadcast_to(tones, rad.shape)[:, ::-1]
        self.grid(what, world(f, p), s_, t_, size, tones=tones, **more)

    def tube(self, what, points, r, n=6, each=False, ends=True, oval=1.0, side=None, times=1, tones=None, **more):
        """Something long and bent, in the world. `r` is how thick, for the whole or for each point. With `each` its picture comes anew in each
        piece. `oval` is how much thinner it is across `side`."""
        p = np.asarray(points, float)
        r = np.broadcast_to(np.asarray(r, float), len(p)).copy()
        way = np.gradient(p, axis=0)
        way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-12)
        x = np.asarray(side, float) if side is not None else np.cross(way[0], UP if abs(way[0][1]) < 0.9 else HOUSE.x)
        xs, zs = [], []
        for w in way:
            x = x - w * (x @ w)
            x = x / max(np.linalg.norm(x), 1e-9)
            xs.append(x)
            zs.append(np.cross(w, x))
        xs, zs = np.array(xs), np.array(zs)
        if ends:
            # It closes round its two ends.
            p = np.concatenate([p[:1] - way[:1] * r[0] * 0.35, p, p[-1:] + way[-1:] * r[-1] * 0.35])
            xs, zs, r = np.concatenate([xs[:1], xs, xs[-1:]]), np.concatenate([zs[:1], zs, zs[-1:]]), np.concatenate([[0], r, [0]])
        a = np.linspace(0, 2 * pi, n + 1)
        ring = p[:, None] + r[:, None, None] * (np.cos(a)[:, None] * oval * xs[:, None] + np.sin(a)[:, None] * zs[:, None])
        ring[:, -1] = ring[:, 0]
        long = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        s = np.broadcast_to(a / (2 * pi), ring.shape[:2])
        if what in SHEETS:
            s = np.abs((s * times + 1) % 2 - 1) if times != 1 else s
        t = np.broadcast_to((long / long[-1] if what in SHEETS else long)[:, None], ring.shape[:2])
        if tones is not None and ends:
            tones = np.concatenate([tones[:1], tones, tones[-1:]])
        tones = None if tones is None else np.broadcast_to(np.asarray(tones, float)[:, None], ring.shape[:2])
        size = (2 * pi * r.max(), 1.0)
        if not each:
            # In its picture split wood has the grain across the sheet.
            return self.grid(what, ring, *((t, s) if what == "split" else (s, t)), size, tones=tones, **more)
        rows = len(ring)
        q = np.stack([ring[:-1], ring[1:]], 1).reshape(-1, n + 1, 3)
        k = np.arange(2 * (rows - 1) * (n + 1)).reshape(rows - 1, 2, n + 1)
        faces = np.stack([k[:, 0, :-1], k[:, 0, 1:], k[:, 1, 1:], k[:, 1, :-1]], -1).reshape(-1, 4)
        t = np.tile(np.array([0.0, 1.0])[:, None], (rows - 1, n + 1))
        s = np.broadcast_to(a / (2 * pi), t.shape)
        self.put(what, q, faces, self.lay(what, s, t, size), **more)

    def skin(self, what, f, fn, n=(8, 8), across=(0, 1), down=(0, 1), size=(0.5, 0.5), up=(0, 0, 1), tone=None, both=0.0, **more):
        """Something thin: `fn(s, t)` tells where it is, for s and t from 0 to 1. It looks `up`, and with `both` also the other way, so far behind."""
        s, t = np.meshgrid(np.linspace(0, 1, n[0] + 1), np.linspace(0, 1, n[1] + 1))
        p = world(f, np.stack(np.broadcast_arrays(*fn(s, t)), -1))
        u, v = across[0] + (across[1] - across[0]) * s, down[0] + (down[1] - down[0]) * t
        way = f.way(*up)
        tones = None if tone is None else np.broadcast_to(tone(s, t), s.shape)
        self.grid(what, p, u, v, size, up=way, tones=tones, **more)
        if both:
            self.grid(what, p - way * both, u, v, size, up=-way, tones=tones, **more)

    def loft(self, what, f, rings, s=None, t=None, size=(0.5, 0.5), caps=True, **more):
        """From ring to ring of corners, in a frame. Each goes round and ends where it began."""
        p = np.asarray(rings, float)
        if caps:
            first, last = (np.broadcast_to(q[:-1].mean(0), q.shape)[None] for q in (p[0], p[-1]))
            p = np.concatenate([first, p, last])
        rows, cols = p.shape[:2]
        s = np.linspace(0, 1, cols)[None] if s is None else s
        t = np.linspace(0, 1, rows)[:, None] if t is None else t
        self.grid(what, world(f, p), s, t, size, **more)

    # --------------------------------------------------------------------------------------------- iron, rope and wood
    def rope(self, points, r=0.006, soft=5, n=4, tint=1.0):
        """Cord, in world places. Each piece has the whole picture, so that its strands stay as they are."""
        p = np.asarray(points, float)
        long = np.linalg.norm(np.diff(p, axis=0), axis=1).sum()
        p = bent(p, soft) if soft else p
        if r >= 0.008:
            # As many pieces as the strands ask for.
            run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
            count = max(1, int(min(40, round(long / (r * 9)))))
            p = np.stack([np.interp(np.linspace(0, run[-1], count + 1), run, p[:, k]) for k in range(3)], 1)
        self.tube("rope", p, r, n, each=True, ends=False, tint=tint)

    # How bright bare iron is: what hangs in the smoke is black.
    dull = 1.0

    def iron(self, points, r=0.006, n=5, soft=0, tint=DARK * 1.6, **more):
        p = bent(points, soft) if soft else points
        n = min(n, 4) if np.max(r) < 0.0062 else n
        self.tube("iron", p, r, n, tint=tint, **{"shine": 0.5, **more})

    def hook(self, p, size=0.05, r=0.004, way=None):
        """A hook shaped like an S, that hangs from the place p."""
        x = HOUSE.x if way is None else way
        a = np.array([(-0.5, -0.30), (-0.30, 0.02), (0.05, -0.05), (0.05, -0.5), (-0.02, -1.0), (0.25, -1.28), (0.55, -1.05), (0.60, -0.85)]) * size
        self.iron([p + x * q + UP * (h + 0.0) for q, h in a], r, 5, 2)
        return p + x * size * 0.22 - UP * size * 1.2

    def chain(self, a, b, link=0.045, r=0.0032):
        a, b = np.asarray(a, float), np.asarray(b, float)
        long = np.linalg.norm(b - a)
        count = max(1, round(long / (link * 0.78)))
        way = (b - a) / long
        x = unit(np.cross(way, HOUSE.x + 0.01 * UP))
        z = np.cross(way, x)
        for j in range(count):
            side = x if j % 2 else z
            mid = a + (b - a) * (j + 0.5) / count
            q = [mid + side * link * 0.24 * cos(e) + way * link * 0.5 * sin(e) for e in np.linspace(0, 2 * pi, 7)]
            self.tube("iron", q, r, 3, ends=False, tint=DARK * 1.5)

    def nail(self, f, x, y, z=0.0, size=0.009):
        self.k.tint(self.k.clay, DARK, 0.1)
        self.k.lathe(self.k.clay, f.on(x, y, z, pitch=90), [(size, 0.0), (size * 0.7, size * 0.6), (0, size * 0.8)], 6)

    def plank(self, f, x, y, z, tint=WORN, along="x", chip=0.006, cut=0.5, spread=0.14, **more):
        """A board or a post between these places in a frame, with its grain along one of its axes."""
        mid = [(a + b) / 2 for a, b in (x, y, z)]
        size = [b - a for a, b in (x, y, z)]
        axis = "xyz".index(along)
        a, b = list(mid), list(mid)
        a[axis], b[axis] = (x, y, z)[axis]
        # `wide` lies across `up`.
        up, wide, high = {0: (f.y, size[2], size[1]), 1: (f.z, size[0], size[2]), 2: (f.y, size[0], size[1])}[axis]
        self.k.beam(f.at(*a), f.at(*b), wide, high, tint * 1.25, up=up, chip=chip, cut=cut, spread=spread, **more)

    def bracket(self, f, x, y, deep, drop=None, thick=0.032, tint=TIMBER * 0.75):
        """A piece of board sawn round, under a shelf whose board lies on y."""
        drop = deep * 0.95 if drop is None else drop
        a = np.linspace(0, pi / 2, 5)
        ring = [(0.0, y), (deep, y), (deep, y - 0.022), *((deep - (deep - 0.028) * sin(e) , y - 0.022 - (drop - 0.022) * (1 - cos(e))) for e in a[1:]), (0.0, y - drop)]
        if self.r.random() < 0.6:
            # Most are only a bit of board, cut aslant.
            drop *= self.r.uniform(0.75, 1.05)
            ring = [(0.0, y), (deep * 0.94, y), (deep * 0.94, y - 0.03), (0.035, y - drop), (0.0, y - drop)]
        tint = tint * self.r.uniform(0.7, 1.15)
        for s in (-1, 1):
            self.k.tint(self.k.oak, tint, 0)
            q = [f.at(x + s * thick / 2, v, u) for u, v in ring]
            for j in range(1, len(ring) - 1):
                self.k.oak.face([q[0], q[j], q[j + 1]], f.x * s, [(ring[m][0], ring[m][1]) for m in (0, j, j + 1)])
        self.k.tint(self.k.oak, tint * 0.9, 0)
        for (u0, v0), (u1, v1) in zip(ring[1:], ring[2:]):
            self.k.oak.face([f.at(x - thick / 2, v0, u0), f.at(x + thick / 2, v0, u0), f.at(x + thick / 2, v1, u1), f.at(x - thick / 2, v1, u1)], f.way(0, -(u0 - u1) if u0 != u1 else 0, 1.0 if u0 == u1 else v0 - v1 + 1e-6), [(0, -v0 - u0), (thick, -v0 - u0), (thick, -v1 - u1), (0, -v1 - u1)])

    def brace(self, a, b, out, bow, wide=0.13, high=0.15, tint=TIMBER * 0.62, n=8):
        """A strut that grew bent, in one piece. Its belly looks along `out`."""
        a, b, out = np.asarray(a, float), np.asarray(b, float), np.asarray(out, float)
        t = np.linspace(0, 1, n + 1)
        mid = a + (b - a) * t[:, None] + out * (bow * 4 * t * (1 - t))[:, None]
        way = np.gradient(mid, axis=0)
        way /= np.linalg.norm(way, axis=1, keepdims=True)
        x = unit(np.cross(b - a, out))
        y = np.cross(way, x)
        w, h, e = wide / 2, high / 2, 0.016
        ring = [(-w + e, -h), (w - e, -h), (w, -h + e), (w, h - e), (w - e, h), (-w + e, h), (-w, h - e), (-w, -h + e), (-w + e, -h)]
        p = np.array([[m + x * u + q * v for u, v in ring] for m, q in zip(mid, y)])
        run = np.concatenate([[0], np.cumsum([np.hypot(c[0] - d[0], c[1] - d[1]) for c, d in zip(ring[1:], ring)])])
        long = np.linalg.norm(b - a)
        for j in range(len(ring) - 1):
            self.grid("oak", p[:, j : j + 2], run[None, j : j + 2], t[:, None], (1, long), tint=np.asarray(tint) * BOARD * (1.2 if j % 2 else 1.0), up=x * (ring[j][0] + ring[j + 1][0]) + y[n // 2] * (ring[j][1] + ring[j + 1][1]))

    def of(self, kind=None):
        """What the next things are made of: one of CLEFT, SAWN ..., or as `grain.py` likes."""
        self.k.oak.kind = kind

    def top(self, f, x, z, high, thick=0.05, planks=3, tint=vec(0.95, 0.74, 0.50), tone=None, fine=0.075, along="x", gap=0.004):
        """A top of planks where much stands and much has been cut: its corners lie so close that each thing throws its shade on it. `tone(x, z)`
        makes it lighter or darker."""
        k, r = self.k, self.r
        long, across = (x, z) if along == "x" else (z, x)
        cuts = np.linspace(0, 1, planks + 1)
        cuts[1:-1] += r.uniform(-0.12, 0.12, planks - 1) / planks
        k.tint(k.clay, vec(0.030, 0.022, 0.015), 0.0)
        for e in cuts[1:-1]:
            m = across[0] + (across[1] - across[0]) * e
            ring = [(u, v) for u, v in ((long[0], m - 0.016), (long[1], m - 0.016), (long[1], m + 0.016), (long[0], m + 0.016))]
            k.clay.face([f.at(u, high - 0.014, v) if along == "x" else f.at(v, high - 0.014, u) for u, v in ring], UP, [(0, 0)] * 4)
        for a, b in zip(cuts, cuts[1:]):
            a, b = across[0] + (across[1] - across[0]) * a + gap / 2, across[0] + (across[1] - across[0]) * b - gap / 2
            e0, e1 = long[0] - r.uniform(0, 0.012), long[1] + r.uniform(0, 0.012)
            n, m = max(1, round((e1 - e0) / fine)), max(2, round((b - a) / fine))
            s, t = np.meshgrid(np.linspace(e0, e1, n + 1), np.linspace(a, b, m + 1))
            seed, dy = int(r.integers(1 << 20)), r.uniform(-0.002, 0.002)
            hollow = 0.004 * noise(np.stack([s * 2.2, t * 5, 0 * s], -1).reshape(-1, 3), seed).reshape(s.shape) + dy
            edge = np.minimum(np.minimum(s - e0, e1 - s), np.minimum(t - a, b - t))
            y = high + hollow - 0.010 * (edge < 1e-6)
            px, pz = (s, t) if along == "x" else (t, s)
            much = 1 + 0.20 * noise(np.stack([s * 3.1, t * 11, 0 * s + 7], -1).reshape(-1, 3), seed).reshape(s.shape)
            much = much * (1 - 0.48 * (edge < 1e-6))
            c = much[..., None] * (tone(px, pz) if tone else np.ones(3))
            shift = r.uniform(0, 1, 2)
            tile = k.oak.tile
            uv = np.stack([t / tile + shift[0], s / tile + shift[1]], -1)
            p = world(f, np.stack([px, y, pz], -1))
            rows, cols = s.shape
            q = np.arange(rows * cols).reshape(rows, cols)
            self.put("oak", p, np.stack([q[:-1, :-1], q[:-1, 1:], q[1:, 1:], q[1:, :-1]], -1).reshape(-1, 4), uv, tint * r.uniform(0.9, 1.08) * BOARD * 1.25, tones=c.reshape(-1, 3), up=UP)
            # Its edges, and below.
            lo, hi = high - thick, high - 0.009
            q0, q1 = (e0, e1), (a, b)
            mix_ = lambda u, v, w: f.at(u, w, v) if along == "x" else f.at(v, w, u)
            k.tint(k.oak, tint * 0.75, 0.08)
            for v, way in ((a, -1), (b, 1)):
                for u0, u1 in zip(np.linspace(*q0, 7), np.linspace(*q0, 7)[1:]):
                    k.oak.face([mix_(u0, v, lo), mix_(u1, v, lo), mix_(u1, v, hi), mix_(u0, v, hi)], (f.z if along == "x" else f.x) * way, [(0, -u0), (0, -u1), (thick, -u1), (thick, -u0)])
            for u, way in ((e0, -1), (e1, 1)):
                k.oak.face([mix_(u, a, lo), mix_(u, b, lo), mix_(u, b, hi), mix_(u, a, hi)], (f.x if along == "x" else f.z) * way, [(a, 0), (b, 0), (b, thick * 0.3), (a, thick * 0.3)])
            k.tint(k.oak, tint * 0.5, 0.08)
            k.oak.face([mix_(e0, a, lo), mix_(e1, a, lo), mix_(e1, b, lo), mix_(e0, b, lo)], -UP, [(a, -e0), (a, -e1), (b, -e1), (b, -e0)])

    # --------------------------------------------------------------------------------------------- pots and pans
    def jug(self, f, r=0.09, high=0.24, kind="glaze", n=14, spout=True, tint=1.0, handle=True):
        """Thrown, with a handle that was pulled and pressed on, and a lip that a thumb bent."""
        b = self.r.uniform(0.92, 1.06)
        out = [(r * 0.60, 0.0), (r * 0.66, high * 0.02), (r * 0.90 * b, high * 0.20), (r * 1.0 * b, high * 0.40), (r * 0.93 * b, high * 0.56), (r * 0.66, high * 0.75), (r * 0.56, high * 0.86), (r * 0.645, high)]
        rough = self.r.uniform(0.008, 0.02) * (0.5 if n > 18 else 1)
        turn = self.r.uniform(0, 2 * pi)
        if n > 18:
            # One looks at it from close by.
            h_ = np.array(out)
            e = np.linspace(0, len(out) - 1, 15)
            out = [tuple(q) for q in np.stack([np.interp(e, np.arange(len(out)), h_[:, 0]) * (1 + 0.012 * np.sin(e * 2.6)), np.interp(e, np.arange(len(out)), h_[:, 1])], 1)]
        self.turned(kind, f, [*out, (r * 0.57, high * 0.995), (r * 0.48, high * 0.84), (0, high * 0.70)], n, rough, tint=tint, turn=turn, spread=0.10, tones=[0.8] + [1.0] * (len(out) - 1) + [0.9, 0.5, 0.15])
        if spout:
            # The lip is drawn out over what was there.
            self.skin(kind, f, lambda s, t: (-r * (0.60 + 0.30 * (1 - t) * (1 - (2 * s - 1) ** 2)), high * (1.005 - 0.16 * t + 0.02 * np.abs(2 * s - 1)), r * 0.30 * (2 * s - 1) * (1 - 0.35 * t)), (4, 2), (0.1, 0.3), (0.02, 0.2), up=(-1, 0, 0), both=0.004, tint=tint)
        if handle:
            a = [(r * 0.55, high * 0.93, 0), (r * 1.05, high * 0.96, 0), (r * 1.50, high * 0.78, 0), (r * 1.42, high * 0.55, 0), (r * 0.98, high * 0.40, 0)]
            self.tube(kind, world(f, bent(a, 2)), np.linspace(0.105, 0.08, 9) * r * 1.15, 6 if n < 18 else 9, oval=1.7, side=f.z, tint=np.asarray(tint) * 0.85)

    def pipkin(self, f, r=0.09, high=0.15, kind="soot", lid=False, n=14):
        """A pot on three feet that stands in the embers, with a hollow handle."""
        rings = [(0, 0.030), (r * 0.5, 0.032), (r * 0.9, high * 0.38), (r, high * 0.58), (r * 0.86, high * 0.82), (r * 0.72, high * 0.90), (r * 0.82, high), (r * 0.76, high), (r * 0.66, high * 0.88), (r * 0.9, high * 0.6), (0, high * 0.5)]
        self.turned(kind, f, rings, n, 0.015, spread=0.1, tones=[0.8] * 7 + [0.8, 0.5, 0.3, 0.15])
        for a in round_about(3, self.r.uniform(0, 2)):
            self.tube(kind, [f.at(r * 0.62 * cos(a), high * 0.25, r * 0.62 * sin(a)), f.at(r * 0.80 * cos(a), 0.0, r * 0.80 * sin(a))], [0.013, 0.008], 5, tint=0.7)
        self.tube(kind, [f.at(r * 0.9, high * 0.66, 0), f.at(r * 1.9, high * 0.86, 0)], [0.013, 0.017], 7, tint=0.9)
        if lid:
            self.turned("buff", f.on(0, high * 0.99, 0, roll=self.r.uniform(-3, 3)), [(r * 0.84, 0), (r * 0.80, 0.010), (r * 0.25, 0.022), (r * 0.12, 0.030), (r * 0.17, 0.045), (0, 0.050)], 12, 0.01)

    def bowl(self, f, r=0.10, high=0.055, kind="wood", n=13, full=None, tint=1.0, nested=False):
        """Turned or thrown. `full` is what is in it. Of one that is `nested` another stands in it, and only its edge shows."""
        inside = kind if kind in ("slip", "wood", "pewter") else None
        round_, tint = ("buff" if kind == "slip" else kind), np.asarray(tint) * self.r.uniform(0.82, 1.12)
        out = [(r * 0.42, 0.0), (r * 0.46, high * 0.10), (r * 0.78, high * 0.48), (r * 0.97, high * 0.92), (r, high)][2 if nested else 0:]
        within = [(r, high), (r * 0.93, high * 0.97), (r * 0.72, high * 0.50), (r * 0.40, high * 0.20), (0, high * 0.15)]
        within = within[:3] if nested else within[:2] + [(r * 0.80, high * 0.62)] if full else within
        wob = self.r.uniform(0.006, 0.018)
        if kind in ("wood", "pewter"):
            self.turned(kind, f, out, n, wob, tint=tint * 0.8, by=[0.45, 0.5, 0.6, 0.8, 0.9][-len(out):], turn=0.0)
        else:
            self.turned(round_, f, out, n, wob, tint=tint)
        self.turned(inside or round_, f, within, n, wob, top=inside is not None, tint=tint, tones=[1.05, 1.0, 0.92, 0.88, 0.88][:len(within)])
        if full:
            self.turned(full, f.on(0, high * 0.62, 0), [(r * 0.80, 0), (r * 0.45, 0.004), (0, 0.005)], n, top=True)

    def pile(self, f, kind, r, count, step=0.0225, high=0.055, n=11):
        """Bowls in each other, as they were set down."""
        g = self.r
        for j in range(count):
            self.bowl(f.on(g.uniform(-0.006, 0.006), step * j, g.uniform(-0.006, 0.006), turn=g.uniform(0, 360), roll=g.uniform(-2, 2)), r * g.uniform(0.97, 1.03), high, kind, n, nested=j < count - 1)

    def dish(self, f, r=0.15, kind="slip", n=16, tint=1.0, back=True):
        """A wide flat one. Its `back` is left out where it lies against something."""
        h = r * 0.20
        tint = np.asarray(tint) * self.r.uniform(0.88, 1.1)
        if back:
            self.turned("buff" if kind == "slip" else kind, f, [(0, 0.0), (r * 0.62, 0.0), (r * 0.99, h * 0.88), (r, h)], n, 0.008, tint=tint * 0.8)
        self.turned(kind, f, [(r, h), (r * 0.97, h), (r * 0.72, h * 0.45), (r * 0.64, h * 0.28), (0, h * 0.26)], n, 0.008, top=True, tint=tint, tones=[1.1, 1.0, 0.95, 0.9, 1], shine=0.25 if kind != "wood" else 0)

    def mug(self, f, r=0.042, high=0.10, kind="buff", tint=1.0):
        self.turned(kind, f, [(r * 0.70, 0), (r * 1.08, high * 0.36), (r * 0.84, high * 0.80), (r * 0.94, high), (r * 0.84, high), (r * 0.74, high * 0.75), (0, high * 0.5)], 10, 0.02, tint=tint, spread=0.14, tones=[0.7, 1, 1, 1, 0.9, 0.35, 0.2])
        a = [(r * 0.90, high * 0.84, 0), (r * 1.45, high * 0.84, 0), (r * 1.62, high * 0.55, 0), (r * 1.35, high * 0.28, 0), (r * 0.95, high * 0.22, 0)]
        self.tube(kind, world(f, a), r * 0.15, 4, oval=1.5, side=f.z, tint=np.asarray(tint) * 0.85)

    def crock(self, f, r=0.13, high=0.30, kind="buff", cloth=False, tint=1.0):
        """A tall pot for lard, salt or pickles. With `cloth` it has one tied over it."""
        rings = [(r * 0.80, 0), (r * 0.86, high * 0.04), (r * 1.0, high * 0.42), (r * 0.97, high * 0.78), (r * 0.80, high * 0.92), (r * 0.88, high)]
        if not cloth:
            rings += [(r * 0.80, high), (r * 0.74, high * 0.9), (0, high * 0.74)]
        self.turned(kind, f, rings, 12, 0.014, tint=tint, spread=0.08, tones=([0.8] * 6 + [0.8, 0.45, 0.15])[:len(rings)])
        if cloth and kind in ("glaze", "green", "slip"):
            # A lid that was sawn from the end of a cask, with a bar to take it by.
            h = f.on(0, high + 0.001, 0, turn=self.r.uniform(0, 180), roll=self.r.uniform(-2, 2))
            self.turned("wood", h, [(r * 0.96, 0.0), (r * 0.97, 0.014), (0, 0.015)], 13, 0.02, top=True, tint=vec(0.62, 0.56, 0.50) * self.r.uniform(0.75, 1.15))
            self.plank(h, (-r * 0.55, r * 0.55), (0.014, 0.030), (-0.012, 0.012), WORN * 0.6, chip=0.003)
        elif cloth:
            # A square of old linen, whose corners hang down.
            turn = self.r.uniform(0, pi / 2)
            e, t = np.meshgrid(np.linspace(0, 2 * pi, 20), np.array([0.0, 0.88, 0.97, 1.0, 1.0, 1.0]))
            k_ = np.arange(1, 7)[:, None] * np.ones(20)
            corner = np.abs(np.cos(2 * e + turn)) ** 3
            fold = np.sin(e * 7 + turn) * 0.5 + np.sin(e * 11) * 0.3
            fall = np.clip((k_ - 3) / 3, 0, 1)
            long = min(0.10, high * 0.42) * (0.45 + 0.75 * corner)
            rr = r * (0.90 * t) + np.where(k_ == 4, -0.004, 0) + fall * (r * 0.10 + 0.007 * fold + 0.010 * corner)
            y = high * 1.010 + 0.007 * (1 - t) - 0.012 * (k_ == 3) - 0.022 * (k_ >= 4) - np.clip((k_ - 4) / 2, 0, 1) * long
            self.grid("apron", world(f, np.stack([rr * np.cos(e), y, rr * np.sin(e)], -1)), 0.5 + 0.45 * t * np.cos(e), 0.5 + 0.45 * (t + 0.25 * fall) * np.sin(e), up=None if False else f.y, tint=vec(0.62, 0.55, 0.44) * self.r.uniform(0.75, 1.0), tones=1 + 0.16 * fold * fall - 0.12 * (k_ == 4), spread=0.05)
            self.rope([f.at(r * 0.915 * cos(e), high * 1.010 - 0.022 + 0.003 * sin(2 * e), r * 0.915 * sin(e)) for e in np.linspace(0, 2 * pi, 15)], 0.0042, 0, 4)

    def pan(self, f, r=0.15, high=0.045, long=0.34, metal="copper", within="tinned", rise=0.12, n=18, tint=None):
        """A pan with a long handle along X, that ends in an eye."""
        tint = {"copper": COPPER, "iron": DARK * 1.7}[metal] if tint is None else tint
        self.turned(metal, f, [(0, 0), (r * 0.80, 0), (r * 0.90, 0.006), (r * 0.985, high * 0.9), (r * 1.01, high)], n, 0.006, tint=tint, shine=1.0 if metal == "copper" else 0.5, spread=0.1)
        self.turned(within, f, [(r * 1.01, high), (r * 0.985, high), (r * 0.90, 0.010), (r * 0.78, 0.004), (0, 0.004)], n, 0.006, top=True, shine=0.6, spread=0.06)
        a, b = r * 0.94, r + long
        bar = [(a, high * 0.75, 0), (r * 1.15, high * 1.05, 0), (r + long * 0.5, high + rise * 0.6, 0), (b, high + rise, 0)]
        self.iron(world(f, bent(bar, 2)), [0.011] * 2 + [0.0085] * 3 + [0.008] + [0.010], 5, oval=1.5, side=f.z)
        q = f.at(b + 0.018, high + rise + 0.003, 0)
        self.iron([q + f.x * 0.018 * cos(e) + f.z * 0.018 * sin(e) for e in np.linspace(0, 2 * pi, 9)], 0.0045, 4, ends=False)
        for dx, dz in ((0.0, 0.012), (0.0, -0.012), (0.022, 0.0)):
            self.turned("iron", f.on(r * 0.955 + dx * 0, high * 0.55 + dx, dz, roll=-90), [(0.0055, 0), (0, 0.0045)], 5, tint=DARK * 2)
        return q

    def kettle(self, f, r=0.20, high=0.26, metal="copper", full="stew", bail=True, n=18, feet=False, tint=None, lean=0.0, black=False):
        """A deep one that hangs over the fire, or stands on three feet."""
        tint = {"copper": COPPER * 0.55, "iron": DARK * 1.3}[metal] if tint is None else tint
        y = 0.05 if feet else 0.0
        sooty = np.array([0.13, 0.13, 0.13, 0.13, 0.16, 0.26, 0.45, 0.8, 1.0]) if black else np.array([0.12, 0.12, 0.16, 0.30, 0.60, 0.85, 1.0, 1.0, 1.0])
        self.turned(metal, f, [(0, y), (r * 0.5, y + 0.008), (r * 0.82, y + high * 0.16), (r * 0.98, y + high * 0.42), (r * 0.97, y + high * 0.66), (r * 0.90, y + high * 0.88), (r * 0.94, y + high * 0.95), (r * 1.01, y + high * 0.985), (r * 1.0, y + high)], n, 0.007, tint=tint, tones=sooty, shine=0.9)
        self.turned("tinned" if metal == "copper" else "steel", f, [(r * 1.0, y + high), (r * 0.94, y + high * 0.985), (r * 0.87, y + high * 0.87), (r * 0.93, y + high * 0.70), (r * 0.90, y + high * 0.4), (0, y + high * 0.10)], n, 0.0, top=True, tones=[0.9, 0.8, 0.55, 0.45, 0.35, 0.3], tint=0.8)
        if full:
            self.turned(full, f.on(0, y + high * 0.72, 0), [(r * 0.94, 0), (r * 0.5, 0.004), (0, 0.006)], n, top=True)
        if feet:
            for a in round_about(3, 0.5):
                self.iron([f.at(r * 0.62 * cos(a), y + high * 0.10, r * 0.62 * sin(a)), f.at(r * 0.78 * cos(a), 0, r * 0.78 * sin(a))], [0.016, 0.011], 6)
        if bail:
            for s in (-1, 1):
                self.iron([f.at(s * r * 0.95, y + high * 0.93, 0.018), f.at(s * r * 1.07, y + high * 1.0, 0.012), f.at(s * r * 1.07, y + high * 1.0, -0.012), f.at(s * r * 0.95, y + high * 0.93, -0.018)], 0.006, 5)
            arc = [f.at(r * 1.06 * cos(e), y + high * 0.99 + r * 0.95 * sin(e) * (1 if not lean else cos(lean)), r * 0.95 * sin(e) * sin(lean)) for e in np.linspace(0, pi, 13)]
            self.iron(arc, 0.0068, 6)
        return f.at(0, y + high * 0.99 + r * 0.95, 0)

    def lid(self, f, r=0.14, metal="copper", tint=None):
        tint = COPPER * 0.8 if tint is None else tint
        self.turned(metal, f, [(r, 0), (r * 1.0, 0.008), (r * 0.9, 0.012), (0, 0.022)], 18, tint=tint, shine=0.9)
        self.iron(world(f, bent([(-0.035, 0.018, 0), (-0.03, 0.045, 0), (0.03, 0.045, 0), (0.035, 0.018, 0)], 2)), 0.005, 5)

    def ladle(self, p, long=0.38, r=0.04, kind="ladle", way=None, tint=DARK * 1.7):
        """It hangs by its eye from the place p, flat against what is behind it, which looks along `way`."""
        z = HOUSE.z if way is None else way
        x = np.cross(UP, z)
        f = HOUSE.on()
        f.o, f.x, f.y, f.z = p, x, UP, z
        self.iron([f.at(0.010 * cos(e), 0.010 * sin(e) - 0.008, 0.004) for e in np.linspace(0, 2 * pi, 9)], 0.0028, 4, ends=False, tint=tint)
        foot = -long
        self.iron([f.at(0, -0.018, 0.004), f.at(0.001, foot * 0.55, 0.004), f.at(0, foot + r * 0.6, 0.006)], [0.0045, 0.0038, 0.0058], 5, oval=1.5, side=x, tint=tint)
        if kind == "ladle":
            g = f.on(0, foot - r * 0.2, 0.018, pitch=90)
            self.turned("iron", g, [(0, -0.030), (r * 0.6, -0.022), (r * 0.94, -0.004), (r, 0.004)], 12, tint=tint, shine=0.5)
            self.turned("steel", g, [(r, 0.004), (r * 0.90, -0.002), (r * 0.55, -0.018), (0, -0.025)], 12, top=True, shine=0.5)
        elif kind == "skimmer":
            g = f.on(0, foot - r * 0.5, 0.008, pitch=90)
            self.turned("iron", g, [(r * 1.45, 0.004), (r * 1.35, 0.0), (0, -0.006)], 14, top=True, shine=0.8, tint=DARK * 1.5)
            self.turned("iron", g, [(0, -0.008), (r * 1.4, -0.002), (r * 1.45, 0.004)], 14, tint=tint)
            self.k.tint(self.k.clay, SOOT * 0.6, 0)
            for q, m in ((0.35, 5), (0.75, 9), (1.1, 13)):
                for a in round_about(m):
                    c = g.at(r * q * cos(a), 0.0045, r * q * sin(a))
                    self.k.clay.face([c + (g.x * cos(e) + g.z * sin(e)) * 0.0035 for e in np.linspace(0, 2 * pi, 6)[:-1]], g.y, [(0, 0)] * 5)
        elif kind == "fork":
            for s in (-1, 1):
                self.iron([f.at(0, foot + 0.05, 0.006), f.at(s * 0.016, foot + 0.02, 0.006), f.at(s * 0.016, foot - 0.07, 0.012)], [0.005, 0.0045, 0.002], 5, tint=tint)
        elif kind == "turner":
            self.skin("steel", f, lambda s, t: ((s - 0.5) * 0.075 * (0.75 + 0.35 * t), foot + 0.03 - 0.10 * t, 0.008 + 0.010 * t), (2, 3), (0.2, 0.8), (0.1, 0.9), both=0.003, shine=0.6)

    def knife(self, f, long=0.20, wide=0.032, cleaver=False):
        """It lies along X, with its edge to +Z."""
        if cleaver:
            long, wide = 0.20, 0.095
        blade = lambda s, t: (long * s, 0.006 + 0 * s, wide * (t - 0.4) if cleaver else wide * 0.66 * (-0.45 + t * np.where(s < 0.72, 1 - 0.06 * np.sin(pi * s), np.sqrt(np.clip(1 - ((s - 0.72) / 0.285) ** 2, 0, 1)) * 0.96)))
        # Its picture goes up, with the edge at the right.
        s, t = np.meshgrid(np.linspace(0, 1, 7), np.linspace(0, 1, 3))
        p = world(f, np.stack(np.broadcast_arrays(*blade(s, t)), -1))
        self.grid("blade", p, t, s, up=f.y, shine=0.5)
        self.grid("blade", p - f.y * 0.003, t, s, up=-f.y)
        self.tube("split", [f.at(-0.002, 0.008, -wide * 0.05), f.at(-0.055, 0.010, -wide * 0.06), f.at(-0.115, 0.009, 0.002)], [0.0095, 0.0115, 0.0105], 6, oval=1.3, side=f.z, tint=0.45)
        for x in (-0.025, -0.075):
            self.nail(f.on(0, 0, 0, pitch=-90), x, 0.002, 0.020, 0.004)

    def spoon(self, f, long=0.26, tint=0.7):
        """Of wood, along X."""
        self.tube("split", [f.at(0, 0.008, 0), f.at(long * 0.5, 0.012, 0.004), f.at(long, 0.010, 0)], [0.006, 0.0055, 0.008], 6, tint=tint)
        g = f.on(long + 0.025, 0.004, 0)
        self.turned("wood", g, [(0, 0), (0.016, 0.002), (0.026, 0.012), (0.021, 0.012), (0, 0.006)], 10, top=True, tint=tint, oval=0.75)

    # --------------------------------------------------------------------------------------------- wood and willow
    def tub(self, f, r=0.20, high=0.28, wide=1.12, water=None, hoops=(0.14, 0.80), tint=1.0, ears=False, n=18, level=0.72):
        """Staves in hoops. It is `wide` times as wide at the brim."""
        at = lambda t: r * (1 + (wide - 1) * t)
        self.turned("stave", f, [(0, 0.015), (at(0) * 0.9, 0.015), (at(0), 0.0), (at(0.35), high * 0.35), (at(0.7), high * 0.7), (at(1), high)], n, 0.0, tint=tint, by=[1, 1, 1, 0.65, 0.3, 0], spread=0.06)
        t_ = 0.020
        self.turned("stave", f, [(at(1), high), (at(1) - t_, high), (at(0.7) - t_, high * 0.7), (at(0.2) - t_, high * 0.2), (0, high * 0.14)], n, 0.0, tint=np.asarray(tint) * 0.7, by=[0, 0.02, 0.3, 0.8, 0.5], tones=[1.15, 1.1, 0.8, 0.5, 0.4])
        for h in hoops:
            self.turned("iron", f, [(at(h) + 0.006, high * h - 0.014), (at(h) + 0.006, high * h + 0.013), (at(h) + 0.001, high * h + 0.014)], n, tint=DARK * 1.8)
        if ears:
            for s in (-1, 1):
                x_ = (s * at(1) - 0.011 * s - 0.011, s * at(1) - 0.011 * s + 0.011)
                self.plank(f, x_, (high - 0.02, high + 0.10), (-0.045, 0.045), WORN * 0.62, "y", chip=0.010)
                for way in (-1, 1):
                    self.turned("clay", f.on(x_[1] if way > 0 else x_[0], high + 0.060, 0, roll=-90 * way), [(0.015, 0.0008), (0, 0.0008)], 9, top=True, tint=0.012)
        if water is not None:
            rr = at(level) - t_ - 0.001
            self.water(f.on(0, high * level, 0), rr, rr, water)

    def water(self, f, rx, rz, tint, square=False):
        """Still water: dark, with scum along the sides, and the windows and the white of the wall in it, broken by what has just been moved."""
        seed = int(self.r.integers(1 << 20))
        e, d = np.meshgrid(np.linspace(0, 2 * pi, 29), np.array([1.0, 0.95, 0.84, 0.68, 0.5, 0.3, 0.0]))
        w = np.maximum(np.abs(np.cos(e)), np.abs(np.sin(e))) if square else 1.0
        x, z = rx * d * np.cos(e) / w, rz * d * np.sin(e) / w
        p = world(f, np.stack([x, 0 * x, z], -1))
        q = np.stack([p[..., 0], 0 * x, p[..., 2]], -1).reshape(-1, 3)
        n1, n2 = (noise(q * v, seed % 97).reshape(x.shape) for v in (7.0, 19.0))
        out = (p - HOUSE.o) @ HOUSE.x - (f.o - HOUSE.o) @ HOUSE.x
        sky = np.clip(0.55 + 2.2 * out / max(rx, rz) * 0.35 + 0.40 * n1 + 0.12 * n2, 0, 1) ** 1.5 * (d < 0.9)
        scum = np.clip((d - 0.80) / 0.2, 0, 1) * np.clip(0.5 + 1.1 * n2, 0, 1)
        fat = np.clip(n2 * 2.4 - 1.1, 0, 1) * (d < 0.9)
        colour = np.asarray(tint)[None, None] * 0.7 + sky[..., None] * vec(0.060, 0.068, 0.072) + scum[..., None] * vec(0.13, 0.115, 0.085) + fat[..., None] * vec(0.045, 0.038, 0.022)
        self.grid("clay", p, 0 * x, 0 * x, up=UP, tint=1.0, tones=colour)

    def pail(self, f, r=0.13, high=0.24, water=None, down=True, tint=1.0):
        """A bucket with its iron handle."""
        self.tub(f, r, high, 1.2, water, (0.15, 0.78), tint, n=16)
        R = r * 1.2
        for s in (-1, 1):
            self.plank(f, (s * R - 0.010, s * R + 0.010), (high * 0.72, high + 0.045), (-0.025, 0.025), WORN * 0.7, "y", chip=0.004)
        e = 1.25 if down else 0.15
        q = [(R * 1.03 * cos(a), high + 0.02 + R * 1.05 * sin(a) * cos(e), R * 1.05 * sin(a) * sin(e)) for a in np.linspace(0, pi, 13)]
        self.iron(world(f, q), 0.005, 5)

    def cask(self, f, r=0.28, high=0.72, lid=True, tint=1.0, n=16):
        """It stands on its end."""
        belly = lambda t: r * (0.84 + 0.16 * sin(pi * t))
        ts = np.linspace(0, 1, 7)
        self.turned("stave", f, [(belly(t), high * t) for t in ts] + [(belly(1) - 0.018, high), (belly(1) - 0.022, high - 0.03)], n, tint=tint, tones=[0.8] + [1] * 6 + [1.1, 0.6], spread=0.06)
        for t in (0.05, 0.13, 0.30, 0.70, 0.86, 0.95):
            self.turned("split", f, [(belly(t) + 0.001, high * t - 0.014), (belly(t) + 0.011, high * t), (belly(t) + 0.001, high * t + 0.014)], n, tint=self.r.uniform(0.42, 0.62) * vec(1, 0.92, 0.84), by=[0.2, 0.5, 0.8])
        if lid:
            self.turned("wood", f, [(belly(1) - 0.022, high - 0.028), (0, high - 0.027)], n, top=True, tint=0.75)
        else:
            self.turned("stave", f, [(belly(t) - 0.022, high * t) for t in (0.97, 0.8, 0.6, 0.4)], n, tint=np.asarray(tint) * 0.62, tones=[0.9, 0.7, 0.45, 0.25])
        self.k.drum(f, r, (0, high))

    def basket(self, f, r=0.20, high=0.16, wide=1.2, handle=None, oval=1.0, tint=1.0, n=14, times=2):
        """Willow. `handle` is over the middle, or ears at both ends."""
        R = r * wide
        turn = self.r.uniform(0, 3)
        self.turned("wicker", f, [(r * 0.95, 0.0), (r, 0.012), (r * (1 + (wide - 1) * 0.6), high * 0.55), (R, high)], n, 0.012, times=times, by=[1, 0.95, 0.45, 0.0], oval=oval, tint=tint, turn=turn, spread=0.08)
        self.turned("wicker", f, [(R * 0.97, high), (r * (1 + (wide - 1) * 0.6) * 0.95, high * 0.55), (r * 0.93, high * 0.10), (0, high * 0.08)], n, 0.012, times=times, by=[0, 0.45, 0.95, 0.9], oval=oval, tint=np.asarray(tint) * 0.9, turn=turn, tones=[1.0, 0.85, 0.7, 0.7])
        ring = [f.at(R * 0.985 * cos(a), high + 0.006, R * 0.985 * sin(a) * oval) for a in np.linspace(0, 2 * pi, n + 1)]
        # The border goes round, and its plait along it.
        self.braid(ring, 0.014, 2 * pi * R, tint)
        if handle == "over":
            self.braid([f.at(R * 0.98 * cos(a), high + R * 1.02 * sin(a), 0) for a in np.linspace(0, pi, 13)], 0.010, 3 * R, tint)
        elif handle == "ears":
            for s in (-1, 1):
                self.braid([f.at(s * (R * 0.99 + 0.035 * sin(a)), high + 0.055 * sin(a), 0.065 * cos(a)) for a in np.linspace(0, pi, 8)], 0.008, 0.25, tint)

    def braid(self, points, r, long, tint=1.0):
        p = np.asarray(points, float)
        n = len(p)
        count = max(1, round(long / 0.30))
        way = np.gradient(p, axis=0)
        if np.allclose(p[0], p[-1]):
            way[0] = way[-1] = p[1] - p[-2]
        way /= np.linalg.norm(way, axis=1, keepdims=True)
        x = np.cross(way, UP + 0.02 * HOUSE.x)
        x /= np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-9)
        z = np.cross(way, x)
        a = np.linspace(0, 2 * pi, 5) + 0.6
        ring = p[:, None] + r * (np.cos(a)[:, None] * x[:, None] + np.sin(a)[:, None] * z[:, None])
        s = np.abs((np.linspace(0, count, n) + 1) % 2 - 1)
        self.grid("border", ring, np.broadcast_to(s[:, None], ring.shape[:2]), np.broadcast_to(a / (2 * pi), ring.shape[:2]), tint=tint)

    def sack(self, f, r=0.22, high=0.55, open_=False, full=None, tint=1.0, n=18, lean=0.05):
        """It has sunk into itself. Tied at its neck, or `open_` with its edge rolled down."""
        r_ = self.r
        seed, a = int(r_.integers(1 << 20)), np.linspace(0, 2 * pi, n + 1)
        if open_:
            # Its brim is rolled down, no two hands' breadths alike.
            n, a = 30, np.linspace(0, 2 * pi, 31)
            rows = [(0.0, 0.0), (0.96, 0.0), (1.10, 0.07), (1.13, 0.20), (1.03, 0.36), (1.06, 0.50), (0.97, 0.66), (0.93, 0.80), (0.95, 0.93), (1.00, 1.0), (1.07, 1.015), (1.13, 0.97), (1.12, 0.90), (1.03, 0.845), (0.92, 0.84)]
        else:
            rows = [(0.0, 0.0), (0.90, 0.0), (1.05, 0.10), (1.08, 0.32), (0.98, 0.58), (0.72, 0.78), (0.34, 0.90), (0.17, 0.935), (0.22, 0.97), (0.34, 1.03), (0.30, 1.05), (0.0, 0.99)]
        ring, turn = [], r_.uniform(0, 6)
        for s, h in rows:
            q = np.stack([np.cos(a) * 1.5, np.full_like(a, h * 2.2), np.sin(a) * 1.5], 1)
            lump = 1 + 0.10 * noise(q, seed) + (0.022 if open_ else 0.030) * np.cos(a * 7 + turn) * (h > 0.5)
            if not open_ and h > 0.75:
                lump = lump + 0.22 * np.cos(a * 6 + turn) * (h > 0.8)
            if open_:
                # It sags over its own foot, and hangs in folds from the brim.
                lump = lump + 0.030 * np.cos(a * 11 + turn + 3 * h) * np.clip(1 - abs(h - 0.55) / 0.45, 0, 1) + 0.045 * np.cos(a * 3 + 2 * turn) * np.clip(1 - abs(h - 0.25) / 0.3, 0, 1)
                h = h - (0.06 + 0.05 * np.cos(a * 2 + turn) + 0.025 * np.cos(a * 5 + 2 * turn)) * np.clip((h - 0.3) / 0.6, 0, 1)
            lump[-1] = lump[0]
            d = np.array([lean * sin(turn), 0, lean * cos(turn)]) * np.mean(h)
            ring.append(np.stack([r * s * lump * np.cos(a) + d[0], high * h + 0 * a + (0.006 if open_ else 0.01) * noise(np.where(np.arange(len(a))[:, None] == len(a) - 1, q[:1], q) + 5, seed) * (np.mean(h) > 0.05), r * s * lump * np.sin(a) * 0.86 + d[2]], 1))
        s = np.abs((a / (2 * pi) * 2 + 1) % 2 - 1)[None]
        t = np.linspace(1, 0, len(rows))[:, None]
        self.loft("sacking", f, ring, s, t, caps=False, tint=tint, spread=0.08)
        if open_ and full:
            # It is full up to the brim, and somebody has dug in it.
            edge, mid = np.array(ring[9]), vec(lean * sin(turn) * 0.9, 0, lean * cos(turn) * 0.9)
            mid[1] = edge[:, 1].mean()
            d = np.array([0.995, 0.93, 0.80, 0.55, 0.28, 0.0])[:, None]
            q = mid + (edge[None] - mid) * d[..., None]
            q[..., 1] -= high * np.array([0.020, 0.032, 0.042, 0.045, 0.040, 0.040])[:, None] + high * 0.055 * np.exp(-(((q[..., 0] - mid[0] - r * 0.3) / (r * 0.42)) ** 2) - ((q[..., 2] - mid[2]) / (r * 0.5)) ** 2) * (d < 0.9)
            rough_ = noise((q * 17).reshape(-1, 3), seed).reshape(q.shape[:2])
            rough_[:, -1] = rough_[:, 0]
            q[..., 1] += 0.007 * rough_ * (d < 0.9)
            self.grid(full, world(f, q), 0.5 + 0.45 * d * np.cos(a)[None], 0.5 + 0.45 * d * np.sin(a)[None], up=UP, tint=np.asarray(tint) * 1.15, tones=np.array([0.72, 0.85, 0.95, 1.0, 1.0, 1.0])[:, None] * (1 + 0.10 * rough_))
        if not open_:
            d = f.at(lean * sin(turn) * 0.93, high * 0.935, lean * cos(turn) * 0.93)
            for y in (-0.004, 0.008):
                self.rope([d + UP * y + r * 0.185 * (f.x * cos(e) + f.z * 0.86 * sin(e)) for e in np.linspace(0, 2 * pi, 9)], 0.005, 0, 4)
        self.k.drum(f, r * 0.95, (0, high * 0.9))

    def cloth(self, f, wide=0.42, front=0.45, back=0.30, kind="towel", folds=3.0, r=0.012, tint=1.0, n=(15, 13), flat=False, plain=False):
        """It hangs over a rail, which goes along the X of the frame, and falls in folds on both sides of it. If it is `flat`, its other half lies
        on the table behind the rail, in the creases that it got when somebody threw it there."""
        turn, skew = self.r.uniform(0, 6), self.r.uniform(-0.05, 0.05)
        whole = front + back + pi * r

        def at(s, t):
            d = t * whole
            over = (d - back) / r
            y = np.where(d < back, d - back, np.where(over < pi, r * np.sin(np.clip(over, 0, pi)), -(d - back - pi * r)))
            z = np.where(d < back, -r, np.where(over < pi, -r * np.cos(np.clip(over, 0, pi)), r))
            if flat:
                lies = np.clip((back + pi * r / 2 - d) / max(back, 1e-3), 0, 1)
                wave = np.sin(2 * pi * folds * 0.8 * s + turn + 5 * lies) * 0.5 + 0.5
                y = np.where(d < back + pi * r / 2, r + lies * (0.004 + 0.020 * wave * (1 - 0.5 * lies)), y)
                z = np.where(d < back, -(back - d) * (0.92 + 0.10 * np.sin(4 * s + turn)) - r * 0.2, np.where(over < pi, -r * np.cos(np.clip(over, pi / 2, pi)), z))
            fall = np.clip(-y / 0.25, 0, 1) * np.sign(z)
            fold = 0.5 + 0.32 * np.sin(2 * pi * folds * (s + 0.05 * np.sin(y * 7)) + turn) + 0.18 * np.sin(2 * pi * folds * 2.37 * s + 1.7 * turn + 6 * y)
            x = (s - 0.5) * wide * (1 - 0.10 * np.abs(fall)) + skew * y
            return x, y * (1 + 0.05 * np.sin(s * 5 + turn)), z + fall * (0.030 * fold * np.abs(fall) + 0.004)

        self.skin(kind, f, at, n, (0, 1), (0.16, 0.84) if plain else (0, 1), up=(0, 1, 0.3), tone=lambda s, t: 0.84 + 0.20 * np.sin(2 * pi * folds * s + turn), tint=tint)

    def hung(self, f, wide=0.42, long=0.8, kind="apron", folds=4, tint=1.0, top=0.25, deep=0.07):
        """A cloth or an apron on a peg at the head of the frame, which looks along Z. It hangs from one place, in folds that get wider as they
        fall, and one of its corners is lower than the other."""
        turn, lower = self.r.uniform(0, 6), self.r.uniform(-0.16, 0.16)

        def at(s, t):
            open_ = np.clip(t * 1.25, 0, 1) ** 0.75
            w = wide * (0.16 + 0.52 * open_)
            fold = 0.65 * np.sin(2 * pi * folds * (s - 0.5) + turn + 0.9 * t) + 0.40 * np.sin(2 * pi * folds * 0.43 * s + 2.3 * turn) * t
            side = 2 * s - 1
            y = 0.030 * np.exp(-((side / 0.35) ** 2)) * np.exp(-t * 9) - long * t * (1 + lower * side - 0.10 * side**2) - 0.10 * side**2 * (1 - t) * np.clip(t * 5, 0, 1)
            return (s - 0.5) * w + 0.012 * np.sin(5 * t + turn) + 0.010 * fold * open_, y, 0.012 + deep * (0.30 + 0.45 * np.sin(pi * s)) * (1 - 0.45 * t) + (0.012 + 0.030 * open_) * fold * np.sin(pi * np.clip(s, 0.04, 0.96)) ** 0.5

        self.skin(kind, f, at, (22, 9), (0, 1), (0, 1), up=(0, 0, 1), tone=lambda s, t: 0.82 + 0.20 * np.sin(2 * pi * folds * (s - 0.5) + turn + 0.9 * t) + 0.12 * np.sin(2 * pi * folds * 0.43 * s + 2.3 * turn) * t, tint=tint)

    def broom(self, a, b, long=0.42, tint=1.0):
        """Birch twigs on a stick, from the end of the stick to that of the twigs."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        way = unit(b - a)
        x = unit(np.cross(way, HOUSE.x + 0.3 * HOUSE.z))
        z = np.cross(way, x)
        m = b - way * long
        self.tube("split", bent([a, (a + m) / 2 + x * 0.006, m + way * 0.1], 3), 0.0135, 7, tint=0.55)
        r = self.r
        f = HOUSE.on()
        f.o, f.x, f.y, f.z = m, x, way, z
        self.turned("straw", f, [(0.016, 0.0), (0.036, 0.05), (0.040, 0.12), (0.060, 0.24), (0.072, long * 0.86), (0.0, long * 0.80)], 12, 0.10, by=[1, 0.85, 0.7, 0.4, 0, 0.1], tint=0.9 * tint)
        for _ in range(46):
            e, q = r.uniform(0, 2 * pi), r.uniform(0.3, 1)
            p0, p1 = f.at(0.05 * q * cos(e), long * 0.45, 0.05 * q * sin(e)), f.at(0.092 * q * cos(e + 0.2), long * r.uniform(0.86, 1.06), 0.092 * q * sin(e + 0.2))
            self.k.pole(p0, p1, 0.0021, vec(0.16, 0.10, 0.05) * r.uniform(0.6, 1.8), self.k.clay, 3, 0.6, ends=False)
        for y in (0.045, 0.075, 0.11):
            self.rope([f.at((0.040 + 0.02 * y) * cos(e), y, (0.040 + 0.02 * y) * sin(e)) for e in np.linspace(0, 2 * pi, 9)], 0.004, 0, 4)

    def log(self, a, b, r=0.05, bark="bark", n=9, tint=1.0, burnt=0.0):
        """Round wood with its ends sawn."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        x = unit(np.cross(b - a, UP + 0.01 * HOUSE.x))
        mid = (a + b) / 2 + x * self.r.uniform(-0.02, 0.02) + UP * self.r.uniform(-0.006, 0.01)
        p = bent([a, mid, b], 2)
        self.tube(bark, p, r * np.array([1.0, 0.95, 1.03, 0.97, 0.92])[:len(p)], n, ends=False, tint=np.asarray(tint) * (1 - 0.8 * burnt), spread=0.12)
        for e, way, s in ((a, a - b, 1.0), (b, b - a, 0.92)):
            f = HOUSE.on()
            way = unit(way)
            f.o, f.y = e, way
            f.x = unit(np.cross(way, UP + 0.02 * HOUSE.x))
            f.z = np.cross(f.x, f.y)
            self.turned("endgrain", f, [(r * s, 0), (0, 0.001)], n, top=True, tint=(1 - 0.9 * burnt) * self.r.uniform(0.65, 1.05), turn=0.0)

    def billet(self, a, b, r=0.055, tint=1.0):
        """A piece that was split off: two flat sides and one with bark."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        way = unit(b - a)
        x = unit(np.cross(way, UP + 0.01 * HOUSE.x))
        z = np.cross(way, x)
        turn, open_ = self.r.uniform(0, 2 * pi), self.r.uniform(1.3, 2.1)
        arc = [turn + open_ * (e - 0.5) for e in np.linspace(0, 1, 4)]
        tip = -vec(cos(turn), sin(turn)) * r * 0.35
        ring = [tip, *(tip + vec(cos(e), sin(e)) * r * 1.2 for e in arc)]
        ends = [[e + x * q[0] * s + z * q[1] * s for q in ring] for e, s in ((a, 1.0), (b, self.r.uniform(0.85, 1.0)))]
        tone = self.r.uniform(0.7, 1.1) * tint
        mid = (a + b) / 2
        for j, k in ((0, 1), (4, 0)):
            q = [ends[0][j], ends[1][j], ends[1][k], ends[0][k]]
            self.put("split", q, [(0, 1, 2, 3)], self.spot("split", np.array([0, 1, 1, 0]), np.array([0, 0, 1, 1]) * 0.45 + self.r.uniform(0, 0.5)), tone, up=(q[0] + q[1] + q[2] + q[3]) / 4 - mid)
        q = np.array([ends[0][1:], ends[1][1:]])
        self.grid("bark", q, np.broadcast_to(np.linspace(0, 0.5, 4), (2, 4)), np.broadcast_to(np.array([0.0, 1.0])[:, None], (2, 4)), up=q.reshape(-1, 3).mean(0) - mid, tint=tone)
        for e, w in ((0, -way), (1, way)):
            u = np.array([0.5 + 0.45 * vec(q[0], q[1]) / (r * 1.3) for q in ring])
            self.put("split", ends[e], [(0, 1, 2), (0, 2, 3), (0, 3, 4)], self.spot("endgrain", u[:, 0] * 0.5 + 0.4, u[:, 1] * 0.5 + 0.3), tone * 1.02, up=w)

    # --------------------------------------------------------------------------------------------- what one eats
    def draped(self, f, rows, kind="apron", tint=1.0, fine=(12, 17), both=True, turn=False, pane=None):
        """A cloth that `drape.py` has let fall, in a frame."""
        rows = np.asarray(rows, float)
        # Folds narrower than the net would only be a flicker in it.
        much = rows.shape[1] / fine[1] * 0.6
        e = np.arange(-4, 5)
        weight = np.exp(-((e / max(much, 0.3)) ** 2))
        wide = np.concatenate([2 * rows[:, :1] - rows[:, 4:0:-1], rows, 2 * rows[:, -1:] - rows[:, -2:-6:-1]], 1)
        rows = sum(w * wide[:, 4 + k : 4 + k + rows.shape[1]] for k, w in zip(e, weight / weight.sum()))
        p = drape.finer(rows, *fine)
        n = np.cross(np.gradient(p, axis=1), np.gradient(p, axis=0))
        top = int(np.argmax(p[..., 1].mean(1)))
        # Over a line it looks up where it bends, and else out of the wall.
        way = n[top, :, 1].sum() if 0 < top < len(p) - 1 else n[..., 2].sum()
        if way < 0:
            p, n = p[:, ::-1], -n[:, ::-1]
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
        s, t = np.linspace(0, 1, p.shape[1])[None], np.linspace(0, 1, p.shape[0])[:, None]
        if turn:
            s, t = t, s
        deep = p[..., 2] - p[..., 2].mean(1, keepdims=True)
        tone = 0.95 + np.clip(deep / max(np.abs(deep).max(), 1e-6), -1, 1) * 0.16
        # Before a window the light goes through thin linen: the side towards it, `pane` in the world, gives less back, and the other glows.
        through = np.zeros(tone.shape) if pane is None else np.clip((n[..., :1] * f.x + n[..., 1:2] * f.y + n[..., 2:] * f.z) @ np.asarray(pane, float) * 2, -1, 1)
        self.grid(kind, world(f, p + n * 0.0016), s, t, up="so", tint=tint, tones=tone * (1.05 - 0.50 * through))
        if both:
            self.grid(kind, world(f, (p - n * 0.0016)[:, ::-1]), s, t, up="so", tint=np.asarray(tint) * 0.9, tones=(tone * (1.05 + 0.50 * through))[:, ::-1])

    def fish(self, f, long=0.30, kind="fish", bend=0.02, tint=1.0, fat=1.0, n=8):
        """It lies on its right side along X, head first, with its belly to +Z. `f` is under it."""
        ts = np.array([0, 0.03, 0.09, 0.18, 0.30, 0.38, 0.45, 0.53, 0.60, 0.67, 0.74, 0.85, 0.90, 0.95, 1.02, 1.06])
        tall = np.array([0.012, 0.036, 0.064, 0.088, 0.102, 0.103, 0.100, 0.093, 0.082, 0.069, 0.054, 0.028, 0.026, 0.045, 0.082, 0.100]) * fat
        # How far the fins stand out along the back and the belly, and how thin the tail is.
        over = np.array([0, 0, 0, 0, 0.006, 0.024, 0.027, 0.018, 0.006, 0, 0, 0, 0, 0, 0, 0]) * fat
        under = np.array([0, 0, 0, 0, 0, 0.002, 0.006, 0.002, 0.006, 0.014, 0.012, 0.003, 0, 0, 0, 0]) * fat
        thin = np.interp(ts, [0.74, 0.90, 0.95, 1.06], [0.42, 0.30, 0.05, 0.02])
        a = np.linspace(0, 2 * pi, n + 1)
        rows, ss, tt = [], [], []
        for t, h, o_, u_, th in zip(ts, tall, over, under, thin):
            y, z = th * h * np.sin(a), -h * np.cos(a)
            z = z - o_ * (np.cos(a) > 0.99) + u_ * (np.cos(a) < -0.99)
            x = t - (0.085 * (1 - np.abs(np.cos(a))) * (t - 0.95) / 0.11 if t > 0.95 else 0)
            rows.append(np.stack([x + 0 * a, y + 0.42 * tall.max() * (0.82 if t < 0.9 else 0.70), z + bend * 4 * (t - 0.4) ** 2], 1) * long)
            ss.append(np.full_like(a, t if t < 0.86 else np.interp(t, [0.86, 1.06], [0.905, 0.985])))
            tt.append(0.5 - 0.5 * np.cos(a))
        self.loft(kind, f, rows, np.array(ss), np.array(tt), caps=False, tint=tint, spread=0.07, shine=0.6)
        if kind == "fish":
            # The fin behind its gill lies along the side.
            top_ = lambda t, z: 0.42 * (np.interp(t, ts, tall) * np.sqrt(max(0.0, 1 - (z / np.interp(t, ts, tall)) ** 2)) + 0.82 * tall.max()) + 0.006
            p = [(0.255, 0.030), (0.300, 0.012), (0.385, 0.036), (0.370, 0.060), (0.300, 0.056)]
            self.put(kind, [f.at(t * long, top_(t, z * fat) * long, (z * fat + bend * 4 * (t - 0.4) ** 2) * long) for t, z in p], [(0, 1, 2), (0, 2, 3), (0, 3, 4)], self.spot(kind, np.array([0.91, 0.92, 0.98, 0.98, 0.93]), np.array([0.4, 0.2, 0.3, 0.6, 0.7])), np.asarray(tint) * 0.9, up=f.y)

    def loaf(self, f, r=0.13, high=0.085, tint=1.0, long=1.0, n=14):
        self.turned("loaf", f, [(r * 0.80, 0.0), (r * 0.97, high * 0.18), (r, high * 0.38), (r * 0.90, high * 0.66), (r * 0.66, high * 0.87), (r * 0.35, high * 0.97), (0, high)], n, 0.045, top=True, over=True, tint=tint, oval=1 / long, tones=[0.55, 0.8, 1, 1, 1, 1, 1], spread=0.16)

    def half_loaf(self, f, r=0.13, high=0.085, tint=1.0):
        """Cut through: the crumb looks along Z."""
        rings = np.array([(r * 0.80, 0.0), (r * 0.97, high * 0.18), (r, high * 0.38), (r * 0.90, high * 0.66), (r * 0.66, high * 0.87), (r * 0.35, high * 0.97), (0, high)])
        a = np.linspace(pi, 2 * pi, 10)
        p = np.stack([rings[:, :1] * np.cos(a), rings[:, 1:] + 0 * a, rings[:, :1] * np.sin(a)], -1)
        self.grid("loaf", world(f, p), 0.5 + 0.49 * p[..., 0] / r, 0.5 + 0.49 * p[..., 2] / r, up=UP, tint=tint)
        edge = [(-x, y) for x, y in rings] + [(x, y) for x, y in rings[::-1][1:]]
        self.put("crumb", [f.at(x, y, 0.0) for x, y in edge], [(0, k, k + 1) for k in range(1, len(edge) - 1)], self.spot("crumb", np.array([0.5 + 0.48 * x / r for x, _ in edge]), np.array([0.98 - 0.96 * y / high for _, y in edge])), up=f.z)

    def slice(self, f, r=0.10, thick=0.014, tint=1.0):
        """A slice of bread that lies flat."""
        rings = [(-r * 0.8, 0), (-r, -0.03), (-r * 0.9, -0.06), (-r * 0.4, -0.082), (r * 0.4, -0.082), (r * 0.9, -0.06), (r, -0.03), (r * 0.8, 0)]
        uv = self.spot("crumb", np.array([0.5 + 0.48 * x / r for x, _ in rings]), np.array([0.98 + 0.96 * z / 0.085 for _, z in rings]))
        for y, way in ((thick, f.y), (0.0, -f.y)):
            self.put("crumb", [f.at(x, y, z) for x, z in rings], [(0, k, k + 1) for k in range(1, 7)], uv, tint, up=way)
        p = np.array([[f.at(x, y, z) for x, z in rings + rings[:1]] for y in (0.0, thick)])
        self.grid("crumb", p, np.broadcast_to(np.linspace(0.02, 0.9, 9), (2, 9)), np.array([[0.0], [0.03]]), tint=tint)

    def ham(self, p, long=0.46, r=0.115, tint=1.0, cut=False, turn=0.0):
        """It hangs by its hock from the place p."""
        f = HOUSE.on(turn=turn)
        f.o = np.asarray(p, float) - UP * (long + 0.05)
        ts = [(1.0, 0.24, 0.0), (0.93, 0.27, 0.0), (0.84, 0.25, 0.01), (0.74, 0.34, 0.03), (0.62, 0.60, 0.07), (0.48, 0.88, 0.10), (0.32, 1.02, 0.08), (0.16, 0.94, 0.03), (0.06, 0.66, 0.0), (0.0, 0.25, 0.0)]
        a = np.linspace(0, 2 * pi, 15)
        seed = int(self.r.integers(1 << 20))
        rows = []
        for h, s, off in ts:
            lump = 1 + 0.15 * noise(np.stack([np.cos(a) * 1.7, np.full_like(a, h * 6), np.sin(a) * 1.7], 1), seed) + 0.03 * np.sin(5 * a + 9 * h)
            lump[-1] = lump[0]
            rows.append(np.stack([r * s * lump * np.cos(a) + off * r * 2, np.full_like(a, h * long), r * s * (0.42 + 0.06 * np.cos(a)) * lump * np.sin(a)], 1))
        self.loft("ham", f, rows, tint=tint, spread=0.1)
        self.turned("garlic", f.on(0.0, long * 0.985, 0), [(r * 0.13, -0.01), (r * 0.11, 0.022), (r * 0.17, 0.042), (r * 0.10, 0.056), (0, 0.058)], 7, tint=vec(0.62, 0.52, 0.38))
        self.rope([f.at(-r * 0.27, long * 0.90, 0), f.at(-0.01, long * 0.95, r * 0.19), f.at(r * 0.27, long * 0.90, 0), f.at(0, long * 0.95, -r * 0.19), f.at(-r * 0.27, long * 0.90, 0)], 0.004, 2, 4)
        self.rope([f.at(-r * 0.2, long * 0.92, 0), p], 0.004, 0, 4)

    def flitch(self, p, wide=0.34, long=0.62, turn=0.0, tint=1.0):
        """A side of bacon on its hook. Its rind is behind."""
        f = HOUSE.on(turn=turn)
        f.o = np.asarray(p, float)
        t = np.linspace(0, 1, 13)
        w = wide * np.array([0.34, 0.62, 0.80, 0.90, 0.95, 0.93, 0.96, 1.0, 1.03, 1.05, 1.0, 0.90, 0.66])
        mid, bow = 0.030 * np.sin(4 * t), 0.045 * np.sin(2.4 * t)
        s = np.linspace(0, 1, 11)
        x = (s[None] - 0.5) * w[:, None] + mid[:, None]
        y = -0.045 - long * t[:, None] - 0.030 * np.sin(5 * s + 1)[None] * (t[:, None] ** 3) + 0 * x
        seed = int(self.r.integers(1 << 20))
        x = x + 0.012 * noise(np.stack([2 * s[None] + 0 * x, 5 * t[:, None] + 0 * x, 0 * x], -1).reshape(-1, 3), seed).reshape(x.shape)
        # Its edges have curled forward as it dried, and over the ribs it goes up and down.
        front = bow[:, None] + 0.022 + 0.055 * (np.abs(2 * s - 1) ** 2.2)[None] * (0.5 + 0.5 * t[:, None]) + 0.0045 * np.sin(38 * t)[:, None] * np.sin(pi * s)[None] + 0 * x
        p_ = np.stack([x, y, front], -1)
        self.grid("bacon", world(f, p_), s[None], t[:, None], up=f.z, tint=tint)
        # The rind goes round the edges, and is the whole of the other side.
        far = p_[:, ::-1] * vec(1, 1, 0) + np.stack([0 * x, 0 * y, front[:, ::-1] - 0.044], -1)
        skin = np.concatenate([p_[:, -1:], far, p_[:, :1]], 1)
        blot = noise(np.stack([skin[..., 0] * 11, skin[..., 1] * 8, 0 * skin[..., 0]], -1).reshape(-1, 3), seed + 1).reshape(skin.shape[:2])
        self.grid("raw", world(f, skin), 0.10 + 0.8 * t[:, None], 0.04 + 0.30 * np.linspace(0, 1, 13)[None], tint=np.asarray(tint) * vec(0.30, 0.245, 0.165), tones=(0.86 + 0.55 * blot)[..., None] * (1 - np.clip(0.9 * blot, 0, 0.5)[..., None] * vec(0.0, 0.10, 0.25)))
        for row, way in ((0, 1), (-1, -1)):
            edge = np.stack([p_[row], skin[row][1:-1][::-1]])
            self.grid("bacon", world(f, edge), s[None], np.array([[0.02], [0.06]]), tint=np.asarray(tint) * 0.6, up=UP * way)
        self.iron([f.at(mid[0], -0.085, 0.040), f.at(mid[0], -0.075, -0.004 + bow[0]), f.at(0, -0.04, 0.02), f.at(0, 0, 0)], 0.004, 4, 2)

    def sausages(self, a, b, drop=0.28, count=7, r=0.0135, tint=1.0):
        """A string of them over two hooks."""
        t = np.linspace(0, 1, 60)
        a, b = np.asarray(a, float), np.asarray(b, float)
        line = a + (b - a) * t[:, None] - UP * drop * np.sin(pi * t)[:, None] ** 0.8
        run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
        at = lambda d: np.array([np.interp(d, run, line[:, k]) for k in range(3)])
        for j in range(count):
            lo, hi = run[-1] * j / count, run[-1] * (j + 1) / count
            q = [at(lo + (hi - lo) * e) for e in np.linspace(0.03, 0.97, 7)]
            side = unit(np.cross(q[-1] - q[0], UP + 0.1 * HOUSE.x)) * self.r.uniform(-0.012, 0.012)
            q = [p + side * sin(pi * e / 6) - UP * 0.006 * sin(pi * e / 6) for e, p in enumerate(q)]
            self.tube("sausage", q, np.array([0.42, 0.90, 1, 1.02, 1, 0.90, 0.42]) * r, 7, tint=tint, spread=0.16, shine=0.25)

    def bulb(self, f, r=0.035, kind="onion", tall=1.0, tint=1.0, n=9, neck=True):
        """An onion, a turnip, an apple or garlic. It stands on `f`."""
        h = r * 1.8 * tall
        if kind == "apple":
            rings = [(0, h * 0.08), (r * 0.35, 0), (r * 0.85, h * 0.25), (r, h * 0.55), (r * 0.80, h * 0.90), (r * 0.35, h * 0.98), (0, h * 0.86)]
        else:
            rings = [(r * 0.45, 0), (r * 0.99, h * 0.38), (r * 0.82, h * 0.76), (r * 0.15, h * 0.99), (0, h * (1.16 if neck else 1.1))]
        if n > 8 and kind == "onion":
            rings = [(r * 0.40, 0), (r * 0.80, h * 0.12), (r * 1.0, h * 0.36), (r * 0.98, h * 0.55), (r * 0.72, h * 0.77), (r * 0.30, h * 0.92), (r * 0.13, h * 1.04), (r * 0.16, h * 1.28), (0, h * 1.26)]
        self.turned(kind, f, rings, n, 0.02, tint=tint, spread=0.16, shine=0.25)

    def heap_of(self, f, kind, count, wide, r=0.035, high=0.0, tall=1.0, tint=1.0, oval=1.0, n=7):
        """Round things that lie as they fell, in layers."""
        g, done = self.r, []
        for _ in range(count):
            best = None
            for _ in range(40):
                a, d = g.uniform(0, 2 * pi), (wide - r * 0.8) * g.random() ** 0.5
                x, z, rr = d * cos(a), d * sin(a) * oval, r * g.uniform(0.80, 1.18)
                y = max([1.3 * r * (d / wide) ** 2, *(q[1] + np.sqrt((rr + q[3]) ** 2 * 0.86 - e * e) for q in done for e in [np.hypot(x - q[0], z - q[2])] if e < (rr + q[3]) * 0.92)])
                if best is None or y + 0.30 * d < best[0]:
                    best = (y + 0.30 * d, x, y, z, rr)
            if best[2] < high + 1e-9:
                done.append(best[1:])
        under = max(high * 0.28, r * 0.42)
        self.turned(kind, f, [(wide * 0.50, 0.0), (wide * 0.92, under * 0.55), (wide * 0.72, under), (0, under * 1.25)], 11, 0.05, top=True, oval=oval, tint=np.asarray(tint) * 0.30, tones=[0.3, 0.3, 0.7, 0.8])
        for x, y, z, rr in done:
            if any(q[1] > y + 0.6 * rr and np.hypot(q[0] - x, q[2] - z) < 0.45 * rr for q in done):
                continue  # It lies under another, and nobody sees it.
            self.bulb(f.on(x, y + rr * 0.85, z, turn=g.uniform(0, 360), pitch=g.uniform(-70, 70), roll=g.uniform(-70, 70)).on(0, -rr * 0.85, 0), rr, kind, tall, tint, n)

    def carrot(self, f, long=0.17, r=0.016, tint=1.0, green=False, kind="carrot"):
        """It lies along X."""
        b = self.r.uniform(-0.01, 0.01)
        p = [f.at(long * t, r * (1 - 0.6 * t) * 0.95, b * sin(3 * t)) for t in (0, 0.08, 0.3, 0.6, 0.85, 1)]
        self.tube(kind, p, np.array([0.6, 1, 0.92, 0.66, 0.36, 0.12]) * r, 7, tint=tint, spread=0.12)
        if green:
            for _ in range(3):
                q = [f.at(0, r, 0), f.at(-0.04, r * self.r.uniform(1.0, 2.2), self.r.uniform(-0.015, 0.015)), f.at(-0.09, r * 0.4, self.r.uniform(-0.04, 0.04))]
                self.tube("leek", bent(q, 2), [0.0028, 0.0024, 0.002, 0.0016, 0.001], 4, tint=0.6)

    def leek(self, f, long=0.42, r=0.016, tint=1.0):
        """Along X, its white end first."""
        g = self.r
        q = [f.at(long * t, r * 0.95 + 0.004 * t, 0.012 * sin(3 * t + g.uniform(0, 1))) for t in (0, 0.05, 0.25, 0.45)]
        p = np.asarray(q)
        self.grid_tube_leek(p, r, tint)
        for j in range(5):
            a = g.uniform(-0.05, 0.05)
            fn = lambda s, t, a=a, j=j: (long * (0.42 + (0.58 - 0.06 * j) * t), r * (0.5 + 0.3 * j) * (1 - 0.6 * t) + 0.004 + 0.012 * np.sin(pi * t), (s - 0.5) * r * (1.8 - 1.5 * t**2) + a * t)
            self.skin("leek", f, fn, (2, 5), (0.1 * j, 0.1 * j + 0.3), (0.55, 0.02), up=(0, 1, 0), both=0.002, tint=tint)
        for _ in range(7):
            e = g.uniform(-1, 1, 2)
            self.k.pole(f.at(0, r * 0.9, 0), f.at(-0.022, r * (0.9 + e[0] * 0.7), e[1] * 0.014), 0.0007, vec(0.45, 0.36, 0.22), self.k.clay, 3, ends=False)

    def grid_tube_leek(self, p, r, tint):
        way = unit(p[-1] - p[0])
        x = unit(np.cross(way, UP))
        a = np.linspace(0, 2 * pi, 12)
        ring = np.array([q + r * s * (np.cos(a)[:, None] * x + np.sin(a)[:, None] * UP) for q, s in zip(p, (0.7, 1.1, 0.95, 0.95))])
        self.grid("leek", ring, np.broadcast_to(a / (2 * pi), ring.shape[:2]), np.broadcast_to(np.array([0.98, 0.94, 0.75, 0.5])[:, None], ring.shape[:2]), tint=tint)

    def cabbage(self, f, r=0.095, leaves=6, tint=1.0):
        """Leaves over leaves. The outermost stand off and curl."""
        g = self.r
        self.turned("cabbage", f, [(0, 0.0), (r * 0.5, r * 0.08), (r * 0.9, r * 0.5), (r * 1.0, r * 0.95), (r * 0.88, r * 1.46), (r * 0.52, r * 1.78), (0, r * 1.90)], 14, 0.03, top=True, tint=np.asarray(tint) * vec(1.22, 1.22, 1.12), tones=[0.4, 0.5, 0.75, 0.9, 1.05, 1.22, 1.30])
        for j in range(leaves):
            e = 360 * j / leaves + g.uniform(-15, 15)
            h = f.on(0, 0.004, 0, turn=e)
            open_ = g.uniform(0.0, 0.30) * (1 if j % 2 else 0.2)

            def fn(s, t, open_=open_):
                u = (s - 0.5) * 2
                b = -0.5 + 1.72 * t * (1 - 0.35 * open_)
                rr = r * (1.045 + 0.045 * (j % 3) * (1 - t**2) + 0.55 * open_ * t**2 * (1 - t) * 2)
                w = u * 0.95 * np.sin(np.clip(0.25 + 2.5 * t, 0, pi) * 0.9 + 0.1) ** 0.7 * np.clip((1.04 - t) * 3.2, 0.10, 1) ** 0.6
                wave = 0.06 * r * np.sin(9 * s + 5 * t) * (np.abs(u) ** 2 + t**3)
                return (rr + wave) * np.sin(w) * np.cos(b * 0.75), r * 0.88 + (rr + wave) * np.sin(b * 0.95) * 0.98, (rr + wave) * np.cos(w) * np.cos(b)

            self.skin("cabbage", h, fn, (6, 5), (0, 1), (1, 0), up=(0, 0.4, 1), tint=np.asarray(tint) * g.uniform(0.75, 1.05), both=0.0025)

    def herbs(self, p, long=0.34, kind="herb", count=88, wide=0.085, tint=1.0):
        """A bunch that hangs with its heads down, tied at the stalks."""
        g = self.r
        p = np.asarray(p, float)
        self.rope([p, p - UP * 0.07], 0.0025, 0, 4)
        q = p - UP * 0.06
        for _ in range(11):
            e, d = g.uniform(0, 2 * pi), g.uniform(0.1, 0.9)
            out = (HOUSE.x * cos(e) + HOUSE.z * sin(e))
            self.k.pole(q + out * 0.008, q - UP * long * g.uniform(0.6, 0.95) + out * wide * d, 0.0016, vec(0.17, 0.13, 0.06) * g.uniform(0.6, 1.3), self.k.clay, 3, ends=False)
        pts, faces, uv, tones = [], [], [], []
        for _ in range(count):
            e, t = g.uniform(0, 2 * pi), 0.30 + 0.70 * g.random() ** 0.7
            out = HOUSE.x * cos(e) + HOUSE.z * sin(e)
            c = q - UP * long * t + out * wide * g.random() ** 0.7 * (0.18 + 0.62 * t)
            way = unit(-UP * g.uniform(0.3, 1.0) + out * g.uniform(-0.2, 0.9) + HOUSE.x * g.uniform(-0.4, 0.4))
            side = unit(np.cross(way, out + HOUSE.z * g.uniform(-0.8, 0.8) + 0.01 * UP))
            l, w = g.uniform(0.028, 0.060), g.uniform(0.008, 0.016)
            k = len(pts)
            pts += [c, c + way * l * 0.5 + side * w, c + way * l, c + way * l * 0.5 - side * w]
            faces.append((k, k + 1, k + 2, k + 3))
            a, b = g.uniform(0, 0.7, 2)
            uv += [(a, b), (a + 0.28, b), (a + 0.28, b + 0.28), (a, b + 0.28)]
            tones += [g.uniform(0.55, 1.35)] * 4
        uv, pts = np.array(uv), np.array(pts)
        for s in (1, -1):
            f_ = np.array(faces) if s > 0 else np.array(faces)[:, ::-1]
            m, colour = self.brush(kind, tint)
            a, b, c = (pts[f_[:, k]] for k in range(3))
            n = np.cross(b - a, c - a)
            n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
            first = len(m.p)
            for quad, way in zip(f_, n):
                i = len(m.p)
                for k in quad:
                    m.p.append(pts[k] + way * 0.0004)
                    m.n.append(way)
                    m.uv.append(self.spot(kind, *uv[k]))
                    m.c.append(colour * tones[k])
                m.i += [(i, i + 1, i + 2), (i, i + 2, i + 3)]
            m.w += [self.k.piece] * (len(m.p) - first)

    def strung(self, p, long=0.55, kind="onion", count=18, r=0.032, tint=1.0):
        """Onions or garlic, plaited by their stalks."""
        g, p = self.r, np.asarray(p, float)
        self.rope([p, p - UP * 0.08], 0.003, 0, 4)
        for s in (-1, 0, 1):
            self.tube("straw", [p - UP * (0.05 + (long - 0.02) * t) + HOUSE.x * (0.012 * s + 0.010 * sin(9 * t + 2 * s)) + HOUSE.z * 0.010 * cos(9 * t + 2 * s) for t in np.linspace(0, 1, 7)], 0.011, 5, tint=1.35)
        for j in range(count):
            t, e = 0.10 + 0.90 * j / count, j * 2.4 + g.uniform(-0.4, 0.4)
            f = HOUSE.on(turn=np.degrees(e))
            f.o = p - UP * (0.07 + long * t)
            h = f.on(r * 0.80, -r * 0.6, 0, roll=-130 + g.uniform(-16, 16))
            self.bulb(h.on(0, -r, 0), r * g.uniform(0.85, 1.15), kind, 1.0, tint, 6 if kind == "onion" else 5)

    def dried(self, p, long=0.42, turn=0.0, tint=1.0):
        """Cod without its head, split from the neck to the vent so that it is a kite, salted and hung by its tail until it was hard."""
        f = HOUSE.on(turn=turn)
        f.o = np.asarray(p, float)
        g = self.r
        cup, twist, seed = g.uniform(0.15, 0.38) * (1 if g.random() < 0.5 else -1), g.uniform(-0.25, 0.25), int(g.integers(1 << 20))
        t = np.array([0, 0.05, 0.11, 0.20, 0.32, 0.46, 0.60, 0.74, 0.86, 0.95, 1.0])
        half = np.array([0.050, 0.030, 0.014, 0.020, 0.034, 0.062, 0.080, 0.088, 0.086, 0.074, 0.046]) * long / 0.52
        e = np.linspace(-1, 1, 11)
        fine = np.linspace(0, 1, 17)
        t, half = fine, np.interp(fine, t, half)
        rows = []
        for tt, h in zip(t, half):
            lump = noise(np.stack([e * 1.6, np.full_like(e, tt * 5), 0 * e], 1), seed)
            x = h * e * (1 + 0.14 * lump * np.abs(e))
            z = h * cup * e**2 * (0.3 + tt) * 0.8 + 0.014 * lump * tt + 0.05 * tt * (1 - tt) * np.sign(cup)
            w = twist * tt
            y = -0.02 - long * tt + 0.05 * long * np.abs(e) ** 2 * (tt - 0.5) * 2 + (0.03 * np.abs(e) if tt == 0 else 0) + 0.012 * lump * tt
            rows.append(np.stack([x * cos(w) - z * sin(w), y, x * sin(w) + z * cos(w)], 1))
        q = world(f, np.array(rows))
        s, tt = np.meshgrid((e + 1) / 2, t)
        for w, tone in ((1, 1.0), (-1, 0.72)):
            self.grid("stock", q + f.z * 0.002 * w, tt, s, up=f.z * w, tint=np.asarray(tint) * tone, spread=0.12)

    def fowl(self, f, long=0.26, tint=1.0, kind="fowl", legs=True):
        """Plucked and drawn. It lies on its back along X, with its breast up."""
        ts = [(0.0, 0.10, 0.45), (0.08, 0.52, 0.50), (0.25, 0.92, 0.55), (0.45, 1.0, 0.60), (0.65, 0.92, 0.60), (0.82, 0.62, 0.55), (0.95, 0.30, 0.50), (1.0, 0.1, 0.48)]
        r = long * 0.30
        dead = kind == "raw"
        if dead:
            # It has sunk together: flat in the back, with the breastbone standing up like a keel.
            ts = [(t, s, 0.34) for t, s, _ in ts]
        a = np.linspace(0, 2 * pi, 13)
        rows = []
        for t, s, h in ts:
            y = r * s * np.sin(a) * 0.95
            y = y * (0.66 if dead else 1) + (0.24 if dead else 0.10) * r * s * np.exp(-((a - pi / 2) * (4 if dead else 3)) ** 2)
            rows.append(np.stack([np.full_like(a, t * long), np.maximum(y + r * h * 1.55, 0.003), r * s * np.cos(a) * (1.08 if dead else 1)], 1))
        self.loft(kind, f, rows, tint=tint, spread=0.05, shine=0.25)
        if legs:
            for s in (-1, 1):
                if dead:
                    # The legs fell to one side as it was put down, and lie on the board.
                    way, far = 0.55 + 0.25 * s, 0.02 * (s + 1)
                    knee, heel = f.at(long * (0.80 + far), 0.030, r * (0.25 + 1.05 * way)), f.at(long * (1.06 + far), 0.017, r * (0.10 + 0.95 * way))
                    self.tube(kind, bent([f.at(long * 0.60, r * 0.55, s * r * 0.60), f.at(long * 0.74, r * 0.48, r * (0.20 + 0.85 * way)), knee + f.y * 0.012, heel], 3), np.array([0.85, 1.0, 1.0, 0.95, 0.80, 0.62, 0.46, 0.34, 0.26, 0.22]) * r * 0.42, 8, tint=tint)
                    toe = f.at(long * (1.36 + far), 0.008, r * (0.45 + 1.1 * way))
                    self.tube("straw", [heel, (heel + toe) / 2 + f.y * 0.002, toe], [0.0056, 0.0046, 0.0050], 5, tint=vec(1.25, 1.1, 0.8))
                    out = unit(toe - heel)
                    for e in (-0.6, 0.0, 0.6):
                        d = unit(out + np.cross(f.y, out) * e)
                        self.tube("straw", [toe, toe + d * 0.020 + f.y * 0.005, toe + d * 0.036 - f.y * 0.002], [0.0036, 0.0030, 0.0012], 4, tint=vec(1.25, 1.1, 0.8))
                    self.tube(kind, bent([f.at(long * 0.18, r * 0.62, s * r * 0.80), f.at(long * 0.40, r * 0.36, s * r * 1.18), f.at(long * 0.15, r * 0.24, s * r * 1.16)], 3), np.array([0.9, 0.9, 0.8, 0.7, 0.6, 0.5, 0.35]) * r * 0.25, 7, tint=tint)
                    continue
                self.tube(kind, bent([f.at(long * 0.62, r * 0.85, s * r * 0.62), f.at(long * 0.82, r * 1.3, s * r * 0.75), f.at(long * 1.06, r * 0.9, s * r * 0.45)], 3), np.array([0.9, 1.0, 0.85, 0.55, 0.36, 0.26, 0.22]) * r * 0.42, 8, tint=tint)
                if kind == "raw":
                    # Its feet: a shank and three toes that have closed.
                    q = f.at(long * 1.42, r * 0.42, s * r * 0.42)
                    self.tube("straw", [f.at(long * 1.04, r * 0.9, s * r * 0.45), q], [0.0058, 0.0048], 5, tint=vec(1.25, 1.1, 0.8))
                    for e in (-0.5, 0.0, 0.5):
                        self.tube("straw", [q, q + f.x * 0.022 + f.z * 0.018 * e * 2 - f.y * 0.004, q + f.x * 0.030 + f.z * 0.026 * e * 2 - f.y * 0.020], [0.0038, 0.0032, 0.0012], 4, tint=vec(1.25, 1.1, 0.8))
                else:
                    self.tube("straw", [f.at(long * 1.06, r * 0.9, s * r * 0.45), f.at(long * 1.28, r * 0.75, s * r * 0.35)], 0.0045, 5, tint=1.4)
                self.tube(kind, bent([f.at(long * 0.18, r * 0.95, s * r * 0.75), f.at(long * 0.38, r * 0.75, s * r * 1.12), f.at(long * 0.16, r * 0.55, s * r * 1.05)], 3), np.array([0.9, 0.9, 0.8, 0.7, 0.6, 0.5, 0.35]) * r * 0.27, 7, tint=tint)
        if kind == "raw":
            # The neck lies as it fell, with the head and its comb.
            way = self.r.choice([-1, 1])
            p = [f.at(long * 0.06, r * 0.50, 0), f.at(-long * 0.12, r * 0.30, way * r * 0.25), f.at(-long * 0.24, 0.018, way * r * 0.85), f.at(-long * 0.20, 0.014, way * r * 1.5)]
            self.tube(kind, bent(p, 3), np.linspace(0.021, 0.011, len(bent(p, 3))), 7, tint=np.asarray(tint) * vec(1.0, 0.9, 0.85))
            e = p[-1]
            out = unit(p[-1] - p[-2])
            self.tube(kind, [e, e + out * 0.016, e + out * 0.032], [0.011, 0.015, 0.008], 7, tint=np.asarray(tint) * vec(0.85, 0.62, 0.50))
            self.tube("straw", [e + out * 0.030, e + out * 0.050 - f.y * 0.004], [0.006, 0.001], 5, tint=vec(1.2, 1.0, 0.6))
            self.tube("sausage", [e + f.y * 0.012 - out * 0.002, e + f.y * 0.022 + out * 0.012, e + f.y * 0.012 + out * 0.026], [0.003, 0.007, 0.003], 5, tint=vec(1.1, 0.7, 0.7))

    def cheese(self, f, r=0.14, high=0.09, cut=None, tint=1.0):
        """A whole one, or one with a piece out of it, from `cut[0]` to `cut[1]` in turns."""
        n = 24
        lo, hi = (cut[1], cut[0] + 1) if cut else (0, 1)
        a = np.linspace(lo, hi, n + 1) * 2 * pi
        rings = np.array([(r * 0.97, 0.0), (r * 1.02, high * 0.3), (r * 1.02, high * 0.72), (r * 0.95, high), (0, high * 1.01)])
        p = np.stack([rings[:, :1] * np.cos(a), rings[:, 1:] + 0 * a, rings[:, :1] * np.sin(a)], -1)
        s = np.abs((a / (2 * pi) * 2 + 1) % 2 - 1)
        self.grid("cheese", world(f, p[:4]), np.broadcast_to(s, (4, n + 1)), np.array([1, 0.7, 0.3, 0])[:, None], tint=tint)
        self.grid("cheese", world(f, p[3:]), 0.5 + 0.48 * p[3:, :, 0] / r, 0.5 + 0.48 * p[3:, :, 2] / r, up=UP, tint=tint)
        for e, s in (((a[0], 1), (a[-1], -1)) if cut else ()):
            q = [f.at(0, 0, 0), f.at(r * cos(e), 0, r * sin(e)), f.at(r * cos(e), high, r * sin(e)), f.at(0, high, 0)]
            self.put("cheesecut", q, [(0, 1, 2, 3)], self.spot("cheesecut", np.array([0, 1, 1, 0]), np.array([1, 1, 0, 0])), tint, up=f.way(sin(e) * s, 0, -cos(e) * s))

    def egg(self, f, tint=1.0):
        self.turned("dough", f, [(0, 0), (0.013, 0.003), (0.021, 0.018), (0.018, 0.036), (0.008, 0.049), (0, 0.052)], 8, top=True, tint=np.asarray(tint) * self.r.uniform(0.8, 1.15) * vec(1.05, 0.93, 0.82))

    def dip(self, f, high=0.10, r=0.013, lit=True, kind="iron"):
        """A tallow dip in its dish."""
        if kind == "iron":
            self.turned("iron", f, [(0, 0), (0.055, 0.0), (0.072, 0.016), (0.069, 0.017), (0.052, 0.005), (0, 0.005)], 14, tint=DARK * 2, shine=0.4)
            self.turned("iron", f, [(0.017, 0.004), (0.017, 0.032), (0.013, 0.032)], 8, tint=DARK * 2)
        self.k.tint(self.k.clay, vec(0.44, 0.34, 0.19), 0.05)
        self.turned("clay", f, [(0.040, 0.006), (0.026, 0.010), (r * 1.25, 0.014), (r * 1.1, high * 0.5), (r * 0.95, high), (r * 0.5, high - 0.004), (0, high - 0.003)], 9, 0.10, tint=vec(0.46, 0.35, 0.19), tones=[1, 1, 1, 1.05, 1.3, 1.45, 1.45] if lit else None)
        for a in self.r.uniform(0, 2 * pi, 3):
            h = self.r.uniform(0.3, 0.8) * high
            self.tube("clay", [f.at(r * 1.0 * cos(a), high * 0.97, r * 1.0 * sin(a)), f.at(r * 1.12 * cos(a), h, r * 1.12 * sin(a))], [0.0025, 0.0038], 5, tint=vec(0.47, 0.36, 0.20))
        self.k.pole(f.at(0, high - 0.006, 0), f.at(0.002, high + 0.010, 0), 0.0014, SOOT, self.k.clay, 4)
        if lit:
            g, k = f.on(0, high + 0.006, 0), self.k
            k.ribbons(k.batches["flame"], g, 0.011, 0.062, 4, (0.3, 0.3 + pi / 2), lambda u: vec(2.4, 0.55 + 0.95 * (1 - u), 0.10 + 0.32 * (1 - u) ** 2) * (1 - u**3) * 0.9)
            k.light(g.at(0, 0.03, 0), 0.02, lit, True)


    def rush(self, f):
        """What the poor have light from: a rush that was drawn through fat, held in an iron nip on a block of wood."""
        self.turned("wood", f, [(0.0, 0.0), (0.050, 0.0), (0.054, 0.010), (0.046, 0.046), (0.030, 0.055), (0, 0.056)], 11, 0.04, tint=0.42, tones=[0.5, 0.6, 0.9, 1, 1.1, 1.1])
        self.iron([f.at(0, 0.05, 0), f.at(0.002, 0.13, 0), f.at(0, 0.205, 0)], [0.0055, 0.0045, 0.0040], 4, flat=True)
        for way in (-1, 1):
            self.iron(world(f, bent([(0, 0.196, way * 0.003), (0.004, 0.214, way * 0.007), (0.010, 0.232, way * 0.003), (0.030 * (way > 0), 0.245 + 0.01 * way, way * 0.012)], 2)), 0.0032, 4)
        a, b = vec(-0.070, 0.175, 0.0), vec(0.185, 0.335, 0.0)
        p = [f.at(*(a + (b - a) * e - UP * 0.030 * sin(pi * e) * 0.5)) for e in np.linspace(0, 1, 6)]
        self.tube("clay", p, [0.0021, 0.0024, 0.0024, 0.0023, 0.0021, 0.0017], 5, tint=vec(0.50, 0.42, 0.25), tones=[1, 1, 0.95, 0.9, 0.8, 0.06])


# ------------------------------------------------------------------------------------------------- walls, floor and roof
# Fat and smoke on the lime: behind the ladles, over the table where things drip, by the hooks. Which wall, where, how far, and how much.
GREASE = (("front", 4.35, 1.45, 0.62, 0.42, 0.75), ("end", 2.7, 1.20, 0.75, 0.36, 0.55), ("end", 0.5, 1.75, 0.35, 0.30, 0.6), ("west", 1.05, 1.35, 0.70, 0.55, 0.45), ("west", 3.7, 1.6, 1.30, 0.60, 0.40), ("end", 7.1, 1.35, 1.2, 0.35, 0.45))
MENDED = ()
# Where the lime has come off: the wall, along it, how high up, how large, and a number for its shape.
FLAKES = (("west", 2.62, 0.34, 0.15, 1), ("west", 4.72, 0.62, 0.10, 2), ("end", 1.98, 1.62, 0.08, 4))
CRACKS = ()
step_ = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))


def walls(c):
    """Lime over clay, whitewashed every other spring and brown again by Michaelmas. Each bay between two posts has its own wash."""
    r, k = c.room, c.k
    posts = dict(front=(0.10, 0.80, 3.60, 7.0, 8.33), east=(0.09, 6.61), end=(0.09, 1.75, 5.95, 8.34), west=(0.09, 1.9, 5.22, 6.61))
    hot, wet = HOUSE.at(18.9, 0, 14.7), HOUSE.at(19.0, 0, 17.3)
    for side, w in r.w.items():
        # Dark clay close behind the lime, in large pieces, for here and there one sees past the edge of a piece that no ray found.
        k.tint(k.clay, vec(0.055, 0.042, 0.030), 0.0)
        gx, gy = (sorted({0.0, top_, *(e for h_ in w.gaps for e in h_[i:i + 2] if 0 < e < top_)}) for i, top_ in ((0, w.long), (2, r.high + LAP)))
        for xa, xb in zip(gx, gx[1:]):
            for ya, yb in zip(gy, gy[1:]):
                if not any(a < (xa + xb) / 2 < b and lo < (ya + yb) / 2 < hi for a, b, lo, hi in w.gaps):
                    k.clay.face([w.f.at(x_, y_, -0.012) for x_, y_ in ((xa, ya), (xb, ya), (xb, yb), (xa, yb))], w.f.z, [(0, 0)] * 4)
        ps = sorted(posts[side])
        wides = {x: 0.18 if x in (ps[0], ps[-1]) else r.r.uniform(0.15, 0.20) for x in ps}
        bays = [0.0, *ps[1:-1], w.long]
        for b0, b1 in zip(bays, bays[1:]):
            wash = r.r.uniform(0.90, 1.10)
            xs, ys = {b0, b1}, {0.0, 0.115, 0.165, r.high + LAP}
            # Narrow pieces along the posts, so that what shows beside them is known to show.
            xs |= {e for x in ps for way in (-1, 1) for off in (-0.035, 0.035, 0.085) for e in [x + way * (wides[x] / 2 + off)] if b0 < e < b1}
            for a, b, lo, hi in w.gaps:
                xs |= {e for e in (a, b) if b0 < e < b1}
                ys |= {lo, hi}
            if side == "east":
                ys |= {0.80, 0.90}
            if side in ("front", "end"):
                xs |= {e for off in (-0.16, -0.135, -0.065, 0.065, 0.135, 0.16) for e in [w.at(16.45) + off] if b0 < e < b1}
            fill = lambda s, d: np.array(sorted({round(v, 5) for a, b in zip(sorted(s), sorted(s)[1:]) for v in np.linspace(a, b, max(1, ceil((b - a) / d)) + 1)}))
            ys |= {2.64, 2.715, 2.79, 2.87, 2.95, 3.00, 3.045}
            xs, ys = fill(xs, 0.195), fill(ys, 0.195)
            x, y = np.meshgrid(xs, ys)
            p = world(w.f, np.stack([x, y, 0 * x], -1))
            q = p.reshape(-1, 3)
            much = lambda scale, seed: noise(q * scale, seed).reshape(x.shape)
            bump = 0.007 + 0.006 * much(1.3, 5) + 0.004 * much(4.2, 6)
            for a, b, lo, hi in w.gaps:
                near = (x > a - 0.02) & (x < b + 0.02) & (y > lo - 0.02) & (y < hi + 0.02)
                bump = np.where(near, 0.0, bump)
            bump = np.where((y < 0.02) | (y > r.high - 0.1), 0.0, bump)
            p = p + w.f.z * np.clip(bump, 0, 0.016)[..., None]
            tone = np.full((*x.shape, 3), wash)
            # Smoke lies under the boards and comes down in tongues; feet and mops have been at the foot.
            smoke = np.clip((y - 0.95 - 0.35 * much(0.7, 8)) / 1.85, 0, 1) ** 1.35
            tone *= vec(0.86, 0.81, 0.73) * (1 - smoke[..., None] * vec(0.66, 0.77, 0.87))
            near_top = np.clip((y - 2.15 - 0.25 * much(1.3, 21)) / 0.75, 0, 1) ** 1.4
            tone *= 1 - near_top[..., None] * vec(0.62, 0.66, 0.70)
            foot = np.clip(1 - y / (0.42 + 0.20 * much(2.6, 9)), 0, 1) ** 1.5
            tone *= 1 - foot[..., None] * vec(0.74, 0.75, 0.80)
            # Near the hearth it is brown, and by the sink green with damp.
            d = np.hypot(p[..., 0] - hot[0], p[..., 2] - hot[2])
            tone *= 1 - np.clip(1 - d / 5.0, 0, 1)[..., None] * vec(0.46, 0.58, 0.70) * (0.7 + 0.6 * much(1.7, 10))[..., None]
            d = np.hypot(p[..., 0] - wet[0], p[..., 2] - wet[2])
            tone *= 1 - (np.clip(1 - d / 1.8, 0, 1) * np.clip(1.3 - y, 0, 1))[..., None] * vec(0.50, 0.36, 0.48) * (0.6 + 0.6 * much(2.6, 11))[..., None]
            for key, a, b, lo, hi, _ in w.holes:
                # Hands by the doors, and rain that has come in by the windows.
                if key != "window":
                    out = np.maximum(np.maximum(a - x, x - b), 0)
                    tone *= 1 - (np.exp(-((out / 0.20) ** 2)) * np.exp(-(((y - 1.15) / 0.42) ** 2)))[..., None] * vec(0.34, 0.40, 0.46)
                else:
                    inside = np.exp(-(((x - (a + b) / 2) / 0.42) ** 4)) * (y < lo) * np.clip(1 - (lo - y) / 1.1, 0, 1)
                    tone *= 1 - inside[..., None] * vec(0.26, 0.30, 0.34) * (0.7 + 0.5 * much(5.0, 12))[..., None]
            tone *= (1 + 0.06 * much(0.7, 13))[..., None]
            # By the windows they wash it most often, for there one sees what it looks like.
            for at in (0.65, 5.54):
                d = np.linalg.norm(p - r.w["east"].f.at(at, 1.7, 0), axis=-1)
                tone *= 1 + (np.exp(-((d / 1.7) ** 2)) * np.clip(1.05 + 0.4 * much(1.1, 22), 0, 1.3))[..., None] * vec(0.30, 0.36, 0.46)
            # Grease and damp in patches, browner than the rest.
            old = np.clip(much(0.8, 15) * 1.5 - 0.25, 0, 1)
            tone *= 1 - np.clip(old, 0, 1)[..., None] * vec(0.10, 0.16, 0.24)
            # Backs and shoulders, where people pass, and the smoke over the hearth and the oven.
            rub = np.exp(-(((y - 1.05) / 0.28) ** 2)) * np.clip(0.55 + 0.7 * much(0.8, 17), 0, 1)
            tone *= 1 - rub[..., None] * vec(0.30, 0.37, 0.44)
            if side == "east":
                over = np.exp(-(((x - 3.3) / 2.3) ** 4)) * np.clip((y - 1.3) / 1.5, 0, 1) * np.clip(0.7 + 0.6 * much(1.9, 18), 0, 1)
                tone *= 1 - over[..., None] * vec(0.58, 0.64, 0.71)
            for who, a, lo, across, up, dark in GREASE:
                if who == side:
                    tone *= 1 - (np.exp(-(((x - a) / across) ** 4) - ((y - lo) / up) ** 4) * np.clip(0.55 + 0.9 * much(3.3, 19), 0, 1))[..., None] * vec(0.55, 0.72, 0.88) * dark
            # Somebody began again with fresh lime, and had to go and see to the pots.
            for who, a, lo, across, up in MENDED:
                if who == side:
                    new = step_(0.0, 0.5, 1 - ((x - a) / across) ** 2 - ((y - lo) / up) ** 2 + 0.7 * much(3.0, 20))
                    tone = tone + (vec(1.10, 1.10, 1.12) - tone) * new[..., None] * 0.55
            rows, cols = x.shape
            n = np.arange(rows * cols).reshape(rows, cols)
            mx, my = (x[:-1, :-1] + x[1:, 1:]) / 2, (y[:-1, :-1] + y[1:, 1:]) / 2
            keep = np.ones(mx.shape, bool)
            for a, b, lo, hi in w.gaps:
                keep &= ~((mx > a) & (mx < b) & (my > lo) & (my < hi))
            faces = np.stack([n[:-1, :-1], n[:-1, 1:], n[1:, 1:], n[1:, :-1]], -1)[keep]
            turn = 1 if r.r.random() < 0.5 else -1
            tile = 2.3
            uv = np.stack([turn * x / tile + r.r.uniform(), -y / tile + r.r.uniform()], -1)
            c.put("kitlime", p, faces, uv, vec(0.62, 0.565, 0.475), tones=tone.reshape(-1, 3), up=w.f.z)
        if side in ("east", "west"):
            # The dark beside the end of each joist.
            n = max(1, round((r.v1 - r.v0) / 0.70))
            for x in ((j + 0.5) * (r.v1 - r.v0) / n for j in range(n)):
                for way in (-1, 1):
                    k.tint(k.clay, vec(0.050, 0.036, 0.024), 0)
                    k.clay.face([w.f.at(*q, 0.0186) for q in sorted(((x + way * 0.045, r.high - 0.18), (x + way * 0.115, r.high - 0.18), (x + way * 0.115, r.high + 0.012), (x + way * 0.045, r.high + 0.012)), key=lambda q: np.arctan2(q[1] - r.high + 0.08, (q[0] - x - way * 0.08)))], w.f.z, [(0, 0)] * 4)
        for who, at, lo, size, seed in FLAKES:
            if who != side:
                continue
            # The lime let go here, and one sees the clay and the straw in it.
            a_ = np.linspace(-1.5 * size, 1.5 * size, 17)
            gone = lambda x, y, seed=seed, size=size: 1 - np.hypot(x / size, y / (size * 0.72)) + 0.75 * noise(np.stack([x / size * 1.6, y / size * 1.6, 0 * x + seed], -1).reshape(-1, 3), 91).reshape(np.shape(x)) + 0.35 * noise(np.stack([x / size * 5, y / size * 5, 0 * x + seed], -1).reshape(-1, 3), 92).reshape(np.shape(x))
            h = w.f.on(at, lo, 0)
            k.tint(k.clay, 1.0, 0)
            c.scraps("clay", h, a_, a_, gone, lambda x, y: 0 * x + 0.0178, tint=vec(0.085, 0.064, 0.042))
            c.scraps("clay", h.on(0.002, -0.005, 0), a_, a_, lambda x, y: gone(x, y) - 0.03, lambda x, y: 0 * x + 0.0186, tint=vec(0.215, 0.165, 0.108), tones=lambda x, y: 1 + 0.35 * noise(np.stack([x * 40, y * 90, 0 * x], -1), 93))
        for who, pts in CRACKS:
            if who != side:
                continue
            pts = np.array(pts, float)
            run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(pts, axis=0).T))])
            at = np.linspace(0, run[-1], max(4, int(run[-1] / 0.07)))
            px, py = np.interp(at, run, pts[:, 0]) + r.r.normal(0, 0.010, len(at)), np.interp(at, run, pts[:, 1]) + r.r.normal(0, 0.010, len(at))
            wide_ = 0.0016 * np.sin(pi * np.linspace(0.12, 0.97, len(at))) + 0.0003
            k.tint(k.clay, vec(0.075, 0.056, 0.038), 0)
            for j in range(len(at) - 1):
                k.clay.face([w.f.at(px[j] - wide_[j], py[j] - wide_[j], 0.0188), w.f.at(px[j + 1] - wide_[j + 1], py[j + 1] - wide_[j + 1], 0.0188), w.f.at(px[j + 1] + wide_[j + 1], py[j + 1] + wide_[j + 1], 0.0188), w.f.at(px[j] + wide_[j], py[j] + wide_[j], 0.0188)], w.f.z, [(0, 0)] * 4)
        r.hem(side)
        k.batten(w.f, (0, r.high - 0.25), (w.long, r.high - 0.25), 0.16, TIMBER * 0.62, thick=0.08, cut=1.2)
        for x in ps:
            wide = wides[x]
            k.batten(w.f, (x, 0.0), (x + r.r.uniform(-0.012, 0.012), r.high - 0.1), wide, TIMBER * vec(0.92, 0.95, 1.0) * r.r.uniform(0.52, 0.72), thick=0.09, cut=0.8)
            for way in (-1, 1):
                # The lime shrank away from the timber, in some places more than in others.
                ys, out = np.linspace(0.16, r.high - 0.36, 6), x + way * (wide / 2 - 0.006)
                thick = r.r.uniform(0.006, 0.018, 6)
                if any(a - 0.05 < out < b + 0.05 for a, b, *_ in w.gaps) or not 0.02 < out < w.long - 0.02:
                    continue
                k.tint(k.clay, vec(0.055, 0.041, 0.028), 0)
                for y0, y1, t0, t1 in zip(ys, ys[1:], thick, thick[1:]):
                    k.clay.face([w.f.at(out, y0, 0.0185), w.f.at(out + way * t0, y0, 0.0185), w.f.at(out + way * t1, y1, 0.0185), w.f.at(out, y1, 0.0185)], w.f.z, [(0, 0)] * 4)
            for y in (r.high - 0.22, r.high - 0.29):
                # The pegs that hold it.
                k.tint(k.clay, vec(0.05, 0.034, 0.02), 0.1)
                k.lathe(k.clay, w.f.on(x + 0.02 * (1 if y > r.high - 0.25 else -1.6), y, 0.055, pitch=90), [(0.011, -0.01), (0.010, 0.010), (0, 0.012)], 6)


def floor(c):
    """Flags from the quay, of all sizes, sunk where people walk. What fell between them has stayed there, and is earth now."""
    r, k = c.room, c.k
    m, g = k.stone, r.r
    u0, u1, v0, v1 = r.spec.box
    earth = vec(0.190, 0.157, 0.118)

    def halve(a, b, p, q):
        """Somebody laid them as they came off the cart."""
        w, d = b - a, q - p
        if max(w, d) < 0.98 and (min(w, d) < 0.62 or max(w, d) < 0.74):
            return [(a, b, p, q)]
        t = g.uniform(0.36, 0.64)
        if w * g.uniform(0.75, 1.33) > d:
            return halve(a, a + w * t, p, q) + halve(a + w * t, b, p, q)
        return halve(a, b, p, p + d * t) + halve(a, b, p + d * t, q)

    field = lambda x, z, d, seed: noise(np.stack([x * d, z * d, 0 * x], -1).reshape(-1, 3), seed).reshape(np.shape(x))

    def warp(x, z):
        near = np.clip(np.minimum(np.minimum(x - u0, u1 - x), np.minimum(z - v0, v1 - z)) / 0.5, 0, 1)
        return x + near * (0.034 * field(x, z, 0.8, 31) + 0.0055 * field(x, z, 6.5, 32)), z + near * (0.034 * field(x, z, 0.8, 33) + 0.0055 * field(x, z, 6.5, 34))

    way = lambda u, v: np.exp(-(((u - 14.55 - 0.16 * (v - 14.4)) / 0.62) ** 2))  # From the larder to the tavern.
    work = lambda u, v: np.exp(-(((u - 17.45) / 0.45) ** 2)) + np.exp(-(((u - 15.55) / 0.40) ** 2)) * np.exp(-(((v - 14.4) / 1.7) ** 4))
    fire, sink = np.array((17.95, 14.75)), np.array((18.25, 16.85))
    flags = halve(u0, u1, v0, v1)
    nearest = lambda u, v: min(range(len(flags)), key=lambda i: np.hypot((flags[i][0] + flags[i][1]) / 2 - u, (flags[i][2] + flags[i][3]) / 2 - v))
    patches = set()
    for i, (a, b, p, q) in enumerate(flags):
        if i in patches:
            # The stone went, and somebody put in cobbles from the strand.
            at = []
            for _ in range(1500):
                u, v, rr = g.uniform(a + 0.03, b - 0.03), g.uniform(p + 0.03, q - 0.03), g.uniform(0.040, 0.066)
                if all(np.hypot(u - e[0], v - e[1]) > (rr + e[2]) * 0.90 for e in at):
                    at.append((u, v, rr))
            for u, v, rr in at:
                x, z = warp(np.array([[u]]), np.array([[v]]))
                c.turned("stone", HOUSE.on(float(x[0, 0]), -0.005 - 0.012 * way(u, v), float(z[0, 0]), turn=g.uniform(0, 360)), [(rr * 1.02, -0.012), (rr * 0.72, 0.010), (0, 0.015)], 7, 0.10, oval=g.uniform(0.7, 1.0), tint=vec(0.230, 0.203, 0.163) * g.uniform(0.75, 1.2), tones=[0.6, 0.95, 1.05])
            continue
        base = vec(0.318, 0.290, 0.242) * g.uniform(0.80, 1.16) * vec(1 + g.uniform(-0.01, 0.03), 1, 1 + g.uniform(-0.07, 0.01))
        pieces = [(a, b, p, q)]
        if max(b - a, q - p) > 0.66 and g.random() < 0.30:
            t = g.uniform(0.3, 0.7)
            pieces = [(a, a + (b - a) * t, p, q), (a + (b - a) * t, b, p, q)] if b - a > q - p else [(a, b, p, p + (q - p) * t), (a, b, p + (q - p) * t, q)]
        for a_, b_, p_, q_ in pieces:
            low, tilt = g.uniform(0, 0.005), g.uniform(-0.0035, 0.0035, 2)
            edge = [g.uniform(0.002, 0.008) if e in (a, b, p, q) else 0.0015 for e in (a_, b_, p_, q_)]
            # From the middle of the one joint to the middle of the next: what fell between the stones lies there, trodden hard.
            line = lambda lo, hi, e0, e1: np.array([lo, lo + e0 + 0.006, *np.linspace(lo + e0, hi - e1, max(2, round((hi - lo) / 0.30)) + 1)[1:-1], hi - e1 - 0.006, hi])
            su, sv = line(a_, b_, edge[0], edge[1]), line(p_, q_, edge[2], edge[3])
            s, t = np.meshgrid(su, sv)
            between = (s == su[0]) | (s == su[-1]) | (t == sv[0]) | (t == sv[-1])
            rim = ((s <= su[1]) | (s >= su[-2]) | (t <= sv[1]) | (t >= sv[-2])) & ~between
            # Corners are broken off.
            inner = ((s == su[1]) | (s == su[-2])) & ((t == sv[1]) | (t == sv[-2]))
            off = np.where(inner, g.uniform(0.004, 0.026), 0) * (np.where(s < (a_ + b_) / 2, 1, 2) * np.where(t < (p_ + q_) / 2, 1, 3) == g.choice([1, 2, 3, 6, 9]))
            x, z = warp(s + off * np.sign((a_ + b_) / 2 - s), t + off * np.sign((p_ + q_) / 2 - t))
            path = np.clip(way(x, z) + 0.7 * work(x, z), 0, 1)
            y = -low - 0.014 * path + 0.0028 * field(x, z, 5, 4) + tilt[0] * (s - (a_ + b_) / 2) * 2 + tilt[1] * (t - (p_ + q_) / 2) * 2
            y = np.where(rim, y - 0.003, y)
            y = np.where(between, -0.0115 - 0.014 * path + 0.0035 * field(x, z, 7, 41), y)
            near = lambda at, d: np.exp(-((np.hypot(x - at[0], z - at[1]) / d) ** 2))
            wall = np.minimum(np.minimum(x - u0, u1 - x), np.minimum(z - v0, v1 - z))
            tone = (1 + 0.20 * field(x, z, 1.9, 5) + 0.13 * field(x, z, 6.0, 6))[..., None] * vec(1, 1, 1)
            tone *= 1 + (0.30 * path * (0.7 + 0.5 * field(x, z, 1.7, 7)))[..., None]
            # Nobody gets at the corners with a broom, and under the table nobody tries.
            dirt = np.clip(np.exp(-wall / 0.45) + 0.75 * np.exp(-(((x - 16.46) / 0.55) ** 4) - ((z - 14.4) / 1.75) ** 6), 0, 1) * (0.75 + 0.5 * field(x, z, 2.2, 8))
            tone *= 1 - np.clip(dirt, 0, 1)[..., None] * vec(0.60, 0.65, 0.70)
            # Fat, water and broth.
            stain = np.clip(field(x, z, 1.1, 9) * 1.8 - 0.35, 0, 1) + np.clip(field(x, z, 2.9, 10) * 1.7 - 0.55, 0, 1)
            tone *= 1 - np.clip(stain, 0, 1)[..., None] * vec(0.30, 0.36, 0.42)
            tone *= 1 - (near(fire, 1.10) * np.clip(0.95 + 0.5 * field(x, z, 2.5, 11), 0, 1))[..., None] * vec(0.68, 0.71, 0.74)
            tone *= 1 - (near(sink, 0.95) * np.clip(0.8 + 0.5 * field(x, z, 2.1, 12), 0, 1))[..., None] * vec(0.58, 0.55, 0.50)
            # Flour between the trough and the table.
            tone += (near((17.25, 12.3), 0.55) * np.clip(0.3 + 1.2 * field(x, z, 3.5, 14), 0, 1))[..., None] * vec(0.55, 0.60, 0.68)
            # The feet and the sand have made it pale where the windows throw their light, and there one sees it.
            for at in (11.75, 16.64):
                tone *= 1 + (np.exp(-(((x - 17.45) / 1.15) ** 2) - (((z - at) / 0.70) ** 2)) * np.clip(1 + 0.25 * field(x, z, 3.0, 15), 0, 1.3))[..., None] * vec(0.20, 0.25, 0.34)
            # Where they stand and work it is black with fat, all round the table and before the fire.
            greasy = np.exp(-(((np.maximum(np.abs(x - 16.46) - 0.62, 0)) / 0.30) ** 2) - (np.maximum(np.abs(z - 14.4) - 1.75, 0) / 0.35) ** 2) * np.clip(0.75 + 0.7 * field(x, z, 2.6, 42), 0, 1)
            tone *= 1 - greasy[..., None] * vec(0.34, 0.39, 0.44)
            tone = np.where(rim[..., None], tone * vec(0.84, 0.81, 0.77), tone)
            soil = vec(0.43, 0.38, 0.315) * (1 + 0.35 * field(x, z, 3.3, 43))[..., None]
            tone = np.where(between[..., None], soil * np.clip(tone.mean(-1, keepdims=True), 0.55, 1.1), tone)
            sh, turn = g.uniform(0, 1, 2), g.random() < 0.5
            uv = np.stack([(x if turn else z) / m.tile + sh[0], (z if turn else x) / m.tile + sh[1]], -1)
            rows, cols = x.shape
            n = np.arange(rows * cols).reshape(rows, cols)
            c.put("stone", world(HOUSE, np.stack([x, y, z], -1)), np.stack([n[:-1, :-1], n[:-1, 1:], n[1:, 1:], n[1:, :-1]], -1).reshape(-1, 4), uv, base, tones=tone.reshape(-1, 3), up=UP)
    # What has been trodden into the joints.
    x, z = np.meshgrid(np.linspace(u0 - 0.05, u1 + 0.05, 29), np.linspace(v0 - 0.05, v1 + 0.05, 23))
    c.grid("clay", world(HOUSE, np.stack([x, -0.0215 - 0.014 * np.clip(way(x, z) + 0.7 * work(x, z), 0, 1) + 0.002 * field(x, z, 2, 13), z], -1)), x, z, tint=earth, tones=1 + 0.35 * field(x, z, 1.3, 14), up=UP)
    edging(c, earth)
    # And on under the door, as far as the boards of the other room.
    for a, b, v, way in ((u1 - 4.85, u1 - 3.73, v1, 1), (u0 + 2.07, u0 + 3.39, v0, -1)):
        c.put("clay", [HOUSE.at(a, -0.032, v - way * 0.02), HOUSE.at(b, -0.032, v - way * 0.02), HOUSE.at(b, -0.032, v + way * 0.46), HOUSE.at(a, -0.032, v + way * 0.46)], [(0, 1, 2, 3)], np.zeros((4, 2)), SOOT, up=UP)


def roof(c):
    """The joists with what hangs from them, and under them one great beam over the table."""
    r, k = c.room, c.k
    n = max(1, round((r.v1 - r.v0) / 0.70))
    for j in range(n):
        v = r.v0 + (r.v1 - r.v0) * (j + 0.5) / n
        y, bow = r.high - 0.09, r.r.uniform(-0.012, 0.004)
        k.beam(HOUSE.at(r.u0 - 0.02, y, v), HOUSE.at(r.u1 + 0.02, y + bow, v + r.r.uniform(-0.03, 0.03)), r.r.uniform(0.125, 0.155), 0.18, TIMBER * vec(0.62, 0.60, 0.58) * r.r.uniform(0.85, 1.15), chip=0.018, cut=1.0, ends=False)
    for j in range(31):
        a, b = (r.u0 + (r.u1 - r.u0) * (j + e) / 31 for e in (0, 1))
        k.tint(k.oak, vec(0.110, 0.078, 0.050) / BOARD * (1 - 0.80 * np.exp(-(((b - 18.9) / 2.1) ** 2))), 0.16)
        cuts = [r.v0, *(r.v0 + (r.v1 - r.v0) * e for e in np.linspace(0, 1, 8)[1:-1]), r.v1]
        for p, q in zip(cuts, cuts[1:]):
            k.oak.face([HOUSE.at(x, r.high, v) for x, v in ((a + 0.003, p), (b - 0.003, p), (b - 0.003, q), (a + 0.003, q))], -UP, [(a, -p), (b, -p), (b, -q), (a, -q)])
    k.tint(k.clay, SOOT, 0.0)
    for j in range(32):
        # Dark in the cracks between them, and along the walls.
        u = r.u0 + (r.u1 - r.u0) * j / 31
        for p, q in zip(np.linspace(r.v0 - 0.02, r.v1 + 0.02, 6), np.linspace(r.v0 - 0.02, r.v1 + 0.02, 6)[1:]):
            k.clay.face([HOUSE.at(x, r.high + 0.004, v) for x, v in ((u - 0.012, p), (u + 0.012, p), (u + 0.012, q), (u - 0.012, q))], -UP, [(0, 0)] * 4)
    for v in (r.v0, r.v1):
        for p, q in zip(np.linspace(r.u0, r.u1, 13), np.linspace(r.u0, r.u1, 13)[1:]):
            k.clay.face([HOUSE.at(x, r.high + 0.005, z) for x, z in ((p, v - 0.03), (q, v - 0.03), (q, v + 0.03), (p, v + 0.03))], -UP, [(0, 0)] * 4)
    k.clay.face([HOUSE.at(*q) for q in ((r.u0 - 0.05, r.high + 0.02, r.v0 - 0.05), (r.u1 + 0.05, r.high + 0.02, r.v0 - 0.05), (r.u1 + 0.05, r.high + 0.02, r.v1 + 0.05), (r.u0 - 0.05, r.high + 0.02, r.v1 + 0.05))], -UP, [(0, 0)] * 4)
    u = 16.45
    lo, hi = 2.62, 2.90
    a, b = HOUSE.at(u, (lo + hi) / 2, r.v0), HOUSE.at(u, (lo + hi) / 2, r.v1)
    k.beam(a, b, 0.25, hi - lo, TIMBER * 0.82, chip=0.03, cut=0.6, ends=False)
    for side, v, s in (("front", r.v0, 1), ("end", r.v1, -1)):
        w = r.w[side]
        x = w.at(u)
        k.batten(w.f, (x, 0.0), (x, lo), 0.20, TIMBER * 0.68, thick=0.16, cut=0.7)
        c.brace(HOUSE.at(u, 1.78, v + s * 0.03), HOUSE.at(u, lo + 0.05, v + s * 0.76), unit(vec(0, 1, -s)), 0.085)
    return u, lo


# ------------------------------------------------------------------------------------------------- the hearth and the oven
def bricks(c, f, x, y, z, soot=None, hole=None, tint=vec(1, 1, 1), size=(0.240, 0.066), rough=0.006, plain=False, washed=None):
    """A face of bricks, one by one, in a frame whose Z comes out of it. `soot(x, y)` is how much of their colour is left, and `hole(y)` from
    where to where a row is open. Those that are `plain` have no edges, for where it is dark. `washed` is the colour of the lime that lies over most of it."""
    k, g = c.k, c.r
    rows = max(1, round((y[1] - y[0]) / size[1]))
    high = (y[1] - y[0]) / rows
    # The lime between them, in pieces so that soot can lie on it.
    n, m = max(1, ceil((x[1] - x[0]) / 0.14)), max(1, ceil((y[1] - y[0]) / 0.14)) if not plain else rows
    for i in range(n):
        for j in range(m):
            a, b = (x[0] + (x[1] - x[0]) * (i + e) / n for e in (0, 1))
            lo, hi = (y[0] + (y[1] - y[0]) * (j + e) / m for e in (0, 1))
            gap = hole((lo + hi) / 2) if hole else None
            if gap:
                # The lime ends where the opening does.
                if a >= gap[0] and b <= gap[1]:
                    continue
                a, b = (a, min(b, gap[0])) if a < gap[0] else (max(a, gap[1]), b)
            q = [(a, lo), (b, lo), (b, hi), (a, hi)]
            tones = [(soot(*e) if soot else 1.0) for e in q]
            c.put("clay", [f.at(*e, z - 0.0118 + 0.0016 * sin(37 * e[0] + 23 * e[1])) for e in q] if washed is None else [f.at(*e, z - 0.0045 + 0.002 * sin(31 * e[0] + 17 * e[1])) for e in q], [(0, 1, 2, 3)], np.zeros((4, 2)), (vec(0.215, 0.185, 0.145) * (1.15 if soot is not None and plain else 1) if washed is None else np.asarray(washed) * 0.90), tones=np.array([np.broadcast_to(t, 3) for t in tones]), up=f.z)
    # Some have the whitewash on them still that somebody gave the whole of it once.
    bare = lambda a, b: float(noise(np.array([[a * 2.6, b * 2.6, 5.0]]), 73)[0]) + 0.35 * np.exp(-((b / 0.25) ** 2))
    lime = lambda a, b: float(noise(np.array([[a * 2.1, b * 2.1, 3.0]]), 71)[0]) + 0.25 * b
    for j in range(rows):
        at = x[0] - (size[0] / 2 if j % 2 else 0) + g.uniform(-0.01, 0.01)
        while at < x[1] - 0.01:
            # Whole ones and halves, as they came to hand.
            one = size[0] * (1 if g.random() < 0.62 else 0.5)
            a, b = max(at, x[0]), min(at + one, x[1])
            at += one
            lo, hi = y[0] + high * j, y[0] + high * (j + 1)
            gap = hole((lo + hi) / 2) if hole else None
            for a, b in ((a, min(b, gap[0])), (max(a, gap[1]), b)) if gap else ((a, b),):
                if b - a > 0.022:
                    brick(c, f, (a + g.uniform(0.002, 0.006), b - g.uniform(0.002, 0.006)), (lo + g.uniform(0.001, 0.005), hi - g.uniform(0.001, 0.005)), z + g.uniform(-rough, rough), tint * g.uniform(0.66, 1.18) * vec(1, g.uniform(0.95, 1.22), g.uniform(0.95, 1.30)) * (vec(1.5, 1.95, 2.6) * g.uniform(0.75, 1.1) if lime(a, lo) + g.uniform(-0.25, 0.25) > 0.42 and washed is None else 1), soot, plain=plain, washed=washed if washed is not None and bare(a, lo) < 0.24 + g.uniform(-0.10, 0.10) else None)


def brick(c, f, x, y, z, tint, soot=None, deep=0.018, plain=False, washed=None):
    """One, whose edges have gone. There are sixteen of them on the sheet."""
    g, e = c.r, c.r.uniform(0.004, 0.009, 4) * (0.3 if plain else 1)
    left, top = SHEETS["brick"][1][:2]
    row, col, wide = int(g.integers(4)), int(g.integers(4)), min(1.0, (x[1] - x[0]) / 0.235)
    u0, turn = g.uniform(0, 1 - wide), g.random() < 0.5
    along = lambda a: u0 + wide * (a - x[0]) / (x[1] - x[0])
    lay = lambda a, b: ((left + 128 * col + 4 + 120 * (1 - along(a) if turn else along(a))) / 1024, (top + 64 * row + 4 + 56 * (y[1] - b) / (y[1] - y[0])) / 1024)
    out = [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])]
    lean = g.normal(0, 0.0022, 4)
    within = [(x[0] + e[0], y[0] + e[1] + lean[0]), (x[1] - e[2], y[0] + e[1] + lean[1]), (x[1] - e[2], y[1] - e[3] + lean[2]), (x[0] + e[0], y[1] - e[3] + lean[3])]
    # No course is straight after so many fires.
    at = lambda a, b, z: f.at(a, b + 0.007 * sin(2.1 * a + 5 * y[0]) + 0.004 * sin(7.3 * a + 9 * y[0]), z)
    p = [at(a, b, z) for a, b in within] + [at(a, b, z - deep) for a, b in out]
    uv = [lay(a, b) for a, b in within + out]
    tones = np.array([np.broadcast_to(soot(a, b), 3) if soot else vec(1, 1, 1) for a, b in within + out])
    tones[4:] *= 0.75
    faces = [(0, 1, 2, 3)] if plain else [(0, 1, 2, 3), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)]
    if washed is not None:
        uv = np.array([(a / 2.3 + 0.13, -b / 2.3) for a, b in within + out])
        tones = tones * np.array([1.0] * 4 + [0.93] * 4)[:, None]
    c.put("brick" if washed is None else "kitlime", p, faces, uv, tint if washed is None else np.asarray(washed) * g.uniform(0.90, 1.08), tones=tones, up=at(0, 0, 1) - at(0, 0, 0))


def edging(c, earth):
    """What the broom pushes up against the foot of the walls and never takes away."""
    u0, u1, v0, v1 = c.room.spec.box
    ways = [(u1 - 4.85, u1 - 3.73, v1), (u0 + 2.07, u0 + 3.39, v0)]
    for a, b, at, along, way in ((u0, u1, v0, 0, 1), (u0, u1, v1, 0, -1), (v0, v1, u0, 1, 1), (v0, v1, u1, 1, -1)):
        gaps = sorted((p, q) for p, q, v in ways if along == 0 and v == at)
        for p, q in zip([a, *(e[1] for e in gaps)], [*(e[0] for e in gaps), b]):
            e = np.linspace(p + 0.01, q - 0.01, max(2, round((q - p) / 0.11)) + 1)
            n = noise(np.stack([e * 2.3, 0 * e + at, 0 * e], 1), 51) + 0.6 * noise(np.stack([e * 9.0, 0 * e + at, 0 * e], 1), 52)
            high, wide = np.clip(0.020 + 0.016 * n, 0.006, 0.05), np.clip(0.050 + 0.040 * n, 0.018, 0.13)
            rows = [(0.004, high), (wide * 0.35, high * 0.55 + 0.001), (wide, 0 * high - 0.006)]
            pts = np.array([[HOUSE.at(*((u, float(y), at + way * float(d)) if along == 0 else (at + way * float(d), float(y), u))) for u, y, d in zip(e, hh, np.broadcast_to(dd, e.shape))] for dd, hh in rows])
            c.grid("clay", pts, e[None], np.array([[0], [0.5], [1]]), tint=earth * 0.50, tones=np.array([0.55, 0.9, 1.0])[:, None] * (1 + 0.25 * n), up=UP)


def masonry(c, f, path, y, tint=vec(0.27, 0.235, 0.185), size=0.26, soot=None, lime=vec(1.45, 1.34, 1.12), deep=0.011):
    """Dressed stones in courses, bonded round the corners, with their joints full of lime. `path` goes along the foot of it, from left to right
    for whoever looks at it, as (x, z) in the frame. `soot(x, y, z)` is how much of their colour is left."""
    g = c.r
    p = np.asarray(path, float)
    step = np.diff(p, axis=0)
    long = np.hypot(*step.T)
    way = step / long[:, None]
    out = np.stack([-way[:, 1], way[:, 0]], 1)
    ends = np.concatenate([[0], np.cumsum(long)])
    whole, corners = ends[-1], ends[1:-1]

    def spot(s, d):
        i = np.clip(np.searchsorted(ends, s, side="right") - 1, 0, len(long) - 1)
        q = p[i] + way[i] * (s - ends[i])[..., None]
        n = out[i]
        for e, a, b in zip(corners, out, out[1:]):
            # An edge that eighty years of knees have rounded.
            at = np.abs(s - e) < 1e-6
            n = np.where(at[..., None], (a + b) / 1.0, n)
            d = np.where(at, d - 0.010, d)
        return q + n * d[..., None]

    at, j = y[0], int(g.integers(2))
    while at < y[1] - 0.01:
        h = min(g.uniform(0.72, 1.25) * size, y[1] - at)
        if y[1] - at - h < 0.13:
            h = y[1] - at
        joints = [0.0, whole]
        for e in corners:
            a, b = (0.19, 0.34) if j % 2 else (0.36, 0.17)
            joints += [q for q in (e - a * g.uniform(0.85, 1.1), e + b * g.uniform(0.85, 1.1)) if 0.10 < q < whole - 0.10 and min(abs(q - o) for o in corners) > 0.10]
        joints = sorted(joints)
        joints = [a for a, b in zip(joints, [-1, *joints]) if a - b > 0.11 or a in (0.0, whole)]
        cuts = [joints[0]]
        for a, b in zip(joints, joints[1:]):
            n = 1 if any(a < e < b for e in corners) else max(1, round((b - a) / 0.42))
            cuts += [a + (b - a) * (i + (g.uniform(-0.12, 0.12) if i < n else 0)) / n for i in range(1, n + 1)]
        for a, b in zip(cuts, cuts[1:]):
            line = lambda lo, hi, every: [lo, lo + 0.017, *np.linspace(lo + 0.017, hi - 0.017, max(1, round((hi - lo) / every)) + 1)[1:-1], hi - 0.017, hi]
            ss = np.array(sorted({round(e, 6) for e in line(a, b, 0.21) + [e + o for e in corners for o in (-0.016, 0, 0.016) if a + 0.02 < e < b - 0.02]}))
            ys = np.array(line(at, at + h, 0.21))
            s, v = np.meshgrid(ss, ys)
            rim = (s == ss[0]) | (s == ss[-1]) | (v == ys[0]) | (v == ys[-1])
            q = np.stack([s * 5, v * 5, 0 * s + at * 7], -1).reshape(-1, 3)
            d = np.where(rim, -deep, g.uniform(-0.005, 0.009) + 0.004 * noise(q, 12).reshape(s.shape))
            xz = spot(s, d)
            t = tint * g.uniform(0.80, 1.16) * vec(1 + g.uniform(-0.05, 0.06), 1, 1 + g.uniform(-0.09, 0.06))
            tones = np.where(rim[..., None], lime * tint / t, (1 + 0.14 * noise(q * 0.7, 13).reshape(s.shape))[..., None] * vec(1, 1, 1))
            if soot:
                tones = tones * soot(xz[..., 0], v, xz[..., 1])
            shift = g.uniform(0, 1, 2)
            uv = np.stack([s / c.k.stone.tile + shift[0], -v / c.k.stone.tile + shift[1]], -1)
            rows, cols = s.shape
            n = np.arange(rows * cols).reshape(rows, cols)
            mid = (a + b) / 2
            i = int(np.clip(np.searchsorted(ends, mid, side="right") - 1, 0, len(long) - 1))
            face = out[i] if not any(a < e < b for e in corners) else sum(out[k] for k, e in enumerate([*corners, 1e9]) if a < ends[k + 1] and b > ends[k])
            c.put("stone", world(f, np.stack([xz[..., 0], v, xz[..., 1]], -1)), np.stack([n[:-1, :-1], n[:-1, 1:], n[1:, 1:], n[1:, :-1]], -1).reshape(-1, 4), uv, t, tones=tones.reshape(-1, 3), up=f.way(face[0], 0, face[1]))
        at, j = at + h, j + 1


def ember(c, f, r, hot):
    """A coal: red in its cracks and at its foot, and grey where the ash lies on it."""
    c.turned("glow", f, [(r * 0.9, 0.0), (r, r * 0.45), (r * 0.72, r * 0.95), (0, r * 1.05)], 5, 0.34, oval=c.r.uniform(0.5, 0.95), tint=vec(0.95, 0.20, 0.035) * hot, tones=[1.0, 0.45, 0.10, 0.05])


def hearth(c):
    """The great hearth and the oven stand against the outer wall between the two windows, as one piece of stone and brick that has
    been mended by three masons. X goes along the wall, from north to south."""
    c.of(SMOKED)
    r, k, g = c.room, c.k, c.r
    f = r.w["east"].f
    at = lambda v: v - r.v0
    # The oven, the pier between, the opening, and the other pier.
    o0, o1, a0, a1, e1 = 1.215, 2.28, 2.70, 4.62, 4.985
    deep, head, bed = 1.22, 1.70, 0.13
    mid = (a0 + a1) / 2
    # --- what is burnt and what is black
    def soot(x, y):
        d = np.hypot((x - mid) / 0.52, (y - 0.42) / 0.46)
        clean = 0.95 * np.exp(-(d**2) * 1.1) * np.clip(0.55 + 1.3 * float(noise(np.array([[x * 4.0, y * 4.0, 2.0]]), 61)[0]), 0.40, 1.15)
        return vec(0.050, 0.046, 0.045) + clean * vec(0.50, 0.41, 0.33)

    back, side = 0.13, 0.10
    w = f.on(0, 0, back)
    bricks(c, w, (a0 + side, a1 - side), (bed, 1.62), 0.0, soot, plain=True)
    # Above the flames the flue draws in, and there is only black.
    for (y0, z0, s0), (y1, z1, s1) in zip(((1.60, back, side), (2.1, back + 0.15, 0.16), (2.75, back + 0.45, 0.35)), ((2.1, back + 0.15, 0.16), (2.75, back + 0.45, 0.35), (3.05, back + 0.5, 0.4))):
        k.tint(k.clay, SOOT * 0.55, 0.0)
        q = lambda x, y, z: f.at(x, y, z)
        k.clay.face([q(a0 + s0, y0, z0), q(a1 - s0, y0, z0), q(a1 - s1, y1, z1), q(a0 + s1, y1, z1)], f.z, [(0, 0)] * 4)
        for s, x0, x1 in ((1, a0 + s0, a0 + s1), (-1, a1 - s0, a1 - s1)):
            out = lambda y: deep - 0.10 if y < 2.0 else deep - 0.22 - 0.30 * (y - 2.08)
            k.clay.face([q(x0, y0, z0), q(x0, y0, out(y0)), q(x1, y1, out(y1)), q(x1, y1, z1)], f.x * s, [(0, 0)] * 4)
    k.clay.face([f.at(a0, 2.9, 0), f.at(a1, 2.9, 0), f.at(a1, 2.9, deep - 0.5), f.at(a0, 2.9, deep - 0.5)], -UP, [(0, 0)] * 4)
    k.clay.face([f.at(a0, 1.70, deep - 0.24), f.at(a1, 1.70, deep - 0.24), f.at(a1, 2.92, deep - 0.50), f.at(a0, 2.92, deep - 0.50)], -f.z, [(0, 0)] * 4)
    # The cheeks, which splay a little.
    for s, x in ((1, a0), (-1, a1)):
        long = deep - back - 0.33
        h = f.on(x + s * side, 0, back, turn=s * (90 - np.degrees(np.arctan2(side - 0.01, long))))
        flue = lambda u, y, s=s: soot(mid + 0.95, y) * (0.5 + 0.4 * np.clip(1 - y / 1.4, 0, 1)) + 0.05 * np.clip(1.1 - y, 0.1, 1)
        bricks(c, h, (-long, 0) if s > 0 else (0, long), (bed, 1.72), 0.0, flue, plain=True)
    k.tint(k.clay, SOOT * 0.5, 0.0)
    for s, x in ((1, a0), (-1, a1)):
        k.clay.face([f.at(x - s * 0.14, 0.0, 0.035), f.at(x + s * (side + 0.07), 0.0, 0.035), f.at(x + s * (side + 0.07), 2.0, 0.035), f.at(x - s * 0.14, 2.0, 0.035)], f.z, [(0, 0)] * 4)
        k.clay.face([f.at(x - s * 0.02, bed - 0.05, back - 0.10), f.at(x - s * 0.02, bed - 0.05, deep - 0.30), f.at(x - s * 0.02, 1.75, deep - 0.30), f.at(x - s * 0.02, 1.75, back - 0.10)], f.x * s, [(0, 0)] * 4)
    # The piers and the stones of the front.
    def warm(x, y, z):
        """Black where the smoke comes out under the timber, and brown with hands and fat beside the opening."""
        d = np.minimum(np.abs(x - a0), np.abs(x - a1))
        aside = np.exp(-(((x - e1) / 0.06) ** 2)) * (0.34 + 0.30 * np.exp(-(y / 0.35) ** 2) + 0.34 * np.clip((y - 1.3) / 0.8, 0, 1))
        aside = aside + np.exp(-(((x - l) / 0.10) ** 2)) * np.clip((y - 1.35) / 0.45, 0, 1) * 0.55
        black = np.exp(-((d / 0.21) ** 2)) * np.clip((y - 0.15) / 1.2, 0.25, 1) * (0.75 + 0.25 * np.clip((deep - z) / 0.1, 0, 1))
        return 1 - np.clip(aside + black * 0.85 + 0.35 * np.clip((y - 1.2) / 0.5, 0, 1) * np.exp(-((d / 0.5) ** 2)), 0, 0.88)[..., None] * vec(0.85, 0.93, 1.0)

    l = o1 + 0.03
    masonry(c, f, [(l, deep), (a0, deep), (a0, deep - 0.34)], (0.0, 1.50), soot=warm)
    masonry(c, f, [(l, 0.0), (l, deep), (a0, deep), (a0, deep - 0.34)], (1.50, head + 0.02), soot=warm)
    masonry(c, f, [(l, 0.0), (l, deep - 0.20)], (head + 0.02, head + 0.40), soot=warm)
    masonry(c, f, [(a1, deep - 0.34), (a1, deep), (e1, deep), (e1, deep - 0.36)], (0.0, head + 0.02), soot=warm)
    k.clay.face([f.at(e1, head, deep - 0.20), f.at(e1, head, 0.0), f.at(e1, head + 0.42, 0.0), f.at(e1, head + 0.42, deep - 0.20)], f.x, [(0, 0)] * 4)
    # Its side towards the room was limed with the walls, thin towards the corner, where the stones come through.
    for lo_, hi_, near_ in ((0.0, head + 0.02, deep), (head + 0.02, head + 0.384, deep), (head + 0.384, head + 0.425, deep - 0.17)):
        ragged = lambda y: 0.050 + 0.030 * noise(np.stack([y * 3.1, 0 * y, 0 * y + 5], -1).reshape(-1, 3), 91).reshape(np.shape(y)) + 0.018 * noise(np.stack([y * 11, 0 * y, 0 * y], -1).reshape(-1, 3), 92).reshape(np.shape(y))
        in_, y_ = np.meshgrid(np.array([0.0, 0.012, 0.035, 0.08, 0.15, 0.25, 0.37, 0.50, 0.64, 0.78, 0.92, 1.0]), np.linspace(lo_, hi_, max(3, round((hi_ - lo_) / 0.055)) + 1))
        x_ = near_ - ragged(y_) - in_ * (near_ - 0.03 - 0.06)
        q = np.stack([x_ * 2.2, y_ * 2.2, 0 * x_ + 7], -1).reshape(-1, 3)
        n_, m_ = noise(q, 94).reshape(x_.shape), noise(q * 4.1, 95).reshape(x_.shape)
        out_ = np.interp(in_, [0, 0.012, 0.08, 0.3], [0.001, 0.0105, 0.0165, 0.020]) + 0.003 * n_
        tone_ = (1 + 0.16 * n_ + 0.07 * m_) * np.interp(in_, [0, 0.012, 0.05], [0.62, 0.84, 1.0]) * (1 - 0.34 * np.exp(-(y_ / 0.40) ** 2)) * (1 - 0.16 * np.exp(-((y_ - 1.05) / 0.3) ** 2))
        fan = np.exp(-(in_ / (0.12 + 0.38 * np.clip((y_ - 0.9) / 1.2, 0, 1))) ** 1.5) * np.clip((y_ - 0.75) / 0.9, 0, 1) * (0.8 + 0.5 * n_)
        smoke_ = np.clip((y_ - 0.95 + 0.30 * n_) / 1.05 + 0.75 * fan, 0, 1.15)
        rub_ = np.exp(-(((y_ - 1.05) / 0.30) ** 2)) * np.clip(0.6 + 0.9 * n_, 0, 1)
        tone_ = tone_[..., None] * (1 - rub_[..., None] * vec(0.24, 0.31, 0.38))
        c.grid("kitlime", world(f, np.stack([e1 + out_, y_, x_], -1)), x_, -y_, tint=vec(0.41, 0.345, 0.26), tones=tone_ * (1 - smoke_[..., None] * vec(0.64, 0.71, 0.78)), up=f.x)
    # On that side hangs what has to be dry: the salt in its box, and the hooks for meat.
    h = f.on(e1 + 0.019, 1.20, 0.50, turn=90)
    oak = WORN * vec(0.33, 0.29, 0.25)
    c.of(SILVER)
    c.plank(h, (-0.105, 0.105), (-0.02, 0.33), (0.0, 0.014), oak, "y", chip=0.004)
    c.plank(h, (-0.105, 0.105), (0.0, 0.165), (0.118, 0.132), oak * 1.1, chip=0.003)
    for s_ in (-1, 1):
        c.plank(h, (s_ * 0.098 - 0.007, s_ * 0.098 + 0.007), (0.0, 0.185), (0.014, 0.118), oak * 0.9, "y", chip=0.002)
    c.plank(h.on(0, 0.226, 0.012, pitch=22), (-0.112, 0.112), (0.0, 0.013), (0.0, 0.142), oak * 1.15, chip=0.003)
    for s_ in (-0.06, 0.06):
        # Its hinges are of leather.
        c.grid("leather", world(h, np.array([[(s_ + d, 0.262, 0.0155) for d in (-0.014, 0.014)], [(s_ + d, 0.238, 0.0165) for d in (-0.014, 0.014)], [(s_ + d, 0.2240, 0.050) for d in (-0.014, 0.014)]])), np.array([[0, 1]]), np.array([[0], [0.5], [1]]), (0.03, 0.06), up=UP + h.z, tint=0.7)
    c.nail(h, 0.0, 0.30, 0.014, 0.008)
    c.plank(h, (-0.44, -0.16), (0.36, 0.41), (0.0, 0.024), oak * 0.9, chip=0.005)
    for dx, kind, long, rad in ((-0.38, "fork", 0.44, 0.03), (-0.29, "skimmer", 0.40, 0.052), (-0.21, "fork", 0.33, 0.03)):
        c.iron([h.at(dx, 0.385, 0.024), h.at(dx, 0.385, 0.046), h.at(dx, 0.400, 0.052)], 0.0032, 4)
        c.ladle(h.at(dx, 0.392, 0.044), long, rad, kind, unit(h.z + h.x * g.uniform(-0.4, 0.4)))
    c.of(None)
    # The bed of the fire, and a kerb of worn slabs.
    x = a0
    while x < a1 - 0.01:
        b = a1 if a1 - x < 0.55 else x + g.uniform(0.38, 0.62)
        k.block(f, (x + 0.004, b - 0.004), (-0.02, bed), (deep - 0.42, deep + 0.16 + g.uniform(-0.012, 0.012)), on_stone(vec(0.082, 0.073, 0.063) * g.uniform(0.75, 1.10)), 0.022, spread=0.05, worn=0.03, skip="db")
        x = b
    s, t = np.meshgrid(np.linspace(0, 1, 25), np.linspace(0, 1, 13))
    px, pz = a0 + 0.02 + (a1 - a0 - 0.04) * s, back + (deep - 0.36 - back) * t
    lump = noise(np.stack([px * 6, pz * 6, 0 * px], -1).reshape(-1, 3), 3).reshape(px.shape)
    pile = np.exp(-(((px - mid) / 0.66) ** 4) - ((pz - 0.62) / 0.24) ** 2)
    y = bed - 0.012 + 0.100 * pile * (1 + 0.7 * lump) + 0.012 * np.clip(lump, 0, 1) + 0.02 * (pz < 0.3)
    c.grid("ash", world(f, np.stack([px, y, pz], -1)), np.abs((s * 2 + 1) % 2 - 1), t, up=UP, tint=vec(0.25, 0.24, 0.232), tones=(0.9 + 0.45 * lump) * (1 - 0.35 * np.clip(noise(np.stack([px * 9, pz * 9, 0 * px + 3], -1).reshape(-1, 3), 8).reshape(px.shape), 0, 1)))
    s, t = np.meshgrid(np.linspace(0, 1, 35), np.linspace(0, 1, 12))
    px = a0 + 0.015 + (a1 - a0 - 0.03) * s
    rim = 0.055 * noise(np.stack([px[0] * 3.1, 0 * px[0], 0 * px[0]], -1), 50) + 0.030 * np.sin(5 * px[0])
    pz = deep - 0.44 + (0.50 + rim[None]) * t
    n1, n2 = (noise(np.stack([px * v, pz * v, 0 * px], -1).reshape(-1, 3), 49).reshape(px.shape) for v in (3.5, 12))
    y = bed + 0.013 - 0.006 * t - 0.022 * t**9 + (0.006 * n1 + 0.004 * n2) * (1 - t**3)
    fat = np.exp(-(((px - mid) / 0.52) ** 4) - ((pz - (deep - 0.27)) / 0.14) ** 2)
    c.grid("ash", world(f, np.stack([px, y, pz], -1)), np.abs((s * 2 + 1) % 2 - 1), t, up=UP, tint=vec(0.20, 0.187, 0.175), tones=((0.80 + 0.60 * n2 + 0.45 * n1) * (1 - 0.42 * t**2))[..., None] * (1 - fat[..., None] * vec(0.72, 0.76, 0.80)))
    k.solid(f, (a0, a1), (0.0, deep + 0.12), (0, 1.0))
    k.solid(f, (a1, e1), (0, deep), (0, 3.0))
    k.solid(f, (o0, a0), (0, deep), (0, 3.0))
    # --- the timber over it: it was the keel of something
    y0 = head
    k.beam(f.at(o1 - 0.10, y0 + 0.17, deep - 0.12), f.at(e1 - 0.014, y0 + 0.17, deep - 0.12), 0.33, 0.34, TIMBER * vec(0.66, 0.62, 0.58), chip=0.022, cut=0.28, spread=0.05)
    # Its lower edge is charcoal, and the smoke has gone up over the face of it.
    s, t = np.meshgrid(np.linspace(0, 1, 17), np.linspace(0, 1, 5))
    px = o1 - 0.06 + (e1 - o1 + 0.03) * s
    black_ = np.exp(-(((px - mid) / 1.02) ** 8)) * (1 - 0.55 * t) ** 0.9 * (1 + 0.5 * noise(np.stack([px * 4, 0 * s, t], -1).reshape(-1, 3), 41).reshape(s.shape))
    p = np.stack([px, y0 + 0.030 + 0.285 * t, deep + 0.0525 + 0 * s], -1)
    p_ = np.stack([px, y0 + 0.030 * t, deep + 0.0525 - 0.035 * (1 - t)], -1)
    for q in (p, p_):
        c.grid("oak", world(f, q), 0.5 * t if q is p_ else t, s, (0.30, e1 - o1), tint=TIMBER * vec(0.72, 0.69, 0.66), tones=1 - 0.88 * np.clip(black_ if q is p else black_[:1] * np.ones((5, 1)), 0, 1), up=f.z)
    for x in (o1 + 0.13, mid - 0.66, mid + 0.31, e1 - 0.17):
        h = f.on(x + g.uniform(-0.03, 0.03), y0 + 0.17 + g.choice([-0.09, 0.08]) + g.uniform(-0.01, 0.01), deep + 0.0530, pitch=90)
        k.tint(k.clay, SOOT * 0.6, 0.1)
        k.lathe(k.clay, h, [(0.012, 0.001), (0, 0.001)], 9)
    for x in (a0 + 0.02, mid - 0.25, a1 - 0.45):
        # Iron cramps, where it split.
        c.iron([f.at(x, y0 + 0.09, deep + 0.050), f.at(x + 0.01, y0 + 0.18, deep + 0.051), f.at(x + 0.02, y0 + 0.28, deep + 0.050)], 0.018, 4, oval=0.3, side=f.x)
    c.top(f, (o1 - 0.14, e1 - 0.02), (deep - 0.30, deep + 0.10), y0 + 0.385, 0.045, 1, vec(0.52, 0.38, 0.25), fine=0.09)
    shelf = y0 + 0.386
    # --- the hood
    s, t = np.meshgrid(np.linspace(0, 1, 15), np.linspace(0, 1, 7))
    lo, hi = shelf - 0.02, r.high + 0.02
    x0, x1 = o1 + 0.010 + 0.09 * t, e1 - 0.02 - 0.10 * t
    px = x0 + (x1 - x0) * s
    bulge = noise(np.stack([px * 2, t * 3, 0 * s], -1).reshape(-1, 3), 9).reshape(s.shape)
    pz = deep - 0.19 - 0.30 * t + 0.012 * bulge
    p = np.stack([px, lo + (hi - lo) * t, pz], -1)
    lick = np.exp(-(((px - mid) / 1.05) ** 4)) * (1 - 0.35 * t) * (0.8 + 0.4 * bulge)
    tone = (0.86 + 0.10 * bulge)[..., None] * (1 - np.clip(0.52 + 0.75 * lick + 0.16 * t + 0.12 * bulge, 0, 0.95)[..., None] * vec(0.90, 0.95, 1.0))
    c.grid("kitlime", world(f, p), s, t, (x1[0, 0] - x0[0, 0], lo - hi), tint=vec(0.60, 0.50, 0.37), tones=tone, up=f.z)
    for x, way, col in ((x0, -1, 0), (x1, 1, -1)):
        d_, t_ = np.meshgrid(np.linspace(0, 1, 8), np.linspace(0, 1, 13))
        row = lambda e: np.interp(t_, np.linspace(0, 1, 7), e)
        n_ = noise(np.stack([d_ * 3, t_ * 4, 0 * d_ + way * 7], -1).reshape(-1, 3), 43).reshape(d_.shape)
        q = np.stack([row(x[:, 0]) + way * 0.010 * n_ * np.sin(pi * d_), row(p[:, 0, 1]), d_ * row(p[:, col, 2])], -1)
        tone_ = (1 + 0.07 * n_) * (1 - 0.45 * t_)
        c.grid("kitlime", world(f, q), d_, t_, (0.9, lo - hi), tint=vec(0.34, 0.285, 0.215), tones=tone_[..., None] * (1 - np.clip(0.35 + 0.55 * t_ + 0.35 * n_ + 0.25 * d_, 0, 0.93)[..., None] * vec(0.90, 0.94, 1.0)), up=f.x * way)
    # --- the oven
    ox, sill, wide, rise = (o0 + o1) / 2 + 0.01, 0.84, 0.27, 0.235
    arch = lambda x: sill + rise + np.sqrt(np.maximum(0.0, 1 - ((x - ox) / wide) ** 2)) * 0.17
    low = lambda x: 0.40 + np.sqrt(np.maximum(0.0, 1 - ((x - ox) / 0.33) ** 2)) * 0.19

    def hole(y):
        """How wide the front is open at a height: the mouth, or the arch below it, with the bricks that stand round them."""
        for half, foot, up, low_ in ((wide, sill + rise, 0.17, sill - 0.075), (0.33, 0.40, 0.19, 0.0)):
            if low_ <= y < foot:
                return ox - half - 0.085, ox + half + 0.085
            if foot <= y < foot + up + 0.085:
                d = (half + 0.085) * np.sqrt(1 - ((y - foot) / (up + 0.085)) ** 2) - 0.012
                return ox - d, ox + d

    def black(x, y):
        """What the smoke of the mouth has done: black over the arch, and up over the edge in tongues."""
        n = float(noise(np.array([[x * 7.5, y * 2.2, 4.0]]), 73)[0]) + 0.6 * float(noise(np.array([[x * 21, y * 7, 9.0]]), 73)[0])
        t = np.clip((y - 0.94) / 0.20, 0, 1) * np.exp(-((abs(x - ox) / (0.34 + 0.40 * max(y - 1.1, 0))) ** 3)) * (1 - 0.10 * np.clip((y - 1.30) / 0.25, 0, 1)) * 1.15
        return 1 - np.clip(t * (1.02 + 0.55 * n), 0, 0.88) * vec(0.95, 1, 1.03)

    front = f.on(0, 0, deep)
    daub = vec(0.430, 0.360, 0.270)
    bricks(c, front, (o0, o1 + 0.03), (0.0, 1.56), 0.0, black, hole, tint=vec(1.38, 1.32, 1.27))
    bricks(c, f.on(o0, 0, 0, turn=-90), (0.0, deep), (0.0, 1.56), 0.0, tint=vec(0.80, 0.75, 0.70), plain=True)
    k.tint(k.clay, vec(0.07, 0.058, 0.046), 0.0)
    for a, b in ((o0 + 0.006, ox - 0.42), (ox + 0.42, o1 + 0.05)):
        k.clay.face([f.at(a, 0, deep - 0.016), f.at(b, 0, deep - 0.016), f.at(b, 1.555, deep - 0.016), f.at(a, 1.555, deep - 0.016)], f.z, [(0, 0)] * 4)
    k.clay.face([f.at(o0 + 0.016, 0, 0.0), f.at(o0 + 0.016, 0, deep - 0.006), f.at(o0 + 0.016, 1.555, deep - 0.006), f.at(o0 + 0.016, 1.555, 0.0)], -f.x, [(0, 0)] * 4)
    k.clay.face([f.at(o0, 1.54, deep - 0.008), f.at(o1 + 0.03, 1.54, deep - 0.008), f.at(o1 + 0.03, 1.562, deep - 0.008), f.at(o0, 1.562, deep - 0.008)], f.z, [(0, 0)] * 4)
    for half, foot, up, top_ in ((wide, sill + rise, 0.17, 1.555), (0.33, 0.40, 0.19, sill - 0.04)):
        e = np.linspace(pi, 0, 13)
        curve = [(ox - 0.43, foot - 0.03), *((ox + (half + 0.07) * cos(t), foot + (up + 0.07) * sin(t)) for t in e), (ox + 0.43, foot - 0.03)]
        for (xa, ya), (xb, yb) in zip(curve, curve[1:]):
            k.clay.face([f.at(xa, ya, deep - 0.0155), f.at(xb, yb, deep - 0.0155), f.at(xb, top_, deep - 0.0155), f.at(xa, top_, deep - 0.0155)], f.z, [(0, 0)] * 4)
    for y0_, y1_ in ((sill + rise + 0.17 + 0.05, 1.555), (0.40 + 0.19 + 0.05, sill - 0.03)):
        k.clay.face([f.at(ox - 0.43, y0_, deep - 0.0165), f.at(ox + 0.43, y0_, deep - 0.0165), f.at(ox + 0.43, y1_, deep - 0.0165), f.at(ox - 0.43, y1_, deep - 0.0165)], f.z, [(0, 0)] * 4)
    # Its two arches, of bricks on edge.
    for half, foot, up, count, hot in ((wide, sill + rise, 0.17, 11, True), (0.33, 0.40, 0.19, 12, False)):
        e = np.linspace(pi, 0, 13)
        k.tint(k.clay, vec(0.07, 0.058, 0.046) * (0.35 if hot else 1), 0.0)
        for a, b in zip(e, e[1:]):
            for d0, d1, z_ in ((0.003, 0.084, 0.003), (0.080, 0.150, -0.006)):
                k.tint(k.clay, vec(0.07, 0.058, 0.046) * (0.35 if hot else 1) if d0 < 0.05 else vec(0.150, 0.125, 0.095) * (0.40 if hot else 0.85), 0.0)
                k.clay.face([f.at(ox + (half + d) * cos(t), foot + (up + d) * sin(t), deep + z_) for t, d in ((a, d0), (b, d0), (b, d1), (a, d1))], f.z, [(0, 0)] * 4)
        for side in (-1, 1):
            base = sill if hot else 0.0
            for lo_, hi_ in zip(np.linspace(base, foot, 5), np.linspace(base, foot, 5)[1:]):
                for d0, d1, z_ in ((0.003, 0.084, -0.002), (0.080, 0.145, -0.006)):
                    k.tint(k.clay, vec(0.07, 0.058, 0.046) * (0.35 if hot else 1) if d0 < 0.05 else vec(0.150, 0.125, 0.095) * (0.60 if hot else 0.85), 0.0)
                    k.clay.face([f.at(ox + side * (half + d), y_, deep + z_) for d, y_ in ((d0, lo_), (d1, lo_), (d1, hi_), (d0, hi_))], f.z, [(0, 0)] * 4)
        for j in range(count):
            a, b = (pi - pi * (j + e) / count for e in (0.03, 0.97))
            ring = [(ox + (half + d) * cos(t), foot + (up + d) * sin(t)) for t, d in ((a, 0.0), (b, 0.0), (b, 0.085), (a, 0.085))]
            t = g.uniform(0.7, 1.15) * (0.30 if hot else 0.95)
            z = deep + g.uniform(0.008, 0.016)
            left, over = SHEETS["brick"][1][0] + 128 * int(g.integers(4)), SHEETS["brick"][1][1] + 64 * int(g.integers(4))
            uv = np.array([(left + 6, over + 6), (left + 6, over + 58), (left + 50, over + 58), (left + 50, over + 6)]) / 1024
            q = [f.at(*e, z) for e in ring] + [f.at(*e, deep - 0.12) for e in ring]
            c.put("brick", q, [(0, 1, 2, 3)], np.concatenate([uv, uv]), t, up=f.z)
            c.put("brick", q, [(0, 1, 5, 4)], np.concatenate([uv, uv]), t * 0.6, up=f.at(ox, foot, 0) - f.at(*ring[0], 0))
    for s in (-1, 1):
        for y0_, y1_, half in ((sill, sill + rise, wide), (0.0, 0.40, 0.33)):
            n = max(1, round((y1_ - y0_) / 0.068))
            for j in range(n):
                lo_, hi_ = (y0_ + (y1_ - y0_) * (j + e) / n for e in (0, 1))
                a, b = sorted((ox + s * half, ox + s * (half + 0.085)))
                if half == wide or abs(s * (half + 0.085)) > 0:
                    brick(c, front, (a + 0.003, b - 0.003), (lo_ + 0.004, hi_ - 0.004), 0.004, g.uniform(0.7, 1.15) * (0.55 if half == wide else 1), None)
    # Its mouth: the sill, the throat and the vault behind it, where the embers were raked out an hour ago.
    k.block(f, (ox - wide - 0.10, ox + wide + 0.10), (sill - 0.075, sill), (deep - 0.45, deep + 0.10), on_stone(vec(0.085, 0.070, 0.056)), 0.014, worn=0.02, spread=0.03)
    vault = lambda half, foot, up, z0, z1, tint, top: [
        c.grid("stone", world(f, np.array([[(ox + half * cos(t), foot + up * sin(t), z) for t in np.linspace(pi, 0, 9)] for z in (z0, (z0 + z1) / 2, z1)])), np.linspace(0, 1, 9)[None], np.array([[0], [0.5], [1]]), (half * 3, z0 - z1), tint=tint, up=-UP),
        *[c.grid("stone", world(f, np.array([[(ox + s * half, y, z) for y in (top, foot)] for z in (z0, (z0 + z1) / 2, z1)])), np.array([[0, 1]]), np.array([[0], [0.5], [1]]), (foot - top, z0 - z1), tint=tint, up=f.x * -s) for s in (-1, 1)],
        c.put("clay", [f.at(ox + half * cos(t), foot + up * sin(t), z1) for t in np.linspace(pi, 0, 9)] + [f.at(ox + half, top, z1), f.at(ox - half, top, z1)], [(0, j, j + 1) for j in range(1, 10)], np.zeros((11, 2)), SOOT * 0.7, up=f.z)]
    a_ = np.linspace(0, 1, 13)
    jamb = np.array([(-wide, sill), (-wide, sill + rise), *((wide * cos(t), sill + rise + 0.17 * sin(t)) for t in np.linspace(pi, 0, 9)), (wide, sill + rise), (wide, sill)])
    rows = []
    for z_, half, up, much in ((deep, wide, 0.0, 0.0), (deep - 0.125, wide, 0.0, 0.0), (deep - 0.19, 0.38, 0.44, 0.75), (0.80, 0.45, 0.47, 1.0), (0.55, 0.47, 0.48, 1.0), (0.34, 0.41, 0.43, 1.0), (0.20, 0.25, 0.30, 1.0), (0.15, 0.06, 0.08, 1.0), (0.149, 0.0, 0.0, 1.0)):
        dome = np.stack([half * np.cos(pi - pi * a_), sill + up * np.sin(pi * a_) ** 0.75], 1)
        q = jamb * (1 - much) + dome * much
        rows.append([(ox + x_, y_, z_) for x_, y_ in q])
    rows = np.array(rows)
    soft_ = noise(rows.reshape(-1, 3) * 6, 57).reshape(rows.shape[:2])
    c.grid("stone", world(f, rows), a_[None] * 4, np.linspace(0, 3, len(rows))[:, None], tint=vec(0.022, 0.018, 0.016), tones=(0.9 + 0.5 * soft_) * np.array([0.7, 0.7, 1, 1.3, 1.5, 1.5, 1.3, 1.2, 1.2])[:, None], up=-UP)
    vault(0.33, 0.40, 0.19, deep, 0.45, vec(0.16, 0.085, 0.06), 0.0)
    k.tint(k.clay, vec(0.06, 0.05, 0.042), 0.0)
    s, t = np.meshgrid(np.linspace(-1, 1, 17), np.linspace(0, 1, 13))
    px, pz = ox + 0.46 * s, 0.15 + (deep - 0.37 - 0.15) * t
    lump = noise(np.stack([px * 11, pz * 11, 0 * px], -1).reshape(-1, 3), 23).reshape(s.shape)
    rake = lambda x_, z_: np.exp(-(((z_ - 0.40) / 0.17) ** 2) - ((x_ - ox + 0.14) / 0.19) ** 2)
    c.grid("ash", world(f, np.stack([px, sill + 0.002 + 0.045 * rake(px, pz) * (1 + 0.5 * lump) + 0.005 * lump - 0.016 * np.clip((t - 0.75) / 0.12, 0, 1), pz], -1)), np.abs(s) * 0.5, t, up=UP, tint=vec(0.075, 0.069, 0.065), tones=(0.8 + 0.7 * lump) * (1 - 0.6 * rake(px, pz)))
    for _ in range(46):
        # What was raked out of the fire, to one side.
        x, z = ox - 0.14 + g.normal(0, 0.095), 0.40 + g.normal(0, 0.080)
        ember(c, f.on(x, sill - 0.010 + 0.045 * rake(x, z), z), g.uniform(0.008, 0.019), rake(x, z) * g.uniform(0.0, 1.0) ** 1.3)
    k.light(f.at(ox, sill + 0.15, 0.56), 0.10, 150_000, True)
    # Its shoulder is clay over the bricks, and warm: what has to rise stands on it.
    top = 1.56
    s, t = np.meshgrid(np.linspace(0, 1, 13), np.linspace(0, 1, 11))
    px, pz = o0 + (o1 - 0.04 - o0) * s, deep - deep * t
    lump = noise(np.stack([px * 3, pz * 3, 0 * px], -1).reshape(-1, 3), 19).reshape(s.shape)
    y = top + 0.05 * np.sin(pi * np.clip(t * 1.3, 0, 1)) ** 0.6 + 0.008 * lump - 0.03 * (s < 0.01) - 0.01 * (t < 0.01)
    c.grid("kitlime", world(f, np.stack([px, y, pz], -1)), s, t, (1.0, 1.1), tint=vec(0.40, 0.31, 0.21), tones=0.9 + 0.2 * lump, up=UP)
    a_, s_ = np.meshgrid(np.linspace(-0.35, pi / 2, 6), np.linspace(0, 1, 15), indexing="ij")
    for x_, z_, way in ((o0 + (o1 + 0.02 - o0) * s_, 0 * s_ + deep, f.z), (0 * s_ + o0, deep * (1 - s_), -f.x)):
        n_ = noise(np.stack([x_ * 7, z_ * 7, a_ * 0.6], -1).reshape(-1, 3), 45).reshape(a_.shape)
        over = (0.020 + 0.012 * n_) * np.cos(a_) - 0.05 * np.clip(a_ - 1.0, 0, 1)
        high_ = top - 0.045 + 0.055 * np.sin(a_) + 0.010 * n_
        q = world(f, np.stack([x_, high_, z_], -1)) + way * over[..., None]
        c.grid("kitlime", q, s_, a_ / 3, (1.1, 0.2), tint=daub, tones=(0.92 + 0.25 * n_) * (1 - 0.35 * (a_ < -0.1)), up=way + UP)
    # The split wood that waits below it.
    for j in range(13):
        x, y = ox - 0.25 + 0.125 * (j % 5) + (0.06 if j // 5 == 1 else 0), 0.062 + 0.108 * (j // 5)
        if abs(x - ox) < 0.30 and y < low(x) - 0.06:
            c.billet(f.at(x, y, deep - 0.05 + g.uniform(-0.05, 0.03)), f.at(x + g.uniform(-0.02, 0.02), y, 0.5), g.uniform(0.050, 0.060), 0.85)
    # Its door is of oak, black on the side that looks at the fire, and leans beside the mouth.
    d = f.on(ox + 0.36, 0.0, deep + 0.11, pitch=-8, turn=6)
    rim = lambda x: 0.33 + 0.105 * np.sqrt(max(0.0, 1 - (x / 0.25) ** 2))
    for a, b in ((-0.245, -0.085), (-0.082, 0.09), (0.093, 0.245)):
        e = np.linspace(a, b, 4)
        ring = [(a, 0.0), (b, 0.0), *((x, rim(x)) for x in e[::-1])]
        uv, tint = c.lay("oak", np.array([x for x, _ in ring]), np.array([-y for _, y in ring]), (1, 1)), vec(0.115, 0.080, 0.052) * g.uniform(0.8, 1.15)
        for z, way in ((0.0, -1), (0.034, 1)):
            c.put("oak", [d.at(x, y, z) for x, y in ring], [(0, j, j + 1) for j in range(1, len(ring) - 1)], uv, tint, tones=[1.0, 1.0] + [0.45] * 4, up=d.z * way)
        c.grid("oak", np.array([[d.at(x, y, z) for x, y in ring + ring[:1]] for z in (0.0, 0.034)]), np.array([[0.0], [0.034]]), np.linspace(0, 1, len(ring) + 1)[None], tint=tint * 0.8)
    for y in (0.085, 0.265):
        c.plank(d, (-0.20, 0.20), (y - 0.022, y + 0.022), (0.034, 0.052), WORN * 0.42, chip=0.004)
    c.iron(world(d, bent([(-0.055, 0.175, 0.03), (-0.05, 0.175, 0.075), (0.05, 0.175, 0.075), (0.055, 0.175, 0.03)], 2)), 0.0075, 5)
    return dict(f=f, a0=a0, a1=a1, mid=mid, deep=deep, bed=bed, head=head, shelf=shelf, o0=o0, o1=o1, ox=ox, top=top, e1=e1)


def fire(c, h):
    """What burns, what hangs over it, and what one works it with."""
    r, k, g = c.room, c.k, c.r
    f, mid, bed, deep = h["f"], h["mid"], h["bed"], h["deep"]
    z = 0.58
    # Under the logs the bed is red, and round that it is only warm: white ash, and coals that have gone out in it.
    s, t = np.meshgrid(np.linspace(-1, 1, 33), np.linspace(-1, 1, 10))
    px, pz = mid + 0.62 * s, z - 0.03 + 0.15 * t
    q = np.stack([px, 0 * px, pz], -1).reshape(-1, 3)
    near = np.clip(1.25 - np.hypot(s * 1.05, t), 0, 1)
    hot = np.clip(0.40 * near + 0.95 * noise(q * 13, 24).reshape(s.shape) + 0.55 * noise(q * 31, 25).reshape(s.shape) - 0.12, 0, 1) ** 1.7 * np.clip(near * 1.8 - 0.25, 0, 1)
    lump = noise(q * 17, 26).reshape(s.shape)
    c.grid("glow", world(f, np.stack([px, bed - 0.045 + 0.100 * np.clip(near * 1.6, 0, 1) + 0.020 * lump + 0.010 * np.sin(px * 91) * np.sin(pz * 83) - 0.030 * np.clip(t - 0.35, 0, 1), pz], -1)), s, t, up=UP, tones=vec(0.030, 0.026, 0.023) * (0.9 + 0.9 * lump[..., None]) * (1 - hot[..., None]) + hot[..., None] * vec(0.52, 0.070, 0.009) + (hot[..., None] ** 3) * vec(0.30, 0.11, 0.015))
    a_, d_ = np.meshgrid(np.linspace(0, 2 * pi, 33), np.array([1.0, 0.86, 0.68, 0.46, 0.2, 0.0]))
    n_ = noise(np.stack([np.cos(a_) * d_ * 2.6, np.sin(a_) * d_ * 1.6, 0 * a_ + 3], -1).reshape(-1, 3), 48).reshape(a_.shape)
    n_[:, -1] = n_[:, 0]
    rr = d_ * (1 + 0.16 * n_)
    c.grid("ash", world(f, np.stack([mid + 0.80 * rr * np.cos(a_), bed + np.where(d_ == 1, -0.006, 0.004 + 0.030 * (1 - d_**2) * (1 + 0.5 * n_)), z + 0.06 + 0.36 * rr * np.sin(a_)], -1)), 0.5 + 0.45 * d_ * np.cos(a_), 0.5 + 0.45 * d_ * np.sin(a_), up=UP,
           tint=vec(0.30, 0.29, 0.282), tones=(0.80 + 0.60 * n_) * np.interp(d_, [0.3, 0.62, 0.86, 1.0], [0.22, 0.55, 1.0, 0.62]))
    for j in range(400):
        # Most lie along the front, where the log breaks up and they roll out into the ash.
        x = mid + g.normal(0, 0.24)
        dz = g.normal(0.205, 0.040) if j % 3 else g.normal(0.05, 0.11)
        if abs(x - mid) < 0.74:
            near = np.exp(-(((x - mid) / 0.40) ** 2) - ((dz - 0.10) / 0.115) ** 2)
            r_ = 0.007 + 0.024 * g.random() ** 2.2
            ember(c, f.on(x, bed - 0.35 * r_ + 0.056 * np.exp(-(((x - mid) / 0.66) ** 4) - ((dz - 0.04) / 0.24) ** 2), z + dz, turn=g.uniform(0, 360), roll=g.uniform(-25, 25)), r_, near * g.uniform(0.05, 1.30) ** 1.25)
    # The logs on their dogs: burnt in the middle, still wood at the ends. The flames come up between the one behind and those before.
    for x0, x1, y, dz, rr, kind in ((-0.70, 0.66, 0.185, -0.17, 0.092, "bark"), (-0.58, 0.58, 0.165, 0.125, 0.066, "bark"), (-0.66, 0.30, 0.285, 0.075, 0.050, "bark"), (-0.16, 0.66, 0.290, 0.060, 0.046, "bark")):
        a, b = f.at(mid + x0, bed + y, z + dz), f.at(mid + x1, bed + y + g.uniform(-0.02, 0.04), z + dz + g.uniform(-0.04, 0.03))
        x = unit(np.cross(b - a, UP))
        n, rows = 9, 9
        ts = np.linspace(0, 1, rows)
        p = a + (b - a) * ts[:, None]
        e = np.linspace(0, 2 * pi, n + 1)
        lump = 1 + 0.10 * noise(np.stack([np.cos(e) * 2, 0 * e + y * 50, np.sin(e) * 2], 1), 4)
        lump[-1] = lump[0]
        burnt = np.clip(1.30 - np.abs((ts - 0.5) * 2) ** 3 * 1.0, 0, 1)
        ring = p[:, None] + rr * (1 - 0.27 * burnt)[:, None, None] * lump[None, :, None] * (np.cos(e)[:, None] * x + np.sin(e)[:, None] * UP)
        tone = np.broadcast_to((1 - 0.86 * burnt)[:, None], ring.shape[:2])
        # In the middle it is coal: black and grey, and red in its cracks and where it looks down at the bed.
        ts2, e2 = np.linspace(0.13, 0.87, 13), np.linspace(0, 2 * pi, 11)
        q = a + (b - a) * ts2[:, None, None] + rr * ((0.72 + 0.16 * np.abs(ts2 * 2 - 1) ** 2) * (1 + 0.09 * np.sin(ts2 * 61 + y * 90)))[:, None, None] * (np.cos(e2)[:, None] * x + np.sin(e2)[:, None] * UP)
        n1, n2 = (noise(q.reshape(-1, 3) * v, 27).reshape(q.shape[:2]) for v in (6, 21))
        low = np.clip(-0.15 - 0.9 * np.sin(e2), 0, 1)[None] * np.clip(1 - np.abs(ts2 - 0.5) * 2.6, 0, 1)[:, None]
        hot = np.clip(low * np.clip(0.30 + 1.3 * n1 + 1.2 * n2, 0, 1.2) + 0.5 * np.clip(0.16 - np.abs(n2), 0, 1) * 4 * (0.12 + low), 0, 1)[..., None]
        hot[:, -1] = hot[:, 0]
        ash = np.clip(np.sin(e2) * 1.5 - 0.35 + 1.1 * n1 + 0.6 * n2, 0, 1)[..., None]
        ends = np.clip((0.37 - np.abs(ts2 - 0.5)) * 9, 0, 1)[:, None, None]
        c.grid("bark", q, np.abs((e2 / (2 * pi) * 2 + 1) % 2 - 1)[None], ts2[:, None], tones=(0.10 + 0.08 * n2[..., None]) * (1 - ash * 0.85 * ends) + ash**2 * ends * vec(0.62, 0.64, 0.68))
        under = e2[5:11]
        q2 = q[2:11, 5:11] + 0.004 * (np.cos(under)[:, None] * x + np.sin(under)[:, None] * UP)
        c.grid("glow", q2, 0 * n1[2:11, 5:11], 0 * n1[2:11, 5:11], tones=vec(0.010, 0.008, 0.007) * (1 - hot[2:11, 5:11]) + hot[2:11, 5:11] * vec(1.0, 0.17, 0.025) + hot[2:11, 5:11] ** 3 * vec(0.5, 0.35, 0.05))
        for part in (slice(0, 3), slice(-3, None)):
            # It is torn where it stops, and black there.
            own = ring[part].copy()
            last = -1 if part.start == 0 else 0
            own[last] += unit(b - a) * (0.05 * np.sin(e * 3 + y * 40) + 0.03 * np.sin(e * 2))[:, None] * np.where(np.arange(n + 1) % n == 0, 0.5, 1)[:, None]
            own[last, -1] = own[last, 0]
            dark = np.array([0.42, 0.20, 0.05])[:: (1 if part.start == 0 else -1), None]
            c.grid(kind, own, np.broadcast_to(np.abs((e / (2 * pi) * 2 + 1) % 2 - 1), own.shape[:2]), np.broadcast_to(ts[part][:, None], own.shape[:2]), tones=np.broadcast_to(dark, own.shape[:2]))
        for q, way in ((a, a - b), (b, b - a)):
            m = HOUSE.on()
            way = unit(way)
            m.o, m.y, m.x = q, way, x
            m.z = np.cross(m.x, m.y)
            c.turned("endgrain", m, [(rr, 0), (0, 0.001)], n, top=True, tint=0.22, turn=0.0)
    a_, d_ = np.meshgrid(np.linspace(0, 2 * pi, 25), np.array([1.0, 0.82, 0.60, 0.36, 0.14, 0.0]), indexing="xy")
    for x_, z_, wide, high in ((mid - 0.60, 0.50, 0.27, 0.12),):
        # A heap of ash, raked to the side for the lye.
        n_ = noise(np.stack([np.cos(a_) * d_ * 1.5 + x_, np.sin(a_) * d_ * 1.5, 0 * a_], -1).reshape(-1, 3), 47).reshape(a_.shape)
        n_[:, -1] = n_[:, 0]
        rr = wide * d_ * (1 + 0.22 * n_)
        y_ = bed + np.where(d_ == 1, -0.006, 0.002 + high * (1 - d_) ** 0.8 * (1 + 0.4 * n_))
        c.grid("ash", world(f, np.stack([x_ + rr * np.cos(a_), y_, z_ + 0.62 * rr * np.sin(a_)], -1)), 0.5 + 0.45 * d_ * np.cos(a_), 0.5 + 0.45 * d_ * np.sin(a_), up=UP, tint=vec(0.70, 0.67, 0.63), tones=(0.85 + 0.25 * n_) * np.interp(d_, [0.6, 1.0], [1.0, 0.85]))
    for s in (-1, 1):
        x = mid + s * 0.44
        c.iron([f.at(x, bed + 0.10, 0.34), f.at(x, bed + 0.105, 0.60), f.at(x, bed + 0.10, deep - 0.31)], 0.013, 6)
        c.iron([f.at(x, bed, 0.34), f.at(x, bed + 0.10, 0.34)], 0.013, 6)
        foot = deep - 0.31
        c.iron([f.at(x, bed + 0.03, foot), f.at(x, bed + 0.44, foot), f.at(x, bed + 0.58, foot)], [0.016, 0.013, 0.011], 7)
        for q in (-1, 1):
            c.iron(world(f, bent([(x, bed + 0.10, foot), (x + q * 0.06, bed + 0.09, foot + 0.02), (x + q * 0.10, bed + 0.0, foot + 0.03)], 2)), 0.011, 6)
        # The hooks for the spit.
        for y in (0.30, 0.44):
            c.iron(world(f, bent([(x, bed + y, foot), (x, bed + y - 0.02, foot + 0.035), (x, bed + y + 0.015, foot + 0.055), (x, bed + y + 0.04, foot + 0.050)], 2)), 0.0065, 5)
        c.turned("iron", f.on(x, bed + 0.58, foot), [(0.010, 0), (0.021, 0.012), (0.021, 0.028), (0.008, 0.042), (0, 0.044)], 9, tint=DARK * 2.6, shine=0.6)
    # `blaze` spreads its flames from west to east, and this hearth goes from north to south, so the fire is laid in small heaps beside each other.
    flames = ((-0.43, 0.12, 0.36, 0.08, -0.04, 1.9), (-0.30, 0.13, 0.58, 0.08, -0.02, 4.9), (-0.17, 0.15, 0.80, 0.08, -0.03, 6.5), (-0.03, 0.17, 0.96, 0.08, -0.02, 9.3), (0.11, 0.15, 0.78, 0.08, -0.03, 11.0), (0.25, 0.13, 0.56, 0.08, -0.02, 13.8),
              (0.38, 0.12, 0.38, 0.08, -0.04, 2.2), (-0.20, 0.05, 0.30, 0.19, 0.115, 5.0), (0.06, 0.05, 0.26, 0.19, 0.110, 9.45))
    for x, wide, high, up, dz, t in flames:
        at = f.at(mid + x, bed + up, z + dz)
        k.fires.append((at, wide, high))
        k.blaze(at, wide, high, t=t)
    k.light(f.at(mid, bed + 0.50, z + 0.20), 0.32, 13_000_000, True)
    # --- the spit with a loin of pork and two hens on it, and the pan that takes what drips
    y, sz = bed + 0.318, deep - 0.31 + 0.030
    c.iron([f.at(mid - 0.72, y, sz), f.at(mid + 0.80, y, sz)], 0.0075, 6)
    c.iron(world(f, [(mid + 0.80, y, sz), (mid + 0.83, y, sz), (mid + 0.83, y + 0.13, sz + 0.03), (mid + 0.93, y + 0.13, sz + 0.03)]), 0.0075, 6)
    a = np.linspace(0, 2 * pi, 14)
    rows = []
    for t, s in ((0, 0.45), (0.04, 0.80), (0.16, 1.0), (0.34, 0.95), (0.52, 1.03), (0.72, 0.97), (0.90, 0.86), (0.97, 0.66), (1.0, 0.35)):
        lump = 1 + 0.10 * noise(np.stack([np.cos(a) * 1.8, 0 * a + t * 6, np.sin(a) * 1.8], 1), 31)
        lump[-1] = lump[0]
        rows.append(np.stack([np.full_like(a, mid - 0.40 + 0.40 * t), y + 0.072 * s * lump * np.cos(a), sz + 0.086 * s * lump * np.sin(a)], 1))
    c.loft("roast", f, rows, tint=vec(0.66, 0.66, 0.68), shine=0.9)
    for t in (0.2, 0.4, 0.6, 0.8):
        c.rope([f.at(mid - 0.40 + 0.40 * t, y + 0.078 * cos(e), sz + 0.092 * sin(e)) for e in np.linspace(0, 2 * pi, 11)], 0.0022, 0, 4, tint=0.6)
    for x in (mid + 0.05, mid + 0.30):
        c.fowl(f.on(x, y - 0.062, sz, roll=0), 0.21, vec(0.74, 0.74, 0.76), "roast")
    pan = f.on(mid - 0.02, bed + 0.02, deep - 0.235)
    for dx, dz, lx, lz in ((0, 0, 0.44, 0.10),):
        q = lambda a, b, y_: (a * lx, y_, b * lz)
        ring = lambda s, y_: [q(a * s, b * s, y_) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1))]
        c.loft("iron", pan, [ring(0.90, 0.0), ring(1.0, 0.055), ring(1.02, 0.055), ring(0.97, 0.052), ring(0.89, 0.008)], caps=True, tint=DARK * 1.6, flat=False)
        u_, v_ = np.meshgrid(np.linspace(-0.94, 0.94, 23), np.linspace(-0.94, 0.94, 7))
        n_ = noise(np.stack([u_ * 4.4, v_ * 1.6, 0 * u_ + 2], -1).reshape(-1, 3), 57).reshape(u_.shape)
        rim = np.clip((np.maximum(np.abs(u_) * lx + lz - lx, np.abs(v_) * lz) / lz - 0.62) / 0.3, 0, 1)
        c.grid("clay", world(pan, np.stack([u_ * lx, 0 * u_ + 0.026, v_ * lz], -1)), 0 * u_, 0 * u_, up=UP, tint=1.0, tones=((0.9 + 0.9 * np.clip(n_, -0.6, 1)) * (1 - 0.75 * rim))[..., None] * vec(0.030, 0.0135, 0.0055), shine=0.45)
    for s in (-1, 1):
        c.iron(world(pan, bent([(s * 0.44, 0.05, -0.03), (s * 0.50, 0.07, -0.02), (s * 0.50, 0.07, 0.02), (s * 0.44, 0.05, 0.03)], 2)), 0.006, 5)
    # --- the crane with its two kettles on hooks that one can set higher and lower
    px, pz = h["a1"] - 0.16, 0.34
    c.iron([f.at(px + 0.003 * sin(9 * y_), y_, pz + 0.003 * cos(7 * y_)) for y_ in np.linspace(bed, 1.62, 9)], [0.026, 0.023, 0.025, 0.022, 0.025, 0.023, 0.026, 0.023, 0.025], 4, flat=True)
    for y_ in (0.34, 1.57):
        # The eyes that it turns in.
        c.iron([f.at(px + 0.030 * cos(e), y_, pz + 0.030 * sin(e)) for e in np.linspace(0, 2 * pi, 9)], 0.009, 4, ends=False)
        c.iron([f.at(px + 0.028, y_, pz), f.at(px + 0.17, y_, pz - 0.02)], 0.016, 4)
    arm = [(px, 1.48, pz), (mid + 0.30, 1.50, pz + 0.16), (mid - 0.62, 1.50, pz + 0.30)]
    c.iron(world(f, [tuple(np.array([np.interp(e, [0, 0.5, 1], [q[i] for q in arm]) for i in range(3)]) + vec(0, 0.004 * sin(23 * e), 0)) for e in np.linspace(0, 1, 9)]), [0.027, 0.025, 0.026, 0.023, 0.024, 0.022, 0.022, 0.019, 0.018], 4, flat=True)
    c.iron([f.at(px, 1.02, pz), f.at((px + mid + 0.20) / 2, 1.235, pz + 0.09), f.at(mid + 0.20, 1.49, pz + 0.17)], [0.014, 0.012, 0.013], 4, flat=True)
    c.iron(world(f, bent([(mid - 0.62, 1.50, pz + 0.30), (mid - 0.66, 1.52, pz + 0.305), (mid - 0.67, 1.56, pz + 0.31)], 2)), 0.010, 6)
    for x, zz, rr, hh, metal, full, lift in ((mid - 0.36, pz + 0.262, 0.215, 0.27, "copper", "stew", 0.76), (mid + 0.22, pz + 0.18, 0.15, 0.20, "iron", "stew", 0.86)):
        ring = [f.at(x, 1.50 + 0.022 * sin(e), zz + 0.022 * cos(e)) for e in np.linspace(0, 2 * pi, 10)]
        c.iron(ring, 0.0045, 5, ends=False)
        kettle = f.on(x, lift, zz, turn=g.uniform(-25, 25))
        brass = vec(0.150, 0.108, 0.058)
        q = c.kettle(kettle, rr, hh, metal, full, black=True, feet=metal == "iron", tint=brass * 1.9 if metal == "iron" else None)
        if metal == "iron":
            # It was cast, with two cords round it.
            for y_, r_ in ((0.45, 0.985), (0.70, 0.965)):
                c.turned("iron", kettle, [(rr * r_, 0.05 + hh * y_ - 0.006), (rr * r_ + 0.005, 0.05 + hh * y_), (rr * r_, 0.05 + hh * y_ + 0.006)], 20, tint=brass * (0.30 if y_ < 0.6 else 0.85))
        if metal == "copper":
            a_, h_ = np.meshgrid(np.linspace(-0.34, 0.30, 5), np.linspace(0.44, 0.78, 3))
            m_ = f.on(x, lift, zz, turn=18)
            bulge = rr * np.interp(h_, [0.42, 0.66, 0.88], [0.98, 0.97, 0.90]) + 0.004
            c.grid("iron", world(m_, np.stack([bulge * np.sin(a_), hh * h_, bulge * np.cos(a_)], -1)), (a_ + 0.34) / 0.64, h_, up=f.z, tint=DARK * 0.55, shine=0.2)
            for a0_ in (-0.30, -0.02, 0.26):
                for h0_ in (0.47, 0.75):
                    b_ = rr * float(np.interp(h0_, [0.42, 0.66, 0.88], [0.98, 0.97, 0.90])) + 0.003
                    c.turned("iron", m_.on(b_ * sin(a0_), hh * h0_, b_ * cos(a0_), turn=np.degrees(a0_)).on(0, 0, 0, pitch=90), [(0.0075, 0), (0.005, 0.004), (0, 0.005)], 6, tint=DARK * 1.0, shine=0.4)
        hang = f.at(x, 1.478, zz)
        low = q + UP * (0.008 if 1.478 - f.at(0, 0, 0)[1] - q[1] > 0.2 else -0.004)
        # A ratchet: a flat iron with teeth, and a hook below it.
        end = low + UP * (0.14 if hang[1] - low[1] > 0.2 else 0.05)
        c.iron([hang + UP * 0.02, (hang + end) / 2, end], 0.011, 4, oval=0.35, side=f.x)
        for e in np.arange(0.06, 0.95, 0.045 / max(np.linalg.norm(hang - end), 0.05)):
            p = hang + (end - hang) * e
            c.put("iron", [p + f.x * 0.008, p + f.x * 0.026 + UP * 0.006, p + f.x * 0.008 - UP * 0.026], [(0, 1, 2)], c.spot("iron", np.array([0.1, 0.3, 0.1]), np.array([0.1, 0.1, 0.4])), DARK * 1.8, up=f.z)
        c.hook(low + UP * (0.14 if hang[1] - low[1] > 0.2 else 0.05), 0.045 if hang[1] - low[1] <= 0.2 else 0.13, 0.0052, f.x)
        if full is None:
            c.lid(kettle.on(0, hh * 1.0, 0), rr * 0.97, "iron", DARK * 1.4)
    # --- in the ashes at the sides
    c.pipkin(f.on(mid - 0.70, bed + 0.005, deep - 0.34, turn=150), 0.085, 0.16, "soot", True)
    c.pipkin(f.on(mid + 0.60, bed + 0.01, deep - 0.28, turn=-40), 0.075, 0.13, "soot", False)
    c.pipkin(f.on(mid + 0.80, bed + 0.005, deep - 0.50, turn=-80), 0.095, 0.17, "soot", True)
    t = f.on(mid - 0.72, bed + 0.005, deep - 0.06, turn=30)
    for e in round_about(3):
        c.iron([t.at(0.09 * cos(e), 0.095, 0.09 * sin(e)), t.at(0.12 * cos(e), 0.0, 0.12 * sin(e))], 0.007, 5)
    c.iron([t.at(0.095 * cos(e), 0.095, 0.095 * sin(e)) for e in np.linspace(0, 2 * pi, 15)], 0.007, 5, ends=False)
    c.pan(t.on(0, 0.104, 0, turn=-75), 0.135, 0.04, 0.42, "iron", "steel", 0.10)
    # A gridiron, pushed aside.
    t = f.on(mid + 0.42, bed + 0.004, deep + 0.045, turn=8)
    for j in range(7):
        c.iron([t.at(-0.15 + 0.05 * j, 0.05, -0.10), t.at(-0.15 + 0.05 * j, 0.05, 0.10)], 0.0042, 4)
    for s in (-1, 1):
        c.iron([t.at(-0.16, 0.046, s * 0.10), t.at(0.16, 0.046, s * 0.10)], 0.0055, 5)
        for q in (-1, 1):
            c.iron([t.at(q * 0.14, 0.046, s * 0.10), t.at(q * 0.15, 0.0, s * 0.11)], 0.0055, 5)
    c.iron([t.at(0.16, 0.046, 0.0), t.at(0.38, 0.055, 0.0)], [0.006, 0.007], 5)
    # --- on the mantel
    y = h["shelf"]
    sh = deep - 0.06
    c.jug(f.on(h["o1"] + 0.10, y, sh, turn=200), 0.085, 0.24, "green")
    c.crock(f.on(h["o1"] + 0.34, y, sh - 0.01), 0.075, 0.15, "buff", True)
    c.pipkin(f.on(h["o1"] + 0.58, y, sh + 0.01, turn=170), 0.075, 0.12, "soot")
    c.turned("garlic", f.on(mid + 0.02, y, sh - 0.01), [(0, 0), (0.055, 0), (0.060, 0.07), (0.060, 0.10), (0.05, 0.10), (0.05, 0.05), (0, 0.045)], 12, top=False, tint=0.5)
    for j in range(6):
        c.spoon(f.on(mid + 0.02 + g.uniform(-0.025, 0.025), y + 0.05, sh - 0.01 + g.uniform(-0.02, 0.02), turn=g.uniform(0, 360)).on(0, 0, 0, roll=g.uniform(68, 84)), g.uniform(0.15, 0.19), g.uniform(0.5, 0.9))
    c.jug(f.on(mid + 0.30, y, sh, turn=20), 0.075, 0.21, "glaze")
    # A box for the salt hangs on the pier, where it stays dry, and the bellows, the tongs and the shovel beside it.
    b = f.on(h["o1"] + 0.22, 1.20, deep + 0.090)
    c.turned("split", b, [(0, 0.0), (0.072, 0.0), (0.078, 0.008), (0.080, 0.100), (0.076, 0.205), (0.070, 0.212), (0.060, 0.208), (0.056, 0.15), (0, 0.14)], 15, 0.030, top=False, tint=vec(0.50, 0.44, 0.38), tones=[0.5, 0.5, 0.8, 1, 1, 1.1, 0.8, 0.4, 0.4])
    c.turned("dough", b.on(0, 0.150, 0), [(0.056, 0), (0.03, 0.012), (0, 0.016)], 10, 0.15, top=True, tint=0.85)
    c.rope([b.at(-0.076, 0.170, -0.01), b.at(-0.045, 0.262, -0.055), b.at(0, 0.318, -0.072), b.at(0.045, 0.262, -0.055), b.at(0.076, 0.170, -0.01)], 0.0042, 2, 5)
    c.tube("split", [b.at(0, 0.315, -0.10), b.at(0, 0.322, -0.045)], [0.010, 0.008], 6, tint=0.5)
    c.spoon(b.on(0.012, 0.175, 0.005, turn=60, roll=66).on(-0.03, 0, 0), 0.17, 0.75)
    b = f.on(h["a1"] + 0.19, 1.36, deep + 0.03)
    for s, zz in ((1, 0.0), (1, 0.052)):
        outline = [(0.013, 0.14), (0.020, 0.10), (0.015, 0.03), (0.050, -0.03), (0.088, -0.15), (0.082, -0.25), (0.045, -0.33), (0.022, -0.36)]
        q = [(x, y_) for x, y_ in outline] + [(-x, y_) for x, y_ in outline[::-1]]
        for dz, way in ((0.0, -1), (0.012, 1)):
            c.put("wood", [b.at(x, y_, zz + dz) for x, y_ in q], [(0, j, j + 1) for j in range(1, len(q) - 1)], c.spot("wood", np.array([0.5 + x * 2.5 for x, _ in q]), np.array([0.2 - y_ * 1.6 for _, y_ in q])), 0.6, up=b.z * way)
        c.grid("wood", np.array([[b.at(x, y_, zz + dz) for x, y_ in q + q[:1]] for dz in (0.0, 0.012)]), np.linspace(0, 1, len(q) + 1)[None], np.array([[0.4], [0.45]]), tint=0.5)
    fold = [(0.050, -0.06), (0.080, -0.15), (0.074, -0.25), (0.040, -0.33), (-0.040, -0.33), (-0.074, -0.25), (-0.080, -0.15), (-0.050, -0.06), (0.050, -0.06)]
    c.grid("leather", np.array([[b.at(x * s, y_, zz) for x, y_ in fold] for zz, s in ((0.012, 1.0), (0.022, 0.86), (0.032, 1.02), (0.042, 0.86), (0.052, 1.0))]), np.linspace(0, 1, 9)[None], np.linspace(0, 1, 5)[:, None])
    c.iron([b.at(0, -0.35, 0.03), b.at(0, -0.50, 0.03)], [0.013, 0.007], 7)
    c.nail(f, h["a1"] + 0.19, 1.475, deep + 0.03, 0.012)
    c.rope([b.at(0, 0.12, 0.05), b.at(0.012, 0.15, 0.03), b.at(0, 0.165, 0.0)], 0.003, 2, 4)
    for x_, y_ in [(x_ * 0.88, y_) for x_, y_ in ((0.055, -0.06), (0.084, -0.15), (0.078, -0.24), (0.045, -0.31), (-0.045, -0.31), (-0.078, -0.24), (-0.084, -0.15), (-0.055, -0.06))]:
        c.nail(b, x_, y_, 0.064, 0.006)


def oven(c, h):
    """What belongs to the oven: what rises on its shoulder, the peel and the rake, and the wood in the corner."""
    r, k, g = c.room, c.k, c.r
    f, top, deep = h["f"], h["top"] + 0.045, h["deep"]
    # A bowl of dough under a cloth, a stack of bread baskets, and a folded sack.
    b = f.on(h["o0"] + 0.33, top, 0.72)
    c.turned("buff", b, [(0, 0), (0.12, 0.0), (0.19, 0.09), (0.215, 0.145), (0.205, 0.150), (0.18, 0.12), (0, 0.12)], 18, 0.012, tint=1.1)
    lump = lambda s, t: 0.155 + 0.055 * np.exp(-(((s - 0.5) / 0.26) ** 2 + ((t - 0.5) / 0.26) ** 2)) - 0.20 * np.clip(np.hypot(s - 0.5, t - 0.5) * 2 - 0.86, 0, 1) ** 1.1 + 0.006 * np.sin(14 * s + 9 * t)
    c.skin("towel", b, lambda s, t: ((s - 0.5) * 0.50 * (1 - 0.10 * np.clip(np.hypot(s - 0.5, t - 0.5) * 2 - 0.86, 0, 1)), lump(s, t), (t - 0.5) * 0.48), (16, 16), up=(0, 1, 0), tint=1.0)
    for j in range(3):
        c.basket(f.on(h["o0"] + 0.80 + 0.008 * j, top - 0.01 + 0.036 * j, 0.86 - 0.01 * j, turn=40 * j), 0.105, 0.065, 1.22, tint=0.95 + 0.1 * (j % 2))
    c.loaf(f.on(h["o0"] + 0.80, top + 0.105, 0.845), 0.10, 0.075, 1.0)
    c.crock(f.on(h["o0"] + 0.66, top - 0.01, 0.36), 0.095, 0.21, "green", True)
    # The peel and the rake lean in the corner.
    w = r.w["front"]
    x = w.at(18.80)
    a, b_ = w.f.at(x, 0.02, 0.44), w.f.at(x + 0.07, 2.28, 0.035)
    way = unit(b_ - a)
    c.tube("split", [a, a + way * 0.9, a + way * 1.80], [0.017, 0.016, 0.017], 7, tint=0.62)
    side, out = w.f.x, unit(np.cross(w.f.x, way))
    e = [(0.018, 0.0), (0.05, 0.06), (0.135, 0.12), (0.15, 0.20), (0.15, 0.48), (0.12, 0.52)]
    q = e + [(-x_, y_) for x_, y_ in e[::-1]]
    p = lambda x_, y_, z_: a + way * (1.76 + y_) + side * x_ + out * z_
    for z_, s in ((-0.007, -1), (0.007, 1)):
        c.put("wood", [p(x_, y_, z_) for x_, y_ in q], [(0, j, j + 1) for j in range(1, len(q) - 1)], c.spot("wood", np.array([0.5 + x_ * 2.6 for x_, _ in q]), np.array([0.95 - y_ * 1.7 for _, y_ in q])), vec(0.95, 0.92, 0.88), up=out * s)
    c.grid("wood", np.array([[p(x_, y_, z_) for x_, y_ in q + q[:1]] for z_ in (-0.007, 0.007)]), np.linspace(0, 1, len(q) + 1)[None], np.array([[0.4], [0.44]]), tint=0.55)
    a, b_ = w.f.at(x - 0.16, 0.02, 0.36), w.f.at(x - 0.12, 2.05, 0.04)
    c.tube("split", [a, (a + b_) / 2, b_], 0.0125, 6, tint=0.4)
    way = unit(b_ - a)
    k.beam(b_ - side * 0.13, b_ + side * 0.13, 0.024, 0.085, BLACK * 0.5, up=out, chip=0.004)
    # Split wood, stacked under the window as far as the sill lets it.
    n = f.on(0, 0, 0)
    for row in range(8):
        y = 0.062 + 0.103 * row
        for j in range(5):
            x = 0.10 + 0.118 * j + (0.055 if row % 2 else 0.0) + 0.52 + g.uniform(-0.012, 0.012)
            if x > 1.17 or (row == 7 and j in (0, 3)):
                continue
            z1 = 0.50 + g.uniform(-0.05, 0.05)
            a, b_ = f.at(x, y + g.uniform(-0.006, 0.006), 0.05), f.at(x + g.uniform(-0.01, 0.01), y + g.uniform(-0.006, 0.006), z1)
            if g.random() < 0.30:
                c.log(a, b_, g.uniform(0.042, 0.052), g.choice(["bark", "birch"]), 8)
            else:
                c.billet(a, b_, g.uniform(0.050, 0.060))
    c.plank(f, (0.545, 0.60), (0.0, 0.98), (0.10, 0.155), WORN * 0.45, "y")
    c.plank(f, (0.545, 0.60), (0.0, 0.95), (0.38, 0.435), WORN * 0.45, "y")
    k.solid(f, (0.54, 1.21), (0.0, 0.55), (0, 0.9))
    for j in range(34):
        # A faggot of thorn and hazel, to heat the oven with. Its ends look at the room.
        a, d = j * 2.4, 0.0155 * np.sqrt(j)
        x_, y_ = 0.86 + d * 1.35 * cos(a), 0.985 + d * 1.0 * sin(a)
        rr = g.uniform(0.0055, 0.0115)
        q = [f.at(x_ + 0.03 * cos(a), y_ + 0.03 * sin(a), 0.05), f.at(x_, y_, 0.34), f.at(x_ + 0.020 * cos(a) + g.uniform(-0.01, 0.01), y_ + 0.020 * sin(a), 0.60 + g.uniform(-0.05, 0.07))]
        c.tube("bark", q, [rr * 0.5, rr, rr * 1.1], 5, ends=False, tint=g.uniform(0.8, 1.5))
        m = f.on(0, 0, 0, pitch=90)
        m.o = q[-1]
        c.turned("endgrain", m, [(rr * 1.1, 0.0), (0, 0.001)], 5, top=True, tint=0.75, turn=0.0)
    c.rope([f.at(0.86 + 0.128 * cos(e), 0.985 + 0.095 * sin(e), 0.36) for e in np.linspace(0, 2 * pi, 15)], 0.006, 0, 4)
    return h


def table(c, beam):
    """Where all the work is done. It has been scrubbed with sand every night for forty years."""
    c.of(SILVER)
    r, k, g = c.room, c.k, c.r
    f = HOUSE.on(16.46, 0, 14.40)
    wide, long, high = 0.96, 3.30, 0.84
    x, z = (-wide / 2, wide / 2), (-long / 2, long / 2)

    def tone(px, pz):
        n = lambda d, s: noise(np.stack([px * d, pz * d, 0 * px], -1).reshape(-1, 3), s).reshape(px.shape)
        out = np.ones((*px.shape, 3))
        flour = 1.05 * np.exp(-(((px - 0.17) / 0.33) ** 4) - ((pz + 1.06) / 0.42) ** 4) * np.clip(0.20 + 1.9 * n(6, 1) + 1.3 * n(15, 4), 0, 1.15)
        wet = np.exp(-(((px + 0.02) / 0.40) ** 4) - ((pz - 1.10) / 0.40) ** 4) * np.clip(0.8 + 0.6 * n(3, 2), 0, 1)
        beet = np.exp(-(((px + 0.25) / 0.15) ** 2) - ((pz - 0.25) / 0.2) ** 2) * np.clip(0.4 + n(6, 3), 0, 1)
        out = out * (1 - wet[..., None] * vec(0.42, 0.46, 0.50)) * (1 - beet[..., None] * vec(0.06, 0.18, 0.17))
        out = out + flour[..., None] * vec(1.15, 1.5, 2.1)
        # Under the edge of each thing it is dark, most so on the side away from the fire.
        for x_, z_, rr in ((0.22, -1.10, 0.155), (-0.13, -1.05, 0.07), (-0.19, -0.87, 0.07), (-0.34, -0.93, 0.07), (-0.28, -1.38, 0.10), (-0.37, -1.14, 0.07), (0.26, -0.38, 0.14), (-0.28, 0.30, 0.085), (0.36, 0.02, 0.065), (0.20, 0.17, 0.045), (-0.405, 0.10, 0.06), (0.30, 0.42, 0.11), (0.34, 0.72, 0.07), (-0.32, 0.70, 0.12)):
            d = np.hypot(px - x_ + 0.018, pz - z_)
            out = out * (1 - 0.50 * np.exp(-((np.clip(d - rr * 0.95, 0, 9) / 0.030) ** 2)))[..., None]
        for (x_, z_), (w_, l_) in (((-0.26, -0.28), (0.20, 0.28)), ((0.01, 1.10), (0.375, 0.29))):
            d = np.hypot(np.clip(np.abs(px - x_) - w_, 0, 9), np.clip(np.abs(pz - z_) - l_, 0, 9))
            out = out * (1 - 0.50 * np.exp(-((d / 0.022) ** 2)))[..., None]
        # Scrubbed hollow and white in the middle, where nobody leans.
        rim = np.clip((np.abs(px) - 0.34) / 0.14, 0, 1)
        return out * (1 - 0.22 * rim[..., None])

    c.top(f, x, z, high, 0.065, 4, vec(0.98, 0.93, 0.85), tone, 0.036, "z")
    c.of(CLEFT)
    for sx in (-1, 1):
        for sz in (-1, 1):
            px, pz = sx * (wide / 2 - 0.085), sz * (long / 2 - 0.20)
            k.beam(f.at(px, 0, pz), f.at(px, high - 0.06, pz), 0.115, 0.115, WORN * 0.55, up=f.z, chip=0.014, cut=0.3)
        c.plank(f, (sx * (wide / 2 - 0.085) - 0.022, sx * (wide / 2 - 0.085) + 0.022), (high - 0.20, high - 0.066), (-long / 2 + 0.2, long / 2 - 0.2), WORN * 0.5, "z")
        c.plank(f, (sx * (wide / 2 - 0.085) - 0.025, sx * (wide / 2 - 0.085) + 0.025), (0.13, 0.21), (-long / 2 + 0.2, long / 2 - 0.2), WORN * 0.45, "z")
    for sz in (-1, 1):
        c.plank(f, (-wide / 2 + 0.1, wide / 2 - 0.1), (high - 0.20, high - 0.066), (sz * (long / 2 - 0.20) - 0.02, sz * (long / 2 - 0.20) + 0.02), WORN * 0.5)
    # One leg has a splint, bound with cord.
    lx, lz = -(wide / 2 - 0.085), long / 2 - 0.20
    c.plank(f, (lx - 0.070, lx - 0.046), (0.20, 0.62), (lz - 0.045, lz + 0.045), WORN * 0.95, "y")
    for y in (0.262, 0.274, 0.287, 0.298, 0.313, 0.515, 0.526, 0.540, 0.551):
        c.rope([f.at(lx + a * 0.064 - 0.010 * (a < 0), y + g.uniform(-0.006, 0.006), lz + b * 0.063) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1))], 0.006, 0, 5)
    # The shelf under it.
    c.of(GREY)
    n = 9
    for j in range(n):
        if j == 6:
            continue
        a = -long / 2 + 0.28 + (long - 0.56) * j / n
        c.plank(f, (-wide / 2 + 0.05, wide / 2 - 0.05), (0.21, 0.235), (a + 0.003, a + (long - 0.56) / n - 0.003), WORN * vec(0.52, 0.55, 0.56) * g.uniform(0.90, 1.08))
    k.solid(f, x, z, (0, high))
    y = high + 0.002
    for j in range(64):
        # What the knives did, before anybody thought of a board.
        x_, z_ = (g.uniform(-0.40, 0.10), g.normal(-0.30, 0.45)) if j % 3 else (g.uniform(-0.42, 0.30), g.normal(0.95, 0.35))
        q = f.on(float(np.clip(x_, -0.43, 0.43)), high + 0.0036, float(np.clip(z_, -1.5, 1.5)), turn=g.normal(20 if j % 2 else -35, 22))
        l_, w_ = g.uniform(0.03, 0.12), g.uniform(0.0006, 0.0013)
        k.tint(k.oak, 0.40 if j % 3 else 0.62, 0)
        k.oak.face([q.at(-l_, 0, 0), q.at(0, 0, w_), q.at(l_, 0, 0), q.at(0, 0, -w_)], UP, [(0, 0), (0.01, 0.01), (0, 0.02), (0.01, 0)])
    # --- north: the dough
    d = f.on(0.22, y, -1.10)
    # It has sunk under its own weight. The heel of a hand folded it over once more, and four knuckles went into it.
    e = np.linspace(0, 2 * pi, 37)
    rows = []
    for rr, y_ in ((0.196, 0.0), (0.204, 0.007), (0.203, 0.017), (0.194, 0.029), (0.178, 0.040), (0.160, 0.047), (0.142, 0.052), (0.124, 0.055), (0.106, 0.0575), (0.088, 0.059), (0.070, 0.060), (0.050, 0.0605), (0.028, 0.061), (0.0, 0.061)):
        out = 1 + 0.10 * np.cos(e - 0.6) + 0.055 * np.cos(2 * e + 1) + 0.030 * np.cos(3 * e + 0.4)
        px, pz = rr * out * np.cos(e), rr * out * np.sin(e)
        high_ = y_ * (1 + 0.20 * np.cos(e + 0.9) * rr / 0.18) + 0.004 * np.sin(17 * px + 2) * np.sin(23 * pz) * (y_ > 0.02)
        high_ -= 0.011 * np.exp(-(((pz - 0.030 - 2.6 * px**2) / 0.011) ** 2)) * np.exp(-((px / 0.13) ** 4)) * (y_ > 0.02)
        for k_ in range(4):
            high_ -= 0.015 * np.exp(-((np.hypot(px + 0.060 - 0.036 * k_, pz + 0.060 - 0.006 * (k_ % 2)) / 0.015) ** 2)) * (y_ > 0.02)
        rows.append(np.stack([px, np.maximum(high_, 0.0), pz], 1))
    rows = np.array(rows)
    c.loft("dough", d, rows, 0.5 + rows[..., 0] / 0.46, 0.5 + rows[..., 2] / 0.46, caps=False, tint=vec(0.93, 0.90, 0.85))
    for j, (a, b) in enumerate(((-0.13, -1.05), (-0.19, -0.87), (-0.34, -0.93))):
        # Each was torn off and turned under with the hand, and a thumb has felt one of them.
        e = np.linspace(0, 2 * pi, 25)
        size, tall, way = ((0.080, 0.040, 0.4), (0.070, 0.046, 2.1), (0.084, 0.034, 4.4))[j]
        rows = []
        for rr, y_ in ((0.95, 0.0), (1.03, 0.10), (1.04, 0.28), (0.97, 0.55), (0.82, 0.78), (0.58, 0.93), (0.30, 1.0), (0.0, 1.02)):
            out = 1 + 0.11 * np.cos(e - way) + 0.07 * np.cos(2 * e + way) + 0.035 * np.cos(3 * e - 2 * way)
            px, pz = size * rr * out * np.cos(e), size * rr * out * np.sin(e)
            dent = 0.010 * np.exp(-(((px - 0.020) / 0.014) ** 2) - ((pz + 0.012) / 0.010) ** 2) * (j == 1) + 0.0028 * np.exp(-((px * sin(way) + pz * cos(way)) / 0.010) ** 2) * (j != 1)
            rows.append(np.stack([px, np.maximum(tall * y_ * (1 + 0.16 * rr * np.cos(e + 2 * way)) - dent * y_, 0), pz], 1))
        rows = np.array(rows)
        c.loft("dough", f.on(a, y, b), rows, 0.5 + rows[..., 0] / 0.19, 0.5 + rows[..., 2] / 0.19, caps=False, tint=g.uniform(0.90, 1.02))
    # What it is rolled with is a piece of an ash pole.
    c.tube("split", [f.at(-0.41, y + 0.022, -0.70), f.at(-0.17, y + 0.023, -0.655), f.at(0.07, y + 0.021, -0.625)], [0.020, 0.0225, 0.021], 10, tint=0.95)
    c.bowl(f.on(-0.28, y, -1.38), 0.145, 0.085, "wood", 18, "dough")
    c.turned("dough", f.on(-0.28, y + 0.05, -1.38), [(0.115, 0), (0.07, 0.026), (0, 0.040)], 12, 0.1, top=True, tint=1.1)
    c.spoon(f.on(-0.10, y, -1.50, turn=-22), 0.20, 0.9)
    c.jug(f.on(-0.37, y, -1.14, turn=130), 0.075, 0.19, "glaze")
    for _ in range(9):
        c.turned("dough", f.on(g.uniform(-0.1, 0.4), y, g.uniform(-1.5, -0.8)), [(0, 0), (0.008, 0), (0.007, 0.006), (0, 0.008)], 5, top=True)
    # --- the middle: what goes in the pot
    b = f.on(-0.25, y, -0.28, turn=7)
    c.plank(b, (-0.19, 0.19), (0.0, 0.026), (-0.27, 0.27), WORN * vec(0.92, 1.02, 1.08), "z", chip=0.008)
    by = 0.027
    c.knife(b.on(0.11, by, 0.08, turn=75), 0.21, 0.036)
    for j in range(44):
        # Kale that somebody is cutting into strips.
        a, d = g.uniform(0, 2 * pi), 0.075 * g.random() ** 0.6
        q = b.on(-0.02 + d * cos(a) * 0.9, by + 0.024 * (1 - d / 0.075) * g.random(), -0.03 + d * sin(a) * 1.2, turn=g.normal(70, 40), roll=g.uniform(-18, 18))
        at = g.uniform(0, 0.6, 2)
        long, bow = g.uniform(0.03, 0.065), g.uniform(0.003, 0.012)
        c.skin("cabbage", q, lambda s, t: ((s - 0.5) * long, bow * np.sin(pi * s) + 0.001, (t - 0.5) * 0.008 + 0.004 * np.sin(4 * s)), (3, 1), (at[0], at[0] + 0.4), (at[1], at[1] + 0.05), up=(0, 1, 0), tint=g.uniform(0.6, 1.15))
    c.carrot(b.on(-0.10, by, -0.20), 0.12, 0.015)
    c.bulb(b.on(-0.13, by + 0.030, 0.10, pitch=80).on(0, -0.03, 0), 0.034, n=12)
    for s in (0.0, 0.095):
        # An onion cut in two.
        q = b.on(-0.135 + s * 1.15, by, 0.195 + s * 0.6, turn=g.uniform(0, 180))
        c.turned("onion", q, [(0.035, 0.0), (0.033, 0.015), (0.020, 0.031), (0, 0.036)] if s else [(0.0, 0.0), (0.02, 0.004), (0.033, 0.021), (0.035, 0.034), (0.0, 0.0345)], 12, 0.02)
        if not s:
            cut = [(0.0325, 0.70), (0.0305, 1.0), (0.0262, 0.96), (0.0255, 0.72), (0.0248, 1.0), (0.0192, 0.95), (0.0186, 0.74), (0.0180, 1.0), (0.0110, 0.93), (0.0104, 0.76), (0.0098, 0.97), (0, 0.80)]
            c.turned("clay", q.on(0, 0.0349, 0), [(rr, 0) for rr, _ in cut], 13, 0.07, tint=vec(0.60, 0.56, 0.41), tones=[0.55 + 0.45 * much for _, much in cut], oval=0.93)
    for _ in range(13):
        q = f.on(g.uniform(-0.42, -0.02), y, g.uniform(-0.62, 0.20), turn=g.uniform(0, 360))
        c.skin("onion", q, lambda s, t: ((s - 0.5) * 0.046, 0.002 + 0.007 * np.sin(pi * s), (t - 0.5) * 0.026 * np.sin(pi * np.clip(s, 0.06, 0.94)) ** 0.7 + 0.008 * np.sin(4 * s)), (4, 1), (0, 0.3), (0.3, 0.6), up=(0, 1, 0), tint=0.9)
    c.basket(f.on(0.26, y, -0.38, turn=20), 0.135, 0.10, 1.2, "over")
    c.heap_of(f.on(0.26, y + 0.055, -0.38), "onion", 24, 0.14, 0.036, 0.11, n=10)
    c.cabbage(f.on(-0.28, y, 0.30), 0.088, 5)
    c.leek(f.on(0.10, y, 0.05, turn=-100), 0.44, tint=vec(0.95, 1.06, 0.98))
    c.leek(f.on(0.145, y, 0.07, turn=-94), 0.40, tint=vec(0.92, 1.04, 0.95))
    c.leek(f.on(0.118, y + 0.026, 0.06, turn=-97), 0.42, tint=vec(0.88, 0.98, 0.9))
    # A mortar with its pestle, a dish of salt, and a light.
    m = f.on(0.36, y, 0.02)
    stone = [(0, 0), (0.078, 0.0), (0.082, 0.012), (0.080, 0.040), (0.094, 0.098), (0.090, 0.108), (0.064, 0.106), (0.054, 0.070), (0, 0.035)]
    c.turned("clay", m, stone, 14, 0.02, tint=vec(0.235, 0.215, 0.180), tones=[0.6, 0.65, 0.85, 1.0, 1.15, 1.2, 0.9, 0.5, 0.35])
    for e in round_about(4, 0.3):
        # Four lugs, to hold it by.
        c.turned("clay", m.on(0.090 * cos(e), 0.052, 0.090 * sin(e)), [(0.006, 0.0), (0.012, 0.022), (0.016, 0.048), (0.013, 0.054), (0, 0.054)], 7, tint=vec(0.235, 0.215, 0.180), tones=[0.5, 0.8, 1.05, 1.15, 1.15])
    c.tube("split", [m.at(0.0, 0.040, 0.0), m.at(0.045, 0.125, 0.027), m.at(0.095, 0.215, 0.058)], [0.021, 0.014, 0.017], 8, tint=0.95)
    c.bowl(f.on(0.20, y, 0.17), 0.055, 0.035, "buff", 12, "dough")
    c.turned("iron", f.on(0.30, y, 0.42), [(0, 0.0), (0.115, 0.002), (0.140, 0.030), (0.152, 0.082), (0.147, 0.083), (0.134, 0.050)], 20, tint=DARK * 2.2, shine=0.5)
    c.turned("stew", f.on(0.30, y + 0.052, 0.42), [(0.136, 0), (0.07, 0.003), (0, 0.004)], 16, top=True)
    c.spoon(f.on(0.30, y + 0.062, 0.42, turn=-60, roll=-16).on(-0.06, 0, 0), 0.24, 0.7)
    # --- south: the fish from the quay
    c.of(GREY)
    b = f.on(0.02, y, 1.10, turn=-4)
    c.plank(b, (-0.36, 0.36), (0.0, 0.030), (-0.29, -0.005), WORN * vec(0.76, 0.86, 0.92), chip=0.008)
    c.plank(b, (-0.36, 0.36), (0.0, 0.030), (0.0, 0.28), WORN * vec(0.84, 0.94, 1.0), chip=0.008)
    c.of(CLEFT)
    for (x_, z_, t_, l_, lift, kind, tint) in ((-0.24, -0.215, 9, 0.37, 0, "fish", 0.86), (-0.19, -0.135, -11, 0.26, 0.012, "fish", 0.72), (-0.29, 0.005, 2, 0.47, 0, "fish", 1.0), (-0.10, 0.085, 23, 0.23, 0.010, "fish", 0.78), (-0.27, 0.125, -5, 0.21, 0, "fish", 0.9)):
        c.fish(b.on(x_, 0.031 + lift, z_, turn=t_), l_, kind, g.uniform(0.02, 0.07) * (1 if g.random() < 0.5 else -1), tint, fat=g.uniform(0.82, 1.12), n=12)
    c.knife(b.on(0.04, 0.031, 0.20, turn=172), 0.17, 0.026)
    # One is open.
    q = b.on(-0.22, 0.031, 0.19, turn=-4)
    c.fish(b.on(0.28, 0.031, -0.20, turn=-80), 0.27, "herring", 0.05)
    c.bowl(f.on(0.34, y, 0.72), 0.085, 0.05, "wood")
    for j in range(3):
        c.dish(f.on(-0.32, y + 0.020 * j, 0.70, turn=30 * j), 0.125, "wood", 16)
    c.cloth(f.on(-0.478, high + 0.001, 0.60, turn=-90), 0.30, 0.34, 0.17, "towel", 2.0, 0.006, flat=True)
    # --- what stands under it
    s = 0.236
    c.kettle(f.on(-0.05, s, -1.10, turn=20), 0.21, 0.24, "iron", None, feet=True)
    c.kettle(f.on(0.10, s, -0.55, turn=80), 0.17, 0.20, "copper", None, tint=COPPER * 0.8)
    c.basket(f.on(0.0, s, 0.05), 0.20, 0.17, 1.2, "ears", 0.85)
    for j, (a, b_) in enumerate(((-0.10, -0.02), (0.10, 0.06), (-0.02, 0.12), (0.0, -0.10))):
        c.cabbage(f.on(a, s + 0.05 + 0.05 * (j > 2), 0.05 + b_, turn=g.uniform(0, 360)), 0.085, 3, 0.9)
    c.crock(f.on(-0.20, s, 0.95), 0.12, 0.27, "buff", True)
    c.crock(f.on(0.10, s, 1.05), 0.10, 0.23, "glaze")
    c.pail(HOUSE.on(17.10, 0, 15.86, turn=30), 0.125, 0.23, None)
    k.drum(HOUSE.on(17.10, 0, 15.86), 0.15, (0, 0.24))
    for j in range(26):
        # Peelings, for the pig.
        a, d = j * 2.4, 0.108 * np.sqrt((j % 13) / 13)
        q = HOUSE.on(17.10 + d * cos(a), 0.165 + 0.014 * (j // 13) + 0.02 * (1 - d / 0.11), 15.86 + d * sin(a), turn=g.uniform(0, 360), roll=g.uniform(-30, 30), pitch=g.uniform(-25, 25))
        u_, long_ = g.uniform(0, 0.6), g.uniform(0.04, 0.10)
        c.skin(("turnip", "onion", "cabbage", "carrot", "leek")[j % 5], q, lambda s, t: ((s - 0.5) * long_, 0.014 * np.sin(pi * s) + 0.006 * np.sin(9 * s), (t - 0.5) * 0.022 + 0.012 * np.sin(5 * s)), (4, 1), (u_, u_ + 0.35), (0.3, 0.55), up=(0, 1, 0), tint=g.uniform(0.6, 1.0))
    # --- over it, on the great beam
    u, lo = beam
    for s, v, long_, kind, rr in ((1, 12.80, 0.30, "iron", 0.15), (-1, 13.00, 0.34, "iron", 0.125), (1, 13.42, 0.36, "iron", 0.18), (-1, 14.30, 0.34, "copper", 0.155), (1, 15.20, 0.30, "iron", 0.12)):
        q = HOUSE.at(u + s * 0.135, lo + 0.10, v)
        c.iron(world(HOUSE, bent([(u + s * 0.120, lo + 0.12, v), (u + s * 0.165, lo + 0.10, v), (u + s * 0.175, lo + 0.06, v), (u + s * 0.160, lo + 0.035, v), (u + s * 0.145, lo + 0.06, v)], 2)), 0.0045, 5)
        # It hangs by the eye of its handle, its foot out to the room.
        t = HOUSE.on(u + s * 0.150, lo + 0.036, v, turn=g.uniform(-14, 14))
        hang(c, t, s, rr, long_, kind)


def hang(c, t, s, r, long, metal="copper"):
    """A pan on its hook: down goes its handle, and its foot looks to the side `s` along X."""
    f = HOUSE.on()
    high, rise = 0.045 if r < 0.17 else 0.055, 0.03
    lean = c.r.uniform(-0.03, 0.03)
    x, y = unit(UP + t.z * lean), t.x * -s
    f.x, f.y = x, y
    f.z = np.cross(f.x, f.y)
    f.o = t.o - x * (r + long + 0.036) - y * (high + rise)
    c.pan(f, r, high, long, metal, "tinned" if metal == "copper" else "steel", rise, tint=None)


# ------------------------------------------------------------------------------------------------- along the walls
def boards_of(c, f, x, y, z, tint=WORN * 0.55, wide=0.17, along="x", thick=None):
    """Boards beside each other, from a to b of a frame, with black between them: a shelf, a back or a side."""
    axes = dict(x=x, y=y, z=z)
    flat = min(axes, key=lambda e: axes[e][1] - axes[e][0])
    side = next(e for e in "xyz" if e not in (flat, along))
    a, b = axes[side]
    n = max(1, round((b - a) / wide))
    for j in range(n):
        axes[side] = (a + (b - a) * j / n + 0.002, a + (b - a) * (j + 1) / n - 0.002)
        c.plank(f, axes["x"], axes["y"], axes["z"], tint * c.r.uniform(0.85, 1.12), along, chip=0.004)


def strap(c, f, x, y, long, z=0.0):
    """A hinge of iron on a door of boards."""
    c.iron([f.at(x, y, z + 0.004), f.at(x + long * 0.9, y, z + 0.004), f.at(x + long, y, z + 0.004)], [0.014, 0.010, 0.006], 4, oval=0.35, side=f.z)
    for d in (0.12, 0.5, 0.85):
        c.nail(f, x + long * d, y, z + 0.007, 0.007)


def dresser(c):
    """The pots of the house, as many as there have been left since the last wedding. Below is a cupboard that came with somebody's dowry, and over it
    boards on the wall, put up one at a time by whoever had a board."""
    c.of(SILVER)
    r, k, g = c.room, c.k, c.r
    w = r.w["west"]
    x0, x1, deep, high = 2.46, 5.04, 0.50, 0.88
    f = w.f.on(0, 0, 0.012)
    oak = WORN * vec(0.52, 0.48, 0.42)
    c.top(f, (x0 - 0.03, x1 + 0.03), (0.0, deep + 0.03), high, 0.045, 3, vec(0.50, 0.40, 0.30), fine=0.09)
    cuts = (x0, x0 + 0.74, x0 + 1.66, x1)
    for x in cuts:
        a = min(max(x - 0.03, x0), x1 - 0.06)
        k.beam(f.at(a + 0.03, 0, deep - 0.03), f.at(a + 0.03, high - 0.045, deep - 0.03), 0.06, 0.06, oak, up=f.z, chip=0.006, cut=0.4)
        if x in (x0, x1):
            boards_of(c, f, (a + 0.015, a + 0.045), (0.05, high - 0.045), (0.0, deep - 0.06), oak, along="y")
    c.plank(f, (x0, x1), (high - 0.115, high - 0.045), (deep - 0.050, deep - 0.012), oak)
    c.plank(f, (x0, x1), (0.05, 0.12), (deep - 0.050, deep - 0.012), oak)
    boards_of(c, f, (x0 + 0.04, x1 - 0.04), (0.10, 0.125), (0.02, deep - 0.05), oak * 0.8)
    boards_of(c, f, (cuts[1], cuts[2]), (0.44, 0.465), (0.02, deep - 0.06), oak * 0.8)
    k.tint(k.clay, SOOT * 0.8, 0)
    k.clay.face([f.at(x, y, 0.004) for x, y in ((x0, 0.1), (x1, 0.1), (x1, high - 0.04), (x0, high - 0.04))], f.z, [(0, 0)] * 4)
    # Two doors. One has never shut since the flood.
    for a, b, open_ in ((cuts[0] + 0.035, cuts[1] - 0.035, 0), (cuts[2] + 0.035, cuts[3] - 0.035, 24)):
        d = f.on(b, 0, deep - 0.014, turn=open_)
        long = b - a
        # The one that stands open is not the door that it came with.
        c.of(GREY if open_ else SILVER)
        boards_of(c, d, (-long, 0.0), (0.125, high - 0.12 - 0.012 * (open_ > 0)), (-0.010, 0.012), oak * (1.35 if open_ else 1.05), 0.13 if open_ else 0.24, "y")
        for y in (0.22, high - 0.22):
            strap(c, d.on(0, 0, 0.012, roll=0), -0.01, y, -(long * (0.45 if open_ else 0.86)))
            c.plank(d, (-long + 0.05, -0.05), (y - 0.035, y + 0.035), (-0.030, -0.010), oak * 0.8)
        if open_:
            # A loop of leather, where there was a knob.
            p = world(d, bent([(-long + 0.055, 0.52, 0.012), (-long + 0.058, 0.515, 0.030), (-long + 0.063, 0.475, 0.034), (-long + 0.066, 0.445, 0.026), (-long + 0.064, 0.470, 0.015)], 3))
            c.tube("leather", p, 0.0075, 5, oval=0.3, side=d.z, tint=0.8)
        else:
            # A piece of wood that turns on a nail holds it.
            c.plank(d.on(-long + 0.03, 0.53, 0.012, roll=12), (-0.055, 0.055), (-0.014, 0.014), (0.0, 0.016), oak * 0.8, chip=0.004)
            c.nail(d, -long + 0.03, 0.53, 0.028, 0.006)
    c.of(SILVER)
    # The middle: what is too big for the shelves.
    m = (cuts[1] + cuts[2]) / 2
    c.crock(f.on(m - 0.24, 0.126, 0.24), 0.105, 0.24, "glaze")
    c.crock(f.on(m + 0.03, 0.126, 0.25), 0.115, 0.27, "buff", True)
    c.jug(f.on(m + 0.28, 0.126, 0.26, turn=70), 0.10, 0.27, "green")
    c.turned("buff", f.on(m - 0.16, 0.466, 0.25), [(0, 0), (0.10, 0), (0.17, 0.10), (0.195, 0.16), (0.185, 0.162), (0.16, 0.10), (0, 0.03)], 18, 0.012, tones=[1, 1, 1, 1, 1.1, 0.7, 0.45])
    for j in range(2):
        c.turned("slip", f.on(m + 0.24, 0.466 + 0.035 * j, 0.24), [(0, 0), (0.08, 0), (0.14, 0.07), (0.150, 0.085), (0.143, 0.086), (0.12, 0.05), (0, 0.02)], 16, 0.012, top=True, tones=[0.6, 0.6, 0.8, 1, 1, 0.9, 0.8])
    # --- the shelves: three boards, of which no two are as long
    ys = (1.30, 1.635, 1.985)
    ends = ((x0 + 0.02, x1 - 0.10), (x0 + 0.26, x1 + 0.04), (x0 - 0.02, x1 - 0.84))
    for (a, b), y, wood in zip(ends, ys, (vec(0.50, 0.36, 0.23), vec(0.40, 0.29, 0.19), vec(0.56, 0.42, 0.29))):
        c.top(f, (a, b), (0.0, 0.265), y, 0.030, 1, wood, fine=0.085)
        for e in np.linspace(a + 0.10, b - 0.12, 3 if b - a > 2 else 2):
            c.bracket(f, e + g.uniform(-0.05, 0.05), y - 0.028, 0.21)
    # A lath, so that what stands on its edge does not slide off.
    c.plank(f, (ends[1][0] + 0.02, ends[1][1] - 0.03), (ys[1] + 0.002, ys[1] + 0.020), (0.205, 0.221), oak * 1.1, chip=0.003)

    def leaning(x, y, rad, kind, tint=1.35):
        """A dish on its edge against the wall."""
        h = f.on(x, y + 0.004, 0.155).on(0, 0, 0, pitch=90 - 17 + g.uniform(-4, 4), roll=g.uniform(-2, 2)).on(0, 0, 0, pitch=g.uniform(-3, 6))
        c.dish(h.on(0, 0, -rad), rad, kind, tint=tint, back=False)

    x = ends[1][0] + 0.16
    for rad, kind, gap, tint in ((0.112, "wood", 0.01, 1.2), (0.150, "slip", 0.02, 0.95), (0.098, "wood", -0.03, 0.9), (0.104, "wood", 0.10, 1.4), (0.138, "pewter", 0.03, 0.72), (0.118, "slip", 0.16, 0.80), (0.125, "buff", -0.02, 0.85), (0.155, "wood", 0.02, 1.15)):
        leaning(x + rad - 0.11, ys[1], rad, kind, tint)
        x += rad * 2 + gap
    # Before them, what somebody put down for a moment.
    c.mug(f.on(x0 + 0.90, ys[1], 0.235, turn=40), 0.038, 0.085, "wood")
    c.bowl(f.on(x0 + 1.66, ys[1], 0.10), 0.072, 0.050, "buff", 11)
    # Above: what nobody has reached down for years, close together.
    for x, kind, rad, hh, z, turn in ((0.10, "glaze", 0.078, 0.23, 0.14, 10), (0.25, "buff", 0.056, 0.15, 0.19, 160), (0.33, "soot", 0.072, 0.20, 0.10, 60), (0.99, "buff", 0.082, 0.25, 0.13, 200), (1.15, "glaze", 0.052, 0.13, 0.20, 30)):
        c.jug(f.on(x0 + x, ys[2], z, turn=turn), rad, hh, kind)
    c.crock(f.on(x0 + 0.52, ys[2], 0.13), 0.088, 0.16, "slip", True)
    c.pile(f.on(x0 + 0.76, ys[2], 0.13), "buff", 0.095, 3)
    c.basket(f.on(x0 + 1.37, ys[2], 0.135, turn=20), 0.115, 0.10, 1.15)
    c.heap_of(f.on(x0 + 1.37, ys[2] + 0.04, 0.135), "garlic", 9, 0.11, 0.030, 0.05)
    c.crock(f.on(x0 + 1.60, ys[2], 0.14), 0.068, 0.17, "glaze", True)
    # Where that board ends, the large sieve and a pan hang on nails.
    q = f.on(x1 - 0.43, 2.27, 0.03)
    c.nail(f, x1 - 0.43, 2.555, 0.02, 0.010)
    c.rope([f.at(x1 - 0.47, 2.452, 0.05), f.at(x1 - 0.435, 2.56, 0.034), f.at(x1 - 0.425, 2.56, 0.034), f.at(x1 - 0.39, 2.452, 0.05)], 0.0035, 0, 4)
    c.turned("wood", q.on(0, 0, 0, pitch=90), [(0.195, 0.0), (0.198, 0.095), (0.189, 0.095), (0.187, 0.03)], 22, tint=0.8, by=[0.6, 0.3, 0.3, 0.6], turn=0)
    c.turned("sacking", q.on(0, 0, 0, pitch=90).on(0, 0.028, 0), [(0.189, 0), (0, -0.004)], 18, top=True, tint=0.75)
    # In the middle: bowls in piles, as they come from the hatch, some crooked.
    for x, z, kind, rad, count in ((0.14, 0.14, "wood", 0.092, 4), (0.35, 0.13, "buff", 0.085, 2), (0.58, 0.16, "wood", 0.078, 5), (1.20, 0.15, "wood", 0.090, 3), (1.60, 0.14, "buff", 0.094, 1), (2.08, 0.13, "slip", 0.102, 2), (2.31, 0.14, "wood", 0.085, 4)):
        if x in (0.53, 0.14, 1.37):
            for e in range(count):
                # A square board with a hollow in it.
                rr = rad * g.uniform(0.92, 1.05)
                q = f.on(x0 + x + g.uniform(-0.01, 0.01), ys[0] + 0.0155 * e, z + g.uniform(-0.01, 0.01), turn=g.normal(0, 9))
                t_ = WORN * vec(0.95, 0.92, 0.86) * g.uniform(0.6, 1.1)
                c.plank(q, (-rr, rr), (0.0, 0.0135), (-rr, rr), t_, chip=0.004)
            continue
        c.pile(f.on(x0 + x, ys[0], z, turn=g.uniform(0, 360), roll=g.uniform(-4, 4)), kind, rad, count)
    for x, z, kind in ((0.91, 0.19, "buff"), (0.95, 0.09, "buff"), (1.00, 0.17, "glaze"), (1.78, 0.16, "glaze"), (1.87, 0.08, "buff")):
        c.mug(f.on(x0 + x, ys[0], z, turn=g.uniform(0, 360)), g.uniform(0.038, 0.045), g.uniform(0.085, 0.115), kind)
    # On its board: bread that was cut, cheese, butter under a cloth, the salt and the trenchers.
    y = high + 0.002
    b = f.on(x0 + 0.46, y, 0.27, turn=-5)
    c.plank(b, (-0.22, 0.22), (0.0, 0.024), (-0.14, 0.14), WORN * vec(1.0, 0.92, 0.8), chip=0.007)
    c.half_loaf(b.on(-0.08, 0.025, 0.02, turn=-25), 0.125, 0.09)
    for j in range(3):
        c.slice(b.on(0.10 + 0.018 * j, 0.025 + 0.0145 * j, 0.09 - 0.010 * j, turn=14 * j), 0.085)
    c.knife(b.on(0.05, 0.025, 0.115, turn=-172), 0.22, 0.030)
    c.cheese(f.on(x0 + 0.98, y + 0.018, 0.25, turn=40), 0.135, 0.085, (0.62, 0.86))
    c.turned("wood", f.on(x0 + 0.98, y, 0.25), [(0, 0), (0.15, 0), (0.155, 0.009), (0.15, 0.018), (0, 0.018)], 16, top=True, tint=0.8)
    for j in range(7):
        c.turned("wood", f.on(x0 + 1.34 + g.uniform(-0.008, 0.008), y + 0.0135 * j, 0.24 + g.uniform(-0.008, 0.008), turn=g.uniform(0, 360)), [(0, 0), (0.095, 0), (0.10, 0.006), (0.098, 0.0125), (0.085, 0.0095), (0, 0.0095)], 16, top=True, tint=g.uniform(0.7, 1.05))
    c.bowl(f.on(x0 + 1.72, y, 0.27), 0.16, 0.09, "slip", 20)
    c.heap_of(f.on(x0 + 1.72, y + 0.020, 0.27), "apple", 11, 0.125, 0.033, 0.10)
    c.jug(f.on(x0 + 2.02, y, 0.20, turn=150), 0.088, 0.25, "glaze")
    c.bowl(f.on(x0 + 2.22, y, 0.33), 0.068, 0.045, "wood", 14, "dough")
    c.dip(f.on(x0 + 2.40, y, 0.24, turn=200), 0.055, lit=False)
    k.solid(f, (x0, x1), (0, deep), (0, 2.3))


def under_the_hatch(c):
    """What goes out to the room stands here, and what comes back."""
    c.of(CLEFT)
    r, k, g = c.room, c.k, c.r
    w = r.w["end"]
    f = w.f
    x0, x1, deep, high = 5.92, 8.36, 0.47, 1.018
    c.top(f, (x0, x1), (0.0, deep), high, 0.05, 2, vec(0.62, 0.53, 0.42), fine=0.050)
    oak = WORN * 0.52
    for x in (x0 + 0.06, (x0 + x1) / 2, x1 - 0.05):
        k.beam(f.at(x, 0, deep - 0.07), f.at(x, high - 0.05, deep - 0.07), 0.085, 0.085, oak, up=f.z, chip=0.010, cut=0.35)
    c.plank(f, (x0, x1), (high - 0.16, high - 0.05), (deep - 0.088, deep - 0.055), oak * 1.1)
    boards_of(c, f, (x0 + 0.02, x1 - 0.01), (0.43, 0.455), (0.0, deep - 0.05), oak * 0.9, 0.16)
    boards_of(c, f, (x0 + 0.02, x1 - 0.01), (0.10, 0.125), (0.0, deep - 0.05), oak * 0.8, 0.16)
    y = high + 0.002
    # Four bowls of today's pot, and the spoons for them.
    for j, (x, z) in enumerate(((7.52, 0.17), (7.30, 0.22), (7.10, 0.15), (6.86, 0.24))):
        c.bowl(f.on(x, y, z, turn=50 * j), 0.088, 0.055, "wood" if j != 2 else "slip", 14, "stew")
    c.turned("buff", f.on(6.72, y, 0.34), [(0.042, 0), (0.050, 0.05), (0.046, 0.115), (0.040, 0.115), (0.040, 0.05), (0, 0.045)], 12, 0.012, tones=[1, 1, 1, 0.7, 0.3, 0.2])
    for j in range(6):
        q = f.on(6.72 + 0.022 * cos(j * 1.05), y + 0.05, 0.34 + 0.022 * sin(j * 1.05), turn=-j * 60)
        c.spoon(q.on(0, 0, 0, roll=g.uniform(74, 84)), g.uniform(0.13, 0.16), g.uniform(0.7, 1.1))
    for j in range(2):
        c.spoon(f.on(7.20 + 0.10 * j, y, 0.405 + 0.012 * j, turn=172 + 9 * j), 0.15, g.uniform(0.7, 1.0))
    b = f.on(7.88, y, 0.23)
    c.basket(b, 0.15, 0.075, 1.18, oval=0.8)
    for j, (a, z, t) in enumerate(((-0.08, -0.03, 20), (0.0, 0.03, 75), (0.07, -0.02, 130), (0.02, -0.05, 10))):
        c.slice(b.on(a, 0.030 + 0.016 * j, z + 0.03, turn=t, roll=g.uniform(-14, 14)), 0.082)
    c.dip(f.on(6.52, y, 0.16, turn=70), 0.10, lit=78_000)
    c.jug(f.on(6.28, y, 0.20, turn=120), 0.095, 0.26, "buff", n=22, tint=vec(0.80, 0.74, 0.66))
    for j, x in enumerate((6.10, 6.05)):
        c.mug(f.on(x, y, 0.13 + 0.16 * j, turn=80 * j), 0.043, 0.105, "buff")
    c.cloth(f.on(6.44, high + 0.001, deep + 0.012), 0.34, 0.27, 0.20, "apron", 3.2, 0.006, n=(20, 15), flat=True)
    # Below.
    for j, (x, kind) in enumerate(((8.20, "wood"), (7.97, "buff"), (7.74, "wood"))):
        c.pile(f.on(x, 0.457, 0.20), kind, 0.090, (4, 3, 3)[j])
    c.basket(f.on(7.36, 0.456, 0.21), 0.155, 0.13, 1.15, "ears", oval=0.85)
    for j in range(6):
        c.loaf(f.on(7.36 + 0.085 * cos(j * 1.3), 0.50 + 0.045 * (j // 3), 0.21 + 0.07 * sin(j * 1.3), turn=40 * j, roll=g.uniform(-15, 15)), 0.075, 0.06, g.uniform(0.85, 1.1))
    c.crock(f.on(6.98, 0.456, 0.20), 0.10, 0.25, "buff", True)
    for j in range(5):
        c.dish(f.on(6.66, 0.457 + 0.018 * j, 0.22), 0.14, "wood" if j % 2 else "slip", 15)
    c.jug(f.on(6.32, 0.456, 0.20, turn=40), 0.10, 0.29, "green")
    c.jug(f.on(6.10, 0.456, 0.22, turn=100), 0.085, 0.24, "glaze")
    c.cask(f.on(8.10, 0.128, 0.22), 0.145, 0.27)
    c.crock(f.on(7.72, 0.126, 0.22), 0.12, 0.27, "glaze", True)
    c.basket(f.on(7.34, 0.127, 0.22), 0.13, 0.10, 1.2, oval=0.85)
    for j in range(11):
        a, d = j * 2.4, 0.033 * np.sqrt(j)
        c.egg(f.on(7.34 + d * cos(a), 0.150 + (0.030 if j < 5 else 0.0), 0.22 + d * sin(a) * 0.85, roll=g.uniform(60, 80), turn=g.uniform(0, 360)))
    c.crock(f.on(6.98, 0.126, 0.21), 0.13, 0.26, "buff")
    c.basket(f.on(6.52, 0.126, 0.22, turn=15), 0.17, 0.16, 1.15, "ears", oval=0.85)
    c.heap_of(f.on(6.52, 0.18, 0.22), "turnip", 10, 0.16, 0.043, 0.07, tint=0.95)
    k.solid(f, (x0, x1), (0, deep), (0, high))
    # A board over the hatch.
    y = 2.24
    c.top(f, (6.10, 8.05), (0.0, 0.25), y, 0.032, 1, vec(0.50, 0.37, 0.24), fine=0.10)
    for x in (6.20, 7.96):
        c.bracket(f, x, y - 0.030, 0.20)
    for x, what in ((6.24, "crock"), (6.47, "jug"), (6.70, "basket"), (7.02, "crock2"), (7.26, "jug2"), (7.50, "pan"), (7.84, "cask")):
        q = f.on(x, y, 0.13, turn=g.uniform(0, 360))
        if what == "crock":
            c.crock(q, 0.085, 0.20, "glaze", True)
        elif what == "crock2":
            c.crock(q, 0.095, 0.22, "buff", True)
        elif what == "jug":
            c.jug(q, 0.085, 0.25, "glaze")
        elif what == "jug2":
            c.jug(q, 0.072, 0.20, "buff")
        elif what == "basket":
            c.basket(q, 0.11, 0.13, 1.1)
        elif what == "pan":
            c.kettle(q, 0.115, 0.13, "copper", None, n=18, tint=COPPER * 0.7)
        else:
            c.cask(q, 0.095, 0.22, n=16)


def washing(c):
    """The place to wash up, under the window in the corner: a trough of stone that the rain off the roof runs into, a tub, and a table where
    all drips."""
    c.of(GREY)
    r, k, g = c.room, c.k, c.r
    f = r.w["east"].f
    x0, x1, deep, high = 5.10, 6.66, 0.62, 0.84
    s = vec(0.215, 0.190, 0.150)
    for a, b in ((x0 + 0.06, x0 + 0.34), (x1 - 0.34, x1 - 0.06)):
        k.block(f, (a, b), (-0.02, 0.56), (0.02, deep - 0.08), on_stone(s * 0.75), 0.018, worn=0.03, skip="db")
    t = 0.085
    wet = vec(0.10, 0.105, 0.085)
    for a, b, z0, z1 in ((x0, x1, deep - t, deep), (x0, x1, 0.0, t), (x0, x0 + t, t, deep - t), (x1 - t, x1, t, deep - t)):
        k.block(f, (a, b), (0.54, high + g.uniform(-0.006, 0.0)), (z0, z1), on_stone(s * g.uniform(0.85, 1.05)), 0.014, worn=0.03, spread=0.04, skip="b")
    k.plain(k.clay, f, (x0 + 0.02, x1 - 0.02), (0.54, 0.60), (0.02, deep - 0.02), wet * 0.6, skip="d")
    # Green where it always drips, and the water with a skin of fat on it.
    c.water(f.on((x0 + x1) / 2, 0.745, deep / 2), (x1 - x0) / 2 - t, deep / 2 - t, vec(0.075, 0.070, 0.050), True)
    for p, kind in (((5.44, 0.33), "slip"), ((5.92, 0.26), "wood"), ((6.28, 0.35), "slip")):
        h = f.on(p[0], 0.700, p[1], turn=g.uniform(0, 360)).on(0, 0, 0, roll=g.uniform(8, 17))
        c.dish(h, 0.12, kind, 14)
    c.bowl(f.on(6.08, 0.725, 0.42, roll=-12), 0.085, 0.05, "wood")
    for x, z in ((5.17, 0.20), (5.18, 0.40)):
        c.mug(f.on(x - 0.02, high, z, turn=g.uniform(0, 360)), 0.042, 0.10, "glaze")
    c.cloth(f.on(6.02, high + 0.002, deep - 0.035), 0.24, 0.26, 0.10, "apron", 2.0, 0.045, 0.62)
    k.solid(f, (x0, x1), (0, deep), (0, high))
    # The shutter of the window, folded back on the wall.
    boards_of(c, f, (5.99, 6.38), (1.53, 2.54), (0.030, 0.052), WORN * vec(0.62, 0.60, 0.56), 0.13, "y")
    for y in (1.70, 2.36):
        c.plank(f, (6.01, 6.36), (y - 0.035, y + 0.035), (0.052, 0.074), WORN * 0.48, chip=0.006)
        strap(c, f.on(0, 0, 0.074), 5.95, y, 0.30)
    # A wooden spout brings the water in, below the window, through a hole with boards about it.
    k.plain(k.clay, f, (5.46, 5.66), (1.10, 1.29), (0.0, 0.0195), SOOT * 0.8, skip="b")
    for a, b, lo, hi in ((5.42, 5.475, 1.09, 1.33), (5.645, 5.70, 1.10, 1.32), (5.475, 5.645, 1.275, 1.325)):
        c.plank(f, (a, b), (lo, hi), (0.0, 0.036), WORN * 0.55, "y" if hi - lo > b - a else "x", chip=0.005)
    q = [f.at(5.56, 1.20, -0.02), f.at(5.56, 1.15, 0.30)]
    way = unit(q[1] - q[0])
    ring = [(-0.055, 0.035), (-0.055, -0.03), (0.055, -0.03), (0.055, 0.035), (0.035, 0.035), (0.030, -0.012), (-0.030, -0.012), (-0.035, 0.035), (-0.055, 0.035)]
    up = np.cross(f.x, way) * (1 if np.cross(f.x, way)[1] > 0 else -1)
    p = np.array([[e + f.x * a + up * b for a, b in ring] for e in q])
    c.grid("split", p, np.array([[0], [1]]), np.linspace(0, 1, 9)[None], tint=0.62, up=None, flat=True)
    k.knee(f.at(5.56, 0.98, 0.01), f.at(5.56, 1.13, 0.17), WORN * 0.6, 0.045, 0.045, 0.01)
    c.put("split", p[1], [(0, 1, 6, 7), (1, 2, 5, 6), (2, 3, 4, 5)], c.spot("split", np.linspace(0, 1, 9), np.linspace(0, 1, 9)), 0.5, up=way)
    # --- the tub on its stand
    h = HOUSE.on(18.02, 0, 17.24)
    for a in round_about(3, 0.4):
        k.beam(h.at(0.30 * cos(a), 0, 0.30 * sin(a)), h.at(0.20 * cos(a), 0.40, 0.20 * sin(a)), 0.055, 0.055, WORN * 0.45, up=h.z, chip=0.006)
    for a, b in ((-0.15, -0.01), (0.01, 0.16)):
        c.plank(h, (a, b), (0.38, 0.415), (-0.26, 0.26), WORN * 0.5, "z")
    c.tub(h.on(0, 0.415, 0), 0.285, 0.33, 1.14, vec(0.066, 0.056, 0.038), ears=True, n=26)
    for p, turn, tip, kind in (((-0.11, -0.05), 30, 15, "slip"), ((0.05, -0.13), 100, 19, "wood"), ((0.13, 0.09), 200, 12, "slip")):
        c.dish(h.on(p[0], 0.415 + 0.224, p[1], turn=turn).on(0, 0, 0, roll=tip), 0.12, kind, 14)
    for j in range(14):
        # Fat that has set, and straw: one scours with that, and with sand.
        a, d = g.uniform(0, 2 * pi), 0.25 * g.random() ** 0.5
        if j % 2:
            c.turned("clay", h.on(d * cos(a), 0.415 + 0.2372, d * sin(a)), [(g.uniform(0.008, 0.026), 0), (0, 0.0012)], 7, 0.3, tint=vec(0.20, 0.175, 0.12))
        else:
            q = h.on(d * cos(a), 0.415 + 0.238, d * sin(a), turn=g.uniform(0, 360))
            k.tint(k.clay, vec(0.30, 0.23, 0.11), 0)
            k.clay.face([q.at(-0.03, 0, 0), q.at(0, 0, 0.0016), q.at(0.03, 0, 0), q.at(0, 0, -0.0016)], UP, [(0, 0)] * 4)
    k.drum(h, 0.34, (0, 0.8))
    # --- the table where it drips
    e = r.w["end"]
    f = e.f
    x0, x1, z0, z1, high = 2.02, 3.44, 0.17, 0.62, 0.82
    c.top(f, (x0, x1), (z0, z1), high, 0.045, 3, vec(0.66, 0.52, 0.36), fine=0.08)
    for x in (x0 + 0.08, x1 - 0.08):
        for z in (z0 + 0.06, z1 - 0.06):
            k.beam(f.at(x, 0, z), f.at(x, high - 0.045, z), 0.07, 0.07, WORN * 0.48, up=f.z, chip=0.008, cut=0.3)
    c.plank(f, (x0 + 0.08, x1 - 0.08), (high - 0.15, high - 0.045), (z1 - 0.075, z1 - 0.045), WORN * 0.5)
    boards_of(c, f, (x0 + 0.05, x1 - 0.05), (0.19, 0.215), (z0 + 0.02, z1 - 0.04), WORN * 0.4, 0.15)
    k.solid(f, (x0, x1), (0.0, z1), (0, high))
    y = high + 0.002
    # Bowls upside down, and a rack with plates on their edges.
    for j, (x, z, kind) in enumerate(((2.16, 0.47, "wood"), (2.38, 0.49, "buff"), (2.27, 0.28, "wood"), (2.59, 0.45, "wood"))):
        rr = (0.092, 0.088, 0.085, 0.090)[j]
        c.turned(kind, f.on(x, y, z), [(rr, 0), (rr * 1.01, 0.008), (rr * 0.93, 0.030), (rr * 0.74, 0.050), (rr * 0.50, 0.060), (rr * 0.50, 0.070), (rr * 0.42, 0.070), (rr * 0.38, 0.061), (0, 0.060)], 14, 0.012, spread=0.15, tones=[1, 1, 1, 1, 0.7, 1, 1, 0.5, 0.6], **({} if kind == "buff" else dict(top=True)))
    c.pile(f.on(2.90, y, 0.44, roll=2), "wood", 0.088, 3)
    for j, (x, z, rr, kind) in enumerate(((3.16, 0.38, 0.125, "slip"), (3.17, 0.385, 0.115, "wood"), (3.15, 0.39, 0.118, "wood"))):
        c.turned("buff" if kind == "slip" else kind, f.on(x, y + 0.016 * j, z, roll=g.uniform(-4, 4)), [(rr, 0), (rr * 0.98, 0.006), (rr * 0.64, 0.024), (0, 0.025)], 15, 0.014, top=True, tint=0.85)
    for j in range(4):
        c.spoon(f.on(2.72 + 0.03 * j, y, 0.27 + 0.014 * j, turn=g.uniform(-25, 5)), 0.17, g.uniform(0.7, 1.1))
    # Below: kettles with their bottoms up, and the sand to scour them with.
    c.kettle(f.on(2.33, 0.216, 0.40), 0.16, 0.20, "iron", None)
    c.turned("copper", f.on(2.74, 0.216, 0.40), [(0.15, 0.0), (0.145, 0.02), (0.14, 0.06), (0.15, 0.12), (0.12, 0.18), (0, 0.20)], 18, 0.006, tint=COPPER * 0.4, tones=[1.2, 1.1, 1, 0.6, 0.35, 0.25], shine=0.8)
    c.pail(f.on(3.14, 0.216, 0.40, turn=20), 0.11, 0.19, None)
    # The shelf over it, where mugs stand on their heads, and under it a rail for the towels.
    y = 1.58
    c.top(f, (1.98, 2.98), (0.0, 0.22), y, 0.030, 1, vec(0.55, 0.42, 0.28), fine=0.08)
    for x in (2.08, 2.88):
        c.bracket(f, x, y - 0.030, 0.18)
    for j, (x, z) in enumerate(((2.05, 0.155), (2.15, 0.15), (2.11, 0.06), (2.28, 0.13), (2.48, 0.16), (2.58, 0.15), (2.53, 0.065), (2.63, 0.06), (2.69, 0.155), (2.90, 0.11))):
        h = f.on(x + g.uniform(-0.01, 0.01), y, z + g.uniform(-0.01, 0.01), turn=g.uniform(0, 360))
        rr, hh = g.uniform(0.038, 0.044), g.uniform(0.09, 0.115)
        kind = g.choice(["buff", "glaze", "buff", "buff"])
        c.turned(kind, h, [(rr * 0.74, 0), (rr * 0.80, hh * 0.05), (rr * 1.12, hh * 0.36), (rr * 0.98, hh * 0.58), (rr * 0.74, hh * 0.76), (rr * 0.80, hh), (rr * 0.72, hh), (0, hh * 0.72)], 15, 0.012, spread=0.14, tones=[0.8, 1, 1, 1, 1, 1, 0.8, 0.3])
        c.tube(kind, world(h, bent([(rr * 1.02, hh * 0.46, 0), (rr * 1.42, hh * 0.56, 0), (rr * 1.36, hh * 0.84, 0), (rr * 0.76, hh * 0.88, 0)], 2)), rr * 0.13, 5, oval=1.5, side=h.z, tint=0.85)
    rail = 1.34
    k.pole(f.at(0.95, rail, 0.10), f.at(1.72, rail, 0.10), 0.014, WORN * 0.6, k.oak, 7)
    for x in (1.0, 1.67):
        c.plank(f, (x - 0.02, x + 0.02), (rail - 0.03, rail + 0.05), (0.0, 0.12), WORN * 0.5, "z")
    c.draped(f.on(1.18, rail - 0.014, 0.10), drape.over(21, 0.33, 0.50, 0.32, askew=0.12, edge=0.017, gather=0.74, wall=-0.085), "towel", vec(0.92, 0.88, 0.80), (30, 28))
    c.draped(f.on(1.50, rail - 0.014, 0.10), drape.over(22, 0.30, 0.36, 0.42, askew=-0.2, edge=0.017, gather=0.72, wall=-0.085), "apron", 0.9, (30, 28))
    # Pans of iron, on nails.
    for x, y, rr, long in ((0.34, 1.96, 0.13, 0.30), (0.66, 2.02, 0.11, 0.30)):
        against(c, f, x, y, rr, long, "iron")
    c.dip(f.on(2.40, high + 0.002, 0.28, turn=-60), 0.075, lit=False)
    c.pail(HOUSE.on(17.30, 0, 17.02, turn=60), 0.13, 0.25, vec(0.10, 0.10, 0.085))
    k.drum(HOUSE.on(17.30, 0, 17.02), 0.16, (0, 0.26))
    # Slats to stand on, where the floor is never dry.
    for j in range(6):
        v = 16.34 + 0.082 * j
        c.plank(HOUSE, (17.62 - g.uniform(0, 0.07), 18.50 + g.uniform(0, 0.09)), (0.024, 0.040 + g.uniform(0, 0.012)), (v, v + g.uniform(0.048, 0.074)), WORN * g.uniform(0.30, 0.58), chip=0.010)
    for u in (17.74, 18.40):
        c.plank(HOUSE, (u - 0.03, u + 0.03), (0.0, 0.024), (16.34, 16.82), WORN * 0.35, "z", chip=0)


def wet(c):
    """Rags that dry between the hearth and the post, and the water that always stands on the flags there."""
    f, g = c.room.w["east"].f, c.r
    a, b = f.at(4.98, 1.96, 0.80), f.at(6.60, 2.00, 0.11)
    line = lambda t: a + (b - a) * t - UP * 0.05 * sin(pi * t)
    c.rope([line(t) for t in np.linspace(0, 1, 8)], 0.0035, 0, 4)
    c.tube("split", [a - f.x * 0.03 - UP * 0.008, a + f.x * 0.045 + UP * 0.010], [0.015, 0.012], 7, tint=0.55)
    c.iron([a - f.x * 0.05, a + f.x * 0.012, a + f.x * 0.016 + UP * 0.030], 0.009, 5)
    c.rope([a + 0.013 * (UP * cos(e) + f.z * sin(e)) for e in np.linspace(0, 2 * pi, 7)], 0.0035, 0, 4)
    way = unit((b - a) * vec(1, 0, 1))
    for t, wide, front, back, kind, tint in ((0.46, 0.20, 0.24, 0.36, "apron", vec(1.25, 1.24, 1.22)), (0.72, 0.28, 0.40, 0.22, "apron", vec(1.35, 1.27, 1.15))):
        h = HOUSE.on()
        h.o, h.x, h.y = line(t) + UP * 0.004, way, UP
        h.z = np.cross(h.x, h.y)
        c.draped(h, drape.over(int(t * 100), wide * 1.10, front, back, askew=0.25, sag=0.012, gather=0.72, bend=0.05), kind, tint, (24, 26), pane=-f.z)
    for u, v, rr in ((17.95, 16.62, 0.20), (17.60, 16.72, 0.11), (18.30, 16.28, 0.15)):
        c.turned("clay", HOUSE.on(u, -0.004, v), [(rr, 0), (rr * 0.5, 0.0012), (0, 0.0012)], 15, 0.30, tint=vec(0.050, 0.046, 0.038), shine=1.5, oval=0.7)


def against(c, f, x, y, r, long, metal="iron"):
    """A pan on a nail: its foot lies against the wall, and one looks into it."""
    c.nail(f, x, y, 0.016, 0.008)
    c.iron([f.at(x, y - 0.006, 0.0), f.at(x, y - 0.003, 0.050), f.at(x, y + 0.010, 0.078)], 0.0042, 5)
    high, rise = 0.042, 0.02
    h = f.on(x, y, 0.012).on(0, 0, 0, roll=c.r.uniform(-3, 3)).on(0, -(r + long + 0.018) - 0.016, 0)
    q = HOUSE.on()
    q.o, q.x, q.y = h.o, h.y, h.z
    q.z = np.cross(q.x, q.y)
    c.pan(q, r, high, long, metal, "steel" if metal == "iron" else "tinned", rise - high + 0.03)


def larder_side(c):
    """North of the table: the bench for roots and what came from the quay, the trough for the dough, and the bread."""
    c.of(CLEFT)
    r, k, g = c.room, c.k, c.r
    w = r.w["front"]
    f = w.f
    x0, x1, deep, high = 3.74, 5.20, 0.58, 0.86
    c.of(SILVER)
    c.top(f, (x0, x1), (0.01, deep), high, 0.05, 3, vec(0.72, 0.62, 0.50), fine=0.050)
    c.of(CLEFT)
    for x in (x0 + 0.07, x1 - 0.07):
        for z in (0.09, deep - 0.07):
            k.beam(f.at(x, 0, z), f.at(x, high - 0.05, z), 0.085, 0.085, WORN * 0.5, up=f.z, chip=0.010, cut=0.3)
    c.plank(f, (x0 + 0.07, x1 - 0.07), (high - 0.17, high - 0.05), (deep - 0.09, deep - 0.055), WORN * 0.52)
    boards_of(c, f, (x0 + 0.04, x1 - 0.04), (0.17, 0.195), (0.03, deep - 0.05), WORN * 0.42, 0.17)
    k.solid(f, (x0, x1), (0, deep), (0, high))
    y = high + 0.002
    b = f.on(x0 + 0.27, y, 0.30, turn=8)
    c.basket(b, 0.185, 0.085, 1.15, oval=0.78)
    for j, (x, z, t, lift) in enumerate(((-0.14, -0.06, 10, 0.03), (-0.15, 0.03, -6, 0.032), (-0.12, 0.085, 5, 0.030), (-0.13, 0.0, 22, 0.062), (-0.10, -0.03, -18, 0.066))):
        c.fish(b.on(x, lift, z, turn=t), g.uniform(0.25, 0.30), "herring", g.uniform(-0.03, 0.03), g.uniform(0.9, 1.1), n=6)
    c.basket(f.on(x0 + 0.72, y, 0.27), 0.15, 0.12, 1.2, "over")
    c.heap_of(f.on(x0 + 0.72, y + 0.06, 0.27), "turnip", 15, 0.155, 0.040, 0.12)
    for j in range(8):
        c.carrot(f.on(x0 + 0.93 + g.uniform(-0.015, 0.02), y + (0.024 if j > 4 else 0), 0.36 + (0.026 * j if j < 5 else 0.026 * (j - 5) + 0.030), turn=g.uniform(-7, 7)), g.uniform(0.16, 0.21), g.uniform(0.012, 0.017), green=True, tint=vec(0.90, 0.98, 1.20) * g.uniform(0.75, 1.05))
    c.cabbage(f.on(x0 + 1.32, y, 0.20, turn=40), 0.090, 6)
    c.cabbage(f.on(x0 + 1.34, y, 0.43, turn=10), 0.078, 5, 0.95)
    c.bowl(f.on(x0 + 0.52, y, 0.47), 0.085, 0.05, "buff")
    for j, (a, d, lift) in enumerate(((0.3, 0.031, 0.030), (2.4, 0.031, 0.030), (4.5, 0.031, 0.030), (1.2, 0.004, 0.062))):
        c.egg(f.on(x0 + 0.52 + d * cos(a), y + lift, 0.47 + d * sin(a), turn=g.uniform(0, 360)).on(0.026, 0, 0, roll=90))
    # Under it.
    c.basket(f.on(x0 + 0.33, 0.197, 0.31), 0.19, 0.20, 1.18, "ears", oval=0.9, tint=0.9)
    c.heap_of(f.on(x0 + 0.33, 0.30, 0.31), "onion", 17, 0.20, 0.039, 0.07, oval=0.9, n=11)
    c.sack(f.on(x0 + 0.80, 0.196, 0.31), 0.185, 0.42, open_=True, full="turnip", tint=0.85)
    c.heap_of(f.on(x0 + 0.80, 0.196 + 0.345, 0.31), "turnip", 14, 0.17, 0.046, 0.08, oval=0.85, n=9)
    c.crock(f.on(x0 + 1.20, 0.196, 0.31), 0.135, 0.34, "glaze", True)
    # A rail with the ladles over it, and a shelf with pots over that.
    c.plank(f, (x0 - 0.02, x1), (1.70, 1.765), (0.0, 0.028), WORN * 0.55)
    for dx, kind, long, rr in ((0.08, "ladle", 0.40, 0.045), (0.17, "skimmer", 0.43, 0.040), (0.34, "fork", 0.46, 0.03), (0.42, "ladle", 0.31, 0.034), (0.63, "turner", 0.40, 0.04), (0.84, "skimmer", 0.36, 0.050), (0.94, "ladle", 0.45, 0.056)):
        x = x0 + dx
        c.iron([f.at(x, 1.735, 0.028), f.at(x, 1.735, 0.05), f.at(x, 1.75, 0.056)], 0.0032, 4)
        c.ladle(f.at(x, 1.742, 0.048), long, rr, kind, unit(f.z + f.x * g.uniform(-0.5, 0.5)))
    h = f.on(x0 + 1.10, 1.735, 0.03)
    for j, (x, what) in enumerate(((0.0, 1), (0.14, 2), (0.26, 3))):
        c.nail(f, x0 + 1.10 + x, 1.735, 0.030, 0.007)
    c.herbs(f.at(x0 + 1.12, 1.73, 0.095), 0.30, wide=0.07)
    c.strung(f.at(x0 + 1.33, 1.74, 0.060), 0.42, "garlic", 13, 0.027)
    y = 2.05
    c.top(f, (x0 - 0.04, x1 - 0.02), (0.0, 0.26), y, 0.032, 1, vec(0.48, 0.35, 0.22), fine=0.10)
    for x in (x0 + 0.05, x1 - 0.12):
        c.bracket(f, x, y - 0.030, 0.21)
    c.crock(f.on(x0 + 0.10, y, 0.135), 0.095, 0.23, "buff", True)
    c.jug(f.on(x0 + 0.34, y, 0.135, turn=40), 0.085, 0.25, "glaze")
    c.crock(f.on(x0 + 0.57, y, 0.13), 0.08, 0.18, "glaze", True)
    c.pipkin(f.on(x0 + 0.80, y, 0.13, turn=200), 0.085, 0.14, "buff")
    c.basket(f.on(x0 + 1.06, y, 0.135), 0.095, 0.11, 1.15)
    c.crock(f.on(x0 + 1.30, y, 0.13), 0.085, 0.21, "soot", True)
    # --- the kneading trough
    x0, x1, z0, z1, high = 5.60, 6.84, 0.10, 0.58, 0.78
    lean = 0.055
    for z, s in ((z0, -1), (z1, 1)):
        q = [f.at(x0, 0.44, z - s * lean), f.at(x1, 0.44, z - s * lean), f.at(x1, high, z), f.at(x0, high, z)]
        k.beam((q[0] + q[3]) / 2, (q[1] + q[2]) / 2, 0.026, 0.345, WORN * 0.68, up=unit(q[3] - q[0]), chip=0.006, cut=0.25)
    for x in (x0 + 0.05, x1 - 0.05):
        c.plank(f, (x - 0.014, x + 0.014), (0.43, high + 0.015), (z0 + 0.035, z1 - 0.035), WORN * 0.6, "y")
        for z in (z0 + 0.04, z1 - 0.04):
            k.beam(f.at(x, 0, z), f.at(x, 0.46, z), 0.065, 0.065, WORN * 0.45, up=f.z, chip=0.006, cut=0.3)
    c.plank(f, (x0 + 0.05, x1 - 0.05), (0.43, 0.455), (z0 + 0.05, z1 - 0.05), WORN * 0.55)
    s, t = np.meshgrid(np.linspace(0, 1, 15), np.linspace(0, 1, 9))
    px, pz = x0 + 0.07 + (x1 - x0 - 0.14) * s, z0 + 0.03 + (z1 - z0 - 0.06) * t
    n = noise(np.stack([px * 4, pz * 6, 0 * px], -1).reshape(-1, 3), 41).reshape(px.shape)
    c.grid("dough", world(f, np.stack([px, 0.66 + 0.030 * n + 0.055 * np.exp(-(((s - 0.34) / 0.20) ** 2) - ((t - 0.5) / 0.4) ** 2), pz], -1)), s, t, up=UP, tint=vec(0.95, 0.93, 0.90), tones=0.92 + 0.12 * n)
    # Its lid is put half over it, and on the lid is the sieve.
    boards_of(c, f, (x0 + 0.62, x1 + 0.03), (high + 0.016, high + 0.040), (z0 - 0.03, z1 + 0.03), WORN * vec(0.78, 0.72, 0.64), 0.16)
    y = high + 0.041
    h = f.on(x0 + 0.90, y, 0.33)
    c.turned("wood", h, [(0.155, 0.0), (0.157, 0.085), (0.149, 0.085), (0.148, 0.02)], 22, tint=0.85, by=[0.6, 0.3, 0.3, 0.6], turn=0)
    c.turned("sacking", h.on(0, 0.018, 0), [(0.150, 0), (0, -0.004)], 18, top=True, tint=0.9)
    c.turned("dough", h.on(0.02, 0.017, 0.01), [(0.10, 0), (0.06, 0.012), (0, 0.018)], 12, 0.1, top=True)
    c.bowl(f.on(x1 - 0.12, y, 0.22), 0.085, 0.055, "wood", 14, "dough")
    c.cloth(f.on(x0 + 0.34, high + 0.004, z1 - 0.004), 0.34, 0.30, 0.16, "apron", 2.6, 0.026, vec(0.95, 0.90, 0.80), (19, 14))
    k.solid(f, (x0, x1), (0, z1), (0, high))
    c.sack(f.on(x0 + 0.34, 0.0, 0.33), 0.155, 0.40)
    c.basket(f.on(x0 + 0.84, 0.0, 0.34), 0.17, 0.20, 1.12, tint=0.8)
    # --- the bread on its two boards
    for y in (1.32, 1.70):
        c.top(f, (x0 - 0.08, x1 + 0.10), (0.0, 0.29), y, 0.030, 1, vec(0.62, 0.48, 0.33), fine=0.07)
        for x in (x0 + 0.02, (x0 + x1) / 2, x1):
            c.bracket(f, x, y - 0.030, 0.23)
    for y, x, z, rr, high_, tint, long in ((1.32, 0.09, 0.15, 0.135, 0.090, 0.95, 1.0), (1.32, 0.35, 0.13, 0.115, 0.075, 1.15, 1.0), (1.32, 0.56, 0.17, 0.095, 0.070, 0.80, 1.0), (1.32, 1.10, 0.14, 0.14, 0.085, 1.0, 1.0),
                                          (1.70, 0.10, 0.14, 0.10, 0.065, 0.8, 1.9), (1.70, 0.12, 0.21, 0.085, 0.060, 1.1, 2.1), (1.70, 0.47, 0.15, 0.13, 0.095, 0.92, 1.0), (1.70, 0.92, 0.14, 0.12, 0.080, 1.1, 1.0), (1.70, 1.15, 0.16, 0.105, 0.075, 0.85, 1.0)):
        c.loaf(f.on(x0 + x, y, z, turn=g.uniform(0, 360) if long == 1 else g.uniform(-8, 8)), rr, high_, tint, long)
    for y, x, z, rr, tint in ((1.32 + 0.050, 0.215, 0.15, 0.112, 1.05), (1.32 + 0.034, 0.455, 0.12, 0.10, 0.9), (1.70 + 0.040, 1.03, 0.13, 0.10, 1.0)):
        c.loaf(f.on(x0 + x, y, z, turn=g.uniform(0, 360), roll=g.uniform(-10, 10), pitch=g.uniform(-8, 8)), rr, 0.078, tint)
    c.skin("towel", f.on(x0 + 0.80, 1.322, 0.16), lambda s, t: ((s - 0.5) * 0.26, 0.010 + 0.016 * np.sin(pi * t) + 0.004 * np.sin(12 * s), (t - 0.5) * 0.22), (8, 6), (0, 0.6), (0, 0.5), up=(0, 1, 0))
    y = 2.10
    c.top(f, (x0 - 0.08, x1 + 0.10), (0.0, 0.25), y, 0.030, 1, vec(0.46, 0.34, 0.22), fine=0.11)
    for x in (x0 + 0.02, x1):
        c.bracket(f, x, y - 0.030, 0.20)
    for j in range(4):
        c.basket(f.on(x0 + 0.10 + 0.004 * j, y + 0.034 * j, 0.13), 0.10, 0.07, 1.18, tint=0.85 + 0.1 * (j % 2), n=16)
    c.cask(f.on(x0 + 0.38, y, 0.125), 0.10, 0.23, n=16)
    c.crock(f.on(x0 + 0.66, y, 0.125), 0.095, 0.24, "buff", True)
    c.crock(f.on(x0 + 0.92, y, 0.125), 0.085, 0.20, "glaze")
    c.cheese(f.on(x0 + 1.20, y, 0.125), 0.11, 0.075)
    c.cheese(f.on(x0 + 1.205, y + 0.076, 0.13), 0.10, 0.07, tint=0.9)
    # Flour in its cask, with the lid leaning on it, and the block for the wood.
    q = HOUSE.on(18.27, 0, 11.44)
    c.cask(q, 0.225, 0.70, lid=False)
    c.turned("dough", q.on(0, 0.55, 0), [(0.19, 0), (0.12, 0.03), (0, 0.035)], 16, 0.08, top=True, tint=1.08)
    c.turned("wood", q.on(0.02, 0.58, 0.0, roll=-20), [(0, 0), (0.05, 0.0), (0.06, 0.035), (0.055, 0.035), (0, 0.008)], 10, top=True, tint=0.7)
    b = HOUSE.on(18.64, 0, 12.03)
    c.tube("bark", [b.at(0, 0, 0), b.at(0.005, 0.20, 0), b.at(0, 0.38, 0)], [0.165, 0.150, 0.155], 14, ends=False, tint=0.9)
    c.turned("block", b.on(0, 0.38, 0), [(0.155, 0), (0.10, 0.004), (0, 0.002)], 14, 0.02, top=True, tint=0.9)
    k.drum(b, 0.16, (0, 0.4))
    # The hatchet in it.
    a, e = b.at(-0.03, 0.43, 0.02), b.at(-0.36, 0.66, 0.10)
    c.tube("split", bent([a, (a + e) / 2 + UP * 0.012, e], 3), [0.013, 0.014, 0.014, 0.013, 0.013, 0.014, 0.016], 7, tint=0.7, oval=1.4, side=UP)
    way = unit(e - a)
    down = unit(vec(0, -1, 0) + way * (-0.25))
    side = unit(np.cross(way, UP))
    p = lambda u, v, s: a + way * u + down * v + side * s
    ring = [[p(-0.030, -0.025, s * 0.014), p(0.030, -0.025, s * 0.014), p(0.034, 0.030, s * 0.010), p(0.060, 0.085, 0.0), p(-0.045, 0.085, 0.0), p(-0.034, 0.030, s * 0.010)] for s in (-1, 1)]
    for s, q in zip((-1, 1), ring):
        c.put("iron", q, [(0, 1, 2, 5), (5, 2, 3, 4)], np.zeros((6, 2)) + np.array([(u * 0.1, v * 0.1) for u, v in ((0, 0), (1, 0), (1, 1), (1, 2), (0, 2), (0, 1))]), STEEL * 1.3, tones=[0.6, 0.6, 1, 1.8, 1.8, 1], up=side * s, shine=0.6)
    c.put("iron", [ring[0][0], ring[0][1], ring[1][1], ring[1][0]], [(0, 1, 2, 3)], np.zeros((4, 2)), STEEL, up=-down)
    for s, (i, j) in ((1, (1, 2)), (-1, (0, 5))):
        c.put("iron", [ring[0][i], ring[0][j], ring[1][j], ring[1][i]], [(0, 1, 2, 3)], np.zeros((4, 2)), STEEL, up=way * s)


def west_side(c):
    """By the larder door the casks and the pails, and by the kitchen door what one puts on and what waits to be peeled."""
    c.of(None)
    r, k, g = c.room, c.k, c.r
    c.cask(HOUSE.on(11.50, 0, 11.55, turn=30), 0.29, 0.78)
    q = HOUSE.on(11.47, 0, 12.18)
    c.cask(q, 0.245, 0.62, lid=False)
    c.turned("clay", q.on(0, 0.50, 0), [(0.205, 0), (0.10, 0.002), (0, 0)], 18, tint=vec(0.085, 0.085, 0.07), shine=1.2)
    for j in range(13):
        # Herring in brine, packed as they were on the quay, and half of them are gone.
        t = (20, 95, 160, 48, 120, 5, 75, 140, 30, 110, 170, 60, 88)[j]
        m = q.on(g.normal(0, 0.065), 0.482 + 0.0045 * j, g.normal(0, 0.065), turn=t, roll=g.uniform(-8, 8))
        c.fish(m.on(-0.115, 0, 0), g.uniform(0.215, 0.245), "fish", g.uniform(-0.05, 0.05), g.uniform(0.55, 0.85), n=7)
    c.ladle(q.at(0.185, 0.70, 0.02), 0.28, 0.045, "ladle", HOUSE.x)
    # On the lidded one: a jug, and a cup to taste with.
    c.jug(HOUSE.on(11.44, 0.754, 11.47, turn=80), 0.085, 0.24, "glaze")
    c.mug(HOUSE.on(11.63, 0.754, 11.58, turn=10), 0.042, 0.10, "wood")
    w = r.w["west"]
    f = w.f
    # The yoke on its pegs, the broom and the mop beside the dresser.
    for x in (5.60, 6.25):
        c.tube("split", [f.at(x, 1.755, 0.0), f.at(x, 1.795, 0.20)], [0.027, 0.024], 7, tint=0.55)
    y = lambda s: 1.80 + 0.055 * np.cos((s - 0.5) * 2 * pi) * 0.6
    s = np.linspace(0, 1, 11)
    c.tube("split", [f.at(5.45 + 0.98 * e, y(e), 0.075) for e in s], [0.018, 0.022, 0.028, 0.036, 0.045, 0.048, 0.045, 0.036, 0.028, 0.022, 0.018], 9, oval=1.3, side=f.z, tint=0.55)
    for e in (0.03, 0.97):
        c.rope([f.at(5.45 + 0.98 * e, y(e) + 0.02, 0.075), f.at(5.45 + 0.98 * e, 1.5, 0.078), f.at(5.45 + 0.98 * e, 1.22, 0.075)], 0.0055, 2, 5)
        c.hook(f.at(5.45 + 0.98 * e, 1.23, 0.075), 0.06, 0.005, f.x)
    c.broom(f.at(5.42, 1.48, 0.05), f.at(5.38, 0.02, 0.24))
    # --- by the other door
    c.plank(f, (0.22, 1.78), (1.74, 1.83), (0.0, 0.028), TIMBER * 0.75)
    for j, x in enumerate((0.34, 0.66, 0.98, 1.30, 1.64)):
        c.tube("split", [f.at(x, 1.78, 0.02), f.at(x, 1.815, 0.145)], [0.013, 0.012], 6, tint=0.6)
    for x, long, hem, seed, kind, tint in ((0.62, 0.74, 0.98, 3, "apron", 1.15), (0.98, 0.95, 1.15, 4, "sacking", vec(0.62, 0.52, 0.46)), (1.36, 0.82, 1.05, 8, "apron", vec(0.90, 0.90, 0.98))):
        c.draped(f.on(x, 1.80, 0), drape.cloak(seed, long, hem, 0.42, 0.085, 0.022, rail=(-0.10, 0.10, 0.03), bend=0.05, thick=0.012), kind, tint, (30, 46))
    c.hung(f.on(1.64, 1.80, 0.045), 0.20, 0.34, "sacking", 2)
    c.sack(f.on(1.48, 0, 0.30), 0.225, 0.58)
    c.sack(f.on(1.00, 0, 0.27, turn=40), 0.215, 0.44, open_=True, full="dough", tint=0.95)
    b = f.on(0.62, 0, 0.66)
    c.basket(f.on(1.30, 0, 0.72, turn=20), 0.17, 0.15, 1.2, "over")
    c.heap_of(f.on(1.30, 0.06, 0.72), "apple", 15, 0.17, 0.036, 0.10)
    k.drum(f.on(1.30, 0, 0.72), 0.2, (0, 0.3))
    # A stool, and the pail for the peel.
    q = HOUSE.on(17.88, 0, 15.98, turn=20)
    c.turned("wood", q, [(0.0, 0.356), (0.148, 0.356), (0.156, 0.361), (0.157, 0.388), (0.150, 0.394), (0, 0.392)], 17, 0.010, top=True, tint=vec(0.62, 0.56, 0.50), tones=[0.5, 0.5, 0.55, 0.62, 1.1, 1.05])
    for a in round_about(3, 0.4):
        c.tube("split", [q.at(0.185 * cos(a), 0, 0.185 * sin(a)), q.at(0.09 * cos(a), 0.36, 0.09 * sin(a))], [0.016, 0.018], 6, tint=0.55)
    b = q.on(0.01, 0.394, 0.0, turn=40)
    c.bowl(b, 0.115, 0.065, "wood", 14, tint=0.8)
    for j, (x, z, y) in enumerate(((-0.035, 0.02, 0.014), (0.038, 0.030, 0.014), (0.005, -0.040, 0.016), (0.0, 0.01, 0.050))):
        c.bulb(b.on(x, y, z, turn=70 * j, roll=g.uniform(-40, 40)), 0.032, "turnip", n=8)
    k.drum(q, 0.155, (0, 0.40))


def plucking(c):
    """Between the dresser and the way to the door somebody sat and plucked hens until the fire had to be seen to. The churn waits for
    whoever comes by with nothing in their hands."""
    c.of(ASH)
    k, g = c.k, c.r
    f = HOUSE.on(12.62, 0, 14.25, turn=86)
    c.top(f, (-0.60, 0.60), (-0.135, 0.135), 0.44, 0.045, 1, vec(0.70, 0.54, 0.37), fine=0.075)
    for sx in (-1, 1):
        for sz in (-1, 1):
            c.tube("split", [f.at(sx * 0.46, 0.41, sz * 0.07), f.at(sx * 0.53, 0.0, sz * 0.125)], [0.021, 0.018], 7, tint=0.6)
    k.solid(f, (-0.6, 0.6), (-0.14, 0.14), (0, 0.44))
    y = 0.442
    c.fowl(f.on(-0.12, y, 0.0, turn=12), 0.25, 1.0, "raw")
    c.fowl(f.on(0.42, y, 0.02, turn=196), 0.23, 0.94, "raw")
    c.knife(f.on(-0.24, y, 0.07, turn=150), 0.11, 0.020)
    b = HOUSE.on(12.98, 0, 14.72, turn=30)
    c.basket(b, 0.185, 0.24, 1.15, "ears")
    k.drum(b, 0.2, (0, 0.26))

    def feather(p, turn, long, tint, tip=0.0):
        q = HOUSE.on(*p, turn=turn, roll=tip)
        s = np.array([(-0.5, 0.0), (-0.24, 0.12), (0.22, 0.15), (0.5, 0.03), (0.26, -0.11), (-0.2, -0.10)]) * long
        for way in (1,):
            c.put("garlic", [q.at(x, 0.22 * long * (1 - 4 * (x / long) ** 2) - 0.9 * abs(z), z) for x, z in s], [(0, i, i + 1) for i in range(1, 5)], c.spot("garlic", 0.5 + s[:, 1] * 3, 0.5 + s[:, 0] * 2), tint, up=q.y * way)

    a_, d_ = np.meshgrid(np.linspace(0, 2 * pi, 25), np.array([1.0, 0.86, 0.70, 0.52, 0.32, 0.14, 0.0]))
    n_ = noise(np.stack([np.cos(a_) * d_ * 3.4, np.sin(a_) * d_ * 3.4, 0 * a_ + 5], -1).reshape(-1, 3), 49).reshape(a_.shape)
    n_[:, -1] = n_[:, 0]
    c.grid("down", world(b, np.stack([0.186 * d_ * np.cos(a_), 0.172 + 0.075 * (1 - d_**2) + 0.022 * n_ * (d_ < 1), 0.186 * d_ * np.sin(a_)], -1)), 0.5 + 0.48 * d_ * np.cos(a_), 0.5 + 0.48 * d_ * np.sin(a_), up=UP, tones=(0.92 + 0.30 * n_) * np.interp(d_, [0.8, 1.0], [1.0, 0.45]), tint=1.35)
    for _ in range(12):
        a, d = g.uniform(0, 2 * pi), 0.165 * g.random() ** 0.5
        feather((12.98 + d * cos(a), 0.180 + 0.080 * (1 - (d / 0.186) ** 2), 14.72 + d * sin(a)), g.uniform(0, 360), g.uniform(0.035, 0.070), g.choice([1.25, 1.1, 0.95, 0.7]) * vec(1, 0.93, 0.84), g.uniform(-14, 14))
    for _ in range(16):
        feather((g.normal(12.85, 0.22), 0.006, g.normal(14.5, 0.34)), g.uniform(0, 360), g.uniform(0.03, 0.08), g.choice([1.15, 0.9, 0.5]) * vec(1, 0.9, 0.78), g.uniform(-8, 8))
    c.pail(HOUSE.on(12.45, 0, 15.12, turn=70), 0.125, 0.23, vec(0.16, 0.13, 0.10))
    k.drum(HOUSE.on(12.45, 0, 15.12), 0.15, (0, 0.25))
    # The churn.
    q = HOUSE.on(11.98, 0, 12.84)
    c.tub(q, 0.155, 0.70, 0.74, None, (0.06, 0.20, 0.55, 0.92), n=16)
    c.turned("wood", q.on(0, 0.70, 0), [(0.122, 0), (0.122, 0.022), (0.030, 0.026), (0.028, 0.055), (0, 0.055)], 14, tint=0.9, top=True)
    c.tube("split", [q.at(0, 0.70, 0), q.at(0.012, 1.02, 0.004)], [0.013, 0.014], 7, tint=0.8)
    k.drum(q, 0.17, (0, 0.75))


def butchery(c):
    """The block, where half a sheep is being made into joints, and what stands against the legs of the long table."""
    c.of(None)
    k, g = c.k, c.r
    q = HOUSE.on(12.72, 0, 15.86, turn=25)
    c.tube("bark", [q.at(0, 0, 0), q.at(0.008, 0.32, 0), q.at(0, 0.64, 0)], [0.255, 0.235, 0.245], 15, ends=False, tint=0.8)
    top = q.on(0, 0.64, 0)
    c.turned("block", top, [(0.245, -0.002), (0.215, 0.006), (0.12, -0.002), (0, -0.010)], 15, 0.02, top=True, tint=vec(0.80, 0.76, 0.70))
    k.drum(q, 0.25, (0, 0.66))
    # A breast of mutton as it comes off the saw: flat, the ribs in it, and the fat on top.
    m = top.on(-0.03, 0.0, -0.03, turn=14)
    s, t = np.meshgrid(np.linspace(0, 1, 13), np.linspace(0, 1, 7))
    rib = np.cos(2 * pi * 6.5 * s)
    px = (s - 0.5) * (0.33 - 0.03 * t) + 0.01 * np.sin(5 * t)
    pz = (t - 0.5) * (0.21 - 0.05 * s)
    thick = (0.046 - 0.014 * t + 0.005 * rib) * np.clip(np.minimum(np.minimum(s, 1 - s) / 0.07, np.minimum(t, 1 - t) / 0.12), 0.45, 1)
    edge = (s == 0) | (s == 1) | (t == 0) | (t == 1)
    c.grid("raw", world(m, np.stack([px, 0.002 + thick + 0.014 * np.sin(pi * s), pz], -1)), 0.05 + 0.9 * s, 0.05 + 0.9 * t, up=UP, tint=vec(0.80, 0.62, 0.52), tones=(0.96 + 0.10 * rib)[..., None] * np.where(edge, 0.7, 1.0)[..., None] * (1 - np.clip(0.5 + 1.2 * noise(np.stack([s * 3, t * 5, 0 * s], -1).reshape(-1, 3), 77).reshape(s.shape), 0, 1)[..., None] * vec(0.18, 0.42, 0.42)), shine=0.35)
    rim = [(j, 0) for j in range(13)] + [(12, j) for j in range(1, 7)] + [(j, 6) for j in range(11, -1, -1)] + [(0, j) for j in range(5, -1, -1)]
    hi = np.array([(px[j, i], 0.002 + thick[j, i] + 0.014 * sin(pi * s[j, i]), pz[j, i]) for i, j in rim])
    lo = hi * vec(0.97, 0, 0.97) + vec(0, 0.002, 0)
    c.grid("hamcut", world(m, np.stack([hi, lo])), np.abs(np.linspace(0, 6, len(rim)) % 2 - 1)[None] * 0.5 + 0.2, np.array([[0.3], [0.6]]), tint=0.55, shine=0.3)
    for j in range(6):
        # The ends of the ribs, sawn off.
        x = -0.125 + 0.050 * j
        c.tube("garlic", [m.at(x, 0.018, 0.080), m.at(x + 0.002, 0.018, 0.101 + 0.006 * (j % 2))], [0.008, 0.0075], 6, oval=1.5, side=m.x, tint=vec(0.80, 0.66, 0.52))
    # Two chops, a bone, and the cleaver, which stands in the wood.
    for p, t in (((-0.02, 0.125), 30), ((0.07, 0.150), 110)):
        c.turned("raw", top.on(p[0], 0.004, p[1], turn=t), [(0.042, 0.0), (0.046, 0.010), (0.036, 0.020), (0, 0.018)], 10, 0.24, top=True, oval=0.62, tint=vec(0.52, 0.24, 0.20), tones=[1.5, 1.6, 0.9, 0.95], shine=0.4)
    b = [top.at(-0.17, 0.016, 0.04), top.at(-0.12, 0.016, 0.10), top.at(-0.08, 0.016, 0.155)]
    c.tube("garlic", b, [0.013, 0.0075, 0.014], 7, tint=vec(0.90, 0.80, 0.68))
    h = top.on(0.150, 0.050, 0.00, turn=250).on(0, 0, 0, pitch=90)
    c.knife(h.on(-0.10, 0, 0, roll=-9), cleaver=True)
    # Below: a bowl with what the cat hopes for, and a broom of birch.
    c.bowl(HOUSE.on(12.38, 0.004, 15.62), 0.15, 0.085, "slip", 16)
    for j in range(7):
        c.turned("sausage" if j % 2 else "raw", HOUSE.on(12.38 + g.uniform(-0.07, 0.07), 0.03 + 0.008 * j, 15.62 + g.uniform(-0.07, 0.07), roll=g.uniform(-40, 40)), [(0.0, 0), (0.035, 0.008), (0.022, 0.026), (0, 0.03)], 6, 0.25, top=True, tint=vec(0.9, 0.75, 0.7), shine=0.3)
    # Against the legs of the table: peelings for the pig, a heap of trenchers that nobody has washed, and a basket of kale.
    p = HOUSE.on(15.74, 0, 12.98, turn=15)
    c.pail(p, 0.13, 0.25, vec(0.10, 0.085, 0.05))
    for _ in range(12):
        a_, d = g.uniform(0, 2 * pi), 0.11 * g.random() ** 0.5
        c.skin(g.choice(["turnip", "onion", "cabbage"]), p.on(d * cos(a_), 0.183, d * sin(a_), turn=g.uniform(0, 360)), lambda s, t: ((s - 0.5) * 0.06, 0.012 * np.sin(pi * s), (t - 0.5) * 0.03), (2, 1), (0, 0.3), (0.3, 0.6), up=(0, 1, 0))
    k.drum(p, 0.15, (0, 0.26))
    p = HOUSE.on(15.70, 0, 15.98, turn=-20)
    c.basket(p, 0.185, 0.17, 1.2, "ears", oval=0.85, tint=0.85)
    for a_, b_, y in ((-0.09, 0.02, 0.06), (0.08, -0.04, 0.06), (0.01, 0.06, 0.10)):
        c.cabbage(p.on(a_, y, b_, turn=g.uniform(0, 360)), 0.088, 3, 0.9)
    k.drum(p, 0.21, (0, 0.28))


def overhead(c, beam):
    """What hangs to dry and to smoke, over the heads of all who carry something."""
    c.of(None)
    r, k, g = c.room, c.k, c.r
    u, lo = beam
    # A pole on two ropes, near the smoke but not in it.
    y, v = 2.60, 16.12
    a, b = HOUSE.at(11.75, y, v), HOUSE.at(14.35, y + 0.02, v - 0.03)
    c.tube("split", [a, (a + b) / 2 - UP * 0.015, b], [0.026, 0.029, 0.024], 8, tint=0.75)
    for s in (0.06, 0.94):
        p = a + (b - a) * s
        c.rope([p + UP * 0.32 + HOUSE.z * 0.015, p + HOUSE.z * 0.025, p - UP * 0.03, p - HOUSE.z * 0.025, p + UP * 0.32 - HOUSE.z * 0.015], 0.007, 0, 5)
    on = lambda s: a + (b - a) * s - UP * 0.022
    for s, kind in ((0.07, "ham"), (0.18, "ham"), (0.31, "flitch"), (0.68, "ham"), (0.79, "fish"), (0.90, "fish")):
        p = on(s)
        # The string goes round the pole.
        c.rope([p + UP * 0.022 + 0.033 * (UP * cos(e) + HOUSE.z * sin(e)) + HOUSE.x * 0.004 * sin(e * 0.5) for e in np.linspace(0, 2 * pi, 8)], 0.0042, 0, 4)
        if kind == "ham":
            c.ham(c.hook(p + UP * 0.03, 0.045), g.uniform(0.42, 0.49), g.uniform(0.128, 0.150), vec(0.86, 0.90, 0.94), turn=g.uniform(0, 360))
        elif kind == "flitch":
            c.flitch(p, 0.40, 0.72, 232, vec(0.95, 0.88, 0.78))
        else:
            # Its string holds one end of the stick the herring are smoked on.
            c.rope([p, p - UP * 0.16], 0.003, 0, 4)
    a_, b_ = on(0.755) - UP * 0.16, on(0.955) - UP * 0.165
    c.tube("split", [a_, b_], 0.0065, 6, tint=0.6)
    for j in range(15):
        # It goes in at the gill and out at the mouth, and they hang in a row with their bellies one way.
        p = a_ + (b_ - a_) * (j + 0.8) / 15.6
        m = HOUSE.on()
        t = np.radians(g.normal(0, 13))
        long = g.uniform(0.225, 0.265)
        m.x = unit(-UP + 0.10 * g.normal() * HOUSE.x + 0.12 * g.normal() * HOUSE.z)
        m.y = unit(np.cross(HOUSE.z * cos(t) + HOUSE.x * sin(t), m.x))
        m.z = np.cross(m.x, m.y)
        m.o = p + UP * 0.10 * long - m.y * 0.035 * long
        c.fish(m, long, "herring", g.uniform(-0.03, 0.03), vec(1.30, 0.98, 0.56) * g.uniform(0.75, 1.10), fat=g.uniform(0.95, 1.15), n=7)
    c.sausages(on(0.40), on(0.60), 0.34, 6, 0.0185, vec(0.72, 0.98, 1.02))
    c.sausages(on(0.43), on(0.57), 0.20, 5, 0.0165, vec(0.66, 0.84, 0.85))
    # From the joists: herbs and onions between the table and the north wall.
    n = max(1, round((r.v1 - r.v0) / 0.70))
    joist = lambda j: r.v0 + (r.v1 - r.v0) * (j + 0.5) / n
    for uu, j, what in ((15.35, 1, "herb"), (15.62, 1, "onion"), (17.35, 1, "herb"), (17.62, 1, "herb"), (15.20, 3, "garlic"), (15.45, 3, "herb"), (17.25, 4, "herb"), (15.30, 5, "herb"), (12.3, 3, "herb"), (12.55, 3, "herb"), (12.8, 3, "onion"), (17.55, 7, "herb")):
        v = joist(j) + 0.08
        c.nail(HOUSE.on(0, 0, 0), uu, 2.94, v - 0.008, 0.008)
        p = HOUSE.at(uu, 2.94, v + 0.006)
        if what == "herb":
            c.herbs(p, g.uniform(0.28, 0.38), wide=g.uniform(0.07, 0.10), tint=vec(g.uniform(0.8, 1.15), 1.0, g.uniform(0.8, 1.0)))
        else:
            c.strung(p, 0.50 if what == "onion" else 0.42, what, 15 if what == "onion" else 14, 0.033 if what == "onion" else 0.026)
    # The lantern over the table.
    q = HOUSE.on(u, lo, 14.80)
    c.iron([q.at(0, 0.0, 0), q.at(0.004, -0.10, 0), q.at(0, -0.20, 0)], 0.0045, 4)
    c.iron([q.at(0.022 * cos(e), -0.222 + 0.022 * sin(e), 0) for e in np.linspace(0, 2 * pi, 9)], 0.004, 4, ends=False)
    c.turned("iron", q, [(0.088, -0.340), (0.084, -0.325), (0.045, -0.285), (0.040, -0.262), (0.012, -0.244), (0, -0.242)], 12, 0.01, tint=DARK * 2.2, shine=0.5)
    # Horn, scraped so thin that the light comes through, and brown where the flame has been near.
    a_ = np.linspace(0, 2 * pi, 13)
    ys = np.array([-0.505, -0.465, -0.43, -0.39, -0.34])
    c.grid("glow", world(q, np.stack([0.073 * np.cos(a_) * np.ones((5, 1)), ys[:, None] * np.ones(13), 0.073 * np.sin(a_) * np.ones((5, 1))], -1)), 0 * a_, ys[:, None], tones=np.array([0.20, 0.62, 1.0, 0.62, 0.22])[:, None, None] * vec(0.80, 0.39, 0.115) * (0.9 + 0.12 * np.sin(a_ * 3))[None, :, None])
    c.turned("split", q, [(0, -0.525), (0.082, -0.525), (0.084, -0.505), (0.070, -0.503)], 12, tint=0.5)
    for e in round_about(4, 0.3):
        c.tube("split", [q.at(0.077 * cos(e), -0.51, 0.077 * sin(e)), q.at(0.077 * cos(e), -0.335, 0.077 * sin(e))], 0.0065, 4, tint=0.45)
    k.light(HOUSE.at(u, lo - 0.33 - 0.10, 14.80), 0.17, 190_000, True)


def litter(c):
    """What fell, and has not been swept up since noon."""
    r, k, g = c.room, c.k, c.r
    def bit(kind, u, v, long, wide, lift=0.004, tint=1.0):
        q = HOUSE.on(u, lift, v, turn=g.uniform(0, 360), roll=g.uniform(-6, 6))
        a, b = g.uniform(0, 0.6, 2)
        c.skin(kind, q, lambda s, t: ((s - 0.5) * long, 0.006 * np.sin(pi * s), (t - 0.5) * wide), (2, 1), (a, a + 0.35), (b, b + 0.3), up=(0, 1, 0), tint=tint * g.uniform(0.6, 1.1))
    for _ in range(330):
        # What the broom leaves: along the foot of the walls and in the corners.
        u, v = g.uniform(11.2, 19.4), g.uniform(11.2, 17.7)
        side = int(g.integers(4))
        near = 0.03 + abs(g.normal(0, 0.10))
        u, v = ((u, 11.12 + near), (u, 17.78 - near), (11.14 + near, v), (19.53 - near, v))[side]
        q_turn = (0 if side < 2 else 90) + g.normal(0, 30)
        q = HOUSE.on(u, 0.002, v, turn=q_turn)
        long, wide = g.uniform(0.03, 0.15), g.uniform(0.0018, 0.0038)
        if not all(r.u0 + 0.01 < e[0] < r.u1 - 0.01 and r.v0 + 0.01 < e[1] < r.v1 - 0.01 for e in ((u, v), (u + long * cos(np.radians(-q_turn)), v + long * sin(np.radians(-q_turn))), (u + long * cos(np.radians(q_turn)), v + long * sin(np.radians(q_turn))))):
            continue
        k.tint(k.clay, vec(0.36, 0.27, 0.13) * g.uniform(0.30, 1.1), 0)
        k.clay.face([q.at(0, 0, -wide), q.at(0, 0, wide), q.at(long, 0.006, wide), q.at(long, 0.006, -wide)], UP, [(0, 0)] * 4)
    for u, v, turn, long in ((15.72, 15.55, 40, 0.11), (15.95, 15.80, 110, 0.07), (17.35, 15.95, 15, 0.09), (11.62, 13.10, 70, 0.10)):
        # Bones, that wait for the dog.
        q = HOUSE.on(u, 0.010, v, turn=turn)
        c.tube("clay", [q.at(-long / 2, 0, 0), q.at(-long * 0.42, 0.002, 0), q.at(0, 0.003, 0.004), q.at(long * 0.42, 0.002, 0), q.at(long / 2, 0, 0)], [0.011, 0.008, 0.0055, 0.008, 0.012], 7, tint=vec(0.46, 0.38, 0.27))
    for _ in range(230):
        # Straw and rushes, thickest under the table and where the sacks stand.
        u, v = (g.uniform(11.5, 18.2), g.uniform(11.9, 17.2)) if g.random() < 0.45 else ((g.normal(16.3, 0.7), g.normal(14.6, 1.0)) if g.random() < 0.6 else (g.normal(12.3, 0.45), g.normal(15.6, 0.7)))
        q = HOUSE.on(max(u, 11.35), 0.002, v, turn=g.uniform(0, 360))
        long, wide = g.uniform(0.05, 0.17), g.uniform(0.0022, 0.0040)
        k.tint(k.clay, vec(0.40, 0.30, 0.14) * g.uniform(0.45, 1.25), 0)
        k.clay.face([q.at(0, 0, -wide), q.at(0, 0, wide), q.at(long, 0.006, wide), q.at(long, 0.006, -wide)], UP, [(0, 0)] * 4)
    for _ in range(26):
        bit("onion", g.normal(16.45, 0.75), g.normal(14.3, 0.9), g.uniform(0.02, 0.05), g.uniform(0.012, 0.03))
    for _ in range(14):
        bit("leek", g.normal(15.9, 0.35), g.normal(14.6, 0.5), g.uniform(0.03, 0.08), g.uniform(0.010, 0.022), tint=0.8)
    for _ in range(30):
        bit("bark", g.normal(18.5, 0.25), g.normal(12.25, 0.22), g.uniform(0.015, 0.06), g.uniform(0.006, 0.02))
    for _ in range(22):
        # Coals that jumped out.
        q = g.uniform(0.004, 0.012)
        c.turned("clay", HOUSE.on(g.normal(18.05, 0.14), 0.0, g.normal(14.75, 0.5)), [(q, 0), (q * 0.8, q), (0, q * 1.2)], 5, 0.2, tint=vec(0.018, 0.015, 0.013))


def besom(c, a, b, out):
    """A broom of birch twigs, tied on a hazel stick. It stands on its stick."""
    g = c.r
    way = unit(b - a)
    side = unit(np.cross(way, out))
    c.tube("bark", [a, a + way * 0.5, a + way * 1.10], [0.013, 0.012, 0.013], 6, tint=1.3)
    e = a + way * 0.98
    for j in range(24):
        t, d = j * 2.4, 0.007 * np.sqrt(j)
        off = side * cos(t) + out * sin(t) * 0.7
        long = g.uniform(0.44, 0.60)
        q = [e + off * (d + 0.008), e + way * 0.16 + off * (d + 0.006), e + way * long + off * (2.1 * d + 0.02) + side * g.uniform(-0.02, 0.02)]
        c.tube("bark", q, [0.0048, 0.0045, 0.0016], 3, ends=False, tint=g.uniform(0.5, 1.0))
    for d in (0.05, 0.12):
        c.rope([e + way * d + 0.047 * (side * cos(t) + out * 0.72 * sin(t)) for t in np.linspace(0, 2 * pi, 9)], 0.0045, 0, 4)


def make(r):
    c = Cook(r)
    k = c.k
    floor(c)
    beam = roof(c)
    walls(c)
    r.doorways()
    r.windows()
    h = hearth(c)
    c.dull = 0.30
    fire(c, h)
    c.dull = 1.0
    oven(c, h)
    irons(c, h)
    table(c, beam)
    dresser(c)
    under_the_hatch(c)
    washing(c)
    wet(c)
    larder_side(c)
    west_side(c)
    plucking(c)
    butchery(c)
    overhead(c, beam)
    f = r.w["west"].f
    besom(c, f.at(6.28, 0.01, 0.30), f.at(6.20, 1.0, 0.11), f.z)
    litter(c)
    # At the fire with the long iron, kneading, chopping, scouring, and at the hatch. What the hands are on lies 1.25, 0.52, 0.55 and 0.50 m
    # from where the first four stand.
    r.spot("work", 17.72, 14.25, 90)
    r.spot("work", 17.20, 13.30, -90)
    r.spot("work", 15.66, 14.12, 90)
    r.spot("work", 18.05, 16.62, 0)
    r.spot("work", 12.50, 16.95, 0)


def irons(c, h):
    """The poker, the tongs, the fork and the shovel lean on the pier between the fire and the oven."""
    f, k, g = h["f"], c.k, c.r
    x, z = h["o1"] + 0.06, h["deep"]
    for j, (dx, long, lean) in enumerate(((0.05, 1.02, 0.03), (0.14, 0.92, -0.02), (0.22, 1.08, 0.02), (0.31, 0.98, 0.03))):
        a, b = f.at(x + dx - 0.02, 0.01, z + 0.17 + 0.02 * (j % 2)), f.at(x + dx + lean, long, z + 0.020)
        way = unit(b - a)
        c.iron([a, (a + b) / 2, b], [0.0075, 0.0065, 0.008], 6)
        c.iron([b + f.x * 0.018 * cos(e) + way * (0.018 + 0.018 * sin(e)) for e in np.linspace(0, 2 * pi, 9)], 0.004, 4, ends=False)
        if j == 1:
            c.iron([a + f.x * 0.045, a + f.x * 0.035 + way * 0.35, a + way * 0.72], [0.007, 0.006, 0.006], 6)
        if j == 2:
            out = unit(np.cross(f.x, way))
            p = np.array([[a + f.x * s * 0.075 + way * t + out * (0.018 * s * s) for s in (-1, -0.5, 0, 0.5, 1)] for t in (-0.0, 0.09, 0.17)])
            c.grid("iron", p, np.linspace(0, 1, 5)[None], np.linspace(0, 1, 3)[:, None], (0.15, 0.17), tint=DARK * 2, up=out, shine=0.5)
            c.grid("iron", p - out * 0.004, np.linspace(0, 1, 5)[None], np.linspace(0, 1, 3)[:, None], (0.15, 0.17), tint=DARK * 1.5, up=-out)
        if j == 3:
            for s in (-1, 1):
                c.iron([a + way * 0.16, a + way * 0.11 + f.x * s * 0.028, a + f.x * s * 0.030 - way * 0.0], [0.006, 0.006, 0.003], 5)


VIEWS = dict(
    stool=((17.05, 1.25, 15.75), (17.88, 0.45, 15.98), 45),
    hearth=((15.9, 1.62, 14.7), (18.6, 0.95, 14.55), 62),
    fire=((17.45, 1.35, 14.95), (18.7, 0.65, 14.70), 55),
    oven=((16.9, 1.60, 12.6), (18.6, 0.95, 12.85), 52),
    table=((15.05, 1.68, 13.0), (16.6, 0.80, 14.35), 60),
    chop=((15.55, 1.62, 14.35), (16.50, 0.84, 14.28), 52),
    fish=((15.55, 1.58, 15.9), (16.55, 0.84, 15.35), 50),
    dresser=((13.7, 1.62, 14.05), (11.3, 1.25, 14.05), 64),
    hatch=((13.1, 1.62, 15.7), (12.35, 1.1, 17.8), 62),
    wash=((16.7, 1.62, 15.9), (18.6, 0.9, 17.5), 60),
    bread=((16.9, 1.62, 13.2), (17.2, 1.15, 11.1), 60),
    roots=((15.2, 1.62, 12.9), (15.6, 1.2, 11.1), 58),
    hams=((14.8, 1.62, 14.3), (12.9, 2.3, 16.3), 55),
    pluck=((14.3, 1.62, 15.6), (12.3, 0.45, 13.9), 55),
)
