# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "scipy"]
# ///
"""Make the stone of the Ilvane Chapel: old ashlar, the rubble its arches were shut with
and the wet flags of the lane. Every picture is seamless both ways, with a relief beside it.
Without --png it also writes `src/city/ilvane/courses.rs`, which says where each flag lies."""
import argparse, subprocess
from pathlib import Path
from struct import pack
import numpy as np
from scipy import ndimage

f32 = np.float32


class Cloth:
    """Noise with whole periods across a square of n pixels."""

    def __init__(self, n, seed):
        self.n, self.r = n, np.random.default_rng(seed)

    def noise(self, w, h=None):
        n, h = self.n, h or w
        a = self.r.uniform(-1, 1, (h, w)).astype(f32)
        x, y = np.arange(n, dtype=f32) * w / n, np.arange(n, dtype=f32) * h / n
        ix, iy = x.astype(int), y.astype(int)
        s = lambda t: t * t * (3 - 2 * t)
        tx, ty = s(x - ix), s(y - iy)
        row = a[:, ix % w] * (1 - tx) + a[:, (ix + 1) % w] * tx
        return row[iy % h] * (1 - ty[:, None]) + row[(iy + 1) % h] * ty[:, None]

    def pieces(self, total, sizes, odds=None):
        """Lengths drawn from `sizes` that fill `total` exactly."""
        out = []
        while sum(out) < total - min(sizes) * 0.6:
            out.append(self.r.choice(sizes, p=odds) * self.r.uniform(0.92, 1.08))
        return np.array(out) * total / sum(out)


def masonry(c, span, courses, longs, wobble, round_m, joint_m):
    """Stones in courses: for each pixel the number of its stone, how far it is to the
    nearest joint, and how far below the upper edge. Then the courses themselves: from where
    to where, and where along it each stone begins."""
    n, r = c.n, c.r
    edge = np.concatenate([[0], np.cumsum(c.pieces(span, courses))])
    at = (np.arange(n, dtype=f32) + 0.5) * span / n
    bend = c.noise(9, 40) * 0.6 + c.noise(23, 70) * 0.4
    X = (at[None, :] + wobble * (c.noise(60, 24) + 0.5 * c.noise(130))) % span
    Y = (at[:, None] + wobble * (bend + 0.4 * c.noise(120))) % span
    row = np.clip(np.searchsorted(edge, Y, side="right") - 1, 0, len(edge) - 2)
    near, sid, count, laid = np.full((n, n), 9., f32), np.zeros((n, n), int), 0, []
    for k in range(len(edge) - 1):
        high = edge[k + 1] - edge[k]
        cuts = np.concatenate([[0], np.cumsum(c.pieces(span, [high * v for v in longs]))])
        mask = row == k
        shift = r.uniform(0, span)
        laid.append((edge[k], edge[k + 1], np.sort((cuts[:-1] - shift) % span)))
        x = (X[mask] + shift) % span
        i = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, len(cuts) - 2)
        near[mask] = np.minimum(x - cuts[i], cuts[i + 1] - x)
        sid[mask] = count + i
        count += len(cuts) - 1
    up = Y - edge[row]
    level = np.minimum(up, edge[row + 1] - Y)
    # The corner of a stone is worn round.
    a, b = np.maximum(round_m - near, 0), np.maximum(round_m - level, 0)
    joint = np.where((a > 0) & (b > 0), round_m - np.hypot(a, b), np.minimum(near, level))
    return sid, count, joint.astype(f32), up.astype(f32), edge, laid


def relief(high, span, strength=1.0):
    """A picture of normals from heights in metres. Green points up the wall."""
    n = high.shape[0]
    gx = (np.roll(high, -1, 1) - np.roll(high, 1, 1)) * n / (2 * span) * strength
    gy = (np.roll(high, -1, 0) - np.roll(high, 1, 0)) * n / (2 * span) * strength
    v = np.dstack([-gx, gy, np.ones_like(gx)])
    v /= np.linalg.norm(v, axis=2, keepdims=True)
    return v


