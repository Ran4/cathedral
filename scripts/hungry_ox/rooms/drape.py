"""How a cloth hangs: a net of places that gravity pulls down and that the threads between them hold together, until it is still.

    rows = drape.cloak(seed, wide, long)           # on a peg, held by the loop in its neck
    rows = drape.over(seed, wide, front, back)     # over a line or an edge that goes along X

The places are metres in a frame on the wall, X along it, Y up and Z out from it, with the peg or the line in the origin. They
come as rows from the top to the hem, each from one side to the other. The same words give the same folds every time. What was
worked out once lies in the folder for temporary files.
"""
import hashlib
import tempfile
from pathlib import Path

import numpy as np

VERSION = 9


def kept(f):
    def once(*args, **words):
        key = hashlib.sha1(repr((VERSION, f.__name__, args, sorted(words.items()))).encode()).hexdigest()[:16]
        path = Path(tempfile.gettempdir()) / f"ox_drape_{key}.npy"
        if not path.exists():
            np.save(path, f(*args, **words))
        return np.load(path)

    once.__doc__ = f.__doc__
    return once


def threads(flat):
    """The pairs of places that hold each other, in groups where nobody is twice, with how long the thread is and how stiff."""
    rows, across = flat.shape[:2]
    at = np.arange(rows * across).reshape(rows, across)
    i, j = np.mgrid[:rows, :across]
    groups = []
    for (di, dj), stiff, split in (((0, 1), 1.0, j % 2), ((1, 0), 1.0, i % 2), ((1, 1), 0.25, i % 2), ((1, -1), 0.25, i % 2), ((0, 2), None, j // 2 % 2), ((2, 0), None, i // 2 % 2), ((0, 3), None, j // 3 % 2)):
        ok = (i + di < rows) & (j + dj < across) & (j + dj >= 0)
        for half in (0, 1):
            a = at[ok & (split == half)]
            b = a + di * across + dj
            long = np.linalg.norm(flat.reshape(-1, flat.shape[2])[a] - flat.reshape(-1, flat.shape[2])[b], axis=1)
            groups.append((a, b, long, stiff))
    return groups


def fall(flat, start, pins, bounds, bend=0.10, thick=0.016, steps=420, damp=0.965, wind=None):
    """Lets the cloth fall from `start` until it hangs. `flat` has how it was cut, `pins` which places do not move, and `bounds(p)`
    puts places outside what they may not go into and says which of them touch it."""
    groups = threads(flat)
    p = start.reshape(-1, 3).copy()
    speed = np.zeros_like(p)
    held = pins.reshape(-1)
    home = p[held].copy()
    weight = np.where(held, 0.0, 1.0)
    n = len(p)
    # Nobody is farther from where it is held than the cloth is long.
    lie = flat.reshape(n, -1)
    far = np.linalg.norm(lie[:, None] - lie[held][None], axis=2)
    near = far.argmin(1)
    reach = np.maximum(far.min(1) * 1.01, 1e-6)
    for step in range(steps):
        old = p.copy()
        speed[:, 1] -= 9.8 / 60
        if wind is not None and step < steps * 0.4:
            speed += wind(step) / 60
        p = p + speed / 60
        if step % 8 == 0:
            # Whoever may touch before the next time one asks.
            d2 = ((p * p).sum(1)[:, None] + (p * p).sum(1)[None] - 2 * p @ p.T)
            a, b = np.nonzero(np.triu(d2 < (2.2 * thick) ** 2, 1))
            rest = np.linalg.norm(flat.reshape(n, -1)[a] - flat.reshape(n, -1)[b], axis=1)
            far = rest > 1.6 * thick
            pairs = a[far], b[far]
        for _ in range(9):
            for a, b, long, stiff in groups:
                d = p[b] - p[a]
                now = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
                by = (now - long) / now * (bend if stiff is None else stiff)
                if stiff is None:
                    by = np.minimum(by, 0.0)
                total = np.maximum(weight[a] + weight[b], 1e-9)
                move = d * (by / total)[:, None]
                p[a] += move * weight[a][:, None]
                p[b] -= move * weight[b][:, None]
            d = p - home[near]
            p = home[near] + d * np.minimum(1.0, reach / np.maximum(np.linalg.norm(d, axis=1), 1e-9))[:, None]
            p[held] = home
        a, b = pairs
        if len(a):
            d = p[b] - p[a]
            now = np.maximum(np.linalg.norm(d, axis=1), 1e-6)
            push = np.maximum(thick - now, 0.0) / now * 0.4
            move = d * push[:, None]
            count = np.bincount(a, minlength=n) * 0.25 + np.bincount(b, minlength=n) * 0.25 + 1
            for axis in range(3):
                p[:, axis] += weight * (np.bincount(b, move[:, axis], n) - np.bincount(a, move[:, axis], n)) / count
        p, touch = bounds(p)
        p[held] = home
        speed = (p - old) * 60 * damp
        speed[touch] *= 0.55
        quick = np.linalg.norm(speed, axis=1, keepdims=True)
        speed *= np.minimum(1.0, 3.0 / np.maximum(quick, 1e-9))
    return p.reshape(start.shape)


def finer(p, rows, across):
    """The same cloth with more places, on a smooth curve through those that it had."""
    def along(p, count):
        p = np.moveaxis(p, 0, 0)
        n = len(p)
        t = np.linspace(0, n - 1, count)
        i = np.minimum(t.astype(int), n - 2)
        f = (t - i).reshape(-1, *([1] * (p.ndim - 1)))
        q = np.concatenate([2 * p[:1] - p[1:2], p, 2 * p[-1:] - p[-2:-1]])
        a, b, c, d = q[i], q[i + 1], q[i + 2], q[i + 3]
        return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f**2 + (3 * b - a - 3 * c + d) * f**3)

    return np.swapaxes(along(np.swapaxes(along(p, rows), 0, 1), across), 0, 1)


@kept
def cloak(seed, long=1.05, hem=2.0, neck=0.40, out=0.055, back=0.004, rail=None, rows=34, across=56, bend=0.10, thick=0.017, slant=0.0, loop=3):
    """A cloak on a peg that is so far `out` from the wall, which is `back` behind the origin. It was cut as a piece of a ring, `neck`
    metres round the top and `hem` round the bottom. `rail` is a board on the wall: its foot, its top and how thick it is."""
    r = np.random.default_rng(seed)
    turn = (hem - neck) / long
    inner = neck / turn
    t, s = np.linspace(0, 1, rows), np.linspace(-0.5, 0.5, across)
    a = s[None] * turn
    far = inner + long * t[:, None]
    flat = np.stack([far * np.sin(a), -far * np.cos(a)], -1)
    # It begins gathered, in pleats of which no two are as wide.
    pleats = int(r.integers(6, 9))
    way = np.cumsum(r.uniform(0.6, 1.5, across))
    way = (way - way[0]) / (way[-1] - way[0]) * 2 * np.pi * pleats + r.uniform(0, 6)
    start = np.zeros((rows, across, 3))
    half = 0.07 + 0.20 * t[:, None] ** 0.7
    arc = far * turn
    start[..., 0] = half * 2 * s[None] + slant * t[:, None]
    start[..., 1] = -long * t[:, None] - 0.10 * (2 * np.abs(s[None])) ** 1.5 * (1 - t[:, None])
    deep = np.sqrt(np.maximum((arc / (2 * half)) ** 2 - 1, 0)) * half * 2 / (2 * np.pi * pleats) * 1.4
    start[..., 2] = out + 0.02 + np.minimum(deep, 0.07) * (1 + np.sin(way)[None]) * np.minimum(1, t[:, None] * 4)
    pins = np.zeros((rows, across), bool)
    middle = across // 2
    pins[0, middle - loop // 2: middle - loop // 2 + loop] = True
    for j in range(loop):
        start[0, middle - loop // 2 + j] = (0.006 * (j - loop // 2), 0.0, out)

    def bounds(p):
        low = np.full(len(p), back + thick / 2)
        if rail:
            low = np.where((p[:, 1] > rail[0]) & (p[:, 1] < rail[1]), low + rail[2], low)
        touch = p[:, 2] < low
        p[:, 2] = np.maximum(p[:, 2], low)
        return p, touch

    blow = r.uniform(-1, 1, (3,))
    wind = lambda step: np.array([blow[0] * np.sin(step / 17), 0, -1.5 + 1.0 * np.sin(step / 11 + blow[1])])
    return fall(flat, start, pins, bounds, bend, thick, wind=wind)


@kept
def over(seed, wide, front, back, askew=0.0, sag=0.01, edge=0.006, gather=0.9, rows=34, across=30, bend=0.05, thick=0.010, wall=None, below=None):
    """A cloth over a line, `front` metres of it on the side where Z grows and `back` on the other. It was pulled together there to
    `gather` of its width, and `askew` is how much longer it is at the one end. `wall` is where the wall is behind it, if it touches it, and `below` what Y it lies down on."""
    r = np.random.default_rng(seed)
    long = front + back
    down = np.linspace(-back, front, rows)
    s = np.linspace(-0.5, 0.5, across)
    # It was thrown there, and hangs lower at the one end of it.
    down_ = down[:, None] * (1 + askew * s[None] * np.sign(down)[:, None])
    flat = np.stack(np.broadcast_arrays(wide * s[None], -down_), -1).astype(float)
    top = int(np.argmin(np.abs(down)))
    # Where the line has it, it lies in folds that a hand made.
    own = np.cumsum(r.uniform(0.35, 1.0, across - 1) ** 1.5)
    own = np.concatenate([[0], own / own[-1]]) - 0.5
    x = wide * gather * (0.35 * s + 0.65 * own)
    spare = np.sqrt(np.maximum((wide / (across - 1)) ** 2 - np.gradient(x) ** 2, 0))
    lift = np.cumsum(spare * np.sign(np.sin(np.linspace(0, 2 * np.pi * r.uniform(2.5, 4.0), across) + r.uniform(0, 6))))
    lift = (lift - lift.mean()) * 0.5
    start = np.zeros((rows, across, 3))
    start[..., 0] = x[None]
    side = np.sign(down)[:, None]
    start[..., 1] = -np.abs(down_) - sag * np.cos(np.pi * s)[None]
    start[..., 2] = side * (edge + 0.006) + lift[None] * 0.5 * np.minimum(1, np.abs(down)[:, None] * 12)
    start[top, :, 1] += edge
    pins = np.zeros((rows, across), bool)
    pins[top] = True

    def bounds(p):
        touch = np.zeros(len(p), bool)
        line = -sag * np.cos(np.pi * np.clip(p[:, 0] / (wide * gather), -0.5, 0.5))
        dy, dz = p[:, 1] - line, p[:, 2]
        d = np.maximum(np.hypot(dy, dz), 1e-6)
        inside = d < edge + 0.002
        for axis, e in ((1, dy), (2, dz)):
            p[:, axis] += np.where(inside, e / d * (edge + 0.002 - d), 0)
        touch |= inside
        if wall is not None:
            touch |= p[:, 2] < wall + thick / 2
            p[:, 2] = np.maximum(p[:, 2], wall + thick / 2)
        if below is not None:
            touch |= p[:, 1] < below
            p[:, 1] = np.maximum(p[:, 1], below)
        return p, touch

    push = r.uniform(-1, 1, 2)
    wind = lambda step: np.array([0.3 * push[0], 0, 0.9 * np.sin(step / 13 + push[1])])
    return fall(flat, start, pins, bounds, bend, thick, steps=300, wind=wind)
