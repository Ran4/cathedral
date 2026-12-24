"""What the years have done to bronze and stone, as a colour for each point. Only numpy.

Places are metres over the street. `open` is how much of the sky a point sees, 0..1, and `edge`
how sharply it stands out from what is round it.
"""

import numpy as np

from field import smoothstep
from plinth import Noise


def mixed(a, b, t):
    return a * (1 - t[:, None]) + np.asarray(b) * t[:, None]


def edges(V, T, N, times=2):
    """How far each point stands out over its neighbours, against how far off they are."""
    E = np.unique(np.sort(np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]), 1), axis=0)
    n = np.maximum(np.bincount(E.ravel(), minlength=len(V)), 1)[:, None]

    def mean(q):
        s = np.zeros_like(q)
        np.add.at(s, E[:, 0], q[E[:, 1]])
        np.add.at(s, E[:, 1], q[E[:, 0]])
        return s / n

    away = np.linalg.norm(V[E[:, 0]] - V[E[:, 1]], axis=1)
    far = np.zeros(len(V))
    np.add.at(far, E[:, 0], away)
    np.add.at(far, E[:, 1], away)
    out = -np.einsum("ij,ij->i", mean(V) - V, N)[:, None] / (far[:, None] / n + 1e-9)
    for _ in range(times):
        out = (out + mean(out)) / 2
    return out[:, 0]


def droppings(P, N, perches, seed):
    """White on what birds sit on, and in runs below it."""
    r, noise = np.random.default_rng(seed), Noise(seed)
    out = np.zeros(len(P))
    for x, y, z, wide, long in perches:
        for _ in range(int(5 + wide * 6)):
            at = np.array([x + r.normal(0, wide * 0.5), z + r.normal(0, wide * 0.5)])
            d = np.hypot(P[:, 0] - at[0], P[:, 2] - at[1])
            down = y + 0.25 - P[:, 1]
            end = long * r.uniform(0.25, 1.0)
            thick = r.uniform(0.035, 0.085) * (1 - 0.5 * np.clip(down / end, 0, 1))
            run = smoothstep(thick, thick * 0.35, d + 0.03 * noise(P * 6)) * smoothstep(end, end * 0.55, down) * (down > 0)
            out = np.maximum(out, run)
        near = smoothstep(wide, wide * 0.2, np.hypot(P[:, 0] - x, P[:, 2] - z)) * smoothstep(0.5, 0.05, np.abs(y - P[:, 1]))
        out = np.maximum(out, near * smoothstep(0.35, 0.8, N[:, 1]) * smoothstep(-0.05, 0.25, noise(P * 5.0)))
    return out * smoothstep(-0.55, 0.1, N[:, 1])


def bronze(P, N, open_, edge, perches, seed, darker=0.0):
    noise = Noise(seed)
    long = noise(P * [2.4, 0.16, 2.4]) + 0.6 * noise(P * [5.5, 0.35, 5.5] + 3)
    cloud = noise.rough(P * 0.55, 3)
    wet = 0.80 * open_ + 0.26 * N[:, 1] + 0.26 * long + 0.16 * cloud
    c = np.tile([0.052, 0.045, 0.032], (len(P), 1))
    c = mixed(c, [0.135, 0.112, 0.074], smoothstep(0.08, 0.45, open_))
    c = mixed(c, [0.165, 0.248, 0.200], 0.92 * smoothstep(0.32 + darker, 0.70 + darker, wet))
    c = mixed(c, [0.290, 0.420, 0.348], 0.78 * smoothstep(0.66 + darker, 1.08 + darker, wet))
    runs = smoothstep(0.30, 0.75, noise(P * [7.0, 0.22, 7.0] + 9) + 0.35 * long) * smoothstep(0.35, 0.7, open_) * smoothstep(0.9, 0.2, N[:, 1])
    c = mixed(c, [0.375, 0.515, 0.435], 0.62 * runs)
    black = smoothstep(0.35, 0.80, noise(P * [6.0, 0.25, 6.0] + 21) - 0.25 * long) * smoothstep(0.9, 0.2, N[:, 1])
    c = mixed(c, [0.070, 0.066, 0.050], 0.55 * black)
    # Rubbed by wind and rain: the edges show the metal.
    c = mixed(c, [0.430, 0.430, 0.300], 0.66 * smoothstep(0.10, 0.34, edge) * smoothstep(0.2, 0.6, open_))
    c = mixed(c, [0.62, 0.61, 0.55], 0.80 * droppings(P, N, perches, seed + 5))
    return np.clip(c, 0, 1)