def hollow(high, span, reach):
    """How much lower a place lies than what is round it, in metres."""
    return ndimage.gaussian_filter(high, reach * high.shape[0] / span, mode="wrap") - high


def lerp(a, b, t):
    return a + (np.asarray(b, f32) - a) * t[..., None]


def repaired(c, span, sid, count, joint, up, edge, n_big, round_m):
    """Here and there one large stone stands where two courses were. Returns their middles."""
    n, r = c.n, c.r
    at = (np.arange(n, dtype=f32) + 0.5) * span / n
    X, Y = np.meshgrid(at, at)
    wave = 0.004 * c.noise(40)
    found, tries = [], 0
    while len(found) < n_big and tries < 400:
        tries += 1
        k = r.integers(1, len(edge) - 3)
        high = edge[k + 2] - edge[k]
        wide = r.uniform(0.60, 0.74)
        if not 0.27 < high < 0.37:
            continue
        x0 = r.uniform(0.1, span - wide - 0.1)
        mid = (x0 + wide / 2, (edge[k] + edge[k + 2]) / 2)
        if any(abs(mid[0] - a) < 1.25 and abs(mid[1] - b) < 0.62 for a, b, *_ in found):
            continue
        dx = np.minimum(X - x0, x0 + wide - X) + wave
        dy = np.minimum(Y - edge[k], edge[k + 2] - Y) + wave
        a, b = np.maximum(round_m - dx, 0), np.maximum(round_m - dy, 0)
        own = np.where((a > 0) & (b > 0), round_m - np.hypot(a, b), np.minimum(dx, dy))
        within = own > 0
        joint[:] = np.where(within, own, np.minimum(joint, np.hypot(np.maximum(-dx, 0), np.maximum(-dy, 0))))
        up[:] = np.where(within, Y - edge[k], up)
        sid[within] = count
        count += 1
        found.append((*mid, wide, high))
    return count, found


def ashlar_stones(n=2048, span=5.4, seed=29064):
    """Where each stone of the ashlar lies. `generate_ilvane_verses.py` cuts its strokes in them."""
    c = Cloth(n, seed)
    sid, count, joint, up, edge, _ = masonry(c, span, [0.125, 0.15, 0.18, 0.215], [1.1, 1.6, 2.2, 2.9], 0.009, 0.028, 0.006)
    count, found = repaired(c, span, sid, count, joint, up, edge, 12, 0.03)
    return c, sid, count, joint, up, found


