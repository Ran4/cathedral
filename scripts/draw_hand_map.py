# /// script
# requires-python = ">=3.11"
# dependencies = ["cairosvg", "numpy", "pillow", "scipy", "zstandard"]
# ///
"""Draw the parchment that the player holds: the city in ink and wash, for `src/map/`.

The houses, the squares, the walls and the river are those of the plan in
`lore/places/ombreval_top_down_map.svg`, in the clothes of a mapmaker. Writes
`assets/textures/hand_map.ktx2`, and `hand_map_terraces.ktx2` with the walls and the stairs of the
city that climbs (`crates/cathedral-sim/src/terrain/`). Run it after a change to either:

    uv run --script scripts/draw_hand_map.py [--png DIR]

The plan has east (-z) to the right and north (+x) down, as the small map has (`src/map.rs`).
`PLAN` is the piece of it that the sheet shows and is in `src/map/rig.rs` too.
"""

import argparse
import io
import re
from math import hypot
from pathlib import Path
from struct import pack

import cairosvg
import numpy as np
import zstandard
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter, map_coordinates

ROOT = Path(__file__).resolve().parents[1]
PLAN = (-420.0, -452.0, 550.0, 396.75)  # left, top, right, bottom in metres
SIZE = (2048, 1792)
SCALE = SIZE[0] / (PLAN[2] - PLAN[0])
INK = (52, 34, 20)

STYLE = """
* { fill: none; stroke: none; }
.river { fill: #4f8288; fill-opacity: 0.50; stroke: #2f4f55; stroke-width: 1.6; }
.river-current { stroke: #2f5f66; stroke-width: 0.9; stroke-opacity: 0.7; }
.wharf { fill: #7a5a3a; fill-opacity: 0.5; stroke: #34220f; stroke-width: 0.9; }
.cut { fill: #7f8f86; fill-opacity: 0.42; stroke: #34220f; stroke-width: 1.1; }
.site-square { fill: #c9973f; fill-opacity: 0.22; stroke: #6a4a22; stroke-width: 0.5; }
.site-court, .site-yard, .site-monument { fill: #b98d4a; fill-opacity: 0.16; stroke: #6a4a22; stroke-width: 0.4; }
.site-churchyard, .site-parish_reserve { fill: #6f8a45; fill-opacity: 0.34; stroke: #47552a; stroke-width: 0.6; }
.building { stroke: #34220f; stroke-width: 0.85; stroke-linejoin: round; fill: #a8623a; fill-opacity: 0.40; }
.material-fieldstone, .material-stone_timber { fill: #8c6a4c; }
.material-plaster { fill: #b5763f; }
.material-limestone { fill: #b08a45; fill-opacity: 0.46; }
.named-building { stroke-width: 1.5; fill: #8f2f22; fill-opacity: 0.58; }
.use-ecclesiastical { fill: #b98a1e; fill-opacity: 0.68; stroke-width: 1.7; }
.roof-ridge { stroke: #34220f; stroke-width: 0.4; stroke-opacity: 0.55; }
.wall-casing { stroke: #2b1b0d; stroke-width: 11; stroke-linejoin: round; }
.wall { stroke: #cdb283; stroke-width: 6.4; stroke-linejoin: round; }
.wall-walk { stroke: #2b1b0d; stroke-width: 0.9; stroke-dasharray: 3 4; }
.wall-tower { fill: #5a4630; stroke: #20130a; stroke-width: 1.6; }
.fixture-well, .fixture-chain_well, .fixture-three_curb_well, .fixture-lodge_well, .fixture-cistern,
.fixture-step_cistern, .fixture-fire_tanks { fill: #3f7f8c; fill-opacity: 0.9; stroke: #20130a; stroke-width: 1; }
.fixture-statue { fill: #2b1b0d; stroke: #20130a; stroke-width: 1; }
"""

