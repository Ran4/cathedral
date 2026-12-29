"""River Cartway, which every load from the river comes up by, and the yard behind the bonded warehouse.

What they who live there have at their houses: the lodgers air their beds, the rope-walker hangs new rope out to
dry, and the meat seller has a side of beef in the beam. The warden of the watch has a lame knee, and a rope along
the wall to hold on to. Behind the warehouse two casks of the merchant stand by themselves under a
sail, two in ten, and the boots and the oar of the laundress's husband are where he left them two winters ago.
"""
from math import cos, pi, radians, sin

import numpy as np

import glaziers
import yard
from frame import OLD
from kit import UP, unit, vec
from square import SACKING, bundle

HEMP = vec(0.62, 0.47, 0.30)
WOOL = [vec(0.165, 0.150, 0.125), vec(0.120, 0.085, 0.050), vec(0.095, 0.110, 0.120), vec(0.230, 0.205, 0.160)]
TICKING = vec(0.330, 0.290, 0.215)
IRON = (0.030, 0.029, 0.028)
SAIL = vec(0.205, 0.150, 0.095)


def dull(albedo):
    """A colour for the plain material."""
    return glaziers.colour(albedo)


# What stands and hangs in the open galleries (`lane.gallery`).


def beds(k, h, p, y, out, posts, r):
    """The lodgers' beds, out in the air over the rail, with a blanket here and there and a coat on a post. Its
    left cuff has a red patch."""
    s, (foot, _) = h.side, y
    face, turn = s.moved(out), 0
    for a, b in zip(posts, posts[1:]):
        u, wide = (a + b) / 2 + r.uniform(-0.10, 0.10), min(0.82, b - a - 0.42)
        if turn % 3 == 2:
            from lane import sheet

            line = lambda t, u=u, wide=wide: face.at(u - wide / 2 + wide * t, foot + 1.06, 0.13)
            sheet(k, line, (0, 1), r.uniform(0.70, 0.95), WOOL[int(r.integers(4))], r)
        else:
            mattress(k, face, u, wide, foot + 1.05, r.uniform(0.62, 0.82), r)
        turn += 1
    coat(k, s.frame(posts[2], foot + 2.02, out + 0.17), WOOL[2] * 0.62, r)


def coat(k, f, dye, r):
    """A coat on a stick that hangs from the front of a post: the body, and a sleeve on each side of it."""
    k.pole(f.at(0, 0.12, -0.05), f.at(0, 0.02, 0.0), 0.012, OLD * 0.4, k.oak, 4, 1.0)
    k.pole(f.at(-0.30, -0.02, 0), f.at(0.30, -0.02, 0), 0.016, OLD * 0.5, k.oak, 4, 1.0)
    red = vec(0.300, 0.045, 0.032)
    # Half its breadth at the shoulders, the waist and the hem, how low, and how far it stands out.
    body = [(0.22, 0.0, 0.02), (0.20, -0.42, 0.05), (0.29, -0.98, 0.07)]
    folds = np.linspace(-1, 1, 7)
    for face in (1, -1):
        for (w0, y0, d0), (w1, y1, d1) in zip(body, body[1:]):
            for a, b in zip(folds, folds[1:]):
                wave = lambda t, d: face * (d + 0.018 * sin(5.5 * t + 1.0) * (1 if d > 0.03 else 0))
                k.cloth.brush, k.cloth.shift = dye * (0.90 + 0.20 * (folds.tolist().index(a) % 2)) / yard.CANVAS, np.zeros(2)
                k.cloth.face([f.at(w0 * a, y0, wave(a, d0)), f.at(w0 * b, y0, wave(b, d0)), f.at(w1 * b, y1, wave(b, d1)), f.at(w1 * a, y1, wave(a, d1))], f.z * face, [(w0 * a, -y0), (w0 * b, -y0), (w1 * b, -y1), (w1 * a, -y1)])
    for way in (-1, 1):
        sleeve = [f.at(way * 0.20, -0.04, 0.03), f.at(way * 0.33, -0.30, 0.06), f.at(way * 0.36, -0.62, 0.05)]
        k.pole(sleeve[0], sleeve[1], 0.075, dye, k.cloth, 6, 0.90, ends=False)
        k.pole(sleeve[1], sleeve[2], 0.068, dye * 0.95, k.cloth, 6, 0.92, ends=False)
        if way == 1:
            # The cuff on his left, as he wears it.
            k.pole(f.at(0.352, -0.52, 0.053), f.at(0.361, -0.645, 0.049), 0.074, red, k.cloth, 6, 1.0, ends=False, spread=0.02)


def mattress(k, face, u, wide, y, deep, r):
    """A sack of straw, folded over the rail. It is thick, and striped."""
    thick, back = 0.075, 0.30
    side = [(-0.10, -back), (-0.10 - thick * 0.2, 0.0), (0.02, thick), (0.13 + thick, 0.02), (0.13 + thick * 1.25, -deep * 0.55), (0.13 + thick * 0.75, -deep), (0.12, -deep)]
    n = 6
    for i in range(n):
        x0, x1 = u - wide / 2 + wide * i / n, u - wide / 2 + wide * (i + 1) / n
        k.cloth.brush, k.cloth.shift = (TICKING if i % 2 else TICKING * vec(0.55, 0.60, 0.72)) * r.uniform(0.92, 1.05) / yard.CANVAS, np.zeros(2)
        run = 0.0
        for (d0, y0), (d1, y1) in zip(side, side[1:]):
            long = float(np.hypot(d1 - d0, y1 - y0))
            q = [(x0, d0, y0, run), (x1, d0, y0, run), (x1, d1, y1, run + long), (x0, d1, y1, run + long)]
            way = face.out * (y0 - y1) + UP * (d1 - d0)
            k.cloth.face([face.at(a, y + c, b) for a, b, c, _ in q], way, [(a, e) for a, _, _, e in q])
            run += long
    for e, way in ((u - wide / 2, -1), (u + wide / 2, 1)):
        k.cloth.brush = TICKING * 0.8 / yard.CANVAS
        front = side[3:6]
        inner = [(0.12, 0.02), (0.12, -deep * 0.55), (0.12, -deep)]
        for i in range(2):
            q = [front[i], front[i + 1], inner[i + 1], inner[i]]
            k.cloth.face([face.at(e, y + c, b) for b, c in q], face.along * way, [(b, -c) for b, c in q])