def gilding(P, N, open_, edge, seed):
    noise = Noise(seed)
    c = np.tile([0.80, 0.50, 0.13], (len(P), 1))
    c = mixed(c, [0.30, 0.165, 0.050], smoothstep(0.75, 0.25, open_))
    c = mixed(c, [0.20, 0.21, 0.135], 0.75 * smoothstep(0.28, 0.75, noise.rough(P * [3.0, 1.2, 3.0], 3)))  # where the leaf is gone
    return mixed(c, [0.95, 0.68, 0.26], 0.6 * smoothstep(0.12, 0.35, edge))


def stone(P, N, open_, edge, tint, use, seed):
    noise = Noise(seed)
    x, y, z = P.T
    turn = np.arctan2(z / 0.911, x)
    cloud = noise.rough(P * 0.9, 3)
    c = np.array([0.475, 0.425, 0.335]) * tint * (1 + 0.16 * cloud)[:, None]
    c = mixed(c, [0.60, 0.555, 0.455], 0.45 * smoothstep(0.08, 0.30, edge) * smoothstep(0.4, 0.8, open_))
    runs = noise(np.column_stack([turn * 9, y * 0.35, 0 * y])) + 0.6 * noise(np.column_stack([turn * 23, y * 0.6, 0 * y + 5]))
    c = mixed(c, [0.135, 0.120, 0.092], 0.80 * smoothstep(0.62, 0.18, open_))  # soot where no rain comes
    c = mixed(c, [0.150, 0.135, 0.105], 0.74 * smoothstep(0.02, 0.62, runs) * smoothstep(0.5, 2.3, y))
    c = mixed(c, [0.220, 0.195, 0.150], 0.55 * smoothstep(0.05, 0.55, noise.rough(P * 2.4 + 31, 3)))
    # Copper from the bronze, down over the cap and the die.
    copper = smoothstep(0.10, 0.70, noise(np.column_stack([turn * 6.5, y * 0.12, 0 * y + 11])) + 0.45 * noise(np.column_stack([turn * 17, y * 0.3, 0 * y + 17])))
    copper *= smoothstep(0.7, 2.2, y) * (0.55 + 0.45 * smoothstep(2.5, 2.95, y))
    c = mixed(c, [0.190, 0.355, 0.285], 0.80 * copper)
    # Moss on ledges, in joints and low down, most on the north side, which is towards +x.
    damp = 0.30 * smoothstep(0.35, 0.95, N[:, 1]) + 0.42 * smoothstep(0.75, 0.30, open_) + 0.35 * smoothstep(0.55, -0.05, y) + 0.16 * x / 4.5 + 0.55 * noise.rough(P * 1.5 + 4, 3)
    c = mixed(c, np.array([0.092, 0.118, 0.034]), 0.90 * smoothstep(0.44, 0.74, damp) * (1 - 0.9 * use))
    c = mixed(c, [0.20, 0.165, 0.115], 0.55 * smoothstep(0.42, 0.0, y))  # splashed from the street
    c = mixed(c, np.array([0.385, 0.325, 0.235]), 0.72 * use * smoothstep(0.35, 0.5, y))  # sat smooth
    ring = [(np.cos(a) * 3.86, 2.58, np.sin(a) * 3.52, 0.20, 1.7) for a in np.random.default_rng(seed).uniform(0, 2 * np.pi, 13)]
    return np.clip(mixed(c, [0.66, 0.65, 0.59], 0.82 * droppings(P, N, ring, seed + 3)), 0, 1)