def ashlar(n=2048, span=5.4, largest=False):
    """Low courses of one warm stone, no two blocks of it quite alike, with great stains and
    soft runs of rain that go across the joints."""
    c, sid, count, joint, up, found = ashlar_stones(n, span)
    r, noise = c.r, c.noise
    j = joint + 0.004 * noise(220) + 0.003 * noise(520)
    open_ = np.clip(1 - (j - 0.0035) / 0.005, 0, 1)
    worn = np.clip(1 - (j - 0.003) / 0.022, 0, 1)
    lost = np.clip(noise(13) * 0.8 + noise(41) * 0.7 - 0.45, 0, 1)  # the mortar is gone here
    chip = np.clip(noise(70) * 0.6 + noise(170) * 0.6 - 0.50, 0, 1) * 2.4 * np.clip(1 - joint / 0.05, 0, 1)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    pits = np.clip(noise(240) * 0.6 + noise(600) * 0.6 - 0.36, 0, 1) * 2.0 * of(0.1, 1.0)
    bed = (noise(20, 260) * 0.6 + noise(46, 512) * 0.4) * of(0, 1.4)
    gone = (of(0, 1) > 0.95) * np.clip(joint / 0.03, 0, 1)  # one in twenty is eaten away
    crumble = np.clip(noise(26) + 0.7 * noise(80) - 0.62, 0, 1) * 1.5
    high = of(-0.005, 0.005) + 0.003 * noise(22) + 0.0014 * noise(110) + 0.0012 * noise(512)
    high -= 0.0045 * worn**2 + 0.007 * open_ * (0.4 + 1.5 * lost) + 0.005 * pits + 0.010 * chip + 0.007 * crumble + 0.013 * gone
    high += 0.0012 * bed + 0.0015 * noise(48) * noise(9)

    odd = r.choice([0, 0.10, -0.20], count, p=[0.90, 0.04, 0.06])
    light = (np.clip(r.normal(0, 0.078, count), -0.16, 0.16) + odd).astype(f32)[sid]
    hue = np.clip(r.normal(0.004, 0.028, count), -0.024, 0.06).astype(f32)[sid]
    rgb = np.array([126, 113, 95], f32) * (1 + light)[..., None] * np.stack([1 + hue, np.ones_like(hue), 1 - 1.7 * hue], 2)
    grain = 0.45 * noise(128) + 0.35 * noise(400) + 0.35 * noise(1024)
    deep = np.clip(hollow(high, span, 0.02) / 0.009, -0.6, 1.4)
    mottle = 0.5 * noise(17) + 0.4 * noise(37) + 0.4 * noise(75)
    shade = 1 + 0.10 * mottle + 0.11 * grain + 0.05 * bed - 0.20 * deep - 0.12 * crumble - 0.13 * gone
    shade += 0.11 * np.clip(1 - np.abs(up - 0.014) / 0.013, 0, 1) * (1 - open_) * (0.5 + 0.5 * noise(30))  # a worn edge
    rgb *= shade[..., None]
    lime = np.array([97, 86, 71], f32) * (1 + 0.14 * grain - 0.55 * np.clip(lost * 1.6, 0, 1))[..., None]
    rgb = rgb * (1 - open_[..., None]) + lime * open_[..., None]
    # Everything from here on knows nothing of the stones.
    warm = 0.6 * noise(4) + 0.4 * noise(9)
    rgb *= np.stack([1 + 0.045 * warm, np.ones_like(warm), 1 - 0.07 * warm], 2)
    pale = np.clip(0.75 * noise(5) + 0.55 * noise(12) + 0.35 * noise(33) + 0.3 * noise(110) + 0.25 * grain - 0.35, 0, 1)
    rgb = lerp(rgb, [148, 135, 112], np.clip(pale * 0.8, 0, 0.42))
    brown = np.clip(0.7 * noise(6) + 0.5 * noise(15) + 0.3 * noise(50) + 0.2 * grain - 0.25, 0, 1)
    rgb = lerp(rgb, [90, 75, 55], np.clip(brown * 0.9, 0, 0.5))
    # Rain has drawn soot down the wall in long soft runs, a hand or two wide.
    runs = np.clip(0.55 * noise(26, 3) + 0.45 * noise(58, 4) + 0.35 * noise(7, 3) + 0.10 * noise(120, 9) - 0.16, 0, 1)
    rgb = lerp(rgb, [58, 50, 39], np.clip(runs * 0.95, 0, 0.55))
    green = np.clip(noise(10) * 0.6 + noise(37) * 0.6 + 0.4 * grain + 0.5 * open_ - 0.62, 0, 1)
    rgb = lerp(rgb, [84, 86, 50], np.clip(green * 1.2, 0, 0.5))
    rgb *= (1 - 0.10 * np.clip(noise(110, 5) * 0.6 + noise(46, 3) * 0.6 - 0.1, 0, 1))[..., None]
    if largest:
        # How much paler or darker than the whole wall each of the large ones came out.
        tone = (np.clip(rgb, 0, 255) / 255) ** 2.2 @ np.array([0.2126, 0.7152, 0.0722], f32)
        for x, y, wide, tall in found:
            a, b, c_, d = ((np.array([y - tall / 2, y + tall / 2, x - wide / 2, x + wide / 2]) * n / span)).astype(int)
            print(f"stone ({x:.2f}, {y:.2f}, {tone[a:b, c_:d].mean() / tone.mean():.2f}) {wide:.2f} x {tall:.2f}")
    return rgb, relief(high, span, 0.75)


