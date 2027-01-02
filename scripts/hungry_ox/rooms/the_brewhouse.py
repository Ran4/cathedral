"""The brewhouse of the Hungry Ox: stone and steam.

It is laid out as ale is made. Water comes up from the well in the north-east corner and runs in a launder along the front wall to
the copper, which stands in its furnace of brick in the north-west. Hot water goes from there to the mash tun under the western window,
where the malt is, which was ground in the quern by the sacks. What runs off goes back to be boiled with herbs, then down another launder
to the cooler in the middle, then to the tuns in the south-west, where it works, and at last into the casks along the southern wall. All that is spilt finds
the channel in the floor.

`C(name, colour)` gives the brush for a material so that the thing gives back `colour`. All colours here are such shares.
"""
from functools import cache
from math import atan2, ceil, hypot
from types import SimpleNamespace

import drape
import pictures
from loft import clogs, lantern
from shell import *  # noqa: F403
from shell import spans
from tools import HOUSE, cos, np, pi, sin

pictures.add("bhmalt", 0.36)
pictures.add("bhbarm", 0.42)
pictures.add("bhwood", 1.00)
pictures.add("bhcop", 0.60)
pictures.add("bhlime", 2.20)
pictures.add("bhstone", 1.25)
pictures.add("bhsack", 0.50)
# The marks of the hammer are the same in iron as in copper, so that one picture does for both.
pictures.KINDS["copper"] = pictures.KINDS["forged"] = pictures.KINDS["bhcop"]
pictures.TILES["forged"] = pictures.TILES["bhcop"]
pictures.KINDS["plaster"] = ("bhlime", tuple(np.array((0.390, 0.330, 0.244)) / pictures.even("bhlime")))
# Its stone is rougher than the cut stone of Coswald, and gives back as much on the whole.
pictures.KINDS["stone"] = ("bhstone", tuple(np.array((0.3189, 0.2848, 0.2325)) / pictures.even("bhstone")))
pictures.TILES["stone"] = pictures.TILES["bhstone"]
pictures.KINDS["sacking"] = pictures.KINDS["bhsack"]
pictures.TILES["sacking"] = pictures.TILES["bhsack"]
pictures.TILES["copper"] = pictures.TILES["bhcop"]
pictures.TILES["plaster"] = pictures.TILES["bhlime"]

# The light needs closer corners on the floor and the walls here, for much stands on the one and before the other.
FINE = dict(stone=1.20, plaster=0.70, oak=0.66)

# Wood: in the wet, dry, new where it was mended, and grey where the sun comes.
WET, DRY, NEW, OLD = vec(0.070, 0.046, 0.029), vec(0.165, 0.112, 0.068), vec(0.30, 0.205, 0.115), vec(0.155, 0.125, 0.092)
BARK, SPLIT, HOOP = vec(0.060, 0.045, 0.032), vec(0.30, 0.19, 0.105), vec(0.125, 0.078, 0.042)
RUST, STEEL = vec(0.062, 0.038, 0.026), vec(0.055, 0.050, 0.046)
ROCK, WHITE, DAMP = vec(0.155, 0.135, 0.108), vec(0.47, 0.43, 0.35), vec(0.045, 0.046, 0.032)
MALT, MASH, DRAFF = vec(0.36, 0.235, 0.105), vec(0.27, 0.165, 0.075), vec(0.20, 0.125, 0.06)
WORT = vec(0.058, 0.0285, 0.0098)
FOAM, CRUST = vec(0.47, 0.395, 0.275), vec(0.25, 0.165, 0.088)
COPPER, DULL, GREENED = vec(0.50, 0.245, 0.140), vec(0.165, 0.085, 0.056), vec(0.115, 0.165, 0.125)
SACK, CLOTH = vec(0.30, 0.225, 0.135), vec(0.44, 0.385, 0.29)
COAL = vec(0.012, 0.010, 0.009)

COPPER_AT, COPPER_R = (1.80, 1.80), 0.70
WELL = (7.20, 1.72)
MASH_AT = (1.32, 5.25)
COOLER = (3.55, 5.75, 5.00, 6.30)
TUNS = ((1.04, 7.02, 0.50, 0.90), (1.10, 8.16, 0.55, 0.96), (1.00, 9.24, 0.47, 0.82))
DRAIN = 3.75


@cache
def _share(name):
    mesh, _ = pictures.KINDS[name]
    return 1 / (pictures.tint(name) * pictures.even(mesh))


def C(name, colour):
    return np.asarray(colour, float) * _share(name)


def lump(p, seed=0, size=1.0):
    return float(noise([np.asarray(p, float) / size], seed)[0])


def lumps(p, seed=0, size=1.0):
    p = np.asarray(p, float)
    return noise(p.reshape(-1, 3) / size, seed).reshape(p.shape[:-1])


def blend(a, b, t):
    t = np.clip(np.asarray(t, float), 0, 1)[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


def soft(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------------------------------------- how the room is worn
def near(u, v, at, reach):
    return soft(1 - np.hypot(u - at[0], v - at[1]) / reach)


def wet(u, v):
    """How wet the floor is, 0 to 1."""
    w = 0.9 * near(u, v, WELL, 1.75) + 0.75 * soft(1 - np.abs(v - DRAIN) / 0.45) + 0.8 * near(u, v, (2.35, 5.3), 1.0) + 0.5 * near(u, v, (4.6, 5.6), 1.7) + 0.7 * near(u, v, (8.3, 3.4), 1.2)
    w = w + 0.55 * near(u, v, (1.6, 8.1), 1.3) + 0.35 * near(u, v, (4.2, 8.6), 1.3)
    for (a0, b0), (a1, b1), wide, much in (((7.0, 2.5), (5.0, 2.55), 0.42, 0.55), ((5.0, 2.55), (3.3, 2.75), 0.38, 0.6), ((3.3, 2.75), (2.6, 4.3), 0.36, 0.5), ((7.3, 2.7), (6.9, 3.7), 0.5, 0.5), ((3.5, 6.3), (2.2, 7.2), 0.45, 0.45)):
        t = np.clip(((u - a0) * (a1 - a0) + (v - b0) * (b1 - b0)) / ((a1 - a0) ** 2 + (b1 - b0) ** 2), 0, 1)
        w = w + much * soft(1 - np.hypot(u - a0 - t * (a1 - a0), v - b0 - t * (b1 - b0)) / wide)
    w = w + 1.3 * soft(sunk(u, v, 1.35) / 0.35)
    for a, b, c, d, _ in POOLS:
        w = w + 0.9 * near(u, v, (a, b), max(c, d) * 1.5)
    return soft(w + 0.55 * lumps(np.stack([u, 0 * u, v], -1) * 1.0, 71, 0.42) + 0.15 * lumps(np.stack([u, 0 * u, v], -1), 78, 0.12))


def soot(p):
    """How much smoke has gone over a place (u, y, v) of the walls and the ceiling."""
    u, y, v = (np.asarray(p, float)[..., k] for k in range(3))
    over = soft((y - 1.0) / 2.2) * near(u, v, (1.7, 1.7), 3.6)
    return np.clip(over * 1.1 + 0.80 * soft((y - 1.95) / 1.35 + 0.30 * lumps(p * (1, 0.45, 1), 72, 0.55) * (y > 1.8)) + 0.25 * lumps(p, 72, 0.5) * (over > 0.05), 0, 1)


def wall_colour(p):
    """What a wall gives back: lime that is going, over stone, green where it is damp and black where it smokes."""
    p = np.asarray(p, float)
    u, y, v = (p[..., k] for k in range(3))
    wash = soft(0.56 + 0.80 * lumps(p, 73, 0.75) + 0.22 * lumps(p, 74, 0.22) + 0.55 * soft((y - 0.6) / 1.0) - 0.60 * soft((0.7 - y) / 0.6))
    c = blend(ROCK, WHITE, wash * 0.80)
    damp = soft((0.75 + 0.35 * lumps(p * (1, 0, 1), 75, 0.6) - y) / 0.75) * 0.85 + 1.05 * near(u, v, (8.0, 1.1), 2.6) * soft((2.1 + 0.5 * lumps(p * (1, 0.3, 1), 228, 0.30) - y) / 1.2) + 0.5 * near(u, v, (0.5, 5.3), 1.4) * soft((1.8 - y) / 1.0)
    c = blend(c, DAMP * (1 + 0.5 * lumps(p, 76, 0.3))[..., None], damp * 0.8)
    c = blend(c, vec(0.085, 0.066, 0.046), 0.5 * soft((1.7 - y) / 1.1) * soft(0.5 + 0.8 * lumps(p, 77, 0.4)) * ((v > 6.2) | (u > 8.2)))
    return blend(c, vec(0.045, 0.034, 0.026), soot(p) * 0.86)


# ------------------------------------------------------------------------------------------------- the tools of this room
def ready(k, m):
    """A brush of one, so that the corners carry the colour."""
    m.brush, m.shift = vec(1, 1, 1), k.r.uniform(0, 1, 2)


def sheet(k, name, f, grid, colour, out=None, uv=None, inside=False, loop=False, flat=False, normals=None):
    """A surface through a grid of places in the frame `f` (rows, columns, 3). `colour` is what it gives back: one, one for each row, or one
    for each place. It looks along `out`, or away from its own middle, or towards it if `inside`. With `loop` the last column is the first again."""
    m = k.batches[name]
    g = np.asarray(grid, float)
    p = f.o + g[..., :1] * f.x + g[..., 1:2] * f.y + g[..., 2:] * f.z
    rows, cols = p.shape[:2]
    c = np.asarray(colour, float)
    c = np.broadcast_to(c[:, None] if c.ndim == 2 else c, (rows, cols, 3)) * _share(name)
    a = np.cross(p[1:, 1:] - p[:-1, :-1], p[1:, :-1] - p[:-1, 1:])
    if out is None and normals is not None:
        s = np.sign((a * (normals[1:, 1:] + normals[:-1, :-1])).sum())
    elif out is None:
        s = np.sign((a * (p[1:, 1:] + p[:-1, :-1] - 2 * p.reshape(-1, 3).mean(0))).sum()) * (-1 if inside else 1)
    else:
        s = np.sign((a @ np.asarray(f.way(*out), float)).sum())
    a = a * (s or 1)
    n = np.zeros_like(p)
    for i in (0, 1):
        for j in (0, 1):
            n[i:rows - 1 + i, j:cols - 1 + j] += a
    if loop:
        n[:, 0] = n[:, -1] = n[:, 0] + n[:, -1]
    long = np.linalg.norm(n, axis=2, keepdims=True)
    n = np.where(long > 1e-12, n / np.maximum(long, 1e-12), 0)
    if normals is not None:
        n = normals
    if uv is None:
        across, down = np.linalg.norm(np.diff(p, axis=1), axis=2).max(0), np.linalg.norm(np.diff(p, axis=0), axis=2).mean(1)
        x, y = np.concatenate([[0], np.cumsum(across)]), np.concatenate([[0], np.cumsum(down)])
        uv = np.stack(np.broadcast_arrays(x[None], y[:, None]), -1)
    ready(k, m)
    for i in range(rows - 1):
        for j in range(cols - 1):
            e = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
            way = a[i, j]
            if way @ way < 1e-20:
                continue
            m.face([p[q] for q in e], way, [uv[q] for q in e], None if flat else [n[q] if n[q] @ n[q] > 0 else way for q in e], [c[q] for q in e])


def turned(r, y, a):
    return np.stack([r * np.cos(a), np.broadcast_to(y, np.shape(r * np.cos(a))), r * np.sin(a)], -1)


def disc(m):
    """A square grid drawn out into a disc of radius 1, and the places of its edge in order, the first again at the end."""
    s, t = np.meshgrid(np.linspace(-1, 1, m + 1), np.linspace(-1, 1, m + 1), indexing="ij")
    walk = [(i, 0) for i in range(m)] + [(m, j) for j in range(m)] + [(i, m) for i in range(m, 0, -1)] + [(0, j) for j in range(m, -1, -1)]
    return s * np.sqrt(1 - t * t / 2), t * np.sqrt(1 - s * s / 2), walk


def spun(k, name, f, rings, colour, n=20, rough=0.0, flat_uv=False, **more):
    """A round thing by its rings of (radius, height), from below and out, up and in."""
    a = np.linspace(0, 2 * pi, n + 1)
    g = np.stack([turned(r * np.ones(n + 1), y, a) for r, y in rings])
    if rough:
        wob = 1 + rough * lumps(g * (1, 1, 1) + k.r.uniform(0, 9), 5, 0.12)
        g = g * np.stack([wob, np.ones_like(wob), wob], -1)
        g[:, -1] = g[:, 0]
    if flat_uv:  # Turned out of one piece, so that the grain goes straight through it.
        more["uv"] = g[..., (0, 2)] + g[..., 1:2] * (0.5, 0.2)
    sheet(k, name, f, g, colour, loop=True, **more)


def beam(k, a, b, wide, high, colour, **more):
    more.setdefault("chip", 0.008)
    name = "bhwood" if more.pop("pale", False) else "oak"
    k.beam(a, b, wide, high, C(name, colour), m=k.batches[name], **more)


def rod(k, a, b, r, colour, n=6, thin=1.0, m=None, ends=True):
    """A pole of wood, of iron or of anything that has no picture."""
    if m is None:
        k.pole(a, b, r, C("bhwood", colour), k.batches["bhwood"], n, thin, ends=ends, spread=0.08)
    else:
        k.pole(a, b, r, C("forged", colour) if m is k.forged else colour, m, n, thin, ends=ends, spread=0.08)


def bent(k, points, r, colour, n=5, m=None):
    """The same through many places: iron, if nothing else is said."""
    for a, b in zip(points, points[1:]):
        k.pole(a, b, r, C("forged", colour) if m is None else colour, m or k.forged, n, 1.0, ends=False, spread=0.04)


def tube(k, name, points, r, colour, n=9):
    """One piece of iron that a smith bent, through `points` of the world. `r(t)` is how thick it is along its way."""
    p = np.array(points, float)
    d = np.gradient(p, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    side, rows, a = unit(np.cross(d[0], vec(0.3, 1, 0.2))), [], np.linspace(0, 2 * pi, n + 1)
    for q, way, t in zip(p, d, run / run[-1]):
        side = unit(side - way * (side @ way))
        rows.append([q + r(t) * (side * cos(e) + np.cross(way, side) * sin(e)) for e in a])
    o = Lay(rows)
    o.g[:, -1] = o.g[:, 0]
    mid = o.g[:, :-1].mean(1, keepdims=True)
    out = o.g - mid
    sheet(k, name, o.f, o.g, colour * (1 + 0.25 * lumps(o.g, 231, 0.05))[..., None], loop=True, uv=np.stack(np.broadcast_arrays(a[None] * 0.016, run[:, None]), -1), normals=out / np.linalg.norm(out, axis=-1, keepdims=True))


def iron(k, a, b, wide, high, colour=RUST, up=UP, chip=0):
    """A flat piece of iron."""
    k.beam(a, b, wide, high, C("forged", colour), up=up, m=k.forged, chip=chip)


def cord(k, points, r=0.010, colour=vec(0.24, 0.175, 0.10), slack=0.0, parts=6, n=4):
    """A string, or from 9 mm on a rope of three strands that lie round each other."""
    if r < 0.0085:
        k.rope(points, r, colour / (0.383, 0.338, 0.231), n, slack, parts)
        return
    way = [np.asarray(points[0], float)]
    for a, b in zip(points, points[1:]):
        a, b = np.asarray(a, float), np.asarray(b, float)
        for t in np.linspace(0, 1, (parts if slack else 1) + 1)[1:]:
            way.append(a + (b - a) * t - UP * slack * 4 * t * (1 - t))
    way = np.array(way)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(way, axis=0), axis=1))])
    m = max(2, round(run[-1] / (3.3 * r)))
    at = np.linspace(0, run[-1], m + 1)
    way = np.stack([np.interp(at, run, way[:, j]) for j in range(3)], -1)
    d = np.gradient(way, axis=0)
    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
    side = unit(np.cross(d[0], UP if abs(d[0][1]) < 0.9 else HOUSE.x))
    g, c, phi = [], [], np.linspace(0, 2 * pi, 7 if r > 0.0095 else 6)
    for j, (p, e) in enumerate(zip(way, d)):
        side = unit(side - e * (side @ e))
        over = np.cross(e, side)
        high = np.cos(3 * phi - 1.55 * j)
        q = r * (1 + 0.15 * high)
        g.append(p + side * (q * np.cos(phi))[:, None] + over * (q * np.sin(phi))[:, None])
        c.append(colour * (0.70 + 0.44 * high + k.r.uniform(-0.10, 0.10))[:, None])
    o = Lay(g)
    sheet(k, "rope", o.f, o.g, np.array(c), loop=True, out=None)


def spline(points, n=6):
    """A smooth way through some places."""
    p = np.array([points[0], *points, points[-1]], float)
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3))
    return out + [p[-1]]


def drop(k, f, r, colour, high=0.5):
    """The head of a nail or a rivet, on the plane z = 0 of a frame."""
    k.tint(k.clay, colour, 0.12)
    way = [(cos(2 * pi * j / 5), sin(2 * pi * j / 5)) for j in range(5)]
    for j in range(5):
        a, b = way[j], way[(j + 1) % 5]
        k.clay.face([f.at(a[0] * r, a[1] * r, 0), f.at(b[0] * r, b[1] * r, 0), f.at(0, 0, r * high)], f.way(a[0] + b[0], a[1] + b[1], 1.2), [(0, 0)] * 3)


# ------------------------------------------------------------------------------------------------- what coopers make
def hoop(k, f, r, y, wide=0.03, kind="iron", n=20, slope=0.0, at=None):
    """A band about a vessel: of iron, or a split rod of hazel with its bark on. `slope` is how much wider the vessel is at the top of it.
    `at` are the angles where its staves meet and how far each of them stands out, so that it lies on all of them."""
    a = k.r.uniform(0, 2 * pi)
    w, more = (np.linspace(0, 2 * pi, n + 1), 0.0) if at is None else at
    lie = float(np.max(more))
    if kind == "iron":
        wide, t = wide * 0.85, 0.003
        c = blend(STEEL, RUST * 1.3, soft(0.5 + 0.9 * lumps(turned(r, y + k.r.uniform(0, 9), w), 15, 0.12)))[:-1]
        c = np.concatenate([c, c[:1]])
        rows = [turned(r + more + d, h, w) for d, h in ((t, y - wide / 2), (t + slope, y + wide / 2), (slope - 0.004, y + wide / 2))]
        sheet(k, "copper", f, rows, np.array([c, c * 1.1, c * 1.5]), loop=True)
        # It has worked its way down, and where it was, the wood is paler.
        g = f.on((r + lie + t) * cos(a), y, (r + lie + t) * sin(a), turn=90 - a * 180 / pi)
        for s in (-0.02, 0.02):
            drop(k, g.on(s, 0, 0.001), 0.006, STEEL * 1.1)
        return
    wide, t, c = wide * 1.05, wide * 0.15, HOOP * k.r.uniform(0.50, 1.15) * (1 + vec(0.1, 0, -0.1) * k.r.uniform(-1, 1))
    along = lumps(turned(r, k.r.uniform(0, 9), w), 16, 0.07)
    along[-1] = along[0]
    tone = (1 + 0.55 * along)[:, None]
    wob = (0.0035 * np.sin(2 * w + a) + 0.002 * np.sin(5 * w)) * (0.45 if r < 0.34 else 1)
    steps = ((-0.002, -wide * 0.50, 0.30), (t, -wide * 0.33, 0.80), (t + slope, wide * 0.33, 1.05), (-0.002 + slope, wide * 0.50, 0.80))
    if r < 0.60:  # There are many of them, and nobody sees that they are round in one fold less.
        steps = ((-0.002, -wide * 0.50, 0.32), (t * 1.15 + slope / 2, 0.02 * wide, 1.0), (-0.002 + slope, wide * 0.50, 0.80))
    rows = [turned(r + more + e, y + h + wob, w) for e, h, _ in steps]
    sheet(k, "clay", f, rows, np.array([c * e * tone for *_, e in steps]), loop=True)
    # Its ends lie over each other, notched and bound with a split withy, and one of them stands out.
    g = f.on((r + lie + t) * cos(a), y, (r + lie + t) * sin(a), turn=90 - a * 180 / pi)
    k.pole(g.at(-0.052, 0.002, -0.002), g.at(0.050, 0.004, 0.0015), wide * 0.36, c * 1.15, k.clay, 5, 0.35, spread=0.1)
    for s in (-0.024, 0.020):
        k.pole(g.at(s, -wide * 0.56, 0.003), g.at(s + 0.008, wide * 0.58, 0.003), 0.0060, vec(0.20, 0.145, 0.08) * k.r.uniform(0.7, 1.2), k.clay, 3, 1.0, ends=False)


def vat(k, f, profile, staves, colour, hoops=(), kind="iron", thick=0.032, down=None, wide=0.03, stain=None, new=0.06, rough=0.005, inside=None, n=None, foot=True, brim=1.0, knots=None):
    """A vessel of staves that stands open. `profile` is its outside as (radius, height) from below; one sees into it as far down as `down`.
    `stain(y)` is how dark it is at a height, and every now and then a stave is `new`."""
    r = k.r
    r0, y0 = np.array(profile, float).T
    radius = lambda y: np.interp(y, y0, r0)
    top = y0[-1]
    if knots is None:  # Nor does a hoop lie where the light of an end is taken, 35 mm in from it.
        in_ = min(0.035, 0.30 * (top - y0[0]))
        off = wide * 0.62 + 0.012
        hoops = [max(h, y0[0] + in_ + off) if h < (top + y0[0]) / 2 else min(h, top - in_ - off) for h in hoops]
    cuts = np.cumsum(r.uniform(0.75, 1.25, staves))
    cuts = np.concatenate([[0], cuts / cuts[-1]]) * 2 * pi + r.uniform(0, 1)
    grey = r.uniform(0.22, 0.50)
    big = staves > 16
    round_ = staves < 18 or r0.max() > 0.40  # Such a stave is round, and its middle stands out as well.
    if len(profile) > 4:
        spun(k, "clay", f, [(radius(y) - 0.020, y) for y in (0.02 * top, 0.50 * top, 0.94 * top)], colour * 0.5, 12)
    else:
        spun(k, "clay", f, [(radius(y) - min(0.016, 0.55 * thick), y) for y in (y0[0] + 0.005, top - 0.012)], colour * 0.30, max(16, 2 * staves))

    def clear(y):
        """Not under a hoop: what lies there gets no light, and would darken the wood about it."""
        for h in sorted(hoops):
            if abs(y - h) < wide * 0.62 + 0.010:
                y = h + wide * 0.62 + 0.013
        return y

    knots_ = knots
    knots = knots or [y0[0], *((clear(0.33 * top), clear(0.67 * top)) if len(profile) > 4 else (clear(y0[0] + 0.13 * top), clear(0.55 * (y0[0] + top)))), top] if big else [y0[0], *(clear(y) for y in y0[1:-1]), top]
    skin = lambda y: np.interp(y, knots, radius(np.array(knots)))
    proud = []
    for a, b in zip(cuts, cuts[1:]):
        fresh = r.random() < new * 0.6
        c = (NEW * 0.85 if fresh else colour * (1 + r.uniform(-0.13, 0.13)) * (1 + vec(0.03, 0, -0.04) * r.uniform(-1, 1)))
        out, tip, gap = r.uniform(-0.002, rough), r.uniform(-0.010, 0.004) if n is None else r.uniform(-0.002, 0.004), 0.0011 / max(r0.max(), 0.36)
        proud.append(out)
        row = np.linspace(a + gap, b - gap, 3 if round_ else 2)
        dark = lambda y: (1 - (stain(y) if stain else 0) * (0.5 if fresh else 1)) * r.uniform(0.93, 1.07)
        ys = knots
        pale, run = grey + r.uniform(-0.10, 0.10), 0.30 * (r.random() < 0.16)
        look = lambda y: blend(c * dark(y), vec(0.235, 0.205, 0.160) * dark(y), pale * soft((y / top - 0.45) / 0.55) * big) * (1 - 0.52 * big * soft(1 - (y - y0[0]) / (0.16 * top))) * (1 - run * big * soft((y / top - 0.3) / 0.5))
        sheet(k, "bhwood", f, [turned(radius(y) + out, y if y < top else top + tip, row) for y in ys], np.array([look(y) for y in ys]), out=(cos((a + b) / 2), 0, sin((a + b) / 2)))
        t = radius(top) + out
        sheet(k, "bhwood", f, [turned(s, top + tip + e, row) for s, e in ((t, 0), (t - 0.006, 0.005), (t - thick + 0.006, 0.005), (t - thick, 0))], c * brim * r.uniform(0.9, 1.1), out=(0, 1, 0))
        if down is not None:
            low = c * (0.55 if inside is None else 1)
            ys = [top, (top + down) / 2, down - 0.01]
            sheet(k, "bhwood", f, [turned(radius(y) - thick, y + (tip if y == top else 0), row) for y in ys], np.array([low, low * 0.75 if inside is None else inside, low * 0.5 if inside is None else inside * 0.7]), out=(-cos((a + b) / 2), 0, -sin((a + b) / 2)))
    proud = np.array(proud)
    meet = np.maximum(proud, np.roll(proud, 1))
    meet = np.append(meet, meet[0])
    if round_:
        angle, lie = np.empty(2 * staves + 1), np.empty(2 * staves + 1)
        angle[::2], angle[1::2], lie[::2], lie[1::2] = cuts, (cuts[1:] + cuts[:-1]) / 2, meet, proud
    else:
        angle, lie = cuts, meet
    # A hoop does not follow each stave: it goes over those that stand out, and evens out the rest.
    lie = np.maximum(np.maximum(np.roll(lie[:-1], 1), lie[:-1]), np.roll(lie[:-1], -1))
    lie = (np.roll(lie, 1) + lie + np.roll(lie, -1)) / 3
    lie = np.append(lie, lie[0])
    for y in hoops:
        e = wide / 2
        hoop(k, f, max(skin(y - e), skin(y) - (skin(y + e) - skin(y - e)) / 2), y, wide * (r.uniform(0.85, 1.15) if knots_ is None else r.uniform(0.92, 1.06)), kind, slope=skin(y + e) - skin(y - e), at=(angle, lie + 0.0008))
    if foot and abs((f.o - HOUSE.o)[1] + y0[0]) < 0.02 and abs(f.y[1]) > 0.98:
        o = f.o - HOUSE.o
        stand(k, about(o @ HOUSE.x, o @ HOUSE.z, r0[0], 14 if r0[0] < 0.25 else 20), True, 0.09 + 0.18 * r0[0])
    return lambda y: radius(y) - thick


PANES = ((3.71, True), (7.99, True), (5.73, False))  # The middle of each window, and whether it is in the front wall or in the western one.
MASSES = (  # What stands in the room, as boxes (u0, u1, y0, y1, v0, v1), and what colour one sees of it.
    ((0.45, 2.95, 0.0, 1.05, 0.45, 2.95), (0.10, 0.060, 0.042)), ((0.58, 2.06, 0.0, 1.36, 4.50, 6.00), (0.105, 0.076, 0.050)), ((0.50, 1.66, 0.0, 1.05, 6.45, 9.72), (0.100, 0.076, 0.052)),
    ((2.0, 6.4, 0.0, 1.30, 8.90, 9.75), (0.085, 0.060, 0.040)), ((6.45, 7.95, 0.0, 0.80, 0.98, 2.46), (0.09, 0.08, 0.065)), ((3.06, 5.04, 0.0, 0.95, 0.47, 1.0), (0.12, 0.08, 0.05)),
    ((7.5, 8.8, 0.0, 0.85, 6.7, 9.75), (0.16, 0.12, 0.075)), ((8.84, 9.0, 0.0, 2.1, 5.35, 6.35), (0.05, 0.032, 0.018)),
    ((4.52, 4.78, 0.0, 3.2, 4.42, 4.68), (0.055, 0.038, 0.025)), ((4.52, 4.78, 0.0, 3.2, 7.02, 7.28), (0.055, 0.038, 0.025)),
)
EYES = ((5.3, 4.2), (8.2, 5.75), (4.6, 6.9), (3.4, 4.1), (6.6, 5.2))


def seen(p, d):
    """What one meets from the places `p` in the directions `d`, both as (u, y, v): its colour, how much of it is a window, and the way to that."""
    d = np.where(np.abs(d) < 1e-6, 1e-6, d)
    u0, u1, v0, v1, high = 0.45, 8.86, 0.45, 9.80, 3.16
    far = np.stack([np.where(d[..., 0] > 0, u1 - p[..., 0], u0 - p[..., 0]) / d[..., 0], np.where(d[..., 2] > 0, v1 - p[..., 2], v0 - p[..., 2]) / d[..., 2], np.where(d[..., 1] > 0, (high - p[..., 1]) / d[..., 1], 99)], -1)
    which, t = far.argmin(-1), far.min(-1)
    q = p + d * t[..., None]
    c = wall_colour(q) * 1.25
    joist = soft((np.abs((q[..., 0] / 0.46) % 1 - 0.5) - 0.20) / 0.06)
    c = np.where((which == 2)[..., None], vec(0.060, 0.042, 0.028) * (0.25 + 1.1 * joist)[..., None], c)
    sky, way = np.zeros(t.shape), np.zeros(p.shape)
    for mid, front in PANES:
        on = (which == (1 if front else 0)) & (d[..., 2 if front else 0] < 0)
        x = np.abs(q[..., 0 if front else 2] - mid)
        pane = on * soft((0.41 - x) / 0.05) * soft((q[..., 1] - 1.52) / 0.05) * soft((2.58 - q[..., 1]) / 0.05) * (0.45 + 0.55 * soft(x / 0.035))
        sky = np.maximum(sky, pane)
        way = np.where((pane > 0)[..., None], vec(0, 0, -1) if front else vec(-1, 0, 0), way)
    for (a0, a1, b0, b1, c0, c1), tone in MASSES:
        lo, hi = vec(a0, b0, c0), vec(a1, b1, c1)
        s, e = (lo - p) / d, (hi - p) / d
        near_, off = np.minimum(s, e).max(-1), np.maximum(s, e).min(-1)
        hit = (near_ > 0.02) & (near_ < off) & (near_ < t)
        t = np.where(hit, near_, t)
        c, sky = np.where(hit[..., None], vec(*tone) * 1.2, c), np.where(hit, 0, sky)
    return c, sky, way


def mirror(f, g, base, eye, *more, **words):
    """As `mirrored`, but each place has the mean of what lies about it, so that no edge in it goes in steps."""
    e = 0.45 * np.linalg.norm(g[1, g.shape[1] // 2] - g[0, g.shape[1] // 2]), 0.45 * np.linalg.norm(g[g.shape[0] // 2, 1] - g[g.shape[0] // 2, 0])
    e = max(min(max(e), 0.05), 0.008)
    got = [mirrored(f, g + (a * e, 0, b * e), base, eye, *more, **words) for a, b in ((0, 0), (-1, -1), (1, -1), (-1, 1), (1, 1), (0, -1), (0, 1), (-1, 0), (1, 0))]
    n = sum(x[1] for x in got)
    return sum(x[0] for x in got) / len(got), n / np.linalg.norm(n, axis=-1, keepdims=True)


def mirrored(f, g, base, eye, rim=None, seed=0, rough=0.012, size=0.16, slope=None, strong=1.0, glass=2.6):
    """What a still liquid gives back at the places `g` of the frame: its own colour, and what of the room lies in it for somebody
    who stands at `eye` (u, v). Nothing here shines, so this is laid down once for all. But who goes by sees the walls and the windows
    about where they ought to be. Where a window lies the surface looks towards it, so that it goes dark there when the evening comes."""
    p = f.o + g[..., :1] * f.x + g[..., 1:2] * f.y + g[..., 2:] * f.z - HOUSE.o
    p = np.stack([p @ HOUSE.x, p @ UP, p @ HOUSE.z], -1)
    flat = p * (1, 0, 1)
    n = np.stack([rough * (lumps(flat, 301 + seed, size) + 0.5 * lumps(flat, 303 + seed, size * 0.4)), np.ones(p.shape[:-1]), rough * (lumps(flat, 302 + seed, size) + 0.5 * lumps(flat, 304 + seed, size * 0.4))], -1)
    if slope is not None:
        n = n + slope
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    d = p - vec(eye[0], 1.62, eye[1])
    d /= np.linalg.norm(d, axis=-1, keepdims=True)
    cos_ = np.clip(-(d * n).sum(-1), 0.03, 1)
    back = d + 2 * cos_[..., None] * n
    back[..., 1] = np.maximum(back[..., 1], 0.02)
    gives = np.clip(0.02 + 0.98 * (1 - cos_) ** 5, 0, 0.62) * strong
    c, sky, way = seen(p, back)
    if rim is not None:  # The inside of its own vessel hides the room from it near the edge.
        r, high = rim
        x, z = g[..., 0], g[..., 2]
        b = np.stack([back @ vec(f.x @ HOUSE.x, 0, f.x @ HOUSE.z), back[..., 1], back @ vec(f.z @ HOUSE.x, 0, f.z @ HOUSE.z)], -1)
        A, B, D = b[..., 0] ** 2 + b[..., 2] ** 2, x * b[..., 0] + z * b[..., 2], x * x + z * z - r * r
        t = (-B + np.sqrt(np.maximum(B * B - A * D, 0))) / np.maximum(A, 1e-9)
        inside = soft((high - t * b[..., 1]) / 0.015 + 0.5)
        c, sky = blend(c, vec(0.085, 0.062, 0.042), inside), sky * (1 - inside)
    out = np.asarray(base, float) * (1 - gives)[..., None] + gives[..., None] * (c * 1.5 * (1 - sky)[..., None] + vec(1.0, 0.97, 0.90) * (glass * sky)[..., None])
    to = way @ np.stack([HOUSE.x, UP, HOUSE.z])
    w = (np.clip(sky * 1.5, 0, 1) * np.clip(gives * 14, 0, 1))[..., None]
    normals = UP * (1 - 0.90 * w) + to * w
    out = np.where(out > 0.10, 0.10 + 0.30 * (1 - np.exp(-(out - 0.10) / 0.30)), out)
    return out, normals / np.linalg.norm(normals, axis=-1, keepdims=True)


def clipped(poly, region):
    """What of a polygon lies within another, whose corners bulge nowhere inwards."""
    side = lambda p, a, b: (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    way = 1 if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(region, region[1:] + region[:1])) > 0 else -1
    for a, b in zip(region, region[1:] + region[:1]):
        new = []
        for p, q in zip(poly, poly[1:] + poly[:1]):
            s, t = side(p, a, b) * way, side(q, a, b) * way
            if s >= 0:
                new.append(p)
            if s * t < 0:
                new.append(tuple(np.array(p) + (np.array(q) - p) * s / (s - t)))
        poly = new
        if len(poly) < 3:
            return []
    return poly


def area(poly):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(poly, poly[1:] + poly[:1]))) / 2


def panes(y, region, eye, wave=0.008, seed=0, rows=9, bars=True, frame=False):
    """The windows as somebody who stands at `eye` sees them lie in still water at the height `y`, each in strips between its bars: pieces of
    them, all within `region`, with how much the water gives back there, the way to the window, and what one sees there: the sky over
    a wall across the lane, or the wood of its `frame`."""
    out, up = [], 1.62 - y
    for mid, front in PANES:
        holes = [(x0, x1, 1.54, 2.56, rows) for x0, x1 in (((-0.40, -0.210), (-0.202, -0.004), (0.004, 0.200), (0.208, 0.40)) if bars else ((-0.40, 0.40),))]
        wood = [(-0.49, -0.40, 1.46, 2.64, rows), (0.40, 0.49, 1.46, 2.64, rows), (-0.40, 0.40, 1.46, 1.54, 1), (-0.40, 0.40, 2.56, 2.64, 1)] if frame else []
        for x0, x1, h0, h1, n in holes + wood:
            at, hs = [], np.linspace(h0, h1, n + 1)
            for h in hs:
                t = up / (up + h - y)
                line = []
                for x in (x0, x1):
                    w = vec(mid + x, 0.45) if front else vec(0.45, mid + x)
                    p = vec(*eye) + (w - eye) * t
                    line.append(p + wave * vec(lump((p[0] * 1.3 + seed, 0, p[1] * 1.3), 221, 0.085), lump((p[0] * 1.3, seed, p[1] * 1.3), 222, 0.085)))
                at.append(line)
            for a, b, h in zip(at, at[1:], (hs[1:] + hs[:-1]) / 2):
                poly = clipped([tuple(a[0]), tuple(a[1]), tuple(b[1]), tuple(b[0])], region)
                if poly and area(poly) > 2e-5:
                    o = np.mean(poly, 0)
                    c = up / hypot(up, hypot(*(o - eye)))
                    sky = float(soft((h - 1.95) / 0.25))
                    seen = vec(0.24, 0.175, 0.115) if x0 < -0.45 or x1 > 0.45 or n == 1 else blend(vec(0.80, 0.72, 0.60), vec(0.98, 1.0, 1.04), sky)
                    out.append((poly, min(0.02 + 0.98 * (1 - c) ** 5, 0.6), vec(0, 0, -1) if front else vec(-1, 0, 0), seen))
    return out


def window_in(k, y, region, eyes, much=1.0, seed=0, wave=0.008, least=0.02, rows=9, bars=True, under=None, tint=vec(0, 0, 0), frame=False):
    """Lays them down for the one of the `eyes` who sees the most of them. `under(u, v)` is what one sees at the edge of the water, and how far in that is. They go out in the evening, for they look at the window."""
    whole_ = area(region)
    best = max((panes(y, region, vec(*e), wave, seed, rows, bars, frame) for e in eyes), key=lambda got: min(sum(area(p) * (0.1 + g) for p, g, *_ in got), 0.15 * whole_), default=[])
    if sum(area(p) for p, *_ in best) < least * whole_:
        return False
    m = k.clay
    m.brush, m.shift = vec(1, 1, 1), vec(0, 0)
    for poly, gives, way, seen in best:
        n = unit(UP * 0.10 + HOUSE.way(*way) * 0.9)
        light = seen * 0.40 * (1 - np.exp(-(gives * 2.9 + 0.06) * much / 0.40)) + tint
        tone, ways = [light] * len(poly), [n] * len(poly)
        if under is not None:
            in_ = [under(*q) for q in poly]
            tone, ways = [blend(c, light, t) for c, t in in_], [unit(UP * (1 - t) + n * t) for _, t in in_]
        m.face([HOUSE.at(u, y, v) for u, v in poly], UP, [(0, 0)] * len(poly), ways, tone)
    return True


def hull(points):
    """The corners of the smallest piece without a dent that holds them all."""
    p = sorted(map(tuple, points))
    half = []
    for row in (p, p[::-1]):
        part = []
        for q in row:
            while len(part) > 1 and (part[-1][0] - part[-2][0]) * (q[1] - part[-2][1]) - (part[-1][1] - part[-2][1]) * (q[0] - part[-2][0]) <= 0:
                part.pop()
            part.append(q)
        half += part[:-1]
    return half


def pool(k, name, f, r, y, colour, rough=0.004, n=20, rings=5, size=0.12, dome=0.0):
    """What is in a round vessel. `colour(x, z)` takes arrays."""
    a = np.linspace(0, 2 * pi, n + 1)
    g = np.stack([turned(r * t, 0, a) for t in np.linspace(1, 0, rings + 1)])
    bump = lumps(g + k.r.uniform(0, 50), 3, size)
    bump[:, -1] = bump[:, 0]
    bump[-1] = bump[-1, 0]
    share = np.hypot(g[..., 0], g[..., 2]) / r
    g[..., 1] = y + bump * rough * np.where(share > 0.99, 0.3, 1) + dome * (1 - share**2.5)
    c = colour(g[..., 0], g[..., 2])
    sheet(k, name, f, g, c, out=(0, 1, 0), uv=g[..., (0, 2)], loop=True)


def froth(k, much=0.5, liquid=WORT, size=0.16, edge=0.5, r=1.0, seed=None, crust=0.35):
    """Colours for a liquid with foam on it: `much` of it, and more towards the edge."""
    s = k.r.uniform(0, 90) if seed is None else seed

    def colour(x, z):
        p = np.stack([x + s, 0 * x, z], -1)
        on = soft(much + 0.75 * lumps(p, 8, size) + edge * (np.hypot(x, z) / r) ** 3)
        c = blend(liquid, blend(FOAM, CRUST, np.clip(crust + 0.7 * lumps(p, 9, size * 0.7), 0, 1)), on)
        return c

    return colour


def liquor(k, f, r, y, colour=WORT, n=26, rings=5, sheen=0.07, foam=0.05, rafts=0, size=0.05, high=0.10):
    """Wort or water that stands still in something round: smooth, paler where it takes the light from a window, with a rim of foam
    and a few rafts of it."""
    s = k.r.uniform(0, 90)

    x, z, _ = disc(int(np.clip(round(r * 40), 5, 20)))
    g = np.stack([x * r, 0 * x + y, z * r], -1)
    o = f.o - HOUSE.o
    at = vec(o @ HOUSE.x, o @ HOUSE.z)
    eye = min(EYES, key=lambda e: abs(hypot(*(vec(*e) - at)) - 1.9))
    far = np.hypot(x, z)
    base = colour * (0.85 + 0.25 * lumps(g + s, 8, max(r, 0.1)) + 0.9 * soft((far - 0.72) / 0.28))[..., None]
    c, normals = mirror(f, g, base, eye, (r, high), int(s) % 7)
    sheet(k, "clay", f, g, c, out=(0, 1, 0), normals=normals)
    if foam:
        a = np.linspace(0, 2 * pi, n * 2 + 1)
        w = foam * np.clip(0.55 + 1.1 * lumps(turned(r, s, a), 9, 0.10), 0.08, 2)
        w[-1] = w[0]
        rim(k, f, [turned(r, y, a), turned(r - w * 0.15, y + 0.003, a), turned(r - w * 0.4, y + 0.001, a)], colour)
        b = np.linspace(0, 2 * pi, max(12, round(2 * pi * r / 0.02)), endpoint=False)
        shore(k, f, turned(r - 0.012, 0, b), -turned(1.0, 0, b), y + 0.001, colour, foam / 0.07, 0.07)
    for _ in range(rafts):
        t, q = k.r.uniform(0, 2 * pi), r * 0.82 * k.r.random() ** 0.5
        raft(k, f, q * cos(t), q * sin(t), size * k.r.uniform(0.4, 1.5), y + 0.002, colour)


def rim(k, f, rows, colour):
    """Foam along an edge: pale at the wood and thin towards the middle."""
    g = np.array(rows)
    c = np.array([blend(CRUST, FOAM, 0.35 + 0.5 * lumps(g[0], 10, 0.06)), blend(FOAM, CRUST, 0.15 + 0.3 * lumps(g[1], 11, 0.05)), np.broadcast_to(np.asarray(colour) * 1.2, g[2].shape)])
    sheet(k, "bhbarm", f, g, c, out=(0, 1, 0), uv=g[..., (0, 2)])


def raft(k, f, x, z, size, y, colour=WORT, n=18):
    """An island of foam: bubbles that hold on to each other, large in the middle and small round it."""
    r = k.r
    turn, long = r.uniform(0, pi), r.uniform(1.0, 2.2)
    count = int(7 + 800 * size * size ** 0.5)
    at = []
    for _ in range(count):
        a, q = r.uniform(0, 2 * pi), size * r.random() ** 1.05
        p, t = q * cos(a) * long, q * sin(a)
        at.append((x + p * cos(turn) - t * sin(turn), z + p * sin(turn) + t * cos(turn), r.uniform(0.0025, 0.0055) + 0.009 * r.random() ** 5 * (1 - q / size)))
    bubbles(k, f, at, y, colour)


def bubbles(k, f, at, y, colour=WORT, tone=None, clear=0.55):
    """Each is a small dome, pale at its foot and dark where one sees through it."""
    m, r = k.clay, k.r
    m.brush, m.shift = vec(1, 1, 1), vec(0, 0)
    for x, z, s in at:
        n = 5 if s < 0.006 else 7 if s < 0.011 else 9
        way = [(cos(2 * pi * j / n), sin(2 * pi * j / n)) for j in range(n)]
        pale = blend(FOAM, CRUST, r.uniform(0.1, 0.9)) * r.uniform(0.55, 0.95) if tone is None else tone * r.uniform(0.7, 1.2)
        mid = pale * 0.9 if s < 0.007 else blend(pale, colour * 2.2, clear)
        h = y + 0.0006 + s * 0.35 + r.uniform(0, 0.0015)
        tip = f.at(x - 0.2 * s, h, z - 0.2 * s)
        ring = [f.at(x + a * s, y + 0.0004, z + b * s) for a, b in way]
        for j in range(n):
            m.face([ring[j], ring[(j + 1) % n], tip], f.y, [(0, 0)] * 3, None, [pale * 0.85, pale * 0.85, mid])


def shore(k, f, line, into, y, colour, much=1.0, reach=0.07):
    """What has drifted to a side and stays there. `line` are places along it, and `into` the way from it."""
    r, at = k.r, []
    for p, d in zip(line, into):
        thick = max(0.0, 0.45 + 1.3 * lump(p + 31, 13, 0.19)) * much
        for _ in range(int(thick * 1.7 + r.random())):
            q = reach * thick * r.random() ** 2.2
            at.append((p[0] + d[0] * q + r.normal(0, 0.012), p[2] + d[2] * q + r.normal(0, 0.012), r.uniform(0.0025, 0.006) + 0.008 * r.random() ** 6))
    bubbles(k, f, at, y, colour)


def pail(k, f, r=0.145, high=0.27, full=None, colour=DRY, handle=0.0, rope=True, name="clay", staves=11):
    """A pail of staves, two of them longer than the others, with a handle that leans `handle` degrees to one side."""
    vat(k, f, [(r * 0.80, 0), (r * 0.9, high * 0.5), (r, high)], staves, colour, (high * 0.18, high * 0.80), k.r.choice(["iron", "withy"]), 0.018, high * (0.42 if full is None else 0.59), 0.022, new=0.08, n=14)
    bottom = high * 0.62 if full is not None else high * 0.12
    if full is not None:
        water_in(k, f, r * 0.865, bottom, high * 0.38, int(k.r.integers(7)), full)
    else:
        pool(k, "oak", f, r * 0.86, bottom, lambda x, z: np.broadcast_to(colour * 0.4, (*x.shape, 3)), 0.002, 12, 2)
    for s in (-1, 1):
        beam(k, f.at(s * (r - 0.008), high * 0.8, 0), f.at(s * (r + 0.002), high + 0.055, 0), 0.05, 0.016, colour * 0.72, up=f.x, chip=0.003)
    lean = handle * pi / 180
    arc = [f.at(r * 0.97 * cos(a), high + 0.035 + r * (1.15 if rope else 1.0) * sin(a) * cos(lean), r * 1.1 * sin(a) * sin(lean)) for a in np.linspace(0, pi, 9)]
    if rope:
        cord(k, arc, 0.009, n=5)
    else:
        bent(k, arc, 0.006, RUST * 0.55)


def cask(k, f, r=0.29, long=0.84, colour=OLD, hoops=5, staves=18, kind=None, mark=0, tap=False, new=0.05, stain=0.35):
    """A cask that lies with its axis along Z and its head at z = 0, the rest behind it. The bung is on top."""
    w = f.on(0, 0, 0, pitch=90)  # Its Y runs along +Z of the frame; the cask goes the other way.
    w = f.on(0, 0, -long, pitch=90)
    kind = kind or ("withy" if k.r.random() < 0.7 else "iron")
    bulge = lambda t: r * (0.80 + 0.20 * sin(pi * (0.06 + 0.88 * t)) ** 0.9)
    ts = np.linspace(0, 1, 7)
    at = []
    for e in range(hoops):
        at += [0.044 + 0.060 * e] if kind == "withy" else [0.05 + 0.20 * e / max(hoops - 1, 1) * 1.1]
    at = at + [1 - t for t in at]
    # The light is taken up to 35 mm in from where a stave is cut. So it is cut under the first hoop, where that comes out between it and the next,
    # and then not until all the hoops are past.
    last = at[hoops - 1] * long + 0.050
    knots = [0.0, 0.30 * long, 0.55 * long, long - last, long - at[0] * long + (0.0150 if kind == "withy" else 0.016), long]
    vat(k, w, [(bulge(t), t * long) for t in ts], staves, colour, [t * long for t in at], kind, 0.026, long - 0.045, 0.028, new=new, stain=lambda y: stain * soft((y / long - 0.75) / 0.25), n=22, brim=0.62, knots=knots)
    # The head: boards let in behind the chime.
    R, z = bulge(1) - 0.022, -0.042
    n = 5
    e = np.linspace(-R, R, n + 1)
    for a, b in zip(e, e[1:]):
        xs = np.linspace(a + 0.0015, b - 0.0015, 4)
        ys = np.sqrt(np.maximum(R * R - xs * xs, 0))
        c = colour * k.r.uniform(0.86, 1.12) * (1 if k.r.random() > new * 0.6 else 1.22)
        sheet(k, "bhwood", f, [[(x, -y, z + k.r.uniform(0, 0.001)) for x, y in zip(xs, ys)], [(x, 0, z) for x in xs], [(x, y, z) for x, y in zip(xs, ys)]], np.array([c * 0.62, c, c * 0.9]), out=(0, 0, 1), flat=True)
    # Strokes of chalk: how many have been filled, or owed.
    for j in range(mark):
        x = -0.07 + 0.032 * j + k.r.uniform(-0.005, 0.005)
        y = 0.05 + k.r.uniform(-0.01, 0.01)
        stroke(k, f.on(0, 0, z + 0.0025), (x, y - 0.035), (x + k.r.uniform(-0.006, 0.010), y + 0.035))
    if mark > 4:
        stroke(k, f.on(0, 0, z + 0.003), (-0.10, 0.03), (0.09, 0.075))
    rod(k, f.at(0, -R * 0.62, z), f.at(0, -R * 0.62, z + (0.13 if tap else 0.022)), 0.020 if tap else 0.022, DRY * 1.3, 8, 0.8)
    if tap:
        rod(k, f.at(0, -R * 0.62 - 0.03, z + 0.095), f.at(0, -R * 0.62 + 0.075, z + 0.095), 0.010, NEW, 6, 1.1)
        rod(k, f.at(-0.03, -R * 0.62 + 0.078, z + 0.095), f.at(0.03, -R * 0.62 + 0.078, z + 0.095), 0.008, NEW, 6)
    k.pole(f.at(0, r - 0.006, -long / 2), f.at(0, r + 0.024, -long / 2), 0.026, C("oak", DRY), n=8, thin=0.85)


def stroke(k, f, a, b, wide=0.0045, colour=vec(0.30, 0.285, 0.25)):
    """A stroke of chalk: the wood takes it in some places and not in others."""
    r = k.r
    a, b = np.array(a, float), np.array(b, float)
    b = a + (b - a) * r.uniform(0.62, 1.15)
    d = (b - a) / np.linalg.norm(b - a)
    s = vec(-d[1], d[0]) * wide / 2
    bow = r.uniform(-1.4, 1.4)
    # In pieces that hang together: it is broad and pale where the hand pressed, and nearly gone where the grain let go of it.
    ts = np.concatenate([[0], np.sort(r.uniform(0.08, 0.92, 4)), [1.0]])
    here = [a + (b - a) * t + s * (bow * 4 * t * (1 - t) + r.uniform(-0.25, 0.25)) for t in ts]
    wide_, pale = r.uniform(0.45, 1.05, 6) * (0.5, 1, 1, 1, 1, 0.35), [colour * q for q in r.uniform(0.28, 1.0, 6)]
    k.tint(k.clay, vec(1, 1, 1), 0)
    for i in range(5):
        p, q, u, v = here[i], here[i + 1], wide_[i], wide_[i + 1]
        k.clay.face([f.at(*(p - s * u), 0), f.at(*(p + s * u), 0), f.at(*(q + s * v), 0), f.at(*(q - s * v), 0)], f.z, [(0, 0)] * 4, None, [pale[i], pale[i], pale[i + 1], pale[i + 1]])


# ------------------------------------------------------------------------------------------------- sacks and cloth
def sack(k, f, high=0.74, wide=0.25, deep=0.19, colour=SACK, lean=(0.0, 0.0), neck=True, seed=None, rows=12, n=18, patch=False, slump=0.0):
    """A sack that stands, full, and tied at its neck. Its two lower corners stick out like ears."""
    s = int(k.r.integers(1 << 20)) if seed is None else seed
    r = np.random.default_rng(s)
    a = np.linspace(0, 2 * pi, n + 1)
    ts = np.concatenate([np.linspace(0, 0.74, rows - 5), [0.82, 0.875, 0.91, 0.955, 1.0]])
    prof = np.interp(ts, [0, 0.05, 0.28, 0.55, 0.74, 0.82, 0.875, 0.91, 0.955, 1.0], [1.00, 1.10, 1.11, 0.99, 0.84, 0.58, 0.27, 0.185, 0.30, 0.37])
    phase = r.uniform(0, 6, 4)
    g, c = [], []
    wide, deep, high = wide * r.uniform(0.88, 1.10), deep * r.uniform(0.92, 1.18), high * r.uniform(0.86, 1.06)
    full, mouth = r.uniform(0.35, 1.0), r.uniform(0.85, 1.7)
    prof = np.where(ts > 0.9, prof * np.where(ts > 0.93, mouth, 1), prof * (1 - (1 - full) * 0.30 * soft((ts - 0.45) / 0.25) * (ts < 0.86)))
    tone = colour * r.uniform(0.62, 1.25) * (1 + vec(0.07, 0, -0.12) * r.uniform(-1.2, 1))
    for t, w in zip(ts, prof):
        box = 0.50 + 0.50 * soft((t - 0.20) / 0.65)  # Square below, round above.
        ca, sa = np.cos(a), np.sin(a)
        x, z = np.sign(ca) * np.abs(ca) ** box * wide * w, np.sign(sa) * np.abs(sa) ** box * deep * w
        fold = soft((t - 0.50) / 0.35)
        pleat = 0.16 * fold * (np.sin(5 * a + phase[0]) + 0.6 * np.sin(8 * a + phase[1]))
        sag = (0.09 * np.sin(2 * a + phase[2] + 3 * t) + 0.055 * np.sin(3 * a + 7 * t + phase[3])) * (1.5 - full) + 0.05 * lumps(np.stack([ca + phase[0], 0 * ca + 3 * t, sa], -1), 200, 0.7)
        k_ = 1 + pleat * (0.5 if t > 0.9 else 1) + sag
        y = high * t * (1 - slump * 0.25 * soft(t * 2)) + 0.012 * np.sin(4 * a + phase[1]) * (t > 0.95)
        p = np.stack([x * k_ + lean[0] * t**1.6 * high, np.broadcast_to(y, x.shape), z * k_ + lean[1] * t**1.6 * high], -1)
        # What is over the string has no stiffness, and hangs to one side.
        hang = soft((t - 0.91) / 0.09)
        p = p + vec(cos(phase[2]), 0, sin(phase[2])) * hang * (0.035 + 0.05 * full) - UP * (hang * (0.018 + 0.05 * np.clip(ca * cos(phase[2]) + sa * sin(phase[2]), 0, 1)))[:, None]
        g.append(p)
        shade = 1 - 0.35 * fold * (np.sin(5 * a + phase[0]) < -0.2) + 0.10 * lumps(p * 1.0 + s % 97, 12, 0.09) - 0.25 * soft((0.10 - t) / 0.10)
        look = tone * shade[:, None]
        look = blend(look, vec(0.52, 0.44, 0.32), 0.42 * soft(0.9 * lumps(p + s % 89, 208, 0.13) + 0.5 * soft((t - 0.35) / 0.35) - 0.28))
        c.append(blend(look, tone * vec(0.42, 0.38, 0.34), 0.75 * soft(0.9 - t / 0.16 + 0.6 * lumps(p + s % 71, 209, 0.10))))
    g, c = np.array(g), np.array(c)
    g[:, -1], c[:, -1] = g[:, 0], c[:, 0]
    sheet(k, "sacking", f, g, c, loop=True)
    if neck:
        ring = g[-3] * (1.10, 1, 1.10) - (g[-3].mean(0) * (0.10, 0, 0.10))
        cord(k, [f.at(*p) for p in ring], 0.007, vec(0.13, 0.090, 0.050), n=3)
        cord(k, [f.at(*(p - (0, 0.013, 0))) for p in np.roll(ring[:-1], 3, 0)], 0.006, vec(0.13, 0.090, 0.050), n=3)
        q = f.at(*ring[2])
        cord(k, [q, q + f.way(0.02, -0.07, 0.03), q + f.way(0.05, -0.12, 0.03)], 0.006)
        cap = g[-1].mean(0) - (0, 0.03, 0)
        sheet(k, "sacking", f, [g[-1], np.broadcast_to(cap, g[-1].shape)], tone * 0.35, out=(0, 1, 0))
    for x in (-1, 1):
        rod(k, f.at(x * wide * 0.80, 0.03, deep * 0.1), f.at(x * wide * 1.13, 0.05, deep * 0.12), 0.030, tone * 0.9, 6, 0.55, m=k.clay)
    if patch:
        i, j = 3, n // 4
        o = g[i:i + 3, j - 1:j + 2] * (1.02, 1, 1.02) + (0, 0, 0.006)
        sheet(k, "sacking", f, o, tone * vec(0.60, 0.66, 0.80), out=(0, 0, 1))
        rim = [o[0, 0], o[0, 2], o[2, 2], o[2, 0], o[0, 0]]
        for p, q in zip(rim, rim[1:]):
            for t in np.linspace(0.08, 0.92, 6):
                e = p + (q - p) * t
                d = (o[1, 1] - e) * 0.12
                k.pole(f.at(*(e - d * 0.5 + (0, 0, 0.003))), f.at(*(e + d + (0, 0, 0.003))), 0.0022, vec(0.50, 0.44, 0.32), k.clay, 3, 1.0, ends=False)


def open_sack(k, f, high=0.52, wide=0.25, deep=0.21, colour=SACK, full=MALT, n=20):
    """A sack with its mouth rolled down, and what is in it."""
    r, a = k.r, np.linspace(0, 2 * pi, n + 1)
    ph = r.uniform(0, 6, 3)
    g, c = [], []
    tone = colour * r.uniform(0.9, 1.1)
    for t, w, lift in ((0, 0.86, 0), (0.06, 1.0, 0), (0.3, 1.07, 0), (0.6, 1.0, 0), (0.80, 0.93, 0), (0.84, 1.05, 0), (0.94, 1.10, 1), (1.0, 1.03, 1), (1.0, 0.92, 1), (0.90, 0.86, 0.5)):
        box = 0.66 + 0.25 * t
        x, z = (np.sign(e) * np.abs(e) ** box * s * w for e, s in ((np.cos(a), wide), (np.sin(a), deep)))
        wob = 1 + 0.05 * np.sin(2 * a + ph[0] + 2 * t) + 0.03 * np.sin(5 * a + ph[1] + 6 * t)
        y = high * t + 0.022 * lift * np.sin(3 * a + ph[2])
        p = np.stack([x * wob, np.broadcast_to(y, x.shape), z * wob], -1)
        g.append(p)
        c.append(tone * (1 + 0.12 * lumps(p + 9, 13, 0.08) - (0.45 if t == 0.80 else 0.3 if w == 0.86 else 0))[:, None])
    g, c = np.array(g), np.array(c)
    g[:, -1], c[:, -1] = g[:, 0], c[:, 0]
    sheet(k, "sacking", f, g, c, loop=True)
    rim = g[-1]
    rings = [rim * (1, 0, 1) * t + (0, 0, 0) for t in (1.02, 0.7, 0.4, 0.0)]
    tops = [high * 0.90, high * 0.95, high * 1.0, high * 1.03]
    fill = np.stack([p + np.stack([0 * a, h + 0.012 * lumps(p + 3, 14, 0.07), 0 * a], -1) for p, h in zip(rings, tops)])
    fill[:, -1] = fill[:, 0]
    sheet(k, "bhmalt", f, fill, full, out=(0, 1, 0), uv=fill[..., (0, 2)], loop=True)


def lying(k, f, long=0.72, wide=0.44, high=0.24, colour=SACK, press=0.0):
    """A full sack that lies on its side along X, with its mouth towards +X. `press` is how deep another lies in it."""
    r, n, a = k.r, 16, np.linspace(0, 2 * pi, 17)
    ph = r.uniform(0, 6, 4)
    ts = np.concatenate([[0, 0.03, 0.12, 0.3, 0.5, 0.68, 0.80, 0.87, 0.92, 1.0]])
    w = np.interp(ts, [0, 0.03, 0.12, 0.5, 0.68, 0.80, 0.87, 0.92, 1.0], [0.55, 0.85, 0.99, 1.04, 0.95, 0.66, 0.27, 0.19, 0.36])
    h = np.interp(ts, [0, 0.03, 0.12, 0.5, 0.68, 0.80, 0.87, 0.92, 1.0], [0.25, 0.62, 0.92, 1.0, 0.92, 0.66, 0.36, 0.24, 0.30])
    tone = colour * r.uniform(0.78, 1.18)
    g, c = [], []
    for t, b, e in zip(ts, w, h):
        fold = soft((t - 0.5) / 0.35)
        y = np.sin(a)
        y = np.where(y < 0, np.maximum(y * 1.25, -0.82) / 0.82, y)
        k_ = 1 + 0.13 * fold * np.sin(6 * a + ph[0]) + 0.05 * np.sin(2 * a + 5 * t + ph[1])
        up = high * 0.5 * (y * e * k_ + np.interp(t, [0, 0.8, 1], [1, 1, 0.55]))
        up -= press * np.exp(-(((t - 0.45) / 0.3) ** 2)) * (y > 0.3)
        p = np.stack([np.full_like(a, long * (t - 0.45)) + 0.015 * np.sin(3 * a + ph[2]) * (t > 0.9), np.maximum(up, 0.002), np.sign(np.cos(a)) * np.abs(np.cos(a)) ** 0.72 * wide / 2 * b * k_], -1)
        g.append(p)
        c.append(tone * (1 - 0.3 * fold * (np.sin(6 * a + ph[0]) < -0.2) + 0.10 * lumps(p + ph[3], 12, 0.09))[:, None])
    g, c = np.array(g), np.array(c)
    g[:, -1], c[:, -1] = g[:, 0], c[:, 0]
    sheet(k, "sacking", f, g, c, loop=True)
    sheet(k, "sacking", f, [np.broadcast_to(g[0].mean(0) - (0.01, 0, 0), g[0].shape), g[0]], tone * 0.85, out=(-1, 0, 0))
    ring = (g[8] - g[8].mean(0)) * 1.12 + g[8].mean(0)
    cord(k, [f.at(*p) for p in ring], 0.008)


def dribble(k, f, t, R, y, long, wide):
    """Barm that has run down the outside of a tun and dried: broad above, thin, and round at its end."""
    g, c = [], []
    for s in np.linspace(0, 1, 9):
        half = wide * (0.85 * (1 - s) ** 2 + 0.42 + 0.30 * soft((s - 0.62) / 0.25)) * (max(0, 1 - ((s - 0.86) / 0.14) ** 2) ** 0.5 if s > 0.86 else 1)
        mid = 0.010 * sin(7 * s + t)
        row = []
        for e in np.linspace(-1, 1, 6):
            w = t + (mid + half * e) / R
            q = R - 0.004 * s - 0.006 + 0.020 * (1 - e * e) * (0.8 + 0.6 * soft((s - 0.6) / 0.3)) * min(1, half / wide * 2)
            row.append((q * cos(w), y - long * s, q * sin(w)))
        g.append(row)
        c.append([blend(FOAM * 0.80, CRUST, 0.30 + 0.5 * s + 0.35 * abs(e)) for e in np.linspace(-1, 1, 6)])
    g = np.array(g)
    sheet(k, "bhbarm", f, g, np.array(c), out=(cos(t), 0, sin(t)), uv=np.stack(np.broadcast_arrays(np.linspace(-wide, wide, 6)[None] + t, np.linspace(0, long, 9)[:, None]), -1))


def cover(k, f, r, name="sacking", colour=CLOTH, hang=0.22, rows=6, sag=0.045, tied=None):
    """A cloth over a round vessel whose rim is the plane y = 0 of the frame. It hangs into it in the middle, and lies in pleats under its string."""
    ph = k.r.uniform(0, 6, 5)
    x, z, walk = disc(int(np.clip(round(r * 34), 7, 18)))
    p = np.stack([x * r, 0 * x, z * r], -1)
    far = np.hypot(x, z)
    p[..., 1] = 0.0145 - sag * (1 - far**2.2) * (1 + 0.5 * lumps(p + ph[0], 19, 0.5)) + 0.006 * lumps(p + ph[0], 15, 0.16) * (far < 0.97)
    lid = blend(colour * (0.92 + 0.12 * lumps(p + ph[1], 16, 0.16))[..., None], colour * vec(0.50, 0.43, 0.34), soft(0.9 * lumps(p + ph[0], 17, 0.25) - 0.05) * 0.5)
    sheet(k, name, f, p, lid, out=(0, 1, 0), uv=p[..., (0, 2)])
    a = np.unwrap(np.array([atan2(z[q], x[q]) for q in walk]))
    folds = max(7, round(r * 26))
    pleat = np.sin(folds * a + ph[3] + 1.1 * np.sin(3 * a + ph[4]))
    g, c = [np.array([p[q] for q in walk])], [np.array([lid[q] for q in walk])]
    square = 0.30 * np.abs(np.sin(2 * a + ph[1])) + 0.22 * lumps(turned(r, 0, a) + ph[2], 20, 0.30)  # It is a square cloth, and its corners hang lowest.
    for j in range(1, rows + 1):
        t = j / rows
        long = hang * (0.72 + square + 0.10 * np.sin(5 * a + ph[2])) * t
        wave = 0.5 + 0.5 * pleat
        loose = soft(t * 2.5) if tied is None else (0.45 * soft(t * 3) * (1 - soft((t - tied + 0.30) / 0.3)) + soft((t - tied) / 0.35) + 0.10)
        p = turned(r + 0.007 + (0.012 + 0.050 * wave) * loose, 0, a)
        p[:, 1] = 0.006 - long
        g.append(p)
        c.append(colour * ((1.0 - 0.34 * (1 - wave) * np.minimum(loose + 0.35, 1)) * (1 - 0.16 * t))[:, None])
    g, c = np.array(g), np.array(c)
    # Wet has crept into it from below.
    wet_ = soft(0.9 * lumps(g + ph[0], 17, 0.17) - 0.05) * 0.45
    c[1:] = blend(c[1:], colour * vec(0.50, 0.43, 0.34), wet_[1:])
    g[:, -1], c[:, -1] = g[:, 0], c[:, 0]
    sheet(k, name, f, g, c, loop=True)
    if tied is not None:
        y = -0.004 - hang * (0.72 + square + 0.10 * np.sin(5 * a + ph[2])) * tied
        y = 0.6 * y.mean() + 0.4 * y
        string = [f.at(*p) for p in turned(r + 0.017 + 0.004 * pleat, y, a)]
        k.rope(string, 0.0042, vec(0.20, 0.14, 0.08) / (0.383, 0.338, 0.231), 4)


@drape.kept
def pegged(seed, wide, long, at, out=0.055, rows=20, across=15):
    """A square cloth on a peg that is so far `out` from the wall. It hangs by one place of its edge, `at` along it."""
    r = np.random.default_rng(seed)
    X, Y = np.meshgrid(np.linspace(-at * wide, (1 - at) * wide, across), np.linspace(0, -long, rows))
    flat, far, a = np.stack([X, Y], -1), np.hypot(X, Y), np.arctan2(X, -Y + 1e-6)
    fold = np.sin(a * 6 + r.uniform(0, 6)) * (0.01 + 0.045 * np.minimum(far / 0.4, 1))
    start = np.stack([far * np.sin(a * 0.55), -far * np.cos(a * 0.55) * 0.985, np.maximum(out + fold, 0.02)], -1)
    pins = far < wide / across * 1.6
    start[pins] = np.stack([X * 0.45, Y * 0.6, out + 0 * X], -1)[pins]

    def bounds(p):
        touch = p[:, 2] < 0.014
        p[:, 2] = np.maximum(p[:, 2], 0.014)
        return p, touch

    blow = r.uniform(-1, 1)
    g = drape.fall(flat, start, pins, bounds, 0.16, 0.026, steps=300, wind=lambda step: np.array([0.3 * blow * np.sin(step / 15), 0, 0.3 * np.sin(step / 11)]))
    for _ in range(3):  # No thread of it is bent as sharply as that.
        q = np.pad(g, ((1, 1), (1, 1), (0, 0)), "edge")
        g[1:-1, 1:-1] = (0.45 * g + 0.1375 * (q[:-2, 1:-1] + q[2:, 1:-1] + q[1:-1, :-2] + q[1:-1, 2:]))[1:-1, 1:-1]
        for e in (0, -1):
            g[1:-1, e] = 0.45 * g[1:-1, e] + 0.275 * (g[:-2, e] + g[2:, e])
            g[e, 1:-1] = 0.45 * g[e, 1:-1] + 0.275 * (g[e, :-2] + g[e, 2:])
    return g


def hung(k, f, wide, long, colour, name="sacking", seed=3, at=0.5, stain=None, strings=False):
    """An apron or a cloth on a peg, which is the middle of the frame. It falls along -Y before the plane z = 0."""
    g = pegged(seed, wide, long, at)
    rows, across = g.shape[:2]
    n = np.zeros(g.shape)
    a = np.cross(g[1:, 1:] - g[:-1, :-1], g[1:, :-1] - g[:-1, 1:])
    for i in (0, 1):
        for j in (0, 1):
            n[i:rows - 1 + i, j:across - 1 + j] += a
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    n = np.where(n[..., 2:] < -0.05, -n, n)  # Where it has turned about one sees its other side.
    U, V = np.meshgrid(np.linspace(0, wide, across), np.linspace(0, long, rows))
    q = np.stack([U, V, 0 * U], -1) + seed
    c = colour * (0.92 + 0.12 * lumps(q, 18, 0.13) + 0.10 * np.clip(n[..., 2], 0, 1))[..., None]
    if stain is not None:
        c = blend(c, stain, soft(0.9 * lumps(q, 17, 0.16) + 0.9 * V / long - 0.45) * 0.75)
    edge = (V > long * 0.985) | (U < wide * 0.01) | (U > wide * 0.99)
    sheet(k, name, f, g, c * (1 - 0.25 * edge)[..., None], out=(0, 0, 1), uv=np.stack([U, V], -1), normals=n @ np.stack([f.x, f.y, f.z]))
    if strings:
        for s in (-1, 1):
            cord(k, [f.at(s * wide * 0.16, -0.02, 0.03), f.at(s * wide * 0.5, -long * 0.42, 0.05), f.at(s * wide * 0.44, -long * 0.72, 0.06)], 0.005, colour)


# ------------------------------------------------------------------------------------------------- the house
def masonry(r, side):
    """Field stones of every size in lime. The lime that was brushed over them has gone in patches."""
    k, w, x_ = r.k, r.w[side], r.k.r
    LONG[side] = w.long
    limed(r, side)
    spot = lambda x, y, z=0.0: vec(*(lambda o: (o @ HOUSE.x, y, o @ HOUSE.z))(w.f.at(x, 0, z) - HOUSE.o))
    # What is between the stones, in squares so that it can be washed here and bare there.
    m = k.plaster
    ready(k, m)
    xs = lambda a, b, step: np.linspace(a, b, max(1, ceil((b - a) / step)) + 1)
    for a, b in {(a, b) for a, b in zip(sorted({0, w.long, *(e for g in w.gaps for e in g[:2])}), sorted({0, w.long, *(e for g in w.gaps for e in g[:2])})[1:])}:
        for lo, hi in spans(r.high + LAP, [(g[2], g[3]) for g in w.gaps if g[0] < (a + b) / 2 < g[1]]):
            if b - a < 0.005 or hi - lo < 0.005:
                continue
            X, Y = np.meshgrid(xs(a, b, 0.42), np.unique(np.concatenate([xs(lo, hi, 0.42), [0.66] if lo < 0.5 and hi > 0.8 else []])))
            p = np.stack([X, Y, np.full_like(X, 0.001)], -1)
            q = np.stack([spot(x, y) for x, y in zip(X.ravel(), Y.ravel())]).reshape(*X.shape, 3)
            sheet(k, "plaster", w.f, p, wall_colour(q) * vec(0.66, 0.62, 0.56), out=(0, 0, 1))
    y, todo = -0.02, []
    while y < r.high - 0.02:
        h = min(x_.uniform(0.15, 0.33), r.high + LAP - y)
        x = -x_.uniform(0, 0.3)
        while x < w.long - 0.03:
            wide = x_.uniform(0.20, 0.62) * (0.75 + h)
            if w.long - x - wide < 0.14:
                wide = w.long - x
            a, b = max(x, 0.0), min(x + wide, w.long)
            x += wide
            if b - a < 0.06:
                continue
            rows = [(y, y + h)] if h < 0.24 or x_.random() < 0.6 else [(y, y + h * 0.48), (y + h * 0.48, y + h)]
            for lo, hi in rows:
                pieces = [(a, b)]
                for g0, g1, e0, e1 in w.gaps:
                    if e0 < hi and e1 > lo:
                        pieces = [p for s, t in pieces for p in ((s, min(t, g0)), (max(s, g1), t)) if p[1] - p[0] > 0.05]
                todo += [stone(k, s, t, lo, hi, framed(w, (s + t) / 2, lo, (t - s) / 2)) for s, t in pieces]
        # And what there is room for under a window and over it.
        for g0, g1, e0, e1 in w.gaps:
            for lo, hi in ((y, e0), (e1, y + h)):
                if y < e0 < y + h and hi == e0 or y < e1 < y + h and lo == e1:
                    if hi - lo > 0.045:
                        cut = g0 + (g1 - g0) * x_.uniform(0.35, 0.65)
                        todo += [stone(k, s, t, lo, hi, True) for s, t in ((g0, cut), (cut, g1))]
        y += h
    # What they give back is asked for all of them at once.
    o = w.f.o - HOUSE.o
    o, along = vec(o @ HOUSE.x, 0, o @ HOUSE.z), vec(w.f.x @ HOUSE.x, 0, w.f.x @ HOUSE.z)
    q = np.array([[*edge, *face] for edge, face, *_ in todo])
    looks = wall_colour(o + along * q[..., :1] + UP * q[..., 1:]) * C("stone", vec(1, 1, 1))
    for it, look in zip(todo, looks):
        edge = np.array(it[0])
        mid, t = edge.mean(0), np.linspace(0, 1, 7)[1:-1]
        lo, hi = edge.min(0), edge.max(0)
        X, Y = np.meshgrid(lo[0] + (hi[0] - lo[0]) * t, lo[1] + (hi[1] - lo[1]) * t)
        bare = holds(side, X, Y)
        at = holds(side, *edge.T)
        if min(bare.min(), at.min()) > 0.03:
            continue
        if (bare < 0.02).mean() < 0.42 and 0.35 < mid[0] < w.long - 0.35 and not framed(w, *mid, 0.12):
            # Of this one so little would be seen that it was left out, and its bed was filled with lime.
            q = np.unravel_index(bare.argmin(), bare.shape)
            top, own = vec(X[q], Y[q]), look[8:].mean(0) * vec(0.60, 0.56, 0.50)
            ready(k, k.plaster)
            if (bare < 0.02).mean() < 0.05:
                continue
            for i in range(0, 8, 2):
                e = (edge[i], edge[(i + 2) % 8], top)
                k.plaster.face([w.f.at(*p, z) for p, z in zip(e, (0.004, 0.004, 0.013))], w.f.z, [(p[0], -p[1]) for p in e], None, [own * 0.8, own * 0.8, own])
            continue
        if framed(w, *mid, (hi - lo)[0] / 2):  # There the lime between them has places of its own, in the open.
            ready(k, k.clay)
            tone = vec(0.66, 0.62, 0.56) * 0.9 * wall_colour(o + along * mid[0] + UP * mid[1])
            (x0, y0), (x1, y1) = lo, hi
            for q in (((x0, y0 - 0.014), (x1, y0 - 0.014), (x1, y0 + 0.006), (x0, y0 + 0.006)), ((x0 - 0.014, y0 - 0.014), (x0 + 0.006, y0 - 0.014), (x0 + 0.006, y1), (x0 - 0.014, y1))):
                k.clay.face([w.f.at(*e, 0.0035) for e in q], w.f.z, [(0, 0)] * 4, None, [tone] * 4)
        # Its middle lies where the most of it is seen.
        q = np.unravel_index(bare.argmin(), bare.shape) if at.max() > 0 else (2, 2)
        lay(k, w.f, *it, look, 0.8 * vec(X[q], Y[q]) + 0.2 * mid if at.max() > 0 else mid)


def framed(w, x, y, more=0.0):
    """Whether the frame of a door or of a window lies there, which no stone stands out over."""
    return any(a - 0.20 - more < x < b + 0.20 + more and y < hi + 0.24 and y > lo - 0.25 for _, a, b, lo, hi, _ in w.holes)


def stone(k, a, b, lo, hi, low=False):
    """Where the corners of a stone are in its wall, at the joint and on its face: eight, for none of them is square."""
    r = k.r
    g = r.uniform(0.001, 0.006)
    w, h = b - a, hi - lo
    jig = r.uniform(-1, 1, (4, 2)) * min(0.013, w * 0.08, h * 0.10)
    cut = np.where(r.random((4, 1)) < 0.60, r.uniform(0.03, 0.12, (4, 2)), r.uniform(0.12, 0.24, (4, 2))) * min(w, h)
    c = [vec(x, y) + j for (x, y), j in zip(((a + g, lo + g), (b - g, lo + g), (b - g, hi - g), (a + g, hi - g)), jig)]
    ring = []
    for i in range(4):
        p, before, after = c[i], c[i - 1], c[(i + 1) % 4]
        out_ = unit(p - (c[0] + c[1] + c[2] + c[3]) / 4) * min(w, h) * 0.02
        ring += [p + (before - p) / np.linalg.norm(before - p) * cut[i, 0] + out_, p + (after - p) / np.linalg.norm(after - p) * cut[i, 1] + out_]
    mid, out, e = sum(ring) / 8, 0.006 if low else r.uniform(0.006, 0.024), min(0.030, h * 0.15, w * 0.15)
    face = [p + (mid - p) / np.linalg.norm(mid - p) * e * r.uniform(0.6, 1.5) for p in ring]
    tone = r.uniform(0.70, 1.30) * (1 + vec(0.10, 0.02, -0.12) * r.uniform(-1, 1))
    tip = r.uniform(-0.35, 0.35, 2) * out
    return ring, face, [out + tip @ vec(*np.clip((p - mid) / (w / 2, h / 2), -1, 1)) * 0.6 + r.uniform(-0.002, 0.002) for p in face], 1 + (tone - 1) * 0.75


def lay(k, f, edge, face, z, tone, look, top):
    m, mid, n = k.stone, sum(edge) / 8, len(edge)
    lime = look[:n] * vec(0.64, 0.60, 0.54)
    look = look * tone
    half = max(np.linalg.norm(p - mid) for p in edge)
    ready(k, m)
    bend = [unit(f.z + f.way(*(0.32 * (p - mid) / half), 0)) for p in face]
    if half < 0.24 and np.hypot(*(top - mid)) < 0.01:
        m.face([f.at(*p, d) for p, d in zip(face, z)], f.z, [(p[0], -p[1]) for p in face], bend, [*look[n:]])
    else:
        high, own = np.mean(z) + 0.0015, look[n:].mean(0)
        for i in range(n):
            j = (i + 1) % n
            m.face([f.at(*face[i], z[i]), f.at(*face[j], z[j]), f.at(*top, high)], f.z, [(p[0], -p[1]) for p in (face[i], face[j], top)], [bend[i], bend[j], f.z], [look[n + i], look[n + j], own])
    away = [e + (e - q) / max(np.linalg.norm(e - q), 1e-6) * d for e, q, d in zip(edge, face, z)]
    for i in range(n):
        j = (i + 1) % n
        way = unit(f.way(*((edge[i] + edge[j]) / 2 - mid), 0)) + 0.9 * f.z
        low = 0.70 if edge[i][1] + edge[j][1] < 2 * mid[1] else 0.92
        side = [unit(f.way(*(edge[q] - mid), 0) / half + 0.9 * f.z) for q in (i, j)]
        m.face([f.at(*edge[i], -0.002), f.at(*edge[j], -0.002), f.at(*face[j], z[j]), f.at(*face[i], z[i])], way, [(p[0], -p[1]) for p in (away[i], away[j], face[j], face[i])],
               [*side, bend[j], bend[i]], [0.42 * lime[i] + 0.25 * look[i] * low, 0.42 * lime[j] + 0.25 * look[j] * low, look[n + j] * 0.97, look[n + i] * 0.97])


LONG = {}  # How long each wall is.


def holding(side, x, y):
    """Over nothing where the old coat of lime still holds. Returns where that was asked, too."""
    p = np.stack([x, y, 0 * np.asarray(x, float)], -1) + (17.0 * "front west east end".split().index(side) if side in "front west east end".split() else 0)
    # In the corners it was laid thickest, and there it has held.
    corner = 0.55 * soft(1 - np.minimum(x, LONG.get(side, 99) - np.asarray(x, float)) / 0.45) * soft((np.asarray(y) - 0.9) / 0.6)
    return corner + 1.35 * lumps(p * (0.8, 1, 1), 131, 0.95) + 0.20 * lumps(p, 132, 0.40) + 0.11 * lumps(p, 135, 0.13) + 0.55 * soft((np.asarray(y) - 1.1) / 1.6) - 0.58 - 0.6 * soft((0.9 - np.asarray(y)) / 0.5), p


LIMED = {}  # For each wall the squares of its coat, as (X, Y, how well it holds there, where that was asked).


def limed(r, side):
    w, step = r.w[side], 0.148
    whole = sorted({0, w.long, *(e for g in w.gaps for e in g[:2])})
    LIMED[side] = out = []
    for a, b in zip(whole, whole[1:]):
        for lo, hi in spans(r.high + LAP, [(g[2], g[3]) for g in w.gaps if g[0] < (a + b) / 2 < g[1]]):
            if b - a < 0.1 or hi - lo < 0.1:
                continue
            X, Y = np.meshgrid(np.linspace(a + 0.034 * (a == 0), b - 0.034 * (b == w.long), max(2, round((b - a) / step)) + 1), np.linspace(lo, hi, max(2, round((hi - lo) / step)) + 1))
            hold, p = holding(side, X, Y)
            # No hole as small as a fist, and no crumb of lime that hangs on by itself.
            bare = np.pad(hold < 0, 1, mode="edge")
            about_ = sum(bare[i:i + X.shape[0], j:j + X.shape[1]].astype(int) for i in range(3) for j in range(3))
            out.append((X, Y, np.where((hold < 0) & (about_ <= 3), 0.04, np.where((hold >= 0) & (about_ >= 6), -0.04, hold)), p))


def holds(side, x, y):
    """The same as `holding`, but as the coat was laid: between the corners of its squares, and without what is too small."""
    x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
    got = holding(side, x, y)[0]
    for X, Y, hold, _ in LIMED[side]:
        at = (x >= X[0, 0] - 0.04) & (x <= X[0, -1] + 0.04) & (y >= Y[0, 0] - 1e-6) & (y <= Y[-1, 0] + 1e-6)
        if at.any():
            i, j = (np.clip((q[at] - c[0]) / (c[1] - c[0]), 0, len(c) - 1.001) for q, c in ((y, Y[:, 0]), (x, X[0])))
            i0, j0 = i.astype(int), j.astype(int)
            s, t = i - i0, j - j0
            got[at] = (hold[i0, j0] * (1 - t) + hold[i0, j0 + 1] * t) * (1 - s) + (hold[i0 + 1, j0] * (1 - t) + hold[i0 + 1, j0 + 1] * t) * s
    return got


def render(r, side):
    """Where the old coat of lime still holds. It is as thick as a finger, and where it has fallen off one sees its broken edge."""
    k, w = r.k, r.w[side]
    o = w.f.o - HOUSE.o
    for X, Y, hold, p in LIMED[side]:
        z = 0.029 + 0.012 * soft(hold / 0.30) + 0.005 * lumps(p, 133, 0.22)
        z = np.where(np.array([[framed(w, x, y) for x, y in zip(*row)] for row in zip(X, Y)]), np.minimum(z, 0.013), z)
        at = vec(o @ HOUSE.x, 0, o @ HOUSE.z) + vec(w.f.x @ HOUSE.x, 0, w.f.x @ HOUSE.z) * X[..., None] + UP * Y[..., None]
        c = wall_colour(at) * 0.55 + 0.45 * blend(wall_colour(at), WHITE, 0.55)
        # Water has run down it here and there, and it is brown where it comes loose.
        run = soft(1.0 * lumps(p * (1, 0.16, 1), 134, 0.30) - 0.30)
        c = blend(c, vec(0.16, 0.125, 0.082), 0.40 * run * soft((2.9 - Y) / 1.2))
        c = blend(c, vec(0.17, 0.135, 0.092), 0.45 * soft(1 - hold / 0.16))
        coat(k, "plaster", w.f, np.stack([X, Y, z], -1), c, hold, np.stack([X, -Y], -1))


def coat(k, name, f, g, c, hold, uv, normals=None, thin=False):
    """Of a surface what `hold` is over nothing for, cut along that line, with the thickness of its edge, unless it is `thin` as water."""
    m = k.batches[name]
    ready(k, m)
    p = f.o + g[..., :1] * f.x + g[..., 1:2] * f.y + g[..., 2:] * f.z
    c = np.asarray(c) * _share(name)
    a = np.cross(p[1:, 1:] - p[:-1, :-1], p[1:, :-1] - p[:-1, 1:])
    a = a * (1 if (a @ f.z).sum() > 0 else -1)
    n = np.zeros_like(p)
    rows, cols = p.shape[:2]
    for i in (0, 1):
        for j in (0, 1):
            n[i:rows - 1 + i, j:cols - 1 + j] += a
    if normals is not None:
        n = normals
    on = np.maximum.reduce([hold[1:, 1:], hold[:-1, :-1], hold[1:, :-1], hold[:-1, 1:]]) > 0
    for i, j in zip(*np.nonzero(on)):
        e = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
        pts, cut = [], []
        for q, s in zip(e, e[1:] + e[:1]):
            h0, h1 = hold[q], hold[s]
            if h0 > 0:
                pts.append([x[q] for x in (p, uv, n, c)])
                cut.append(False)
            if (h0 > 0) != (h1 > 0):
                t = np.clip(h0 / (h0 - h1), 0.04, 0.96)
                pts.append([x[q] * (1 - t) + x[s] * t for x in (p, uv, n, c)])
                pts[-1][0] = pts[-1][0] - f.z * 0.005
                pts[-1][3] = pts[-1][3] * 0.90
                cut.append(True)
        if len(pts) < 3:
            continue
        if thin or not any(cut):
            m.face([x[0] for x in pts], a[i, j], [x[1] for x in pts], [x[2] for x in pts], [x[3] for x in pts])
            continue
        mid = [sum(x[q] for x in pts) / len(pts) for q in range(4)]
        for q in range(len(pts)):
            u, v = pts[q], pts[(q + 1) % len(pts)]
            if not (cut[q] and cut[(q + 1) % len(pts)]):
                m.face([u[0], v[0], mid[0]], a[i, j], [u[1], v[1], mid[1]], [u[2], v[2], mid[2]], [u[3], v[3], mid[3]])
                continue
            # Its broken edge has corners of its own, and under it lies the coarse coat.
            out = (u[0] + v[0]) / 2 - mid[0]
            out = unit(out - f.z * (out @ f.z))
            long = np.linalg.norm(u[0] - v[0])
            line = [u]
            for t in ((0.35, 0.68) if long > 0.05 else ()):
                e = [x * (1 - t) + y * t for x, y in zip(u, v)]
                e[0] = e[0] + out * k.r.uniform(-0.16, 0.16) * long - f.z * k.r.uniform(0, 0.003)
                line.append(e)
            line.append(v)
            deep = lambda x: x[0] - f.z * ((x[0] - f.o) @ f.z + 0.002) + out * 0.012
            for p0, p1 in zip(line, line[1:]):
                m.face([p0[0], p1[0], mid[0]], a[i, j], [p0[1], p1[1], mid[1]], [p0[2], p1[2], mid[2]], [p0[3], p1[3], mid[3]])
                m.face([p0[0], p1[0], deep(p1), deep(p0)], out + 0.5 * f.z, [p0[1], p1[1], p1[1] + 0.03, p0[1] + 0.03], [unit(out + 1.2 * f.z)] * 2 + [unit(out + 0.5 * f.z)] * 2, [p0[3] * 1.02, p1[3] * 1.02, p1[3] * 0.90, p0[3] * 0.90])


FLOOR = []
GRIT = 1.4  # How much finer the grain of the paving is than that of the walls: it has been walked on.


def floor_at(u, v):
    """How high the paving is at some places, and what it gives back."""
    u, v = np.asarray(u, float), np.asarray(v, float)
    y, c = np.full(u.shape, -0.004), np.broadcast_to(vec(0.060, 0.052, 0.042), (*u.shape, 3)).copy()
    for a, b, lo, hi, us, vs, Y, col in FLOOR:
        on = (u >= a) & (u < b) & (v >= lo) & (v < hi)
        if on.any():
            i, j = np.interp(u[on], us, np.arange(len(us))), np.interp(v[on], vs, np.arange(len(vs)))
            i0, j0 = np.minimum(i.astype(int), len(us) - 2), np.minimum(j.astype(int), len(vs) - 2)
            s, t = i - i0, j - j0
            for di, dj, w in ((0, 0, (1 - s) * (1 - t)), (1, 0, s * (1 - t)), (0, 1, (1 - s) * t), (1, 1, s * t)):
                y[on] = (0 if di + dj == 0 else y[on]) + w * Y[i0 + di, j0 + dj]
                c[on] = (0 if di + dj == 0 else c[on]) + w[:, None] * col[i0 + di, j0 + dj]
    return y, c


def over_floor(k, u, v, dark, up=0.0016, level=None, tint=vec(1, 1, 1), loop=False):
    """The paving once more, a hair above itself and as much darker as `dark` says: what is damp, and what lies in the shadow of a thing."""
    y, c = floor_at(u, v)
    if level is not None:
        y = np.where(dark < 0.75, np.maximum(y, level), y)
    c = c * dark[..., None] * (1 - (1 - tint) * (1 - dark)[..., None])
    sheet(k, "stone", HOUSE, np.stack([u, y + up, v], -1), c, out=(0, 1, 0), uv=np.stack([u, v], -1) * GRIT, loop=loop)


def pool_on(k, u, v, full, seed):
    """Water that stands on the paving, a few millimetres deep: the stone under it, dark, and over that what there is of a window for somebody
    who stands where he sees it. That goes out when the evening comes. `full` is over nothing where there is water."""
    y, c = floor_at(u, v)
    wet_ = soft(full / 0.35)
    dark, best = c * (1 - 0.46 * wet_[..., None]) * blend(vec(1, 1, 1), vec(0.92, 0.95, 1.0), wet_), None
    level = float((y * (full > 0)).sum() / max((full > 0).sum(), 1))
    g = np.stack([u, np.maximum(y, level - 0.002) + 0.0034, v], -1)
    for eye in EYES:
        if 1.1 < hypot(eye[0] - u.mean(), eye[1] - v.mean()) < 4.2:
            got = mirror(HOUSE, g * (1, 0, 1) + (0, level, 0), dark, eye, None, seed, 0.016, 0.10, None, 2.8, 2.6)
            more = (got[0] - dark).mean(-1)
            much = (more * (full > 0)).sum()
            if best is None or much > best[0]:
                best = much, got[1], more
    n = np.broadcast_to(UP, g.shape)
    if best is not None:
        _, n, more = best
        lie = np.clip(more / max((more * (full > 0)).max(), 1e-6), 0, 1) * soft(full / 0.55)
        lie = soft((lie - 0.24) / 0.40) * (0.84 + 0.34 * lumps(g + seed, 166, 0.07))
        dark = dark + vec(0.040, 0.043, 0.047) * lie[..., None]
        n = UP + (n - UP) * soft(lie * 1.6)[..., None]
        n = n / np.linalg.norm(n, axis=-1, keepdims=True)
    coat(k, "stone", SimpleNamespace(o=HOUSE.at(0, 0, 0), x=HOUSE.x, y=-HOUSE.z, z=UP), np.stack([u, -v, g[..., 1]], -1), dark, full, np.stack([u, v], -1) * GRIT, n, True)


def outward(way):
    """The same places round a thing, in the order that has its outside to the left."""
    p = np.array(way, float)
    q = np.roll(p, -1, 0)
    return way if (p[:, 0] * q[:, 1] - q[:, 0] * p[:, 1]).sum() < 0 else way[::-1]


def stand(k, way, loop=True, reach=0.13, deep=0.30):
    """Where a thing stands: no light comes under its foot, and what has run down it has made the floor dark. `way` as for `foot`."""
    way = outward(way) if loop else way
    p, pts, out = np.array(way, float), [], []
    edges = [unit(b - a) for a, b in zip(p, np.roll(p, -1, 0))]
    for j, here in enumerate(p):
        before, after = (edges[j - 1] if loop or j else edges[j]), (edges[j] if loop or j < len(p) - 1 else edges[j - 1])
        turn = before @ after
        for t in (0.5,) if turn > 0.55 else (0, 0.33, 0.67, 1):  # Round a corner it goes in an arc.
            d = unit(before * (1 - t) + after * t) if turn > -0.9 else after
            pts.append(here)
            out.append((d[1], -d[0]))
        if loop or j < len(p) - 1:
            there = p[(j + 1) % len(p)]
            n = max(1, round(np.linalg.norm(there - here) / 0.20))
            for i in range(1, n):
                pts.append(here + (there - here) * i / n)
                out.append((after[1], -after[0]))
    pts, out = (pts + pts[:1], out + out[:1]) if loop else (pts, out)
    pts, out = np.array(pts), np.array(out)
    wide = reach * np.clip(1 + 0.8 * lumps(np.stack([pts[:, 0], 0 * pts[:, 0], pts[:, 1]], -1), 144, 0.16), 0.55, 1.6)
    at = [pts + out * (t * wide)[:, None] if t > 0 else pts + out * 0.002 for t in (0, 0.16, 0.45, 1.0)]
    dark = np.array([deep, 0.16 + deep * 1.05, 0.80, 1.0])[:, None] * np.ones(len(pts))
    g = np.array(at)
    over_floor(k, g[..., 0], g[..., 1], dark, 0.0034)


def cast(k, u, v, r, long=0.8, dark=0.50, fire=(2.75, 2.75)):
    """The shadow that a thing on the floor throws from the fire. The corners of the paving lie too far apart to carry it."""
    d = vec(u - fire[0], v - fire[1])
    d /= np.linalg.norm(d)
    T, S = np.meshgrid((0.0, 0.25, 0.5, 0.78, 1.0), (-1.45, -0.85, 0.0, 0.85, 1.45), indexing="ij")
    w = r * (1 + 0.45 * T)
    U, V = u + d[0] * (r * 0.4 + long * T) - d[1] * S * w, v + d[1] * (r * 0.4 + long * T) + d[0] * S * w
    V = np.minimum(V, DRAIN - 0.156) if v < DRAIN else np.maximum(V, DRAIN + 0.156)
    over_floor(k, U, V, 1 - dark * (1 - T) ** 0.8 * (np.abs(S) < 1), 0.0030)


LAMPS = (((4.98, 3.28), (1.0, 0.62, 0.30), 1.0), ((4.98, 7.82), (1.0, 0.62, 0.30), 1.0), ((8.60, 5.23), (1.0, 0.62, 0.30), 0.7), ((2.62, 2.62), (1.0, 0.40, 0.11), 1.7))  # Where each stands, its colour, and how strong it is.


def streak(k, u, y, v, long, wide, much):
    """The image of a lamp or of the fire in something wet: drawn out towards whoever looks, and so away from the lamp, broken and soft."""
    best = max(LAMPS, key=lambda l: l[2] / (0.5 + (u - l[0][0]) ** 2 + (v - l[0][1]) ** 2))
    d = vec(u - best[0][0], v - best[0][1])
    far = np.linalg.norm(d)
    if far < 0.35:
        return
    d /= far
    c = vec(*best[1]) * much * best[2] / (1 + (far / 2.3) ** 2)
    m = k.batches["flame"]
    first = len(m.p)
    for x, z, t in ((0, 0, 1.0), (1, 0, 0), (0.45, 1, 0), (-0.45, 1, 0), (-1, 0, 0), (-0.45, -1, 0), (0.45, -1, 0)):
        m.p.append(HOUSE.at(u + d[0] * x * long - d[1] * z * wide, y, v + d[1] * x * long + d[0] * z * wide))
        m.n.append(UP)
        m.uv.append(np.zeros(2))
        m.c.append(c * t)
    m.i += [(first, first + 1 + j, first + 1 + (j + 1) % 6) for j in range(6)]
    m.w += [0] * (len(m.p) - len(m.w))


def glimmer(k, y, holds, much=0.30, wide=0.016, long=0.11, eyes=None, waves=1, seed=5):
    """The lamps as they lie in still water at the height `y`: where the light goes from each of them to an eye. `holds(u, v)` is where there
    is water. They are always there, for the lamps are; by day they are lost in the light of the windows."""
    r = np.random.default_rng(seed)
    for eye in EYES if eyes is None else eyes:
        for j, ((u, v), _, _) in enumerate(LAMPS):
            up, down = (2.02 if j < 3 else 0.55) - y, 1.62 - y
            if up < 0.1:
                continue
            t = down / (up + down)
            for w in range(waves):
                e = (w - (waves - 1) / 2) * 1.3 * long
                d = vec(u - eye[0], v - eye[1])
                d = d / max(np.linalg.norm(d), 1e-6)
                a, b = eye[0] + (u - eye[0]) * t + d[0] * e + r.normal(0, 0.012) * (waves > 1), eye[1] + (v - eye[1]) * t + d[1] * e + r.normal(0, 0.012) * (waves > 1)
                if holds(a, b):
                    streak(k, a, y + 0.0015, b, long * r.uniform(0.8, 1.2), wide * r.uniform(0.8, 1.3), much * (1 - 0.5 * abs(e) / max(long * waves, 1e-6)))


def sheen(k):
    """What is wet shines: the lamps and the fire lie in it in streaks, by the well, along the drain and where it was spilt."""
    r = np.random.default_rng(91)
    left = 34
    inside = lambda u, v: any(a0 - 0.03 < u < a1 + 0.03 and c0 - 0.03 < v < c1 + 0.03 for (a0, a1, b0, b1, c0, c1), _ in MASSES) or COOLER[0] - 0.1 < u < COOLER[1] + 0.1 and COOLER[2] - 0.1 < v < COOLER[3] + 0.1
    for _ in range(9000):
        if r.random() < 0.20:  # In the pools too.
            a, b, c, d, turn = POOLS[int(r.integers(len(POOLS)))]
            t, q = r.uniform(0, 2 * pi), 0.80 * r.random() ** 0.5
            x, z = c * q * cos(t) * 0.7, d * q * sin(t) * 0.7
            w = turn * pi / 180
            u, v, much = a + x * cos(w) + z * sin(w), b - x * sin(w) + z * cos(w), 1.5
        else:
            u, v = r.uniform(0.9, 8.3), r.uniform(2.3, 8.0)
            much = float(wet(np.array(u), np.array(v)))
            if much < 0.62 or lump((u, 0, v), 201, 0.35) < 0.05:
                continue
        if inside(u, v) or abs(v - DRAIN) < 0.09:
            continue
        y = float(floor_at(np.array([u]), np.array([v]))[0][0])
        if y < -0.010:
            continue
        streak(k, u, y + 0.0062, v, r.uniform(0.10, 0.26), r.uniform(0.030, 0.065), much * r.uniform(0.022, 0.060))
        left -= 1
        if not left:
            break


def paving(r):
    """Slabs as they came from the quarry, sunk here and there, black where it is wet."""
    k, x_ = r.k, r.k.r
    u0, u1, v0, v1 = r.spec.box
    lo, hi = DRAIN - 0.15, DRAIN + 0.15
    todo, slabs = [(u0, u1, v0, lo), (8.30, u1, lo, hi), (u0, u1, hi, v1)], []
    while todo:
        a, b, c, d = todo.pop()
        long, across = max(b - a, d - c), min(b - a, d - c)
        if long > x_.uniform(0.76, 1.34) or long > 2.1 * across and long > 0.6:
            t = x_.uniform(0.38, 0.62)
            todo += [(a, a + (b - a) * t, c, d), (a + (b - a) * t, b, c, d)] if b - a > d - c else [(a, b, c, c + (d - c) * t), (a, b, c + (d - c) * t, d)]
        else:
            slabs.append((a, b, c, d))
    FLOOR.clear()
    H = HOUSE
    for a, b, c, d in slabs:
        g, low = x_.uniform(0.003, 0.008), -x_.uniform(0.0, 0.012)
        tone = vec(0.215, 0.188, 0.150) * x_.uniform(0.72, 1.25) * (1 + vec(0.06, 0, -0.07) * x_.uniform(-1, 1))
        tilt = x_.uniform(-0.006, 0.006, 2)
        cell = 0.27 if float(wet(np.array((a + b) / 2), np.array((c + d) / 2))) > 0.45 else 0.40
        nu, nv = max(2, round((b - a) / cell)), max(2, round((d - c) / cell))
        inner = lambda p, q, n: np.concatenate([[p, p + g, p + g + 0.022], np.linspace(p + g, q - g, n + 1)[1:-1], [q - g - 0.022, q - g, q]])
        U0, V0 = np.meshgrid(inner(a, b, nu), inner(c, d, nv), indexing="ij")
        q = np.stack([U0, 0 * U0, V0], -1)
        # The outermost row is what has been trodden into the joint, the next the foot of the stone, and the third its shoulder.
        ring = np.minimum(np.minimum(np.arange(U0.shape[0]), np.arange(U0.shape[0])[::-1])[:, None], np.minimum(np.arange(U0.shape[1]), np.arange(U0.shape[1])[::-1])[None])
        joint, edge = ring == 0, ring == 1
        give = np.zeros_like(U0)
        for i_ in (0, 1):
            for j_ in (0, 1):
                e_ = x_.uniform(0.0, 0.016) + (0.035 if x_.random() < 0.16 else 0)
                for di, dj, w_ in ((1, 1, 1.0), (1, 2, 0.8), (2, 1, 0.8), (2, 2, 0.75), (1, 3, 0.25), (3, 1, 0.25)):
                    give[di if i_ == 0 else -1 - di, dj if j_ == 0 else -1 - dj] = e_ * w_
        wander = 0.007 * np.abs(lumps(q, 25, 0.09)) * (edge + 0.7 * (ring == 2)), 0.007 * np.abs(lumps(q + 7, 25, 0.09)) * (edge + 0.7 * (ring == 2))
        U = U0 + np.sign((a + b) / 2 - U0) * (give + wander[0])
        V = V0 + np.sign((c + d) / 2 - V0) * (give + wander[1])
        worn = 0.006 * lumps(q, 21, 0.30) + tilt[0] * (U - (a + b) / 2) / (b - a) + tilt[1] * (V - (c + d) / 2) / (d - c)
        Y = low + np.minimum(worn, 0.006) - edge * 0.011
        Y = Y - 0.020 * soft(sunk(U, V) / 0.75)
        dirt = lumps(q, 26, 0.22)
        Y = np.where(joint, -0.0125 + 0.005 * dirt + 0.003 * lumps(q, 27, 0.05), Y)
        w = wet(U, V)
        # Where they walk it is rubbed pale, and dirt lies along the walls.
        path = 0.22 * near(U, V, (7.2, 5.9), 2.2) + 0.18 * near(U, V, (5.2, 4.4), 1.9) + 0.15 * near(U, V, (3.2, 3.2), 1.2)
        col = tone * (1 + path + 0.16 * lumps(q, 22, 0.16) + 0.14 * lumps(q, 28, 0.5) - 0.20 * edge)[..., None]
        foot = np.minimum(np.minimum(U - u0, u1 - U), np.minimum(V - v0, v1 - V))
        col = col * (1 - 0.45 * soft(1 - foot / 0.40))[..., None]
        col = blend(col, vec(0.085, 0.066, 0.046), soft(0.9 * lumps(q + 40, 29, 0.33) - 0.18) * 0.55)
        col = blend(col, tone * vec(0.30, 0.31, 0.32), w * 0.95)
        # Under the cooler it is dark, and there nobody sweeps.
        under = soft(np.minimum(np.minimum(U - COOLER[0], COOLER[1] - U), np.minimum(V - COOLER[2], COOLER[3] - V)) / 0.30 + 0.35)
        col = col * (1 - 0.45 * under)[..., None]
        earth = blend(vec(0.072, 0.056, 0.040), vec(0.135, 0.112, 0.082), soft(0.45 + 0.9 * dirt))
        earth = blend(earth, vec(0.045, 0.052, 0.026), soft(w + 0.5 * lumps(q + 3, 30, 0.25) - 0.35) * 0.7)
        col = np.where(joint[..., None], earth, np.where(edge[..., None], 0.55 * col + 0.35 * earth, col))
        # Where it is wet and worn it is dark and smooth, and the windows lie in it, broken, for whoever comes in at the door.
        W = soft((w - 0.30) / 0.30) * ~joint
        col = blend(col, tone * vec(0.155, 0.16, 0.17), W * 0.92)
        P = np.stack([U, Y, V], -1)
        ways = np.cross(np.gradient(P, axis=1), np.gradient(P, axis=0))
        ways = ways / np.maximum(np.linalg.norm(ways, axis=-1, keepdims=True), 1e-9)
        ways = ways @ np.stack([H.x, UP, H.z])
        lit = col
        if W.max() > 0.05:
            got, turned_ = mirror(H, P, col, (8.25, 5.80), None, 5, 0.030, 0.11, None, 0.34, 5.0)
            lit = blend(col, got, W)
            ways = ways * (1 - W)[..., None] + turned_ * W[..., None]
            ways = ways / np.linalg.norm(ways, axis=-1, keepdims=True)
        sheet(k, "stone", H, P, lit, out=(0, 1, 0), uv=np.stack([U, V], -1) * GRIT, normals=ways)
        FLOOR.append((a, b, c, d, U0[:, 0], V0[0], Y, col))
    r.under(u0, u1, v0, v1, -0.052, vec(0.012, 0.010, 0.008))
    # The channel, cut in one row of longer stones, and what runs in it.
    u = u0
    end = 8.30
    while u < end - 0.02:
        b = min(end, u + x_.uniform(0.6, 1.1))
        tone = vec(0.110, 0.096, 0.076) * x_.uniform(0.8, 1.15)
        sec = ((-0.150, -0.014), (-0.140, -0.006), (-0.082, -0.007), (-0.066, -0.020), (0.0, -0.046), (0.066, -0.020), (0.082, -0.007), (0.140, -0.006), (0.150, -0.014))
        us = np.concatenate([[u + 0.005], np.linspace(u + 0.02, b - 0.02, max(2, round((b - u) / 0.3)) + 1), [b - 0.005]])
        g = np.array([[(e, y - (0.008 if e in (us[0], us[-1]) else 0) + 0.003 * lump((e, 0, z), 23, 0.2), DRAIN + z) for z, y in sec] for e in us])
        sheet(k, "stone", H, g, blend(tone * np.array([0.55, 0.85, 0.66, 0.34, 0.20, 0.34, 0.66, 0.85, 0.55])[None, :, None] * (1 + 0.3 * lumps(g, 37, 0.13))[..., None], vec(0.030, 0.040, 0.014), np.array([0.1, 0.25, 0.7, 0.85, 0.9, 0.85, 0.7, 0.25, 0.1])[None] * soft(0.55 + 0.9 * lumps(g + 5, 38, 0.3))), out=(0, 1, 0), uv=g[..., (0, 2)])
        u = b
    us = np.linspace(0.95, 8.1, 64)
    half = 0.046 + 0.010 * np.sin(us * 7) + 0.006 * np.sin(us * 19)
    g = np.array([[(a, -0.030, DRAIN + s * h) for a, h in zip(us, half)] for s in (-1, -0.5, 0, 0.5, 1)])
    c, normals = mirrored(H, g, vec(0.017, 0.0135, 0.0085) * (1 + 0.4 * lumps(g, 39, 0.3))[..., None], (8.3, 4.6), None, 3, 0.085, 0.07, None, 0.34, 1.5)
    c = blend(c, vec(0.030, 0.027, 0.017), np.array([0.85, 0.25, 0, 0.25, 0.85])[:, None] * np.ones(len(us)))
    sheet(k, "clay", H, g, c, out=(0, 1, 0), normals=normals)
    # It goes out under the western wall, through a grate that keeps the rats where they are.
    k.tint(k.clay, vec(0.004, 0.004, 0.004), 0)
    k.clay.face([H.at(a, -0.020, DRAIN + b) for a, b in ((u0, -0.13), (0.92, -0.13), (0.92, 0.13), (u0, 0.13))], UP, [(0, 0)] * 4)
    for j in range(7):
        z = DRAIN - 0.12 + 0.04 * j
        rod(k, H.at(u0, 0.000, z), H.at(0.95, 0.000, z), 0.0075, RUST, 5, m=k.forged, ends=False)
    for a in (0.50, 0.72, 0.94):
        iron(k, H.at(a, 0.005, DRAIN - 0.14), H.at(a, 0.005, DRAIN + 0.14), 0.022, 0.012, RUST, chip=0)


def film(k, f, grid, much, seed=0, ripple=0.5, tone=vec(1.0, 0.95, 0.85)):
    """The skin of water: it lays a little of the light of the room over what is under it, and has no edge. `much` is for each place."""
    m = k.batches["flame"]
    g = np.asarray(grid, float)
    shine = np.clip(0.75 + ripple * lumps(g + seed, 24, 0.42) + 0.5 * ripple * lumps(g + seed, 124, 0.11), 0.1, 2) * much
    first, (rows, cols) = len(m.p), g.shape[:2]
    for p, c in zip(g.reshape(-1, 3), shine.ravel()):
        m.p.append(f.at(*p))
        m.n.append(f.y)
        m.uv.append(np.zeros(2))
        m.c.append(tone * float(c))
    for i in range(rows - 1):
        for j in range(cols - 1):
            a = first + i * cols + j
            m.i += [(a, a + 1, a + cols + 1), (a, a + cols + 1, a + cols)]
    m.w += [0] * (len(m.p) - len(m.w))


def water_in(k, f, r, y, deep, seed, colour=vec(0.050, 0.044, 0.034), much=0.030, n=18):
    """Clear water in a vessel: one sees its bottom, darker, and the light on top of it."""
    x, z, _ = disc(int(np.clip(round(r * 36), 6, 18)))
    g = np.stack([x * r, 0 * x + y, z * r], -1)
    o = f.o - HOUSE.o
    at = vec(o @ HOUSE.x, o @ HOUSE.z)
    far = np.hypot(x, z)
    base = colour * (0.45 + 0.30 * lumps(g + seed, 8, 0.2) + 0.9 * soft((far - 0.6) / 0.4))[..., None]
    c, normals = max((mirror(f, g, base, e, (r, deep * 1.3), seed % 7, 0.012, 0.16, None, 0.62, 0.30) for e in EYES), key=lambda got: got[0].mean(-1).std())
    if r > 0.2:
        window_in(k, (f.o - HOUSE.o)[1] + y + 0.0010, [tuple(at + (r - 0.008) * vec(cos(t), sin(t))) for t in np.linspace(0, 2 * pi, 20, endpoint=False)], (*EYES, *(at + q * vec(cos(t), sin(t)) for t in np.arange(12) * pi / 6 for q in (1.0, 1.7))), 0.7, seed)
    sheet(k, "clay", f, g, c, out=(0, 1, 0), normals=normals)
    if r > 0.1:
        glimmer(k, (f.o - HOUSE.o)[1] + y, lambda u, v: hypot(u - at[0], v - at[1]) < r * 0.85, 0.28, 0.011, 0.055)
        t = np.linspace(0, 2 * pi, 17)
        film(k, f, [turned(r - 0.002 - e, y + 0.0015, t) for e in (0, 0.0035, 0.008)], np.array([0, 0.060, 0])[:, None] * np.clip(0.15 + np.sin(t + seed) * 0.8 + 0.5 * np.sin(3 * t + seed), 0, 1.2), seed, 0.2)


def ripples(k, f, far=0.16):
    """Rings that go out from where something runs in."""
    a = np.linspace(0, 2 * pi, 15)
    at = (0.0, 0.012, 0.022, 0.036, 0.048, 0.066, 0.082, 0.104, 0.125, far)
    film(k, f, [turned(q * (1 + 0.06 * np.sin(3 * a + q * 40)), 0.003, a) for q in at], np.array([0.10, 0.02, 0.07, 0.012, 0.045, 0.006, 0.022, 0.003, 0.010, 0.0])[:, None] * np.clip(0.6 + 0.9 * np.sin(a + 0.5), 0, 2), 3, 0.2)


# Where the paving has sunk, and the water stands: the middle, half its length and its width, how it is turned, and where one stands who sees
# a window in it.
HOLLOWS = ((6.42, 2.84, 0.62, 0.34, 28, ((5.3, 4.2),)), (4.52, 2.76, 0.42, 0.22, -14, ((4.9, 4.6),)), (2.72, 4.62, 0.36, 0.22, 48, ((3.9, 6.6),)))


def sunk(u, v, more=1.0):
    """How deep in one of the hollows a place is, from under 0 outside them to 1."""
    best = np.full(np.shape(u), -1.0)
    for a, b, c, d, turn, _ in HOLLOWS:
        t = turn * pi / 180
        x, z = (u - a) * cos(t) - (v - b) * sin(t), (u - a) * sin(t) + (v - b) * cos(t)
        best = np.maximum(best, 1 - np.hypot(x / (c * more), z / (d * more)) + 0.22 * lumps(np.stack([u, 0 * u, v], -1), 225, 0.17))
    return best


POOLS = ((4.24, 4.24, 0.25, 0.14, 22), (7.35, 3.05, 0.30, 0.12, -8), (3.10, 6.62, 0.22, 0.12, -20), (1.92, 7.58, 0.13, 0.27, 10), (8.02, 4.10, 0.16, 0.08, 40))


def standing(k, u, v, a, b, turn, eyes, seed):
    """Water in a hollow of the floor. Its shore is where the stones come up out of it."""
    t, level = turn * pi / 180, -0.0062
    x, z, _ = disc(16)
    x, z = x * a * 1.25, z * b * 1.25
    U, V = u + x * cos(t) + z * sin(t), v - x * sin(t) + z * cos(t)
    y, c = floor_at(U, V)
    hold = np.clip((level + 0.0030 - y) / 0.006, -1, 1)
    far = np.hypot(x / (a * 1.25), z / (b * 1.25))
    hold = np.minimum(hold, np.clip((0.86 - far) / 0.10 + 1.1 * lumps(np.stack([U, 0 * U, V], -1), 229, 0.13), -1, 1))
    g = np.stack([U, np.full_like(U, level), V], -1)
    base = c * 0.34 + vec(0.006, 0.006, 0.005)
    c, n = mirror(HOUSE, g, base, eyes[0], None, seed, 0.004, 0.25, None, 1.5, 0.25)
    coat(k, "clay", SimpleNamespace(o=HOUSE.at(0, 0, 0), x=HOUSE.x, y=-HOUSE.z, z=UP), np.stack([U, -V, g[..., 1]], -1), c, hold, np.stack([U, V], -1), n, True)
    # Round it the stone has drunk, and is as dark as a shadow.
    x_, z_, _ = disc(8)
    x_, z_ = x_ * a * 1.55, z_ * b * 1.75
    U_, V_ = u + x_ * cos(t) + z_ * sin(t), v - x_ * sin(t) + z_ * cos(t)
    y_, c_ = floor_at(U_, V_)
    drunk = np.clip((0.90 - np.hypot(x_ / (a * 1.55), z_ / (b * 1.75))) / 0.25 + 0.7 * lumps(np.stack([U_, 0 * U_, V_], -1), 232, 0.16), 0, 1)
    sheet(k, "stone", HOUSE, np.stack([U_, y_ + 0.0012, V_], -1), c_ * (1 - 0.62 * drunk)[..., None], out=(0, 1, 0), uv=np.stack([U_, V_], -1) * GRIT)
    wet_ = (y < level - 0.0005) & (hold > 0.3)
    if wet_.sum() > 5:
        for eye in eyes:
            window_in(k, level + 0.0014, hull(list(zip(U[wet_], V[wet_]))), [eye], 0.80, seed, 0.0045, 0.0, 12, frame=True, tint=vec(0.006, 0.006, 0.0055))


def puddles(r):
    """Where the floor has sunk the water stays, and round the well it never dries."""
    k = r.k
    for j, it in enumerate(HOLLOWS):
        standing(k, *it, j + 2)
    for u, v, a, b, turn in POOLS:
        t = turn * pi / 180

        def at(m):
            x, z, _ = disc(m)
            far = np.hypot(x, z)
            p = np.stack([x * a * 1.45, 0 * x, z * b * 1.6], -1)
            p = p * (1 + 0.45 * lumps(p + (u, 0, v), 161, 0.22))[..., None]
            U, V = u + p[..., 0] * cos(t) + p[..., 2] * sin(t), v - p[..., 0] * sin(t) + p[..., 2] * cos(t)
            q = np.stack([U, 0 * U, V], -1)
            return U, V, far, q, soft((1 - far) * 2.2 + 0.35 * lumps(q, 162, 0.09) * (far < 0.95)) * (far < 0.99)

        U, V, far, q, full = at(11)
        pool_on(k, U, V, np.where(far < 0.99, full - 0.06, -0.05), int(u * 10) % 7)
    sheen(k)
    for a in ((3.72, 2.36, 0.16, 0.95, 0.60), (4.10, 2.02, 0.21, 0.80), (4.62, 1.52, 0.20, 0.55), (4.65, 3.28, 0.17, 1.30, 0.55)):
        cast(k, *a)
    # What runs in the channel, with corns and scum that lie still in it.
    us = np.linspace(0.96, 8.0, 50)
    half = 0.050 + 0.012 * np.sin(us * 7) + 0.008 * np.sin(us * 17)
    g = np.array([[(a, -0.024, DRAIN + s * h) for a, h in zip(us, half)] for s in (-1, -0.8, 0, 0.8, 1)])
    film(k, HOUSE, g, 0.0045 * np.array([0, 1, 0.7, 1, 0])[:, None] * np.clip(1 + 0.8 * np.sin(us * 4.3) * np.sin(us * 1.7), 0.15, 2), 4, 0.9, vec(1.0, 0.78, 0.50))
    glimmer(k, -0.022, lambda u, v: 1.0 < u < 7.9 and abs(v - DRAIN) < 0.035, 0.34, 0.014, 0.10, [(a, 3.9 + 0.9 * (j % 2) - 1.6 * (j % 3 == 0)) for j, a in enumerate(np.linspace(1.4, 8.2, 18))], 2)
    at = []
    for _ in range(36):
        u = k.r.uniform(1.0, 7.8)
        if sin(u * 2.3) + 0.5 * sin(u * 5.1) > 0.1:
            at.append((u, DRAIN + k.r.choice((-1, 1)) * abs(k.r.normal(0.040, 0.010)), k.r.uniform(0.004, 0.011)))
    bubbles(k, HOUSE, at, -0.0235, WORT, FOAM * 0.45)


def foot(r, way, loop=True, high=0.035, reach=0.07, colour=vec(0.085, 0.068, 0.050)):
    """What collects where a thing stands on the floor. `way` are places (u, v) round it, its outside to the left as one goes."""
    foot_(r.k, way, loop, high, reach, colour)


def foot_(k, way, loop=True, high=0.035, reach=0.07, colour=vec(0.085, 0.068, 0.050)):
    way = outward(way) if loop else way
    p = np.array(way + way[:1] if loop else way, float)
    pts, out = [], []
    for a, b in zip(p, p[1:]):
        n = max(1, round(np.linalg.norm(b - a) / 0.09))
        d = (b - a) / np.linalg.norm(b - a)
        for j in range(n + 1):
            pts.append(a + (b - a) * j / n)
            out.append((d[1], -d[0]))
    pts, out = np.array(pts), np.array(out)
    q = np.stack([pts[:, 0], 0 * pts[:, 0], pts[:, 1]], -1)
    h = high * np.clip(0.75 + 0.9 * lumps(q, 141, 0.12), 0.25, 1.7)
    w = reach * np.clip(0.8 + 1.0 * lumps(q + 5, 142, 0.14), 0.3, 1.8)
    rows = []
    for t, y in ((-0.012 / reach, 1.0), (0.18, 0.62), (0.55, 0.20), (1.0, 0.0)):
        o = pts + out * (w * t if t > 0 else t * reach)[:, None] if t > 0 else pts - out * 0.012
        rows.append(np.stack([o[:, 0], h * y + 0.0015 - 0.008 * (t == 1.0), o[:, 1]], -1))
    g = np.array(rows)
    c = colour * (0.85 + 0.5 * lumps(g, 143, 0.07))[..., None]
    c[-1] = blend(c[-1], vec(0.135, 0.118, 0.095), 0.6)
    c = blend(c, c * 0.45, np.clip(wet(g[..., 0], g[..., 2]), 0, 1))
    sheet(k, "stone", HOUSE, g, c, out=(0, 1, 0), uv=g[..., (0, 2)])


def about(u, v, r, n=16):
    return [(u + r * cos(t), v - r * sin(t)) for t in np.linspace(0, 2 * pi, n, endpoint=False)]


def ceiling(r):
    """Joists from front to back on a great timber that two posts bear, black from the copper's smoke and furred by its steam."""
    k, x_ = r.k, r.k.r
    u0, u1, v0, v1 = r.spec.box
    high, H = r.high, HOUSE
    dark = lambda p: blend(vec(0.105, 0.072, 0.046), vec(0.030, 0.022, 0.017), soot(np.asarray(p, float)) * 0.9)
    n = 14
    for j in range(n):
        v = v0 + 0.10 + (v1 - v0 - 0.20) * j / (n - 1) + x_.uniform(-0.05, 0.05) * (0 < j < n - 1)
        wide, deep, sag = x_.uniform(0.12, 0.17), x_.uniform(0.17, 0.21), x_.uniform(0.0, 0.03)
        us = np.linspace(u0 - 0.02, u1 + 0.02, 9)
        bow = x_.uniform(-0.03, 0.03) * np.sin(pi * (us - u0) / (u1 - u0))
        y = high - deep + sag * np.cos(pi * (us - 4.65) / 4.2) * -0.5
        tone = x_.uniform(0.8, 1.2)
        c, w = 0.018, wide / 2
        sec = ((-w, 0.0 + deep), (-w, c), (-w + c, 0), (w - c, 0), (w, c), (w, deep))
        g = np.array([[(u, yy + e, v + b + s) for s, e in sec] for u, yy, b in zip(us, y, bow)])
        sheet(k, "oak", H, g.transpose(1, 0, 2), (dark(g) * tone * (1 + 0.1 * lumps(g, 31, 0.3))[..., None]).transpose(1, 0, 2), out=(0, -1, 0),
              uv=np.stack(np.broadcast_arrays(np.cumsum([0, deep, c * 1.4, wide, c * 1.4, deep])[:, None], us[None]), -1))
    count = 30
    vs = np.linspace(v0, v1, 12)
    for j in range(count):
        a, b = (u0 + (u1 - u0) * (j + e) / count for e in (0.01, 0.99))
        tone = x_.uniform(0.6, 0.95)
        g = np.array([[(a, high, v), (b, high, v)] for v in vs])
        sheet(k, "oak", H, g, dark(g) * tone, out=(0, -1, 0), uv=np.stack([g[..., 0], g[..., 2]], -1))
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([H.at(*q) for q in ((u0 - 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v1 + 0.05), (u0 - 0.05, high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)
    # The great timber and its posts, with their struts.
    g0 = high - 0.185 - 0.30
    for a, b in ((v0 - 0.02, 3.30), (3.30, 7.80), (7.80, v1 + 0.02)):
        k.beam(H.at(4.65, g0 + 0.15, a), H.at(4.65, g0 + 0.15 + x_.uniform(-0.004, 0.004), b), 0.27, 0.30, C("oak", vec(0.062, 0.043, 0.029)), chip=0.03, cut=0.8, ends=False)
    for v in POSTS:
        post(r, 4.65, v, g0)


POSTS = (3.28, 7.82)


def post(r, u, v, top):
    k, x_ = r.k, r.k.r
    f = place(u, 0, v)
    k.block(HOUSE, (u - 0.20, u + 0.20), (-0.04, 0.16), (v - 0.20, v + 0.20), C("stone", vec(0.10, 0.088, 0.070)), 0.025)
    w, c = 0.115, 0.024
    ys = np.linspace(0.155, top + 0.01, 24)
    ring = [(-w + c, -w), (0, -w), (w - c, -w), (w, -w + c), (w, 0), (w, w - c), (w - c, w), (0, w), (-w + c, w), (-w, w - c), (-w, 0), (-w, -w + c), (-w + c, -w)]
    g = np.array([[(x * (1 + 0.03 * sin(y * 2 + v)) + 0.012 * sin(y * 1.1 + v), y, z * (1 + 0.03 * sin(y * 3))) for x, z in ring] for y in ys])
    hewn = lumps(g * (1.6, 0.55, 1.6) + v, 36, 0.17)
    hewn[:, -1] = hewn[:, 0]
    g[..., (0, 2)] *= (1 + 0.035 * hewn)[..., None]
    # Hands and wet aprons have rubbed it dark to the height of a shoulder.
    col = np.array([[vec(0.110, 0.080, 0.055) * (1 - 0.40 * soft((1.5 - p[1]) / 0.5) - 0.25 * soft((0.5 - p[1]) / 0.3)) * (1 + 0.15 * lump(p * (1, 0.2, 1), 33, 0.07)) for p in row] for row in g]) * (1 + 0.22 * hewn)[..., None]
    sheet(k, "bhwood", f, g, col, uv=np.stack(np.broadcast_arrays(np.linspace(0, 0.95, 13)[None], ys[:, None]), -1))
    k.solid(f, (-0.13, 0.13), (-0.13, 0.13), (0, top))
    for s in (-1, 1):
        k.knee(f.at(0, top - 0.80, s * 0.09), f.at(0, top + 0.05, s * 0.86), C("oak", vec(0.075, 0.052, 0.034)), 0.13, 0.17, 0.08)


# ------------------------------------------------------------------------------------------------- the furnace and the copper
def brick(k, f, x, y, z, colour, chip=0.006, arris=0):
    """One brick. Its end to the left (-1) or to the right (1) may be the corner of a wall, `arris`, where the next face begins. `z` is (behind, face). The picture is that of the lime, which is as smooth as burnt clay; each lies at a place of its own on it."""
    r, m = k.r, k.plaster
    ready(k, m)
    c = C("plaster", colour)
    e = chip * r.uniform(0.6, 1.9, 4)
    (x0, x1), (y0, y1), (zb, zf) = x, y, z
    o = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    l, q = (0 if arris < 0 else 1), (0 if arris > 0 else 1)
    i = [(x0 + e[0] * l, y0 + e[0]), (x1 - e[1] * q, y0 + e[1]), (x1 - e[2] * q, y1 - e[2]), (x0 + e[3] * l, y1 - e[3])]
    uv = lambda p: (p[0] * 1.3, -p[1] * 1.3)
    tip, t = r.uniform(-0.0025, 0.0025, 4) * (arris == 0), r.uniform(0.86, 1.14, 4)
    m.face([f.at(*p, zf + d) for p, d in zip(i, tip)], f.z, [uv(p) for p in i], None, [c * d for d in t])
    for a in range(4):
        b = (a + 1) % 4
        if a == {1: 1, -1: 3}.get(arris):
            continue
        out = vec((o[a][0] + o[b][0]) / 2 - (x0 + x1) / 2, (o[a][1] + o[b][1]) / 2 - (y0 + y1) / 2)
        out = f.way(*(out / max(np.abs(out).max(), 1e-9)), 0.8)
        m.face([f.at(*o[a], zb), f.at(*o[b], zb), f.at(*i[b], zf + tip[b]), f.at(*i[a], zf + tip[a])], out, [uv(o[a]), uv(o[b]), uv(i[b]), uv(i[a])], None, [c * 0.55, c * 0.55, c * t[b], c * t[a]])


def whole(lo, hi):
    """A wall with no hole in it."""
    return ()


def bricks(k, f, x, y, look, gap=whole, course=0.078, long=0.245, z=0.0, ends=(None, None)):
    """A wall of them in the plane z = 0 of the frame. `gap(lo, hi)` gives what is open between two heights, and `look(x, y)` what they give back. At its `ends` there may be other bricks, so long in the even courses and so long in the odd ones."""
    r = k.r
    n = max(1, round((y[1] - y[0]) / course))
    # What is between them: coarse lime that somebody has pressed in with a thumb, nearly out to their faces. Its corners lie in the joints.
    ready(k, k.plaster)
    step, seed = 2 if gap is whole and n > 3 else 1, r.uniform(0, 50)

    def lime(a, b):
        c, t = look(a, b), lump((a, b, seed), 212, 0.07)
        return (c * 0.20 + vec(0.135, 0.110, 0.080) * np.clip(c.mean() / 0.125, 0.08, 1.1) ** 1.2) * (1 + 0.55 * t) * _share("plaster")

    at = lambda a, b: f.at(a, b, z - 0.0030 + 0.0022 * lump((a, b, seed), 213, 0.05))
    for j in range(0, n, step):
        lo, hi = (y[0] + (y[1] - y[0]) * min(j + e, n) / n for e in (0, step))
        free = [(x[0], x[1])]
        for a, b in gap(lo, hi):
            free = [p for s, t in free for p in ((s, min(t, a)), (max(s, b), t)) if p[1] - p[0] > 0.02]
        for s, t in free:
            xs = [s, *(e for e in np.arange(x[0] + 0.27, x[1], 0.27) if s + 0.06 < e < t - 0.06), t]
            for a, b in zip(xs, xs[1:]):
                q = ((a, lo), (b, lo), (b, hi), (a, hi))
                k.plaster.face([at(*p) for p in q], f.z, [(1.3 * a_, -1.3 * b_) for a_, b_ in q], None, [lime(*p) for p in q])
    for j in range(n):
        lo, hi = (y[0] + (y[1] - y[0]) * (j + e) / n for e in (0, 1))
        free = [(x[0], x[1])]
        for a, b in gap(lo, hi):
            free = [p for s, t in free for p in ((s, min(t, a)), (max(s, b), t)) if p[1] - p[0] > 0.02]
        for s, t in free:
            s, t = s + (ends[0][j % 2] if ends[0] and s == x[0] else 0), t - (ends[1][j % 2] if ends[1] and t == x[1] else 0)
            e = s - r.uniform(0.02, 0.06) - (0.5 if j % 2 else 0.0) * long + (0.0 if s == x[0] else r.uniform(-0.02, 0.07))
            while e < t - 0.015:
                wide = long * r.uniform(0.93, 1.05) * (0.5 if r.random() < 0.14 else 1)
                a, b = max(e, s) + 0.004, min(e + wide, t) - 0.004
                e += wide
                if b - a > 0.03:
                    c = look((a + b) / 2, (lo + hi) / 2) * r.uniform(0.70, 1.28) * (1 + vec(0.08, 0, -0.06) * r.uniform(-1, 1))
                    brick(k, f, (a + r.uniform(-0.002, 0.003), b + r.uniform(-0.003, 0.002)), (lo + 0.004 + r.uniform(-0.002, 0.003), hi - 0.004 + r.uniform(-0.003, 0.002)), (z - 0.010, z + r.uniform(0.0, 0.007)), c, 0.006)


TOP = 1.02
MOUTH = (0.27, 0.16, 0.50)  # Half as wide as it is, its bed, and where its arch begins.


def furnace(r):
    k, x_ = r.k, r.k.r
    u0, v0 = 0.45, 0.45
    E, cut = 2.95, 1.90
    red = vec(0.188, 0.110, 0.078)
    # Four faces: to the east, the one across the corner with the mouth, and to the south.
    slant = (E - cut) * 2**0.5
    mouth = place(*(lambda m: (m, 0, m))((E + cut) / 2), 45)
    half, bed, spring = MOUTH

    def front(x, y):
        smoke = 1.35 * soft(1.35 - hypot(x / (0.42 + 0.16 * max(y - 0.7, 0)), (y - 1.02) / 0.52) + 0.40 * lump((x, y * 0.5, 1), 203, 0.11)) + 0.7 * soft(1 - hypot(x / 0.45, (y - 0.4) / 0.5))
        return blend(red * (1 + 0.2 * lump((x, y, 0), 41, 0.3)), vec(0.030, 0.022, 0.018), min(smoke, 1) * 0.94)

    def side(x, y):
        damp = soft((0.35 - y) / 0.35)
        white = 0.35 * soft(0.9 * lump((x, y * 0.5, 3), 42, 0.25) + 0.15)
        return blend(blend(red * (1 + 0.25 * lump((x, y, 7), 41, 0.3)), vec(0.34, 0.30, 0.25), white), vec(0.05, 0.040, 0.030), damp * 0.7)

    ring = half + 0.125

    def hole(lo, hi):
        y = max(lo, spring)
        s = ring if y <= spring else (ring * ring - (y - spring) ** 2) ** 0.5 if y - spring < ring else 0
        return ((-s, s),) if s > 0 else ()

    e = place(E, 0, v0 + 0.0, 90)  # X runs towards -V there, so that it is counted from the north.
    bricks(k, e, (-(cut - v0), 0), (0, TOP - 0.05), side, ends=((0.052, 0.118), None))
    s = place(u0, 0, E, 0)
    bricks(k, s, (0, cut - u0), (0, TOP - 0.05), side, ends=(None, (0.052, 0.118)))
    bricks(k, mouth, (-slant / 2, slant / 2), (0, TOP - 0.05), front, hole, ends=((0.118, 0.052),) * 2)
    # At its corners each course goes round, a long face on this side and a short one on that.
    n = max(1, round((TOP - 0.05) / 0.078))
    for (g, x_0, s0, look0), (h, x_1, s1, look1) in (((mouth, slant / 2, 1, front), (e, -(cut - v0), -1, side)), ((mouth, -slant / 2, -1, front), (s, cut - u0, 1, side))):
        for j in range(n):
            lo, hi = ((TOP - 0.05) * (j + q) / n for q in (0, 1))
            d, tone = x_.uniform(0.003, 0.008), x_.uniform(0.75, 1.25)
            for w_, x0_, s_, look_, long_ in ((g, x_0, s0, look0, (0.118, 0.052)[j % 2]), (h, x_1, s1, look1, (0.052, 0.118)[j % 2])):
                a0, a1 = x0_ + s_ * 0.41 * d, x0_ - s_ * (long_ - 0.004)
                brick(k, w_, tuple(sorted((a0, a1))), (lo + 0.004, hi - 0.004), (-0.010, d), look_(x0_, (lo + hi) / 2) * tone, 0.006, arris=s_)
    # The jambs and the arch, set on edge.
    for sgn in (-1, 1):
        n = 6
        for j in range(n):
            lo, hi = (spring * (j + q) / n for q in (0, 1))
            brick(k, mouth, tuple(sorted((sgn * half, sgn * ring))), (lo + 0.004, hi - 0.004), (-0.02, 0.010 + x_.uniform(0, 0.006)), front(half, 0.45) * x_.uniform(0.8, 1.4))
    n = 13
    for j in range(n):
        a0, a1 = (pi * (j + q) / n for q in (0.012, 0.988))
        wedge(k, mouth, half, ring, a0, a1, spring, 0.014 + x_.uniform(0, 0.006), front(0, 0.75) * x_.uniform(0.9, 1.9))
    t = np.linspace(0, pi, 27)
    sheet(k, "plaster", mouth, [np.stack([q * np.cos(t), spring + q * np.sin(t), 0 * t + 0.010 + 0.002 * lumps(np.stack([t, 0 * t, 0 * t + q], -1), 226, 0.08)], -1) for q in (half + 0.004, ring - 0.002)], vec(0.060, 0.048, 0.037) * (1 + 0.5 * lumps(np.stack([t, 0 * t, 0 * t], -1), 227, 0.2))[None, :, None] * np.ones((2, 1, 1)), out=(0, 0, 1))
    # Behind them and in the corners that are left it is daubed with clay.
    t = np.linspace(-0.10, pi + 0.10, 23)
    rows = []
    for q in (ring - 0.03, ring + 0.05, ring + 0.15):
        p = np.stack([np.clip(q * np.cos(t), -slant / 2 + 0.01, slant / 2 - 0.01), np.minimum(spring + q * np.sin(t), TOP - 0.06), 0 * t - 0.0035], -1)
        p[:, 2] += 0.003 * lumps(p, 49, 0.06)
        rows.append(p)
    rows = np.array(rows)
    daub = np.array([[front(p[0], p[1]) * 0.55 + vec(0.030, 0.022, 0.016) for p in row] for row in rows])
    sheet(k, "stone", mouth, rows, daub, out=(0, 0, 1), uv=rows[..., :2])
    # And the joints of the arch are shut behind.
    t = np.linspace(-0.02, pi + 0.02, 17)
    shut = np.array([np.stack([q * np.cos(t), spring + q * np.sin(t), 0 * t - 0.017], -1) for q in (half + 0.002, ring + 0.01)])
    sheet(k, "stone", mouth, shut, vec(0.030, 0.020, 0.015), out=(0, 0, 1), uv=shut[..., :2])
    within(r, mouth)
    # The top: tiles on edge round the kettle, with grease and lime over them.
    a = np.linspace(0, 2 * pi, 41)
    cu, cv = COPPER_AT

    def reach(t):
        """From the middle of the copper to the edge of the furnace."""
        d = vec(cos(t), sin(t))
        out = [9.0]
        for nrm, off in ((vec(1, 0), E - cu - 0.10), (vec(0, 1), E - cv - 0.10), (vec(-1, 0), cu - u0 + 0.02), (vec(0, -1), cv - v0 + 0.02), (vec(1, 1) / 2**0.5, (E + cut - cu - cv) / 2**0.5 - 0.10)):
            if d @ nrm > 1e-6:
                out.append(off / (d @ nrm))
        return min(out)

    a = np.unique(np.round(np.concatenate([a, [atan2(y - cv, x - cu) % (2 * pi) for x, y in ((E - 0.10, cut - 0.041), (cut - 0.041, E - 0.10), (E - 0.10, v0 - 0.02), (u0 - 0.02, E - 0.10), (u0 - 0.02, v0 - 0.02))]]), 5))
    far = np.array([reach(t) for t in a])
    f = place(cu, 0, cv)
    g, c = [], []
    for t, y, tone in ((0.0, TOP + 0.088, 0.75), (0.06, TOP + 0.085, 0.95), (0.15, TOP + 0.060, 1.0), (0.28, TOP + 0.028, 0.95), (0.45, TOP + 0.010, 1.0), (0.7, TOP + 0.007, 1.1), (0.94, TOP + 0.005, 1.0), (1.0, TOP - 0.012, 0.6)):
        rr = (COPPER_R - 0.038) * (1 - t) + far * t
        p = turned(rr, y, a)
        p[:, 1] += 0.0035 * lumps(p, 43, 0.15)
        g.append(p)
        daub_ = blend(vec(0.33, 0.275, 0.20) * tone, vec(0.155, 0.105, 0.070), soft(0.42 + 1.0 * lumps(p + 4, 44, 0.20)) * 0.75)
        c.append(blend(daub_, vec(0.050, 0.037, 0.030), soft(0.9 * lumps(p + 9, 50, 0.24) + 0.75 * (1 - t) ** 2 + 0.02) * 0.80) * (1 - 0.35 * (t == 0)))
    g, c = np.array(g), np.array(c)
    run = np.cumsum(np.concatenate([np.zeros((1, g.shape[1])), np.linalg.norm(np.diff(g, axis=0), axis=2)]), axis=0) + COPPER_R
    sheet(k, "plaster", f, g, c, out=(0, 1, 0), uv=np.stack([run * np.cos(a), run * np.sin(a)], -1))
    def on(i, j, up=0.0025):
        """A place on that daub: `i` counts its rows and `j` goes round it."""
        i, j = min(max(i, 0), len(g) - 1.001), j % (len(a) - 1)
        i0, j0, di, dj = int(i), int(j), i - int(i), j - int(j)
        mean = lambda a: (a[i0, j0] * (1 - dj) + a[i0, j0 + 1] * dj) * (1 - di) + (a[i0 + 1, j0] * (1 - dj) + a[i0 + 1, j0 + 1] * dj) * di
        return mean(c) if up is None else f.at(*(mean(g) + (0, up, 0)))

    # The heat has split it, from the collar outwards and from one crack to the next.
    for j_ in np.arange(0.5, len(a) - 1, 2.6):
        i, j, wide, last, bend = x_.uniform(0.9, 1.6), j_ + x_.uniform(-0.8, 0.8), x_.uniform(0.0008, 0.0024), None, 0.0
        end = x_.uniform(3.6, 6.4)
        while i < end:
            here = on(i, j)
            if last is not None:
                side_ = unit(np.cross(here - last, UP)) * wide * (1.25 - i / end) * x_.uniform(0.6, 1.3)
                k.tint(k.clay, vec(0.050, 0.036, 0.026), 0)
                k.clay.face([last - side_, last + side_, here + side_ * 0.9, here - side_ * 0.9], UP, [(0, 0)] * 4)
            last = here
            i += x_.uniform(0.14, 0.34)
            bend = 0.55 * bend + x_.normal(0, 0.13)
            j += bend
    # Wort that has boiled over: it ran down the collar, spread, and was burnt on, brown at its edges and black in its middle.
    I, J = np.meshgrid(np.linspace(0.1, 5.2, 13), np.linspace(0, len(a) - 1, 2 * len(a) - 1))
    at_ = np.array([[on(i, j % (len(a) - 1), 0.0018) for i, j in zip(*row)] for row in zip(I, J)])
    th = np.interp(J, np.arange(len(a)), np.unwrap(a))
    q_ = np.stack([np.cos(th), 0 * th, np.sin(th)], -1)
    far_ = 1.6 + 3.0 * np.clip(0.25 + 1.5 * lumps(q_ * 1.0, 176, 0.26), 0, 1.15)
    hold_ = (far_ - I) / 2.0 + 0.16 * lumps(np.stack([q_[..., 0] * I, 0 * I, q_[..., 2] * I], -1), 177, 0.35)
    burnt = blend(vec(0.120, 0.060, 0.024), vec(0.028, 0.017, 0.011), soft(hold_ / 0.55 + 0.5 * lumps(q_ * (1 + I[..., None] * 0.1), 178, 0.12)))
    under_ = np.array([[on(i, j % (len(a) - 1), None) for i, j in zip(*row)] for row in zip(I, J)])
    burnt = blend(under_ * vec(0.62, 0.50, 0.38), burnt, soft(hold_ / 0.42) * 0.92)  # Its edge has dried brown.
    o_ = HOUSE.o
    coat(k, "plaster", SimpleNamespace(o=o_, x=HOUSE.x, y=-HOUSE.z, z=UP), np.stack([(at_ - o_) @ HOUSE.x, -((at_ - o_) @ HOUSE.z), (at_ - o_) @ UP], -1), burnt, hold_, np.stack([I * 0.08, th * 0.5], -1), None, True)
    k.solids.append(([f_[[0, 2]] for f_ in (HOUSE.at(u0, 0, v0), HOUSE.at(E, 0, v0), HOUSE.at(E, 0, cut), HOUSE.at(cut, 0, E), HOUSE.at(u0, 0, E))], 5.0 * 0 + HOUSE.o[1], HOUSE.o[1] + 1.2))
    # A course of brick holds the daub at its edge.
    for g, x0, x1 in ((e, -(cut - v0), 0.02), (mouth, -slant / 2 - 0.02, slant / 2 + 0.02), (s, -0.02, cut - u0)):
        k.tint(k.stone, C("stone", vec(0.10, 0.075, 0.055)), 0)
        k.tint(k.stone, C("stone", vec(0.165, 0.130, 0.095)), 0)
        k.stone.face([g.at(x, TOP + 0.003, z) for x, z in ((x0, 0.012), (x1, 0.012), (x1, -0.16), (x0, -0.16))], UP, [(x, z) for x, z in ((x0, 0.0), (x1, 0.0), (x1, -0.16), (x0, -0.16))])
        k.stone.face([g.at(x, y, 0.010) for x, y in ((x0, TOP - 0.052), (x1, TOP - 0.052), (x1, TOP + 0.003), (x0, TOP + 0.003))], g.z, [(x, y) for x, y in ((x0, 0.0), (x1, 0.0), (x1, 0.13), (x0, 0.13))])
        q = x0
        while q < x1 - 0.05:
            wide = min(x_.uniform(0.098, 0.122) if x_.random() < 0.8 else x_.uniform(0.20, 0.25), x1 - q)
            if x1 - q - wide < 0.05:
                wide = x1 - q
            tone = blend(red * x_.uniform(0.75, 1.25), vec(0.045, 0.034, 0.028), 0.75 * (g is mouth) * np.exp(-((q + wide / 2) / 0.36) ** 2) + 0.15 * x_.random())
            if True:  # No hole: the fire is right under it.
                k.block(g, (q + 0.003, q + wide - 0.004), (TOP - 0.052, TOP + 0.010 + x_.uniform(-0.006, 0.007)), (-0.112 - x_.uniform(0, 0.012), 0.020 + x_.uniform(-0.006, 0.008)), C("plaster", tone), 0.007, m=k.plaster, skip="db")
            q += wide
    kettle(r, f)
    stack(r, red)


def wedge(k, f, r0, r1, a0, a1, y, z, colour):
    """A brick of an arch."""
    m, c = k.stone, C("stone", colour)
    ready(k, m)
    at = lambda r, a, d=0.0: f.at(r * cos(a), y + r * sin(a), d)
    e = 0.006
    q = [(r0 + e, a0 + e / r0), (r1 - e, a0 + e / r1), (r1 - e, a1 - e / r1), (r0 + e, a1 - e / r0)]
    o = [(r0, a0), (r1, a0), (r1, a1), (r0, a1)]
    uv = [(0, 0), (r1 - r0, 0), (r1 - r0, 0.07), (0, 0.07)]
    m.face([at(*p, z) for p in q], f.z, uv, None, [c] * 4)
    mid = (a0 + a1) / 2
    for i in range(4):
        j = (i + 1) % 4
        way = (-f.way(-sin(mid), cos(mid), 0), f.way(cos(mid), sin(mid), 0), f.way(-sin(mid), cos(mid), 0), -f.way(cos(mid), sin(mid), 0))[i]
        m.face([at(*o[i], -0.02), at(*o[j], -0.02), at(*q[j], z), at(*q[i], z)], way + 0.7 * f.z, [uv[i], uv[j], uv[j], uv[i]], None, [c * 0.5, c * 0.5, c, c])


def within(r, f):
    """The fire under the copper, and the door of its mouth."""
    k, x_ = r.k, r.k.r
    half, bed, spring = MOUTH
    a = np.linspace(0, pi, 11)
    arch = [(half, 0.0), (half, bed), *[(half * cos(t), spring + half * sin(t)) for t in a], (-half, bed), (-half, 0.0)]
    zs = (-0.015, -0.14, -0.32, -0.55, -0.80)
    g = np.array([[(x * (1 + 0.10 * (z < -0.2)), y, z) for x, y in arch] for z in zs])
    sheet(k, "stone", f, g, np.array([(0.030, 0.019, 0.014), (0.034, 0.019, 0.013), (0.032, 0.017, 0.012), (0.026, 0.015, 0.010), (0.016, 0.010, 0.008)]), out=None, inside=True, uv=np.stack(np.broadcast_arrays(np.linspace(0, 1.6, len(arch))[None], np.array(zs)[:, None]), -1))
    for s_, x in ((1, (0.0, 0.62)), (-1, (-0.62, 0.0))):
        bricks(k, f.on(-s_ * (half - 0.004), 0, 0, turn=90 * s_), x, (0.03, spring + 0.02), lambda x, y: blend(vec(0.046, 0.026, 0.019), vec(0.012, 0.010, 0.009), soft(0.45 + 1.4 * lump((x, y, s_), 183, 0.10))))
    back = [f.at(x * 1.1, y, zs[-1] + 0.005) for x, y in arch]
    bricks(k, f.on(0, 0, zs[-1] + 0.012), (-half * 1.1, half * 1.1), (0.03, spring + half * 0.97), lambda x, y: blend(vec(0.050, 0.026, 0.018), vec(0.011, 0.009, 0.008), soft(0.45 + 1.4 * lump((x, y * 0.6, 5), 183, 0.10) + 0.4 * soft((y - bed - 0.15) / 0.2))), lambda lo, hi: ((-9, -(half * 1.1) * max(1 - (max(hi - spring, 0) / half) ** 2, 0) ** 0.5), ((half * 1.1) * max(1 - (max(hi - spring, 0) / half) ** 2, 0) ** 0.5, 9)))
    ready(k, k.stone)
    k.stone.face(back, f.z, [(x, y) for x, y in arch], None, [vec(0.03, 0.018, 0.012) * _share("stone")] * len(back))
    # Ash under the bars, the bars, and the fire on them.
    p = np.array([[(x, 0.042 + 0.085 * soft((-z + 0.03) / 0.20) * soft(1.25 - abs(x + 0.03) / half) + 0.022 * lump((x, z, 0), 45, 0.06), z) for x in np.linspace(-half, half, 14)] for z in np.linspace(0.03, -0.5, 10)])
    cinder = blend(vec(0.052, 0.049, 0.047), vec(0.011, 0.010, 0.0095), soft(0.50 + 1.4 * lumps(p, 47, 0.045)))
    sheet(k, "stone", f, p, cinder, out=(0, 1, 0), uv=p[..., (0, 2)] * 2)
    for j in range(8):
        x = -half + 0.040 + (2 * half - 0.08) * j / 7
        rod(k, f.at(x, bed, 0.005 + x_.uniform(-0.012, 0.008)), f.at(x + x_.uniform(-0.008, 0.008), bed - 0.005 - x_.uniform(0, 0.012), -0.60), 0.0125, vec(0.050, 0.030, 0.020), 6, m=k.forged)
    iron(k, f.at(-half, bed - 0.022, -0.05), f.at(half, bed - 0.022, -0.05), 0.030, 0.022, RUST * 0.8, chip=0)
    coals(k, f, bed + 0.018)
    hot = np.array([[(x, y, zs[-1] + 0.02) for x in np.linspace(-half, half, 7)] for y in np.linspace(bed, spring + half * 0.95, 7)])
    film(k, f, hot, np.exp(-((hot[..., 0] / (half * 0.9)) ** 2)) * np.clip(1 - (hot[..., 1] - bed) / (spring + half - bed), 0, 1) ** 0.8, 191, 0.6, vec(0.26, 0.062, 0.010))
    ash = np.array([[(x, bed + 0.010 + 0.030 * soft(1 - abs(x) / half) * soft((-z - 0.12) / 0.10) + 0.012 * lump((x, z, 3), 152, 0.05), z) for x in np.linspace(-half, half, 11)] for z in np.linspace(-0.13, -0.74, 11)])
    sheet(k, "clay", f, ash, blend(vec(0.105, 0.085, 0.072), vec(0.022, 0.016, 0.014), soft(0.55 + 1.1 * lumps(ash, 153, 0.05))), out=(0, 1, 0))
    for x0, z0, x1, z1, y, rr in ((-0.15, -0.03, -0.02, -0.62, 0.045, 0.044), (0.13, -0.05, 0.06, -0.66, 0.045, 0.040), (0.02, -0.10, 0.00, -0.60, 0.050, 0.034)):
        ember(k, f.at(x0, bed + y + 0.02, z0), f.at(x1, bed + y + 0.05, z1), rr * 1.20)
    k.fires.append((f.at(0, bed + 0.09, -0.33), 0.21, 0.46))
    k.blaze(*k.fires[-1])
    k.light(f.at(0, bed + 0.24, -0.10), 0.17, FIRE, True)
    # And the vault round it glows.
    m = k.batches["flame"]
    first = len(m.p)
    for z, t in ((-0.060, 0.12), (-0.12, 0.34), (-0.24, 0.75), (-0.42, 1.0), (-0.62, 0.75), (-0.79, 0.45)):
        for x, y in arch:
            m.p.append(f.at(x * (1 + 0.10 * (z < -0.2)) * 0.985 if y > spring else x * 0.945, max(y * 0.985, 0.02), z))
            m.n.append(f.z)
            m.uv.append(np.zeros(2))
            m.c.append(vec(0.120, 0.030, 0.005) * t * (0.30 if y < bed else 0.45 if y < spring else 1.0) * (0.75 + 0.5 * lump((x, y, z), 158, 0.10)))
    for i in range(5):
        for j in range(len(arch) - 1):
            q = first + i * len(arch) + j
            m.i += [(q, q + 1, q + len(arch) + 1), (q, q + len(arch) + 1, q + len(arch))]
    m.w += [0] * (len(m.p) - len(m.w))
    # A door of iron that stands open, on two hooks, and a slab before the mouth with what has fallen out.
    d = f.on(-half - 0.03, 0.0, 0.03, turn=-112)
    wide, lo, hi = 2 * half + 0.04, bed - 0.02, spring + half + 0.03
    # Two plates, one over the edge of the other, as thick as a finger is at its tip, that the fire has bent a little.
    bow = lambda x, y: 0.012 * sin(y * 5 + 1) * x / wide + 0.0035 * lump((x, y, 0), 159, 0.16)
    for (x0, x1), lift, t in (((0.01, 0.33), 0.0, 1.0), ((0.29, wide), 0.006, 1.15)):
        X, Y = np.meshgrid(np.linspace(x0, x1, 7), np.linspace(lo, hi, 13))
        bend_ = np.vectorize(bow)(X, Y) + lift
        p = np.stack([X, Y, 0 * X], -1)
        # Black scale from the forge, and rust where the wet gets at it: along the edges, under the straps and at the foot.
        brink = np.minimum.reduce([X - x0, x1 - X, Y - lo, hi - Y])
        under_ = sum(soft(1 - np.abs(Y - q_ + 0.055) / 0.07) for q_ in (lo + 0.10, hi - 0.12))
        rust = soft(0.95 * soft(1 - brink / 0.045) + 0.50 * under_ + 0.35 * soft((lo + 0.12 - Y) / 0.12) + 0.55 * lumps(p + 7, 160, 0.07) - 0.28)
        tone = blend(vec(0.043, 0.038, 0.036) * (1 + 0.30 * lumps(p, 161, 0.05))[..., None], vec(0.125, 0.060, 0.030), rust * 0.62) * t * (1 - 0.45 * soft((Y - hi + 0.22) / 0.22))[..., None]
        half_ = 0.0045
        for e in (-1, 1):
            sheet(k, "forged", d, np.stack([X, Y, bend_ + e * half_], -1), tone, out=(0, 0, e), uv=np.stack([X + x0, Y], -1))
        for line, way in ((np.s_[0], (0, -1, 0)), (np.s_[-1], (0, 1, 0)), (np.s_[:, 0], (-1, 0, 0)), (np.s_[:, -1], (1, 0, 0))):
            sheet(k, "forged", d, [np.stack([X[line], Y[line], bend_[line] + e * half_], -1) for e in (-1, 1)], np.stack([tone[line] * 1.5] * 2), out=way)
    for y in (lo + 0.10, hi - 0.12):
        for z in (-0.0095, 0.0155):
            for a, b in ((-0.035, wide * 0.30), (wide * 0.30, wide * 0.62), (wide * 0.62, wide * 0.93)):
                iron(k, d.at(a, y, z + (bow(max(a, 0), y))), d.at(b, y, z + bow(b, y)), 0.040 - 0.010 * max(a, 0) / wide, 0.007, vec(0.052, 0.038, 0.030), up=d.z, chip=0)
        for q in (0.05, 0.15, 0.27, 0.40, 0.50):
            drop(k, d.on(q, y, 0.019 + bow(q, y)), 0.010, RUST * 1.3)
            drop(k, d.on(q, y, -0.013 + bow(q, y), turn=180), 0.010, RUST * 1.3)
        # The eye of the strap sits on a pin in the brick.
        rod(k, d.at(-0.042, y - 0.032, 0.003), d.at(-0.042, y + 0.032, 0.003), 0.014, RUST * 1.1, 8)
        rod(k, d.at(-0.042, y - 0.060, 0.003), d.at(-0.042, y + 0.045, 0.003), 0.007, STEEL, 6)
        iron(k, d.at(-0.042, y - 0.050, 0.003), f.at(-half - 0.06, y - 0.050, -0.01), 0.016, 0.014, RUST, chip=0)
    bent(k, [d.at(wide - 0.08, 0.42, -0.005), d.at(wide - 0.08, 0.43, -0.05), d.at(wide - 0.08, 0.53, -0.05), d.at(wide - 0.08, 0.54, -0.005)], 0.007, STEEL)
    # The slab before it, with ash that has been raked out and trodden about.
    X, Z = np.meshgrid(np.linspace(-0.52, 0.50, 22), np.linspace(0.0, 0.52, 12))
    p = np.stack([X, 0 * X, Z], -1)
    heap = np.clip(1.30 - np.hypot(X / 0.30, (Z - 0.00) / 0.25) + 0.9 * lumps(p, 46, 0.10) + 0.5 * lumps(p, 184, 0.045), 0, 1)
    edge = (Z > 0.51) | (np.abs(X + 0.01) > 0.505)
    Y = 0.040 + 0.004 * lumps(p, 185, 0.14) + 0.026 * heap ** 1.3 * (1 + 0.5 * lumps(p, 186, 0.05)) - 0.010 * edge
    tone = blend(vec(0.128, 0.117, 0.102) * (1 + 0.45 * lumps(p, 187, 0.12))[..., None], vec(0.030, 0.024, 0.020), soft(0.8 - Z / 0.35 + 0.8 * lumps(p, 188, 0.16)) * 0.55)
    tone = blend(tone, blend(vec(0.150, 0.138, 0.128), vec(0.030, 0.025, 0.023), soft(0.30 + 1.3 * lumps(p, 48, 0.05))), soft(heap * 1.5 - 0.05 + 0.20 * lumps(p + 3, 189, 0.07)) * 0.88)
    sheet(k, "stone", f, np.stack([X, Y, Z], -1), tone, out=(0, 1, 0), uv=np.stack([X, Z], -1))
    lip = [(-0.52, 0.0), (-0.52, 0.52), (0.50, 0.52), (0.50, 0.0)]
    for (xa, za), (xb, zb), way in zip(lip, lip[1:], ((-1, 0, 0), (0, 0, 1), (1, 0, 0))):
        t = np.linspace(0, 1, 12)
        edge = np.stack([xa + (xb - xa) * t, 0 * t, za + (zb - za) * t], -1)
        chip = (0.006 + 0.012 * np.clip(lumps(edge, 192, 0.10) + 0.2, 0, 1))[:, None] * np.array(way, float)
        rows = [edge + (0, 0.030, 0) + 0.004 * lumps(edge, 185, 0.14)[:, None] * UP, edge + chip * 0.8 + (0, 0.020, 0), edge + chip + (0, 0.004, 0), edge + chip - (0, 0.03, 0)]
        sheet(k, "stone", f, rows, np.array([vec(0.120, 0.095, 0.074) * 1.1, vec(0.105, 0.085, 0.066), vec(0.060, 0.048, 0.037), vec(0.03, 0.024, 0.018)]), out=way)
    X, Z = np.meshgrid(np.linspace(-0.85, 0.85, 15), np.linspace(0.02, 1.25, 12))
    near_ = np.exp(-((X / (0.30 + 0.28 * Z)) ** 2)) * np.exp(-Z / 0.42)
    edge = (np.abs(X) > 0.84) | (Z > 1.24)
    y_ = np.where((Z < 0.56) & (np.abs(X) < 0.56), 0.078, 0.0045)  # Over the ash that lies there.
    first = len(m_.p) if (m_ := k.batches["flame"]) else 0
    for x, y, z, t in zip(X.ravel(), y_.ravel(), Z.ravel(), (near_ * ~edge).ravel()):
        m_.p.append(f.at(x, y, z))
        m_.n.append(f.y)
        m_.uv.append(np.zeros(2))
        m_.c.append(vec(0.330, 0.108, 0.021) * float(t) * (0.8 + 0.4 * lump((x, 0, z), 190, 0.12)))
    for i in range(X.shape[0] - 1):
        for j in range(X.shape[1] - 1):
            q = first + i * X.shape[1] + j
            m_.i += [(q, q + 1, q + X.shape[1] + 1), (q, q + X.shape[1] + 1, q + X.shape[1])]
    m_.w += [0] * (len(m_.p) - len(m_.w))
    for _ in range(26):
        x, z = x_.normal(0, 0.17), abs(x_.normal(0.05, 0.16))
        k.tint(k.clay, COAL * x_.uniform(0.8, 2.5), 0.1)
        s = 0.004 + 0.012 * x_.random() ** 2
        k.lathe(k.clay, f.on(x, 0.020, z, turn=x_.uniform(0, 90), pitch=x_.uniform(-35, 35), roll=x_.uniform(-35, 35)), [(s, 0), (s * 0.8, s * 0.5), (0, s * 0.8)], 5)


def ember(k, a, b, r):
    """A log that has burned for a while: black and cracked in squares, ash on its back, and the fire in its cracks and under it."""
    m, n, x_ = k.glow, 10, k.r
    m.brush, m.shift = vec(1, 1, 1), vec(0, 0)
    d, seed = unit(b - a), x_.uniform(0, 50)
    o = unit(np.cross(d, UP))
    w, ts = np.linspace(0, 2 * pi, n + 1), np.array([0, 0.05, 0.15, 0.26, 0.38, 0.5, 0.64, 0.8, 1.0])
    p = np.array([a + (b - a) * t + (o * np.sin(w)[:, None] + UP * np.cos(w)[:, None]) * r * (0.86 if t == 0 else 1.0) for t in ts])
    q = p * (1, 1, 1) + seed
    p += (p - (a + (b - a) * ts[:, None])[:, None]) * (0.16 * lumps(q, 71, 0.045))[..., None]
    low = -np.cos(w)[None]
    hot = np.clip(0.80 * soft(1.3 * low - 0.35 + 0.6 * lumps(q, 72, 0.05)), 0, 1)[..., None]
    grey = soft(1.1 * lumps(q, 74, 0.05) - 0.45 * low - 0.15)[..., None]
    c = blend(vec(0.012, 0.0085, 0.0075), vec(0.085, 0.074, 0.068), grey[..., 0] * 0.8) * (1 - hot) + vec(0.80, 0.185, 0.026) * hot**1.4
    p[:, -1], c[:, -1] = p[:, 0], c[:, 0]
    for i in range(len(ts) - 1):
        for j in range(n):
            e = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
            m.face([p[x] for x in e], sum(p[x] for x in e) / 4 - (a + (b - a) * (ts[i] + ts[i + 1]) / 2), [(0, 0)] * 4, None, [c[x] for x in e])
    for j in range(n):  # The end that looks out of the fire: a rim of ash about a heart that glows.
        m.face([p[0, j], p[0, j + 1], a + d * 0.012], -d, [(0, 0)] * 3, None, [blend(c[0, j] * 0.15, vec(0.045, 0.038, 0.034), 0.5), blend(c[0, j + 1] * 0.15, vec(0.045, 0.038, 0.034), 0.5), vec(0.008, 0.004, 0.003)])
    # Where it has burned through to the heart it glows in its cracks, along it and across it.
    at = lambda t, e: a + (b - a) * t + (o * sin(e) + UP * cos(e)) * r * 1.10
    for j in range(24):
        t, e = x_.uniform(0.02, 0.60) ** 1.3, x_.uniform(-1.9, 1.9)
        across, last, heat = j % 3 == 0, None, x_.uniform(0.35, 1.15)
        for i in range(4):
            here = at(min(t, 0.97), e)
            if last is not None:
                out = unit(here - a - d * ((here - a) @ d))
                wide = unit(np.cross(here - last, out)) * x_.uniform(0.0010, 0.0030)
                m.face([last - wide, last + wide, here + wide, here - wide], out, [(0, 0)] * 4, None, [vec(0.95, 0.20, 0.025) * heat * x_.uniform(0.5, 1.0)] * 4)
            last = here
            t, e = (t + x_.uniform(-0.012, 0.012), e + x_.uniform(0.12, 0.30)) if across else (t + x_.uniform(0.02, 0.06), e + x_.normal(0, 0.13))


def coals(k, f, y):
    """A bed of coals as they lie when the flames are half gone: each red or orange where the air comes to it, and grey with ash on its head."""
    m, r = k.glow, k.r
    half = MOUTH[0]
    m.brush, m.shift = vec(1, 1, 1), vec(0, 0)
    for j in range(150):
        x, z = half * 0.93 * r.uniform(-1, 1), r.uniform(-0.70, -0.09)
        s = r.uniform(0.011, 0.036) * (0.7 if z > -0.16 else 1)
        o = vec(x, y + 0.045 * (1 - (x / half) ** 2) * soft((-z - 0.06) / 0.2) * r.random(), z)
        turn, hot = r.uniform(0, 2 * pi), np.exp(-((x / (half * 0.75)) ** 2)) * (r.uniform(0.02, 0.25) if r.random() < 0.42 else r.uniform(0.4, 1.25))
        ring = [o + s * r.uniform(0.75, 1.25) * vec(cos(turn + 2 * pi * i / 5), r.uniform(-0.25, 0.25), sin(turn + 2 * pi * i / 5)) for i in range(5)]
        tip, foot = o + s * vec(r.uniform(-0.3, 0.3), r.uniform(0.55, 0.9), r.uniform(-0.3, 0.3)), o - vec(0, s * 0.8, 0)
        ash = blend(vec(0.030, 0.022, 0.020), vec(0.145, 0.125, 0.115), r.random())
        glow = [vec(0.62, 0.120, 0.017) * hot * r.uniform(0.15, 1.5) + vec(0.012, 0.008, 0.007) for _ in ring]
        low = vec(1.05, 0.34, 0.060) * hot
        for i in range(5):
            a, b = ring[i], ring[(i + 1) % 5]
            for three, cs in (((a, b, tip), (glow[i], glow[(i + 1) % 5], ash)), ((b, a, foot), (glow[(i + 1) % 5], glow[i], low))):
                way = np.cross(three[1] - three[0], three[2] - three[0])
                way = way if way @ (sum(three) / 3 - o) > 0 else -way
                m.face([f.at(*p) for p in three], f.way(*way), [(0, 0)] * 3, None, list(cs))


FIRE = 11_000_000


def kettle(r, f):
    """The copper: its collar over the brick, its rolled lip, and the wort that boils in it with the herbs."""
    k, x_ = r.k, r.k.r
    R, n = COPPER_R, 40
    a = np.linspace(0, 2 * pi, n + 1)
    rows = [(R - 0.045, TOP - 0.01), (R - 0.035, TOP + 0.03), (R - 0.020, TOP + 0.10), (R + 0.008, TOP + 0.150), (R + 0.026, TOP + 0.165), (R + 0.030, TOP + 0.182), (R + 0.016, TOP + 0.194), (R - 0.004, TOP + 0.188), (R - 0.022, TOP + 0.16)]
    g, c = [], []
    for j, (q, y) in enumerate(rows):
        dent = 1 + 0.006 * np.sin(3 * a + 1) + 0.004 * np.sin(7 * a)
        p = turned(q * dent, y + 0.004 * np.sin(2 * a + 1), a)
        g.append(p)
        rub = soft(0.45 + 0.55 * lumps(p, 51, 0.30) + 0.25 * lumps(p, 65, 0.09)) * (0.95 if 4 <= j <= 9 else 0.45)
        col = blend(DULL * 0.75, COPPER * 0.62, rub) * (1, 1, 1, 0.9, 0.55, 0.75, 1.75, 0.95, 0.55)[j]
        col = blend(col, GREENED, soft(0.9 * lumps(p + 5, 52, 0.28) - 0.12) * (0.8 if j in (0, 1, 2) else 0.0))
        # Smoke, grease, and wort that has burnt on: it is bright only where they lean on it.
        col = blend(col, vec(0.040, 0.027, 0.020), soft(0.25 + 0.9 * lumps(p + 3, 66, 0.22) + 0.25 * (j < 3)) * (0.70 if j < 5 else 0.40))
        if j == 0 or j >= 12:
            col = col * 0.45
        if j in (10, 11):  # Scale and scum, where it has boiled up and sunk again for years.
            col = blend(col, (vec(0.30, 0.24, 0.165), vec(0.17, 0.105, 0.055))[j - 10], soft(0.55 + 0.9 * lumps(p + 9, 53, 0.1)) * 0.75)
        col = col * (0.62 + 0.55 * polish(n, 0.75, 1) + 0.35 * np.exp(-(((a - 1.55) / 0.10) ** 2))[:, None])
        g[-1][-1], col[-1] = g[-1][0], col[0]
        c.append(col)
    sheet(k, "copper", f, g, np.array(c), loop=True, out=None)
    # Its inside, in pieces so large that none is left out: bright where the ladle goes, and brown with scale at the wort.
    rub_ = (1 + 0.16 * np.sin(2 * a + 1) + 0.12 * np.sin(5 * a) + 0.10 * lumps(turned(1, 0, a), 57, 0.3))[:, None]
    dent = 1 + 0.006 * np.sin(3 * a + 1) + 0.004 * np.sin(7 * a)
    sheet(k, "clay", f, np.array([g[-1] + (0, 0.004, 0), turned((R - 0.060) * dent, TOP - 0.046, a)]), np.array([blend(DULL, COPPER, 0.40) * 0.80 * rub_, vec(0.070, 0.038, 0.020) * rub_]), loop=True, inside=True)
    glint = np.array([(0.0, 0.30, 1.0, 0.25, 0.0)[j_] * np.clip(np.sin(a * 2 + 0.4) ** 10 * 1.0 + 0.8 * np.clip(np.sin(a * 3 + 1.7), 0, 1) ** 24 + 0.35 * np.exp(-((a - 0.9) / 0.20) ** 2) + 0.10 + 0.10 * lumps(turned(1, j_, a), 57, 0.2), 0, 1.3) for j_ in range(5)])
    film(k, f, [g[j_] * (1.002, 1, 1.002) + (0, 0.0015, 0) for j_ in range(4, 9)], 0.42 * glint, 5, 0.3, vec(1.0, 0.68, 0.42))
    for j in range(26):
        t = 2 * pi * (j + 0.5) / 26
        drop(k, f.on((R - 0.035) * cos(t), TOP + 0.115, (R - 0.035) * sin(t), turn=-90 - t * 180 / pi), 0.010, COPPER * 0.7, 0.5)
    # It boils: brown wort that comes up in the middle and goes down at the sides, with its scum in strings between.
    wells = [(0.16, 0.13, 0.20), (-0.24, 0.10, 0.17), (0.00, -0.25, 0.20), (0.36, -0.16, 0.13), (-0.10, 0.38, 0.15), (-0.40, -0.18, 0.13), (0.33, 0.34, 0.12)]
    m_, level = 30, TOP - 0.035
    x, z, _ = disc(m_)
    g = np.stack([x * (R - 0.050), 0 * x, z * (R - 0.050)], -1)
    swell = lambda x, z: sum(np.exp(-((np.hypot(x - p, z - q) / w) ** 2) * 1.6) for p, q, w in wells)
    far = lambda x, z: np.hypot(x, z) / R

    def high(x, z):
        p = np.stack([x, 0 * x, z], -1)
        return 0.024 * np.clip(swell(x, z), 0, 1.25) + (0.0055 * lumps(p, 56, 0.10) + 0.0024 * lumps(p, 58, 0.045)) * (1 - 0.7 * soft((far(x, z) - 0.6) / 0.35))

    g[..., 1] = level + high(g[..., 0], g[..., 2])
    e = 0.012
    slope = np.stack([-(high(g[..., 0] + e, g[..., 2]) - high(g[..., 0] - e, g[..., 2])) / (2 * e), 0 * x, -(high(g[..., 0], g[..., 2] + e) - high(g[..., 0], g[..., 2] - e)) / (2 * e)], -1)
    up = swell(g[..., 0], g[..., 2])
    # Where it wells up it is full of small bubbles and as pale as milk in tea, and where two of them meet it goes down, dark.
    def froth_at(q, up):
        pale = soft(0.30 + 0.62 * up + 0.50 * lumps(q, 64, 0.075) + 0.30 * lumps(q, 59, 0.030) - 0.10)
        lane = soft(1 - np.abs(lumps(q, 62, 0.14) + 0.5 * lumps(q, 63, 0.05)) / 0.13) * soft(1.0 - up)
        return blend(blend(vec(0.060, 0.026, 0.009), vec(0.300, 0.190, 0.096), pale * 0.95), vec(0.040, 0.017, 0.006), lane * 0.55)

    sheet(k, "bhbarm", f, g, froth_at(g, up) * 1.15, out=(0, 1, 0), uv=np.stack([g[..., 0], g[..., 2]], -1) * 2.2)
    # The foam is driven off to the side where it does not boil, and breaks up into strings and islands on the way.
    m_ = 33
    x, z, _ = disc(m_)
    x, z = x * (R - 0.049), z * (R - 0.049)
    p = np.stack([x, 0 * x, z], -1)
    side_ = (-0.62 * x + 0.78 * z) / R
    hold = 0.42 + 0.80 * side_ - 0.95 * np.clip(swell(x, z), 0, 1) + 0.55 * soft((far(x, z) - 0.80) / 0.16) + 0.55 * lumps(p, 54, 0.15) + 0.24 * lumps(p, 60, 0.05) - 0.44
    thick = 0.0012 + 0.013 * soft((hold - 0.08) / 0.8) + 0.0045 * lumps(p, 61, 0.05) * soft(hold / 0.3)
    tone = blend(vec(0.385, 0.285, 0.165), vec(0.235, 0.145, 0.068), 0.30 + 0.9 * lumps(p, 55, 0.11) + 0.75 * soft(1 - hold / 0.40))
    tone = blend(froth_at(p, swell(x, z)) * 1.15, tone, soft(hold / 0.48))  # Its edge is the froth of the wort, and no edge.
    coat(k, "bhbarm", SimpleNamespace(o=f.at(0, level, 0), x=f.x, y=-f.z, z=f.y), np.stack([x, -z, high(x, z) + thick], -1), tone, hold, np.stack([x, z], -1) * 2.2)
    rise = lambda x, z: level + float(high(np.array([x]), np.array([z]))[0])
    at = []
    for p, q, w in wells:
        for _ in range(11):
            t, e = x_.uniform(0, 2 * pi), w * x_.normal(0.52, 0.34)
            x, z = p + e * cos(t), q + e * sin(t)
            if hypot(x, z) < R - 0.08:
                at.append((x, z, x_.uniform(0.004, 0.010) + 0.020 * x_.random() ** 3))
    for x, z, e in at:
        bubbles(k, f, [(x, z, e)], rise(x, z), WORT * 0.9, vec(0.165, 0.105, 0.052), 0.92)
    for _ in range(46):
        t, q = x_.uniform(0, 2 * pi), (R - 0.12) * x_.random() ** 0.5
        herb(k, f.at(q * cos(t), rise(q * cos(t), q * sin(t)) + 0.012, q * sin(t)), x_.uniform(0, 2 * pi), x_.uniform(0.012, 0.026), fall=0.1)
    # What is wet and moves gives back the lanterns in a hundred broken pieces.
    for _ in range(54):
        t, q = x_.uniform(0, 2 * pi), (R - 0.08) * x_.random() ** 0.5
        x, z = q * cos(t), q * sin(t)
        if 0.25 < float(swell(x, z)) < 0.95:
            at_ = f.at(x, 0, z) - HOUSE.o
            streak(k, at_ @ HOUSE.x, rise(x, z) + 0.002, at_ @ HOUSE.z, x_.uniform(0.008, 0.022), x_.uniform(0.002, 0.004), x_.uniform(0.10, 0.35))
    # Half a lid of boards lies over the back of it.
    w = f.on(0, TOP + 0.200, 0, turn=225)
    e = np.linspace(0.04, R + 0.05, 5)
    for z0, z1 in zip(e, e[1:]):
        half = max((max((R + 0.055) ** 2 - ((z0 + z1) / 2) ** 2, 0)) ** 0.5, 0.15)
        k.beam(w.at(-half + x_.uniform(0, 0.02), 0.012, (z0 + z1) / 2), w.at(half - x_.uniform(0, 0.02), 0.012 + x_.uniform(-0.002, 0.004), (z0 + z1) / 2), z1 - z0 - 0.006, 0.028, C("oak", vec(0.115, 0.080, 0.052) * x_.uniform(0.75, 1.25)), chip=0.006, cut=0.5)
    for x in (-0.34, 0.34):
        beam(k, w.at(x, 0.042, 0.03), w.at(x, 0.042, R * 0.86), 0.07, 0.032, DRY * 0.8)
    bent(k, [w.at(-0.10, 0.03, 0.14), w.at(-0.09, 0.085, 0.14), w.at(0.09, 0.085, 0.14), w.at(0.10, 0.03, 0.14)], 0.009, RUST)


def herb(k, p, turn, size, colour=None, fall=0.25):
    """A leaf: two halves with a fold between them."""
    d, s = vec(cos(turn), 0, sin(turn)), vec(-sin(turn), 0, cos(turn))
    c = vec(0.050, 0.060, 0.022) * k.r.uniform(0.6, 1.5) if colour is None else colour * k.r.uniform(0.7, 1.35)
    k.clay.brush = c
    tip = p + d * size - UP * size * fall
    for e, t in ((-1, 1.0), (1, 0.72)):
        k.clay.face([p, p + d * size * 0.45 + s * e * size * 0.24 + UP * size * 0.10, tip], UP, [(0, 0)] * 3, None, [vec(1, 1, 1) * t] * 3)


def stack(r, red):
    """The flue goes up in the corner. Long ago it was limed."""
    k = r.k

    def look(x, y):
        p = vec(x, y, 1.0)
        white = soft(0.55 * soft((y - 1.5) / 1.2) + 0.9 * lump(p, 61, 0.35) + 0.1) * 0.75
        c = blend(red * (0.9 + 0.2 * lump(p, 62, 0.2)), vec(0.40, 0.355, 0.285), white)
        return blend(c, vec(0.030, 0.023, 0.018), 0.55 + 0.35 * soft((y - 2.2) / 1.0) + 0.25 * lump(p, 63, 0.4))

    wide, lo, hi = 0.82, TOP, r.high + 0.01
    e = place(0.45 + wide, 0, 0.45, 90)
    bricks(k, e, (-wide, 0), (lo, hi), look)
    bricks(k, place(0.45, 0, 0.45 + wide, 0), (0, wide), (lo, hi), look)
    # It steps out where it bears on the furnace.
    for y, d in ((TOP + 0.04, 0.05), (TOP + 0.12, 0.028)):
        k.block(HOUSE, (0.45, 0.45 + wide + d), (y - 0.04, y + 0.035), (0.45, 0.45 + wide + d), C("stone", red * 0.55), 0.008, skip="lb")
    k.solid(HOUSE, (0.45, 0.45 + wide), (0.45, 0.45 + wide), (1.0, r.high))


def steam(r):
    """What rises from the copper and the mash. It only makes lighter what is behind it, and it has no edges."""
    k, x_ = r.k, np.random.default_rng(77)
    m, TINT = k.batches["flame"], vec(1.15, 1.00, 0.82)  # The fire and the lanterns are all that it has to shine with.

    def puff(p, size, much, way):
        """A soft piece of it that looks about where one comes from. Many of them make a cloud, and none of them is seen."""
        way = unit(vec(*way) + x_.normal(0, 0.30, 3))
        a = unit(np.cross(way, UP))
        b = np.cross(a, way)
        first, n, ph = len(m.p), 10, x_.uniform(0, 6, 3)
        rings = ((1.0, 0.0), (0.80, 0.10), (0.58, 0.38), (0.34, 0.76), (0.0, 1.0))
        for q, t in rings:
            for j in range(n):
                w = 2 * pi * j / n
                e = 1 + 0.18 * sin(2 * w + ph[0]) + 0.10 * sin(3 * w + ph[1])
                m.p.append(HOUSE.at(*p) + (a * cos(w) + b * sin(w) * 1.25) * size * q * e)
                m.n.append(way)
                m.uv.append(np.zeros(2))
                m.c.append(TINT * much * t * (1 + 0.35 * sin(w + ph[2]) * q))
        for i in range(len(rings) - 1):
            for j in range(n):
                c, d = first + i * n + j, first + i * n + (j + 1) % n
                m.i += [(c, d, d + n)] + ([(c, d + n, c + n)] if i < len(rings) - 2 else [])
        m.w += [0] * (len(m.p) - len(m.w))

    def column(u, y, v, wide, high, much, count, size, way, lean=(0.0, 0.0)):
        """It rises, leans with the draught, widens and is gone."""
        for j in range(count):
            t = ((j + x_.random()) / count) ** 1.15
            swing = 0.16 * t * sin(5 * t + u)
            far = wide * (0.55 + 0.9 * t)
            puff((u + lean[0] * t + swing + far * x_.normal(0, 0.33), y + high * t, v + lean[1] * t + far * x_.normal(0, 0.33)), size * (0.55 + 1.25 * t) * x_.uniform(0.75, 1.25), much * (1 - 0.90 * t) * x_.uniform(0.6, 1.3), way)

    def veil(u, y, v, wide, high, much, way, lean, seed):
        """A torn piece of it, as tall as a man: strings that go up, part, and are gone. It looks along `way`."""
        nx, ny = 9, 12
        way = unit(vec(*way))
        side = unit(np.cross(UP, way))
        X, Y = np.meshgrid(np.linspace(-1, 1, nx), np.linspace(0, 1, ny))
        bend = 0.16 * lumps(np.stack([0 * X + seed, Y * high, 0.3 * X], -1), 173, 0.38)  # The draught pushes them about.
        q = np.stack([X * wide * 0.5 + bend, Y * high, 0 * X + seed], -1)
        swing = (0.10 * np.sin(4.3 * Y + seed) + 0.05 * np.sin(9.1 * Y + 2 * seed)) * Y * high
        string = np.clip(0.62 + 0.95 * lumps(q * (1, 0.55, 1), 171, 0.19) + 0.40 * lumps(q * (1, 0.7, 1), 172, 0.08), 0.06, 1.6) ** 1.2
        a = much * string * np.clip(1 - np.abs(X) ** 2.5, 0, 1) * soft(Y / 0.07) * (1 - Y) ** 1.25
        P = (HOUSE.at(u, y, v) + side * ((X * wide * (0.5 + 0.28 * Y)) + swing)[..., None] + UP * (Y * high)[..., None]
             + (HOUSE.x * lean[0] + HOUSE.z * lean[1]) * (Y**1.3)[..., None] + way * (0.015 * np.sin(3 * X + 5 * Y + seed))[..., None])
        first = len(m.p)
        for p, e in zip(P.reshape(-1, 3), a.ravel()):
            m.p.append(p)
            m.n.append(way)
            m.uv.append(np.zeros(2))
            m.c.append(TINT * float(e))
        for i in range(ny - 1):
            for j in range(nx - 1):
                if max(a[i, j], a[i, j + 1], a[i + 1, j], a[i + 1, j + 1]) < 0.0008:
                    continue
                o = first + i * nx + j
                m.i += [(o, o + 1, o + nx + 1), (o, o + nx + 1, o + nx)]
        m.w += [0] * (len(m.p) - len(m.w))

    cu, cv = COPPER_AT
    # It comes off the whole of the boil in strings, leans out into the room, and parts on its way up.
    for j in range(11):
        t, q = 2.4 * j, 0.52 * ((j + 0.5) / 11) ** 0.5
        veil(cu + 0.05 + q * cos(t), TOP + 0.02, cv + 0.05 + q * sin(t), x_.uniform(0.65, 1.10), x_.uniform(1.0, 2.0), x_.uniform(0.038, 0.072), (1 + x_.normal(0, 0.4), 0, 1 + x_.normal(0, 0.4)), (x_.uniform(0.25, 0.8), x_.uniform(0.2, 0.7)), 3.7 * j + 1)
    # It rolls over the rim before it rises.
    for _ in range(12):
        t, q = x_.uniform(0, 2 * pi), 0.50 * x_.random() ** 0.5
        puff((cu + q * cos(t), TOP + x_.uniform(0.18, 0.55), cv + q * sin(t)), x_.uniform(0.26, 0.44), x_.uniform(0.014, 0.030), (1, 0.2, 1))
    for _ in range(9):
        t = x_.uniform(-0.5, 2.1)
        puff((cu + 0.62 * cos(t), TOP + x_.uniform(0.16, 0.34), cv + 0.62 * sin(t)), x_.uniform(0.22, 0.38), x_.uniform(0.010, 0.022), (1, 0.1, 1))
    # It gathers under the ceiling there, and goes out by the window.
    for _ in range(18):
        puff((cu + x_.uniform(-0.3, 3.0), x_.uniform(2.45, 3.0), cv + x_.uniform(-0.3, 2.9)), x_.uniform(0.60, 1.05), x_.uniform(0.012, 0.026), (1, -0.2, 1))
    for j in range(4):
        veil(MASH_AT[0] + 0.10 + 0.14 * j, 1.09, MASH_AT[1] - 0.25 + 0.17 * j, x_.uniform(0.35, 0.60), x_.uniform(0.8, 1.35), x_.uniform(0.045, 0.075), (1, 0, x_.normal(0, 0.4)), (0.25, -0.15), 5.1 * j + 40)
    for j in range(4):
        veil(3.95 + 0.25 * j, 0.84, 5.30 + 0.15 * j, x_.uniform(0.5, 0.9), x_.uniform(0.5, 0.9), x_.uniform(0.020, 0.034), (0.7, 0, 0.5), (0.1, -0.1), 4.3 * j + 70)


# ------------------------------------------------------------------------------------------------- the tuns
def mash_tun(r):
    k, x_ = r.k, r.k.r
    u, v = MASH_AT
    # What it stands on.
    for d in (-0.42, 0.42):
        beam(k, HOUSE.at(u - 0.82, 0.20, v + d), HOUSE.at(u + 0.80, 0.20, v + d), 0.20, 0.20, WET * 1.2, chip=0.018, cut=0.5)
        for e in (-0.60, 0.60):
            k.block(HOUSE, (u + e - 0.14, u + e + 0.14), (-0.03, 0.10), (v + d - 0.13, v + d + 0.13), C("stone", vec(0.085, 0.076, 0.060)), 0.02)
    f = place(u, 0.30, v, 20)
    stain = lambda y: 0.45 * soft((0.25 - y) / 0.25) + 0.15
    R = vat(k, f, [(0.77, 0), (0.755, 0.45), (0.735, 0.94)], 28, vec(0.215, 0.160, 0.105), (0.10, 0.20, 0.52, 0.80), "iron", 0.045, 0.74, 0.045, stain=stain, n=30, new=0.09)
    k.drum(f, 0.80, (-0.3, 0.94))

    def mash(x, z):
        p = np.stack([x, 0 * x, z], -1)
        c = blend(MASH, DRAFF, soft(0.5 + lumps(p, 82, 0.2)))
        return blend(c, vec(0.085, 0.045, 0.018), soft(1.2 * lumps(p + 7, 83, 0.15) - 0.1) * 0.8)

    pool(k, "bhmalt", f, R(0.77) + 0.004, 0.775, mash, 0.020, 30, 8, 0.14, 0.02)
    # The liquor stands between the husks, and there it is dark and shines.
    x, z, _ = disc(20)
    p = np.stack([x, 0 * x, z], -1) * (R(0.77) - 0.01)
    wet_ = 0.9 * lumps(p, 204, 0.17) + 0.55 * lumps(p, 205, 0.06) + 0.35 * soft((np.hypot(x, z) - 0.85) / 0.15) - 0.16
    c, n_ = mirror(f, p + (0, 0.79, 0), vec(0.055, 0.029, 0.011), (2.6, 4.2), None, 4, 0.03, 0.08, None, 1.6, 1.6)
    coat(k, "clay", SimpleNamespace(o=f.at(0, 0.787, 0), x=f.x, y=-f.z, z=f.y), np.stack([p[..., 0], -p[..., 2], 0.004 + 0 * x], -1), c, np.where(np.hypot(x, z) < 0.99, wet_, -1), np.zeros((*x.shape, 2)), n_, True)
    # Boards over the half by the wall, with sacks on them to keep the heat.
    w = f.on(0, 0.95, 0, turn=-110)
    e = np.linspace(0.10, 0.80, 4)
    for z0, z1 in zip(e, e[1:]):
        half = max(0.80**2 - ((z0 + z1) / 2) ** 2, 0.05) ** 0.5
        k.beam(w.at(-half, 0.016, (z0 + z1) / 2), w.at(half, 0.016 + x_.uniform(-0.003, 0.004), (z0 + z1) / 2), z1 - z0 - 0.007, 0.030, C("oak", DRY * x_.uniform(0.7, 1.1)), chip=0.006, cut=0.5)
    blanket(k, w, (-0.52, 0.48), (0.14, 0.74), 0.034)
    # The rake stands in it, and leans on the rim.
    rake(k, f.at(0.22, 0.66, 0.26), f.at(0.86, 2.05, 0.62), f.z)
    # The tap, the basket that keeps the malt back, and the tub that the wort runs into.
    d = f.on(0, 0, 0, turn=68)
    rod(k, d.at(0, 0.10, 0.74), d.at(0, 0.07, 1.00), 0.028, DRY, 8, 0.8)
    rod(k, d.at(0, 0.07, 0.95), d.at(0, 0.19, 0.95), 0.013, NEW, 6, 1.15)
    stream = [d.at(0, 0.045, 0.985), d.at(0, 0.0, 1.01), d.at(0, -0.06, 1.028), d.at(0, -0.102, 1.034)]
    for a, b, rr in zip(stream, stream[1:], (0.0052, 0.0040, 0.0032)):
        k.pole(a, b, rr, vec(0.085, 0.040, 0.013), k.clay, 6, 0.9, ends=False, spread=0.0)
        k.pole(a + d.z * 0.004, b + d.z * 0.004, 0.0010, vec(0.24, 0.150, 0.070), k.clay, 3, 0.9, ends=False, spread=0.0)
    ripples(k, d.on(0, -0.099, 1.034))
    g = d.on(0, -0.30, 1.14)
    vat(k, g, [(0.33, 0), (0.35, 0.13), (0.365, 0.285)], 17, vec(0.165, 0.118, 0.076), (0.06, 0.225), "withy", 0.026, 0.155, 0.034)
    liquor(k, g, 0.345, 0.199, WORT * 1.5, foam=0.07, rafts=6, size=0.055)
    k.drum(g, 0.37, (0, 0.285))
    return f


def blanket(k, w, x, z, y):
    """Sacks laid flat, over each other, with their edges hanging."""
    for j, (a, b, c, d, tone) in enumerate(((x[0], x[1] * 0.45, z[0], z[1], 1.0), (x[0] * 0.15, x[1], z[0] - 0.05, z[1] - 0.06, 0.80))):
        X, Z = np.meshgrid(np.linspace(a, b, 12), np.linspace(c, d, 10))
        p = np.stack([X, 0 * X, Z], -1)
        rim = np.minimum(np.minimum(X - a, b - X) / 0.05, np.minimum(Z - c, d - Z) / 0.05)
        fold_ = np.clip(1 - np.abs(lumps(p * (1, 1, 0.55) + j * 7, 84, 0.17)) * 4.5, 0, 1)
        Y = y + 0.014 * j + 0.026 * fold_ * 0.45 + 0.004 * np.clip(lumps(p + j * 7, 84, 0.13) + 0.3, 0, 1) + 0.006
        Y = np.where(rim < 0.5, y + 0.014 * j * soft((rim + 0.1) * 2) + 0.002, Y)
        col = SACK * tone * (0.80 + 0.22 * fold_ + 0.10 * lumps(p + 3 + j, 85, 0.20))[..., None] * (1 - 0.35 * (rim < 0.5))[..., None]
        Z = Z + 0.014 * (Z > d - 1e-6) - 0.014 * (Z < c + 1e-6)
        Y = Y - 0.050 * ((Z > d + 1e-6) | (Z < c - 1e-6))  # It hangs over the edge of the boards.
        sheet(k, "sacking", w, np.stack([X, Y, Z], -1), blend(col, WORT * 2, soft(lumps(p + 11, 86, 0.2) - 0.1) * 0.5), out=(0, 1, 0), uv=np.stack([X, Z], -1))


def rake(k, a, b, side, colour=vec(0.19, 0.125, 0.072)):
    """What one stirs the mash with: a long shaft, and a blade like a small ladder."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = unit(b - a)
    s = unit(np.cross(d, side))
    rod(k, a + d * 0.30, b, 0.017, colour, 8, 0.9)
    for e in (-1, 1):
        beam(k, a + s * e * 0.085, a + d * 0.42 + s * e * 0.055, 0.026, 0.020, colour * 0.6, up=side, chip=0.004)
    for t in (0.02, 0.12, 0.22, 0.32, 0.41):
        rod(k, a + d * t - s * 0.09, a + d * t + s * 0.09, 0.011, colour * 0.6, 5)


def tuns(r):
    """Three in which it works: one runs over, one is under its cloth, and one is almost done."""
    k, x_ = r.k, r.k.r
    for a, b in ((6.40, 7.66), (7.56, 8.76), (8.72, 9.74)):
        for u in (0.80, 1.30):
            beam(k, HOUSE.at(u, 0.07, a), HOUSE.at(u, 0.07, b), 0.16, 0.14, WET * 1.1, chip=0.015, cut=0.5)
    for j, (u, v, R, high) in enumerate(TUNS):
        f = place(u, 0.14, v, 40 * j)
        kind = ("withy", "iron", "withy")[j]
        hoops = (0.08, 0.13, 0.18, high * 0.5, high - 0.16, high - 0.11) if kind == "withy" else (0.09, high * 0.46, high - 0.10)
        prof = [(R * 1.04, 0), (R * 1.02, high * 0.5), (R, high)]
        inner = vat(k, f, prof, 22, (vec(0.190, 0.120, 0.070), vec(0.215, 0.185, 0.140), vec(0.110, 0.076, 0.050))[j], hoops, kind, 0.036, (high - 0.02, None, high - 0.22)[j], 0.032 if kind == "withy" else 0.042, stain=lambda y: 0.35 * soft((0.2 - y) / 0.2), n=26)
        k.drum(f, R * 1.06, (-0.14, high))
        if j == 0:
            head(k, f, R - 0.03, high)
        elif j == 1:
            spread_out(k, f.on(0, high + 0.004, 0), R)
            # Two laths keep it from sagging into the barm.
            for s in (-0.16, 0.20):
                beam(k, f.at(-R - 0.06, high + 0.018, s), f.at(R + 0.07, high + 0.016, s + 0.03), 0.05, 0.018, DRY * 1.2, chip=0.004)
        else:
            liquor(k, f, inner(high - 0.2), high - 0.19, WORT * 1.3, foam=0.16, rafts=12, size=0.085)


@drape.kept
def thrown(seed, R, wide, laths, n=32):
    """A square cloth that was thrown over a vessel of radius `R` whose rim is at Y = 0. Two laths hold it, along X at the places `laths`."""
    r = np.random.default_rng(seed)
    X, Z = np.meshgrid(np.linspace(-wide / 2, wide / 2, n), np.linspace(-wide / 2, wide / 2, n), indexing="ij")
    t = r.uniform(0.3, 0.6)
    flat = np.stack([X * cos(t) - Z * sin(t) + 0.03, X * sin(t) + Z * cos(t) - 0.04], -1)
    far = np.hypot(flat[..., 0], flat[..., 1])
    start = np.stack([flat[..., 0], 0.012 + 0.03 * np.maximum(0, far - R) * r.uniform(-1, 1, X.shape), flat[..., 1]], -1)
    # It was not laid down even: between the laths there is more of it than there need be.
    squeeze = 1 - 0.05 * np.exp(-((far / (0.7 * R)) ** 2))
    start[..., (0, 2)] *= squeeze[..., None]
    pins = np.abs(far - R + 0.012) < wide / n * 0.62
    start[pins, 1] = 0.008

    def bounds(p):
        q = np.maximum(np.hypot(p[:, 0], p[:, 2]), 1e-6)
        rim = (q > R - 0.045) & (q < R + 0.006) & (p[:, 1] < 0.007) & (p[:, 1] > -0.03)
        p[:, 1] = np.where(rim, 0.007, p[:, 1])
        wall = (q >= R - 0.045) & (q < R + 0.018) & (p[:, 1] <= -0.008)
        for axis in (0, 2):
            p[:, axis] = np.where(wall, p[:, axis] / q * (R + 0.018), p[:, axis])
        low = (q < R - 0.045) & (p[:, 1] < -0.085)
        p[:, 1] = np.where(low, -0.085, p[:, 1])
        return p, rim | wall | low

    blow = r.uniform(-1, 1, 2)
    return drape.fall(flat, start, pins, bounds, 0.05, 0.012, steps=260, wind=lambda step: np.array([0.8 * blow[0] * np.sin(step / 13), 0, 0.8 * blow[1] * np.sin(step / 17)]))


def spread_out(k, f, R):
    """Linen over a tun: it sags between its laths, hangs in the folds that it found itself, and is wet where the barm has touched it."""
    g = drape.finer(thrown(9, R, 1.62 * R + 0.56, (-0.16, 0.20)), 36, 36)
    far = np.hypot(g[..., 0], g[..., 2])
    # A hair higher than it fell, so that no stave comes through.
    over = soft((far - R + 0.07) / 0.04)
    g = g + np.stack([g[..., 0] / np.maximum(far, 0.1) * 0.011, 0.007 + 0 * far, g[..., 2] / np.maximum(far, 0.1) * 0.011], -1) * over[..., None]
    n = np.zeros(g.shape)
    a = np.cross(g[1:, 1:] - g[:-1, :-1], g[1:, :-1] - g[:-1, 1:])
    for i in (0, 1):
        for j in (0, 1):
            n[i:35 + i, j:35 + j] += a
    c = CLOTH * (0.86 + 0.22 * lumps(g, 16, 0.22))[..., None]
    c = blend(c, CLOTH * vec(0.46, 0.37, 0.25), soft(1.1 * lumps(g + 3, 17, 0.26) + 0.55 * soft((-g[..., 1] - 0.02) / 0.05) * (far < R - 0.06) - 0.18) * 0.75)
    c = blend(c, CLOTH * vec(0.62, 0.55, 0.44), 0.5 * soft((-g[..., 1] - 0.12) / 0.2) * (far > R))
    s = np.linspace(0, 1, 36)
    edge = np.minimum(np.minimum(s, 1 - s)[:, None], np.minimum(s, 1 - s)[None])
    c = c * (1 - 0.22 * (edge < 0.02))[..., None]  # Its hem.
    u, v = np.meshgrid(s, s, indexing="ij")
    sheet(k, "sacking", f, g, c, out=(0, 1, 0), uv=np.stack([u, v], -1) * (1.62 * R + 0.56))


def head(k, f, R, high):
    """Barm that has risen in the tun, in heads like those of a cauliflower. On one side it has gone over the brim and run down."""
    ph, m, R = k.r.uniform(0, 9), 24, R - 0.008
    over = lambda a: 0.50 * soft(0.20 + 0.85 * np.sin(a + 0.9) + 0.35 * np.sin(3 * a + 1.0) + 0.20 * np.sin(7 * a))
    x, z, walk = disc(m)
    far, a = np.hypot(x, z), np.arctan2(z, x)
    p = np.stack([x * R, 0 * x, z * R], -1)
    billow = 1 - np.abs(lumps(p + ph, 87, 0.15)) * 1.7 + 0.5 * lumps(p + ph, 89, 0.07)
    inner = soft((1 - far) * 7)
    p[..., 1] = high - 0.030 + 0.036 * (1 - far**3) + 0.011 * billow * inner + over(a) * 0.045 * far**2
    fresh = soft(0.5 + 1.0 * lumps(p + ph, 88, 0.24))
    c = blend(blend(FOAM * 1.00, CRUST * 1.5, (1 - fresh) * 0.34), CRUST * 1.15, 0.30 * soft(0.62 - billow) * inner)
    c = blend(c, CRUST * 0.8, 0.5 * (1 - inner) * (1 - over(a)))
    sheet(k, "bhbarm", f, p, c, out=(0, 1, 0), uv=p[..., (0, 2)])
    # Its edge, in order, and what hangs over the brim.
    edge = np.array([p[q] for q in walk])
    a = np.unwrap(np.array([atan2(p[q][2], p[q][0]) for q in walk]))
    o = over(a)
    run = o * (0.035 + 0.030 * np.clip(np.sin(5 * a + 0.6) + 0.5 * np.sin(11 * a), 0, 2))
    rows, tone = [edge], [np.array([c[q] for q in walk])]
    out = R + 0.008
    for q, y, e in ((0.030, 0.026, 0.25), (0.046, 0.010, 0.35)):
        g = turned(out + q * o, high - 0.030 + (y + 0.030) * o, a)
        g[:, 1] += 0.006 * lumps(g + ph, 89, 0.06) * o
        rows.append(g)
        tone.append(blend(FOAM, CRUST * 1.2, e + 0.3 * lumps(g + ph, 90, 0.1)))
    for e in (0.35, 0.75, 1.0):
        g = turned(out + (0.052 - 0.006 * e) * o, high - 0.030 + 0.030 * o - run * e, a)
        rows.append(g)
        tone.append(blend(FOAM * (0.9 - 0.25 * e), CRUST, 0.35 + 0.35 * e + 0.3 * lumps(g + ph, 90, 0.1)))
    g, tone = np.array(rows), np.array(tone)
    down = np.cumsum(np.concatenate([[np.zeros(len(a))], np.linalg.norm(np.diff(g, axis=0), axis=2)]), axis=0)
    sheet(k, "bhbarm", f, g, tone, loop=True, uv=np.stack(np.broadcast_arrays(a[None] * R, down), -1))
    for _ in range(5):
        t = k.r.normal(0.85, 0.42)
        if over(t) > 0.25:
            dribble(k, f, t, R + 0.026, high - 0.015, k.r.uniform(0.10, 0.34), k.r.uniform(0.018, 0.040))
    spots = np.stack([p[..., 0].ravel(), p[..., 2].ravel()], -1)
    for _ in range(50):
        t, q = k.r.uniform(0, 2 * pi), R * k.r.random() ** 0.5 * 0.94
        x_0, z_0 = q * cos(t), q * sin(t)
        y = p[..., 1].ravel()[np.argmin(((spots - (x_0, z_0)) ** 2).sum(1))]
        bubbles(k, f, [(x_0, z_0, 0.005 + 0.014 * k.r.random() ** 3)], y + 0.002, CRUST, FOAM * k.r.uniform(0.6, 0.95))


def cooler(r):
    """A broad and shallow vessel on trestles. The thinner the wort lies, the sooner the barm may go in."""
    k, x_ = r.k, r.k.r
    u0, u1, v0, v1 = COOLER
    y0, y1 = 0.66, 0.885
    mu, mv = (u0 + u1) / 2, (v0 + v1) / 2
    f = place(mu, 0, mv)
    a, b = (u1 - u0) / 2, (v1 - v0) / 2
    wood = vec(0.185, 0.140, 0.096)
    # Its sides: two planks each, pegged at the corners. One has been mended with a lath and pitch.
    for s in (-1, 1):
        beam(k, f.at(-a - 0.07, (y0 + y1) / 2, s * (b - 0.022)), f.at(a + 0.07, (y0 + y1) / 2 + 0.002, s * (b - 0.022)), 0.046, y1 - y0, wood * x_.uniform(0.85, 1.15), pale=True, chip=0.010, cut=0.4)
        beam(k, f.at(s * (a - 0.04), (y0 + y1) / 2 - 0.004, -b + 0.03), f.at(s * (a - 0.04), (y0 + y1) / 2, b - 0.03), 0.046, y1 - y0 - 0.014, wood * x_.uniform(0.8, 1.1), pale=True, chip=0.008, cut=0.4)
        for e in (-1, 1):
            for y in (y0 + 0.05, y1 - 0.06):
                rod(k, f.at(e * (a - 0.04), y, s * (b + 0.000)), f.at(e * (a - 0.04), y, s * (b + 0.010)), 0.012, DRY, 6)
    beam(k, f.at(0.15, y0 + 0.12, b + 0.006), f.at(0.72, y0 + 0.10, b + 0.006), 0.016, 0.07, NEW, pale=True, chip=0.004)
    for q in (0.20, 0.44, 0.67):
        drop(k, f.on(q, y0 + 0.11, b + 0.015), 0.008, RUST)
    k.plain(k.oak, f, (-a + 0.04, a - 0.04), (y0 + 0.0, y0 + 0.03), (-b + 0.03, b - 0.03), C("oak", wood * 0.6), skip="u")
    A, B, top = a - 0.060, b - 0.042, y1 - 0.060
    X, Z = np.meshgrid(np.linspace(-A, A, 58), np.linspace(-B, B, 30))
    g = np.stack([X, 0 * X + top, Z], -1)
    shallow = soft(1 - np.minimum(A - np.abs(X), B - np.abs(Z)) / 0.26)
    # Thin at the sides it is amber, and deeper in it is as brown as peat. Where it runs in there is a haze of fine foam on it.
    joint = np.exp(-(((Z / 0.205 + 0.5) % 1 - 0.5) * 0.205 / 0.016) ** 2)  # The boards of its bottom show through where it is thin.
    base = blend(WORT * 0.80, vec(0.215, 0.098, 0.027), shallow * 0.85) * (1 - 0.45 * joint * shallow)[..., None] * (0.92 + 0.22 * lumps(g + 30, 91, 0.6))[..., None]
    haze = soft(1 - (np.hypot(X + A - 0.22, Z + B - 0.24) + 0.16 * lumps(g + 30, 196, 0.14)) / 0.46) + 0.5 * soft(0.9 * lumps(g + 30 + 0.2 * lumps(g, 191, 0.4)[..., None], 193, 0.30) - 0.34) * soft(1.3 - (X + A) / 1.5)
    c, normals = mirror(f, g, base, (7.0, 5.15), None, 1, 0.011, 0.19, None, 0.72, 0.30)
    window_in(k, (f.o - HOUSE.o)[1] + top + 0.0012, [(mu - A + 0.02, mv - B + 0.02), (mu + A - 0.02, mv - B + 0.02), (mu + A - 0.02, mv + B - 0.02), (mu - A + 0.02, mv + B - 0.02)], [(7.0, 5.15)], 0.42, 3, 0.0035, rows=18, tint=vec(0.034, 0.017, 0.003), frame=True)
    # The mash stands between it and the window, and lies in it upside down, before the foot of the window.
    yl, eye_, R_ = (f.o - HOUSE.o)[1] + top, vec(7.0, 5.15), 0.765
    region = [(mu - A + 0.02, mv - B + 0.02), (mu + A - 0.02, mv - B + 0.02), (mu + A - 0.02, mv + B - 0.02), (mu - A + 0.02, mv + B - 0.02)]
    to_ = atan2(5.15 - MASH_AT[1], 7.0 - MASH_AT[0])

    def lies(t, h):
        w = vec(MASH_AT[0] + R_ * cos(t), MASH_AT[1] + R_ * sin(t))
        p = eye_ + (w - eye_) * (1.62 - yl) / (1.62 - yl + h - yl)
        return p + 0.0035 * vec(lump((p[0] * 1.3 + 3, 0, p[1] * 1.3), 221, 0.085), lump((p[0] * 1.3, 3, p[1] * 1.3), 222, 0.085))

    ready(k, k.clay)
    ts = np.linspace(to_ - 1.42, to_ + 1.42, 19)
    for t0, t1 in zip(ts, ts[1:]):
        tone_ = vec(0.070, 0.045, 0.024) * (0.85 + 0.35 * lump((t0 * 3, 0, 0), 226, 0.5)) * (0.55 + 0.45 * cos((t0 + t1) / 2 - to_))
        for h0, h1, e in ((1.24, 1.16, 1.25), (1.16, 0.90, 0.9)):
            poly = clipped([tuple(lies(t0, h0)), tuple(lies(t1, h0)), tuple(lies(t1, h1)), tuple(lies(t0, h1))], region)
            if poly and area(poly) > 2e-5:
                k.clay.face([HOUSE.at(a_, yl + 0.0017, b_) for a_, b_ in poly], UP, [(0, 0)] * len(poly), None, [tone_ * e] * len(poly))
    c = blend(c, CRUST * 0.85, np.clip(haze, 0, 1) * 0.42)
    # The bowl lies in it, and is dark in it on the side that one comes from.
    c = c * (1 - 0.38 * np.exp(-((np.hypot((X - 0.80) / 0.17, (Z + 0.235) / 0.13)) ** 2)))[..., None]
    sheet(k, "clay", f, g, c, out=(0, 1, 0), normals=normals)
    for x0, z0, x1, z1 in ((-A, -B, A, -B), (A, -B, A, B), (A, B, -A, B), (-A, B, -A, -B)):
        long = hypot(x1 - x0, z1 - z0)
        t = np.linspace(0, 1, round(long / 0.05) + 1)
        into = vec(-(z1 - z0), 0, x1 - x0) / long * 0.0025
        line = np.stack([x0 + (x1 - x0) * t, 0 * t, z0 + (z1 - z0) * t], -1) + into
        tide = 0.020 + 0.022 * np.clip(0.5 + 1.3 * lumps(line + 7, 197, 0.13), 0, 1.4)
        g = np.array([line + UP * (top - 0.002), line + UP * (top + tide * 0.55)[:, None], line + UP * (top + tide)[:, None]])
        sheet(k, "bhwood", f, g, np.array([WORT * 0.9, WORT * 1.9, wood * 0.62]), out=tuple(into * 400), uv=np.stack([g[..., 0] + g[..., 2], g[..., 1]], -1))
    for x0, z0, x1, z1 in ((-A, -B, A, -B), (A, -B, A, B), (A, B, -A, B), (-A, B, -A, -B)):
        long = hypot(x1 - x0, z1 - z0)
        t = np.linspace(0, 1, round(long / 0.055) + 1)
        line = np.stack([x0 + (x1 - x0) * t, 0 * t + top, z0 + (z1 - z0) * t], -1)
        into = vec(-(z1 - z0), 0, x1 - x0) / long
        w = 0.012 * np.clip(0.45 + 1.3 * lumps(line + 40, 93, 0.16), 0.06, 2)[:, None]
        rim(k, f, [line, line + into * w * 0.35 + (0, 0.003, 0), line + into * w + (0, 0.001, 0)], WORT * 1.35)
        t = np.linspace(0, 1, round(long / 0.030) + 1)
        line = np.stack([x0 + (x1 - x0) * t, 0 * t, z0 + (z1 - z0) * t], -1) + into * 0.012
        shore(k, f, line, np.broadcast_to(into, line.shape), top + 0.001, WORT * 1.35, 0.45, 0.085)
    # Where it runs in, it foams, and the foam goes out over the rest in rafts.
    for x, z, size in ((-A + 0.24, -B + 0.20, 0.24), (-A + 0.50, -B + 0.26, 0.17), (-A + 0.26, -B + 0.55, 0.15), (-A + 0.85, -B + 0.45, 0.10)):
        raft(k, f, x, z, size, top + 0.003, WORT * 1.35)
    for s in (-1, 1):
        for e in (-1, 1):
            beam(k, f.at(e * (b - 0.02) * 0 + s * (a - 0.32), y0 - 0.10, e * 0.30), f.at(s * (a - 0.32) + 0.02 * s, -0.01, e * (b - 0.03)), 0.075, 0.075, wood * 0.75, up=f.x, pale=True, chip=0.01, ends=False)
        beam(k, f.at(s * (a - 0.32), y0 - 0.05, -b + 0.03), f.at(s * (a - 0.32), y0 - 0.05, b - 0.03), 0.11, 0.10, wood * 0.9, pale=True, chip=0.012)
        beam(k, f.at(s * (a - 0.32), 0.24, -b * 0.72), f.at(s * (a - 0.32), 0.24, b * 0.72), 0.05, 0.07, wood * 0.7)
    beam(k, f.at(-a + 0.32, 0.30, 0), f.at(a - 0.32, 0.30, 0), 0.06, 0.07, wood * 0.7, cut=0.5)
    k.solid(f, (-a, a), (-b, b), (0, y1))
    # A stirring-paddle lies across it, and a bowl swims.
    rod(k, f.at(0.06, y1 + 0.018, -b - 0.20), f.at(0.58, y1 + 0.016, b + 0.16), 0.015, DRY * 1.3, 7, 0.85)
    eye, e, up = vec(7.0 - mu, 5.15 - mv), vec(0.06, -b - 0.20), 1.62 - y1 + 0.060
    t = np.linspace(0, 1, 26)[:, None]
    way = (e + (vec(0.58, b + 0.16) - e) * t - eye) * (up / (up + 0.077 + 0.03)) + eye
    way = way[np.abs(way[:, 1]) < B - 0.005]
    way = way + vec(0.004, 0) * lumps(np.stack([way[:, 0], 0 * way[:, 0], way[:, 1]], -1), 224, 0.09)[:, None]
    sheet(k, "clay", f, [np.stack([way[:, 0] + q, 0 * way[:, 0] + top + 0.0022, way[:, 1]], -1) for q in (-0.016, -0.011, 0.010, 0.016)], np.array([vec(0.105, 0.066, 0.034), vec(0.076, 0.045, 0.020), vec(0.076, 0.045, 0.020), vec(0.105, 0.066, 0.034)]), out=(0, 1, 0))
    a = np.linspace(0, 2 * pi, 27)
    tone = lambda t, j: DRY * t * (1 + 0.16 * np.sin(2 * a + j * 0.7) + 0.10 * lumps(turned(1, j, a), 163, 0.3))[:, None]
    bowl = [(0.05, 0), (0.0995, 0.027), (0.1015, 0.033), (0.115, 0.055), (0.106, 0.057), (0.098, 0.040), (0.070, 0.022), (0.0, 0.014)]
    a_ = np.linspace(0, 2 * pi, 25)
    lean_ = 1 + 0.10 * np.cos(a_ - 0.4)
    film(k, f.on(0.72, 0, -0.22), [turned(q * lean_, top + 0.004, a_) for q in (0.088, 0.100, 0.108, 0.122)], np.array([0, 0.035, 0.014, 0])[:, None] * np.clip(0.45 + 0.8 * np.sin(a_ * 1.0 + 2.0) + 0.3 * np.sin(3 * a_), 0.05, 1.3), 3, 0.2)
    spun(k, "clay", f.on(0.72, y1 - 0.088, -0.22, roll=7), bowl, np.array([tone(t, j) for j, t in enumerate((0.35, 0.38, 1.0, 1.2, 1.3, 0.75, 0.55, 0.50))]), 26)


def trough(k, a, b, wide=0.20, high=0.13, colour=WET * 1.5, wet_=WORT, ends=(False, False), thick=0.024):
    """A launder of three boards from one place to another. `a` and `b` are the middle of its bottom."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = unit(b - a)
    s = unit(np.cross(d, UP))
    up = np.cross(s, d)
    k.beam(a, b, wide, thick, C("oak", colour * 0.8), up=up, chip=0.004, cut=0.5)
    for e in (-1, 1):
        k.beam(a + s * e * (wide / 2 + thick / 2 - 0.004) + up * (high / 2 - 0.01), b + s * e * (wide / 2 + thick / 2 - 0.004) + up * (high / 2 - 0.01), thick, high, C("oak", colour * k.r.uniform(0.85, 1.25)), up=up, chip=0.005, cut=0.5)
    for end, on in zip((a, b), ends):
        if on:
            k.beam(end - s * wide / 2 + up * high * 0.42, end + s * wide / 2 + up * high * 0.42, high * 0.8, thick, C("oak", colour), up=d, chip=0.004)
    if wet_ is not None:
        long = np.linalg.norm(b - a)
        t = np.linspace(0.004, 0.996, max(3, round(long / 0.13)) + 1)
        for e in (-1, 1):  # How high it has run, and what it has left on the boards.
            tide = np.clip(high * (0.50 + 0.30 * np.sin(7 * t * long + 2 * e) * np.sin(3.1 * t * long + 1)), 0.012, high * 0.82)
            o = Lay([[a + (b - a) * q + s * e * (wide / 2 - 0.0125 + 0.006) + up * (0.004 + h * j) for q, h in zip(t, tide)] for j in (0.0, 0.72, 1.0)])
            sheet(k, "bhwood", o.f, o.g, np.array([wet_ * 0.5 + 0.004, wet_ * 0.8 + 0.008, colour * 0.75]), out=tuple(-s * e), uv=np.stack(np.broadcast_arrays(np.array([0, 0.05, 0.08])[:, None], (t * long)[None]), -1))
        n = max(4, round(long / 0.09))
        t = np.linspace(0.01, 0.99, n + 1)
        half = (wide / 2 - 0.006) * np.clip(0.62 + 0.30 * np.sin(5.1 * t * long + 1) + 0.16 * np.sin(13 * t * long), 0.25, 1)
        side = 0.016 * np.sin(3.3 * t * long)
        rows = [[a + (b - a) * q + s * (e * h + d_) + up * (thick / 2 + 0.0035) for q, h, d_ in zip(t, half, side)] for e in (-1, -0.8, 0, 0.8, 1)]
        o = Lay(rows)
        sheet(k, "clay", o.f, o.g, np.array([wet_ * 0.55, wet_ * 0.8, wet_, wet_ * 0.8, wet_ * 0.55]), out=(0, 1, 0))
        film(k, o.f, o.g + up * 0.002, np.array([0, 1.0, 0.25, 0.9, 0])[:, None] * np.clip(0.045 * np.sin(4.7 * t * long) * np.sin(11 * t * long + 1) + 0.012, 0, 1), 6, 0.6)
    return d, s, up


class Lay:
    """Places of the world as a grid in a frame, for `sheet`."""

    def __init__(self, rows):
        from tools import Frame

        self.f = Frame()
        self.g = np.array(rows, float)


# ------------------------------------------------------------------------------------------------- the water
def well(r):
    k, x_ = r.k, r.k.r
    u, v = WELL
    f = place(u, 0, v, 12)
    R0, R1, n = 0.50, 0.72, 11
    edge = lambda q, a: (q * cos(a), q * sin(a))
    for row, (lo, hi) in enumerate(((-0.02, 0.27), (0.27, 0.53), (0.53, 0.70))):
        w_ = np.cumsum(x_.uniform(0.55, 1.5, n - row % 2))
        cuts = np.concatenate([[0], w_ / w_[-1]]) * 2 * pi + x_.uniform(0, 6)
        for a, b in zip(cuts, cuts[1:]):
            bulge, tone = x_.uniform(-0.012, 0.016), x_.uniform(0.75, 1.25)
            over = 0.045 if row == 2 else 0.0
            arc = np.linspace(a + 0.0025, b - 0.0025, max(3, round((b - a) / 0.16) + 1))
            arc = np.concatenate([arc[:1], [arc[0] + 0.022], arc[1:-1], [arc[-1] - 0.022], arc[-1:]])
            rings = [(R1 + bulge + over - 0.015, lo + 0.006), (R1 + bulge + over, lo + 0.03), (R1 + bulge + over, hi - 0.035), (R1 + bulge + over - 0.02, hi - 0.006)]
            if row == 2:
                rings += [(R0 + 0.05, hi - 0.002), (R0 + 0.01, hi - 0.03), (R0 + 0.004, lo)]
            g = np.array([turned(q * np.ones(len(arc)), y + (0.008 * tone if row == 2 and y > lo + 0.1 else 0), arc) for q, y in rings])
            p = g * (1, 1, 1) + (u, 0, v)
            green = soft(0.55 - g[..., 1] + 0.5 * lumps(p, 95, 0.2)) * 0.65
            col = blend(vec(0.155, 0.142, 0.118) * tone * (1 + 0.16 * lumps(p, 96, 0.1))[..., None], vec(0.040, 0.050, 0.024), green)
            if row == 2:
                col[-3:] *= np.array([1.05, 0.6, 0.30])[:, None, None]
                col[3] *= 1.15
            col[0] *= 0.55
            m = (a + b) / 2
            sheet(k, "stone", f, g, col, out=(cos(m), 0.8 if row == 2 else 0, sin(m)) if row < 2 else None, uv=np.stack(np.broadcast_arrays(arc[None] * R1, np.cumsum([0, *np.hypot(*np.diff(np.array(rings), axis=0).T)])[:, None]), -1)) if row < 2 else cope(k, f, g, col, arc, rings, R1)
    # It goes down into the dark.
    a = np.linspace(0, 2 * pi, 25)
    sheet(k, "stone", f, [turned((R0 + 0.022) * np.ones(25), y, a) for y in (0.56, 0.40, 0.22, 0.06)], np.array([(0.035, 0.038, 0.026), (0.016, 0.016, 0.012), (0.005, 0.005, 0.004), (0.001, 0.001, 0.001)]), inside=True, loop=True)
    k.tint(k.clay, vec(0.0008, 0.0008, 0.001), 0)
    k.clay.face([f.at(*(lambda q: (q[0], 0.06, q[1]))(edge(R0 + 0.01, t))) for t in a[:-1]], UP, [(0, 0)] * 24)
    spun(k, "stone", f, [(R1 - 0.026, 0.0), (R1 - 0.024, 0.25), (R1 - 0.024, 0.55), (R1 + 0.008, 0.60), (R1 + 0.006, 0.675)], np.array([vec(0.105, 0.092, 0.070) * t for t in (0.5, 0.8, 1, 1, 1)]), 28)
    k.drum(f, 0.76, (0, 0.70), 10)
    # Two posts, the barrel between them, and its crank.
    g = place(u, 0, v, 0)
    high, half = 1.58, 0.86
    for s in (-1, 1):
        beam(k, g.at(s * half, -0.03, 0), g.at(s * (half - 0.02), 1.86, 0), 0.13, 0.11, vec(0.125, 0.095, 0.064), up=g.z, chip=0.014, cut=0.5)
        k.knee(g.at(s * half, 0.06, 0.62), g.at(s * half, 0.95, 0.03), C("oak", vec(0.105, 0.078, 0.052)), 0.08, 0.10, 0.05)
        beam(k, g.at(s * half, 0.05, -0.10), g.at(s * half, 0.05, 0.72), 0.11, 0.10, WET * 1.2, chip=0.012)
        k.solid(g, (s * half - 0.08, s * half + 0.08), (-0.08, 0.70), (0, 0.5))
        k.solid(g, (s * half - 0.08, s * half + 0.08), (-0.08, 0.08), (0, 1.9))
    beam(k, g.at(-half - 0.10, 1.90, 0), g.at(half + 0.10, 1.90, 0), 0.11, 0.09, vec(0.120, 0.090, 0.060), chip=0.012, cut=0.5)
    y = 1.50
    a = np.linspace(0, 2 * pi, 19)
    xs = np.linspace(-half + 0.08, half - 0.08, 7)
    bar = np.array([[(x, y + 0.095 * (1 + 0.04 * sin(5 * x)) * sin(t), 0.095 * (1 + 0.04 * sin(4 * x + 1)) * cos(t)) for t in a] for x in xs])
    sheet(k, "bhwood", g, bar, np.array([DRY * (0.75 if -0.3 < x < 0.3 else 1.0) for x in xs]), loop=True, uv=np.stack(np.broadcast_arrays(a[None] * 0.095, xs[:, None]), -1))
    for s in (-1, 1):
        x = s * (half - 0.08)
        ready(k, k.oak)
        k.oak.face([g.at(x, y + 0.095 * sin(t), 0.095 * cos(t)) for t in a[:-1]], g.x * s, [(0.09 * cos(t), 0.09 * sin(t)) for t in a[:-1]], None, [C("oak", DRY * 0.7)] * 18)
        rod(k, g.at(x, y, 0), g.at(s * (half + 0.10), y, 0), 0.018, RUST, 7, m=k.forged, ends=s < 0)
        spun(k, "forged", g.on(s * (half - 0.14), y, 0, roll=90), [(0.097, -0.02), (0.103, -0.02), (0.103, 0.02), (0.097, 0.02)], RUST * 1.2, 18, flat=True)
    # The crank: a round iron that a smith bent twice, in a loose grip of ash that palms have made dark.
    tube(k, "forged", [g.at(half + e, y - 0.21 * t, 0.23 * t) for e, t in ((0.06, 0.0), (0.150, 0.0), (0.180, 0.006), (0.200, 0.035), (0.207, 0.10), (0.208, 0.50), (0.209, 0.90), (0.213, 0.965), (0.228, 0.994), (0.255, 1.0))], lambda t: 0.0175 - 0.005 * soft(t * 1.6), RUST * 1.3, 10)
    ash = np.linspace(0, 1, 7)
    spun(k, "bhwood", g.on(half + 0.245, y - 0.21, 0.23, roll=-90), [(0.0125, 0.0)] + [(0.0155 + 0.006 * sin(pi * t) ** 0.8, 0.25 * t) for t in ash] + [(0.0, 0.25)], np.array([DRY * 0.8] + [DRY * (1.35 - 0.6 * sin(pi * t)) for t in ash] + [DRY * 0.9]), 12)
    # Rope, wound eleven times and running down to a pail that stands on the curb.
    wind, line = [], vec(0.24, 0.18, 0.105)
    for t in np.linspace(0, 11 * 2 * pi, 11 * 10 + 1):
        wind.append(g.at(-0.26 + 0.030 * t / (2 * pi), y + 0.108 * sin(t), 0.108 * cos(t)))
    wind += [g.at(0.071, y - q, 0.108 - 0.008 * q / 0.38) for q in (0.03, 0.09, 0.17, 0.27, 0.38)]
    cord(k, wind, 0.0135, line)
    b = g.on(0.07, 0.80, 0.10, turn=35)
    pail(k, b, 0.15, 0.27, vec(0.030, 0.034, 0.034), OLD * 0.9, 0.0, rope=False)
    bent(k, [g.at(0.07, 1.14, 0.10), g.at(0.085, 1.11, 0.10), g.at(0.07, 1.085, 0.10), g.at(0.055, 1.10, 0.10)], 0.006, STEEL)


def cope(k, f, g, col, arc, rings, R1):
    """A stone of the brim: its outside, its top that ropes have worn, and its inside."""
    run = np.cumsum([0, *np.hypot(*np.diff(np.array(rings), axis=0).T)])
    uv = np.stack(np.broadcast_arrays(arc[None] * R1, run[:, None]), -1)
    m = (arc[0] + arc[-1]) / 2
    for lo, hi, out in ((0, 4, (cos(m), 0, sin(m))), (3, 5, (0, 1, 0)), (4, 7, (-cos(m), 0.2, -sin(m)))):
        sheet(k, "stone", f, g[lo:hi], col[lo:hi], out=out, uv=uv[lo:hi])
    for j, s in ((0, -1), (-1, 1)):
        ready(k, k.stone)
        k.stone.face([f.at(*g[i, j]) for i in range(len(rings))], f.way(-sin(arc[j]) * s, 0, cos(arc[j]) * s), [(rings[i][0], rings[i][1]) for i in range(len(rings))], None, [col[2, j] * 0.4 * _share("stone")] * len(rings))


def water(r):
    """The launder from the well to the copper, its box, and the stone trough by the eastern wall with the pails."""
    k, x_ = r.k, r.k.r
    H = HOUSE
    clear = vec(0.060, 0.066, 0.062)
    a, b = H.at(6.02, 1.37, 0.80), H.at(2.18, 1.285, 1.13)
    trough(k, a, b, 0.17, 0.12, vec(0.110, 0.080, 0.052), clear)
    # The box that one empties the pail into.
    f = place(6.22, 1.33, 0.80, 0)
    for s in (-1, 1):
        beam(k, f.at(-0.26, 0.13, s * 0.19), f.at(0.26, 0.13, s * 0.19), 0.028, 0.26, WET * 1.9, chip=0.006)
    beam(k, f.at(0.25, 0.13, -0.18), f.at(0.25, 0.13, 0.18), 0.028, 0.25, WET * 1.7, chip=0.006)
    beam(k, f.at(-0.25, 0.20, -0.18), f.at(-0.25, 0.20, 0.18), 0.026, 0.11, WET * 1.7, chip=0.006)
    k.plain(k.oak, f, (-0.25, 0.25), (0.0, 0.03), (-0.18, 0.18), C("oak", WET), skip="")
    sheet(k, "clay", f, [[(x, 0.085 + 0.002 * sin(9 * x + 5 * z), z) for x in np.linspace(-0.24, 0.24, 6)] for z in np.linspace(-0.175, 0.175, 5)], clear, out=(0, 1, 0))
    # It rests on brackets in the wall, and one leg where that is too far.
    way = lambda u: 0.80 + (6.02 - u) / 3.84 * 0.33
    high = lambda u: 1.37 - (6.02 - u) / 3.84 * 0.085
    for u in (5.55, 4.45, 3.05):
        y, v = high(u) - 0.04, way(u)
        beam(k, H.at(u, y, 0.45), H.at(u, y, v + 0.16), 0.07, 0.06, WET * 1.6, chip=0.008)
        beam(k, H.at(u, y - 0.42, 0.46), H.at(u, y - 0.03, v + 0.02), 0.05, 0.06, WET * 1.4, up=H.x, chip=0.006, ends=False)
    for e in (-0.14, 0.14):
        beam(k, H.at(6.24 + e, -0.01, 0.66), H.at(6.24 + e, 1.33, 0.70), 0.06, 0.06, WET * 1.5, up=H.x, chip=0.008)
        beam(k, H.at(6.24 + e, -0.01, 1.02), H.at(6.24 + e, 1.33, 0.92), 0.06, 0.06, WET * 1.5, up=H.x, chip=0.008)
    k.solid(H, (6.02, 6.48), (0.45, 1.05), (0, 1.55))
    # A few drops run off its end.
    for j, y in enumerate((1.262, 1.235, 1.20)):
        k.pole(H.at(2.165, y, 1.145), H.at(2.163, y - 0.022, 1.147), 0.005, vec(0.20, 0.21, 0.20), k.clay, 4, 0.5)
    stone_trough(r)


def stone_trough(r):
    k = r.k
    f = place(8.86, 0, 3.52, -90)  # X runs to the south along the wall, and Z into the room.
    a, deep, high = 0.66, 0.56, 0.56
    col = vec(0.140, 0.128, 0.105)
    n = 9
    xs = np.linspace(-a, a, n)

    def rough(g, seed):
        g = np.array(g, float)
        return g + (0.010 * lumps(g, seed, 0.16))[..., None] * (0.3, 0.6, 1)

    paint = lambda g: blend(col * (1 + 0.2 * lumps(g, 97, 0.12))[..., None], vec(0.040, 0.050, 0.025), soft(0.7 - g[..., 1] * 1.6 + 0.7 * lumps(g + 3, 98, 0.16)) * 0.8)
    z0, z1, t = 0.0, 0.03 + deep, 0.085
    face = rough([[(x, y, z1 + 0.012 * (1 - y / high)) for x in xs] for y in (-0.02, 0.18, 0.36, high - 0.025, high + 0.004)], 99)
    face[-1, :, 2] -= 0.016
    sheet(k, "stone", f, face, paint(face), out=(0, 0, 1))
    for s in (-1, 1):
        g = rough([[(s * a, y, z) for z in np.linspace(z0, z1, 4)] for y in (-0.02, 0.18, 0.36, high + 0.002)], 99)
        sheet(k, "stone", f, g, paint(g), out=(s, 0, 0))
    b = a - t
    top = lambda x0, x1, za, zb: sheet(k, "stone", f, np.array([[(x, high + 0.004 * lump((x, z, 0), 5, 0.1), z) for x in np.linspace(x0, x1, max(2, round((x1 - x0) / 0.16) + 1))] for z in np.linspace(za, zb, 3)]), col * 1.1, out=(0, 1, 0))
    top(-a, a, z1 - t, z1 + 0.002)
    top(-a, a, z0, z0 + t)
    for s in (-1, 1):
        top(*sorted((s * b, s * a)), z0 + t, z1 - t)
    w = high - 0.13
    for za, zb, xa, xb, out in ((z1 - t, z1 - t, -b, b, (0, 0, -1)), (z0 + t, z0 + t, -b, b, (0, 0, 1)), (z0 + t, z1 - t, -b, -b, (1, 0, 0)), (z0 + t, z1 - t, b, b, (-1, 0, 0))):
        sheet(k, "stone", f, [[(xa + (xb - xa) * e, y, za + (zb - za) * e) for e in np.linspace(0, 1, 5)] for y in (high, w, w - 0.10)], np.array([col * 0.7, vec(0.035, 0.040, 0.024), vec(0.022, 0.025, 0.016)]), out=out)
    X, Z = np.meshgrid(np.linspace(-b, b, 24), np.linspace(z0 + t, z1 - t, 9))
    g = np.stack([X, w + 0 * X, Z], -1)
    near_ = soft(1 - np.minimum(b - np.abs(X), np.minimum(Z - z0 - t, z1 - t - Z)) / 0.07)
    c, normals = mirror(f, g, vec(0.011, 0.0115, 0.0085) * (1 + 1.3 * near_)[..., None], (6.3, 4.4), None, 5, 0.016, 0.13, None, 0.62, 0.30)
    sheet(k, "clay", f, g, c, out=(0, 1, 0), normals=normals)
    u0, u1, v0, v1 = 8.86 - z1 + t + 0.008, 8.86 - z0 - t - 0.008, 3.52 - b + 0.008, 3.52 + b - 0.008
    window_in(k, w + 0.0012, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], (*EYES, (7.4, 4.4), (7.3, 2.7), (7.6, 3.6), (6.9, 3.6)), 0.7, 2)
    glimmer(k, w, lambda u, v: 8.86 - z1 + t + 0.02 < u < 8.86 - z0 - t - 0.02 and abs(v - 3.52) < b - 0.02, 0.30)
    # Along the stone the water stands up a little, and there it shines.
    for za, xa, xb in ((z0 + t + 0.003, -b, b), (z1 - t - 0.003, -b, b)):
        xs_ = np.linspace(xa, xb, 15)
        film(k, f, np.array([np.stack([xs_, 0 * xs_ + w + 0.0015, 0 * xs_ + za + e], -1) for e in (-0.004, 0, 0.004)]), np.array([0, 0.055, 0])[:, None] * np.clip(0.3 + 1.2 * lumps(np.stack([xs_, 0 * xs_, 0 * xs_ + za], -1), 211, 0.16), 0, 1.3), 3, 0.3)
    k.solid(f, (-a, a), (0, z1), (0, high))
    # Pails turned over on a board above it, a dipper on its nail, and the yokes.
    beam(k, f.at(-0.72, 1.42, 0.14), f.at(0.66, 1.42, 0.14), 0.26, 0.035, DRY * 0.9, chip=0.008, cut=0.4)
    for x in (-0.50, 0.46):
        beam(k, f.at(x, 1.16, 0.0), f.at(x, 1.42, 0.22), 0.045, 0.05, DRY * 0.6, up=f.x, chip=0.004, ends=False)
    for x, tone in ((-0.48, DRY), (-0.12, OLD)):
        over = f.on(x, 1.44 + 0.27, 0.15, turn=30 * x, pitch=180)
        vat(k, over, [(0.118, 0), (0.132, 0.13), (0.146, 0.27)], 11, tone, (0.05, 0.215), "withy", 0.018, None, 0.022, n=14)
        spun(k, "oak", over, [(0.118, 0.004), (0.0, 0.004)], tone * 0.8, 11)
    jug(k, f.on(0.24, 1.437, 0.14, turn=40), 0.085, 0.24, vec(0.19, 0.085, 0.040))
    k.bowl(f.on(0.48, 1.437, 0.14), 0.11, 0.065, vec(0.17, 0.10, 0.055))


def yoke(k, f):
    """It hangs on two pegs: a bow for the shoulders, with a cord and a hook at each end."""
    xs = np.linspace(-0.46, 0.46, 13)
    bow = 0.07 * (1 - (xs / 0.46) ** 2) * 1.0
    half = 0.030 + 0.030 * np.exp(-((xs / 0.16) ** 2))
    a = np.linspace(0, 2 * pi, 9)
    g = np.array([[(x, b + h * sin(t), 0.055 + 0.026 * cos(t)) for t in a] for x, b, h in zip(xs, bow, half)])
    sheet(k, "oak", f, g, vec(0.20, 0.135, 0.080), loop=True, uv=np.stack(np.broadcast_arrays(a[None] * 0.04, xs[:, None]), -1))
    for s in (-1, 1):
        cord(k, [f.at(s * 0.43, 0.0, 0.055), f.at(s * 0.435, -0.30, 0.050)], 0.007)
        bent(k, [f.at(s * 0.435, -0.30, 0.05), f.at(s * 0.437, -0.36, 0.05), f.at(s * 0.45, -0.385, 0.05), f.at(s * 0.47, -0.37, 0.05), f.at(s * 0.472, -0.345, 0.05)], 0.006, RUST * 1.3)
        rod(k, f.at(s * 0.2, 0.0, -0.01), f.at(s * 0.2, 0.03, 0.10), 0.011, DRY, 6)


# ------------------------------------------------------------------------------------------------- casks, malt and wood
def stillage(r):
    """Casks two high along the southern wall. Those below are on a bed of timber, those above on two battens with wedges."""
    k, x_ = r.k, r.k.r
    H = HOUSE
    f = place(0, 0, 8.86, 180)  # X runs to the west; Z to the north, into the room.
    at = lambda u, y: place(u, y, 8.88, 180)
    lo, hi = 2.15, 6.30
    for v in (9.02, 9.58):
        beam(k, H.at(lo - 0.12, 0.17, v), H.at(hi + 0.12, 0.17, v), 0.15, 0.17, WET * 1.15, chip=0.018, cut=0.5)
        for u in (lo + 0.1, 4.2, hi - 0.1):
            k.block(H, (u - 0.13, u + 0.13), (-0.03, 0.09), (v - 0.10, v + 0.10), C("stone", vec(0.085, 0.074, 0.058)), 0.018)
    sizes = (0.305, 0.262, 0.312, 0.290, 0.285, 0.250)
    u, spots = lo, []
    for j, R in enumerate(sizes):
        u += R + 0.03
        spots.append((u, 0.245 + R * 0.995, R))
        u += R + 0.03
    tones = (OLD, vec(0.11, 0.082, 0.056), DRY * 0.9, OLD * 0.85, vec(0.125, 0.085, 0.052), OLD * 1.1)
    base = max(y + R for _, y, R in spots)
    for j, (u, y, R) in enumerate(spots):
        if j == 3:  # It was drunk last week, and its bed is empty.
            continue
        cask(k, place(u, y, 8.88 + (0, 0.03, -0.02, 0, 0.05, 0.01)[j], 180 + (1.5, -3, 2, 0, -5, 3)[j]).on(0, 0, 0, roll=x_.uniform(-16, 16)), R, 0.84, tones[j], 4 if j != 2 else 2, 20, ("withy", "withy", "iron", "withy", "withy", "iron")[j], mark=(3, 0, 5, 0, 4, 2)[j], tap=j in (1, 4), stain=0.25)
        for s in (-1, 1):
            for v in (9.02, 9.58):
                if base - y - R > 0.02:
                    beam(k, H.at(u + s * 0.01, (base + y + R) / 2, v - 0.04), H.at(u + s * 0.01, (base + y + R) / 2, v + 0.05), 0.11, base - y - R + 0.03, DRY * 0.8, chip=0.005)
                beam(k, H.at(u + s * 0.20, 0.265, v - 0.05), H.at(u + s * 0.20, 0.265, v + 0.06), 0.09, 0.045, DRY, chip=0.006)
    base = max(y + R for _, y, R in spots)
    for v in (9.06, 9.56):
        beam(k, H.at(lo + 0.20, base + 0.025, v), H.at(hi - 0.55, base + 0.030, v), 0.10, 0.055, DRY * 0.7, chip=0.010, cut=0.5)
    u = lo + 0.42
    for j, R in enumerate((0.255, 0.27, 0.25, 0.265)):
        u += R + 0.03
        if j != 2:
            cask(k, place(u, base + 0.05 + R, 8.90 + 0.01 * j, 180), R, 0.76, (DRY, vec(0.125, 0.090, 0.060), 0, OLD * 0.95)[j], (4, 2, 0, 4)[j], 19, ("withy", "iron", "", "withy")[j], mark=(0, 3, 0, 1)[j])
        else:
            # One has gone upstairs. Its place has the funnel and a mallet.
            g = place(u, base + 0.055, 9.16, 30)
            funnel(k, g)
            rod(k, H.at(u - 0.20, base + 0.095, 9.02), H.at(u + 0.12, base + 0.075, 9.12), 0.013, DRY * 1.3, 6)
            k.beam(H.at(u - 0.21, base + 0.095, 9.08), H.at(u - 0.17, base + 0.095, 8.95), 0.075, 0.075, C("oak", DRY * 0.9), chip=0.010)
        u += R + 0.03
    k.solid(H, (lo - 0.1, hi + 0.1), (8.88, 9.80), (0, base + 0.55))
    # What drips from the taps.
    for j in (1, 4):
        u, y, R = spots[j]
        g = place(u, 0.0, 8.62)
        if j == 1:
            vat(k, g, [(0.15, 0), (0.17, 0.16)], 12, DRY, (0.04, 0.125), "withy", 0.018, 0.08, 0.022, n=14)
            liquor(k, g, 0.155, 0.085, WORT * 1.6, 14, 3, foam=0.04, rafts=3, size=0.022)
        else:
            jug(k, g.on(0, 0.002, 0.02, turn=70), 0.10, 0.28, vec(0.16, 0.085, 0.045))
            stand(k, about(u, 8.64, 0.075, 10), True, 0.10, 0.25)
    return spots


def funnel(k, f):
    """A tun-dish: a shallow tub with a pipe in its bottom, which lies on its side."""
    g = f.on(0, 0.115, 0, pitch=82)
    vat(k, g, [(0.075, -0.05), (0.105, 0.05), (0.13, 0.12)], 11, DRY, (0.0, 0.085), "withy", 0.014, 0.02, 0.02, n=13)
    pool(k, "clay", g, 0.094, 0.018, lambda x, z: np.broadcast_to(DRY * 0.22, (*x.shape, 3)), 0.0, 12, 2)
    rod(k, g.at(0, -0.05, 0), g.at(0, -0.19, 0), 0.022, vec(0.10, 0.09, 0.08), 8, 0.7, m=k.clay)


def standing_cask(r):
    """One that is being filled, with the funnel in its bung, a pail beside it, and the mop that wipes it."""
    k = r.k
    f = place(6.95, 0, 7.05, 25)
    g = f.on(0, 0.32, -0.42)
    return f


def malt(r):
    """Sacks on a floor of boards, off the wet, and the quern that the malt goes through."""
    k, x_ = r.k, r.k.r
    H = HOUSE
    for j in range(5):
        u = 7.56 + 0.26 * j
        beam(k, H.at(u, 0.105, 6.69 - x_.uniform(0, 0.02)), H.at(u, 0.105, 9.72), 0.25, 0.03, DRY * x_.uniform(0.75, 1.1), chip=0.006, cut=0.5)
    beam(k, H.at(7.445, 0.044, 6.71), H.at(7.445, 0.046, 9.74), 0.028, 0.088, DRY * 0.62, chip=0.010, cut=0.5)
    beam(k, H.at(7.45, 0.044, 6.725), H.at(8.76, 0.045, 6.725), 0.028, 0.088, DRY * 0.9, chip=0.010, cut=0.5)
    for v in (6.84, 8.2, 9.6):
        beam(k, H.at(7.47, 0.045, v), H.at(8.74, 0.045, v), 0.10, 0.09, WET * 1.5)
    y = 0.122
    # Those that stand, along the wall, and some that lie before and on them.
    for u, v, t, h, lean, p in ((8.56, 7.04, -88, 0.84, (0.10, -0.10), True), (8.55, 7.54, -108, 0.60, (-0.16, -0.05), True), (8.54, 8.06, -84, 0.80, (0.07, -0.10), True), (8.56, 8.58, -74, 0.55, (0.15, -0.12), False), (8.55, 9.14, -80, 0.82, (-0.10, -0.08), False),
                                (8.06, 9.34, 155, 0.72, (0.12, -0.08), True), (8.05, 8.72, -58, 0.63, (0.14, -0.05), False)):
        sack(k, place(u, y, v, t), h, 0.255, 0.20, lean=lean, patch=p, slump=x_.uniform(0, 0.5))
    lying(k, place(8.02, y, 7.28, 100), 0.80, 0.46, 0.25, press=0.03)
    lying(k, place(8.06, y, 7.98, 84), 0.78, 0.46, 0.24, press=0.02)
    lying(k, place(8.05, y + 0.215, 7.62, 96), 0.80, 0.45, 0.25, SACK * 0.9)
    open_sack(k, place(7.72, 0.0 + y, 8.98, 30), 0.50)
    k.solid(H, (7.42, 8.86), (6.72, 9.75), (0, 0.75))
    # A bushel with its iron, a scoop in the open sack, and what the mice will have.
    b = place(6.98, 0, 7.62, 15)
    vat(k, b, [(0.20, 0), (0.20, 0.24)], 14, DRY * 1.1, (0.03, 0.215), "iron", 0.016, 0.10, 0.030, n=16, new=0.0)
    pool(k, "bhmalt", b, 0.19, 0.15, lambda x, z: np.broadcast_to(MALT, (*x.shape, 3)), 0.02, 16, 4, 0.09, 0.04)
    iron(k, b.at(-0.19, 0.236, 0.02), b.at(0.19, 0.236, 0.02), 0.022, 0.010)
    k.drum(b, 0.22, (0, 0.26))
    s = place(7.72, 0.62, 8.98, 0)
    scoop(k, s.on(0.02, 0.02, 0.02, turn=120, pitch=28))
    spilt(k, 7.10, 8.15, 0.55, 90, 0.004)
    spilt(k, 7.3, 9.1, 0.35, 50, 0.004)
    quern(r)


def scoop(k, f, colour=vec(0.22, 0.15, 0.085)):
    a = np.linspace(0.12 * pi, 0.88 * pi, 8)
    g = np.array([[(0.055 * w * cos(t), -0.055 * w * sin(t) + 0.02, z) for t in a] for z, w in ((0.0, 0.75), (0.05, 1.0), (0.15, 1.05), (0.20, 0.95))])
    sheet(k, "oak", f, g, colour * 0.7, out=(0, 1, 0))
    sheet(k, "oak", f, g - (0, 0.006, 0), colour, out=(0, -1, 0))
    rod(k, f.at(0, 0.0, 0.0), f.at(0, 0.03, -0.17), 0.012, colour, 7, 0.9)


def spilt(k, u, v, reach, count, y, colour=MALT):
    """Corns on the floor, in little drifts."""
    r, m = k.r, k.clay
    for _ in range(count):
        a, d = r.uniform(0, 2 * pi), reach * r.random() ** 1.1
        p, t, s = vec(u + d * cos(a), 0, v + d * sin(a)), r.uniform(0, pi), r.uniform(0.005, 0.0085)
        x, z = vec(cos(t), 0, sin(t)) * s, vec(-sin(t), 0, cos(t)) * s * 0.42
        m.brush = colour * r.uniform(0.6, 1.5)
        top = p + UP * (y + 0.004)
        for e in (-1, 1):
            m.face([HOUSE.at(*q) for q in (p - x + UP * y, top + z * 0, p + x + UP * y, p + z * 2 * e + UP * y)], UP + e * unit(z) * 0.5, [(0, 0)] * 4)


def quern(r):
    """Two stones in a box on legs. One goes about, by a staff whose other end is in a beam overhead."""
    k, x_ = r.k, r.k.r
    u, v = 6.98, 9.14
    f = place(u, 0, v, 8)
    for a in (-1, 1):
        for b in (-1, 1):
            beam(k, f.at(a * 0.36, -0.01, b * 0.36), f.at(a * 0.33, 0.66, b * 0.33), 0.085, 0.085, DRY * 0.75, up=f.x, chip=0.010, cut=0.5)
        beam(k, f.at(a * 0.345, 0.26, -0.303), f.at(a * 0.345, 0.26, 0.303), 0.05, 0.075, DRY * 0.9)
        beam(k, f.at(-0.40, 0.72, a * 0.36), f.at(0.40, 0.72, a * 0.36), 0.045, 0.17, DRY * x_.uniform(0.8, 1.1), chip=0.008, cut=0.4)
        beam(k, f.at(a * 0.38, 0.72, -0.36), f.at(a * 0.38, 0.72, 0.36), 0.045, 0.16, DRY * x_.uniform(0.8, 1.1), chip=0.008, cut=0.4)
    k.plain(k.oak, f, (-0.37, 0.37), (0.64, 0.665), (-0.35, 0.35), C("oak", DRY * 0.8), skip="d")
    grit, flour = vec(0.20, 0.185, 0.16), vec(0.46, 0.36, 0.215)
    dust = lambda g: blend(grit * (1 + 0.25 * lumps(g, 101, 0.05))[..., None], flour, soft(0.20 + 1.1 * lumps(g + 3, 102, 0.11)) * 0.65)
    n = 26
    a = np.linspace(0, 2 * pi, n + 1)

    def round_(rings, seed):
        g = np.array([turned(q * np.ones(n + 1), y, a) for q, y in rings])
        g[..., 1] += 0.0015 * lumps(g + seed, 103, 0.08)
        g[:, -1] = g[:, 0]
        c = dust(g + seed)
        c[:, -1] = c[:, 0]
        if len(rings) > 5:  # Its side and its top, each with a picture that is not drawn out.
            sheet(k, "stone", f, g[:4], c[:4], loop=True, uv=np.stack(np.broadcast_arrays(a[None] * 0.3, g[:4, :, 1]), -1) * 2.3)
            sheet(k, "stone", f, g[3:], c[3:], out=(0, 1, 0), loop=True, uv=g[3:][..., (0, 2)] * 2.3)
        else:
            sheet(k, "stone", f, g, c, loop=True, uv=np.stack(np.broadcast_arrays(a[None] * 0.3, g[..., 1]), -1) * 2.3)

    round_([(0.30, 0.66), (0.315, 0.68), (0.315, 0.77), (0.305, 0.782), (0.27, 0.784)], 0)
    round_([(0.285, 0.79), (0.298, 0.80), (0.298, 0.885), (0.285, 0.90), (0.18, 0.908), (0.085, 0.902), (0.06, 0.87), (0.055, 0.80)], 9)
    # What has fallen between the stones and the box.
    g = np.array([turned(q * (1 + 0.03 * np.sin(5 * a)), y, a) for q, y in ((0.31, 0.735), (0.345, 0.715), (0.40, 0.69))])
    g[:, :, 0], g[:, :, 2] = np.clip(g[:, :, 0], -0.355, 0.355), np.clip(g[:, :, 2], -0.335, 0.335)
    sheet(k, "bhmalt", f, g, vec(0.44, 0.33, 0.185), out=(0, 1, 0), uv=g[..., (0, 2)], loop=True)
    pool(k, "bhmalt", f, 0.060, 0.838, lambda x, z: np.broadcast_to(MALT * 0.5, (*x.shape, 3)), 0.004, 10, 2)
    iron(k, f.at(-0.062, 0.893, 0.006), f.at(0.062, 0.893, -0.004), 0.022, 0.008, RUST * 1.2, chip=0)
    p, q = f.at(0.22, 0.90, 0.02), HOUSE.at(u - 0.05, 2.62, v + 0.02)
    rod(k, p, q, 0.018, vec(0.23, 0.155, 0.088), 8, 0.85)
    spun(k, "forged", f.on(0.22, 0.90, 0.02), [(0.03, 0.0), (0.034, 0.012), (0.022, 0.03)], RUST, 9)
    beam(k, HOUSE.at(u - 0.05, 2.63, v - 0.35), HOUSE.at(u - 0.05, 2.63, 9.80), 0.12, 0.05, vec(0.075, 0.052, 0.034), cut=0.5)
    for d in (-0.28, 0.45):
        beam(k, HOUSE.at(u - 0.05, 2.63, v + d), HOUSE.at(u - 0.05, 3.25, v + d), 0.06, 0.06, vec(0.060, 0.042, 0.028), up=HOUSE.x)
    k.solid(f, (-0.40, 0.40), (-0.38, 0.38), (0, 0.9))
    # A spout of wood into a tub.
    g = f.on(-0.38, 0.66, 0.0, turn=-90)
    trough(k, g.at(0, 0.015, -0.03), g.at(0, -0.06, 0.20), 0.10, 0.06, DRY, None, thick=0.014)
    line = np.array([[(x, 0.026 - 0.075 * (q + 0.03) / 0.23 + 0.006 * (1 - abs(x) / 0.05), q) for x in (-0.046, 0.0, 0.046)] for q in (0.035, 0.09, 0.15, 0.198)])
    sheet(k, "bhmalt", g, line, MALT * 1.1, out=(0, 1, 0), uv=line[..., (0, 2)])
    t = f.on(-0.66, 0, 0.0)
    vat(k, t, [(0.20, 0), (0.215, 0.2), (0.235, 0.40)], 14, DRY * 0.95, (0.07, 0.31), "withy", 0.022, 0.24, 0.03, n=17)
    pool(k, "bhmalt", t, 0.215, 0.27, lambda x, z: np.broadcast_to(vec(0.42, 0.315, 0.175), (*x.shape, 3)), 0.012, 16, 5, 0.08, 0.075)
    k.drum(t, 0.25, (0, 0.40))


def billet(k, a, b, size, turn, char=False):
    """A split log: its bark on one side, and its heart on the other. `char` is one that has burned for a while."""
    r = k.r
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = unit(b - a)
    x = unit(np.cross(d, UP if abs(d[1]) < 0.9 else HOUSE.x))
    y = np.cross(x, d)
    wide = r.choice([pi * 0.5, pi * 0.75, pi, 2 * pi], p=[0.30, 0.24, 0.26, 0.20])
    n = 9 if wide > 6 else 5
    ang = turn + np.linspace(0, wide, n + 1)
    rim = [(cos(t) * q, sin(t) * q) for t, q in zip(ang, r.uniform(0.93, 1.05, n + 1))]
    whole = wide > 6
    ring = rim[:-1] if whole else [(0.06 * cos(turn + wide / 2), 0.06 * sin(turn + wide / 2)), *rim]
    mid = np.mean(ring, axis=0)
    heart, bark = SPLIT * r.uniform(0.55, 1.05) * (1 + vec(0.08, 0, -0.1) * r.uniform(-1, 1)), BARK * r.uniform(0.7, 1.7)
    if char:
        heart, bark = vec(0.010, 0.007, 0.006), vec(0.006, 0.005, 0.0045)
    m = k.oak
    long = float(np.linalg.norm(b - a))
    at = lambda p, e, s=1.0: e + (x * (p[0] - mid[0]) + y * (p[1] - mid[1])) * size * s
    ready(k, m)
    for i in range(len(ring)):
        j = (i + 1) % len(ring)
        cut = not whole and (i == 0 or j == 0)
        way = x * ((ring[i][0] + ring[j][0]) / 2 - mid[0]) + y * ((ring[i][1] + ring[j][1]) / 2 - mid[1])
        c = C("oak", heart if cut else bark)
        m.face([at(ring[i], a), at(ring[j], a), at(ring[j], b, 0.92), at(ring[i], b, 0.92)], way, [(i * 0.07, 0), (i * 0.07 + 0.07, 0), (i * 0.07 + 0.07, -long), (i * 0.07, -long)], None, [c, c, c * 0.9, c * 0.9])
    # Its end: bark round it, pale sapwood, rings towards a dark heart, and a crack.
    step = [(1.0, bark * 0.9), (0.90, heart * 1.25), (0.55, heart * 0.92), (0.0, heart * 0.62)]
    if char:
        step = [(1.0, vec(0.008, 0.006, 0.005)), (0.90, vec(0.030, 0.026, 0.023)), (0.55, vec(0.008, 0.006, 0.005)), (0.0, vec(0.005, 0.004, 0.0035))]
    for e, way, s in ((a, -d, 1.0),) + (((b, d, 0.92),) if char else ()):
        pith = np.zeros(2)
        for (q0, c0), (q1, c1) in zip(step, step[1:]):
            for i in range(len(ring)):
                j = (i + 1) % len(ring)
                p, q = np.array(ring[i]), np.array(ring[j])
                skin = lambda w, c, t: C("oak", c if (t > 0.95 and (whole or w not in (0,))) or t <= 0.95 else heart)
                pts = [pith + (p - pith) * q0, pith + (q - pith) * q0, pith + (q - pith) * q1, pith + (p - pith) * q1]
                if not whole and (i == 0 or j == 0) and q0 == 1.0:
                    c_ = [C("oak", heart)] * 2
                else:
                    c_ = [C("oak", c0)] * 2
                if q1 == 0.0:
                    pts, cs = pts[:3], [*c_, C("oak", c1)]
                else:
                    cs = [*c_, C("oak", c1), C("oak", c1)]
                m.face([at(w, e, s) for w in pts], way, [(w[0] * size * 0.6, w[1] * size * 0.25) for w in pts], None, cs)


def logs(k, f, x0, x1, top, back, front):
    """A stack of split wood seen from its ends. Each is what was left between its neighbours, so that they lie as they are laid."""
    r = k.r
    spots, y, row = [], 0.045, 0
    while y < 1.25:
        x = x0 - 0.16 + 0.06 * (row % 2)
        while x < x1 + 0.2:
            spots.append((x + r.uniform(-0.026, 0.026), y + r.uniform(-0.020, 0.020)))
            x += r.choice([0.075, 0.105, 0.135, 0.165]) * r.uniform(0.9, 1.1)
        y += r.uniform(0.080, 0.118)
        row += 1
    spots += [(x, -0.045) for x in np.linspace(x0 - 0.1, x1 + 0.1, 24)]
    spots = np.array(spots)
    for i, c in enumerate(spots):
        if c[1] < 0 or not x0 + 0.03 < c[0] < x1 - 0.03 or c[1] > top(c[0]) - 0.03:
            continue
        ring = [c + d for d in (vec(-0.1, -0.1), vec(0.1, -0.1), vec(0.1, 0.1), vec(-0.1, 0.1))]
        gap = r.uniform(0.002, 0.009)
        for j in np.nonzero(np.hypot(*(spots - c).T) < 0.26)[0]:
            if j == i:
                continue
            way = unit(spots[j] - c)
            far = np.linalg.norm(spots[j] - c) / 2 - gap
            new = []
            for p, q in zip(ring, ring[1:] + ring[:1]):
                h0, h1 = (p - c) @ way - far, (q - c) @ way - far
                if h0 <= 0:
                    new.append(p)
                if (h0 <= 0) != (h1 <= 0):
                    new.append(p + (q - p) * h0 / (h0 - h1))
            ring = new
        whole = r.random() < 0.36
        parts = [ring]
        if not whole and r.random() < 0.42:  # Two thin ones in the place of one.
            mid, t = sum(ring) / len(ring), r.uniform(0, pi)
            way = vec(cos(t), sin(t))
            parts = []
            for sgn in (-1, 1):
                new = []
                for p, q in zip(ring, ring[1:] + ring[:1]):
                    h0, h1 = ((e - mid) @ way * sgn + 0.0022 for e in (p, q))
                    if h0 <= 0:
                        new.append(p)
                    if (h0 <= 0) != (h1 <= 0):
                        new.append(p + (q - p) * h0 / (h0 - h1))
                parts.append(new)
        for ring in parts:
            log(k, f, ring, back, front, whole)


def log(k, f, ring, back, front, whole):
    """One of them: bark on its round side, and its end with rings towards the heart."""
    r = k.r
    # No corner is sharp, and no side shorter than a thumb.
    ring = [p for p, q in zip(ring, ring[1:] + ring[:1]) if np.linalg.norm(p - q) > 0.010]
    if len(ring) < 3:
        return
    if True:
        mid = sum(ring) / len(ring)
        turn = r.uniform(0, 2 * pi)
        way = vec(cos(turn), sin(turn))
        if whole:
            size = np.mean([np.linalg.norm(p - mid) for p in ring]) * 0.97
            far = lambda d: min([size] + [((p - mid) @ nrm) / (d @ nrm) for p, q in zip(ring, ring[1:] + ring[:1]) for nrm in [unit(vec(q[1] - p[1], p[0] - q[0]))] if d @ nrm > 1e-6])
            ring = [mid + d * far(d) for t in np.linspace(0, 2 * pi, 9)[:-1] for d in [vec(cos(t), sin(t))]]
        n = len(ring)
        nrm = [unit(vec(ring[(j + 1) % n][1] - ring[j][1], ring[j][0] - ring[(j + 1) % n][0])) for j in range(n)]
        nrm = [d if d @ ((ring[j] + ring[(j + 1) % n]) / 2 - mid) > 0 else -d for j, d in enumerate(nrm)]
        bark = [whole or d @ way > 0.45 for d in nrm]
        pith = mid if whole else min(ring, key=lambda p: (p - mid) @ way) * 0.8 + mid * 0.2
        heart = SPLIT * r.uniform(0.50, 1.10) * (1 + vec(0.08, 0, -0.10) * r.uniform(-1, 1))
        if r.random() < 0.3:
            heart = blend(heart, vec(0.16, 0.14, 0.115), 0.6)  # Grey: it has lain out a winter.
        skin = BARK * r.uniform(0.7, 1.9)
        z = front + r.uniform(-0.11, 0.045)
        tilt = r.uniform(-0.16, 0.16, 2)
        at = lambda p, d=0.0: f.at(*p, z + (p - mid) @ tilt - d)
        ready(k, k.oak)
        for j in range(n):
            p, q = ring[j], ring[(j + 1) % n]
            t = C("oak", skin if bark[j] else heart * 0.75)
            long = z - back
            k.oak.face([at(p), at(q), f.at(*(mid + (q - mid) * 0.9), back), f.at(*(mid + (p - mid) * 0.9), back)], f.way(*nrm[j], 0), [(p[0] * 3, 0), (p[0] * 3 + 0.06, 0), (p[0] * 3 + 0.06, long), (p[0] * 3, long)], None, [t, t, t * 0.35, t * 0.35])
        ready(k, k.stone)
        grain = C("stone", heart)
        line = C("stone", skin * 1.1)
        for j in range(n):
            p, q = ring[j], ring[(j + 1) % n]
            e = [line if bark[j] else grain * 1.05] * 2
            pp, qq = pith + (p - pith) * 0.88, pith + (q - pith) * 0.88
            a, b = pith + (p - pith) * 0.45, pith + (q - pith) * 0.45
            t0, t1 = r.uniform(0.88, 1.12), 0.78
            if np.linalg.norm(p - pith) + np.linalg.norm(q - pith) > 0.02:
                k.stone.face([at(p), at(q), at(qq), at(pp)], f.z, [*(vec(x[0], -x[1]) for x in (p, q, qq, pp))], None, [*e, grain * 1.25, grain * 1.25])
                k.stone.face([at(pp), at(qq), at(b), at(a)], f.z, [*(vec(x[0], -x[1]) for x in (pp, qq, b, a))], None, [grain * 1.15 * t0, grain * 1.15 * t0, grain * t1, grain * t1])
                k.stone.face([at(a), at(b), at(pith)], f.z, [*(vec(x[0], -x[1]) for x in (a, b, pith))], None, [grain * t1, grain * t1, grain * 0.55])
        if r.random() < 0.7:  # It has cracked as it dried.
            p = max(ring, key=lambda p: np.linalg.norm(p - pith) * r.uniform(0.7, 1))
            d = unit(p - pith)
            s = vec(-d[1], d[0]) * 0.0022
            e = pith + (p - pith) * 0.92
            ready(k, k.clay)
            k.clay.face([at(pith, -0.0012), at(e - s, -0.0012), at(e + s, -0.0012)], f.z, [(0, 0)] * 3, None, [vec(0.016, 0.011, 0.008)] * 3)


def wood(r):
    """Split logs under the launder, and faggots and an axe by them."""
    k, x_ = r.k, r.k.r
    H = HOUSE
    lo, hi = 3.08, 5.02
    top = lambda u: 0.95 - 1.1 * max(0, u - (hi - 0.52)) - 0.10 * (0.5 + 0.5 * sin(u * 7))
    logs(k, H, lo + 0.02, hi - 0.02, top, 0.47, 0.98)
    k.solid(H, (lo, hi), (0.45, 1.02), (0, 1.0))
    for u in (lo - 0.01, hi + 0.01):
        beam(k, H.at(u, 0, 0.92), H.at(u, 1.06 if u < 4 else 0.75, 0.93), 0.05, 0.05, DRY * 0.7)
    for j in range(9):
        a, b = x_.uniform(3.2, 4.6), x_.uniform(1.16, 1.42)
        t = x_.uniform(0, pi)
        d = vec(cos(t), 0, sin(t)) * x_.uniform(0.02, 0.05)
        k.beam(H.at(a - d[0], 0.008, b - d[2]), H.at(a + d[0], 0.012, b + d[2]), 0.020, 0.008, C("oak", SPLIT * x_.uniform(0.6, 1.1)), chip=0)
    # The axe in its block.
    f = place(4.62, 0, 1.52, 30)
    spun(k, "oak", f, [(0.21, 0), (0.195, 0.06), (0.19, 0.36), (0.185, 0.375)], BARK * 1.2, 14, rough=0.07)
    x, z, walk = disc(10)
    p = np.stack([x * 0.186, 0.374 + 0.006 * lumps(np.stack([x, 0 * x, z], -1), 166, 0.5), z * 0.186], -1)
    tone = SPLIT * (0.52 + 0.16 * np.sin(np.hypot(x + 0.15, z) * 17) + 0.16 * lumps(p, 167, 0.07))[..., None]
    sheet(k, "stone", f, p, blend(tone, BARK, soft((np.hypot(x, z) - 0.9) / 0.1)), out=(0, 1, 0), uv=p[..., (0, 2)])
    for _ in range(9):  # Where the axe has gone in.
        t, q, e, h_ = x_.uniform(0, pi), x_.uniform(0.02, 0.06), *x_.uniform(-0.09, 0.09, 2)
        k.clay.brush = vec(0.030, 0.021, 0.014)
        d_, w_ = vec(cos(t), 0, sin(t)) * q, vec(-sin(t), 0, cos(t)) * 0.0018
        k.clay.face([f.at(*(vec(e, 0.383, h_) + d_)), f.at(*(vec(e, 0.383, h_) + w_)), f.at(*(vec(e, 0.383, h_) - d_)), f.at(*(vec(e, 0.383, h_) - w_))], UP, [(0, 0)] * 4)
    k.drum(f, 0.21, (0, 0.38))
    h = f.on(0.02, 0.37, 0.0, pitch=24)
    rod(k, h.at(0, 0.07, 0.0), h.at(0.0, 0.10, 0.62), 0.016, vec(0.22, 0.15, 0.085), 7, 1.05)
    iron(k, h.at(0, 0.13, 0.03), h.at(0, 0.012, 0.024), 0.022, 0.075, STEEL * 1.8, up=h.z, chip=0.004)


# ------------------------------------------------------------------------------------------------- small things
def bunch(k, p, long=0.42, colour=vec(0.125, 0.130, 0.066), count=46, wide=0.11, stems=9):
    """Herbs tied by their stalks, hung to dry with their heads down."""
    r = k.r
    p = np.asarray(p, float)
    k.pole(p, p - UP * 0.10, 0.004, vec(0.24, 0.18, 0.10), k.clay, 4, 1.0, ends=False)
    o = p - UP * 0.10
    for _ in range(stems):
        a, q = r.uniform(0, 2 * pi), r.uniform(0.1, 1.0)
        tip = o + vec(cos(a) * wide * q, -long * r.uniform(0.75, 1.0), sin(a) * wide * q)
        mid = o + vec(cos(a) * wide * q * 0.18, -long * 0.32, sin(a) * wide * q * 0.18)
        k.pole(o + vec(cos(a), 0, sin(a)) * 0.012 + UP * 0.07, mid, 0.0032, colour * 1.1, k.clay, 3, 0.9, ends=False)
        k.pole(mid, tip, 0.0028, colour * 1.0, k.clay, 3, 0.5, ends=False)
        for _ in range(count // stems):
            t = r.uniform(0.15, 1.05)
            herb(k, mid + (tip - mid) * t, r.uniform(0, 2 * pi), r.uniform(0.035, 0.07), colour, fall=r.uniform(0.5, 1.6))
    k.pole(o + UP * 0.012, o - UP * 0.020, 0.017, vec(0.26, 0.19, 0.11), k.clay, 6, 1.0)


def sieve(k, f, r=0.21, high=0.10):
    """A ring of bent ash with hair-cloth in it, hung on a nail with its face to the room (the Y of the frame)."""
    a = np.linspace(0, 2 * pi, 25)
    sheet(k, "oak", f, [turned(r * np.ones(25), y, a) for y in (0, high)], vec(0.26, 0.18, 0.10), loop=True)
    sheet(k, "oak", f, [turned((r - 0.008) * np.ones(25), y, a) for y in (0, high)], vec(0.20, 0.14, 0.08), loop=True, inside=True)
    sheet(k, "oak", f, [turned(q * np.ones(25), high, a) for q in (r, r - 0.008)], vec(0.26, 0.18, 0.10), out=(0, 1, 0), loop=True)
    pool(k, "sacking", f, r - 0.007, 0.03, lambda x, z: np.broadcast_to(vec(0.16, 0.13, 0.09), (*x.shape, 3)), 0.003, 24, 2)


def broom(k, a, b, colour=vec(0.10, 0.065, 0.038)):
    """Birch twigs on a stick. `a` is where the twigs end."""
    r = k.r
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = unit(b - a)
    x = unit(np.cross(d, UP + vec(0.1, 0, 0.05)))
    z = np.cross(d, x)
    rod(k, a + d * 0.36, b, 0.014, DRY * 1.3, 7, 0.9)
    for _ in range(44):
        t, q = r.uniform(0, 2 * pi), r.random() ** 0.5
        o = x * cos(t) * q + z * sin(t) * q
        k.pole(a + d * 0.47 + o * 0.022, a + o * 0.085 + d * r.uniform(0, 0.10), 0.0036, colour * r.uniform(0.6, 1.5), k.clay, 3, 0.35, ends=False)
    for s in (0.38, 0.45):
        k.pole(a + d * s, a + d * (s + 0.022), 0.029, vec(0.20, 0.14, 0.075), k.clay, 8, 1.0)


def ladle(k, a, b, bowl=0.085, colour=COPPER * 0.8):
    """A long shaft with a bowl of copper at `a`."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = unit(b - a)
    rod(k, a + d * bowl, b, 0.013, DRY * 1.3, 7, 0.9)
    from tools import Frame

    f = Frame()
    f.o = a
    f.y = unit(np.cross(np.cross(d, UP), d) if abs(d[1]) < 0.95 else HOUSE.z)
    f.z = d
    f.x = np.cross(f.y, f.z)
    deep = bowl * 0.68
    shape = [(0.0, 1.0), (0.42, 0.95), (0.74, 0.70), (0.93, 0.32), (1.0, 0.0)]
    a_ = np.linspace(0, 2 * pi, 25)
    spun(k, "copper", f, [(bowl * q, -deep * t) for q, t in shape], DULL * 0.55, 24)
    spun(k, "copper", f, [(bowl, 0.0), (bowl * 1.03, 0.003), (bowl * 0.97, 0.002)], COPPER * 1.15, 24)
    light = 1 + 0.55 * np.sin(a_ + 1.0)
    spun(k, "copper", f, [((bowl - 0.002) * q, -deep * t + 0.002) for q, t in shape[::-1]], np.array([colour * t * light[:, None] for t in (1.05, 0.90, 0.62, 0.45, 0.40)]), 24, inside=True)
    film(k, f, [turned((bowl - 0.003) * q, -deep * t + 0.004, a_) for q, t in shape[::-1]], np.array([0.30, 0.20, 0.10, 0.04, 0.02])[:, None] * np.clip(np.sin(a_ + 1.0) ** 7, 0, 1), 7, 0.2)


def jug(k, f, r, high, colour):
    """A jug off a slow wheel: the rings of the fingers show in it, its glaze has run from the lip, and it has stood by a fire."""
    a, ph = np.linspace(0, 2 * pi, 18), k.r.uniform(0, 9)
    rows = [(0.64, 0.0), (0.80, 0.07), (0.97, 0.24), (1.02, 0.40), (0.95, 0.56), (0.76, 0.72), (0.64, 0.82), (0.66, 0.92), (0.75, 1.0), (0.66, 0.985), (0.57, 0.84), (0.0, 0.66)]
    g, c = [], []
    for j, (q, y) in enumerate(rows):
        p = turned(r * q * (1 + 0.012 * np.sin(2 * a + ph)), high * y, a)
        if 7 <= j <= 9:  # The spout is a thumb's print in the lip, over against the handle.
            p[:, 0] -= 0.16 * r * np.exp(-((np.angle(np.exp(1j * (a - pi))) / 0.42) ** 2)) * (0.45 if j == 7 else 0.85)
        g.append(p)
        tone = colour * (0.80 + 0.14 * (j % 2) + 0.20 * lumps(p + ph, 198, 0.05))[:, None] * (0.25 if j > 9 else 1)
        glaze = soft((y - 0.45 - 0.30 * lumps(turned(1, 0, a) + ph, 199, 0.5)) / 0.12) * (j < 10)
        tone = blend(tone, colour * vec(0.62, 0.72, 0.40), glaze * 0.55)
        black = soft(0.9 * np.cos(a - ph) - 0.15 - 0.6 * y) * 0.75
        c.append(blend(tone, vec(0.022, 0.018, 0.015), black))
    g, c = np.array(g), np.array(c)
    g[:, -1], c[:, -1] = g[:, 0], c[:, 0]
    sheet(k, "clay", f, g, c, loop=True)
    grip = [f.at(r * (0.62 + 0.72 * sin(t)), high * (0.90 - 0.48 * t / pi), 0) for t in np.linspace(0.05, pi - 0.05, 7)]
    bent(k, grip, r * 0.115, colour * 0.85, 5, k.clay)


def crock(k, f, r, high, colour, cloth=None):
    """A pot of earthenware with a lip, with a cloth tied over it or nothing in it."""
    spun(k, "clay", f, [(r * 0.70, 0), (r * 0.94, high * 0.25), (r, high * 0.55), (r * 0.90, high * 0.86), (r * 0.84, high * 0.92), (r * 0.94, high), (r * 0.80, high * 0.985), (r * 0.76, high * 0.85), (0, high * 0.55)],
         np.array([blend(colour * t, vec(0.022, 0.018, 0.015), soft(0.9 * np.cos(np.linspace(0, 2 * pi, 19) - 20 * r) - 0.05 - 0.10 * j) * 0.7 * (j < 7)) * (1 + 0.15 * np.sin(5 * np.linspace(0, 2 * pi, 19) + j))[:, None] for j, t in enumerate((0.7, 0.9, 1.05, 1.2, 0.9, 1.25, 1.0, 0.5, 0.2))]), 18)
    if cloth is not None:
        cover(k, f.on(0, high * 1.002, 0), r * 0.94, colour=cloth, hang=high * 0.34, rows=4, sag=0.012, tied=0.4)


def board(r):
    """A long board over the launder, with what a brewer keeps dry: pots of barm, jugs, a horn to taste from, candles by the dozen."""
    k, x_ = r.k, r.k.r
    w = r.w["front"]
    y, a, b = 1.98, w.at(4.55), w.at(7.15)
    beam(k, w.f.at(a, y - 0.018, 0.15), w.f.at(b, y - 0.030, 0.15), 0.27, 0.036, DRY * 0.85, chip=0.008, cut=0.4)
    for x in (a + 0.25, (a + b) / 2, b - 0.25):
        beam(k, w.f.at(x, y - 0.33, 0.02), w.f.at(x, y - 0.05, 0.24), 0.045, 0.055, DRY * 0.6, up=w.f.x, chip=0.004, ends=False)
    red, grey, brown = vec(0.200, 0.085, 0.042), vec(0.155, 0.140, 0.115), vec(0.095, 0.055, 0.032)
    on = lambda x, z=0.15, t=0.0: w.f.on(a + x, y - 0.004 * x, z, turn=t)
    crock(k, on(0.17), 0.115, 0.20, brown)
    rod(k, on(0.17).at(0.004, 0.200, 0), on(0.17).at(0.006, 0.214, 0.002), 0.118, DRY * 1.1, 14)  # A lid of wood.
    crock(k, on(0.45, 0.17), 0.100, 0.17, red)
    jug(k, on(0.71, 0.14, 50), 0.085, 0.25, grey)
    jug(k, on(0.93, 0.18, -60), 0.070, 0.19, red * 0.9)
    for j in range(7):
        k.pole(on(1.10 + 0.033 * (j % 4) + 0.015 * (j > 3)).at(0, 0.018 + 0.030 * (j > 3), -0.10), on(1.10 + 0.033 * (j % 4) + 0.015 * (j > 3)).at(0, 0.018 + 0.030 * (j > 3), 0.11), 0.016, vec(0.42, 0.35, 0.22), k.clay, 7, 0.8)
    for j, (x, z) in enumerate(((1.40, 0.11), (1.50, 0.18), (1.60, 0.10))):
        mug(k, on(x, z, 70 * j), DRY * (1.0 + 0.25 * j))
    crock(k, on(1.86, 0.16), 0.13, 0.15, grey * 0.9)
    k.bowl(on(2.13, 0.16), 0.115, 0.055, red)
    k.bowl(on(2.13, 0.16).on(0.005, 0.022, 0, roll=3), 0.110, 0.055, red * 0.85)
    k.bowl(on(2.13, 0.16).on(-0.004, 0.044, 0.004, roll=-4), 0.108, 0.055, brown)
    basket = on(2.43, 0.15, 20)
    nest(k, basket, 0.115, 0.13, vec(0.17, 0.115, 0.062))
    for j in range(10):
        herb(k, basket.at(x_.normal(0, 0.05), 0.12 + x_.uniform(0, 0.03), x_.normal(0, 0.05)), x_.uniform(0, 6), 0.07, fall=-0.2)


def mug(k, f, colour):
    """A little vessel of staves with a handle, such as they drink from."""
    vat(k, f, [(0.048, 0), (0.043, 0.105)], 8, colour, (0.018, 0.085), "withy", 0.007, 0.05, 0.010, n=10, new=0.0)
    beam(k, f.at(0.050, 0.02, 0), f.at(0.075, 0.055, 0), 0.016, 0.010, colour, up=f.z, chip=0)
    beam(k, f.at(0.075, 0.055, 0), f.at(0.046, 0.092, 0), 0.016, 0.010, colour, up=f.z, chip=0)


def nest(k, f, r, high, colour, handle=False):
    """A basket of split willow: its rods go in and out between the stakes."""
    n = 16
    a = np.linspace(0, 2 * pi, 2 * n + 1)
    rows = max(4, round(high / 0.018))
    g, c = [], []
    for j in range(rows + 1):
        t = j / rows
        q = r * (0.80 + 0.20 * t**0.7) * (1 + 0.022 * np.cos(n * a + pi * (j % 2)))
        g.append(turned(q, high * t, a))
        c.append(colour * (0.72 + 0.40 * (0.5 + 0.5 * np.cos(n * a + pi * (j % 2))) + 0.1 * np.sin(j * 2.1))[:, None])
    sheet(k, "clay", f, np.array(g), np.array(c), loop=True)
    sheet(k, "clay", f, np.array(g[::3]) * (0.95, 1, 0.95), colour * 0.35, loop=True, inside=True)
    ring = [f.at(*p) for p in turned(r * 1.01 * np.ones(17), high + 0.006, np.linspace(0, 2 * pi, 17))]
    for p, q in zip(ring, ring[1:]):
        k.pole(p, q, 0.011, colour * 1.2, k.clay, 5, 1.0, ends=False, spread=0.15)
    sheet(k, "clay", f, [turned(r * 0.80 * np.ones(13), 0.015, np.linspace(0, 2 * pi, 13)), turned(np.zeros(13), 0.015, np.linspace(0, 2 * pi, 13))], colour * 0.4, out=(0, 1, 0))
    if handle:
        bent(k, [f.at(r * cos(t), high + r * 1.05 * sin(t), 0) for t in np.linspace(0, pi, 10)], 0.010, colour, 5, k.clay)


def polish(n, at=0.9, seed=0, low=0.34):
    """How bright round copper is as one goes about it: dark brown, with the window in it here and a lamp there."""
    a = np.linspace(0, 2 * pi, n + 1)
    far = lambda t: np.abs((a - t + pi) % (2 * pi) - pi)
    return (low + 1.75 * np.exp(-((far(at) / 0.30) ** 2)) + 0.45 * np.exp(-((far(at + 0.2) / 0.9) ** 2)) + 0.95 * np.exp(-((far(at + 2.7) / 0.22) ** 2)) + 0.10 * np.sin(3 * a + seed))[:, None]


def rings(k, w, x, y, count, size, kind="withy"):
    """Hoops that wait for a cask, over each other on one peg."""
    r = k.r
    rod(k, w.at(x, y, -0.01), w.at(x, y + 0.03, 0.02 + 0.030 * count), 0.013, DRY, 7)
    for j in range(count):
        R = size * r.uniform(0.86, 1.08)
        f = w.on(x + r.uniform(-0.03, 0.03), y - R + 0.018, 0.022 + 0.027 * j, pitch=90 + r.uniform(-2, 5), turn=r.uniform(-3, 3))
        if kind == "withy":
            c = HOOP * r.uniform(0.8, 1.9)
            a = np.linspace(0, 2 * pi, 27)
            oval = 1 + 0.035 * np.cos(2 * a)
            sheet(k, "clay", f, [turned((R + d) * oval, e, a) for d, e in ((0, -0.011), (0.007, -0.004), (0.007, 0.006), (0, 0.012))], np.array([c * 0.6, c, c * 1.1, c * 0.8]), loop=True)
            sheet(k, "clay", f, [turned(R * oval, e, a) for e in (-0.011, 0.012)], SPLIT * 0.55, loop=True, inside=True)
        else:
            c = blend(STEEL, RUST, r.uniform(0.3, 1)) * 1.1
            a = np.linspace(0, 2 * pi, 27)
            sheet(k, "forged", f, [turned(R * np.ones(27), e, a) for e in (-0.016, 0.016)], c, loop=True)
            sheet(k, "forged", f, [turned((R - 0.003) * np.ones(27), e, a) for e in (-0.016, 0.016)], c * 0.6, loop=True, inside=True)


def over_the_casks(r):
    """On the southern wall: hoops, a sieve, a broad basket, a board with jugs, and a ladder on the western one."""
    k, x_ = r.k, r.k.r
    w = r.w["end"]
    rings(k, w.f, w.at(2.30), 2.90, 4, 0.30)
    rings(k, w.f, w.at(2.98), 2.80, 3, 0.27, "iron")
    rings(k, w.f, w.at(5.72), 2.92, 5, 0.31)
    a, b, y = w.at(5.05), w.at(3.45), 2.22
    beam(k, w.f.at(a, y, 0.13), w.f.at(b, y - 0.012, 0.13), 0.24, 0.034, DRY * 0.8, chip=0.008, cut=0.4)
    for x in (a + 0.22, b - 0.22):
        beam(k, w.f.at(x, y - 0.30, 0.02), w.f.at(x, y - 0.03, 0.21), 0.045, 0.05, DRY * 0.55, up=w.f.x, chip=0.004, ends=False)
    x = a + 0.12
    for j, kind in enumerate("jmmcjmbj"):
        g = w.f.on(x, y + 0.017 - 0.0075 * (x - a), 0.13 + x_.uniform(-0.02, 0.02), turn=x_.uniform(0, 360))
        tone = (vec(0.19, 0.082, 0.040), vec(0.15, 0.135, 0.11), vec(0.105, 0.062, 0.035))[j % 3] * x_.uniform(0.85, 1.15)
        if kind == "j":
            jug(k, g, 0.082, x_.uniform(0.21, 0.27), tone)
        elif kind == "m":
            mug(k, g, DRY * x_.uniform(0.9, 1.5))
        elif kind == "c":
            crock(k, g, 0.095, 0.15, tone)
        else:
            for e in range(4):
                k.bowl(g.on(0, 0.020 * e, 0, roll=x_.uniform(-3, 3)), 0.10, 0.05, tone * x_.uniform(0.8, 1.2))
        x += dict(j=0.22, m=0.15, c=0.23, b=0.24)[kind]
    e = r.w["east"]
    sieve(k, e.f.on(e.at(6.92), 2.02, 0.02, pitch=90), 0.24, 0.10)
    nail = lambda w_, x_0, y_: rod(k, w_.at(x_0, y_, -0.01), w_.at(x_0, y_ + 0.01, 0.12), 0.007, RUST, 5, m=k.forged)
    nail(e.f, e.at(6.92), 2.235)
    sieve(k, e.f.on(e.at(7.44), 2.10, 0.02, pitch=90), 0.17, 0.085)
    nail(e.f, e.at(7.44), 2.255)
    # A flat basket for cleaning the malt in the draught.
    f = e.f.on(e.at(8.36), 2.02, 0.05, pitch=82)
    nail(e.f, e.at(8.36), 2.33)
    a = np.linspace(0, 2 * pi, 41)
    straw = vec(0.27, 0.195, 0.105)
    g = np.array([turned(0.32 * t * (1 + 0.10 * np.sin(a)) * np.ones(41), 0.09 * t**4 + 0.004 * (i % 2), a) for i, t in enumerate(np.linspace(0, 1, 15))])
    c = np.array([straw * (0.62 + 0.42 * (i % 2) + 0.16 * ((np.arange(41) + 3 * i) % 4 == 0) + 0.10 * lumps(turned(0.3 * i / 14 + 0.02, 0, a), 210, 0.11))[:, None] for i in range(15)])  # Coils of straw, sewn to each other.
    sheet(k, "clay", f, g, c, out=(0, 1, 0))
    ring = [f.at(*p) for p in turned(0.322 * (1 + 0.10 * np.sin(a[::2])), 0.092, a[::2])]
    bent(k, ring, 0.010, straw * 0.8, 5, k.clay)
    # Empty sacks over a pole.
    for v, t in ((8.955, 1.0), (9.355, 0.8)):
        g = drape.finer(drape.over(int(v * 100), 0.42, 0.66, 0.50, askew=0.10, sag=0.004, edge=0.018, gather=0.66, rows=26, across=18, wall=-0.085), 20, 14)[6:]  # What hangs behind it nobody sees.
        # They have hung there since they were wet, and stand out in folds.
        fold = lumps(np.stack([g[..., 0] * 2.6 + v, 0 * g[..., 0], g[..., 1] * 0.35], -1), 206, 0.20)
        down = soft(-g[..., 1] / 0.35)
        g = g + np.stack([0.014 * lumps(g + v, 207, 0.25) * down, 0.02 * fold * down * (g[..., 1] < -0.3), 0.058 * np.clip(fold + 0.30, 0, 1) * down], -1)
        c = SACK * t * (0.85 + 0.30 * lumps(g + v, 18, 0.15) + 0.22 * fold * down)[..., None]
        sheet(k, "sacking", e.f.on(e.at(v), 1.862, 0.09), g, blend(c, c * 0.55, soft(0.9 * lumps(g + v, 17, 0.2) - 0.1)), out=(0, 0, 1))
    rod(k, e.f.at(e.at(8.74), 1.865, 0.09), e.f.at(e.at(9.56), 1.855, 0.09), 0.016, DRY, 7)
    for v in (8.80, 9.50):
        rod(k, e.f.at(e.at(v), 1.84, -0.01), e.f.at(e.at(v), 1.845, 0.12), 0.011, DRY * 0.8, 6)


def western_wall(r):
    """A ladder on two hooks over the tuns, and the brewers' long tools on pegs by the mash."""
    k, x_ = r.k, r.k.r
    w = r.w["west"]
    a, b = w.at(9.45), w.at(6.55)
    for y in (2.02, 2.38):
        rod(k, w.f.at(a, y, 0.10), w.f.at(b, y + 0.01, 0.10), 0.030, OLD * 0.85, 8, 0.85)
    for x in np.linspace(a + 0.15, b - 0.15, 9):
        rod(k, w.f.at(x, 2.051, 0.10), w.f.at(x, 2.357, 0.10), 0.015, OLD * 1.1, 6, ends=False)
    for x in (a + 0.45, b - 0.50):
        bent(k, [w.f.at(x, 2.13, -0.01), w.f.at(x, 2.10, 0.03), w.f.at(x, 1.975, 0.05), w.f.at(x, 1.97, 0.13), w.f.at(x, 2.06, 0.15)], 0.010, RUST)
    # Pegs between the furnace and the mash: another rake, two ladles, a skimmer.
    a, b = w.at(4.62), w.at(3.30)
    beam(k, w.f.at(a, 2.14, 0.03), w.f.at(b, 2.15, 0.03), 0.03, 0.10, DRY * 0.7, chip=0.006, cut=0.4)
    for j, x in enumerate(np.linspace(a + 0.12, b - 0.12, 6)):
        rod(k, w.f.at(x, 2.145, 0.03), w.f.at(x, 2.18, 0.16), 0.013, DRY * 1.1, 7)
        top = w.f.at(x, 2.13, 0.10)
        if j == 0:
            rake(k, w.f.at(x, 0.96, 0.09), w.f.at(x + 0.01, 2.24, 0.085), w.f.z, DRY * 1.1)
        elif j == 1:
            hook = [top + UP * 0.02, top + UP * 0.05 + w.f.z * 0.02, top - UP * 0.01 + w.f.z * 0.035]
            skimmer(k, w.f, x, 1.30, 2.16)
        elif j == 2:
            sieve(k, w.f.on(x + 0.02, 1.90, 0.045, pitch=90), 0.15, 0.07)
            cord(k, [w.f.at(x - 0.02, 2.045, 0.075), w.f.at(x, 2.172, 0.115), w.f.at(x + 0.05, 2.045, 0.075)], 0.005)
        elif j == 3:
            long_ladle(k, w.f, x + 0.02, 1.15, 2.17)
        elif j == 4:
            hung(k, w.f.on(x, 2.15, 0.02), 0.50, 0.62, CLOTH * 0.75, seed=8, at=0.42, stain=vec(0.16, 0.10, 0.05))
    # Strainer of wicker, such as stands in the mash.
    f = w.f.on(b - 0.08, 1.62, 0.13, pitch=6)
    nest(k, f, 0.095, 0.36, vec(0.15, 0.10, 0.052))
    cord(k, [f.at(-0.09, 0.36, 0), w.f.at(b - 0.10, 2.16, 0.10), f.at(0.09, 0.36, 0)], 0.006)


def skimmer(k, w, x, lo, hi):
    """A flat dish of copper with holes in it, on a shaft."""
    f = w.on(x, lo, 0.10, pitch=90)
    spun(k, "copper", f, [(0.105, 0.016), (0.085, 0.002), (0.0, 0.0)], np.array([COPPER * 0.66 * polish(18, 2.2, 2), DULL * 1.0 * polish(18, 2.5, 2), DULL * 0.9 * np.ones((19, 1))]), 18, out=(0, 1, 0))
    k.tint(k.clay, vec(0.01, 0.008, 0.006), 0)
    for q, n in ((0.025, 5), (0.052, 9), (0.076, 13)):
        for j in range(n):
            t = 2 * pi * j / n + q * 30
            c = vec(q * cos(t), 0.0035, q * sin(t))
            k.clay.face([f.at(*(c + vec(cos(e), 0, sin(e)) * 0.0055)) for e in np.linspace(0, 2 * pi, 6)[:-1]], f.y, [(0, 0)] * 5)
    rod(k, w.at(x, lo + 0.09, 0.105), w.at(x, lo + 0.30, 0.095), 0.007, RUST, 6, m=k.forged)
    rod(k, w.at(x, lo + 0.26, 0.095), w.at(x, hi, 0.088), 0.013, DRY * 1.2, 7, 0.9)


def long_ladle(k, w, x, lo, hi):
    f = w.on(x, lo, 0.155)
    bowl = [(0.0, -0.066), (0.050, -0.058), (0.080, -0.032), (0.093, 0.004), (0.096, 0.020), (0.089, 0.021), (0.083, 0.000), (0.070, -0.030), (0.042, -0.050), (0.0, -0.056)]
    spun(k, "copper", f, bowl, np.array([DULL * t * polish(28, 0.9, 1) ** e for t, e in ((0.8, 0.3), (1.0, 0.7), (1.2, 1), (1.5, 1), (2.3, 1), (2.2, 1), (1.3, 1), (1.0, 0.8), (0.7, 0.5), (0.6, 0.0))]), 28)
    # Its shank goes down behind the bowl, and two rivets hold it there.
    rod(k, w.at(x, lo - 0.030, 0.064), w.at(x, lo + 0.13, 0.062), 0.008, RUST, 6, m=k.forged)
    rod(k, w.at(x, lo + 0.10, 0.062), w.at(x + 0.005, hi, 0.085), 0.013, DRY * 1.3, 7, 0.9)


def filling(r):
    """A cask that stands on its end to be scalded, the funnel over it, and the pail it is done from."""
    k, x_ = r.k, r.k.r
    f = place(5.62, 0, 7.72, 20)
    R, high = 0.285, 0.80
    ts = np.linspace(0, 1, 7)
    bulge = lambda t: R * (0.80 + 0.20 * sin(pi * (0.06 + 0.88 * t)) ** 0.9)
    tone = vec(0.170, 0.118, 0.072)
    hoops = [0.046, 0.108, 0.170, 0.232, 0.768, 0.830, 0.892, 0.954]
    vat(k, f, [(bulge(t), t * high) for t in ts], 18, tone, [t * high for t in hoops], "withy", 0.026, high - 0.05, 0.026, new=0.12, n=20, knots=[0.0, 0.30 * high, 0.55 * high, 0.768 * high - 0.050, high * 0.954 + 0.0150, high])
    e = np.linspace(-1, 1, 6) * (bulge(1) - 0.024)
    for a, b in zip(e, e[1:]):
        xs = np.linspace(a + 0.0015, b - 0.0015, 4)
        zs = np.sqrt(np.maximum((bulge(1) - 0.024) ** 2 - xs * xs, 0))
        sheet(k, "bhwood", f, [[(x, high - 0.042, s * z) for x, z in zip(xs, zs)] for s in (-1, 0, 1)], tone * x_.uniform(0.6, 1.0), out=(0, 1, 0), flat=True)
    k.drum(f, R * 1.02, (0, high))
    # The funnel stands in the hole of its head.
    g = f.on(0.03, high + 0.03, 0.02, roll=3)
    vat(k, g, [(0.070, 0.0), (0.110, 0.06), (0.150, 0.13)], 12, DRY * 1.1, (0.03, 0.10), "iron", 0.014, 0.03, 0.020, n=15)
    pool(k, "clay", g, 0.10, 0.035, lambda x, z: np.broadcast_to(WORT * 1.5, (*x.shape, 3)), 0.0, 12, 2)
    rod(k, g.at(0, 0.0, 0), g.at(0, -0.09, 0), 0.020, DRY * 0.6, 8)
    b = place(6.02, 0, 7.42, 65)
    pail(k, b, 0.150, 0.28, WORT * 2.0, DRY * 0.9, 84)
    k.drum(b, 0.17, (0, 0.34))
    # Bungs that wait, and the mallet.
    for j in range(5):
        u, v = 5.20 + x_.uniform(-0.10, 0.12), 7.42 + x_.uniform(-0.12, 0.10)
        rod(k, place(u, 0.012, v).at(0, 0, 0), place(u, 0.016 + 0.02 * (j % 2), v, x_.uniform(0, 360)).at(0.04, 0, 0), 0.016, NEW * 0.8, 8, 0.8)


def draff(r):
    """What is left of the malt, in a tub that waits for somebody's pigs, with the shovel in it."""
    k, x_ = r.k, r.k.r
    f = place(2.78, 0, 7.02, 15)
    vat(k, f, [(0.33, 0), (0.355, 0.25), (0.385, 0.50)], 19, vec(0.160, 0.122, 0.084), (0.07, 0.13, 0.36, 0.43), "withy", 0.028, 0.36, 0.030, n=22)

    def look(x, z):
        p = np.stack([x, 0 * x, z], -1)
        return blend(DRAFF * 1.25, DRAFF * 0.55, soft(0.5 + lumps(p, 111, 0.12)))

    pool(k, "bhmalt", f, 0.362, 0.43, look, 0.030, 22, 7, 0.10, 0.13)
    k.drum(f, 0.40, (0, 0.50))
    a, b = f.at(0.03, 0.47, 0.02), f.at(0.34, 1.44, -0.22)
    d = unit(b - a)
    rod(k, a + d * 0.16, b, 0.015, DRY * 1.25, 7, 0.95)
    beam(k, b - f.x * 0.06, b + f.x * 0.06, 0.022, 0.022, DRY * 1.25, chip=0.004)
    beam(k, a, a + d * 0.24, 0.19, 0.016, DRY * 0.9, up=f.z, chip=0.004)


def washing_up(r):
    """A tub where they scald the pails, one pail in it and one beside it, a brush of heather, and a sheet of water round them."""
    k, x_ = r.k, r.k.r
    f = place(7.58, 0, 3.88, 10)
    vat(k, f, [(0.31, 0), (0.325, 0.16), (0.335, 0.30)], 17, WET * 2.3, (0.06, 0.235), "iron", 0.024, 0.13, 0.030, n=20)
    water_in(k, f, 0.312, 0.215, 0.07, 3)
    k.drum(f, 0.35, (0, 0.34))
    pail(k, f.on(0.10, 0.17, -0.05, roll=-38, turn=30), 0.125, 0.235, None, DRY * 0.8, 86)
    pail(k, place(8.10, 0, 4.45, 110), 0.145, 0.27, vec(0.055, 0.058, 0.052), OLD * 0.9, 80, rope=False)
    pail(k, place(7.97, 0, 2.72, 40), 0.150, 0.28, vec(0.050, 0.054, 0.050), DRY * 0.9, 82)
    for u, v in ((8.10, 4.45), (7.97, 2.72)):
        k.drum(place(u, 0, v), 0.16, (0, 0.34))
    a, b = f.at(-0.30, 0.315, 0.15), f.at(-0.14, 0.325, 0.29)
    d = unit(b - a)
    rod(k, a, a + d * 0.13, 0.015, DRY, 7)
    for _ in range(26):
        o = f.y * x_.normal(0, 0.010) + unit(np.cross(d, f.y)) * x_.normal(0, 0.010)
        k.pole(a + d * 0.11 + o * 0.5, a + d * x_.uniform(0.21, 0.25) + o * 2.2, 0.0030, vec(0.10, 0.065, 0.040) * x_.uniform(0.6, 1.5), k.clay, 3, 0.5, ends=False)


def hoist(r):
    """A block with its tackle under the great timber, for what is too heavy for two."""
    k = r.k
    H = HOUSE
    u, v = 4.65, 6.62
    top = r.high - 0.185 - 0.30
    for e in (-0.035, 0.0, 0.035):
        cord(k, [H.at(u + 0.145, top - 0.012, v + e), H.at(u + 0.150, top + 0.15, v + e), H.at(u + 0.143, top + 0.312, v + e), H.at(u - 0.143, top + 0.312, v + e), H.at(u - 0.150, top + 0.15, v + e), H.at(u - 0.145, top - 0.012, v + e), H.at(u + 0.145, top - 0.012, v + e + 0.03)], 0.014, n=5)
    for s in (-1, 1):
        cord(k, [H.at(u + s * 0.10, top - 0.014, v), H.at(u + s * 0.05, top - 0.05, v), H.at(u, top - 0.10, v)], 0.014, n=5)
    f = place(u, top - 0.25, v, 25)
    for lo in (0.0, -0.62):
        g = f.on(0, lo, 0)
        for s in (-1, 1):
            a = np.linspace(0, 2 * pi, 13)
            e = [(0.062 * cos(t), 0.095 * sin(t)) for t in a]
            sheet(k, "oak", g, [[(x, y, s * 0.020) for x, y in e], [(x, y, s * 0.042) for x, y in e]], DRY * 0.9, loop=True)
            ready(k, k.oak)
            for z, way in ((0.042, 1), (0.020, -1)):
                k.oak.face([g.at(x, y, s * z) for x, y in e[:-1]], g.z * s * way, e[:-1], None, [C("oak", DRY * 0.8)] * 12)
        spun(k, "oak", g.on(0, 0, -0.018, pitch=90), [(0.045, 0.0), (0.038, 0.018), (0.045, 0.036)], DRY * 1.3, 14)
        rod(k, g.at(0, 0, -0.055), g.at(0, 0, 0.055), 0.009, RUST, 6, m=k.forged)
        bent(k, [g.at(0, 0, -0.050), g.at(0, 0.11 if lo == 0 else -0.11, -0.03), g.at(0, 0.125 if lo == 0 else -0.125, 0.0), g.at(0, 0.11 if lo == 0 else -0.11, 0.03), g.at(0, 0, 0.050)], 0.007, RUST)
    for x in (-0.045, 0.045):
        cord(k, [f.at(x, 0.0, 0), f.at(x * 0.95, -0.62, 0)], 0.011, n=5)
    g = f.on(0, -0.77, 0)
    bent(k, [g.at(*p, 0) for p in ((0.0, 0.04), (0.0, -0.02), (0.035, -0.06), (0.045, -0.105), (0.015, -0.145), (-0.03, -0.135), (-0.05, -0.095))], 0.011, RUST * 1.2, 6)
    # Its end is made fast to the post.
    z = POSTS[1] - 0.150
    w = H.at(4.65 + 0.03, 1.585, z - 0.012)
    cord(k, [f.at(-0.045, 0.05, 0), w], 0.011, slack=0.07, parts=14)
    for y in (1.34, 1.56):
        rod(k, H.at(4.65 - 0.005, y, POSTS[1] - 0.10), H.at(4.65 + 0.005, y + 0.035, POSTS[1] - 0.245), 0.014, DRY * 1.2, 7)
    # Round them in eights.
    turn = [w]
    for t in np.linspace(0, 4 * 2 * pi, 84)[2:]:
        layer = t / (2 * pi)
        turn.append(H.at(4.65 + (0.034 + 0.003 * layer) * sin(2 * t), 1.455 + (0.140 + 0.004 * layer) * cos(t), z - 0.004 - 0.011 * layer - 0.006 * cos(2 * t)))
    cord(k, turn, 0.0088)
    # And what is over hangs from the upper one in rounds of different length.
    hank = [turn[-1]]
    for t in np.linspace(0.2, 2.9 * 2 * pi, 70):
        j = t / (2 * pi)
        deep = 0.34 + 0.055 * sin(2.4 * j)
        hank.append(H.at(4.65 + (0.085 + 0.018 * sin(3.1 * j)) * sin(t) + 0.012 * (j - 2), 1.60 - deep * 0.5 * (1 - cos(t)) - 0.03 * (1 - cos(t)) ** 2 * 0.5, z - 0.045 - 0.014 * (j % 4) - 0.010 * sin(t)))
    hank += [H.at(4.65 - 0.055, 1.30, z - 0.10), H.at(4.65 - 0.075, 1.05, z - 0.095), H.at(4.65 - 0.060, 0.90, z - 0.09)]
    cord(k, spline(hank, 2), 0.0088)
    for j in range(5):
        k.pole(H.at(4.65 - 0.060, 0.905, z - 0.09), H.at(4.65 - 0.060 + 0.007 * sin(j * 2.5), 0.872 - 0.004 * j, z - 0.09 + 0.007 * cos(j * 2.5)), 0.0034, vec(0.24, 0.175, 0.10), k.clay, 4, 0.5)


def on_the_posts(r):
    """Tallies on a string, strokes of chalk for the brews of the month, and a wisp of straw against bad luck."""
    k, x_ = r.k, r.k.r
    f = place(4.65, 0, POSTS[0] + 0.118, 0)
    for j in range(8):
        row, col = divmod(j, 5)
        x = -0.068 + 0.027 * col + x_.uniform(-0.007, 0.007) + 0.02 * row
        stroke(k, f.on(0, 0, 0.004), (x, 1.53 - 0.115 * row + x_.uniform(-0.008, 0.008)), (x + x_.uniform(-0.010, 0.014), 1.60 - 0.115 * row))
    stroke(k, f.on(0, 0, 0.0045), (-0.082, 1.545), (0.058, 1.585))
    e = place(4.65 + 0.118, 0, POSTS[0], 90)
    rod(k, e.at(0.03, 1.66, -0.01), e.at(0.03, 1.67, 0.06), 0.006, RUST, 5, m=k.forged)
    for j in range(6):
        x = 0.03 + 0.016 * (j - 2.5)
        long = x_.uniform(0.15, 0.24)
        cord(k, [e.at(0.03, 1.665, 0.045), e.at(x * 1.0, 1.60, 0.030 + 0.006 * (j % 2))], 0.003)
        beam(k, e.at(x, 1.605, 0.028 + 0.007 * (j % 2)), e.at(x + 0.012 * (j - 2.5) * 0.5, 1.605 - long, 0.022 + 0.005 * (j % 2)), 0.015, 0.008, NEW * x_.uniform(0.5, 1.1), up=e.z, chip=0.002)
    f = place(4.65, 0, POSTS[1] + 0.118, 0)
    for j in range(8):
        stroke(k, f.on(0, 0, 0.004), (-0.07 + 0.026 * (j % 5), 1.44 - 0.11 * (j // 5)), (-0.066 + 0.026 * (j % 5), 1.52 - 0.11 * (j // 5)))


def stool(k, f, high=0.44, r=0.165):
    """Three legs wedged through a round of ash that many have sat on."""
    x, z, walk = disc(8)
    a = np.array([atan2(z[q], x[q]) for q in walk])
    p = np.stack([x * r, high - 0.007 * (1 - x * x - z * z) + 0 * x, z * r], -1)
    c = DRY * (1.25 + 0.25 * lumps(p * (9, 1, 1.4), 164, 0.30) + 0.18 * lumps(p, 165, 0.12))[..., None]
    sheet(k, "bhwood", f, p, c, out=(0, 1, 0), uv=p[..., (0, 2)] * (0.45, 1))
    spun(k, "bhwood", f, [(r, high), (r * 1.02, high - 0.008), (r * 1.01, high - 0.030), (r * 0.94, high - 0.042), (0.0, high - 0.040)], np.array([DRY * t for t in (1.2, 1.0, 0.8, 0.5, 0.3)]), 32)
    for j in range(3):
        t = 2 * pi * j / 3 + 0.4
        rod(k, f.at(r * 1.25 * cos(t), 0, r * 1.25 * sin(t)), f.at(r * 0.55 * cos(t), high - 0.03, r * 0.55 * sin(t)), 0.019, DRY * 0.8, 7, 0.85)
        rod(k, f.at(r * 0.55 * cos(t), high - 0.02, r * 0.55 * sin(t)), f.at(r * 0.54 * cos(t), high + 0.0015, r * 0.54 * sin(t)), 0.014, DRY * 0.7, 8)
    k.drum(f, r, (0, high))


def about_the_floor(r):
    """Straw that has come in with the malt, a wet rag, a stool by the fire with somebody's mug on it."""
    k, x_ = r.k, r.k.r
    m = k.clay
    for u, v, su, sv, n in ((7.0, 7.9, 0.5, 0.9, 60), (5.9, 6.2, 1.3, 0.9, 34), (3.9, 1.5, 0.7, 0.3, 30), (3.3, 8.3, 1.2, 0.25, 24), (2.9, 7.3, 0.5, 0.4, 26)):
        for _ in range(n):
            a, b, t, long = x_.normal(u, su / 2), x_.normal(v, sv / 2), x_.uniform(0, pi), x_.uniform(0.04, 0.16)
            d, w = vec(cos(t), 0, sin(t)) * long / 2, vec(-sin(t), 0, cos(t)) * 0.0022
            c, y = vec(a, x_.uniform(0.003, 0.007), b), x_.uniform(0, 0.006)
            m.brush = vec(0.33, 0.25, 0.125) * x_.uniform(0.35, 1.2)
            m.face([HOUSE.at(*q) for q in (c - d - w, c - d + w, c + d + w + UP * y, c + d - w + UP * y)], UP, [(0, 0)] * 4)
    f = place(3.72, 0, 2.36, 30)
    stool(k, f)
    mug(k, f.on(0.04, 0.44, 0.02), DRY * 1.4)
    # Beside it a tub turned over, with what one of them left of his meal.
    f = place(4.10, 0, 2.02, 65)
    spun(k, "bhwood", f, [(0.215, 0.0), (0.200, 0.18), (0.185, 0.345), (0.178, 0.350), (0.165, 0.335), (0.0, 0.333)], DRY * 0.95, 20, flat_uv=False)
    for y in (0.055, 0.27):
        hoop(k, f, 0.212 - 0.085 * y, y, 0.026, "withy", 18)
    bread(k, f.on(0.01, 0.336, 0.0))
    k.drum(f, 0.21, (0, 0.35))
    # A bundle of herbs that goes in next.
    ladle(k, HOUSE.at(2.30, TOP + 0.075, 1.00), HOUSE.at(2.90, TOP + 0.03, 0.62), 0.07)
    nest(k, place(1.05, TOP + 0.005, 2.58, 0), 0.15, 0.12, vec(0.16, 0.11, 0.06))
    for j in range(22):
        herb(k, HOUSE.at(1.05 + x_.normal(0, 0.06), TOP + 0.10 + x_.uniform(0, 0.05), 2.58 + x_.normal(0, 0.06)), x_.uniform(0, 6), 0.08, fall=-0.15)


def by_the_door(r):
    """Aprons, a cloak and a hat behind the door, and the shoes that one wears in the wet."""
    k = r.k
    w = r.w["east"]
    x = lambda v: w.at(v)
    beam(k, w.f.at(x(4.38), 1.72, 0.03), w.f.at(x(5.14), 1.72, 0.03), 0.03, 0.11, DRY * 0.8, chip=0.006, cut=0.4)
    for v in (4.46, 4.66, 4.87, 5.06):
        rod(k, w.f.at(x(v), 1.72, 0.03), w.f.at(x(v), 1.755, 0.15), 0.013, DRY * 1.2, 7)
    hung(k, w.f.on(x(4.50), 1.74, 0.0), 0.62, 0.98, SACK * 1.15, seed=6, stain=vec(0.10, 0.06, 0.03), strings=True)
    hung(k, w.f.on(x(4.88), 1.74, 0.0), 0.55, 0.86, vec(0.115, 0.068, 0.038), name="clay", seed=3, at=0.45, stain=vec(0.05, 0.03, 0.018), strings=True)
    cap(k, w.f.on(x(5.06), 1.70, 0.135, turn=12), vec(0.105, 0.040, 0.030))
    # clogs
    for v, s, t in ((4.50, 1.05, 82), (4.78, 1.0, 97)):
        clogs(k, place(8.62, 0, v, t - 180), s)


def cap(k, f, colour):
    """A knitted cap that hangs from a peg, and has taken the shape of a head."""
    a = np.linspace(0, 2 * pi, 19)
    g, c = [], []
    for q, y in ((0.010, 0.045), (0.050, 0.028), (0.085, -0.020), (0.098, -0.080), (0.100, -0.120), (0.112, -0.118), (0.114, -0.160), (0.104, -0.168)):
        p = turned(q * (1 + 0.10 * np.sin(2 * a + 30 * y) + 0.05 * np.sin(5 * a + 50 * y)), y + 0.018 * np.sin(a + 1) * (y < 0), a) * (1, 1, 0.62)
        g.append(p)
        c.append(colour * (0.85 + 0.30 * np.sin(14 * a) * (y < -0.1) + 0.25 * lumps(p, 171, 0.05))[:, None])
    g, c = np.array(g), np.array(c)
    g[:, -1], c[:, -1] = g[:, 0], c[:, 0]
    sheet(k, "sacking", f, g, c, loop=True)


def bread(k, f):
    """The heel of a dark loaf, a knife, and a piece of cheese on a cloth."""
    X, Z = np.meshgrid(np.linspace(-0.19, 0.19, 9), np.linspace(-0.13, 0.13, 7))
    p = np.stack([X, 0 * X, Z], -1)
    sheet(k, "sacking", f, np.stack([X * (1 + 0.1 * lumps(p, 172, 0.12)), 0.004 + 0.007 * np.abs(lumps(p, 173, 0.08)), Z * (1 + 0.1 * lumps(p, 174, 0.12))], -1), CLOTH * 0.85, out=(0, 1, 0), uv=np.stack([X, Z], -1))
    a = np.linspace(0, pi, 11)
    g, c = [], []
    for x, q in ((-0.02, 1.0), (0.04, 1.03), (0.09, 0.92), (0.125, 0.62), (0.138, 0.15)):
        g.append([(x - 0.06, 0.008 + 0.075 * q * sin(t), 0.085 * q * cos(t)) for t in a])
        c.append([vec(0.110, 0.062, 0.032) * (0.7 + 0.5 * sin(t)) * (1 + 0.5 * lump((x, cos(t), 0), 175, 0.1)) for t in a])
    sheet(k, "stone", f, np.array(g), np.array(c), out=(0, 1, 0))
    ready(k, k.stone)
    k.stone.face([f.at(*q) for q in g[0]], -f.x, [(q[2], q[1]) for q in g[0]], None, [C("stone", vec(0.26, 0.185, 0.110))] * len(a))
    iron(k, f.at(-0.13, 0.012, -0.05), f.at(0.01, 0.014, -0.10), 0.020, 0.003, STEEL * 2.0, chip=0)
    rod(k, f.at(0.01, 0.018, -0.10), f.at(0.10, 0.018, -0.13), 0.010, DRY, 6, 0.9)


def tools_by_the_fire(r):
    k = r.k
    H = HOUSE
    # Against the south side of the furnace: a poker, a shovel for the ash, the broom.
    rod(k, H.at(1.62, 0.02, 3.34), H.at(1.50, 1.28, 2.97), 0.010, RUST, 6, m=k.forged)
    bent(k, [H.at(1.50, 1.28, 2.97), H.at(1.50, 1.33, 2.985), H.at(1.53, 1.35, 3.0), H.at(1.56, 1.32, 3.0)], 0.009, RUST, 5)
    a, b = H.at(1.30, 0.03, 3.38), H.at(1.24, 1.42, 2.98)
    rod(k, a + (b - a) * 0.14, b, 0.015, DRY * 1.2, 7)
    iron(k, a - UP * 0.01, a + (b - a) * 0.17, 0.20, 0.010, RUST * 1.2, up=H.z, chip=0)
    broom(k, H.at(0.82, 0.02, 3.36), H.at(0.72, 1.45, 2.99))


def horn_lantern(r, w, x, y, strong, size=0.075, out=0.22):
    """A lantern of wood and tin with panes of horn, scraped thin and browned at their edges. One sees where the flame is, and no more."""
    k = r.k
    # Its arm, with a curl, and its hook.
    bent(k, [w.at(x, y - 0.17, 0.0), w.at(x, y - 0.03, out * 0.35), w.at(x, y, out * 0.75), w.at(x, y - 0.004, out + 0.02), w.at(x, y - 0.03, out + 0.030)], 0.008, RUST, 5)
    iron(k, w.at(x, y - 0.24, 0.006), w.at(x, y - 0.11, 0.006), 0.035, 0.010, RUST, up=w.z)
    bent(k, [w.at(x, y - 0.012, out), w.at(x, y - 0.055, out)], 0.004, STEEL)
    f = w.on(x, y - 0.06, out, turn=k.r.uniform(8, 30))
    s, high, top = size, size * 2.5, -0.075
    spun(k, "clay", f, [(s * 1.28, top - 0.006), (s * 1.22, top + 0.004), (s * 0.62, top + 0.050), (s * 0.30, top + 0.060), (s * 0.26, top + 0.078), (0.0, top + 0.082)], np.array([STEEL * t for t in (0.5, 1.2, 1.5, 0.8, 1.2, 0.9)]), 10)
    k.block(f, (-s * 1.08, s * 1.08), (top - high - 0.022, top - high), (-s * 1.08, s * 1.08), C("oak", DRY * 0.55), 0.004)
    m = k.lit
    for j in range(4):
        g = f.on(0, top - high / 2, 0, turn=90 * j)
        for e in (-1, 1):
            beam(k, g.at(e * s * 0.96, -high / 2, s * 0.96), g.at(e * s * 0.96, high / 2, s * 0.96), 0.016, 0.016, DRY * 0.5, up=g.z, chip=0)
        rod(k, g.at(-s, 0.018, s * 0.98), g.at(s, 0.018, s * 0.98), 0.0035, STEEL, 4, m=k.forged, ends=False)
        X, Y = np.meshgrid(np.linspace(-s * 0.90, s * 0.90, 8), np.linspace(-high / 2, high / 2, 9))
        d = np.hypot(X / (s * 0.55), (Y + high * 0.10) / (high * 0.26))
        hot = np.exp(-(d**2))
        edge = soft(np.minimum((s * 0.9 - np.abs(X)) / (s * 0.45), (high / 2 - np.abs(Y)) / (high * 0.18)))
        cloud = 1 + 0.35 * lumps(np.stack([X + j, Y, 0 * X], -1), 151, 0.035)
        c = (vec(0.10, 0.060, 0.030) + vec(0.16, 0.115, 0.065) * edge[..., None] * 0.9) * cloud[..., None] + vec(1.5, 1.45, 1.35) * (hot**1.6)[..., None]
        P = g.o + X[..., None] * g.x + Y[..., None] * g.y + s * 0.93 * g.z
        m.brush, m.shift = vec(1, 1, 1), vec(0, 0)
        for a in range(8):
            for b in range(7):
                q = ((a, b), (a, b + 1), (a + 1, b + 1), (a + 1, b))
                m.face([P[i] for i in q], g.z, [(0, 0)] * 4, None, [c[i] for i in q])
    k.light(f.at(0, top - high * 0.6, 0), 0.03, strong, True)


def lights(r):
    """Four lanterns that burn day and night, for the room is dark and the fire is low at the floor."""
    k = r.k
    for v in POSTS:
        horn_lantern(r, place(4.65 + 0.115, 0, v, 90), 0.0, 2.24, 640_000)
    w = r.w["end"]
    horn_lantern(r, w.f, w.at(1.92), 2.12, 300_000, size=0.068, out=0.20)
    w = r.w["east"]
    rings(k, w.f, w.at(1.28), 2.52, 3, 0.31)
    horn_lantern(r, w.f, w.at(5.235), 2.26, 230_000, size=0.070, out=0.20)


def make(r):
    k = r.k
    for side in r.w:
        r.hem(side)
        masonry(r, side)
        render(r, side)
    f = r.w["front"]
    for a, b in ((2.66, 2.86), (2.86, 3.08)):  # A joint over the copper that one looks up into.
        q = wall_colour(vec((a + b) / 2, 1.5, 0.45)) * vec(0.66, 0.62, 0.56) * 0.9
        k.clay.brush, k.clay.shift = vec(1, 1, 1), vec(0, 0)
        k.clay.face([f.f.at(f.at(u), y, 0.004) for u, y in ((a, 1.46), (b, 1.46), (b, 1.545), (a, 1.545))], f.f.z, [(0, 0)] * 4, None, [q] * 4)
    r.doorways()
    r.windows()
    paving(r)
    puddles(r)
    E, cut = 2.95, 1.90
    foot(r, [(E, 0.47), (E, cut), (cut, E), (0.47, E)], False, 0.035, 0.06, vec(0.105, 0.088, 0.068))
    box = lambda u0, u1, v0, v1: [(u0, v0), (u0, v1), (u1, v1), (u1, v0)]
    for way, loop, reach, *deep in (
        ([(E, 0.47), (E, cut), (cut, E), (0.47, E)], False, 0.16), (about(*WELL, 0.735, 22), True, 0.20), (box(7.425, 8.74, 6.70, 9.74), True, 0.12),
        (box(4.44, 4.86, POSTS[0] - 0.20, POSTS[0] + 0.20), True, 0.11), (box(4.44, 4.86, POSTS[1] - 0.20, POSTS[1] + 0.20), True, 0.11),
        (box(8.24, 8.80, 2.86, 3.60), True, 0.12), (box(8.24, 8.80, 3.90, 4.18), True, 0.12), (box(3.06, 5.04, 0.47, 1.02), True, 0.16),
        (box(2.02, 6.44, 8.95, 9.70), True, 0.16), (box(0.72, 1.38, 6.42, 9.74), True, 0.14), (about(4.62, 1.52, 0.205, 14), True, 0.13), (about(4.10, 2.02, 0.215, 14), True, 0.12),
        *((box(6.98 + e - 0.045, 6.98 + e + 0.045, 9.14 + q - 0.045, 9.14 + q + 0.045), True, 0.11, 0.18) for e, q in ((-0.306, 0.406), (0.406, 0.306), (-0.406, -0.306), (0.306, -0.406))),
        *((box(u - 0.04, u + 0.04, v - 0.04, v + 0.04), True, 0.10, 0.2) for u in (3.55 + 0.30, 5.75 - 0.30) for v in (5.03, 6.27)),
        *((about(3.72 + 0.205 * cos(t), 2.36 - 0.205 * sin(t), 0.02, 8), True, 0.10, 0.18) for t in (0.4 + pi / 6, 0.4 + pi / 6 + 2 * pi / 3, 0.4 + pi / 6 + 4 * pi / 3)),
    ):
        stand(k, way, loop, reach, *deep)
    foot(r, about(*WELL, 0.735, 22), True, 0.035, 0.06)
    for v in POSTS:
        foot(r, [(4.44, v - 0.21), (4.44, v + 0.21), (4.86, v + 0.21), (4.86, v - 0.21)][::1], True, 0.022, 0.05)
    foot(r, [(8.24, 2.86), (8.24, 3.60)][::-1], False, 0.03, 0.06)
    foot(r, [(8.24, 3.92), (8.24, 4.18)][::-1], False, 0.03, 0.05)
    ceiling(r)
    furnace(r)
    steam(r)
    mash_tun(r)
    cooler(r)
    tuns(r)
    well(r)
    water(r)
    # Boiled wort goes from the copper down to the cooler.
    H = HOUSE
    trough(k, H.at(1.45, 1.215, 2.42), H.at(3.72, 0.945, 5.06), 0.18, 0.12, vec(0.120, 0.078, 0.046), WORT * 2.2)
    along = atan2(3.72 - 1.45, 5.06 - 2.42) * 180 / pi
    k.solid(place(1.45, 0, 2.42, along), (-0.13, 0.13), (0.55, 3.48), (0.85, 1.35))
    # One prop under the middle of it, cut from a forked branch.
    m_ = H.at(2.50, 1.075, 3.64)
    for e in (-1, 1):
        rod(k, m_ - UP * 0.16, m_ + H.x * e * 0.13 - H.z * e * 0.11 + UP * 0.06, 0.020, BARK * 1.8, 7, 0.8)
    rod(k, H.at(2.47, -0.01, 3.66), m_ - UP * 0.14, 0.032, BARK * 1.7, 9, 0.85)
    stand(k, about(2.47, 3.66, 0.032, 8), True, 0.06)
    ladle(k, H.at(1.60, 1.325, 2.61), H.at(2.28, 1.268, 1.02), 0.095, COPPER * 0.75)
    stillage(r)
    malt(r)
    wood(r)
    yoke(k, r.w["east"].f.on(r.w["east"].at(3.5), 1.98, 0))
    tools_by_the_fire(r)
    by_the_door(r)
    lights(r)
    board(r)
    over_the_casks(r)
    western_wall(r)
    filling(r)
    draff(r)
    washing_up(r)
    hoist(r)
    on_the_posts(r)
    about_the_floor(r)
    for u, v, c in ((5.55, 7.05, vec(0.150, 0.155, 0.072)), (5.85, 7.07, vec(0.185, 0.140, 0.078)), (6.18, 7.03, vec(0.125, 0.140, 0.064)), (6.5, 7.06, vec(0.190, 0.150, 0.088))):
        bunch(k, H.at(u, 3.20, v), k.r.uniform(0.36, 0.48), c)
    # Who brews here, in this order: one stirs the mash, one the wort in the cooler, and one stands by the copper.
    r.spot("work", MASH_AT[0] + 1.18 * sin(pi / 4), MASH_AT[1] - 1.18 * cos(pi / 4), -45)
    r.spot("work", 4.08, COOLER[3] + 0.38, 180)
    r.spot("work", 3.36, 1.55, -90)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    copper=((4.9, 1.6, 4.3), (1.8, 0.9, 1.7), 60),
    fire=((3.9, 1.35, 3.5), (2.4, 0.55, 2.4), 55),
    well=((5.3, 1.6, 4.2), (7.3, 0.9, 1.6), 62),
    malt=((5.6, 1.6, 7.0), (8.2, 0.5, 8.4), 65),
    casks=((4.0, 1.6, 6.75), (4.3, 0.7, 9.3), 68),
    mash=((3.3, 1.65, 4.3), (1.2, 0.85, 5.5), 65),
    tuns=((2.9, 1.65, 7.3), (1.0, 0.7, 8.3), 65),
    wort=((6.4, 1.6, 5.0), (4.4, 0.8, 5.7), 55),
    kettle=((2.95, 1.80, 2.95), (1.7, 1.05, 1.7), 62),
)
# The room is dark, and the eye gets used to it. The steam throws the light of the fire about, so that no corner is black.
TONE = dict(always=2.35, day=1100.0, glare=2.2, even=0.013, about=0.55)
FILL = [((u, 1.5, v), 15_000) for u in (1.9, 4.6, 7.4) for v in (1.9, 5.0, 8.2)] + [((2.6, 1.0, 7.6), 12_000), ((2.0, 0.8, 4.0), 24_000)]
