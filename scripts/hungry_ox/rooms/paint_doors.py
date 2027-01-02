"""Paint the planks of the doors in the Hungry Ox.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_doors.py [--png DIRECTORY]

writes assets/textures/ox_leaf.ktx2, 1024 by 4096: twenty planks of 2.05 m, one under the other, with their foot to the left. Each is
`PLANK` metres broad. Across the grain a pixel is a millimetre and along it two. `ROWS` says which plank is which. The first of every
colour is the one by the latch, with the grease of all the hands that ever pulled at it. It does not repeat.
"""
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint_oak  # noqa: E402
from paint import OUT, field, layers, mix  # noqa: E402
from paint_landing import STRIPS  # noqa: E402

N = 2048
LONG, PLANK = 2.05, 0.204
# The colour of the paint, and how much of it is gone. `None` is oak that was never painted, as light as it says.
SEEN = dict(
    orange=(STRIPS["orange"], 0.10), lilac=(STRIPS["lilac"], 0.08), white=(STRIPS["white"], 0.02), sea=((0.060, 0.135, 0.122), 0.10),
    night=((0.100, 0.130, 0.150), 0.16), oak=(None, 1.0), iron=(None, 0.0))
ROWS = ("orange",) * 3 + ("lilac",) * 3 + ("white",) * 3 + ("sea",) * 3 + ("night",) * 3 + ("oak",) * 4 + ("iron",)
assert len(ROWS) == 20
HIGH = int(PLANK * 1000)
# The first of each colour is by the latch.
LATCH = {k for k, name in enumerate(ROWS) if k == 0 or ROWS[k - 1] != name}


def sized(n):
    global X, Y
    paint_oak.sized(n)
    Y, X = np.mgrid[0:n, 0:n] / n


def iron():
    """Flat iron from the smith of the ward: black from the fire, brown where the wet came, and bright where sleeves go by."""
    rough, low = layers(930, (40, 130, 400), stretch=(1.2, 1)), layers(931, (6, 18))
    c = mix((0.115, 0.105, 0.098), (0.195, 0.165, 0.140), np.clip(1.5 * rough - 0.35, 0, 1))
    c = mix(c, (0.285, 0.165, 0.095), np.clip((low * 0.6 + rough * 0.6 - 0.66) * 4, 0, 0.75))
    dents = field(932, 75) - 0.5
    return c * np.clip(1 + 5.0 * (np.roll(dents, 2, 0) - dents), 0.7, 1.45)[..., None]


def coat(c, colour, much, lines, rough, cloud):
    """As `paint_landing.coat`, for one plank."""
    grain = c.mean(2, keepdims=True) ** 2.2
    grain = grain / grain.mean()
    tone = np.asarray(colour) * (0.90 + 0.20 * lines[..., None]) * (0.72 + 0.28 * np.clip(grain, 0, 1.6)) * (0.88 + 0.24 * cloud[..., None])
    gone = np.clip((much + 1.25 * (rough - 0.5) - 0.50) * 30, 0, 1)
    thin = np.clip((much + 0.5 * (lines - 0.5) - 0.12) * 1.2, 0, 1) * 0.42
    lip = np.clip(gone - np.roll(gone, (3, 1), (0, 1)), 0, 1)[..., None]
    shine = np.clip(np.roll(gone, (-3, -1), (0, 1)) - gone, 0, 1)[..., None]
    t = np.maximum(gone, thin)[..., None]
    out = tone * (1 - t) + c**2.2 * np.array((1.04, 0.88, 0.68)) * t
    return np.clip(out * (1 - 0.48 * lip) * (1 + 0.34 * shine), 0, 1) ** (1 / 2.2)


