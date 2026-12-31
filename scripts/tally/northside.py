"""What the houses have in the north and the east that only those who live there would hang out (features/vertikalitet/M10A_norra_portstrak.md).

The arc from Fabric Way to the Bellstand is where people are dressed, and it shows from the caps to the shoes. Along the
ring street in the east lives one whose house is patched as coats are, and one whose hose are out walking. In the north are the
cheeses of a woman of seventy, the bars before the windows of the woman who keeps the gaol, the pipes of an old militiaman and the
pictures that a story is told by. `Street.across` says which house has what, as for the houses of `opposite.py`:

    {"omb_f0255": ("caps",)}

All of it hangs `CLEAR` over the street or lies on the wall itself, so nothing here stops a body. What the simple form shows of it is
in `h.shut` and `h.flown`, which `opposite.afar` draws, or in `h.own_far`.
"""
from math import cos, pi, radians, sin

import numpy as np

import far
import trades
import yard
from frame import OLD
from kit import UP, Side, unit, vec
from opposite import HEMP, HUNG, OWN_STOREYS, framed, plain, pole_of

MADDER, WOAD, WELD = vec(0.250, 0.082, 0.056), vec(0.075, 0.118, 0.185), vec(0.330, 0.235, 0.070)
UNDYED, WALNUT, SOOT, FADED = vec(0.360, 0.330, 0.260), vec(0.135, 0.085, 0.048), vec(0.042, 0.038, 0.036), vec(0.225, 0.150, 0.125)
IRON = vec(0.034, 0.033, 0.034)
STRAW = vec(0.330, 0.255, 0.130)


def dye(k, tone):
    k.dark.brush, k.dark.shift = plain(tone), np.zeros(2)


def cloth(k, tone):
    k.cloth.brush, k.cloth.shift = np.minimum(np.asarray(tone, float) / yard.CANVAS, far.BRIGHT), np.zeros(2)


def shut(h, *row):
    """What lies before the wall, for the simple form: the middle, the breadth, the foot, the height, how far out, and the colour."""
    h.shut = getattr(h, "shut", []) + [row]


def quiet(h, where, half, y):
    """The place nearest to this one along the wall, where what is so broad covers no window between these heights."""
    best = None
    for p in h.parts:
        for u in np.linspace(p.a + half + 0.15, p.b - half - 0.15, 60) if p.wide > 2 * half + 0.4 else ():
            clear = all(abs(u - c) > w / 2 + half + 0.06 or f + t < y[0] or f > y[1] for c, f, w, t, *_ in h.panes) and h.free((u - half, u + half), y, 0.1)
            if clear and (best is None or abs(u - where * h.wide) < abs(best - where * h.wide)):
                best = float(u)
    return best


def pole(k, h, u, y, d, long, up=0.10, thick=0.034):
    """A pole straight out over the street, with a rope from its middle up to the wall."""
    s = h.side
    root, tip = s.at(u, y, d - 0.12), s.at(u, y + up, d + long)
    k.pole(root, tip, thick, OLD * 0.5, n=5)
    k.rope([s.at(u, y + 0.62, d + 0.04), root + (tip - root) * 0.72], 0.012, base=HEMP, n=3)
    return lambda t: root + (tip - root) * t


# The arc: caps, hose, a coat's worth of scraps, and shoes.


def caps(k, h, clear, r):
    """New caps dry on wooden heads, one beside the other on the beam of the first storey, so that a row of people without faces
    looks down on the street. The bare ones are sold."""
    s = h.side
    kinds = (
        [(0.104, 0.02), (0.160, 0.03), (0.172, 0.080), (0.138, 0.118), (0.112, 0.20), (0.05, 0.245), (0.0, 0.250)],
        [(0.110, 0.02), (0.132, 0.03), (0.118, 0.17), (0.086, 0.315), (0.0, 0.370)],
        [(0.104, 0.04), (0.205, 0.05), (0.232, 0.090), (0.150, 0.140), (0.0, 0.155)],
    )
    dyes = (MADDER, WOAD, UNDYED, WELD, SOOT, WALNUT, FADED)
    for p in h.parts:
        first = min(p.feet)
        y, d = p.feet[first] + 0.30, p.outs[first] + 0.10
        count = int((p.wide - 0.5) / 0.47)
        last = -1
        for i in range(count):
            u = p.a + p.wide * (i + 0.5) / count + r.uniform(-0.03, 0.03)
            kind, hue, bare = int(r.integers(3)), int(r.integers(len(dyes) - 1)), r.random() < 0.16
            hue += hue >= last
            last = hue
            tone, turn = dyes[hue] * r.uniform(0.9, 1.15), r.uniform(-14, 14)
            k.pole(s.at(u, y - 0.12, d - 0.10), s.at(u, y + 0.08, d + 0.17), 0.024, OLD * 0.6, n=4)
            g = s.frame(u, y + 0.14, d + 0.20).on(turn=turn, pitch=20)
            dye(k, vec(0.300, 0.215, 0.130))
            k.lathe(k.dark, g, [(0.0, -0.13), (0.070, -0.11), (0.104, 0.0), (0.104, 0.05)] + ([(0.080, 0.14), (0.0, 0.17)] if bare else []), 7)
            if not bare:
                dye(k, tone)
                k.lathe(k.dark, g, kinds[kind], 8)
            high = 0.20 if bare else (0.30, 0.40, 0.21)[kind]
            shut(h, u, (0.20, 0.32, 0.24, 0.42)[0 if bare else kind + 1], y + 0.02, high, d + 0.20, vec(0.24, 0.17, 0.10) if bare else tone)
    return True