def goods(k, h, p, y, out, posts, r):
    """What a merchant has up there, out of the wet: bales in heaps that show over the rail, casks on their ends in
    two layers, and a cloth of the south to look at, over the rail."""
    s, (foot, head) = h.side, y
    turn = int(r.integers(2))
    for a, b in zip(posts, posts[1:]):
        u = (a + b) / 2
        if a < p.mid < b:
            # Before the door there is only the way out to it.
            continue
        if turn % 2:
            # The upper ones stand on a plank, so that one sees them from below.
            k.beam(s.at(a + 0.16, foot + 0.86, out - 0.32), s.at(b - 0.16, foot + 0.86, out - 0.32), 0.42, 0.06, OLD * 0.7, chip=0)
            for across, up in ((-0.27, 0.03), (0.27, 0.03), (-0.31, 0.90), (0.24, 0.90)):
                keg(k, s.frame(u + across, foot + up, out - 0.32), r)
        else:
            wide = min(1.0, b - a - 0.40)
            for n in range(4 if head - foot > 2.5 else 3):
                f = s.frame(u + r.uniform(-0.06, 0.06), foot + 0.03 + 0.42 * n, out - 0.36 + r.uniform(-0.03, 0.03))
                bundle(k, f, (wide * (1 - 0.04 * n), 0.42, 0.52), SACKING * r.uniform(1.25, 1.9), int(r.integers(900)), cords=(1, 1), n=2, soft=0.09)
        turn += 1
    if h.parts.index(p):
        return
    from lane import sheet

    a, b = posts[-2], posts[-1]
    cloth = lambda t: s.moved(out).at(a + 0.25 + (b - a - 0.5) * t, foot + 1.06, 0.13)
    sheet(k, cloth, (0, 1), 0.72, vec(0.120, 0.044, 0.034), r)


def keg(k, f, r):
    """A small cask on its end. One sees it from below, over a rail."""
    k.tint(k.oak, OLD * r.uniform(0.85, 1.15), 0.1)
    k.lathe(k.oak, f, [(0.205, 0.0), (0.25, 0.31), (0.21, 0.62), (0.0, 0.60)], n=9)
    for y, wide in ((0.13, 0.226), (0.48, 0.229)):
        k.dark.brush = dull((0.016, 0.015, 0.014))
        k.lathe(k.dark, f, [(wide + 0.012, y - 0.02), (wide + 0.012, y + 0.02)], n=9)


def hanks(k, h, r):
    """New rope in hanks along the whole front, to dry in the wind."""
    s = h.side
    for p in h.parts:
        foot, out = p.feet[1], p.outs[1]
        y, d = foot + 0.42, out + 0.17
        k.pole(s.at(p.a + 0.10, y, d), s.at(p.b - 0.10, y, d), 0.030, OLD * 0.5, k.oak, 6, 1.0)
        for t in (0.04, 0.5, 0.96):
            u = p.a + p.wide * t
            k.beam(s.at(u, y - 0.03, out), s.at(u, y - 0.03, d + 0.05), 0.06, 0.07, p.oak * 0.8, chip=0)
        u = p.a + 0.34
        while u < p.b - 0.30:
            hank(k, s.frame(u, y + 0.03, d), r.uniform(0.56, 0.74), HEMP * r.uniform(0.75, 1.12), r)
            u += r.uniform(0.27, 0.36) if r.random() < 0.88 else r.uniform(0.6, 0.9)


def hank(k, f, long, tone, r):
    """Rope that is wound up, hung by its middle and tied round its waist: many turns that lie close together."""
    wide = r.uniform(0.070, 0.085)
    thick = 0.040
    for side in (-1, 1):
        k.pole(f.at(side * 0.022, 0.02, 0.0), f.at(side * wide * 0.55, -long * 0.34, 0.01), thick * 0.95, tone * r.uniform(0.9, 1.1), k.sack, 5, 1.0, ends=False, spread=0.06)
        k.pole(f.at(side * wide * 0.50, -long * 0.34, 0.01), f.at(side * wide, -long * 0.80, 0.01), thick, tone * r.uniform(0.9, 1.1), k.sack, 5, 1.0, ends=False, spread=0.06)
        k.pole(f.at(side * wide, -long * 0.79, 0.01), f.at(side * 0.018, -long * 0.97, 0.01), thick, tone * 0.92, k.sack, 5, 0.95, ends=False, spread=0.06)
    k.pole(f.at(0, -long * 0.30, 0.03), f.at(0, -long * 0.90, 0.03), thick * 0.9, tone * 0.82, k.sack, 5, 1.0, ends=False, spread=0.06)
    # The turn round it.
    k.plain(k.sack, f, (-wide - 0.012, wide + 0.012), (-long * 0.42, -long * 0.31), (-0.045, 0.072), tone * 0.72, skip="")


# Half an ox that hangs by a hind leg: how far down in parts of its length, how far its back and its belly stand from the rope,
# and how thick it is there.
OX = [
    (0.000, 0.010, 0.022, 0.013), (0.010, 0.023, 0.031, 0.024), (0.038, 0.021, 0.023, 0.022), (0.052, 0.017, 0.018, 0.019), (0.105, 0.016, 0.016, 0.017),
    (0.150, 0.022, 0.019, 0.022), (0.172, 0.035, 0.022, 0.027), (0.205, 0.031, 0.031, 0.034), (0.250, 0.060, 0.062, 0.060), (0.310, 0.106, 0.108, 0.094),
    (0.370, 0.134, 0.130, 0.112), (0.430, 0.141, 0.128, 0.108), (0.490, 0.140, 0.124, 0.096), (0.550, 0.139, 0.142, 0.090), (0.620, 0.141, 0.174, 0.094),
    (0.700, 0.143, 0.196, 0.100), (0.770, 0.141, 0.198, 0.102), (0.830, 0.133, 0.176, 0.100), (0.880, 0.120, 0.132, 0.090), (0.930, 0.104, 0.090, 0.074),
    (0.975, 0.092, 0.062, 0.062), (1.000, 0.080, 0.046, 0.048),
]
LEAN, DEEP, FAT, BONE = vec(0.120, 0.026, 0.019), vec(0.040, 0.009, 0.007), vec(0.290, 0.198, 0.110), vec(0.278, 0.222, 0.148)
HOOF, HAIR = vec(0.030, 0.024, 0.019), vec(0.085, 0.042, 0.022)
RIBS, CHEST = 10, (0.535, 0.845)


