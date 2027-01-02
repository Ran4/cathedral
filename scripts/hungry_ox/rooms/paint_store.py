"""Paint what lies in the store of the Hungry Ox: one picture with a band for each thing.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_store.py [--png DIRECTORY]

writes assets/textures/ox_store.ktx2, 1024 wide and 2048 high. Every band goes right across and repeats there, and only there: `BANDS` says
where each lies, from its upper edge to its lower, in points. `the_store.py` lays them on.
"""
import argparse
import sys
from pathlib import Path
from struct import pack

import numpy as np

sys.dont_write_bytecode = True
# From the top of the picture. Beside each other lie those that are about as light, for from afar they run together.
BANDS = dict(
    rope=(0, 48), withy=(48, 112), net=(112, 176), iron=(176, 240), hide=(240, 304), wicker=(304, 432), malt=(432, 496), sand=(496, 576),
    onion=(576, 624), root=(624, 680), herring=(680, 736), fish=(736, 896), cells=(896, 1024),
    stone=(1024, 1472), mortar=(1472, 1568), deal=(1568, 1760), glaze=(1760, 1920), more=(1920, 2048))
# Each an eighth of the width.
CELLS = ("log", "post", "meat", "cheese", "slate", "cabbage", "rind", "bacon")
MORE = ("ham", "mould", "cloth", "horn", "bread", "leaf", "young", "patch")
N, HIGH = 1024, 2048

if __name__ == "__main__":
    import paint

    paint.N = N
    paint.Y, paint.X = np.mgrid[0:N, 0:N] / N
    from paint import field, layers, lit, mix  # noqa: E402


def smooth(lo, hi, x):
    """From nothing at `lo` to one at `hi`, gently at both ends."""
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def part(f, name):
    a, b = BANDS[name]
    return f[np.arange(a, b) % N]


def grid(name):
    """How far along and how far down each point of a band lies, 0 to 1."""
    a, b = BANDS[name]
    v, u = np.mgrid[0:b - a, 0:N]
    return (u + 0.5) / N, (v + 0.5) / (b - a)


def torn(seed, size, lo, hi, stretch=(1, 1)):
    """Patches with ragged edges, 0 to 1: of noise in five sizes, what lies over `lo`, and all of what lies over `hi`. Half of it lies
    over 0.5."""
    f = sum(field(seed + 11 * k, size * 2.3**k, 0.5, stretch) * 0.55**k for k in range(5)) / sum(0.55**k for k in range(5))
    f = (f - f.mean()) / f.std() * 0.25 + 0.5
    t = np.clip((f - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def round_(t):
    return np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))


def rope():
    """Three strands, laid up to the right. The band goes once round the rope."""
    u, v = grid("rope")
    phase = 60 * u + 3 * v
    strand = round_(phase)
    fibre = 0.5 + 0.5 * np.sin(2 * np.pi * (240 * u - 9 * v) + 5 * part(field(301, 60), "rope"))
    c = mix((0.33, 0.25, 0.155), (0.74, 0.62, 0.43), strand * (0.62 + 0.38 * fibre))
    c = mix(c, (0.30, 0.24, 0.17), np.clip(part(layers(302, (5, 40)), "rope") * 2 - 1.05, 0, 0.6))
    return c * (0.35 + 0.65 * np.clip(strand * 1.9, 0, 1))[..., None]


def withy():
    """Three hoops of split hazel side by side, smooth with the bark out, each with its ends lapped once and bound with osier."""
    u, v = grid("withy")
    y = v * 3 + 0.03 * np.sin(2 * np.pi * 2 * u) + 0.02 * np.sin(2 * np.pi * 5 * u + 1)
    each, rod, s = np.clip(np.floor(y), 0, 2).astype(int), round_(y), y % 1
    f = lambda seed, size, *more: part(field(seed, size, *more), "withy")
    r = np.random.default_rng(305)
    tone = np.array([(1.0, 0.97, 0.94), (0.84, 0.82, 0.80), (1.10, 1.06, 0.98)])[each]
    c = mix((0.40, 0.285, 0.175), (0.50, 0.37, 0.235), f(306, 5, 1.0, (1, 0.5))) * tone
    c = c * (0.93 + 0.14 * f(307, 60, 1.0, (1, 0.10)))[..., None]
    for k in range(3):
        for _ in range(4):
            # Where a twig was cut from it, and here and there the bark has split off in a long strip.
            a, e = r.uniform(), r.uniform(0.3, 0.7)
            far = np.hypot(((u - a + 0.5) % 1 - 0.5) * 150, (s - e) * 5.0)
            c = np.where((each == k)[..., None], mix(c, (0.22, 0.145, 0.085), np.clip(1.5 - far, 0, 0.8)), c)
        for _ in range(2):
            a, e, long = r.uniform(), r.uniform(0.35, 0.65), r.uniform(0.04, 0.12)
            x = np.abs((u - a + 0.5) % 1 - 0.5) / long
            c = np.where((each == k)[..., None], mix(c, (0.62, 0.495, 0.33), np.clip((0.20 * np.sqrt(np.clip(1 - x * x, 0, 1)) - np.abs(s - e)) * 14, 0, 0.75)), c)
    c = c * (0.16 + 0.84 * np.clip(rod * 1.15, 0, 1) ** 0.8)[..., None]
    for k in range(3):
        at = (0.17, 0.60, 0.36)[k]
        x = (u - at + 0.5) % 1 - 0.5
        # The lap: one end lies out over the other, cut slantwise, and two turns of osier at each end of it.
        lap = (each == k) & (np.abs(x) < 0.060)
        c = np.where((lap & (np.abs(s - 0.5 - 0.0 * x) < 0.035))[..., None], c * 0.35, c)
        for e in (-0.042, 0.042):
            on = (each == k) & (np.abs(x - e) < 0.011)
            turn = round_((x - e) / 0.0073 + 0.35 * s)
            c = np.where(on[..., None], np.array((0.55, 0.42, 0.27)) * (0.35 + 0.65 * turn)[..., None] * np.clip(0.3 + rod * 1.4, 0, 1)[..., None], c)
    return c


def net():
    """A net that lies in a heap: tarred twine this way and that, and the dark between."""
    u, v = grid("net")
    c = np.broadcast_to(np.array((0.085, 0.065, 0.048)), (*u.shape, 3)).copy()
    for k in range(7):
        a, b = part(field(310 + k, 9), "net") - 0.5, part(field(320 + k, 9), "net") - 0.5
        lean = (1, -1)[k % 2]
        d = np.abs(((30 + 3 * k) * u + lean * (1.6 + 0.3 * k) * v * 2 + 3.2 * a) % 1 - 0.5)
        tone = np.array((0.36, 0.275, 0.19)) * (0.45 + 0.09 * k) * (0.8 + 0.4 * b)[..., None]
        twist = 0.8 + 0.2 * np.sin(2 * np.pi * (u * 300 + v * 20))
        c = mix(c * (1 - 0.35 * np.clip((0.2 - d) / 0.1, 0, 1))[..., None], tone * twist[..., None], np.clip((0.10 - d) / 0.04, 0, 1))
    return c