def leg(k, h, clear, r, where):
    """The old sign of a hosier, as tall as a man: a leg of wood in a hose of two colours. Those who come up from the Stone Gate see a
    red one and those who come down a white one."""
    s, n, big = h.side, 12, 1.22
    u, y, d = pole_of(h, where, 2.10)
    # It is so near the carts that a load has to go under it.
    y = max(y, h.under["street"] + h.street.load + 0.30 + 1.62 * big)
    if y > h.eave - 0.35:
        # Then the pole comes out of the gable, over the great beam of it.
        p = min(h.parts, key=lambda p: abs(p.mid - u))
        y, d, u = max(y, h.eave + 0.34), p.front, float(np.clip(u, p.mid - 0.9, p.mid + 0.9))
        if p.roof[0] != "gable" or p.roof[2] - p.roof[3] * abs(u - p.mid) < y + 0.5:
            return False
    u = quiet(h, where, 0.20, (y - 0.3, y + 0.5)) or u
    out, top = d + 0.86, y - 0.16
    line = pole(k, h, u, y, d, 1.42, 0.12, 0.045)
    # How far down, how far out, and half as deep and half as broad: from the thigh to the heel, and then from the instep to the toes.
    down = [(0.0, 0.0, 0.205, 0.150), (0.34, 0.01, 0.185, 0.142), (0.62, 0.03, 0.120, 0.108), (0.84, -0.03, 0.148, 0.118), (1.14, -0.02, 0.086, 0.082), (1.34, -0.01, 0.070, 0.070), (1.50, 0.00, 0.100, 0.080), (1.58, 0.01, 0.085, 0.070)]
    toes = [(0.03, 1.46, 0.105, 0.078), (0.17, 1.490, 0.082, 0.086), (0.32, 1.525, 0.050, 0.076), (0.45, 1.552, 0.024, 0.040)]
    ring = lambda row: [s.at(u + row[3] * big * sin(2 * pi * i / n), top - row[0] * big, out + (row[1] + row[2] * cos(2 * pi * i / n)) * big) for i in range(n)]
    foot = lambda row: [s.at(u + row[3] * big * sin(2 * pi * i / n), top - (row[1] + row[2] * cos(2 * pi * i / n)) * big, out + row[0] * big) for i in range(n)]
    two = (MADDER * 1.12, vec(0.430, 0.390, 0.300))

    def skin(rows):
        for a, b in zip(rows, rows[1:]):
            mids = [sum(q) / n for q in (a, b)]
            for i in range(n):
                q = [a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]]
                look = sum(q) / 4 - (mids[0] + mids[1]) / 2
                dye(k, two[0] if look @ s.along > 0 else two[1])
                k.dark.face(q, look, [(0, 0)] * 4, normals=[unit(p - m) for p, m in ((q[0], mids[0]), (q[1], mids[0]), (q[2], mids[1]), (q[3], mids[1]))], probes=[p + unit(look) * 0.12 for p in q])

    skin([ring(row) for row in down])
    skin([foot(row) for row in toes])
    for points, way, row in ((ring(down[0]), UP, 0), (ring(down[-1]), -UP, 1), (foot(toes[-1]), s.out, 2)):
        dye(k, SOOT if row == 0 else two[1] * 0.6)
        k.dark.face(points, way, [(0, 0)] * n)
    # The garter, tied under the knee.
    dye(k, WELD * 0.9)
    band = [ring((v, 0.005, 0.146, 0.128)) for v in (0.67, 0.75)]
    for i in range(n):
        q = [band[0][i], band[0][(i + 1) % n], band[1][(i + 1) % n], band[1][i]]
        k.dark.face(q, sum(q) / 4 - s.at(u, top - 0.71 * big, out), [(0, 0)] * 4)
    for e in (-0.13, 0.13):
        k.pole(s.at(u, top - 0.02, out + e * big), line(0.12 / 1.54 + (out + e * big - d) / 1.54), 0.013, IRON / vec(0.0045, 0.0049, 0.0049) * 0.12, k.iron, 4, 1.0, ends=False)
    h.flown = getattr(h, "flown", []) + [(u, top - 1.40 * big, top, out - 0.13 * big, out + 0.14 * big, vec(0.300, 0.205, 0.150)), (u, top - 1.60 * big, top - 1.38 * big, out - 0.10 * big, out + 0.42 * big, vec(0.300, 0.205, 0.150))]
    return True


def quilt(k, h, clear, r, where, n):
    """A quilt of all the scraps that a tailor's boy has been given, out to air from the storey `n`. The sun comes through it as through the glass
    of a church."""
    s = h.side
    u, y, d = pole_of(h, where, 2.12, n)
    u = quiet(h, where, 0.12, (y - 0.4, y + 0.4)) or u
    deep, long = 3.05, 2.10
    if y - deep < max(clear, h.under["street"] + h.street.load) + 0.1:
        return False
    pole(k, h, u, y, d, long + 0.42, 0.14, 0.036)
    down, wide = 9, 6
    phase = r.uniform(0, 6)
    at = lambda i, j: s.at(u + (0.03 + 0.085 * j / down) * sin(1.25 * i + phase + 0.35 * j), y - 0.03 + 0.14 * (0.18 + long * i / wide) / long - deep * j / down * (1 + 0.012 * sin(2.0 * i + phase)), d + 0.18 + long * i / wide)
    scraps = (MADDER, WOAD * 1.25, WELD, UNDYED, WALNUT, WOAD * 0.75, UNDYED * 0.85, FADED, SOOT * 1.5, WELD * 0.7)
    hues = np.zeros((wide, down), int)
    for i in range(wide):
        for j in range(down):
            near = {hues[i - 1, j] if i else -1, hues[i, j - 1] if j else -1}
            hues[i, j] = r.choice([e for e in range(len(scraps)) if e not in near])
            q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
            light = r.uniform(0.88, 1.12)
            for way in (1, -1):
                cloth(k, scraps[hues[i, j]] * light * 1.12)
                k.cloth.face([p + s.along * 0.004 * way for p in q], s.along * way, [(0.35 * a, 0.34 * b) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))])

    def simple(m):
        # Patches of the same colours, three times as large.
        for i in range(0, wide, 3):
            for j in range(0, down, 3):
                tone = sum(scraps[hues[a, b]] for a in range(i, i + 3) for b in range(j, j + 3)) / 9
                q = [at(i, j), at(i + 3, j), at(i + 3, j + 3), at(i, j + 3)]
                for way in (1, -1):
                    m.dark.brush = plain(tone * 0.95)
                    m.dark.quad(*(p + s.along * 0.01 * way for p in q), normal=s.along * way, probes=far.probes(q, s.along * way))

    h.own_far.append(simple)
    return True


