"""The gilded things: the lantern and its flame, the broken halo, the eyes in the wings. Only numpy."""

import numpy as np

from field import curve, smoothstep
from wings import join, skin, tube


def lathe(profile, sides, centre, turned=0.0, ribs=None):
    """A turned or many-sided thing about an upright line: heights and radii, from the foot up."""
    a = np.linspace(0, 2 * np.pi, sides, endpoint=False) + turned
    rows = []
    for y, r in profile:
        q = r * (1 if ribs is None else ribs(a, y))
        rows.append(np.column_stack([centre[0] + np.sin(a) * q, np.full(sides, y), centre[1] + np.cos(a) * q]))
    return skin(np.array(rows))


def ring(centre, radius, thick, across, up=(0, 1, 0), start=0.0, stop=2 * np.pi, steps=40, sides=8, squash=1.0):
    """A hoop, or a piece of one, in the plane of `across` and `up`."""
    a = np.linspace(start, stop, steps)
    P = np.asarray(centre, float) + np.cos(a)[:, None] * np.asarray(across, float) * radius + np.sin(a)[:, None] * np.asarray(up, float) * radius
    r = np.full(steps, float(thick)) if np.isscalar(thick) else thick(np.linspace(0, 1, steps))
    return tube(P, r, sides, squash, np.cross(across, up))


def ball(centre, r, sides=8):
    a = np.linspace(-np.pi / 2 * 0.92, np.pi / 2 * 0.92, 6)
    return lathe([(centre[1] + r * np.sin(q), r * np.cos(q)) for q in a], sides, (centre[0], centre[2]))


LANTERN = (-137.5, 16.7)
TOP = 2250.0


def lantern(fine=True):
    c, eighth = LANTERN, np.pi / 8
    parts = [
        lathe([(1986, 16), (1992, 44), (1999, 57), (2005, 58), (2011, 40), (2017, 36), (2023, 48), (2026, 82), (2029, 85), (2036, 85), (2039, 80), (2041, 70)], 8, c, eighth),
        lathe([(2184, 70), (2187, 79), (2191, 80), (2195, 86), (2200, 86), (2204, 78)], 8, c, eighth),
        lathe([(2202, 78), (2209, 66), (2215, 50), (2220, 34), (2225, 20), (2229, 13), (2232, 16), (2235, 10)], 8, c, eighth),
    ]
    for k in range(8):
        a = eighth + k * np.pi / 4
        at = lambda y, r, a=a: (c[0] + np.sin(a) * r, y, c[1] + np.cos(a) * r)
        parts.append(tube([at(2036, 75), (at(2110, 75)), at(2188, 75)], [5.6, 4.4, 5.6], 6))
        if not fine:
            continue
        for y in (2042, 2110, 2181):
            parts.append(lathe([(y - 4, 5), (y - 1.5, 8), (y + 1.5, 8), (y + 4, 5)], 6, (at(y, 75)[0], at(y, 75)[2])))
        parts.append(ball(at(2209, 80), 6.0, 6))
        # A pointed arch between each two posts, and a low rail.
        b = a + np.pi / 4
        p, q = np.array(at(0, 75)), np.array([c[0] + np.sin(b) * 75, 0, c[1] + np.cos(b) * 75])
        t = np.linspace(0, 1, 9)
        rise = 2150 + 30 * (1 - np.abs(2 * t - 1) ** 1.7)
        parts.append(tube(np.column_stack([p[0] + (q[0] - p[0]) * t, rise, p[2] + (q[2] - p[2]) * t]), np.full(9, 2.8), 5))
        parts.append(tube([p + [0, 2060, 0], (p + q) / 2 + [0, 2060, 0], q + [0, 2060, 0]], [2.4, 2.4, 2.4], 5))
        ribs = [(2203, 80), (2210, 68), (2216, 52), (2221, 36), (2227, 19)]
        parts.append(tube([at(y, r) for y, r in ribs], [3.4, 3.2, 3.0, 2.6, 2.0], 5))
    # The ring it once hung by. Its top is the top of the statue.
    parts.append(ring((c[0], TOP - 4.6 - 17.0, c[1]), 17.0, 4.6, (1, 0, 0), steps=25 if fine else 13, sides=7 if fine else 5))
    return join(parts)


