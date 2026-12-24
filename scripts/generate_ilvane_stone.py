# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "scipy"]
# ///
"""Make the stone of the Ilvane Chapel: old ashlar, the rubble its arches were shut with
and the wet flags of the lane. Every picture is seamless both ways, with a relief beside it."""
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
    nearest joint, and how far below the upper edge."""
    n, r = c.n, c.r
    edge = np.concatenate([[0], np.cumsum(c.pieces(span, courses))])
    at = (np.arange(n, dtype=f32) + 0.5) * span / n
    bend = c.noise(9, 40) * 0.6 + c.noise(23, 70) * 0.4
    X = (at[None, :] + wobble * (c.noise(60, 24) + 0.5 * c.noise(130))) % span
    Y = (at[:, None] + wobble * (bend + 0.4 * c.noise(120))) % span
    row = np.clip(np.searchsorted(edge, Y, side="right") - 1, 0, len(edge) - 2)
    near, sid, count, stones = np.full((n, n), 9., f32), np.zeros((n, n), int), 0, []
    for k in range(len(edge) - 1):
        high = edge[k + 1] - edge[k]
        cuts = np.concatenate([[0], np.cumsum(c.pieces(span, [high * v for v in longs]))])
        mask = row == k
        x = (X[mask] + r.uniform(0, span)) % span
        i = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, len(cuts) - 2)
        near[mask] = np.minimum(x - cuts[i], cuts[i + 1] - x)
        sid[mask] = count + i
        count += len(cuts) - 1
    up = Y - edge[row]
    level = np.minimum(up, edge[row + 1] - Y)
    # The corner of a stone is worn round.
    a, b = np.maximum(round_m - near, 0), np.maximum(round_m - level, 0)
    joint = np.where((a > 0) & (b > 0), round_m - np.hypot(a, b), np.minimum(near, level))
    return sid, count, joint.astype(f32), up.astype(f32)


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


def plain_faces(sid, count, joint, span):
    """Prints the middles of the largest stones, in metres: `BLOCKS` in `ilvane/stone.rs`."""
    n = sid.shape[0]
    boxes = ndimage.find_objects(sid + 1)
    found = []
    for k, box in enumerate(boxes):
        high, wide = [(s.stop - s.start) * span / n for s in box]
        if wide < 1.2 and high < 0.5:  # not cut by the edge of the picture
            found.append((min(high, 0.34) * min(wide, 0.7), (box[1].start + box[1].stop) / 2 * span / n, (box[0].start + box[0].stop) / 2 * span / n, wide, high))
    for _, x, y, wide, high in sorted(found, reverse=True)[:12]:
        print(f"stone vec2({x:.2f}, {y:.2f}) {wide:.2f} x {high:.2f}")


def ashlar(n=2048, span=5.4, seed=29064, largest=False):
    c = Cloth(n, seed)
    r, noise = c.r, c.noise
    sid, count, joint, up = masonry(c, span, [0.16, 0.20, 0.23, 0.26, 0.30], [1.0, 1.4, 1.8, 2.3], 0.006, 0.030, 0.006)
    rag = 0.004 * noise(220) + 0.003 * noise(520)
    j = joint + rag
    open_ = np.clip(1 - (j - 0.0025) / 0.005, 0, 1)
    worn = np.clip(1 - (j - 0.003) / 0.026, 0, 1)
    lost = np.clip(noise(19) * 0.8 + noise(47) * 0.7 - 0.25, 0, 1)  # the mortar is gone here
    chip = np.clip(noise(70) * 0.6 + noise(170) * 0.6 - 0.55, 0, 1) * 2.4 * np.clip(1 - joint / 0.07, 0, 1)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    pits = np.clip(noise(240) * 0.6 + noise(600) * 0.6 - 0.38, 0, 1) * 2.0 * of(0.1, 1.0)
    bed = (noise(20, 260) * 0.6 + noise(46, 512) * 0.4) * of(0, 1.6)
    crumble = np.clip(noise(30) + 0.7 * noise(80) - 0.75, 0, 1) * 1.6 * (of(0, 1) > 0.55)
    high = of(-0.006, 0.007) + 0.004 * noise(26) + 0.0022 * noise(120) + 0.0011 * noise(512)
    high -= 0.007 * worn**2 + 0.013 * open_ * (0.35 + 1.2 * lost) + 0.006 * pits + 0.012 * chip + 0.016 * crumble
    high += 0.0035 * noise(48) * noise(9) + 0.0016 * noise(260)
    high += 0.0012 * bed
    if largest:
        plain_faces(sid, count, joint, span)

    tone = np.array([[146, 131, 107], [136, 124, 104], [126, 117, 102], [156, 140, 113], [112, 104, 92]], f32)
    pick = tone[r.choice(5, count, p=[0.34, 0.28, 0.18, 0.12, 0.08])] * (1 + np.clip(r.normal(0, 0.06, count), -0.13, 0.13))[:, None]
    rgb = pick[sid].astype(f32)
    cloud = 0.5 * noise(5) + 0.3 * noise(13) + 0.25 * noise(37)
    grain = 0.45 * noise(128) + 0.35 * noise(400) + 0.35 * noise(1024)
    deep = np.clip(hollow(high, span, 0.02) / 0.008, -0.6, 1.4)
    shade = 1 + 0.13 * cloud + 0.10 * grain + 0.06 * bed - 0.24 * deep - 0.05 * worn - 0.20 * crumble + 0.10 * noise(60) * noise(14)
    shade += 0.20 * np.clip(1 - np.abs(up - 0.018) / 0.016, 0, 1) * (1 - open_) * (0.6 + 0.4 * noise(30))  # worn pale on the upper edge
    shade -= 0.12 * np.clip(noise(110, 5) * 0.6 + noise(46, 3) * 0.6 - 0.1, 0, 1)  # rain runs down it
    rgb *= shade[..., None]
    lime = np.array([134, 124, 104], f32) * (1 + 0.10 * grain)[..., None]
    rgb = rgb * (1 - open_[..., None]) + lime * (1.02 - 0.75 * np.clip(lost * 1.7, 0, 1) - 0.14 * grain)[..., None] * open_[..., None]
    # Smoke and rain have drawn black over the stone, and lichen grows in the wet.
    black = np.clip(noise(9, 4) * 0.6 + noise(31, 9) * 0.45 + 0.5 * noise(70) * noise(11) - 0.10 + 0.12 * grain, 0, 1)
    rgb = lerp(rgb, [56, 50, 42], np.clip(black, 0, 0.62))
    green = np.clip(noise(12) * 0.6 + noise(43) * 0.6 + 0.35 * grain - 0.55, 0, 1)
    rgb = lerp(rgb, [92, 92, 60], np.clip(green, 0, 0.5))
    # Lime of an old wash, and what has leached out of the joints.
    pale = np.clip(noise(8) * 0.7 + noise(23) * 0.6 + 0.6 * noise(110) + 0.4 * grain - 0.55, 0, 1)
    rgb = lerp(rgb, [172, 163, 143], np.clip(pale * 1.1, 0, 0.55))
    return rgb, relief(high, span)


def rubble(n=2048, span=4.8, seed=29071):
    c = Cloth(n, seed)
    r, noise = c.r, c.noise
    sid, count, joint, up = masonry(c, span, [0.13, 0.15, 0.17, 0.19], [0.9, 1.3, 1.7, 2.1], 0.011, 0.045, 0.012)
    j = joint + 0.006 * noise(150) + 0.004 * noise(400)
    mortar = np.clip(1 - (j - 0.008) / 0.009, 0, 1)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    pillow = np.sqrt(np.clip(j / 0.05, 0, 1))
    face = 0.006 * noise(40) + 0.0045 * noise(105) + 0.002 * noise(300) + 0.0012 * noise(700)
    high = pillow * (0.022 + of(-0.006, 0.010)) + face * (0.7 + of(0, 0.9))
    high = high * (1 - mortar) + mortar * (0.002 * noise(90) + 0.0016 * noise(420))
    tone = np.array([[146, 131, 106], [131, 120, 100], [118, 111, 98], [158, 142, 113], [101, 95, 85]], f32)
    pick = tone[r.choice(5, count, p=[0.30, 0.28, 0.22, 0.12, 0.08])] * (1 + np.clip(r.normal(0, 0.09, count), -0.2, 0.2))[:, None]
    rgb = pick[sid].astype(f32)
    cloud = 0.6 * noise(4) + 0.35 * noise(11)
    grain = 0.45 * noise(150) + 0.35 * noise(420) + 0.35 * noise(1024)
    deep = np.clip(hollow(high, span, 0.022) / 0.010, -0.7, 1.4)
    rgb *= (1 + 0.10 * cloud + 0.09 * grain - 0.30 * deep + 0.10 * np.clip(1 - np.abs(up - 0.03) / 0.02, 0, 1) * (1 - mortar))[..., None]
    lime = np.array([116, 106, 88], f32) * (0.80 + 0.16 * grain + 0.10 * noise(23))[..., None]
    rgb = rgb * (1 - mortar[..., None]) + lime * mortar[..., None]
    black = np.clip(noise(7, 3) * 0.6 + noise(26, 8) * 0.5 - 0.30 + 0.10 * grain, 0, 1)
    rgb = lerp(rgb, [56, 52, 45], np.clip(black, 0, 0.5))
    green = np.clip(noise(9) * 0.6 + noise(33) * 0.7 + 0.35 * grain - 0.55, 0, 1)
    rgb = lerp(rgb, [88, 90, 58], np.clip(green, 0, 0.5))
    return rgb, relief(high, span)


def flags(n=2048, span=5.6, seed=29083):
    """The flags with a cut-out for the ragged edge of the paving, and beside them how rough
    they are: water stands in the joints and in the low places."""
    c = Cloth(n, seed)
    r, noise = c.r, c.noise
    sid, count, joint, up = masonry(c, span, [0.25, 0.31, 0.37, 0.43], [0.8, 1.1, 1.5, 1.9], 0.022, 0.055, 0.012)
    j = joint + 0.008 * noise(110) + 0.005 * noise(300)
    gap = np.clip(1 - (j - 0.010) / 0.012, 0, 1)
    of = lambda lo, hi: r.uniform(lo, hi, count).astype(f32)[sid]
    y, x = np.mgrid[0:n, 0:n].astype(f32) * span / n
    lean = of(-0.02, 0.02) * np.sin(x * 2 * np.pi / span * 3) + of(-0.02, 0.02) * np.sin(y * 2 * np.pi / span * 3)
    high = 0.012 * np.sqrt(np.clip(j / 0.06, 0, 1)) + of(-0.007, 0.007) + 0.3 * lean
    high += 0.006 * noise(18) + 0.0035 * noise(60) + 0.0016 * noise(210) + 0.0008 * noise(700)
    high -= 0.016 * gap
    low = 0.55 * noise(4) + 0.45 * noise(7) + 0.2 * noise(17) - high * 38
    pool = np.clip((low - 0.02) / 0.16, 0, 1)
    pool = pool * pool * (3 - 2 * pool)
    tone = np.array([[78, 71, 60], [69, 65, 57], [88, 78, 64], [58, 55, 50]], f32)
    rgb = (tone[r.choice(4, count, p=[0.34, 0.32, 0.20, 0.14])] * (1 + np.clip(r.normal(0, 0.10, count), -0.2, 0.2))[:, None])[sid].astype(f32)
    grain = 0.45 * noise(150) + 0.35 * noise(420) + 0.35 * noise(1024)
    deep = np.clip(hollow(high, span, 0.03) / 0.010, -0.7, 1.4)
    rgb *= (1 + 0.10 * noise(6) + 0.09 * grain - 0.24 * deep)[..., None]
    mud = np.array([58, 49, 37], f32) * (1 + 0.22 * grain + 0.12 * noise(29))[..., None]
    silt = np.clip(gap + 0.55 * np.clip(noise(15) * 0.7 + noise(44) * 0.5 - 0.2, 0, 1), 0, 1)
    rgb = rgb * (1 - silt[..., None]) + mud * silt[..., None]
    moss = np.clip(noise(21) * 0.8 + noise(60) * 0.5 - 0.35, 0, 1) * np.clip(1 - j / 0.05, 0, 1)
    rgb = lerp(rgb, [66, 72, 38], np.clip(moss * 1.5, 0, 0.7))
    rgb *= (1 - 0.45 * pool)[..., None]
    flat = high * (1 - pool) + pool * high.mean()
    damp = np.clip(0.55 + 0.35 * noise(5) + 0.2 * noise(19), 0, 1)
    rough = (0.78 - 0.30 * damp + 0.10 * grain) * (1 - pool) + 0.05 * pool
    rough = np.where(gap > 0.5, np.minimum(rough + 0.1, 0.9) * (1 - pool) + 0.05 * pool, rough)
    # At the edge of the paving a stone is there or it is not.
    alpha = np.clip(0.5 + 0.5 * r.uniform(-1, 1, count).astype(f32)[sid] * 0.9 - 0.5 * gap, 0.02, 0.98)
    return rgb, relief(flat, span, 0.9), np.clip(rough, 0.04, 1), alpha


def growth(n=2048, seed=29099):
    """What grows and what falls: on the left a creeper two metres wide and four high, that
    hangs from the upper edge, on the right leaves on the ground, thickest at the upper
    edge, and under them two tufts of weeds. Four metres to the picture."""
    from PIL import Image, ImageDraw
    r, k = np.random.default_rng(seed), 2
    size, metre = n * k, n * k / 4
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    def leaf(x, y, long, turn, colour, lobes=False):
        c, s = np.cos(turn), np.sin(turn)
        t = np.linspace(0, 1, 7)
        wide = np.sin(t * np.pi) ** 0.8 * (0.30 + 0.12 * (lobes * np.abs(np.sin(t * np.pi * 2.5))))
        side = [(a - 0.5, w) for a, w in zip(t, wide)] + [(a - 0.5, -w) for a, w in zip(t[::-1], wide[::-1])]
        d.polygon([(x + (a * c - b * s) * long, y + (a * s + b * c) * long) for a, b in side], fill=(*colour, 255))
        vein = tuple(int(v * 0.72) for v in colour)
        d.line([(x - 0.45 * c * long, y - 0.45 * s * long), (x + 0.45 * c * long, y + 0.45 * s * long)], fill=(*vein, 255), width=max(1, int(long * 0.05)))

    def shade(tones, spread=0.16):
        return tuple(int(v) for v in np.clip(np.array(tones[r.integers(len(tones))]) * r.uniform(1 - spread, 1 + spread), 0, 255))

    green = [(62, 66, 34), (74, 72, 38), (52, 56, 32), (92, 78, 40), (88, 62, 34)]
    brown = [(92, 62, 36), (76, 52, 33), (106, 78, 46), (60, 45, 31), (122, 94, 56), (84, 72, 47)]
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
    for _ in range(2100):
        y = min(1.9, r.exponential(0.30) + 0.01)
        x, long, turn, colour = r.uniform(0, 2), r.uniform(0.045, 0.10) * metre, r.uniform(0, 6.3), shade(brown, 0.22)
        for off in (-2, 0, 2):
            if -0.1 < x + off < 2.1:
                box = (x + off + 2) * metre
                if box > 2.06 * metre or off == 0:
                    leaf(box, y * metre, long, turn, colour, r.random() < 0.4)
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
        rgb, normal, *more = make(largest=True) if make is ashlar else make()
        bumps = half(normal)
        bumps /= np.linalg.norm(bumps, axis=2, keepdims=True)
        pictures = [("", bytes_(rgb), False), ("_relief", bytes_((bumps * 0.5 + 0.5) * 255), True)]
        if more:
            rough, alpha = more
            pictures[0] = ("", np.dstack([bytes_(rgb), bytes_(alpha * 255)]), False)
            table = half(np.dstack([np.ones_like(rough), rough, np.zeros_like(rough)]))
            pictures.append(("_wet", bytes_(table * 255), True))
        print(name, "mean", rgb.reshape(-1, 3).mean(0).round(1))
        for end, data, linear in pictures:
            if a.png:
                from PIL import Image
                Image.fromarray(data).save(a.png / f"ilvane_{name}{end}.png")
            else:
                (a.out / f"ilvane_{name}{end}.ktx2").write_bytes(ktx2(data, linear))


if __name__ == "__main__":
    main()