def unclaimed(k, h, clear, r):
    """Shoes that nobody came back for, in pairs on nails along the beam. The oldest have hung there as long as the shoemaker has worked,
    and they have the colour of the dust."""
    s = h.side
    for p in h.parts:
        first = min(p.feet)
        y, d = p.feet[first] + 0.34, p.outs[first] + 0.16
        count = int((p.wide - 0.5) / 0.60)
        for i in range(count):
            u = p.a + p.wide * (i + 0.5) / count + r.uniform(-0.05, 0.05)
            top, old = float(r.choice([0.04, 0.10, 0.20, 0.27])), r.random()
            tone = (vec(0.115, 0.058, 0.030) * (1 - old) + vec(0.165, 0.150, 0.125) * old) * r.uniform(0.75, 1.2)
            drop, turn = 0.10 + 0.05 * r.random(), r.uniform(35, 65) * (1 if r.random() < 0.7 else -1)
            pair = s.frame(u, y - drop - top - 0.075, d).on(turn=turn)
            dye(k, IRON)
            k.pole(s.at(u, y, d - 0.10), s.at(u, y + 0.015, d + 0.02), 0.012, plain(IRON), k.dark, 3, 1.0)
            for way in (-1, 1):
                g = pair.on(way * 0.055, -0.03 * (way > 0), 0.015 * way, turn=r.uniform(-8, 8), pitch=r.uniform(8, 24))
                trades.shoe(k, g, top, tone)
                k.pole(g.at(0, 0.07 + top, -0.045), s.at(u, y + 0.01, d), 0.006, HEMP * 0.8, k.rope_batch, 3, 1.0, ends=False)
            shut(h, u, 0.24, y - drop - top - 0.10, top + 0.12, d + 0.04, tone)
    return True


def stool(k, h, clear, r, where):
    """A rented stool, hoisted up at the end of the day so that nobody walks away with it."""
    s, big = h.side, 1.25
    u, y, d = pole_of(h, where, 2.20)
    u = quiet(h, where, 0.30, (y - 1.4, y + 0.4)) or u
    line = pole(k, h, u, y, d, 1.05, 0.16, 0.042)
    tip = line(0.94)
    low = y - 1.42
    if low < clear + 0.05:
        return False
    g = s.frame(u, low, d + 0.92).on(turn=25, roll=13, pitch=-6)
    tone = OLD * vec(0.62, 0.55, 0.45)
    k.tint(k.oak, tone * 1.15, 0.05)
    k.lathe(k.oak, g, [(0.0, 0.40 * big), (0.17 * big, 0.40 * big), (0.185 * big, 0.425 * big), (0.175 * big, 0.45 * big), (0.0, 0.445 * big)], 10)
    for i in range(3):
        a = 2 * pi * i / 3 + 0.4
        k.pole(g.at(0.10 * big * cos(a), 0.41 * big, 0.10 * big * sin(a)), g.at(0.20 * big * cos(a), 0.0, 0.20 * big * sin(a)), 0.026 * big, tone, n=5, thin=0.75)
        k.pole(g.at(0.165 * big * cos(a), 0.14 * big, 0.165 * big * sin(a)), g.at(0.165 * big * cos(a + 2 * pi / 3), 0.14 * big, 0.165 * big * sin(a + 2 * pi / 3)), 0.013 * big, tone * 0.9, n=4, ends=False)
    k.rope([g.at(0.13 * big, 0.40 * big, 0.0), g.at(0.02, 0.56 * big, 0.0), tip], 0.013, base=HEMP, n=4)
    k.rope([g.at(-0.13 * big, 0.40 * big, 0.0), g.at(0.02, 0.56 * big, 0.0)], 0.013, base=HEMP, n=4)
    # The end of the rope is made fast to the wall with more knots than it needs.
    k.rope([tip, s.at(u + 0.26, y - 1.0, d + 0.05)], 0.011, base=HEMP, n=3, slack=0.10, parts=4)
    for e in (-0.06, 0.0, 0.07):
        k.lashing(s.at(u + 0.26, y - 1.0 + e, d + 0.06), UP, 0.034, 0.05)
    h.own_far.append(lambda m: m.plain(m.dark, s.frame(u, low, d + 0.92), (-0.20, 0.20), (0.0, 0.56), (-0.20, 0.20), plain(vec(0.150, 0.110, 0.070)), spread=0))
    return True


# The ring street in the east.


