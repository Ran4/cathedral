# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Paint what the streets are laid with: cobbles, flags and trodden earth, and the stone of the
common houses and the weather on all walls. Nothing is downloaded.

    uv run --script scripts/gator/paint.py [--png DIRECTORY] [--only-png] [--only NAME]

`street_stone.ktx2` has the three as layers, colour with the height of the surface as its
opacity (black is the lowest). `street_relief.ktx2` has their normals, with how open the place
is to the sky in blue, and noise for the shader as its opacity. `wall_weather.ktx2` has what
`walls.wgsl` lays over every wall. `wall_stone.ktx2` is the rubble of the houses (RUBBLE in
src/city/gator.rs), and as light as the fieldstone was that it stands for. All of them repeat
both ways, over SPAN metres, the weather over 8 and the rubble over STONE_SPAN.
"""
import argparse
import subprocess
from itertools import islice
from pathlib import Path
from struct import pack

import numpy as np

OUT = Path(__file__).resolve().parents[2] / "assets/textures"
F = np.float32
SPAN = 6.0
SIZE = 2048
# RUBBLE_TIMES in src/city/gator.rs of these go on the seven metres of a wall.
STONE_SPAN = 7.0 / 1.5


class Sheet:
    """A square picture of `size` pixels over `span` metres that repeats both ways."""

    def __init__(self, seed, size=SIZE, span=SPAN):
        self.n, self.span, self.r = size, span, np.random.default_rng(seed)
        self.at = (np.arange(size, dtype=F) + 0.5) * span / size

    def noise(self, across, down=None):
        """Smooth noise with waves of about so many metres."""
        w, h = (max(1, round(self.span / v)) for v in (across, down or across))
        a = self.r.uniform(-1, 1, (h, w)).astype(F)
        x, y = np.arange(self.n, dtype=F) * w / self.n, np.arange(self.n, dtype=F) * h / self.n
        ix, iy = x.astype(int), y.astype(int)
        s = lambda t: t * t * (3 - 2 * t)
        tx, ty = s(x - ix), s(y - iy)
        row = a[:, ix % w] * (1 - tx) + a[:, (ix + 1) % w] * tx
        return row[iy % h] * (1 - ty[:, None]) + row[(iy + 1) % h] * ty[:, None]

    def clouds(self, *scales):
        share = [0.62**k for k in range(len(scales))]
        return sum(s * self.noise(v) for s, v in zip(share, scales)) / sum(share)

    def drift(self, largest, smallest, rough=1.0):
        """Noise with no direction at all, as clouds and stains are: waves of every length
        between two, the long ones stronger the less `rough` it is."""
        fx = np.fft.rfftfreq(self.n, self.span / self.n)
        fy = np.fft.fftfreq(self.n, self.span / self.n)[:, None]
        f = np.hypot(fx, fy)
        f[0, 0] = 1
        keep = f ** -(2.6 - rough) * np.exp(-(f * smallest) ** 2) * (1 - np.exp(-(f * largest) ** 4))
        keep[0, 0] = 0
        wave = np.fft.rfft2(self.r.standard_normal((self.n, self.n))) * keep
        out = np.fft.irfft2(wave, s=(self.n, self.n)).astype(F)
        return out / out.std() * 0.33

    def cut(self, sizes):
        """Lengths between the two sizes that fill the sheet, as the places of the joints."""
        parts = []
        while sum(parts) < self.span - sizes[0] * 0.6:
            parts.append(self.r.uniform(*sizes))
        return np.concatenate([[0], np.cumsum(np.array(parts) * self.span / sum(parts))])

    def stones(self, courses, lengths, wobble, round_m, sway=0.0):
        """Stones in courses: the way to the nearest joint, the number of the stone at each
        pixel and how many there are. The courses swing `sway` metres to both sides."""
        edge = self.cut(courses)
        bend = self.noise(1.5, 0.9) * 0.6 + self.noise(0.5) * 0.4
        X = (self.at[None] + wobble * (self.noise(0.2) + 0.5 * self.noise(0.07))) % self.span
        swing = sway * (self.noise(3.0, 3.0) + 0.5 * self.noise(1.2, 1.2))
        Y = (self.at[:, None] + swing + wobble * (1.6 * bend + self.noise(0.22) + 0.5 * self.noise(0.07))) % self.span
        row = np.clip(np.searchsorted(edge, Y, side="right") - 1, 0, len(edge) - 2)
        up = np.minimum(Y - edge[row], edge[row + 1] - Y)
        near, sid, count = np.empty((self.n, self.n), F), np.empty((self.n, self.n), np.int32), 0
        for k in range(len(edge) - 1):
            cuts, here = self.cut(lengths), row == k
            x = (X[here] + self.r.uniform(0, self.span)) % self.span
            c = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, len(cuts) - 2)
            near[here] = np.minimum(x - cuts[c], cuts[c + 1] - x)
            sid[here] = count + c
            count += len(cuts) - 1
        # The corners are worn round.
        a, b = np.maximum(round_m - near, 0), np.maximum(round_m - up, 0)
        return np.where((a > 0) & (b > 0), round_m - np.hypot(a, b), np.minimum(near, up)).astype(F), sid, count

    def rubble(self, courses, lengths, wobble, round_m, split):
        """Stones as a mason lays what the field gave: rough courses, and here and there two low
        stones on each other in the place of one, `split` of them. The same three as `stones`."""
        edge = self.cut(courses)
        wave = lambda: self.noise(0.9) * 0.6 + self.noise(0.35) * 0.5 + self.noise(0.12) * 0.35 + self.noise(0.05) * 0.2
        X, Y = (self.at[None] + wobble * wave()) % self.span, (self.at[:, None] + 1.3 * wobble * wave()) % self.span
        row = np.clip(np.searchsorted(edge, Y, side="right") - 1, 0, len(edge) - 2)
        near, up, sid, count = np.empty((self.n, self.n), F), np.empty((self.n, self.n), F), np.empty((self.n, self.n), np.int32), 0
        for k in range(len(edge) - 1):
            cuts, here = self.cut(lengths), row == k
            many, high = len(cuts) - 1, edge[k + 1] - edge[k]
            # No joint stands quite upright.
            y = Y[here] - edge[k]
            lean = self.r.normal(0, 0.10, many + 1)
            lean[-1] = lean[0]
            x = (X[here] + self.r.uniform(0, self.span)) % self.span
            c = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, many - 1)
            tilt = lambda i: cuts[i] + lean[i] * (y - high / 2)
            c = np.where(x < tilt(c), c - 1, np.where(x > tilt(c + 1), c + 1, c))
            # Round the end of the sheet the last stone goes on as the first.
            left, right = x - np.where(c < 0, tilt(0 * c + many - 1) - self.span, tilt(np.maximum(c, 0))), \
                np.where(c >= many, tilt(0 * c + 1) + self.span, tilt(np.minimum(c + 1, many))) - x
            c = c % many
            at = np.where(self.r.random(many) < split, self.r.uniform(0.36, 0.64, many), 0)[c] * high
            over = (at > 0) & (y > at)
            up[here] = np.minimum(np.where(over, y - at, y), np.where((at > 0) & ~over, at - y, high - y))
            near[here] = np.minimum(left, right)
            sid[here] = count + 2 * c + over
            count += 2 * many
        a, b = np.maximum(round_m - near, 0), np.maximum(round_m - up, 0)
        return np.where((a > 0) & (b > 0), round_m - np.hypot(a, b), np.minimum(near, up)).astype(F), sid, count


def step(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (np.asarray(b, F) - a) * t[..., None]


def tones(s, count, colours, spread, warm=0.02):
    """A colour for each stone, near one of these."""
    pick = np.array(colours, F)[s.r.choice(len(colours), count)]
    light = np.clip(s.r.normal(0, spread, count), -2.2 * spread, 2.2 * spread)
    hue = np.clip(s.r.normal(0, warm, count), -2 * warm, 2 * warm)
    return pick * (1 + light[:, None]) * np.stack([1 + hue, np.ones(count), 1 - 1.5 * hue], 1)


def straws(s, number, longs, where):
    """Bits of straw, denser where `where` is more. 0 to 1."""
    out = np.zeros((s.n, s.n), F)
    x, y = s.r.integers(0, s.n, number), s.r.integers(0, s.n, number)
    keep = s.r.random(number) < where[y, x]
    for x0, y0 in zip(x[keep], y[keep]):
        turn, bent, long = s.r.uniform(0, 2 * np.pi), s.r.normal(0, 0.006), s.r.uniform(*longs) * s.n / s.span
        k = np.arange(int(long))
        way = turn + bent * k
        xs, ys = (x0 + np.cumsum(np.cos(way))).astype(int) % s.n, (y0 + np.cumsum(np.sin(way))).astype(int) % s.n
        out[ys, xs] = np.maximum(out[ys, xs], s.r.uniform(0.45, 1))
    # About as thick as it is in life, a pixel and a half.
    return np.maximum(out, 0.45 * np.maximum(np.roll(out, 1, 0), np.roll(out, 1, 1)))


def cobbles():
    s = Sheet(4101)
    joint, sid, count = s.stones((0.105, 0.235), (0.11, 0.38), 0.028, 0.060, 0.16)
    joint = joint + 0.006 * s.noise(0.05) + 0.003 * s.noise(0.02)
    grain, cloud = s.clouds(0.05, 0.02, 0.009), s.clouds(1.6, 0.6, 0.25)
    of = lambda lo, hi: s.r.uniform(lo, hi, count).astype(F)[sid]
    # Here and there one has gone, and others have sunk.
    there = (of(0, 1) > 0.025).astype(F)
    face = step(joint, 0.007, 0.026) * there
    dome = np.sqrt(np.clip(joint / 0.062, 0, 1)) * (0.25 + 0.75 * there)
    x, y = np.meshgrid(s.at, s.at)
    lean = of(-1, 1) * np.sin(2 * np.pi * x / s.span * 5) + of(-1, 1) * np.sin(2 * np.pi * y / s.span * 5)
    height = dome * (0.021 + of(-0.010, 0.006)) + 0.0045 * lean * face
    height += face * (0.0022 * s.noise(0.07) + 0.0012 * s.noise(0.026) + 0.0006 * s.noise(0.011))
    height += 0.004 * cloud
    rgb = tones(s, count, [(91, 87, 80), (88, 84, 78), (95, 89, 80), (83, 80, 75), (90, 83, 74)], 0.055, 0.010)[sid].astype(F)
    rgb *= (1 + 0.20 * grain + 0.14 * s.drift(1.6, 0.05, 0.8))[..., None]
    # Feet and wheels have rubbed the tops pale, and the sides are dark with old dirt.
    rgb *= (0.80 + 0.26 * step(dome, 0.45, 1.0))[..., None]
    earth = np.array([68, 58, 46], F) * (1 + 0.32 * grain)[..., None]
    rgb = mix(rgb, earth, 1 - face)
    silt = step(s.drift(1.4, 0.06, 0.8), -0.05, 0.45) * (1 - step(dome, 0.6, 1.05))
    rgb = mix(rgb, np.array([80, 67, 51], F) * (1 + 0.25 * grain)[..., None], 0.7 * silt)
    moss = step(s.drift(1.2, 0.08, 0.8), 0.2, 0.6) * (1 - step(joint, 0.006, 0.022))
    rgb = mix(rgb, np.array([62, 64, 36], F), 0.55 * moss)
    return rgb, height


def flags():
    s = Sheet(4207)
    joint, sid, count = s.stones((0.27, 0.54), (0.30, 0.82), 0.020, 0.040, 0.05)
    joint = joint + 0.005 * s.noise(0.06) + 0.003 * s.noise(0.022)
    grain, cloud = s.clouds(0.05, 0.02, 0.009), s.clouds(1.4, 0.5, 0.2)
    of = lambda lo, hi: s.r.uniform(lo, hi, count).astype(F)[sid]
    face = step(joint, 0.004, 0.015)
    x, y = np.meshgrid(s.at, s.at)
    lean = of(-1, 1) * np.sin(2 * np.pi * x / s.span * 2) + of(-1, 1) * np.sin(2 * np.pi * y / s.span * 2)
    height = 0.013 * np.sqrt(np.clip(joint / 0.045, 0, 1)) + (of(-0.006, 0.005) + 0.004 * lean) * face
    height += face * (0.0042 * s.noise(0.25) + 0.0028 * s.noise(0.09) + 0.0012 * s.noise(0.032) + 0.0006 * s.noise(0.012))
    # The middle of a flag is worn hollow, and some have cracked across.
    height -= 0.004 * step(joint, 0.06, 0.24) * of(0, 1)
    fault = np.abs(s.noise(2.0) + 0.20 * s.noise(0.45) + 0.05 * s.noise(0.08) + 0.02 * s.noise(0.03))
    crack = (1 - step(fault, 0.002, 0.008)) * (of(0, 1) > 0.6) * face
    height -= 0.008 * crack
    rgb = tones(s, count, [(107, 101, 91), (102, 97, 89), (111, 103, 91), (97, 92, 85), (104, 96, 85)], 0.040, 0.010)[sid].astype(F)
    rgb *= (1 + 0.17 * grain + 0.13 * cloud + 0.07 * s.noise(0.3))[..., None]
    rgb *= (1 - 0.18 * (1 - step(joint, 0.012, 0.06)) * face)[..., None]
    pit = step(s.clouds(0.05, 0.03, 0.017, 0.009), 0.30, 0.60) * step(s.noise(0.5), -0.4, 0.4) * face
    rgb *= (1 - 0.20 * pit)[..., None]
    height -= 0.0025 * pit
    earth = np.array([64, 53, 41], F) * (1 + 0.32 * grain)[..., None]
    rgb = mix(rgb, earth, np.clip(1 - face + 0.8 * crack, 0, 1))
    stain = step(s.drift(1.5, 0.03, 0.9), 0.05, 0.55)
    rgb = mix(rgb, np.array([84, 71, 55], F) * (1 + 0.2 * grain)[..., None], 0.42 * stain)
    return rgb, height


def soil():
    s = Sheet(4303)
    grain, cloud = s.clouds(0.05, 0.02, 0.009), s.clouds(1.5, 0.55, 0.2)
    height = 0.010 * s.drift(1.2, 0.05, 0.9) + 0.009 * s.drift(0.28, 0.02, 1.0) + 0.003 * s.drift(0.05, 0.006, 1.2) + 0.010
    rgb = np.array([90, 78, 63], F) * (1 + 0.24 * s.drift(1.5, 0.02, 0.9) + 0.20 * grain + 0.10 * s.drift(0.3, 0.02, 1.0))[..., None]
    # Pebbles pressed into it.
    small = s.noise(0.034) * 0.75 + s.noise(0.021) * 0.35 + 0.35 * s.noise(0.6)
    stone = step(small, 0.62, 0.74)
    rgb = mix(rgb, np.array([116, 105, 90], F) * (1 + 0.25 * s.noise(0.1))[..., None], 0.75 * stone)
    height += 0.006 * stone
    straw = straws(s, 9000, (0.03, 0.16), 0.10 + 0.9 * step(s.clouds(1.2, 0.4, 0.15), 0.0, 0.5))
    rgb = mix(rgb, np.array([146, 126, 90], F), 0.55 * straw)
    height += 0.003 * straw
    return rgb, height


def rubble():
    """The wall of a common house: field stones and rough sandstone, in lime as old as they are."""
    s = Sheet(4603, SIZE, STONE_SPAN)
    joint, sid, count = s.rubble((0.15, 0.27), (0.17, 0.48), 0.020, 0.030, 0.22)
    # Neither grain has a grid in it, which one would see: two metres to a thousand pixels.
    grain, sand = s.drift(0.09, 0.006, 1.1), s.drift(0.02, 0.003, 1.4)
    of = lambda lo, hi: s.r.uniform(lo, hi, count).astype(F)[sid]
    # How far in on its stone a place is. The lime between two is one to four centimetres broad.
    inner = joint - 0.008 - 0.004 * s.noise(0.35) - of(-0.002, 0.004) + 0.006 * s.noise(0.055) + 0.0045 * s.noise(0.024) + 0.003 * grain
    face = step(inner, 0.0, 0.008)
    x, y = np.meshgrid(s.at, s.at)
    lean = of(-1, 1) * np.sin(2 * np.pi * x / s.span * 4) + of(-1, 1) * np.sin(2 * np.pi * y / s.span * 6)
    # Broken, not worn: nearly flat, with edges where a flake has gone.
    rough = 0.0050 * s.noise(0.15) + 0.0050 * np.abs(s.noise(0.085)) + 0.0032 * np.abs(s.noise(0.040)) + 0.0026 * grain + 0.0012 * sand
    height = face * (0.009 + of(-0.004, 0.006) + 0.004 * np.sqrt(np.clip(inner / 0.030, 0, 1)) + 0.003 * lean + rough)
    height += (1 - face) * (0.0022 * sand + 0.0030 * s.noise(0.06))
    # Grey for the most part and some brown, and none that one would know again.
    rgb = tones(s, count, [(97, 92, 85), (92, 88, 83), (101, 94, 84), (84, 81, 77), (106, 93, 77), (95, 87, 77)], 0.070, 0.008)[sid].astype(F)
    rgb *= (1 + 0.24 * grain + 0.12 * sand + 0.13 * s.drift(1.2, 0.04, 0.8) + 0.08 * s.noise(0.22, 0.03))[..., None]
    # Here and there soot, and a pale lichen on the faces.
    rgb *= (1 - 0.22 * step(s.drift(0.8, 0.02, 0.9), 0.10, 0.55))[..., None]
    lichen = step(s.drift(0.5, 0.012, 1.0), 0.40, 0.62) * face
    rgb = mix(rgb, np.array([116, 113, 101], F) * (1 + 0.25 * grain)[..., None], 0.40 * lichen)
    lime = np.array([112, 106, 96], F) * (1 + 0.34 * sand + 0.16 * grain)[..., None]
    lime = mix(lime, np.array([70, 63, 53], F) * (1 + 0.30 * grain)[..., None], 0.85 * step(s.drift(0.9, 0.03, 0.9), -0.15, 0.45))
    # It has run out over the edges of the stones, and there it is thin.
    smear = 0.6 * (1 - step(inner + 0.010 * s.noise(0.05) + 0.006 * grain, 0.000, 0.022))
    rgb = mix(rgb, lime, np.maximum(1 - face, smear))
    # No light falls on it in the game that knows these heights, so their shade is painted: it is
    # dark in the joints, and more so under a stone than on it.
    shape = relief(height, s.span) / 255
    rgb *= ((0.45 + 0.55 * shape[..., 2]) * (1 - 0.60 * np.clip(2 * shape[..., 1] - 1, -0.35, 0.5)))[..., None].astype(F)
    # The tones of the houses were chosen for the fieldstone, so it gives back as much as that.
    from PIL import Image
    before = np.asarray(Image.open(OUT / "ombreval_fieldstone.png").convert("RGB"), F) / 255
    light = (np.clip(rgb, 0, 255) / 255) ** 2.2
    print("the fieldstone", (before**2.2).mean((0, 1)).round(4), "this before", light.mean((0, 1)).round(4))
    return 255 * np.clip(light * ((before**2.2).mean() / light.mean()), 0, 1) ** (1 / 2.2), height


def relief(height, span):
    """Normals in red and green, and in blue how much of the sky a place sees between its
    neighbours. Red is towards the right of the picture and green towards its foot."""
    d = height.shape[0] / (2 * span)
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * d
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * d
    long = np.sqrt(dx * dx + dy * dy + 1)
    hollow = np.zeros_like(height)
    for reach in (4, 9, 18):
        ring = sum(np.roll(height, (round(reach * np.sin(a)), round(reach * np.cos(a))), (0, 1))
                   for a in np.arange(8) * np.pi / 4) / 8
        hollow += np.clip(ring - height, 0, None) / 0.012
    open_ = np.clip(1 - 0.42 * hollow, 0.25, 1)
    return np.dstack([-dx / long * 0.5 + 0.5, -dy / long * 0.5 + 0.5, open_]) * 255


def even(noise):
    """The same noise with as much of every value from 0 to 1, so that a limit says a share."""
    order = np.empty(noise.size, F)
    order[np.argsort(noise, None)] = np.linspace(0, 1, noise.size, dtype=F)
    return order.reshape(noise.shape)


def noises():
    """What goes with the three reliefs as their opacity: two clouds and loose straw."""
    s = Sheet(4511)
    cloud = lambda: even(s.drift(2.2, 0.02, 0.95))
    thick = 0.12 + 0.88 * step(s.clouds(1.1, 0.4, 0.15), -0.2, 0.4)
    return [cloud(), cloud(), straws(s, 26000, (0.04, 0.22), thick)]


def weather():
    """What has happened to a wall, each in its own colour, over 8 m: red is where the wash
    has come off or has been mended, green how the rain has run, blue cracks and pits, and the
    opacity a slow change of tone."""
    s = Sheet(4409, 2048, 8.0)
    patch = even(s.drift(2.2, 0.012, 1.0))
    run = 0.5 * s.noise(0.17, 5.0) + 0.42 * s.noise(0.06, 2.6) + 0.30 * s.noise(0.023, 1.3) + 0.12 * s.noise(0.011, 0.4)
    run = even(run)
    fault = np.abs(s.noise(1.3) + 0.5 * s.noise(0.4) + 0.2 * s.noise(0.11) + 0.08 * s.noise(0.04))
    crack = (1 - step(fault, 0.002, 0.012)) * step(s.noise(1.7), -0.05, 0.4)
    pit = step(s.noise(0.05) * 0.6 + s.noise(0.02) * 0.6, 0.46, 0.8) * step(s.noise(0.7), -0.1, 0.5)
    slow = even(s.drift(3.2, 0.05, 0.6))
    return np.dstack([patch, run, np.clip(np.maximum(crack, 0.7 * pit), 0, 1), slow]) * 255


# ------------------------------------------------------------------ the files

def halves(light):
    """Every size of a picture down to one pixel, the largest first. An odd row or column is
    left out of the next, as the sizes of a graphics card are."""
    while True:
        yield light
        h, w = light.shape[:2]
        if h == w == 1:
            return
        if h > 1:
            light = light[:h // 2 * 2].reshape(h // 2, 2, w, -1).mean(1)
        if w > 1:
            light = light[:, :w // 2 * 2].reshape(light.shape[0], w // 2, 2, -1).mean(2)


def raw(light, colour):
    out = light.copy()
    if colour:
        out[..., :3] = np.clip(out[..., :3], 0, 1) ** (1 / 2.2)
    return np.uint8(np.clip(out * 255 + 0.5, 0, 255))


def ktx2(layers, colour):
    """Pictures of the same size with four channels, 0 to 255, as the layers of one file with
    all its smaller sizes. Colours are averaged in linear light."""
    sizes = []
    for picture in layers:
        light = np.asarray(picture, F) / 255
        if colour:
            light = np.dstack([np.clip(light[..., :3], 0, 1) ** 2.2, light[..., 3:]])
        sizes.append([raw(level, colour) for level in halves(light)])
    levels = [b"".join(size[k].tobytes() for size in sizes) for k in range(len(sizes[0]))]
    packed = [subprocess.check_output(["zstd", "-q", "-T2", "-17", "-c"], input=level) for level in levels]
    h, w = layers[0].shape[:2]
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2 if colour else 1, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31 if colour else 15]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(levels)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q", 43 if colour else 37, 1, w, h, 0, len(layers) if len(layers) > 1 else 0, 1, len(levels), 2,
        after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, level in reversed(list(zip(packed, levels))):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), len(level)) + index
        pixels += blob
    return head + index + dfd + pixels


# The heights in the opacity go from 0 to this many metres.
HIGH = 0.036


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--png", type=Path, help="write PNG pictures here too")
    p.add_argument("--only-png", action="store_true", help="and no files for the game")
    p.add_argument("--only", metavar="NAME", help="wall_stone alone, or all the others with `streets`")
    a = p.parse_args()
    files = {}
    if a.only != "streets":
        rgb, _ = rubble()
        light = (np.clip(rgb, 0, 255) / 255) ** 2.2
        print("rubble mean", rgb.mean((0, 1)).round(), "linear", light.mean((0, 1)).round(4), "over 200", (rgb.max(-1) > 200).mean().round(5))
        files["wall_stone"] = [np.dstack([np.clip(rgb, 0, 255), np.full(rgb.shape[:2], 255, F)])], True
    if a.only != "wall_stone":
        files |= streets()
    save(files, a)


def streets():
    ground, bumps = [], []
    for made, noise in zip((cobbles, flags, soil), noises()):
        rgb, height = made()
        height = height - np.quantile(height, 0.002)
        print(made.__name__, "mean", rgb.mean((0, 1)).round(), "high", np.quantile(height, [0.5, 0.95, 0.999]).round(4))
        ground.append(np.dstack([np.clip(rgb, 0, 255), np.clip(height / HIGH, 0, 1) * 255]))
        bumps.append(np.dstack([relief(height, SPAN), noise * 255]))
    # Half the size is enough for these two: six and eight millimetres to a pixel.
    bumps, walls = [[list(islice(halves(np.asarray(layer, F)), 2))[1] for layer in layers] for layers in (bumps, [weather()])]
    return {"street_stone": (ground, True), "street_relief": (bumps, False), "wall_weather": (walls, False)}


def save(files, a):
    for name, (layers, colour) in files.items():
        if a.png:
            from PIL import Image
            a.png.mkdir(parents=True, exist_ok=True)
            for k, layer in enumerate(layers):
                Image.fromarray(np.uint8(np.clip(layer + 0.5, 0, 255))).save(a.png / f"{name}_{k}.png", compress_level=1)
        if not a.only_png:
            path = OUT / f"{name}.ktx2"
            path.write_bytes(ktx2(layers, colour))
            print(name, len(layers), "layers", path.stat().st_size)


if __name__ == "__main__":
    main()