# What is written on it: the words, where (to the right and down), the size in metres, the turn in
# degrees, and the face: the capitals of a title, or the small hand.
TITLES = [
    ("The Lanthorn", (11, 1), 27, 0),
    ("The Gradine", (-131, 2), 14, 90),
    ("The Wickmarket", (-249, -18), 19, 0),
    ("Coswald’s Yard", (-108, 226), 19, 0),
    ("The Tallage", (-62, -214), 19, 0),
    ("Maren’s Green", (256, -213), 19, 0),
    ("The Bellstand", (178, 33), 19, 0),
]
PLACES = [
    ("The Cut", (72, -213), 16, 0),
    ("The Cut", (-236, -213), 16, 0),
    ("Chain Bridge", (-298, -198), 10.5, 0),
    ("Tally Bridge", (-84, -191), 10.5, 0),
    ("Eel Bridge", (256, -250), 10.5, 0),
    ("Old Sluice", (430, -195), 12.5, 0),
    ("Shambles", (-220, -294), 12.5, 0),
    ("Skinners’ Court", (-122, 108), 10.5, 0),
    ("Draper’s Reach", (-214, 97), 11.5, 0),
    ("Cinder Row", (-144, -89), 11.5, 0),
    ("Masons’ Lodge", (-157, 156), 10.5, 0),
    ("Chapter House", (67, 86), 10.5, 0),
    ("Ilvane Chapel", (62, 127), 11.5, 0),
    ("Stone House", (214, 60), 10.5, 0),
    ("Bellfounders’ Yard", (340, 109), 11.5, 0),
    ("Seven Lofts", (-235, 252), 12.5, 0),
    ("Saint Maren’s", (268, -130), 12.5, 0),
    ("Alder Moorings", (295, -290), 11.5, 0),
    ("The Hungry Ox", (335, -238), 10.5, 0),
    ("Tanners’ Slip", (225, -296), 10.5, 90),
    ("Crookneck Lane", (9, 110), 10, 0),
    ("Glaziers’ Hall", (-224, -96), 10.5, 0),
]
# On the bare sheet outside the walls, and the river's name along it.
OUTSIDE = [
    ("Wool Gate", (-383, -24), 16, 90),
    ("Stone Gate", (-95, 374), 16, 0),
    ("Harne Gate", (505, 10), 16, -90),
    ("River Gate", (95, -381), 16, 0),
    ("Reed Postern", (395, -352), 15, 0),
]
RIVER = ("The Serle", (-236, -431), 30, 0)


def at(x, y):
    """A place of the plan on the picture."""
    return (x - PLAN[0]) * SCALE, (y - PLAN[1]) * SCALE


def noise(rng, cell, size=SIZE):
    """Soft noise, one grain to so many pixels, between about -1 and 1."""
    w, h = size
    small = rng.normal(size=(h // cell + 4, w // cell + 4))
    y, x = np.mgrid[0:h, 0:w] / cell + 1.0
    out = map_coordinates(small, [y, x], order=3, mode="reflect")
    return out / out.std() / 2.2


def plan():
    """The plan drawn with `STYLE`, in colours with an opacity."""
    svg = (ROOT / "lore/places/ombreval_top_down_map.svg").read_text(encoding="utf-8")
    # The Cut is dry, a broad sunken street with a kerb on either side.
    cut = '<path class="cut" d="M -325.5 -223.5 H 422 V -203.5 H -325.5 Z"/>'
    ground = svg[svg.index('<g id="map-art">') + 16 : svg.index('<g id="sites">')]
    group = lambda name: re.search(rf'<g id="{name}">.*?</g>', svg, re.DOTALL)[0]
    keep = ground + cut + "".join(map(group, ("sites", "buildings", "fortifications", "fixtures")))
    keep = re.sub(r' style="[^"]*"', "", keep)
    left, top, right, bottom = PLAN
    # The river goes on past the edges of the sheet.
    river = f'<rect class="river" x="{left - 9}" y="-520" width="{right - left + 18}" height="117.5"/>'
    keep = re.sub(r'<polygon class="river"[^>]*/>', river, keep)
    made = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left} {top} {right - left} {bottom - top}" '
        f'preserveAspectRatio="none"><style>{STYLE}</style>{keep}</svg>'
    )
    png = cairosvg.svg2png(bytestring=made.encode(), output_width=SIZE[0], output_height=SIZE[1])
    return np.asarray(Image.open(io.BytesIO(png)).convert("RGBA"), float) / 255