def patched(k, h, clear, r, more=1.0):
    """A house that a mender has seen to herself: where the plaster has fallen she has sewn squares of old cloth to the laths, with a thread as
    thick as a finger."""
    s = h.side
    dyes = (UNDYED * 1.05, WOAD * 1.05, WALNUT * 1.2, FADED * 1.15, vec(0.210, 0.200, 0.180), WELD * 0.85)
    made, last = [], -1

    def patch(u, y, wide, high, d, lean, hue):
        g = s.frame(u, y, d).on(roll=lean)
        point = lambda a, b: g.at(wide * (a - 0.5), high * (b - 0.5), 0.030 * sin(pi * a) * sin(pi * b))
        cuts = (0.0, 0.33, 0.67, 1.0)
        for a, a1 in zip(cuts, cuts[1:]):
            for b, b1 in zip(cuts, cuts[1:]):
                q = [point(a, b), point(a1, b), point(a1, b1), point(a, b1)]
                cloth(k, dyes[hue] * r.uniform(0.94, 1.06))
                k.cloth.face(q, s.out, [(wide * x, -high * z) for x, z in ((a, b), (a1, b), (a1, b1), (a, b1))], probes=[p + s.out * 0.25 for p in q])
        thread = vec(0.055, 0.045, 0.036) if dyes[hue].sum() > 0.5 else vec(0.42, 0.37, 0.27)
        for along, n in ((True, round(wide / 0.20)), (False, round(high / 0.20))):
            for i in range(n):
                t = (i + 0.5) / n + r.uniform(-0.02, 0.02)
                for e in (0.0, 1.0):
                    x, z = (t, e) if along else (e, t)
                    c, tilt = g.on(wide * (x - 0.5), high * (z - 0.5), 0.022), r.uniform(-14, 14) + (90 if along else 0)
                    c = c.on(roll=tilt)
                    dye(k, thread * r.uniform(0.85, 1.1))
                    q = [c.at(v, w, 0.0) for v, w in ((-0.085, -0.016), (0.085, -0.016), (0.085, 0.016), (-0.085, 0.016))]
                    k.dark.face(q, s.out, [(0, 0)] * 4, probes=[p + s.out * 0.25 for p in q])
        shut(h, u, wide, y - high / 2, high, d + 0.03, dyes[hue] * 0.95)

    for p in h.parts:
        for n, out in p.outs.items():
            foot, head = p.feet[n] + 0.36, (p.feet[n + 1] if n + 1 in p.feet else h.eave - 0.2) - 0.12
            holes = [(c - w / 2 - 0.16, c + w / 2 + 0.16, f - 0.16, f + t + 0.16) for c, f, w, t, *_ in h.panes if p.a < c < p.b and foot - 0.5 < f < head]
            want = max(2, round(p.wide / 3.0 * more))
            for _ in range(90):
                wide, high, lean = r.uniform(0.75, 1.5), r.uniform(0.65, 1.35), r.uniform(-7, 7)
                u, y = r.uniform(p.a + 0.2 + wide / 2, p.b - 0.2 - wide / 2), r.uniform(foot, head)
                box = (u - wide / 2 - 0.08, u + wide / 2 + 0.08, y - high / 2 - 0.08, y + high / 2 + 0.08)
                hit = any(box[0] < b and a < box[1] and box[2] < t and f < box[3] for a, b, f, t in holes)
                if want and not hit and box[2] > foot - 0.1 and box[3] < head + 0.1 and h.free(box[:2], box[2:], 0.05):
                    hue = int(r.integers(len(dyes) - 1))
                    hue += hue >= last
                    last, want = hue, want - 1
                    patch(u, y, wide, high, out + 0.105, lean, hue)
                    holes.append(box)
        if p.roof[0] == "gable":
            # And one that is seen from far down the street.
            _, front, peak, *_ = p.roof
            size = min(1.15, (peak - h.eave) * 0.42)
            if size > 0.6:
                hue = (last + 2) % len(dyes)
                patch(p.mid + 0.18 * p.wide / 2, h.eave + 0.34 + size / 2, size * 1.1, size, front + 0.10, 5.0, hue)
                last = hue
    return True


def walking(k, h, clear, r, where, count=7):
    """New hose dry on a pole before the windows, in pairs. They are shaped on boards, so they keep the step that they were given, and all
    of them are on their way to the Stone Gate."""
    s, apart, n = h.side, 0.80, 6
    u, y, d = pole_of(h, where, 2.18)
    d += 0.52
    if y - 1.36 < clear:
        return False
    ends = u - count * apart / 2 - 0.25, u + count * apart / 2 + 0.25
    k.pole(s.at(ends[0], y, d), s.at(ends[1], y + 0.05, d), 0.030, OLD * 0.55, n=5)
    for e in (ends[0] + 0.12, u, ends[1] - 0.12):
        k.pole(s.at(e, y - 0.14, d - 0.66), s.at(e, y + 0.01, d + 0.08), 0.034, OLD * 0.5, n=5)
    pairs = ((MADDER, MADDER), (UNDYED, UNDYED), (WOAD * 1.1, WELD), (SOOT * 1.4, SOOT * 1.4), (WELD, WELD), (MADDER, UNDYED), (WALNUT, WALNUT), (WOAD, WOAD), (UNDYED * 0.9, SOOT * 1.4))
    for i in range(count):
        c, step = u + (i - (count - 1) / 2) * apart, r.uniform(17, 30)
        for way, tone in zip((-1, 1), pairs[i % len(pairs)]):
            # One leg behind the other, and the one that is ahead is straighter in the knee.
            turn, bend = radians(step * way), radians(4 if way > 0 else 24)
            a, off = turn, 0.085 * way
            hip = np.array((c, y - 0.02))
            knee = hip + 0.50 * np.array((sin(a), -cos(a)))
            heel = knee + 0.50 * np.array((sin(a - bend), -cos(a - bend)))
            point = lambda q, more=0.0: s.at(q[0], q[1], d + off + more)
            lean = np.array((cos(a - bend), sin(a - bend)))
            rows = [(hip, 0.088), (hip * 0.5 + knee * 0.5, 0.080), (knee, 0.056), (knee * 0.62 + heel * 0.38, 0.064), (heel, 0.036)]
            toe = [(heel - 0.03 * lean, 0.044), (heel + 0.10 * lean + np.array((0, -0.035)), 0.042), (heel + 0.21 * lean + np.array((0, -0.03)), 0.014)]
            cloth(k, tone * r.uniform(0.92, 1.08))
            for line in (rows, toe):
                for (p, a0), (q, a1) in zip(line, line[1:]):
                    axis = unit(point(q) - point(p))
                    x = unit(np.cross(axis, s.out))
                    out = [x * cos(2 * pi * e / n) + s.out * sin(2 * pi * e / n) for e in range(n)]
                    long = float(np.linalg.norm(point(q) - point(p)))
                    for e in range(n):
                        o, o1 = out[e], out[(e + 1) % n]
                        k.cloth.face([point(p) + o * a0, point(p) + o1 * a0, point(q) + o1 * a1, point(q) + o * a1], o + o1, [(e * 0.08, 0), (e * 0.08 + 0.08, 0), (e * 0.08 + 0.08, -long), (e * 0.08, -long)], [o, o1, o1, o])
            low = min(q[1] for q, _ in rows + toe)
            mid = (hip[0] + knee[0] + heel[0]) / 3
            shut(h, mid, 0.17, low - 0.03, y - low + 0.03, d + off, tone * 0.95)
    return True