def rubble(n=2048, span=4.8, seed=29071):
    """Whatever lay about, laid by somebody in a hurry, with the mortar run out over it."""
    c = Cloth(n, seed)
    r, noise = c.r, c.noise
    sid, count, joint, up, *_ = masonry(c, span, [0.10, 0.12, 0.14, 0.165], [0.9, 1.3, 1.8, 2.3], 0.018, 0.034, 0.009)
    j = joint + 0.006 * noise(150) + 0.004 * noise(400)
    over = np.clip(noise(16) * 0.7 + noise(48) * 0.6 - 0.18, 0, 1)  # here it covers the stones
    mortar = np.clip(1 - (j - 0.004 - 0.026 * over) / 0.008, 0, 1)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    pillow = np.sqrt(np.clip(j / 0.045, 0, 1))
    face = 0.006 * noise(40) + 0.0045 * noise(105) + 0.002 * noise(300) + 0.0012 * noise(700)
    high = pillow * (0.011 + of(-0.004, 0.007)) + face * (0.7 + of(0, 0.9))
    high = high * (1 - mortar) + mortar * (0.004 + 0.002 * noise(90) + 0.0016 * noise(420))
    odd = r.choice([0, 0.12, -0.2], count, p=[0.90, 0.05, 0.05])
    light = (np.clip(r.normal(0, 0.085, count), -0.17, 0.17) + odd).astype(f32)[sid]
    warm = np.clip(r.normal(0.004, 0.028, count), -0.024, 0.06).astype(f32)[sid]
    rgb = np.array([123, 112, 94], f32) * (1 + light)[..., None] * np.stack([1 + warm, np.ones_like(warm), 1 - 1.6 * warm], 2)
    grain = 0.45 * noise(150) + 0.35 * noise(420) + 0.35 * noise(1024)
    deep = np.clip(hollow(high, span, 0.022) / 0.010, -0.7, 1.4)
    rgb *= (1 + 0.10 * noise(11) + 0.08 * noise(31) + 0.10 * grain - 0.17 * deep)[..., None]
    lime = np.array([107, 96, 79], f32) * (0.92 + 0.16 * grain + 0.12 * noise(23) - 0.12 * (1 - over))[..., None]
    rgb = rgb * (1 - mortar[..., None]) + lime * mortar[..., None]
    pale = np.clip(0.8 * noise(4) + 0.5 * noise(13) + 0.3 * noise(60) - 0.4, 0, 1)
    rgb = lerp(rgb, [140, 129, 107], np.clip(pale * 0.7, 0, 0.38))
    runs = np.clip(0.55 * noise(23, 3) + 0.45 * noise(52, 4) + 0.35 * noise(6, 3) - 0.16, 0, 1)
    rgb = lerp(rgb, [56, 49, 39], np.clip(runs * 0.95, 0, 0.52))
    green = np.clip(noise(9) * 0.6 + noise(33) * 0.7 + 0.4 * grain + 0.3 * mortar - 0.6, 0, 1)
    rgb = lerp(rgb, [82, 85, 50], np.clip(green * 1.2, 0, 0.55))
    return rgb, relief(high, span, 0.7)