def iron():
    """Hoops and hooks: scale, and the rust of a place by the water."""
    g = part(layers(330, (20, 70, 200)), "iron")
    c = mix((0.15, 0.14, 0.14), (0.33, 0.30, 0.28), g) * part(lit(layers(335, (60, 160)), 0.6), "iron")[..., None]
    return mix(c, (0.35, 0.235, 0.165), part(torn(340, 20, 0.45, 0.95), "iron") * 0.6)


def hide():
    """Oiled leather and tarred canvas, with the creases that wear has left paler."""
    crease = np.abs(part(field(350, 22), "hide") - 0.5) * 2
    fine = np.abs(part(field(351, 60), "hide") - 0.5) * 2
    c = mix((0.24, 0.165, 0.11), (0.44, 0.31, 0.20), part(layers(352, (8, 40, 120)), "hide"))
    return mix(c, (0.50, 0.385, 0.27), np.clip(0.75 - crease * 8, 0, 0.38)) * (0.82 + 0.18 * np.clip(fine * 3, 0, 1))[..., None]


def wicker():
    """Willow woven round 32 stakes, once round a basket."""
    u, v = grid("wicker")
    rows, stakes = 17, 32
    y = v * rows + 0.35 * (part(field(360, 24), "wicker") - 0.5)
    x = u * stakes + 0.12 * (part(field(361, 30), "wicker") - 0.5)
    row = np.floor(y).astype(int)
    over = np.cos(np.pi * (x + row))  # Before a stake, or behind it.
    rod = round_(y)
    r = np.random.default_rng(362)
    tone = r.uniform(0.70, 1.12, (rows + 2, stakes // 2))[np.clip(row, 0, rows + 1), (np.floor((x + row) / 2).astype(int)) % (stakes // 2)]
    bark = np.clip(0.5 + 0.5 * np.sin(2 * np.pi * (v * rows * 3 + 1.5 * part(field(363, 50), "wicker"))), 0, 1)
    shade = (0.30 + 0.70 * rod) * (0.50 + 0.50 * np.clip(over * 0.9 + 0.55, 0, 1)) * tone
    c = mix((0.46, 0.31, 0.17), (0.72, 0.54, 0.33), bark * 0.6 + 0.4 * part(field(364, 40), "wicker")) * shade[..., None]
    post = np.abs(x % 1 - 0.0) < 0.10
    post |= np.abs(x % 1 - 1.0) < 0.10
    show = post & (over < 0.15) & (rod < 0.75)
    return np.where(show[..., None], np.array((0.40, 0.27, 0.15)) * (0.6 + 0.4 * rod)[..., None], c)


def speckle(name, seed, count, tones, size, back, long=1.0, dark=0.5):
    """Small grains that lie on each other, the last ones lightest."""
    a, b = BANDS[name]
    high, r = b - a, np.random.default_rng(seed)
    out = np.broadcast_to(np.asarray(back, float), (high, N, 3)).copy()
    for k in range(count):
        x, y, t, s = r.uniform(0, N), r.uniform(-2, high + 2), r.uniform(0, np.pi), r.uniform(*size)
        m = int(np.ceil(s * long)) + 1
        j, i = np.mgrid[-m:m + 1, -m:m + 1]
        p, q = (i * np.cos(t) + j * np.sin(t)) / (s * long), (-i * np.sin(t) + j * np.cos(t)) / s
        d = np.hypot(p, q)
        on = d < 1
        py, px = (j + int(y))[on], (i + int(x))[on] % N
        ok = (py >= 0) & (py < high)
        tone = np.asarray(tones[int(r.integers(len(tones)))]) * r.uniform(0.75, 1.2) * (0.45 + 0.6 * k / count)
        light = (1 - dark * d[on] ** 2 + 0.25 * -(q[on]) * np.sign(np.cos(t) + 1e-6) - 0.14 * np.abs(q[on] < 0.1) * (np.abs(q[on]) < 0.16) * (long > 1.5))
        out[py[ok], px[ok]] = tone * light[ok, None]
    return np.clip(out, 0, 1)


def malt():
    """Barley as it came off the kiln, each corn with its crease."""
    return speckle("malt", 370, 5200, ((0.66, 0.47, 0.23), (0.74, 0.55, 0.29), (0.56, 0.37, 0.17), (0.80, 0.63, 0.37)), (2.4, 3.4), (0.16, 0.10, 0.05), 2.1)


def sand():
    g = speckle("sand", 380, 9000, ((0.66, 0.58, 0.44), (0.72, 0.64, 0.50), (0.60, 0.52, 0.40), (0.56, 0.50, 0.42), (0.78, 0.73, 0.62)), (0.8, 1.7), (0.52, 0.44, 0.33), 1.2, 0.3)
    g = mix(g, (0.60, 0.52, 0.41), 0.55)
    return mix(g, (0.42, 0.35, 0.265), np.clip(part(layers(381, (7, 30)), "sand") * 1.3 - 0.45, 0, 0.35))


def onion():
    """Dry skin with its veins, which run from the root at the foot to the neck at the top. It takes its colour from the brush."""
    u, v = grid("onion")
    bend = part(field(390, 20), "onion")
    vein = np.abs(np.sin(np.pi * (150 * u + 1.2 * bend)))
    broad = part(field(391, 60, 1.0, (1, 6)), "onion")
    c = mix((0.70, 0.60, 0.49), (0.95, 0.885, 0.78), 0.45 * broad + 0.55 * np.clip(vein * 1.6, 0, 1))
    c = mix(c, (1.0, 0.98, 0.93), part(torn(392, 20, 0.7, 1.0), "onion") * 0.35)
    c = mix(c, (0.50, 0.37, 0.25), part(torn(393, 26, 0.72, 0.80, (1, 0.5)), "onion") * 0.55)  # A skin that has come loose.
    return c * (0.55 + 0.45 * np.clip(np.minimum(v * 4.5, (1 - v) * 7), 0, 1))[..., None]


def root():
    """Scars that go half round, and earth in them. It takes its colour from the brush."""
    u, v = grid("root")
    w = u * 210 + 1.6 * part(field(400, 40), "root")
    line = np.clip(1 - np.abs(w % 1 - 0.5) * 9, 0, 1) * (part(field(401, 60, 1.0, (1, 0.5)), "root") > 0.52)
    c = mix((0.72, 0.66, 0.56), (0.97, 0.94, 0.87), part(layers(402, (20, 80, 220)), "root"))
    c = mix(c, (0.46, 0.37, 0.26), line * 0.30)
    return mix(c, (0.36, 0.28, 0.19), part(torn(403, 14, 0.5, 1.0), "root") * 0.7)


def herring():
    """Nine of them nose to tail, from the dark back at the top to the belly at the foot. The head is at the left of each."""
    u, v = grid("herring")
    x = (u * 9) % 1
    c = mix((0.17, 0.215, 0.235), (0.50, 0.53, 0.52), smooth(0.10, 0.50, v + 0.04 * np.sin(u * 131)))
    c = mix(c, (0.80, 0.78, 0.70), smooth(0.40, 0.95, v))
    row = np.floor(v * 11)
    scale = round_(u * 190 + 0.5 * (row % 2)) * round_(v * 11)
    c = c * np.where(x > 0.20, 0.80 + 0.24 * scale, 1.0)[..., None]
    c = mix(c, (0.95, 0.95, 0.92), part(torn(411, 60, 0.6, 1.0), "herring") * 0.35 * (v > 0.25))
    c = mix(c, (0.62, 0.52, 0.40), part(torn(410, 14, 0.55, 1.0), "herring") * 0.35)
    # The brine has turned it: brown at the back, rust at the gills and along the belly where it was gutted.
    c = mix(c, (0.42, 0.33, 0.21), 0.42 * smooth(0.3, 0.8, part(torn(412, 9, 0.5, 1.0), "herring")))
    gill = np.abs(x - 0.170 - 0.035 * np.sin(np.pi * v)) * 60
    c = mix(c, (0.26, 0.15, 0.11), np.clip(1.1 - gill, 0, 0.55) * smooth(0.25, 0.45, v) * smooth(0.95, 0.7, v))
    c = mix(c, (0.33, 0.27, 0.22), 0.5 * smooth(0.17, 0.02, x))
    for at in (0.30, 0.34):
        d = np.hypot((x - 0.075) * 113, (v - at) * 56) if at == 0.30 else 9
        c = mix(c, (0.82, 0.78, 0.66), np.clip(4.6 - d, 0, 1) * np.ones_like(u))
        c = mix(c, (0.03, 0.03, 0.03), np.clip(2.6 - d, 0, 1) * np.ones_like(u))
    return np.clip(c, 0, 1)


def fish():
    """A cod that was split and dried stiff. On the left half its flesh, with the line of the back in the middle, and on the right its
    skin. The head was to the left of each."""
    u, v = grid("fish")
    x, s = (u * 2) % 1, (v - 0.5) * 2
    y = np.abs(s)
    f = lambda seed, size, *more: part(field(seed, size, *more), "fish")
    flesh = mix((0.66, 0.565, 0.40), (0.86, 0.78, 0.60), 0.5 * part(layers(420, (9, 30, 110)), "fish") + 0.5 * f(425, 70, 1.0, (0.35, 1)))
    # The flakes, which lie like arrowheads, are only seen in a side light.
    flake = (x * 15 - 2.4 * y + 0.9 * f(421, 9)) % 1
    flesh = flesh * (1 - 0.13 * np.clip(1 - np.minimum(flake, 1 - flake) * 11, 0, 1) * part(torn(426, 9, 0.25, 0.8), "fish"))[..., None]
    back = np.clip(1 - np.abs(s - 0.03 * np.sin(x * 11)) * 15, 0, 1)
    flesh = mix(flesh, (0.43, 0.27, 0.155), back * (0.62 + 0.25 * np.sin(2 * np.pi * x * 34)) * np.clip((1.0 - x) * 9, 0, 1))
    flesh = mix(flesh, (0.58, 0.435, 0.27), np.clip(y * 2.2 - 1.45 + 0.7 * (f(427, 14) - 0.5), 0, 0.75))  # The thin belly.
    flesh = mix(flesh, (0.45, 0.30, 0.17), part(torn(428, 8, 0.62, 1.05), "fish") * 0.5)
    flesh = mix(flesh, (0.92, 0.90, 0.83), part(torn(422, 24, 0.66, 1.0), "fish") * 0.4)
    # Dried whole: leather drawn over the bones, in long folds, yellow at the belly and grey-brown over the back, with a bloom of salt air.
    skin = mix((0.64, 0.535, 0.415), (0.40, 0.325, 0.265), np.clip(1.15 - y * 1.35 + 0.6 * (f(429, 9) - 0.5), 0, 1) * 0.9)
    skin = skin * (0.86 + 0.28 * part(layers(430, (20, 80, 200)), "fish"))[..., None]
    for seed_, many in ((424, 5.0), (431, 9.0), (432, 15.0)):
        fold = np.abs(((v * many + 1.3 * f(seed_, 4, 1.0, (0.5, 1.4)) + 0.35 * f(seed_ + 9, 20)) % 1) - 0.5) * 2
        skin = skin * (1 - (0.36 - many * 0.014) * np.clip(1 - fold * 4.5, 0, 1) * part(torn(seed_ + 20, 7, 0.25, 0.7), "fish"))[..., None]
        skin = mix(skin, (0.62, 0.55, 0.41), np.clip(1 - np.abs(fold - 0.45) * 7, 0, 0.16))
    skin = mix(skin, (0.74, 0.69, 0.62), part(torn(436, 13, 0.55, 1.0), "fish") * 0.45)
    skin = mix(skin, (0.20, 0.145, 0.095), part(torn(437, 16, 0.80, 1.02), "fish") * 0.6)
    fan = np.clip((x - 0.91) * 14, 0, 1)
    ray = 0.75 + 0.25 * np.sin(2 * np.pi * s * 11 / (0.5 + x))
    both = np.where((u < 0.5)[..., None], flesh, skin)
    return mix(both, np.array((0.42, 0.325, 0.205)) * ray[..., None], fan * 0.8)


def side_of_bacon(n):
    """The inside of a side, with its length along the picture: old yellow fat and smoke over nearly all of it, with the lean showing
    through in two torn bands, and the beds of the ribs."""
    y, x = (np.mgrid[0:n, 0:2 * n] + 0.5) / n
    y, x = y * 2 - 1, x - 1
    f = lambda seed, size, *other: field(seed, size, *other)[:n, :2 * n]
    rag = lambda *them: torn(*them)[:n, :2 * n]
    fat = mix((0.66, 0.54, 0.38), (0.84, 0.75, 0.59), 0.45 * f(780, 7) + 0.55 * f(781, 70))
    c = fat
    for k, (at, wide, much) in enumerate(((-0.58, 0.20, 1.0), (-0.10, 0.17, 0.95), (0.42, 0.24, 1.0))):
        mid = at + 0.30 * (f(782 + 31 * k, 3) - 0.5) + 0.12 * (f(786 + k, 12) - 0.5)
        thick = wide * (0.45 + 1.0 * rag(790 + k, 5, 0.25, 0.85))
        lean = mix((0.215, 0.090, 0.058), (0.370, 0.180, 0.118), 0.5 * f(794 + k, 50, 1.0, (0.3, 1)) + 0.5 * f(797 + k, 10))
        c = mix(c, lean, np.clip((thick - np.abs(y - mid)) * 16, 0, 1) * much * (0.80 + 0.20 * rag(803 + k, 14, 0.3, 0.7)))
    rib = np.abs((x * 3.8 + 0.7 * y + 0.35 * f(806, 5)) % 1 - 0.5)
    on = np.clip((0.15 - y + 0.4 * (f(811, 5) - 0.5)) * 4, 0, 1) * np.clip((0.8 - np.abs(x)) * 6, 0, 1)
    c = c * (1 - 0.34 * np.clip(1 - rib * 6, 0, 1) * on)[..., None]
    c = mix(c, (0.72, 0.68, 0.58), rag(807, 22, 0.62, 0.95) * 0.40)
    c = mix(c, (0.23, 0.135, 0.070), rag(808, 9, 0.55, 1.05) * 0.34)
    c = mix(c, (0.46, 0.47, 0.40), rag(810, 9, 0.68, 1.0) * 0.45)
    rim = np.clip(np.maximum(np.abs(x), np.abs(y)) * 14 - 13.0 + 1.2 * (f(809, 9) - 0.5), 0, 1)
    c = mix(c, (0.84, 0.76, 0.60), np.clip(rim * 1.5, 0, 0.9))
    return mix(c, (0.27, 0.165, 0.10), np.clip(np.maximum(np.abs(x), np.abs(y)) * 26 - 25, 0, 0.9))


def cells():
    a, b = BANDS["cells"]
    n = b - a
    y, x = (np.mgrid[0:n, 0:n] + 0.5) / n * 2 - 1
    out = np.zeros((n, N, 3))
    d, t = np.hypot(x, y), np.arctan2(y, x)
    f = lambda seed, size: field(seed, size)[:n, :n]
    for k, name in enumerate(CELLS):
        if name in ("log", "post"):
            wob = d * (1 + 0.10 * np.sin(2 * t + k) + 0.05 * np.sin(5 * t)) + 0.05 * (f(430 + k, 30) - 0.5)
            ring = 0.5 + 0.5 * np.sin(2 * np.pi * (wob * (17 if name == "log" else 24) + 0.8 * f(435 + k, 7)))
            c = mix((0.50, 0.40, 0.29), (0.64, 0.53, 0.39), ring * 0.45 + 0.55 * f(440 + k, 50))
            c = mix(c, (0.36, 0.30, 0.24), np.clip(f(445 + k, 12) * 2.0 - 0.8, 0, 0.6))  # Grease, and what has dried in.
            crack = np.abs(np.sin(t * 2.5 + 0.6 * k + 0.5 * (f(450 + k, 20) - 0.5))) * d
            c = mix(c, (0.10, 0.07, 0.045), np.clip(1 - crack * 22, 0, 0.9) * np.clip(d * 2.5 - 0.15, 0, 1) * (f(455 + k, 9) > 0.45))
            if name == "post":
                # The cleaver has left its cuts, most of them one way.
                r = np.random.default_rng(456)
                for _ in range(170):
                    px, py, s = r.normal(0, 0.36), r.normal(0, 0.36), 0.5 + r.normal(0, 0.22)
                    along, off = (x - px) * np.cos(s) + (y - py) * np.sin(s), (y - py) * np.cos(s) - (x - px) * np.sin(s)
                    long = r.uniform(0.06, 0.26)
                    c = mix(c, (0.35, 0.27, 0.19), np.clip(1.1 - np.abs(off) * 95, 0, 0.5) * np.clip((long - np.abs(along)) * 14, 0, 1))
                    c = mix(c, (0.70, 0.59, 0.45), np.clip(1.0 - np.abs(off - 0.018) * 110, 0, 0.22) * np.clip((long - np.abs(along)) * 14, 0, 1))
            c = mix(c, (0.22, 0.14, 0.08), np.clip(d * 6 - 4.9, 0, 0.9) if name == "log" else 0 * d)
        elif name == "meat":
            # Skin that has shrunk in the smoke: a net of fine wrinkles, grease in the hollows, and the bloom of a cellar, white and
            # blue-green. It takes its colour from the brush.
            net_ = np.minimum(np.abs(f(460, 52) - 0.5), np.abs(f(465, 80) - 0.5)) * 2
            c = mix((0.60, 0.57, 0.53), (0.86, 0.82, 0.77), 0.6 * f(461, 26) + 0.4 * f(462, 130)) * (0.84 + 0.16 * np.clip(net_ * 9, 0, 1))[..., None]
            c = mix(c, (0.30, 0.25, 0.22), np.clip(f(466, 22) * 1.2 - 0.72, 0, 0.32))
            bloom = np.clip((0.55 * f(463, 30) + 0.45 * f(467, 140)) * 3.4 - 1.85, 0, 1)
            c = mix(c, (0.97, 0.97, 0.95), bloom * 0.42)
            c = mix(c, (0.72, 0.84, 0.84), np.clip(f(468, 36) * 1.4 - 1.05, 0, 0.22))
        elif name == "bacon":
            continue  # It is painted below, over two of them.
        elif name == "cheese":
            c = mix((0.72, 0.655, 0.505), (0.83, 0.775, 0.64), 0.5 * f(470, 26) + 0.5 * f(472, 90))
            c = mix(c, (0.44, 0.35, 0.22), np.clip(f(471, 110) * 9 - 7.9, 0, 0.4))
            c = mix(c, (0.50, 0.35, 0.19), np.clip(np.maximum(np.abs(x), np.abs(y)) * 7 - 5.9, 0, 0.8))
        elif name == "slate":
            c = mix((0.085, 0.09, 0.095), (0.17, 0.175, 0.18), f(480, 24))
            c = mix(c, (0.38, 0.38, 0.37), np.clip(f(481, 6) * 1.6 - 0.75, 0, 0.45))
            r = np.random.default_rng(482)
            for row in range(5):
                at = -0.80
                while at < 0.72:
                    many = int(r.choice([4, 4, 2, 3]))
                    for s in range(many):
                        lean, high = 0.015 + r.uniform(-0.012, 0.012), r.uniform(0.11, 0.13)
                        far = np.abs(x - at - lean * (y + 0.74 - row * 0.36) / 0.13) + 9 * np.clip(np.abs(y + 0.74 - row * 0.36) - high, 0, 1)
                        c = mix(c, (0.80, 0.79, 0.74), np.clip((0.028 - far) * 60, 0, 1) * (0.55 + 0.45 * f(483, 120)))
                        at += r.uniform(0.060, 0.072)
                    if many == 4:
                        # Five are crossed off.
                        far = np.abs((y + 0.74 - row * 0.36) - (x - at + 0.165) * 0.22) + 9 * np.clip(np.abs(x - at + 0.165) - 0.15, 0, 1)
                        c = mix(c, (0.80, 0.79, 0.74), np.clip((0.026 - far) * 60, 0, 1) * 0.8)
                    at += r.uniform(0.10, 0.22)
        elif name == "cabbage":
            # A leaf: its rib goes up the middle, and the veins leave it to both sides.
            vein = np.abs(((np.abs(x) * 0.9 - y * 0.9) * 2.6 + 0.35 * f(490, 14)) % 1 - 0.5)
            c = mix((0.33, 0.43, 0.21), (0.54, 0.62, 0.36), f(491, 22))
            c = mix(c, (0.66, 0.70, 0.47), np.clip(1 - (0.5 - vein) * 26, 0, 0.55))
            c = mix(c, (0.76, 0.77, 0.58), np.clip(1 - np.abs(x) * (15 + 10 * y), 0, 0.85))
            c = mix(c, (0.60, 0.52, 0.28), np.clip(f(492, 8) * 2.4 - 1.5, 0, 0.6))
        elif name == "rind":
            c = side_of_bacon(n)
            out[:, k * n:(k + 2) * n] = c
            continue
        out[:, k * n:(k + 1) * n] = c
    return out


def broken(name, seed, across, warp=0.35):
    """A face that broke into planes: for each point how its plane leans, -1 to 1, and how near it is to the edge of it, 1 at the edge.
    `across` is how many of them go over the band. They are longer than they are high."""
    u, v = grid(name)
    a, b = BANDS[name]
    down = max(2, round(across * (b - a) / N * 1.7))
    x = u * across + warp * (part(field(seed, across * 1.6, 0.6), name) - 0.5) * 3 + warp * 0.5 * (part(field(seed + 1, across * 6, 0.6), name) - 0.5) * 3
    y = v * down + warp * (part(field(seed + 2, across * 1.6, 0.6), name) - 0.5) * 3 + warp * 0.5 * (part(field(seed + 3, across * 6, 0.6), name) - 0.5) * 3
    r = np.random.default_rng(seed)
    px, py, lean = r.uniform(0.05, 0.95, (down + 6, across)), r.uniform(0.05, 0.95, (down + 6, across)), r.uniform(-1, 1, (down + 6, across))
    i, j = np.floor(x).astype(int), np.floor(y).astype(int)
    best, next_, which = np.full(u.shape, 9.0), np.full(u.shape, 9.0), np.zeros(u.shape)
    for di in (-1, 0, 1):
        for dj in (-1, 0, 1):
            ii, jj = (i + di) % across, (j + dj + 2) % (down + 6)
            d = np.hypot(i + di + px[jj, ii] - x, j + dj + py[jj, ii] - y)
            near = d < best
            next_ = np.where(near, best, np.minimum(next_, d))
            which = np.where(near, lean[jj, ii], which)
            best = np.where(near, d, best)
    return which, np.clip(1 - (next_ - best) * 9, 0, 1)


def stone():
    """Field stone, as it broke: planes that lean this way and that, a little of its bedding, pits, and rust in a seam. 1.6 m of it."""
    f = lambda seed, size, *more: part(field(seed, size, *more), "stone")
    s = lambda *them, **more: part(torn(*them, **more), "stone")
    c = mix((0.675, 0.635, 0.570), (0.790, 0.755, 0.690), part(layers(530, (5, 14, 40)), "stone"))
    c = mix(c, (0.57, 0.56, 0.54), s(533, 4, 0.35, 1.05) * 0.26)
    c = mix(c, (0.74, 0.655, 0.53), s(534, 3, 0.45, 1.1) * 0.30)
    large, edge = broken("stone", 760, 13)
    small, rim = broken("stone", 770, 46, 0.45)
    c = c * (1 + 0.115 * large + 0.065 * small * (0.4 + 0.6 * s(542, 6, 0.3, 0.9)))[..., None]
    c = c * (1 - 0.13 * edge * s(543, 9, 0.35, 0.8) - 0.07 * rim * s(544, 12, 0.45, 0.9))[..., None]
    high = 0.7 * part(layers(535, (34, 90, 240, 420)), "stone") + 0.3 * f(536, 20, 0.7, (1, 0.5))
    c = c * lit_(high, 0.30)[..., None]
    grain = f(537, 420)
    c = c * (0.90 + 0.20 * grain)[..., None] * (0.90 + 0.20 * f(5371, 150))[..., None]
    c = c * (1 - 0.30 * np.clip(f(538, 70, 1.3) * 7 - 6.45, 0, 1))[..., None]  # Pits.
    seam = np.abs(f(539, 7) - 0.5)
    c = c * (1 - 0.34 * np.clip(1 - seam * 190, 0, 1) * s(540, 4, 0.45, 0.8))[..., None]
    return mix(c, (0.86, 0.84, 0.78), s(541, 26, 0.80, 1.05) * 0.14)


def lit_(high, deep):
    """As `paint.lit`, for a piece that only repeats across."""
    dx = np.roll(high, -1, 1) - np.roll(high, 1, 1)
    dy = np.gradient(high, axis=0) * 2
    return np.clip(1 + deep * (dx + dy), 0.45, 1.6)


def mortar():
    """Lime with coarse sand and grit in it, rubbed flat with a thumb. Its grain runs no way at all: it goes along the joints, and what leans in the
    picture would lie there as the strands of a rope."""
    c = mix((0.655, 0.600, 0.490), (0.755, 0.705, 0.595), part(layers(546, (9, 26, 80)), "mortar"))
    c = 0.30 * speckle("mortar", 545, 4200, ((0.74, 0.69, 0.58), (0.66, 0.60, 0.49), (0.80, 0.76, 0.66), (0.52, 0.46, 0.37), (0.60, 0.56, 0.50)), (0.8, 1.7), (0.70, 0.645, 0.535), 1.0, 0.10) + 0.70 * c
    c = mix(c, (0.50, 0.44, 0.35), part(torn(548, 10, 0.50, 1.0), "mortar") * 0.40)
    return mix(c, (0.36, 0.31, 0.25), part(torn(549, 44, 0.84, 0.95), "mortar") * 0.45)  # Where a grain has fallen out.


def deal():
    """Sawn fir gone grey and brown in a store: fine straight grain above, and below a board from the outside of the trunk with its
    flames and its knots. 2 m of it lie along the band, and 0.30 m across."""
    u, v = grid("deal")
    f = lambda seed, size, *more: part(field(seed, size, *more), "deal")
    warp = 0.030 * (f(550, 3, 1.0, (1, 0.6)) - 0.5) + 0.006 * (f(551, 12, 1.0, (1, 0.5)) - 0.5)
    y = v + warp
    knots = ((0.13, 0.20, 0.0060), (0.36, 0.72, 0.0110), (0.82, 0.83, 0.0070), (0.59, 0.34, 0.0045), (0.91, 0.12, 0.0035), (0.67, 0.64, 0.0040))
    for a, b, s in knots:
        # The grain goes round a knot.
        dx, dy = ((u - a + 0.5) % 1 - 0.5) * 2.0, (v - b) * 0.30
        near = np.exp(-(dx / (s * 5)) ** 2) * np.exp(-np.abs(dy) / (s * 1.6))
        y = y + np.sign(dy) * -near * s * 2.0
    fine = y * 46
    flame = np.sqrt(((y - 0.74) * 15) ** 2 + (1.6 + 1.3 * np.sin(2 * np.pi * u + 1)) ** 2) * 4.2
    t = np.where(v < 0.5, fine, flame + 40)
    ring = (t % 1)
    late = np.clip((ring - 0.45) * 2.2, 0, 1) * np.clip((1 - ring) * 9, 0, 1)
    fibre = f(552, 30, 1.0, (1, 0.05))
    c = mix((0.63, 0.53, 0.40), (0.76, 0.665, 0.52), 0.6 * fibre + 0.4 * f(553, 5))
    c = mix(c, (0.46, 0.35, 0.235), late * 0.56 * smooth(0.30, 0.72, f(560, 7, 1.0, (1, 0.25))))  # Here the rings are plain, and there worn away.
    c = c * (0.86 + 0.14 * np.clip(f(554, 60, 1.0, (1, 0.05)) * 2.2, 0, 1))[..., None]
    c = mix(c, (0.35, 0.29, 0.22), part(torn(555, 5, 0.55, 1.05, (1, 0.35)), "deal") * 0.55)  # What has been spilt.
    c = mix(c, (0.60, 0.585, 0.55), part(torn(556, 6, 0.45, 1.0, (1, 0.2)), "deal") * 0.5)  # Grey where it has been wet.
    for a, b, s in knots:
        dx, dy = ((u - a + 0.5) % 1 - 0.5) * 2.0, (v - b) * 0.30
        d = np.hypot(dx / 1.7, dy) / s * (1 + 0.35 * (f(558, 40) - 0.5)) + 0.25 * np.sin(np.arctan2(dy, dx) * 2 + a * 40)
        c = mix(c, mix((0.36, 0.255, 0.165), (0.50, 0.37, 0.25), 0.5 + 0.5 * np.sin(d * 7)), np.clip((1 - d) * 2.5, 0, 0.8))
        c = mix(c, (0.20, 0.13, 0.08), np.clip(1 - np.abs(d - 0.9) * 4, 0, 0.35))
    r = np.random.default_rng(557)
    for _ in range(20):
        # Checks, hair-fine, and scratches.
        a, b, long = r.uniform(0, 1), r.uniform(0.03, 0.97), r.uniform(0.008, 0.045)
        dx = (u - a + 0.5) % 1 - 0.5
        d = np.abs(y - b) * 192
        c = mix(c, (0.20, 0.14, 0.095), np.clip(1.1 - d, 0, 0.75) * np.clip((long - np.abs(dx)) * 60, 0, 1))
    for _ in range(40):
        a, b, long, lean = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.003, 0.012), r.uniform(-3, 3)
        dx = (u - a + 0.5) % 1 - 0.5
        d = np.abs(v - b - lean * dx) * 192 / np.hypot(1, lean * 0.1)
        c = mix(c, (0.78, 0.70, 0.57), np.clip(1.1 - d, 0, 0.35) * (np.abs(dx) < long))
    return c


def glaze():
    """Four pots, a quarter of the width each, and each is half of the way round one: from the lip at the top to the foot. Two have a thin
    lead glaze over the shoulder, green on buff and brown on red, one has it all over, and one has only been smoked. The clay itself is
    smooth, as a wet hand left it."""
    u, v = grid("glaze")
    x, which = (u * 4) % 1, np.clip(np.floor(u * 4), 0, 3).astype(int)
    f = lambda seed, size, *more: part(field(seed, size, *more), "glaze")
    rag = lambda *them: part(torn(*them), "glaze")
    body = np.array([(0.60, 0.50, 0.385), (0.50, 0.335, 0.245), (0.53, 0.43, 0.32), (0.42, 0.365, 0.32)])[which]
    over = np.array([(0.225, 0.225, 0.120), (0.215, 0.130, 0.075), (0.375, 0.275, 0.145), (0.3, 0.26, 0.22)])[which]
    thin = np.array([(0.43, 0.395, 0.25), (0.385, 0.245, 0.150), (0.50, 0.39, 0.245), (0.4, 0.36, 0.31)])[which]
    # The fire did not reach all of it alike: one side is greyer.
    c = body * (0.90 + 0.14 * f(561, 9) + 0.06 * f(562, 60))[..., None]
    c = mix(c, c * (0.72, 0.74, 0.78), np.clip(np.sin(2 * np.pi * x + which * 1.7) * 0.5 + 0.9 * (f(560, 4) - 0.4), 0, 0.7))
    c = c * (1 - 0.05 * np.clip(np.sin(2 * np.pi * (v * 17 + 0.9 * f(559, 5))) * 2 - 1, 0, 1))[..., None]
    c = mix(c, body * 0.66, np.clip(f(558, 90, 1.2) * 6 - 4.9, 0, 0.4))  # Grit in the clay.
    # How far the glaze was poured: it went on with a ladle, more on one side, and ran where it was thick.
    edge = np.array([0.36, 0.30, 1.2, -1.0])[which] + 0.12 * np.sin(2 * np.pi * x + 1.9 * which) + 0.11 * (f(563, 5) - 0.5) + 0.035 * (f(557, 24) - 0.5)
    r = np.random.default_rng(564)
    for k in range(2):
        for _ in range(4):
            a, w, long = r.uniform(0.06, 0.94), r.uniform(0.012, 0.030), r.uniform(0.06, 0.30)
            lane = np.clip(1 - np.abs(x - a - 0.02 * np.sin(v * 9 + a * 30)) / w, 0, 1) ** 0.5
            edge = np.where(which == k, edge + long * lane * (0.6 + 0.4 * np.sin(a * 50)), edge)
    on = np.clip((edge - v) * 30, 0, 1) * (which != 3)
    pool = np.clip(0.18 + 0.75 * rag(565, 5, 0.25, 0.95) + 0.35 * np.clip(1.2 - np.abs(edge - v - 0.02) * 16, 0, 1), 0, 1)
    c = mix(c, pool[..., None] * over + (1 - pool)[..., None] * thin, on * (0.80 + 0.18 * f(556, 12)))
    c = mix(c, body * 0.95, on * rag(555, 11, 0.70, 0.95) * 0.75)  # Where it crept away, or has been worn off.
    # It has stood by many fires, with the same side to them.
    soot = np.clip(1.25 * np.clip(np.cos(2 * np.pi * (x - 0.28 - 0.13 * which)), 0, 1) * np.clip(v * 1.7 - 0.35, 0, 1) + 0.8 * (rag(567, 5, 0.1, 0.9) - 0.5), 0, 1) * np.array([0.55, 0.5, 0.35, 0.95])[which]
    c = mix(c, (0.105, 0.090, 0.080), np.clip(soot, 0, 0.85))
    c = mix(c, (0.37, 0.325, 0.265), rag(568, 6, 0.55, 1.0) * 0.45)  # Dust.
    c = mix(c, (0.20, 0.155, 0.11), np.clip(1 - np.abs(x - 0.5 - 0.16 * np.sin(v * 5 + which) - 0.02 * (f(554, 30) - 0.5)) * 190, 0, 0.8) * ((which == 1) | (which == 3)) * np.clip(0.55 - v, 0, 0.2) * 5)  # A crack.
    return c * (0.60 + 0.40 * np.clip(v * 14, 0, 1))[..., None]


def more():
    a, b = BANDS["more"]
    n = b - a
    y, x = (np.mgrid[0:n, 0:n] + 0.5) / n * 2 - 1
    out = np.zeros((n, N, 3))
    d, t = np.hypot(x, y), np.arctan2(y, x)
    f = lambda seed, size, *other: field(seed, size, *other)[:n, :n]
    rag = lambda *them: torn(*them)[:n, :n]
    skin = mix((0.43, 0.29, 0.17), (0.58, 0.42, 0.26), 0.5 * f(600, 12) + 0.5 * f(601, 50)) * (0.78 + 0.22 * np.clip(np.abs(f(602, 26, 1.0, (0.3, 1)) - 0.5) * 9, 0, 1))[..., None]
    for k, name in enumerate(MORE):
        if name == "ham":
            # The side where it was cut from the pig, with the shank at the top: a flat face of lean, nearly black, with a collar of old
            # yellow fat that runs out into the skin.
            c = mix((0.235, 0.145, 0.085), (0.36, 0.235, 0.145), 0.6 * f(600, 7) + 0.4 * f(601, 50))
            c = c * (0.80 + 0.20 * np.clip(np.minimum(np.abs(f(602, 15) - 0.5), np.abs(f(621, 21) - 0.5)) * 16, 0, 1))[..., None]
            c = mix(c, (0.50, 0.45, 0.36), rag(622, 13, 0.55, 1.0) * 0.55)
            e = np.hypot(x / 0.90, (y - 0.36) / 0.62) + 0.13 * (f(603, 5) - 0.5) + 0.05 * np.sin(3 * t + 1)
            fat = mix((0.60, 0.485, 0.300), (0.78, 0.675, 0.480), 0.6 * f(604, 14) + 0.4 * f(640, 60))
            c = mix(c, fat, np.clip((1.0 - e) * 9, 0, 1))
            lean = mix((0.285, 0.130, 0.095), (0.440, 0.225, 0.160), 0.6 * f(605, 7) + 0.4 * f(606, 44))
            inner = np.hypot((x + 0.03) / 0.70, (y - 0.38) / 0.47) + 0.13 * (f(607, 6) - 0.5)
            c = mix(c, lean, np.clip((1.0 - inner) * 14, 0, 1))
            for at, lean_, wave, seed_ in ((0.46, 0.20, 0.6, 608), (0.22, -0.28, 2.1, 618)):
                seam = np.abs(y - at - lean_ * np.sin(x * 2.6 + wave) - 0.09 * (f(seed_, 8) - 0.5))
                c = mix(c, fat * 0.72, np.clip(1 - seam * 30, 0, 0.75) * np.clip((0.95 - inner) * 7, 0, 1) * rag(seed_ + 1, 7, 0.25, 0.6))
            bone = np.hypot((x + 0.14) / 0.12, (y - 0.20) / 0.095) + 0.12 * (f(619, 9) - 0.5)
            c = mix(c, (0.135, 0.062, 0.045), np.clip((1.25 - bone) * 4, 0, 1))
            c = mix(c, (0.66, 0.56, 0.40), np.clip((0.95 - bone) * 5, 0, 1))
            c = mix(c, (0.56, 0.45, 0.28), rag(617, 30, 0.80, 0.96) * 0.35 * np.clip((1 - inner) * 9, 0, 1))  # Where it has sweated.
            c = mix(c, (0.52, 0.52, 0.44), rag(609, 9, 0.50, 1.0) * 0.55 * np.clip((1.05 - e) * 6, 0.35, 1))  # The bloom of the cellar.
            c = mix(c, (0.075, 0.045, 0.030), np.clip(-y - 0.55 + 0.5 * (f(620, 8) - 0.5), 0, 0.45) * 1.6)
        elif name == "mould":
            # A rind that has been on its board since spring: brown, with what grows on it.
            c = mix((0.45, 0.35, 0.235), (0.64, 0.53, 0.385), 0.5 * f(610, 10) + 0.5 * f(611, 40))
            c = mix(c, (0.64, 0.60, 0.51), rag(612, 9, 0.25, 1.05) * 0.8)
            c = mix(c, (0.43, 0.47, 0.46), rag(613, 11, 0.55, 1.05) * 0.55)
            c = mix(c, (0.84, 0.82, 0.76), rag(614, 26, 0.6, 1.05) * 0.5)
            crack = np.abs(f(615, 12) - 0.5)
            c = c * (1 - 0.35 * np.clip(1 - crack * 70, 0, 1) * rag(616, 9, 0.45, 0.7))[..., None]
        elif name == "cloth":
            # A cheese bound in cloth and rubbed with lard: the weave has all but gone.
            weave = 0.5 + 0.25 * np.sin(np.pi * n / 2.5 * x) + 0.25 * np.sin(np.pi * n / 2.5 * y)
            c = mix((0.55, 0.47, 0.36), (0.74, 0.67, 0.54), 0.6 * f(620, 8) + 0.4 * f(621, 40)) * (0.90 + 0.10 * weave)[..., None]
            c = mix(c, (0.40, 0.31, 0.21), rag(622, 6, 0.45, 1.0) * 0.6)
            fold = np.abs(((x * 2.1 + 0.3 * f(623, 6)) % 1) - 0.5)
            c = c * (1 - 0.05 * np.clip(1 - fold * 16, 0, 1))[..., None]
            c = mix(c, (0.50, 0.52, 0.49), rag(624, 14, 0.50, 0.95) * 0.7)
            c = mix(c, (0.72, 0.72, 0.68), rag(625, 40, 0.62, 0.95) * 0.5)
        elif name == "horn":
            # Scraped thin: cloudy as milk, with the flame as a blot in it, and brown above from the smoke.
            c = mix((0.34, 0.26, 0.15), (0.47, 0.38, 0.24), 0.6 * f(630, 5) + 0.4 * f(633, 30))
            far = np.hypot(x * 1.15, (y - 0.30) * np.where(y > 0.30, 1.5, 0.95))
            c = mix(c, (0.80, 0.60, 0.33), np.clip(1.05 - far, 0, 1) ** 1.5 * 0.8)
            c = mix(c, (1.0, 0.93, 0.74), np.clip(1.25 - np.hypot(x / 0.55, (y - 0.24) / 0.70), 0, 1) ** 1.6 * 0.85)
            c = mix(c, (0.12, 0.08, 0.045), np.clip(-y * 1.5 - 0.95 + 0.6 * f(632, 8), 0, 0.85))
            c = mix(c, (0.24, 0.16, 0.08), np.clip(np.abs(x) * 7 - 5.9, 0, 0.6))
        elif name == "bread":
            # Above its crust, with flour in the cracks. Below the crumb: coarse, grey-brown, with holes and husks.
            crust = mix((0.255, 0.170, 0.105), (0.430, 0.310, 0.200), 0.55 * f(640, 9) + 0.45 * f(641, 46))
            crust = mix(crust, (0.66, 0.595, 0.48), rag(642, 9, 0.40, 0.90) * 0.75)
            crust = mix(crust, (0.14, 0.080, 0.045), rag(643, 22, 0.80, 0.92) * 0.7)
            crumb = mix((0.43, 0.325, 0.205), (0.58, 0.465, 0.315), 0.5 * f(644, 14) + 0.5 * f(645, 60))
            crumb = mix(crumb, (0.30, 0.215, 0.130), np.clip(f(646, 120) * 7 - 5.3, 0, 0.5))
            crumb = mix(crumb, (0.68, 0.57, 0.41), rag(648, 48, 0.80, 0.95) * 0.5)
            c = np.where((y < -0.02)[..., None], crust, crumb)
        elif name == "leaf":
            # The outer leaf of a cabbage in the winter: yellow, and eaten.
            vein = np.abs(((np.abs(x) * 0.9 - y * 0.9) * 2.6 + 0.35 * f(650, 14)) % 1 - 0.5)
            c = mix((0.46, 0.47, 0.25), (0.66, 0.63, 0.38), f(651, 12))
            c = mix(c, (0.76, 0.73, 0.52), np.clip(1 - (0.5 - vein) * 26, 0, 0.55))
            c = mix(c, (0.80, 0.77, 0.60), np.clip(1 - np.abs(x) * (13 + 9 * y), 0, 0.9))
            c = mix(c, (0.42, 0.30, 0.15), rag(652, 7, 0.55, 0.95) * 0.75)
            c = mix(c, (0.10, 0.085, 0.05), rag(653, 13, 0.92, 0.97) * 0.9)
        elif name == "young":
            # Curd that was turned out yesterday, with the marks of the rushes.
            mat = np.abs((x * 9 + 0.35 * f(660, 20)) % 1 - 0.5)
            c = mix((0.80, 0.75, 0.62), (0.91, 0.87, 0.75), 0.5 * f(661, 14) + 0.5 * f(662, 60)) * (0.84 + 0.16 * np.clip(mat * 5, 0, 1))[..., None]
            c = mix(c, (0.68, 0.59, 0.42), rag(663, 7, 0.5, 1.0) * 0.5)
        else:
            # A piece of another sack, sewn on with large stitches.
            weave = (0.72 + 0.28 * round_(x * n / 8)) * (0.72 + 0.28 * round_(y * n / 8))
            c = mix((0.52, 0.43, 0.31), (0.70, 0.60, 0.46), 0.5 * f(670, 12) + 0.5 * f(671, 50)) * weave[..., None]
            e, along = np.maximum(np.abs(x), np.abs(y)), np.where(np.abs(x) > np.abs(y), y, x)
            c = c * (1 - 0.35 * np.clip(1 - np.abs(e - 0.80) * 16, 0, 1))[..., None]
            near = along * 8.5 + 0.9 * (f(672, 9) - 0.5) + 0.35 * (e - 0.80) / 0.1
            c = mix(c, (0.66, 0.58, 0.44), (np.abs(near % 1 - 0.5) < 0.12) * (np.abs(e - 0.80 - 0.05 * (f(673, 14) - 0.5)) < 0.045 + 0.05 * f(674, 11)) * 0.75)
            c = mix(c, (0.20, 0.15, 0.10), np.clip((e - 0.90 + 0.10 * (f(675, 40) - 0.5)) * 14, 0, 0.9))
        out[:, k * n:(k + 1) * n] = c
    return out


def one(name):
    return np.clip(globals()[name](), 0, 1)


def picture():
    from multiprocessing import get_context

    out = np.zeros((HIGH, N, 3))
    with get_context("fork").Pool(4) as pool:
        for (a, b), part_ in zip(BANDS.values(), pool.map(one, BANDS, 1)):
            out[a:b] = part_
    return out


def ktx2(rgb):
    """As `paint.ktx2`, for a picture that is not a square."""
    import zstandard

    high, wide = rgb.shape[:2]
    level, blobs = np.clip(rgb, 0, 1) ** 2.2, []
    while True:
        raw = np.uint8(np.clip(np.dstack([level ** (1 / 2.2), np.ones(level.shape[:2])]) * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((zstandard.ZstdCompressor(level=19).compress(raw), len(raw)))
        if max(level.shape[:2]) == 1:
            break
        for axis in (0, 1):
            if level.shape[axis] > 1:
                a = np.moveaxis(level, axis, 0)
                level = np.moveaxis((a[::2] + a[1::2]) / 2, 0, axis)
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, wide, high, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    rgb = picture()
    if a.png:
        from PIL import Image

        a.png.mkdir(parents=True, exist_ok=True)
        Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / "ox_store.png")
    (paint.OUT / "ox_store.ktx2").write_bytes(ktx2(rgb))
    for name, (y0, y1) in BANDS.items():
        print(name, "gives back", (rgb[y0:y1] ** 2.2).mean((0, 1)).round(3))