def finds(k, h, clear, r, where):
    """Whatever a child of seven finds on her errands ends on a string under the gable: shells, a horseshoe, a spoon, a crooked key, beads and glass from the
    glaziers. The cup that the older ones took from her hangs at the very end of the beam, where she cannot reach it."""
    s = h.side
    p = min(h.parts, key=lambda q: abs(q.mid - where * h.wide))
    y, d, half = h.eave - 0.06, p.front + 0.10, min(1.9, p.wide / 2 - 0.4)
    room = y - clear
    if room < 0.40:
        return False
    k.pole(s.at(p.mid - half - 0.1, y, d), s.at(p.mid + half + 0.1, y + 0.03, d), 0.026, OLD * 0.55, n=5)
    count = 13
    glass = (vec(0.060, 0.115, 0.175), vec(0.300, 0.175, 0.050), vec(0.050, 0.130, 0.125), vec(0.200, 0.045, 0.035))
    for i in range(count):
        u = p.mid - half + 2 * half * (i + 0.5) / count
        long = room * r.uniform(0.55, 0.98) - 0.10
        k.pole(s.at(u, y, d), s.at(u, y - long, d), 0.0065, HEMP * 0.9, k.rope_batch, 3, 1.0, ends=False)
        v, n = 0.14, i
        while v < long + 0.02:
            what, g = int(r.integers(5)), s.frame(u, y - v, d).on(turn=r.uniform(-50, 50), roll=r.uniform(-15, 15))
            if what == 0:
                # A shell, white and as broad as a hand.
                dye(k, vec(0.430, 0.400, 0.350) * r.uniform(0.85, 1.05))
                rim = [(0.062 * cos(t), -0.035 + 0.070 * sin(t)) for t in np.linspace(0.15, pi - 0.15, 6)] + [(-0.012, -0.055), (0.012, -0.055)]
                for way in (1, -1):
                    k.dark.face([g.at(a, b, 0.004 * way) for a, b in rim], g.way(0, 0, way), [(0, 0)] * len(rim))
            elif what == 1:
                dye(k, IRON * 1.6)
                arc = [(0.055 * cos(t), 0.062 * sin(t)) for t in np.linspace(-1.0, pi + 1.0, 8)]
                for a, b in zip(arc, arc[1:]):
                    for way in (1, -1):
                        k.dark.face([g.at(a[0] * e, a[1] * e, 0.006 * way) for e in (0.72, 1.18)] + [g.at(b[0] * e, b[1] * e, 0.006 * way) for e in (1.18, 0.72)], g.way(0, 0, way), [(0, 0)] * 4)
            elif what in (2, 3):
                tone = glass[int(r.integers(len(glass)))]
                k.pole(g.at(0, 0.055, 0), g.at(0, -0.055, 0), 0.034, plain(tone), k.dark, 5, 0.6)
            else:
                # A spoon of horn.
                tone = plain(vec(0.260, 0.190, 0.110))
                k.pole(g.at(0, 0.07, 0), g.at(0, -0.03, 0), 0.008, tone, k.dark, 3, 1.0)
                dye(k, vec(0.260, 0.190, 0.110))
                bowl = [(0.026 * cos(t), -0.055 + 0.036 * sin(t)) for t in np.linspace(0, 2 * pi, 7)[:-1]]
                for way in (1, -1):
                    k.dark.face([g.at(a, b, 0.004 * way) for a, b in bowl], g.way(0, 0, way), [(0, 0)] * 6)
            v += r.uniform(0.15, 0.23)
        shut(h, u, 0.07, y - long, long, d, vec(0.200, 0.175, 0.145))
    # The beam, and the cup of tin on a string so short that no broom gets it down.
    root, tip = s.at(p.mid, h.eave + 0.95, p.front - 0.05), s.at(p.mid, h.eave + 1.25, p.front + 1.55)
    k.beam(root, tip, 0.12, 0.13, OLD * 0.42, chip=0)
    g = s.frame(p.mid, h.eave + 0.72, p.front + 1.46).on(roll=24)
    k.rope([tip - s.out * 0.09, g.at(0.09, 0.10, 0)], 0.008, base=HEMP, n=3)
    dye(k, vec(0.330, 0.335, 0.340))
    k.lathe(k.dark, g, [(0.0, 0.0), (0.066, 0.0), (0.080, 0.16), (0.070, 0.16), (0.058, 0.02)], 9)
    dye(k, vec(0.250, 0.255, 0.260))
    ear = [(0.074 + 0.05 * sin(t), 0.08 + 0.05 * cos(t)) for t in np.linspace(0, pi, 5)]
    for a, b in zip(ear, ear[1:]):
        k.pole(g.at(*a, 0), g.at(*b, 0), 0.010, plain((0.250, 0.255, 0.260)), k.dark, 4, 1.0, ends=False)
    return True


# The ring street in the north.