def flags(n=2048, span=5.6, seed=29083, largest=False):
    """The flags, how rough they are, and where each of them lies, for the paving ends with
    whole stones. All of it is wet, and in the low places water stands over several."""
    c = Cloth(n, seed)
    r, noise = c.r, c.noise
    sid, count, joint, up, _, laid = masonry(c, span, [0.19, 0.23, 0.27, 0.31], [1.0, 1.35, 1.7, 2.0], 0.011, 0.055, 0.010)
    if largest:
        boxes = [(y.stop - y.start, x.stop - x.start, y.start, x.start) for y, x in ndimage.find_objects(sid + 1)]
        whole = [(h * w, h, w, y, x) for h, w, y, x in boxes if h < 0.4 * n / span and w < 0.7 * n / span]
        _, h, w, y, x = np.array(max(whole)) * span / n
        print(f"flag vec2({x + w / 2:.2f}, {y + h / 2:.2f}) {w:.2f} x {h:.2f}")
    j = joint + 0.006 * noise(110) + 0.004 * noise(300)
    gap = np.clip(1 - (j - 0.005) / 0.010, 0, 1)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    high = 0.007 * np.sqrt(np.clip(j / 0.06, 0, 1)) + of(-0.005, 0.005)
    high += 0.006 * noise(18) + 0.0035 * noise(60) + 0.0016 * noise(210) + 0.0008 * noise(700)
    high -= 0.006 * gap
    low = 0.62 * noise(3) + 0.55 * noise(5) + 0.22 * noise(13) + 0.07 * noise(40) - high * 9
    pool = np.clip((low - 0.33) / 0.10, 0, 1)
    pool = pool * pool * (3 - 2 * pool)
    light = (np.clip(r.normal(0, 0.045, count), -0.09, 0.09)).astype(f32)[sid]
    rgb = np.array([60, 54, 45], f32) * (1 + light)[..., None]
    grain = 0.45 * noise(150) + 0.35 * noise(420) + 0.35 * noise(1024)
    deep = np.clip(hollow(high, span, 0.03) / 0.010, -0.7, 1.4)
    rgb *= (1 + 0.13 * noise(5) + 0.10 * noise(14) + 0.10 * grain - 0.20 * deep)[..., None]
    mud = np.array([46, 38, 29], f32) * (1 + 0.22 * grain + 0.12 * noise(29))[..., None]
    silt = np.clip(gap + 0.6 * np.clip(noise(12) * 0.7 + noise(37) * 0.5 - 0.15, 0, 1), 0, 1)
    rgb = rgb * (1 - silt[..., None]) + mud * silt[..., None]
    moss = np.clip(noise(21) * 0.8 + noise(60) * 0.5 - 0.30, 0, 1) * np.clip(1 - j / 0.04, 0, 1)
    rgb = lerp(rgb, [62, 68, 34], np.clip(moss * 1.6, 0, 0.75))
    rgb *= (1 - 0.40 * pool)[..., None]
    flat = high * (1 - pool) + pool * high.mean()
    damp = np.clip(0.6 + 0.4 * noise(5) + 0.2 * noise(19), 0, 1)
    rough = (0.62 - 0.24 * damp + 0.09 * grain + 0.10 * silt) * (1 - pool) + 0.04 * pool
    return rgb, relief(flat, span, 0.9), np.clip(rough, 0.04, 1), laid