def beef(k, f, size):
    """Half an ox by a hind leg. `x` goes from its back to its belly, and `z` out through its side: the other way one looks into
    it, on the ribs. It has its hooves on, and the foreleg stands out, for nobody takes a sack for something with a hoof."""
    long = size[1]
    ox = np.array(OX)
    at = lambda t: [float(np.interp(t, ox[:, 0], ox[:, j])) for j in (1, 2, 3)]
    own = np.random.default_rng(11)
    m = k.dark
    m.shift = np.zeros(2)
    m.brush = np.ones(3)

    def hide(t, a):
        """The outer side, `a` from the back at 0 to the belly at 1. The shoulder swells where the foreleg begins."""
        back, belly, thick = at(t)
        turn = pi * a
        swell = 0.040 * np.exp(-(((t - 0.795) / 0.055) ** 2) - ((a - 0.66) / 0.20) ** 2) * sin(turn) ** 0.5
        return vec((belly - back) / 2 - (back + belly) / 2 * cos(turn), 1 - t, thick * sin(turn) ** 0.62 + swell) * long

    def hollow(t, a):
        """The side that was sawn: round down the leg, then flat, and hollow where the ribs are."""
        back, belly, thick = at(t)
        x = -back + (back + belly) * a
        inside = thick * max(0.0, 1 - (2 * a - 1) ** 2) ** 0.31
        room = np.clip((t - CHEST[0] + 0.095) / 0.12, 0, 1) * np.clip((CHEST[1] + 0.05 - t) / 0.06, 0, 1)
        leg = np.clip((0.27 - t) / 0.08, 0, 1)
        return vec(x, 1 - t, inside * (0.80 * room * np.clip((a - 0.15) / 0.13, 0, 1) - 0.9 * leg)) * long

    def sheet(place, ts, many, way, colour):
        """The skin over a grid, with the corners of each piece in their own colour."""
        grid = [[place(t(j / many), j / many) for j in range(many + 1)] for t in ts]
        for i in range(len(ts) - 1):
            for j in range(many):
                ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                p = [grid[a][b] for a, b in ring]
                n = np.cross(p[2] - p[0], p[3] - p[1])
                n = n if n[2] * way > 0 or abs(n[2]) < 1e-9 and n[1] < 0 else -n
                m.face([f.at(*q) for q in p], f.way(*n), [(0, 0)] * 4, tones=[dull(colour(i, ts[a](b / many), b / many)) for a, b in ring])

    def foot(t):
        """The hoof, a rim of the skin above it, and the bare shank."""
        return HOOF if t < 0.045 else HAIR if t < 0.060 else BONE * 0.95

    # A rib and then a gap, on and on, that bend down towards the belly.
    slant = lambda t: (lambda a: t + (0.050 * a + 0.030 * sin(pi * a)) * np.clip((t - 0.47) / 0.06, 0, 1) * np.clip((0.93 - t) / 0.06, 0, 1))
    rows = [*ox[:12, 0], 0.490]
    kinds = ["foot"] * 7 + ["meat"] * 5
    step, ends = (CHEST[1] - CHEST[0]) / RIBS, own.uniform(0.66, 0.90, 60)
    for i in range(RIBS):
        a, b = own.uniform(-0.10, 0.10), own.uniform(0.40, 0.62)
        rows += [CHEST[0] + step * (i + a), CHEST[0] + step * (i + a + b)]
        kinds += ["meat" if i == 0 else "gap", "rib"]
    rows += [CHEST[1] + 0.008, 0.890, 0.930, 0.975, 1.0]
    kinds += ["gap"] + ["meat"] * 4

    def outer(i, t, a):
        kind = kinds[i]
        if kind == "foot":
            return foot((rows[i] + rows[i + 1]) / 2)
        # It was a lean ox: below the fat of the back its ribs show from this side too, but for the last two, that the shoulder covers.
        if kind in ("rib", "gap") and 0.20 < a < 0.80 and i < len(kinds) - 9:
            return (FAT if kind == "rib" else LEAN) * (1.0 - 0.25 * abs(a - 0.45))
        # Fat over the back and the loin, and red where the legs and the neck begin.
        fat = np.clip((t - 0.25) / 0.08, 0, 1) * np.clip((0.90 - t) / 0.08, 0, 1) * np.clip((0.90 - a) / 0.50, 0.20, 1)
        fat *= 0.78 + 0.22 * sin(31 * t + 5 * a) * cos(9 * a - 13 * t)
        return LEAN * (1 - fat) + FAT * fat

    def inner(i, t, a):
        kind = kinds[i]
        if kind == "foot":
            return foot((rows[i] + rows[i + 1]) / 2)
        # The spine is sawn through, and the fat goes along the edge of the meat.
        if a < 0.13:
            return FAT if t < 0.47 else BONE * (1.0 if i % 2 else 0.62)
        if kind == "meat":
            # The fat round the kidney.
            lump = np.exp(-(((t - 0.500) / 0.045) ** 2) - ((a - 0.33) / 0.22) ** 2)
            return FAT * 0.9 if a > 0.88 else LEAN * (0.85 + 0.30 * sin(37 * t + 7 * a)) * (1 - 0.6 * lump) + FAT * 0.6 * lump
        if a > ends[i // 2]:
            return LEAN * 0.55 + FAT * 0.45
        return BONE * (1.12 - 0.35 * a) if kind == "rib" else DEEP

    sheet(hide, [slant(t) for t in rows], 8, 1, outer)
    sheet(hollow, [slant(t) for t in rows], 7, -1, inner)
    m.face([f.at(*hide(0.0, j / 8)) for j in range(9)] + [f.at(*hollow(0.0, j / 7)) for j in range(6, 0, -1)], f.y, [(0, 0)] * 15, tones=[dull(HOOF)] * 15)
    # The seams of fat between the great muscles of the thigh.
    lay = lambda t, a: f.at(*(hollow(t, a) - vec(0, 0, 0.0022 * long)))
    for (t0, a0), (t1, a1), (t2, a2) in (((0.300, 0.40), (0.360, 0.60), (0.430, 0.66)), ((0.300, 0.66), (0.350, 0.76), (0.400, 0.80))):
        line = [((1 - s) ** 2 * t0 + 2 * s * (1 - s) * t1 + s * s * t2, (1 - s) ** 2 * a0 + 2 * s * (1 - s) * a1 + s * s * a2) for s in np.linspace(0, 1, 5)]
        for (t, a), (t_, a_) in zip(line, line[1:]):
            m.face([lay(t, a - 0.012), lay(t, a + 0.012), lay(t_, a_ + 0.012), lay(t_, a_ - 0.012)], -f.z, [(0, 0)] * 4, tones=[dull(FAT * 0.85)] * 4)

    # The foreleg, from the shoulder over the knee to the hoof.
    leg = [
        (0.110, 0.795, 0.070, 0.058), (0.180, 0.826, 0.066, 0.052), (0.238, 0.858, 0.060, 0.038), (0.276, 0.890, 0.056, 0.025), (0.290, 0.908, 0.055, 0.024),
        (0.306, 0.936, 0.054, 0.0165), (0.318, 0.960, 0.053, 0.0185), (0.324, 0.970, 0.053, 0.0235), (0.336, 0.994, 0.053, 0.0285),
    ]
    hue = [LEAN, LEAN * 0.8 + FAT * 0.2, LEAN * 0.9, BONE * 0.8 + LEAN * 0.2, BONE, BONE * 0.95, BONE * 0.7 + HAIR * 0.3, HOOF, HOOF]
    # Close rings where it leaves the body, so that it follows the wall between the ribs and the hide.
    ways = np.r_[np.linspace(0, 2, 8), 3:len(leg)]
    leg = np.stack([np.interp(ways, range(len(leg)), row) for row in np.array(leg).T], 1)
    hue = np.stack([np.interp(ways, range(len(hue)), row) for row in np.array(hue).T], 1)
    rings, hidden = [], set()
    line = np.array([(x, 1 - t, z) for x, t, z, _ in leg]) * long
    for (_, _, _, wide), o, along in zip(leg, line, np.gradient(line, axis=0)):
        along /= np.linalg.norm(along)
        side = np.cross(along, (0, 0, 1.0))
        side /= np.linalg.norm(side)
        up = np.cross(side, along)
        ring = [o + (side * cos(e) + up * sin(e)) * wide * long for e in np.linspace(0, 2 * pi, 8)[:-1]] + [o]
        # It begins in the meat: there it must not come through between the ribs, nor stand open on the outer side.
        for q in ring:
            t_ = 1 - q[1] / long
            back, belly, _ = at(t_)
            a = (q[0] / long + back) / (back + belly)
            if 0 < a < 1:
                skin = hide(t_, np.arccos(1 - 2 * a) / pi)[2] - 0.004 * long
                q[2] = max(q[2] if rings else min(q[2], skin), min(hollow(t_, a)[2] + 0.010 * long, skin))
                if q[2] <= skin + 1e-9 and a < 0.95:
                    hidden.add(tuple(q))
        rings.append(ring)
    for (p, a), (q, b) in zip(zip(rings, hue), zip(rings[1:], hue[1:])):
        for i in range(7):
            j = (i + 1) % 7
            ring = [p[i], p[j], q[j], q[i]]
            if all(tuple(e) in hidden for e in ring):
                continue
            n = np.cross(ring[2] - ring[0], ring[3] - ring[1])
            n = n if n @ (sum(ring) / 4 - (p[7] + q[7]) / 2) > 0 else -n
            m.face([f.at(*e) for e in ring], f.way(*n), [(0, 0)] * 4, tones=[dull(e) for e in (a, a, b, b)])
    m.face([f.at(*e) for e in rings[-1][:7]], f.way(0.3, -1.0, 0), [(0, 0)] * 7, tones=[dull(HOOF * 0.7)] * 7)
    # The neck was cut across, and one stands under it.
    neck = [hide(1.0, j / 8) for j in range(9)]
    m.face([f.at(*q) for q in neck], -f.y, [(0, 0)] * 9, tones=[dull(LEAN * 0.8)] * 9)
    m.face([f.at(*(vec(-0.026 + 0.016 * cos(e), -0.0012, 0.022 + 0.011 * sin(e)) * long)) for e in np.linspace(0, 2 * pi, 7)[:-1]], -f.y, [(0, 0)] * 6, tones=[dull(BONE)] * 6)
    # The rope goes round the leg over the hoof, and up on both sides of it.
    for y in (0.066, 0.079):
        ring = [f.at(*(vec(0.024 * cos(e), 1 - y, 0.001 + 0.024 * sin(e)) * long)) for e in np.linspace(0, 2 * pi, 7)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.015, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False, spread=0.0)
    for way in (-1, 1):
        k.rope([f.at(0, long * 1.055, 0), f.at(0, long * 0.985, way * 0.032 * long), f.at(0, long * 0.930, way * 0.024 * long)], 0.017, base=(0.30, 0.22, 0.145), n=4)


# What stands on the ground or lies on the wall (`glaziers.stand`). `f` is at the wall, and its z goes out.


def drape(casks, wide, deep, turn, shift, r, cell=0.105, stiff=0.8, room=0.024):
    """An old sail that falls over the `casks` (their places, half their breadth and how high) and is lashed round them: the places of
    its corners in a grid, and how it lay before. It is let down as cloth, for no curve by hand has the folds that a rope
    makes."""
    nu, nv = round(wide / cell), round(deep / cell)
    flat = np.array([[(-wide / 2 + wide * i / nu, -deep / 2 + deep * j / nv) for j in range(nv + 1)] for i in range(nu + 1)])
    c, s = cos(turn), sin(turn)
    high = max(e[3] for e in casks)
    p = np.stack([flat[..., 0] * c - flat[..., 1] * s + shift[0], np.full(flat.shape[:2], high + 0.03), flat[..., 0] * s + flat[..., 1] * c + shift[1]], -1)
    p[..., 1] += r.uniform(-0.004, 0.004, p.shape[:2])
    old = p.copy()
    # What holds each thread to the next, the slope between them, and the stiffness of the canvas.
    ties = []
    for di, dj, hard in ((1, 0, 1.0), (0, 1, 1.0), (1, 1, 0.35), (1, -1, 0.35), (2, 0, stiff), (0, 2, stiff)):
        for first in range(2 * max(di, 1) if di else 2 * dj):
            i, j = np.meshgrid(np.arange(nu + 1 - di), np.arange(max(0, -dj), nv + 1 - max(0, dj)), indexing="ij")
            step = (i // max(di, 1)) % 2 + 2 * (i % di) if di == 2 else (i % 2 if di else ((j // dj) % 2 + 2 * (j % dj) if dj == 2 else j % 2))
            on = step == first
            if on.any():
                a, b = (i[on], j[on]), (i[on] + di, j[on] + dj)
                ties.append((a, b, np.linalg.norm(flat[a] - flat[b], axis=1), hard))
    for n in range(900):
        speed = (p - old) * 0.965
        old = p.copy()
        p += speed
        p[..., 1] -= 0.0011
        lash = np.clip((n - 420) / 200, 0, 1)
        for _ in range(3):
            for a, b, long, hard in ties:
                d = p[b] - p[a]
                far = np.linalg.norm(d, axis=1)
                # Cloth can be pushed together, but not drawn out.
                pull = d * ((far - long) / np.maximum(far, 1e-9) * 0.5 * np.where(far > long, 1.0, 0.25) * hard)[:, None]
                p[a] += pull
                p[b] -= pull
            for x, z, wide_, high in casks:
                d = np.stack([p[..., 0] - x, p[..., 2] - z], -1)
                away = np.linalg.norm(d, axis=-1)
                within = (away < wide_) & (p[..., 1] < high)
                over = within & (high - p[..., 1] < np.minimum(wide_ - away, 0.09) + 0.02)
                p[..., 1] = np.where(over, high, p[..., 1])
                side = within & ~over
                out = wide_ / np.maximum(away, 1e-6)
                p[..., 0], p[..., 2] = np.where(side, x + d[..., 0] * out, p[..., 0]), np.where(side, z + d[..., 1] * out, p[..., 2])
            if lash > 0:
                # The rope: whatever hangs in its way comes in against the casks.
                a, b = casks[0][:2], casks[-1][:2]
                line = np.array(b) - np.array(a)
                q = np.stack([p[..., 0] - a[0], p[..., 2] - a[1]], -1)
                t = np.clip((q @ line) / (line @ line), 0, 1)
                off = q - t[..., None] * line
                away = np.linalg.norm(off, axis=-1)
                near = np.exp(-(((p[..., 1] - LASHED) / 0.070) ** 2))
                most = casks[0][2] + room + 0.5 * (1 - lash)
                back = np.where(away > most, 1 - (1 - most / np.maximum(away, 1e-6)) * near, 1.0)
                p[..., 0], p[..., 2] = a[0] + t * line[0] + off[..., 0] * back, a[1] + t * line[1] + off[..., 1] * back
                # And the one that goes over draws it down between them.
                between = np.exp(-((p[..., 2] / 0.060) ** 2)) * (p[..., 1] > LASHED + 0.1)
                p[..., 1] -= np.maximum(p[..., 1] - 0.70, 0) * between * 0.25 * lash
            p[..., 1] = np.maximum(p[..., 1], 0.012)
        ground = p[..., 1] < 0.02
        old[ground] = p[ground]
    return p, flat


LASHED = 0.47


def tuns(k, f, r):
    """Two casks of the merchant with an old sail over them, lashed down, so that nobody has to ask. It hangs askew, lowest
    to the yard, and their feet show."""
    for z in (-0.355, 0.350):
        # As far up as one can look in under the sail.
        g = f.on(r.uniform(-0.02, 0.02), 0, z)
        k.tint(k.oak, OLD * 0.42, 0.1)
        k.lathe(k.oak, g, [(0.30 * (0.93 + 0.09 * sin(pi * t)), 0.92 * t) for t in (0.0, 0.2, 0.4, 0.6)], 12)
        for t in (0.13, 0.36):
            k.tint(k.iron, (1.6, 1.3, 1.1), 0.1)
            at = 0.30 * (0.93 + 0.09 * sin(pi * t)) + 0.006
            k.lathe(k.iron, g, [(at, 0.92 * t - 0.02), (at + 0.004, 0.92 * t), (at, 0.92 * t + 0.02)], 12)
    own = np.random.default_rng(int(1e6 * r.uniform(0, 6, 2)[0]))
    casks = [(0.0, -0.355, 0.316, 0.930), (0.0, 0.350, 0.316, 0.800)]
    p, flat = drape(casks, 1.66, 2.10, radians(6), (0.07, -0.04), own)
    # It stays on the ground that the casks have.
    p[..., 0], p[..., 2] = np.clip(p[..., 0], -0.475, 0.485), np.clip(p[..., 2], -0.875, 0.900)
    along, down = np.gradient(p, axis=0), np.gradient(p, axis=1)
    out = np.cross(down, along)
    out /= np.maximum(np.linalg.norm(out, axis=2), 1e-9)[..., None]
    nu, nv = p.shape[0] - 1, p.shape[1] - 1
    # Soot and rain, and the earth along its hem.
    dirt = own.uniform(0.86, 1.06, (nu + 1, nv + 1)) * (0.62 + 0.38 * np.clip(p[..., 1] / 0.45, 0, 1))
    m = k.cloth
    for i in range(nu):
        for j in range(nv):
            ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            patch = 5 <= i < 8 and 17 <= j < 20
            # One looks in under its hem, and into a fold that hangs over.
            middle = sum(p[q] for q in ring) / 4
            away = middle - vec(0, min(middle[1], 0.80), np.clip(middle[2], -0.355, 0.350))
            hem = max(p[q][1] for q in ring) < LASHED + 0.10 or min(out[q] @ away for q in ring) < 0.20 * np.linalg.norm(away)
            for face in (1, -1) if hem else (1,):
                m.brush, m.shift = SAIL / yard.CANVAS * (vec(0.78, 0.74, 0.68) if patch else 1.0) * (1.0 if face > 0 else 0.5), np.zeros(2)
                for part in ((0, 1, 2), (0, 2, 3)):
                    q = [ring[e] for e in part]
                    m.face([f.at(*(p[e] + out[e] * 0.004 * face)) for e in q], f.way(*(sum(out[e] for e in q) * face)), [flat[e] for e in q], normals=[f.way(*(out[e] * face)) for e in q], tones=[dirt[e] for e in q])
    # The cloths it was sewn from.
    for j in (round(nv * 0.24), round(nv * 0.72)):
        for i in range(nu):
            a, b = (p[e, j] + out[e, j] * 0.007 for e in (i, i + 1))
            side = unit(np.cross(b - a, out[i, j])) * 0.006
            m.brush = SAIL / yard.CANVAS * 0.45
            m.face([f.at(*q) for q in (a - side, a + side, b + side, b - side)], f.way(*out[i, j]), [(0, 0)] * 4)
    lashings(k, f, p)


def taut(p, height, across):
    """How a tight rope runs round the sail `p` in a plane: from hill to hill, and never in under a fold. `height` tells how far
    a place lies over the plane, and `across` where it lies in it. The rope is as thick as three such planes."""
    tri = np.concatenate([np.stack([p[:-1, :-1], p[1:, :-1], p[1:, 1:]], 2).reshape(-1, 3, 3), np.stack([p[:-1, :-1], p[1:, 1:], p[:-1, 1:]], 2).reshape(-1, 3, 3)])
    found = []
    for up in (-0.014, 0.0, 0.014):
        for a, b in ((0, 1), (1, 2), (2, 0)):
            q0, q1 = tri[:, a], tri[:, b]
            h0, h1 = height(q0) - up, height(q1) - up
            cut = h0 * h1 < 0
            found.append(across(q0[cut] + (q1 - q0)[cut] * (h0 / np.where(cut, h0 - h1, 1.0))[cut][:, None]))
    dots = sorted(map(tuple, np.concatenate(found).round(4).tolist()))
    turned = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    rim = []
    for row in (dots, dots[::-1]):
        half = []
        for q in row:
            while len(half) > 1 and turned(half[-2], half[-1], q) <= 0:
                half.pop()
            half.append(q)
        rim += half[:-1]
    kept = rim[:1]
    for q in rim[1:]:
        if np.hypot(q[0] - kept[-1][0], q[1] - kept[-1][1]) > 0.045:
            kept.append(q)
    return np.array(kept)


def lashings(k, f, p):
    """The rope round both casks, twice, one over the sail between them, and the knot."""

    def path(places):
        for q0, q1 in zip(places, places[1:]):
            k.pole(f.at(*q0), f.at(*q1), 0.0140, HEMP, k.rope_batch, 4, 1.0, ends=False, spread=0.0)

    for y, tilt in ((LASHED + 0.014, 0.045), (LASHED - 0.024, -0.030)):
        ring = taut(p, lambda q, y=y, tilt=tilt: q[:, 1] - y - tilt * q[:, 2], lambda q: q[:, [0, 2]])
        ring = ring * (1 + 0.012 / np.maximum(np.hypot(*ring.T), 0.1))[:, None]
        ring = [vec(x, y + tilt * z, z) for x, z in ring]
        path(ring + ring[:1])
    # Over the sail, down between the casks, and made fast to the others.
    ring = taut(p, lambda q: q[:, 2], lambda q: q[:, [0, 1]])
    ring = [vec(x + 0.012 * x / np.hypot(x, y - LASHED), y + 0.012 * (y - LASHED) / np.hypot(x, y - LASHED), 0.0) for x, y in ring[np.argsort(-ring[:, 0])] if y > LASHED + 0.05]
    low = lambda way: vec(way * 0.362, LASHED, 0.0)
    path([low(1)] + ring + [low(-1)])
    for way in (-1, 1):
        k.pole(f.at(*(low(1) + vec(0.012, 0.02, 0.03 * way))), f.at(*(low(1) + vec(0.03, -0.16 - 0.03 * way, 0.06 * way))), 0.012, HEMP, k.rope_batch, 4, 0.8, spread=0.0)
    k.pole(f.at(*(low(1) + vec(0.004, -0.03, -0.028))), f.at(*(low(1) + vec(0.004, 0.032, 0.028))), 0.026, HEMP * 0.9, k.rope_batch, 5, 1.0, spread=0.0)


def boots(k, f, r):
    """A pair of high boots on a shelf by the door, with their toes to one side. Nobody has worn them for long."""
    k.plain(k.oak, f, (-0.30, 0.30), (0.30, 0.33), (0.0, 0.145), OLD * 0.42, skip="b", grain=0)
    for x in (-0.22, 0.20):
        k.plain(k.oak, f, (x - 0.02, x + 0.02), (0.18, 0.30), (0.0, 0.10), OLD * 0.36, skip="b")
    for x, z in ((-0.10, 0.045), (0.12, 0.10)):
        g = f.on(x, 0.33, z)
        k.dark.shift = np.zeros(2)
        tone = dull(vec(0.036, 0.026, 0.019) * r.uniform(0.85, 1.15))
        k.dark.brush = tone
        k.lathe(k.dark, g, [(0.040, 0.0), (0.043, 0.10), (0.040, 0.24), (0.050, 0.40), (0.040, 0.40), (0.0, 0.32)], n=7)
        k.plain(k.dark, g, (-0.17, 0.02), (0.0, 0.075), (-0.036, 0.036), tone, skip="d", spread=0.05)


def oar(k, f, r):
    """An oar that stands on its handle by the door, in a loop of rope on a nail."""
    lean = lambda y: 0.035 * (y / 2.9)
    k.pole(f.at(lean(0.02), 0.02, 0.085), f.at(lean(2.15), 2.15, 0.070), 0.027, OLD * 0.72, k.oak, 6, 1.0)
    k.plain(k.oak, f.on(lean(2.1), 2.1, 0.066, roll=-0.7), (-0.080, 0.080), (0.0, 0.82), (-0.014, 0.014), OLD * 0.70, skip="", grain=1)
    for a, b in (((-0.05, 0.02), (-0.045, 0.125)), ((-0.045, 0.125), (0.085, 0.125)), ((0.085, 0.125), (0.09, 0.02))):
        k.pole(f.at(a[0], 1.52, a[1]), f.at(b[0], 1.52, b[1]), 0.011, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def millstone(k, f, r):
    """A stone that has ground its last corn, against the miller's wall."""
    g = f.on(0, 0.50, 0.062, pitch=-4.5).on(pitch=90)
    wide, tone = 0.49, vec(0.62, 0.55, 0.46)
    k.tint(k.cut, tone, 0.04)
    k.lathe(k.cut, g, [(wide, -0.052), (wide, 0.048), (wide * 0.97, 0.056), (0.085, 0.056)], n=22)
    k.dark.brush = dull((0.012, 0.011, 0.010))
    k.lathe(k.dark, g, [(0.085, 0.056), (0.0, 0.010)], n=10)
    # The furrows go out from its eye.
    for i in range(10):
        t = 2 * pi * i / 10
        a, b = (cos(t) * 0.10, sin(t) * 0.10), (cos(t + 0.34) * wide * 0.93, sin(t + 0.34) * wide * 0.93)
        q0, q1 = g.at(a[0], 0.0575, a[1]), g.at(b[0], 0.0575, b[1])
        side = np.cross(q1 - q0, g.y)
        side = side / np.linalg.norm(side) * 0.011
        k.cut.brush, k.cut.shift = tone * 0.42, np.zeros(2)
        k.cut.quad(q0 - side, q1 - side, q1 + side, q0 + side, normal=g.y)


def halberds(k, f, r):
    """The arms of the watch, upright in a rack on the wall."""
    tone = OLD * 0.34
    for y in (0.42, 1.52):
        k.plain(k.oak, f, (-0.66, 0.66), (y, y + 0.10), (0.0, 0.075), tone, skip="b", grain=0)
    steel = dull((0.085, 0.085, 0.083))
    for i, x in enumerate((-0.48, -0.16, 0.16, 0.48)):
        if i == 2:
            # One of them is out.
            continue
        top = 2.18 + r.uniform(-0.03, 0.03)
        k.pole(f.at(x, 0.06, 0.105), f.at(x, top, 0.105), 0.017, OLD * 0.62, k.oak, 5, 1.0)
        k.pole(f.at(x, top, 0.105), f.at(x, top + 0.30, 0.105), 0.020, steel, k.dark, 4, 0.1)
        blade = [(0.02, -0.10), (0.17, -0.15), (0.20, 0.02), (0.15, 0.13), (0.02, 0.06)]
        k.dark.brush, k.dark.shift = steel, np.zeros(2)
        for z, way in ((0.111, 1), (0.099, -1)):
            k.dark.face([f.at(x + a, top - 0.02 + b, z) for a, b in blade], f.z * way, blade)
        hook = [(-0.02, 0.02), (-0.15, -0.05), (-0.02, -0.05)]
        k.dark.face([f.at(x + a, top + b, 0.111) for a, b in hook], f.z, hook)


def hand_rope(k, f, r):
    """A thick rope through iron rings along the wall, at the height of a hand, from the door to the corner."""
    iron = dull(IRON)
    xs = np.linspace(-1.75, 1.75, 5)
    for a, b in zip(xs, xs[1:]):
        path = [f.at(a + (b - a) * t, 1.00 - 0.10 * 4 * t * (1 - t), 0.095) for t in np.linspace(0, 1, 5)]
        for q0, q1 in zip(path, path[1:]):
            k.pole(q0, q1, 0.024, HEMP * 0.62, k.sack, 5, 1.0, ends=False, spread=0.05)
    for x in xs:
        k.pole(f.at(x, 1.03, 0.0), f.at(x, 1.03, 0.11), 0.014, iron, k.dark, 4, 1.0)
        for t in range(6):
            a, b = 2 * pi * t / 6, 2 * pi * (t + 1) / 6
            k.pole(f.at(x, 1.0 + 0.045 * cos(a), 0.095 + 0.045 * sin(a)), f.at(x, 1.0 + 0.045 * cos(b), 0.095 + 0.045 * sin(b)), 0.009, iron, k.dark, 4, 1.0, ends=False)


def roll(k, f, r):
    """The roll of the watch: a board with a peg for each man, and a tally of wood on it when he is on his round."""
    k.plain(k.oak, f, (-0.42, 0.42), (1.18, 1.98), (0.0, 0.035), OLD * 0.40, skip="b")
    k.plain(k.oak, f, (-0.50, 0.50), (1.98, 2.05), (0.0, 0.13), OLD * 0.36, skip="b", grain=0)
    for j in range(3):
        for i in range(5):
            x, y = -0.32 + 0.16 * i, 1.84 - 0.24 * j
            k.pole(f.at(x, y, 0.035), f.at(x, y + 0.01, 0.085), 0.009, OLD * 0.6, k.oak, 4, 1.0)
            if r.random() < 0.6:
                k.plain(k.oak, f.on(x, y - 0.02, 0.055, roll=r.uniform(-7, 7)), (-0.032, 0.032), (-0.13, 0.015), (-0.008, 0.008), OLD * r.uniform(0.75, 1.0), skip="")


def last_apple(k, f, r):
    """A stool with a basket, and one apple in it."""
    tone = OLD * 0.44
    k.plain(k.oak, f, (-0.24, 0.24), (0.42, 0.46), (-0.16, 0.16), tone, skip="", grain=0)
    for x, z in ((-0.19, -0.11), (0.19, -0.11), (-0.19, 0.11), (0.19, 0.11)):
        k.pole(f.at(x * 1.15, 0, z * 1.15), f.at(x, 0.42, z), 0.020, tone, k.oak, 5, 1.0, ends=False)
    basket(k, f.on(0, 0.46, 0), 0.185, 0.13)
    k.dark.brush = dull((0.150, 0.045, 0.026))
    k.lathe(k.dark, f.on(0.05, 0.485, 0.03), [(0.0, 0.0), (0.034, 0.010), (0.042, 0.038), (0.026, 0.064), (0.0, 0.058)], n=8)


def basket(k, g, wide, high, base=0.72, tone=None):
    """A basket of withies, that one can look into. They go round it, over and under."""
    tone = vec(0.40, 0.29, 0.17) if tone is None else tone
    rows = max(3, round(high / 0.075))
    at = lambda i: wide * (base + (1 - base) * i / rows)
    for i in range(rows):
        k.tint(k.sack, tone * (1.0 if i % 2 else 0.95), 0.05)
        y0, y1 = high * i / rows, high * (i + 1) / rows
        k.lathe(k.sack, g, [(at(i) - 0.001, y0), (at(i + 0.5) + 0.005, (y0 + y1) / 2), (at(i + 1) - 0.001, y1)], n=9)
    k.tint(k.sack, tone * 1.15, 0.05)
    k.lathe(k.sack, g, [(wide - 0.004, high - 0.012), (wide + 0.016, high), (wide - 0.012, high + 0.012)], n=9)
    k.tint(k.sack, tone * 0.45, 0.05)
    k.lathe(k.sack, g, [(wide * 0.95, high), (wide * base * 0.95, high * 0.12), (0.0, high * 0.10)], n=9)


def creels(k, f, r):
    """The baskets that a fishwife carried on her back for sixty years: three of them, one in the other."""
    for x, z, turn, tilt in ((0.0, 0.0, 10, 0), (0.40, 0.03, 60, 0)):
        g = f.on(x, 0, z, turn=turn, roll=tilt)
        basket(k, g, 0.20, 0.50, 0.80, vec(0.36, 0.27, 0.17) * r.uniform(0.85, 1.1))
        for way in (-1, 1):
            path = [g.at(way * 0.07, 0.46, 0.205), g.at(way * 0.09, 0.30, 0.250), g.at(way * 0.06, 0.12, 0.185)]
            for a, b in zip(path, path[1:]):
                k.pole(a, b, 0.011, HEMP * 0.5, k.sack, 4, 1.0, ends=False)
    basket(k, f.on(0.02, 0.20, 0.0, turn=40), 0.18, 0.50, 0.80, vec(0.33, 0.24, 0.15))


def block(k, f, r):
    """Where the meat is cut up: a piece of a trunk with a cleaver in it, and the basket with the broken handle."""
    k.tint(k.oak, OLD * 0.50, 0.08)
    k.lathe(k.oak, f, [(0.29, 0.0), (0.27, 0.10), (0.265, 0.66), (0.25, 0.70)], n=11)
    ring = [(0.25 * cos(2 * pi * i / 11), 0.25 * sin(2 * pi * i / 11)) for i in range(11)]
    k.tint(k.oak, OLD * vec(0.78, 0.55, 0.42), 0.05)
    k.oak.face([f.at(a, 0.70, b) for a, b in ring], UP, ring)
    g = f.on(0.05, 0.69, 0.02, turn=35, roll=-14)
    k.plain(k.dark, g, (-0.10, 0.12), (0.0, 0.13), (-0.005, 0.005), dull((0.080, 0.079, 0.076)), skip="")
    k.pole(g.at(0.12, 0.10, 0), g.at(0.28, 0.12, 0), 0.014, OLD * 0.5, k.oak, 5, 1.0)
    h = f.on(0.56, 0, 0.04, turn=20)
    basket(k, h, 0.21, 0.24)
    # What is left of the handle.
    path = [h.at(0.20 * cos(t), 0.23 + 0.20 * sin(t), 0) for t in np.linspace(0, pi * 0.40, 4)]
    for a, b in zip(path, path[1:]):
        k.pole(a, b, 0.012, OLD * 0.55, k.oak, 4, 1.0, ends=False)


def rope_wheel(k, f, r):
    """The wheel that twists the yarn. One turns it, and another walks backwards up the road with the hemp."""
    tone = OLD * 0.46
    for z in (-0.15, 0.15):
        k.beam(f.at(-0.42, 0.0, z), f.at(0.0, 0.98, z), 0.07, 0.07, tone, up=f.z, chip=0, ends=False)
        k.beam(f.at(0.42, 0.0, z), f.at(0.0, 0.98, z), 0.07, 0.07, tone, up=f.z, chip=0, ends=False)
    k.beam(f.at(-0.36, 0.10, -0.2), f.at(-0.36, 0.10, 0.2), 0.06, 0.06, tone, chip=0)
    k.beam(f.at(0.36, 0.10, -0.2), f.at(0.36, 0.10, 0.2), 0.06, 0.06, tone, chip=0)
    glaziers.wheel(k, f.on(0, 0.92, 0), 0.44, OLD * 0.60, n=14, spokes=6)
    k.pole(f.at(0, 0.92, 0.09), f.at(0, 0.92, 0.27), 0.022, dull(IRON), k.dark, 5, 1.0)
    k.pole(f.at(0, 0.92, 0.26), f.at(0.14, 0.76, 0.26), 0.016, dull(IRON), k.dark, 4, 1.0)
    k.pole(f.at(0.14, 0.76, 0.25), f.at(0.14, 0.76, 0.37), 0.019, OLD * 0.7, k.oak, 5, 1.0)
    # The post with the hooks that it drives.
    k.beam(f.at(-0.62, 0.0, 0), f.at(-0.62, 1.42, 0), 0.10, 0.10, tone, chip=0)
    k.plain(k.oak, f, (-0.66, -0.58), (1.16, 1.40), (-0.22, 0.22), tone, skip="")
    for z in (-0.14, 0.0, 0.14):
        k.pole(f.at(-0.66, 1.28, z), f.at(-0.76, 1.28, z), 0.010, dull(IRON), k.dark, 4, 1.0)


# These lie as flat on the wall as its timbers.
FLAT = {"boots", "oar", "millstone", "halberds", "hand rope", "roll"}
THINGS = {
    "tuns": tuns, "boots": boots, "oar": oar, "millstone": millstone, "halberds": halberds, "hand rope": hand_rope, "roll": roll,
    "last apple": last_apple, "creels": creels, "block": block, "rope wheel": rope_wheel,
}