def cheeses(k, wood, h, p, y, n, out, r):
    """The storey of a cheesemonger. Half of it is her shelf: whole cheeses on edge behind laths, turned every morning, where the wind from the
    wall dries them and neither a rat nor a boy gets at them."""
    foot, head = y
    c, half = p.a + p.wide * 0.33, min(2.15, p.wide * 0.24)
    low, high = foot + 0.42, head - 0.42
    windows = [(p.a + p.wide * 0.76 + way * 0.46, foot + 0.72, 0.74, min(1.35, head - foot - 1.15), "lattice") for way in (-1, 1)]
    face, holes = framed(wood, h, p, y, n, out, windows, r)
    s = h.side
    # A box before the wall, open to the street, with a small roof of its own.
    deep = 0.34
    dye(k, vec(0.030, 0.026, 0.022))
    k.dark.quad(*(face.at(a, b, 0.105) for a, b in ((c - half, low), (c + half, low), (c + half, high), (c - half, high))), normal=s.out)
    tone = OLD * 0.62
    f = face.frame(0, 0, 0)
    for a, b in ((c - half - 0.06, c - half), (c + half, c + half + 0.06)):
        k.plain(k.oak, f, (a, b), (low - 0.06, high + 0.05), (0.09, deep), tone, skip="b")
    rows = 3
    step = (high - low) / rows
    tones = (vec(0.420, 0.300, 0.105), vec(0.360, 0.215, 0.080), vec(0.430, 0.390, 0.285), vec(0.300, 0.150, 0.060))
    for j in range(rows + 1):
        k.plain(k.oak, f, (c - half, c + half), (low + step * j - 0.045, low + step * j), (0.09, deep), tone * 1.1, skip="blr", grain=0)
    for j in range(rows):
        x, floor = c - half + 0.04, low + step * j + 0.002
        kind = int(r.integers(len(tones)))
        while x < c + half - 0.22:
            size = min(step * r.uniform(0.36, 0.42), 0.27)
            if x + 2 * size > c + half - 0.02:
                break
            if r.random() < 0.10:
                # One is sold.
                x += size * 1.7
                continue
            kind = kind if r.random() < 0.6 else int(r.integers(len(tones)))
            g = face.frame(x + size, floor + size, deep - 0.13).on(turn=r.uniform(-9, 9), pitch=-5)
            hue = tones[kind] * r.uniform(0.88, 1.08)
            ring = [(size * cos(2 * pi * e / 11), size * sin(2 * pi * e / 11)) for e in range(11)]
            dye(k, hue)
            k.dark.face([g.at(a, b, 0.075) for a, b in ring], g.z, [(0, 0)] * 11, tones=[1.0 + 0.16 * b / size for _, b in ring], probes=[g.at(a, b, 0.30) for a, b in ring])
            dye(k, hue * 0.72)
            for a, b in zip(ring, ring[1:] + ring[:1]):
                k.dark.face([g.at(*a, 0.075), g.at(*b, 0.075), g.at(*b, -0.05), g.at(*a, -0.05)], g.way(a[0] + b[0], a[1] + b[1], 0), [(0, 0)] * 4, probes=[g.at(a[0] * 1.2, a[1] * 1.2, 0.2), g.at(b[0] * 1.2, b[1] * 1.2, 0.2)] * 2)
            x += 2 * size + 0.025
    for i in range(5):
        u = c - half + 2 * half * (i + 0.5) / 5
        k.plain(k.oak, f, (u - 0.022, u + 0.022), (low - 0.05, high + 0.04), (deep, deep + 0.025), tone * 1.25, skip="b")
    wood.slope(face.at(c - half - 0.18, high + 0.03, deep + 0.22), face.at(c + half + 0.18, high + 0.03, deep + 0.22), face.at(c + half + 0.18, high + 0.33, 0.06), face.at(c - half - 0.18, high + 0.33, 0.06), sag=0.01, step=2.0, rolls=h.street.rolls, base=p.tiles * 0.95, seed=int(r.integers(90)), verge="lr")
    for j in range(rows):
        shut(h, c, 2 * half, low + step * j + 0.05, step * 0.74, out + deep, vec(0.225, 0.155, 0.070))
    shut(h, c, 2 * half + 0.3, high + 0.02, 0.24, out + deep + 0.16, vec(0.150, 0.070, 0.045))
    return holes + [(c - half - 0.1, c + half + 0.1, low, high)]


def barred(k, h, clear, r, where):
    """The woman who keeps the gaol has collected many debts, and not all of those she visited were pleased. Her own windows are the only ones in the
    street with bars, and by the door hang the fees of the Stone House for those who cannot read: a loaf, a blanket, a candle and the open
    door, and how many pence for each."""
    s = h.side
    tone = plain(vec(0.050, 0.047, 0.045))
    for c, f, w, t, d, _ in h.panes:
        a, b, near, off = c - w / 2 - 0.10, c + w / 2 + 0.10, d + 0.10, d + 0.29
        rods = max(4, round((b - a) / 0.17))
        for i in range(rods + 1):
            u = a + (b - a) * i / rods
            k.pole(s.at(u, f - 0.08, off), s.at(u, f + t + 0.10, off), 0.015, tone, k.dark, 4, 1.0, ends=False, spread=0.05)
        for v in (f - 0.04, f + t * 0.36, f + t * 0.70, f + t + 0.06):
            k.pole(s.at(a - 0.02, v, off), s.at(b + 0.02, v, off), 0.017, tone, k.dark, 4, 1.0, ends=False, spread=0.05)
            for u in (a, b):
                k.pole(s.at(u, v, near - 0.12), s.at(u, v, off), 0.017, tone, k.dark, 4, 1.0, ends=False, spread=0.05)
        shut(h, c, w + 0.2, f - 0.06, 0.05, off, vec(0.05, 0.047, 0.045))
        shut(h, c, w + 0.2, f + t * 0.5, 0.05, off, vec(0.05, 0.047, 0.045))
        for e in (a, c, b):
            shut(h, e, 0.05, f - 0.06, t + 0.14, off, vec(0.05, 0.047, 0.045))
    # The board lies flat on the wall, where a grown person looks, and beside the shutters.
    wide, high = 1.02, 1.30
    at = lambda u: max(h.street.bank, h.foot(u, 2))
    y = at(where * h.wide) + 0.98
    u = quiet(h, where, wide / 2, (y, y + high))
    if u is None:
        return False
    fees(k, h, u, wide, high, at(u), r)
    shut(h, u, wide, at(u) + 0.98, high, 0.05, vec(0.115, 0.080, 0.050))
    return True