def planks(rows, wood, first, noise):
    """Ten of them, on a piece of oak of their own."""
    rough_, large_, cloud_, wave_, black = noise
    hair = np.random.default_rng(333).normal(size=8192)
    hair = np.convolve(hair, [0.25, 0.5, 0.25], "same") + 1.3 * np.convolve(hair, np.ones(7) / 7, "same")
    hair = 1 / (1 + np.exp(-1.7 * (hair - hair.mean()) / hair.std()))
    x, out = LONG * X[:HIGH], np.zeros((10 * HIGH, N, 3))
    v = (np.arange(HIGH)[:, None] + 0.5) / HIGH
    for k, name in enumerate(rows):
        r = np.random.default_rng(900 + first + k)
        place = k * HIGH
        if name == "iron":
            out[place:place + HIGH] = black[:HIGH]
            continue
        # A piece of every noise that no other plank has.
        own = lambda a, j: np.roll(a, ((first + k) * 331 + 97 * j, (first + k) * 683 + 59 * j), (0, 1))[:HIGH]
        rough, large, cloud, wave = (own(a, j) for j, a in enumerate((rough_, large_, cloud_, wave_)))
        c = wood[place:place + HIGH]
        paint, gone = SEEN[name]
        edge = np.clip((np.abs(v - 0.5) * 2 - 0.90) / 0.10, 0, 1)
        hands = np.exp(-(((x - 1.08) / 0.20) ** 2)) * (np.clip(v * 1.4, 0, 1) if (first + k) in LATCH else 0.10)
        feet = np.clip(1 - x / 0.34, 0, 1)
        damp = np.clip((feet * 1.25 - 0.55 * rough - 0.30) * 2.4, 0, 1)
        if paint is None:
            new = np.clip(c**2.2 * np.array((1.06, 1.0, 0.92)) * (0.92 + 0.12 * (k % 3)), 0, 1) ** (1 / 2.2)
        else:
            lines = hair[(np.round((Y[place:place + HIGH] + 0.0022 * wave) * 2300).astype(int) + 1999 * k) % 8192]
            # Boots and brooms by the floor, hands by the latch, and the edges, where one plank rubs on the next.
            much = 0.34 * edge + 0.44 * hands + 0.52 * feet**1.6 + gone + 0.10 * np.clip(large * 3 - 1.6, 0, 1) - 0.06
            new = coat(c, paint, much, lines, rough, cloud)
        new = new * (1 - np.array((0.30, 0.36, 0.43)) * np.clip((hands - 0.45 * rough) * 1.1, 0, 0.85)[..., None])
        new = new * (1 - np.array((0.40, 0.46, 0.53)) * damp[..., None])
        # Smoke has settled on the upper end.
        new = new * (1 - np.array((0.10, 0.13, 0.17)) * np.clip((x - 1.45) / 0.6, 0, 1)[..., None] * (0.5 + rough)[..., None])
        for _ in range(26):
            # What baskets, buckles and the dog have left, mostly low.
            cx, cy, long, turn = r.uniform(0.03, 1.15) ** 1.3, r.uniform(0, PLANK), r.uniform(0.008, 0.050), r.uniform(-1.4, 1.4)
            dx, dy = x - cx, PLANK * v - cy
            a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn) + 6 * dx * dx
            tone = (0.20, 0.15, 0.11) if r.uniform() < 0.6 or paint is None else (0.52, 0.43, 0.33)
            new = mix(new, tone, r.uniform(0.10, 0.40) * np.clip((long - np.abs(a)) * 60, 0, 1) * np.clip(1.3 - np.abs(b) * 1060, 0, 1))
        # Rust has run from the nails, under each ledge.
        for up in NAILS:
            for across in (0.22, 0.78):
                s, d = (x - up) * 1000, np.abs(v - across) * HIGH + 3 * (rough - 0.5)
                run = np.clip(1 + s / r.uniform(40, 120), 0, 1) * (s < 2) * np.exp(-((d / 3.0) ** 2)) + np.exp(-((np.hypot(s, d) / 7.0) ** 2))
                new = mix(new, (0.20, 0.115, 0.070), np.clip(run * (0.35 + 0.5 * rough), 0, 0.62))
        # The saw left the edge darker, and there the light does not come.
        out[place:place + HIGH] = new * (1 - 0.30 * np.clip((np.abs(v - 0.5) * 2 - 0.965) / 0.035, 0, 1))[..., None]
    return out


# Where the nails are, in metres over the foot of the door: through the middle of each ledge (`ox_doors.LEDGES`).
NAILS = (0.27, 1.02, 1.77)


def leaf():
    sized(N)
    wood = np.swapaxes(paint_oak.oak(), 0, 1)
    other = np.roll(wood[:, ::-1], (377, 801), (0, 1))
    noise = layers(910, (20, 60, 180, 500), stretch=(3.0, 0.9)), layers(640, (3, 8), stretch=(2, 0.6)), layers(641, (5, 17), stretch=(2, 0.5)), field(620, 6), iron()
    c = np.concatenate([planks(ROWS[:10], wood, 0, noise), planks(ROWS[10:], other, 10, noise)])
    c = (c.reshape(20 * HIGH, N // 2, 2, 3) ** 2.2).mean(2) ** (1 / 2.2)
    return np.concatenate([c, np.repeat(c[-1:], 4096 - 20 * HIGH, 0)])


def ktx2(rgb):
    """As `paint.ktx2`, for a picture that is four times as high as it is broad."""
    from struct import pack

    import zstandard

    level, blobs = np.dstack([rgb**2.2, np.ones(rgb.shape[:2])]), []
    while True:
        out = level.copy()
        out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((zstandard.ZstdCompressor(level=19).compress(raw), len(raw)))
        h, w = level.shape[:2]
        if (h, w) == (1, 1):
            break
        if w > 1:
            level = (level[:, ::2] + level[:, 1::2]) / 2
        level = (level[::2] + level[1::2]) / 2
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, rgb.shape[1], rgb.shape[0], 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    rgb = np.clip(leaf(), 0, 1)
    if "--png" in sys.argv:
        from PIL import Image

        out = Path(sys.argv[sys.argv.index("--png") + 1])
        out.mkdir(parents=True, exist_ok=True)
        Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(out / "ox_leaf.png")
    else:
        (OUT / "ox_leaf.ktx2").write_bytes(ktx2(rgb))
    for k, name in enumerate(ROWS):
        print(name, (rgb[k * HIGH:(k + 1) * HIGH] ** 2.2).mean((0, 1)).round(3))
