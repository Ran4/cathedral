"""The room under the old Gaunt house, in metres of the game: X, Y up, Z.

Y counts from the floor of the house. Everything solid below 2.5 m stands where the house
was solid before the room was cut out of it, so nobody's way through the lane is closed.
The numbers that the game needs too are in `src/city/gaunt.rs`; a test compares them.
"""
import numpy as np

# The two houses as the plan has them.
FERRANT = np.array([(-160.868, -5.491), (-158.776, 24.436), (-176.732, 25.691)])
GAUNT_X, WING_Z, STREET_Z, YARD_X, BLOCK_Z = -157.8, -5.9, -15.9, -166.8, 26.1

BOARDS = 3.75   # the underside of the ceiling
BEAMS = 3.42    # the underside of what carries it
HOUSE = 3.90    # where the house above begins
COVER_Z = 20.5  # the lane is roofed from the wing to here

LEFT = -161.4       # the wall of the wing on the left, seen towards the street
RIGHT = -155.9      # the wall with the salt
ARCH_Z = -14.5      # the inner face of the wall with the arch to the street
ARCH = (-160.05, 1.35, 1.75)   # middle, half the width, springing
BACK_Z = 27.3       # the back of the arcade in the west
GATE_X = -166.0     # the inner face of the arch in the west
SALT = (ARCH_Z, -4.35)         # the part of the right wall with a picture of its own
SALT_ARC = 5.3                 # metres of wall from the foot to the top of that picture

SACKS_Z = -3.0      # where the sacks by the post lie

# Where the wall has given way under the wet salt: z, y, half sizes along and up, depth.
BELLIES = [(-13.55, 2.95, 0.85, 1.10, 0.55), (-12.0, 2.85, 0.98, 1.20, 0.74), (-10.15, 2.80, 1.12, 1.25, 0.88),
           (-8.10, 2.72, 1.18, 1.32, 0.96), (-5.95, 2.66, 1.12, 1.36, 0.92), (5.2, 2.95, 1.7, 1.05, 0.42)]


def ferrant_x(z):
    """The long wall of Doctor Ferrant's house, on the left."""
    (ax, az), (bx, bz) = FERRANT[0], FERRANT[1]
    return ax + (bx - ax) * (np.asarray(z, float) - az) / (bz - az)


def ferrant_z(x):
    """The short wall of the same house, on the arm to the west."""
    (ax, az), (bx, bz) = FERRANT[1], FERRANT[2]
    return az + (bz - az) * (np.asarray(x, float) - ax) / (bx - ax)


def right_x(z):
    """The foot of the wall on the right, before it bulges."""
    return np.interp(z, [-15.9, 2.0, 9.0, 18.0, 27.3], [RIGHT, RIGHT, -156.45, -156.75, -156.75])


def lumps(a, b, seed):
    """Slow unevenness, about one metre to the wave, between -1 and 1."""
    r = np.random.default_rng(seed)
    out = np.zeros(np.broadcast(a, b).shape)
    for _ in range(7):
        k, turn = r.uniform(2.0, 6.5), r.uniform(0, 2 * np.pi)
        out += np.sin(k * (np.cos(turn) * a + np.sin(turn) * b) + r.uniform(0, 6.28))
    return out / 4.5


def belly(z, y):
    """How far the wall stands out over its foot."""
    z, y = np.broadcast_arrays(np.asarray(z, float), np.asarray(y, float))
    out = 0.05 * np.clip(1 - y / 0.9, 0, 1)
    for k, (zc, yc, a, b, d) in enumerate(BELLIES):
        turn = np.arctan2((y - yc) / b, (z - zc) / a)
        size = 1 + 0.045 * np.sin(2 * turn + k) + 0.035 * np.sin(3 * turn + 2.1 * k)
        r = np.hypot((z - zc) / a, (y - yc) / b) / size
        out = np.maximum(out, d * np.clip(1 - np.clip(r, 0, 1)**2.5, 0, 1)**(1 / 2.2))
    swell = np.clip(out / 0.4, 0, 1)
    return out + swell * 0.028 * lumps(z, y, 4) + 0.012 * lumps(2.2 * z, 2.2 * y, 9)


def salt_along(z):
    """Where on its picture, from 0 to 1, a place along the painted wall is. The picture is
    spread a little over the sides of the bellies, or it would be drawn out there."""
    s = np.linspace(*SALT, 2000)
    steep = np.gradient(belly(s, np.full_like(s, 2.6)), s)
    run = np.cumsum(np.hypot(1, 0.75 * np.clip(steep, -2.2, 2.2)))
    run = (run - run[0]) / (run[-1] - run[0])
    return np.interp(z, s, run)


def salt_metres():
    """The mean width of that picture in metres of wall."""
    s = np.linspace(*SALT, 2000)
    steep = np.gradient(belly(s, np.full_like(s, 2.6)), s)
    return float(np.mean(np.hypot(1, 0.75 * np.clip(steep, -2.2, 2.2))) * (SALT[1] - SALT[0]))


def right_wall(z, count, top=HOUSE, foot=-0.45):
    """Columns of the wall at `z` with `count` points each, evenly up along its surface.
    Gives the points and how far up along the wall they are."""
    y = np.linspace(foot, top, 420)
    zz, yy = np.meshgrid(z, y, indexing="ij")
    x = right_x(zz) - belly(zz, yy)
    step = np.hypot(np.diff(x, axis=1), np.diff(yy, axis=1))
    arc = np.concatenate([np.zeros((len(z), 1)), np.cumsum(step, 1)], 1)
    points, up = np.empty((len(z), count, 3)), np.empty((len(z), count))
    for i in range(len(z)):
        s = np.linspace(0, arc[i, -1], count)
        up[i] = s
        points[i] = np.stack([np.interp(s, arc[i], x[i]), np.interp(s, arc[i], y),
                              np.full(count, z[i])], 1)
    return points, up