def fees(k, h, u, wide, high, ground, r):
    s = h.side
    y = ground + 0.98
    f = s.frame(u, y, 0)
    n = 4
    for i in range(n):
        k.plain(k.oak, f, (-wide / 2 + wide * i / n + 0.004, -wide / 2 + wide * (i + 1) / n - 0.004), (0.0, high), (0.01, 0.045), OLD * 0.42, spread=0.12, skip="b")
    for v in (0.0, high - 0.07):
        k.plain(k.oak, f, (-wide / 2 - 0.03, wide / 2 + 0.03), (v, v + 0.07), (0.045, 0.07), OLD * 0.55, skip="b", grain=0)
    chalk = vec(0.400, 0.385, 0.340)

    def shape(points, d=0.050, tone=chalk):
        dye(k, tone)
        q = [f.at(a, b, d) for a, b in points]
        k.dark.face(q, s.out, [(0, 0)] * len(points), probes=[p + s.out * 0.3 for p in q])

    disc = lambda x, z, a, b, m=9: [(x + a * cos(2 * pi * e / m), z + b * sin(2 * pi * e / m)) for e in range(m)]
    row = (high - 0.20) / 4
    left = -wide / 2 + 0.20
    for i, pence in enumerate((1, 2, 3, 6)):
        z = high - 0.10 - row * (i + 0.5)
        if i == 0:
            shape(disc(left, z, 0.105, 0.070))
            for e in (-0.05, 0.0, 0.05):
                shape([(left + e - 0.008, z - 0.03), (left + e + 0.008, z - 0.03), (left + e + 0.020, z + 0.035), (left + e + 0.004, z + 0.035)], 0.053, vec(0.06, 0.045, 0.03))
        elif i == 1:
            shape([(left - 0.11, z - 0.07), (left + 0.11, z - 0.07), (left + 0.11, z + 0.07), (left - 0.11, z + 0.07)])
            for e in (-0.035, 0.035):
                shape([(left - 0.11, z + e - 0.010), (left + 0.11, z + e - 0.010), (left + 0.11, z + e + 0.010), (left - 0.11, z + e + 0.010)], 0.053, MADDER)
        elif i == 2:
            shape([(left - 0.022, z - 0.10), (left + 0.022, z - 0.10), (left + 0.022, z + 0.03), (left - 0.022, z + 0.03)])
            shape([(left, z + 0.035), (left + 0.022, z + 0.065), (left, z + 0.115), (left - 0.022, z + 0.065)], tone=WELD * 1.2)
        else:
            shape([(left - 0.075, z - 0.11), (left + 0.075, z - 0.11), (left + 0.075, z + 0.11), (left - 0.075, z + 0.11)])
            shape([(left - 0.045, z - 0.105), (left + 0.052, z - 0.105), (left + 0.052, z + 0.085), (left - 0.045, z + 0.085)], 0.053, SOOT * 0.6)
        for e in range(pence):
            x, up = left + 0.24 + 0.125 * (e % 3), 0.052 - 0.105 * (e // 3) if pence > 3 else 0.0
            shape(disc(x, z + up, 0.042, 0.042, 8), tone=vec(0.330, 0.200, 0.090))


def pipes(k, h, clear, r, where):
    """Reeds, cut to length and bound in a row before the gable, by an old soldier who has a whistle up his sleeve. When the wind stands on the wall
    from the north the whole house hums, and he says that it never slept on a watch."""
    s = h.side
    p = min(h.parts, key=lambda q: abs(q.mid - where * h.wide))
    count, apart = 13, 0.150
    top, rise = h.eave + 0.14, p.roof[2] - h.eave if p.roof[0] == "gable" else 1.0
    long = lambda i: 0.52 + min(1.55, rise * 0.62) * (1 - i / (count - 1)) ** 1.15
    d = p.front + 0.20
    start = p.mid - (count - 1) * apart / 2
    line = top + long(0)
    if top - 0.6 < clear:
        return False
    for i in range(count):
        u, tone = start + i * apart, STRAW * r.uniform(0.78, 1.15)
        # They stand on one line of openings, and it is their feet that end higher and higher up.
        low = line - long(i) - (0.36 if i < 4 else 0.0)
        k.pole(s.at(u, low, d), s.at(u, line, d), 0.062, plain(tone), k.dark, 7, 1.0)
        dye(k, SOOT * 0.35)
        ring = [s.at(u + 0.046 * cos(t), line + 0.004, d + 0.046 * sin(t)) for t in np.linspace(0, 2 * pi, 7)[:-1]]
        k.dark.face(ring, UP, [(0, 0)] * 6)
        # The mouth that sounds.
        k.dark.face([s.at(u - 0.030, line - 0.18, d + 0.064), s.at(u + 0.030, line - 0.18, d + 0.064), s.at(u + 0.022, line - 0.09, d + 0.064), s.at(u - 0.022, line - 0.09, d + 0.064)], s.out, [(0, 0)] * 4)
    for v in (line - 0.27, line - 0.45):
        for off in (0.0, 0.080):
            k.beam(s.at(start - 0.14, v, d + off), s.at(start + (count - 1) * apart + 0.14, v, d + off), 0.050, 0.030, OLD * 0.42, chip=0)
    for e in (start - 0.02, start + (count - 1) * apart + 0.02):
        k.pole(s.at(e, line - 0.36, d - 0.30), s.at(e, line - 0.36, d), 0.030, OLD * 0.45, n=4)
    for i in range(0, count, 3):
        shut(h, start + (i + 1) * apart if i + 2 < count else start + i * apart, apart * (3 if i + 2 < count else 1) - 0.03, line - long(i + 1 if i + 2 < count else i), long(i + 1 if i + 2 < count else i), d + 0.05, STRAW * 0.85)
    return True


def story(k, h, clear, r, where):
    """The cloth that a teller of stories points at: six pictures, to be read from the top. It hangs straight out over the street, and is
    painted on both sides, so that the ending can be told from either."""
    s = h.side
    p = min(h.parts, key=lambda q: abs(q.mid - where * h.wide))
    wide, high = 1.36, 1.86
    d = p.front + 0.20
    low = max(clear + 0.02, h.under["street"] + h.street.load + 0.10)
    y = low + high
    u = p.mid + 0.78
    if y > h.eave + (p.roof[2] - h.eave) * 0.8 + 0.4:
        return False
    k.pole(s.at(u, y + 0.03, p.front - 0.30), s.at(u, y + 0.05, d + wide + 0.18), 0.036, OLD * 0.5, n=5)
    k.rope([s.at(u, y + 0.75, p.front + 0.02), s.at(u, y + 0.05, d + wide * 0.8)], 0.012, base=HEMP, n=3)
    k.pole(s.at(u, low, d - 0.03), s.at(u, low, d + wide + 0.03), 0.026, OLD * 0.5, n=5)
    phase = r.uniform(0, 6)
    bow = lambda x, z: 0.035 * sin(pi * z / high) * sin(2.4 * x + phase)
    ground = (vec(0.390, 0.350, 0.255), vec(0.330, 0.285, 0.200))

    def patch(points, tone, off):
        """On both sides, the one the mirror of the other. `x` runs out over the street."""
        for way in (1, -1):
            cloth(k, tone)
            q = [s.at(u + bow(x, z) + way * off, low + z, d + x) for x, z in points]
            k.cloth.face(q, s.along * way, [(x, -z) for x, z in points], probes=[p_ + s.along * way * 0.2 for p_ in q])

    cols, rows = 2, 3
    for i in range(cols):
        for j in range(rows):
            a, b, e, f = wide * i / cols, wide * (i + 1) / cols, high * j / rows, high * (j + 1) / rows
            patch([(a, e), (b, e), (b, f), (a, f)], ground[(i + j) % 2] * r.uniform(0.95, 1.05), 0.004)
    disc = lambda x, z, a, b=None, m=10, t0=0.0, t1=2 * pi: [(x + a * cos(t), z + (b or a) * sin(t)) for t in np.linspace(t0, t1, m, endpoint=t1 - t0 < 6)]
    box = lambda x0, x1, z0, z1: [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
    ink = SOOT * 0.9

    def draw(what, c, z):
        put = lambda points, tone, off=0.010: patch([(c + x, z + v) for x, v in points], tone, off)
        if what == "sun":
            for e in range(8):
                t = 2 * pi * e / 8 + 0.2
                put([(0.12 * cos(t - 0.2), 0.12 * sin(t - 0.2)), (0.12 * cos(t + 0.2), 0.12 * sin(t + 0.2)), (0.24 * cos(t), 0.24 * sin(t))], WELD * 1.1)
            put(disc(0, 0, 0.13), MADDER, 0.013)
        elif what == "tower":
            put(box(-0.11, 0.11, -0.24, 0.08), WOAD)
            put([(-0.15, 0.08), (0.15, 0.08), (0.0, 0.25)], MADDER)
            put(box(-0.035, 0.035, -0.24, -0.09), ink, 0.013)
        elif what == "ship":
            put([(-0.24, -0.06), (-0.14, -0.20), (0.15, -0.20), (0.25, -0.06)], WALNUT)
            put(box(-0.015, 0.015, -0.06, 0.24), ink)
            put([(0.02, 0.22), (0.02, -0.02), (0.20, -0.02)], MADDER * 0.9)
            put([(-0.02, 0.18), (-0.18, 0.0), (-0.02, 0.0)], UNDYED * 1.2, 0.013)
        elif what == "wolf":
            put([(-0.20, -0.02), (0.12, 0.0), (0.12, 0.10), (-0.18, 0.09)], ink)
            for x in (-0.18, -0.10, 0.04, 0.10):
                put(box(x - 0.018, x + 0.018, -0.21, 0.0), ink)
            put([(0.10, 0.04), (0.27, 0.09), (0.16, 0.20), (0.11, 0.25), (0.08, 0.13)], ink)
            put([(-0.18, 0.08), (-0.29, -0.09), (-0.24, -0.09), (-0.15, 0.03)], ink)
            put(disc(0.165, 0.135, 0.016, m=5), WELD * 1.3, 0.013)
        elif what == "crown":
            put(box(-0.18, 0.18, -0.12, -0.02), WELD * 1.15)
            for x in (-0.12, 0.0, 0.12):
                put([(x - 0.06, -0.02), (x + 0.06, -0.02), (x, 0.17)], WELD * 1.15)
                put(disc(x, -0.07, 0.022, m=6), MADDER, 0.013)
        else:
            # And the last is always the same: a bed, a candle, and somebody asleep.
            put(box(-0.24, 0.24, -0.18, -0.10), WALNUT)
            put(box(-0.16, 0.24, -0.10, 0.02), WOAD)
            put(disc(-0.19, -0.02, 0.055, m=8), vec(0.330, 0.200, 0.130), 0.013)
            put(box(0.15, 0.18, 0.06, 0.16), UNDYED * 1.2)
            put([(0.165, 0.17), (0.185, 0.20), (0.165, 0.25), (0.145, 0.20)], WELD * 1.3)

    for n, what in enumerate(("sun", "tower", "ship", "wolf", "crown", "sleep")):
        draw(what, wide * (n % 2 + 0.5) / 2, high * (2 - n // 2 + 0.5) / 3)
    for z in (high / 3, high * 2 / 3):
        patch(box(0.02, wide - 0.02, z - 0.012, z + 0.012), MADDER * 0.9, 0.012)
    patch(box(wide / 2 - 0.012, wide / 2 + 0.012, 0.02, high - 0.02), MADDER * 0.9, 0.0125)
    h.flown = getattr(h, "flown", []) + [(u, low, y, d, d + wide, vec(0.285, 0.235, 0.165))]
    return True


HUNG.update(caps=caps, leg=leg, quilt=quilt, unclaimed=unclaimed, stool=stool, patched=patched, walking=walking, finds=finds, barred=barred, pipes=pipes, story=story)
OWN_STOREYS.update(cheeses=cheeses)