def climb():
    """The walls and the stairs of the city that climbs: a line with teeth on its low side it is not,
    for the tables do not say which that is. A stair is a ladder whose rungs draw together upwards."""
    finer = 2
    over = Image.new("RGBA", [side * finer for side in SIZE])
    draw = ImageDraw.Draw(over)
    here = lambda x, z: tuple(finer * v for v in at(-z, x))
    tables = ROOT / "crates/cathedral-sim/src/terrain"
    for row in (tables / "walls.tsv").read_text().splitlines()[1:]:
        line = [here(*map(float, corner.split(","))) for corner in row.split("\t")]
        draw.line(line, (74, 52, 32, 255), round(1.5 * SCALE * finer), "curve")
    for row in (tables / "stairs.tsv").read_text().splitlines()[1:]:
        x0, z0, x1, z1, steps, *sides = map(float, row.split("\t"))
        long = hypot(x1 - x0, z1 - z0)
        ux, uz = (x1 - x0) / long, (z1 - z0) / long

        def corner(way, right):
            side = sides[right] + (sides[2 + right] - sides[right]) * way
            return here(x0 + ux * way * long - uz * side, z0 + uz * way * long + ux * side)

        shape = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)]
        draw.polygon(shape, (178, 44, 28, 120))
        draw.line([*shape, shape[0]], (96, 20, 12, 255), round(0.7 * SCALE * finer))
        rungs = max(3, round(long / 2.2)) if steps else 0
        for k in range(1, rungs):
            way = 1 - (1 - k / rungs) ** 1.35
            draw.line([corner(way, 0), corner(way, 1)], (96, 20, 12, 255), round(0.55 * SCALE * finer))
    return np.asarray(over.resize(SIZE, Image.Resampling.LANCZOS), float) / 255


def lettering():
    """The words alone: how much ink, and how much bare sheet round it."""
    ink, halo = Image.new("L", SIZE), Image.new("L", SIZE)
    small, body = (ROOT / f"assets/fonts/EBGaramond{kind}12-Regular.otf" for kind in ("SC", ""))

    def write(words, where, metres, turn, face, spread, bare):
        font = ImageFont.truetype(str(face), round(metres * SCALE))
        letters = list(words)
        wide = [font.getlength(c) + spread * font.size for c in letters]
        w, h = round(sum(wide) + 12), round(font.size * 1.5)
        for layer, edge in ((halo, bare), (ink, 0)):
            tile = Image.new("L", (w + 40, h + 40))
            pen = ImageDraw.Draw(tile)
            x = 26.0
            for c, step in zip(letters, wide):
                pen.text((x, 20 + h / 2), c, 255, font, "lm", stroke_width=edge)
                x += step
            tile = tile.rotate(turn, Image.Resampling.BICUBIC, expand=True)
            cx, cy = at(*where)
            corner = (round(cx - tile.width / 2), round(cy - tile.height / 2))
            layer.paste(255, corner, tile)

    for words, where, metres, turn in TITLES:
        write(words, where, metres, turn, small, 0.06, 7)
    for words, where, metres, turn in PLACES:
        write(words, where, metres, turn, body, 0.01, 5)
    for words, where, metres, turn in OUTSIDE:
        write(words, where, metres, turn, small, 0.05, 3)
    write(*RIVER, small, 0.35, 0)
    write("Ombreval", (408, 377), 27, 0, small, 0.14, 0)
    # A rose of the winds. North is down on this plan.
    draw = ImageDraw.Draw(ink)
    cx, cy = at(-385, 345)
    for k in range(16):
        a = k * np.pi / 8
        r = (62 if k % 4 == 0 else 40 if k % 2 == 0 else 24) * SIZE[0] / 2048
        tip = (cx + np.sin(a) * r, cy - np.cos(a) * r)
        for side in (-1, 1):
            b = a + side * np.pi / 16
            knee = (cx + np.sin(b) * 10, cy - np.cos(b) * 10)
            draw.polygon([(cx, cy), tip, knee], 255 if side > 0 else 90)
    draw.ellipse([cx - 27, cy - 27, cx + 27, cy + 27], outline=255, width=2)
    return [gaussian_filter(np.asarray(layer, float) / 255, blur) for layer, blur in ((ink, 0.5), (halo, 1.6))]