def flame(rows=15, sides=14):
    """Blown back by the wind she walks into."""
    c = LANTERN
    r = curve([0, 0.10, 0.28, 0.45, 0.65, 0.82, 0.94, 1.0], [14, 38, 55, 52, 37, 21, 9, 1.5])
    a = np.linspace(0, 2 * np.pi, sides, endpoint=False)
    P = []
    for t in np.linspace(0, 1, rows):
        turn = a + 1.7 * t
        q = r(t) * (1 + 0.16 * np.cos(3 * turn) * smoothstep(0.1, 0.6, t) + 0.05 * np.cos(7 * turn))
        P.append(np.column_stack([c[0] + np.sin(a) * q + 5 * np.sin(4 * t), np.full(sides, 2046 + 128 * t), c[1] + np.cos(a) * q - 12 * t**2]))
    return skin(np.array(P))


HALO = ((0.0, 1775.0, -44.0), 148.0)  # before the wings, so that it is seen from in front


def halo(fine=True):
    """Broken where it was broken: five of its twenty-eight parts are gone."""
    centre, radius = HALO
    gone, runs, k = {2, 3, 12, 20, 21}, [], 0
    while k < 28:
        if k in gone:
            k += 1
            continue
        first = k
        while k < 28 and k not in gone:
            k += 1
        runs.append([first, k])
    if runs[0][0] == 0 and runs[-1][1] == 28:  # one piece goes over the start of the count
        runs[0][0] = runs.pop()[0] - 28
    parts, r = [], np.random.default_rng(5)
    for first, last in runs:
        a, b = first * 2 * np.pi / 28, last * 2 * np.pi / 28
        a, b = a + r.uniform(-0.03, 0.02), b + r.uniform(-0.02, 0.03)
        n = max(5, int((last - first) * (4 if fine else 1.5)))
        torn = lambda t: 1 - 0.45 * np.exp(-((t * n / 1.4) ** 2)) - 0.45 * np.exp(-(((1 - t) * n / 1.4) ** 2))
        for off, thick, squash in ((0, 9.0, 0.62), (-9.5, 4.6, 1.3), (9.5, 5.2, 1.3)):
            if fine or off == 0:
                t = (lambda s, thick=thick: thick * torn(s)) if fine else 13.0
                parts.append(ring(centre, radius + off, t, (-1, 0, 0), start=a, stop=b, steps=n, sides=7 if fine else 5, squash=squash))
        if fine:
            for q in np.arange(a + 0.07, b - 0.05, 2 * np.pi / 56):
                way = np.array([-np.cos(q), np.sin(q), 0])
                p = np.array(centre) + way * (radius + 12)
                parts.append(tube([p, p + way * 6, p + way * 13], [4.0, 3.2, 0.6], 5))
    return join(parts)


def eye(centre, face, half=(28.3, 12.5), tilt=0.0, fine=True):
    """An almond with lids and a drilled pupil, laid on a feather. `face` is the way it looks."""
    z = np.asarray(face, float) / np.linalg.norm(face)
    x = np.cross((0, 1, 0), z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    c, s = np.cos(tilt), np.sin(tilt)
    x, y = x * c + y * s, y * c - x * s
    n = 20 if fine else 8
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    edge = np.column_stack([np.cos(a) * half[0], np.sign(np.sin(a)) * np.abs(np.sin(a)) ** 1.35 * half[1]])
    rows = [(1.16, -9), (1.16, 1.0), (1.08, 4.2), (0.94, 4.4), (0.84, 1.4), (0.72, 2.2), (0.45, 5.6), (0.20, 6.6), (0.16, 4.2), (0.02, 3.6)]
    if not fine:
        rows = [(1.16, -9), (1.1, 3.6), (0.02, 6.0)]
    P = np.array([centre + x * edge[:, :1] * q + y * edge[:, 1:] * (q if q > 0.5 else q * half[0] / half[1] * 0.75) + z * h for q, h in rows])
    return skin(P)


EYES = [(2.55, 25.6), (3.65, 23.15), (2.75, 20.85), (3.3, 15.0), (2.65, 11.7)]