def growth(n=2048, seed=29099):
    """What grows and what falls: on the left a creeper two metres wide and four high, that
    hangs from the upper edge, on the right leaves on the ground, thickest at the upper
    edge, and under them two tufts of weeds. Four metres to the picture."""
    from PIL import Image, ImageDraw
    r, k = np.random.default_rng(seed), 2
    size, metre = n * k, n * k / 4
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    def leaf(x, y, long, turn, colour, lobes=False, slim=1.0):
        c, s = np.cos(turn), np.sin(turn)
        t = np.linspace(0, 1, 11)
        wide = np.sin(t * np.pi) ** 0.8 * (0.30 + 0.16 * (lobes * np.sin(t * np.pi * 5) ** 2)) * slim
        wide = wide * r.uniform(0.72, 1.12, 11)  # torn and curled
        side = [(a - 0.5, w) for a, w in zip(t, wide)] + [(a - 0.5, -w) for a, w in zip(t[::-1], wide[::-1])]
        d.polygon([(x + (a * c - b * s) * long, y + (a * s + b * c) * long) for a, b in side], fill=(*colour, 255))
        vein = tuple(int(v * 0.72) for v in colour)
        d.line([(x - 0.45 * c * long, y - 0.45 * s * long), (x + 0.45 * c * long, y + 0.45 * s * long)], fill=(*vein, 255), width=max(1, int(long * 0.05)))

    def shade(tones, spread=0.16):
        return tuple(int(v) for v in np.clip(np.array(tones[r.integers(len(tones))]) * r.uniform(1 - spread, 1 + spread), 0, 255))

    green = [(62, 66, 34), (74, 72, 38), (52, 56, 32), (92, 78, 40), (88, 62, 34)]
    brown = [(74, 50, 31), (62, 45, 30), (88, 62, 38), (50, 38, 27), (96, 72, 45), (70, 60, 41), (80, 48, 28)]
    # The creeper: stems that wander down and fork, with leaves on both sides.
    stems = [(r.uniform(0.25, 1.75), 0.0, r.uniform(1.8, 3.9), 0.016) for _ in range(9)]
    while stems:
        x, y, end, thick = stems.pop()
        way = r.uniform(-0.25, 0.25)
        while y < end:
            way = np.clip(way + r.normal(0, 0.16), -0.9, 0.9)
            nx, ny = np.clip(x + 0.045 * way, 0.06, 1.94), y + 0.045
            d.line([(x * metre, y * metre), (nx * metre, ny * metre)], fill=(66, 54, 40, 255), width=max(2, int(thick * metre)))
            x, y, thick = nx, ny, max(0.004, thick * 0.985)
            full = np.clip(1.15 - y / end, 0.1, 1)
            for _ in range(r.poisson(2.1 * full)):
                leaf((x + r.normal(0, 0.055)) * metre, (y + r.normal(0, 0.03)) * metre, r.uniform(0.045, 0.085) * metre, r.uniform(0, 6.3), shade(green), True)
            if r.random() < 0.035 and end - y > 0.5:
                stems.append((x, y, min(3.95, y + r.uniform(0.4, 1.2)), thick * 0.7))
    # Litter. It repeats sideways.
    drift = 0.16 + 0.20 * np.abs(np.interp(np.linspace(0, 2, 200), np.linspace(0, 2, 9), [*(q := r.uniform(0, 1, 8)), q[0]]))
    for _ in range(2500):
        y = min(1.9, r.exponential(drift[r.integers(200)]) + 0.01)
        x, long, turn, colour = r.uniform(0, 2), r.uniform(0.035, 0.085) * metre, r.uniform(0, 6.3), shade(brown, 0.24)
        for off in (-2, 0, 2):
            if -0.1 < x + off < 2.1:
                box = (x + off + 2) * metre
                if box > 2.06 * metre or off == 0:
                    leaf(box, y * metre, long, turn, colour, long % 3 < 1, 0.55 + long % 1)
    d.rectangle([2 * metre, 1.96 * metre, size, 2.0 * metre], fill=(0, 0, 0, 0))
    # Two tufts: dry grass, and something with leaves.
    for _ in range(150):
        x, high, lean = 2.5 + r.normal(0, 0.10), r.uniform(0.35, 0.97), r.normal(0, 0.24)
        line = [((x + lean * t * t) * metre, (4 - high * t) * metre) for t in np.linspace(0, 1, 9)]
        d.line(line, fill=(*shade([(132, 118, 74), (108, 100, 60), (92, 92, 52), (146, 130, 88)]), 255), width=r.integers(4, 9))
    for _ in range(13):
        x, high, lean = 3.5 + r.normal(0, 0.07), r.uniform(0.35, 0.95), r.normal(0, 0.30)
        line = [((x + lean * t * t) * metre, (4 - high * t) * metre) for t in np.linspace(0, 1, 9)]
        d.line(line, fill=(70, 62, 42, 255), width=7)
        for px, py in line[2:]:
            for side in (-1, 1):
                if r.random() < 0.35:
                    continue
                leaf(px + side * 0.035 * metre, py + r.normal(0, 14), r.uniform(0.045, 0.10) * metre, side * 0.5 + (np.pi if side < 0 else 0), shade(green), True)
    data = np.asarray(img).astype(f32)
    a = data[..., 3:] / 255
    small = lambda v: v.reshape(n, k, n, k, -1).mean(axis=(1, 3))
    cover = small(a)
    rgb = small(data[..., :3] * a) / np.maximum(cover, 1e-3)
    # The holes get the colour of the nearest leaf, or the edges would be black from afar.
    near = ndimage.distance_transform_edt(cover[..., 0] < 0.2, return_distances=False, return_indices=True)
    rgb = rgb[near[0], near[1]]
    return np.dstack([bytes_(rgb), bytes_(cover * 255)])