def parchment(rng):
    """The bare skin: blotched, darker to the edges, creased where it has been folded."""
    w, h = SIZE
    broad, middle, fine = noise(rng, 420), noise(rng, 90), noise(rng, 7)
    grain = rng.normal(size=(h, w))
    light = 1 + 0.045 * broad + 0.035 * middle + 0.018 * fine + 0.012 * grain
    y, x = np.mgrid[0:h, 0:w].astype(float)
    edge = np.minimum(np.minimum(x, w - x), np.minimum(y, h - y)) + 22 * middle + 30 * broad
    dirt = 0.34 * np.exp(-np.maximum(edge, 0) / 34) + 0.12 * np.exp(-np.maximum(edge, 0) / 150)
    for along, size in ((x, w), (y, h)):
        for part in (1 / 4, 1 / 2, 3 / 4) if size == w else (1 / 3, 2 / 3):
            off = along - size * part - 2.0 * broad
            worn = 0.7 + 0.5 * middle
            light += worn * (0.085 * np.exp(-((off + 3.2) / 3.0) ** 2) - 0.13 * np.exp(-((off - 1.0) / 2.2) ** 2))
            light -= 0.03 * np.exp(-((off / 26) ** 2))
    skin = np.array([222, 198, 150]) / 255
    warm = np.stack([1 + 0.0 * broad, 1 - 0.018 * middle, 1 - 0.055 * broad - 0.03 * middle], -1)
    # Hands have made the edges brown, not grey.
    out = skin * warm * light[..., None] * (1 - dirt[..., None] * np.array([0.72, 1.0, 1.35]))
    # Somebody has set a mug down on it, outside the walls.
    cx, cy = at(-392, -350)
    ring = np.hypot(x - cx, (y - cy) * 1.02) - 74 - 3 * middle
    stain = 0.16 * np.exp(-((ring / 4.5) ** 2)) * (0.6 + 0.5 * broad) + 0.035 * (ring < 0)
    return out * (1 - np.clip(stain, 0, 1)[..., None] * np.array([0.55, 0.85, 1.2]))


def picture(climbs):
    rng = np.random.default_rng(437)
    sheet = parchment(rng)
    drawn = plan()
    if climbs:
        over = climb()
        a = over[..., 3:]
        alpha = a + drawn[..., 3:] * (1 - a)
        colour = (over[..., :3] * a + drawn[..., :3] * drawn[..., 3:] * (1 - a)) / np.maximum(alpha, 1e-6)
        drawn = np.concatenate([colour, alpha], -1)
    # No hand draws a straight line: everything is a third of a metre off, here and there.
    h, w = drawn.shape[:2]
    y, x = np.mgrid[0:h, 0:w].astype(float)
    off = [0.9 * noise(rng, 34) + 0.6 * noise(rng, 120) for _ in range(2)]
    drawn = np.stack([map_coordinates(drawn[..., k], [y + off[0], x + off[1]], order=1) for k in range(4)], -1)
    ink, halo = lettering()
    # The wash has run a little, and lies thicker where it dried last.
    alpha = drawn[..., 3]
    pool = np.clip(alpha - gaussian_filter(alpha, 3.0), 0, 1)
    flow = 0.90 + 0.16 * noise(rng, 26) + 0.10 * noise(rng, 5)
    alpha = np.clip(alpha * flow + 0.35 * pool, 0, 1) * (1 - 0.86 * np.clip(halo, 0, 1))
    wash = drawn[..., :3]
    out = sheet * (1 - alpha[..., None]) + sheet ** 0.35 * wash * alpha[..., None]
    pen = np.clip(ink * (0.93 + 0.14 * noise(rng, 9)), 0, 1)[..., None]
    out = out * (1 - pen) + np.array(INK) / 255 * pen
    return np.uint8(np.clip(out * 255 + 0.5, 0, 255))


def ktx2(rgb):
    """RGBA8 with every smaller level, averaged in linear light."""
    w, h = rgb.shape[1], rgb.shape[0]
    linear = (rgb / 255.0) ** 2.2
    blobs = []
    while True:
        lw, lh = max(w >> len(blobs), 1), max(h >> len(blobs), 1)
        level = linear
        if blobs:
            level = np.stack(
                [np.asarray(Image.fromarray(np.float32(linear[..., k])).resize((lw, lh), Image.Resampling.BOX)) for k in range(3)],
                -1,
            )
        out = np.uint8(np.clip(level ** (1 / 2.2) * 255 + 0.5, 0, 255))
        raw = np.dstack([out, np.full(out.shape[:2], 255, np.uint8)]).tobytes()
        blobs.append((zstandard.compress(raw, 19), len(raw)))
        if lw == lh == 1:
            break
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q", 43, 1, w, h, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--png", type=Path, help="write the pictures there as png, and no textures")
    a = p.parse_args()
    for name, climbs in (("hand_map", False), ("hand_map_terraces", True)):
        made = picture(climbs)
        if a.png:
            Image.fromarray(made).save(a.png / f"{name}.png")
            continue
        data = ktx2(made)
        (ROOT / f"assets/textures/{name}.ktx2").write_bytes(data)
        print(name, f"{len(data) / 1e6:.1f} MB")