def courses(laid):
    """The table of the flags, as the paving reads it."""
    rows = "".join(
        f"    ([{a:.3f}, {b:.3f}], &[{', '.join(f'{x:.3f}' for x in starts)}]),\n" for a, b, starts in laid
    )
    return f"""//! The courses of the flags in `ilvane_flags.ktx2`. `scripts/generate_ilvane_stone.py` wrote
//! this together with the picture.

use crate::city::cathedral::carve::Span;

/// From where to where each course lies in the picture, and where along it each of its
/// stones begins, in metres. The last one goes on into the next picture.
pub(super) const COURSES: [(Span, &[f32]); {len(laid)}] = [
{rows}];
"""


def ktx2(data, linear=False):
    """RGBA8 with the whole mip chain. Colours are averaged in linear light, and a relief
    or a table of numbers as it is."""
    data = data if data.shape[2] == 4 else np.dstack([data, np.full(data.shape[:2], 255, np.uint8)])
    light = data.astype(f32) / 255
    if not linear:
        light[..., :3] **= 2.2
    levels = []
    while True:
        out = light.copy()
        if not linear:
            out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        levels.append((subprocess.check_output(["zstd", "-q", "-T2", "-19", "-c"], input=raw), len(raw)))
        n = light.shape[0]
        if n == 1:
            break
        light = light.reshape(n // 2, 2, n // 2, 2, 4).mean(axis=(1, 3))
    size = data.shape[0]
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 1 if linear else 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 15 if linear else 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(levels)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 37 if linear else 43, 1, size, size, 0, 0, 1, len(levels), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(levels):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


def bytes_(v):
    return np.uint8(np.clip(v + 0.5, 0, 255))


def half(v):
    n = v.shape[0] // 2
    return v.reshape(n, 2, n, 2, -1).mean(axis=(1, 3))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path)
    p.add_argument("--png", type=Path, help="write plain pictures there instead")
    p.add_argument("--only", choices=["ashlar", "rubble", "flags", "growth"])
    a = p.parse_args()
    if a.only in (None, "growth"):
        data = growth()
        if a.png:
            from PIL import Image
            Image.fromarray(data).save(a.png / "ilvane_growth.png")
        else:
            (a.out / "ilvane_growth.ktx2").write_bytes(ktx2(data))
    for name, make in (("ashlar", ashlar), ("rubble", rubble), ("flags", flags)):
        if a.only and name != a.only:
            continue
        rgb, normal, *more = make(largest=True) if make in (ashlar, flags) else make()
        bumps = half(normal)
        bumps /= np.linalg.norm(bumps, axis=2, keepdims=True)
        pictures = [("", bytes_(rgb), False), ("_relief", bytes_((bumps * 0.5 + 0.5) * 255), True)]
        if more:
            rough, laid = more
            if not a.png:
                table = Path(__file__).parent.parent / "src/city/ilvane/courses.rs"
                table.write_text(courses(laid))
                subprocess.run(["rustfmt", "--edition", "2024", table], check=True)
            wet = half(np.dstack([np.ones_like(rough), rough, np.zeros_like(rough)]))
            pictures.append(("_wet", bytes_(wet * 255), True))
        print(name, "mean", rgb.reshape(-1, 3).mean(0).round(1))
        for end, data, linear in pictures:
            if a.png:
                from PIL import Image
                Image.fromarray(data).save(a.png / f"ilvane_{name}{end}.png")
            else:
                (a.out / f"ilvane_{name}{end}.ktx2").write_bytes(ktx2(data, linear))


if __name__ == "__main__":
    main()
