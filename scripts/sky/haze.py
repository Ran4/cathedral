# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "pillow"]
# ///
"""The haze and the sky over it, reckoned as the game draws them, for whoever has no graphics card.

It follows Bevy 0.19's atmosphere, `compose_environment` in `src/weather/render.rs` and the tone
curve of the camera (ACES). There are no clouds, no houses and no bloom in it, and no moon: it holds
from five in the morning until nine in the evening. Beside a picture of the game at 19:51 the haze
was one step of 255 off on average, and four at most. Change the numbers here with those there.

    uv run scripts/sky/haze.py --hour 12.1 --yaw 90 --pitch -10 --at 0.5,0.40 --at 0.5,0.27
    uv run scripts/sky/haze.py --hour 20.08 --yaw 90 --pitch -24 --picture /tmp/haze.png

`--at` is a place in the picture, in shares of its breadth and height. Of the two colours the first
is that of `CATHEDRAL_DARK_HAZE=1`.
"""

import argparse
from math import pi, tau

import numpy as np

# The haze by day, and the gold in it after sunset: FAIR_HAZE, fair_day, GOLD_SPREADS_DEG, GOLD_THINS.
FAIR_HAZE, FAIR_SUN, FAIR_CLOUD = 1.44, (0.29, 0.62), (0.16, 0.48)
GOLD_SPREADS_DEG, GOLD_THINS = 1.5, 0.2

GROUND, TOP = 6_360_000.0, 6_460_000.0
RAYLEIGH = np.array([5.802e-6, 13.558e-6, 33.1e-6])
MIE_TAKES, MIE_LENDS = 3.996e-6, 0.444e-6
OZONE = np.array([0.650e-6, 1.881e-6, 0.085e-6])
RAW_SUNLIGHT = 130_000.0
EXPOSURE = 1 / (2**12.8 * 1.2)
UP = np.array([0.0, 1.0, 0.0])


def smoothstep(v):
    t = np.clip(v, 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (b - a) * t


def linear(c):
    c = np.asarray(c, float)
    return np.where(c <= 0.04045, c / 12.92, ((np.maximum(c, 0) + 0.055) / 1.055) ** 2.4)


def coded(c):
    c = np.asarray(c, float)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.maximum(c, 1e-12) ** (1 / 2.4) - 0.055)


def luminance(c):
    return np.asarray(c) @ np.array([0.2126, 0.7152, 0.0722])


def screen(c):
    """The colour of the picture, 0 to 255, of this light."""
    into = np.array([[0.59719, 0.35458, 0.04823], [0.076, 0.90834, 0.01566], [0.0284, 0.13383, 0.83777]])
    out = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = np.asarray(c) @ into.T
    v = (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081)
    return 255 * coded(np.clip(v @ out.T, 0, 1))


# --- Bevy's atmosphere


def medium(r):
    """What scatters by the gas, how much dust there is, and what the ozone takes."""
    h = np.clip((r - GROUND) / (TOP - GROUND), 0, 1)
    falls = lambda s: (np.exp(-h / s) - np.exp(-1 / s)) / (1 - np.exp(-1 / s))
    ozone = np.maximum(0, 1 - np.abs(1 - h - 0.75) / 0.15)
    return falls(8 / 60)[..., None] * RAYLEIGH, falls(1.2 / 60)[..., None], ozone[..., None] * OZONE


def hits(r, mu):
    return (mu < 0) & (r * r * (mu * mu - 1) + GROUND**2 >= 0)


def reach(r, mu):
    """How far one sees in this direction, to the ground or out of the air."""
    out = -r * mu + np.sqrt(np.maximum(r * r * (mu * mu - 1) + TOP**2, 0))
    down = -r * mu - np.sqrt(np.maximum(r * r * (mu * mu - 1) + GROUND**2, 0))
    return np.maximum(np.where(hits(r, mu), down, out), 0)


def transmittance(r, mu, n=40):
    t = reach(r, mu)[..., None] * (np.arange(n) + 0.3) / n
    dt = np.diff(np.concatenate([0 * t[..., :1], t], -1), axis=-1)
    gas, dust, ozone = medium(np.sqrt(t * t + 2 * (r * mu)[..., None] * t + (r * r)[..., None]))
    return np.exp(-((gas + ozone + dust * (MIE_TAKES + MIE_LENDS)) * dt[..., None]).sum(-2))


def between(table, x, y):
    i, j = (np.clip(v.astype(int), 0, n - 2) for v, n in zip((x, y), table.shape))
    a, b = (x - i)[..., None], (y - j)[..., None]
    low, high = (table[i, k] * (1 - a) + table[i + 1, k] * a for k in (j, j + 1))
    return low * (1 - b) + high * b


HEIGHTS = np.linspace(0, 1, 64) ** 2 * (TOP - GROUND)
SLOPES = np.concatenate([np.linspace(-1, -0.26, 10), np.linspace(-0.25, 0.25, 401), np.linspace(0.26, 1, 75)])
_r, _mu = np.meshgrid(GROUND + HEIGHTS + 1, SLOPES, indexing="ij")
TO_THE_SUN = transmittance(_r, _mu) * ~hits(_r, _mu)[..., None]


def to_the_sun(r, mu):
    x = np.interp(r - GROUND, HEIGHTS, np.arange(len(HEIGHTS)))
    return between(TO_THE_SUN, x, np.interp(mu, SLOPES, np.arange(len(SLOPES))))


def scattered_often(n=32, steps=20):
    """The light that has been scattered more than once, by height and by how high the sun is."""
    s = (0.5 + np.arange(64)[:, None] * np.array([1.3247179572447460, 1.7548776662466927])) % 1
    z = 2 * s[:, 0] - 1
    flat = np.sqrt(1 - z * z)
    ways = np.stack([flat * np.cos(tau * s[:, 1]), flat * np.sin(tau * s[:, 1]), z], -1)
    table = np.zeros((n, n, 3))
    for i, height in enumerate(np.linspace(0, 1, n) * (TOP - GROUND)):
        r = np.full(64, GROUND + max(height, 1))
        far, ground = reach(r, ways[:, 1]), hits(r, ways[:, 1])
        dt = (far / steps)[:, None]
        for j, up in enumerate(np.linspace(-1, 1, n)):
            sun = np.array([0, up, -1]) / np.hypot(up, 1)
            left, once, again = np.ones((64, 3)), np.zeros((64, 3)), np.zeros((64, 3))
            for k in range(steps):
                at = UP * r[:, None] + ways * dt * (k + 0.5)
                there = np.linalg.norm(at, axis=1)
                gas, dust, ozone = medium(there)
                lends = gas + dust * MIE_LENDS
                takes = np.maximum(lends + ozone + dust * MIE_TAKES, 1e-12)
                through = np.exp(-takes * dt)
                again += left * lends * (1 - through) / takes
                once += left * lends * to_the_sun(there, at @ sun / there) / (4 * pi) * (1 - through) / takes
                left = left * through
            at = UP * r[:, None] + ways * far[:, None]
            up_there = at @ sun / np.linalg.norm(at, axis=1)
            below = to_the_sun(np.full(64, GROUND + 1), up_there) * np.maximum(up_there, 0)[:, None]
            once += ground[:, None] * left * below * 0.3
            table[i, j] = once.mean(0) / (1 - again.mean(0))
    return table


OFTEN = scattered_often()


def air(ways, sun, light, eye, to=None):
    """What the air adds in these directions, at the exposure of the camera, and what it lets through."""
    r, mu = np.full(ways.shape[:-1], GROUND + eye), ways[..., 1]
    far, n = (reach(r, mu), 16) if to is None else (np.minimum(reach(r, mu), to), 32)
    beside = ways @ sun
    by_gas = 3 / (16 * pi) * (1 + beside**2)[..., None]
    by_dust = (1 - 0.8**2) / (4 * pi * (1 + 0.8**2 - 1.6 * beside) ** 1.5)[..., None]
    added, left, before = np.zeros(ways.shape), np.ones(ways.shape), 0
    for k in range(n):
        t = far * (k + 0.3) / n
        dt, before = (t - before)[..., None], t
        at = UP * r[..., None] + ways * t[..., None]
        there = np.linalg.norm(at, axis=-1)
        up = at @ sun / there
        gas, dust, ozone = medium(there)
        lends = gas + dust * MIE_LENDS
        takes = np.maximum(lends + ozone + dust * MIE_TAKES, 1e-12)
        often = between(OFTEN, (there - GROUND) / (TOP - GROUND) * 31, (up * 0.5 + 0.5) * 31)
        shone = light * (to_the_sun(there, up) * (gas * by_gas + dust * MIE_LENDS * by_dust) + often * lends)
        through = np.exp(-takes * dt)
        added += left * shone * (1 - through) / takes
        left = left * through
    if to is None:
        at = UP * r[..., None] + ways * far[..., None]
        up = at @ sun / np.linalg.norm(at, axis=-1)
        below = to_the_sun(0 * up + GROUND + 1, up) * np.maximum(up, 0)[..., None] * light
        added += hits(r, mu)[..., None] * left * 0.3 / pi * below
    return added * EXPOSURE, left


# --- src/weather/render.rs


def compose(hour, cloud=0.06, dark_haze=False, fair_haze=FAIR_HAZE):
    lat, decl, turn = np.radians(48.0), np.radians(23.44), (hour / 24 - 0.5) * tau
    up = np.sin(lat) * np.sin(decl) + np.cos(lat) * np.cos(decl) * np.cos(turn)
    south = (np.sin(lat) * up - np.sin(decl)) / np.cos(lat)
    sun = np.array([-np.cos(decl) * np.sin(turn), max(up, -0.15), south])
    sun = sun / np.linalg.norm(sun) * 500 - np.array([0, 0, 40.0])
    sun /= np.linalg.norm(sun)
    lit = np.interp(hour, [5, 6.5, 17, 21], [0, 1, 1, 0])
    night, far = 1 - smoothstep(lit / 0.4), min(lit / 0.75, 1)
    color = linear(1 - np.array([0.18, 0.12, 0.03]) * cloud)
    lux = RAW_SUNLIGHT * lit * max(1 - cloud * 0.88, 0.025)
    key = color * lux / RAW_SUNLIGHT
    rise = lambda a, b: smoothstep((hour - a) / (b - a))
    dusk = rise(3.75, 5.25) - rise(6, 8) + rise(17, 19) - rise(20.75, 22)
    glow = max(dusk, 0.2) * (1 - cloud * 0.4)
    night_sky = linear([0.13 + glow * 0.11, 0.17 + glow * 0.16, 0.24 + glow * 0.29 - cloud * 0.04])
    by_day = np.array([0.67, 0.75, 0.79]) - np.array([0.13, 0.13, 0.11]) * cloud
    haze = linear(mix(np.array([0.15, 0.19, 0.24 - cloud * 0.03]), by_day, far))
    closed = smoothstep((cloud - 0.6) / 0.35)
    dark = smoothstep((night - 0.1) / 0.7) * (1 - closed)
    step = lambda share: np.round(share * 32) / 32
    gold = step(smoothstep((0.5 - sun[1]) / 0.4))
    shining = smoothstep((sun[1] + 0.15) / 0.15) * smoothstep(lit / 0.2)
    shining = step((1 - smoothstep((cloud - 0.34) / 0.28)) * (1 - closed) * shining)
    warm = haze * mix(np.ones(3), np.array([1.12, 0.98, 0.91]), gold * gold * shining)
    warm *= luminance(haze) / luminance(warm)
    haze = linear(mix(coded(warm), coded(night_sky * 0.8), dark))
    risen = smoothstep((sun[1] - 0.1) / 0.04) * (1 - smoothstep((lit - 0.07) / 0.45))
    haze = haze + np.array([0.83, 0.72, 0.29]) * min(luminance(key), 0.07) * risen
    fair = smoothstep((sun[1] - FAIR_SUN[0]) / (FAIR_SUN[1] - FAIR_SUN[0]))
    fair *= 1 - smoothstep((cloud - FAIR_CLOUD[0]) / (FAIR_CLOUD[1] - FAIR_CLOUD[0]))
    spread = smoothstep(-np.degrees(np.arcsin(sun[1])) / GOLD_SPREADS_DEG)
    if dark_haze:
        fair = spread = 0
    haze = haze * (1 + (fair_haze - 1) * step(fair * (1 - closed)))
    toward = np.array([0.92, 0.82 - 0.16 * gold, 0.68 - 0.30 * gold, 0.24 * (1 - cloud)])
    toward = mix(toward, np.array([0.59, 0.73, 0.95, 0.035 * (1 - cloud)]), night)
    lent = np.exp(-np.array([0.214, 0.379, 0.601]) / (max(step(sun[1]), 0) + 0.07))
    lent = key * np.array([0.042, 0.109, 0.291]) * lent
    return {
        "sun": sun, "light": color * lux, "lit": lit, "dark": dark, "shining": shining, "haze": haze,
        "night_sky": night_sky, "exponent": 20 - 11 * gold - 4 * spread, "air_share": 0.082 * (1 - dark),
        "gold": linear(toward[:3]) * toward[3] * (1 - GOLD_THINS * spread),
        "air": (haze * (0.082 - np.array([0.023, 0.040, 0.082])) + lent) / 0.082,
        "glow": mix(np.array([1, 0.93, 0.8]), np.array([1, 0.56, 0.18]), gold) * (0.25 + 0.75 * gold),
    }  # fmt: skip


LOW = [-8, -0.15, 0, 1, 2.2, 3.6, 5.2, 7, 9, 11.2, 14, 90]
EDGE = [-8, -0.15, 0, 0.8, 1.6, 2.6, 3.7, 5, 6.4, 8, 10, 90]
LAND = [-8, -0.15, 0, 0.5, 1.1, 1.8, 2.6, 3.5, 4.5, 5.6, 7, 90]
DARK = [-0.15, 0, 3, 7, 12, 18, 26, 36]
BESIDE = np.array([0, 0.7, 1.5, 2.5, 4, 7, 11, 16, 22, 30, 40, 54])


def in_the_haze(o, ways):
    """The haze with the gold of the sun in it, as Bevy's fog has it."""
    toward = np.maximum(ways @ o["sun"], 0) ** o["exponent"]
    return o["haze"] + toward[..., None] * o["light"] * EXPOSURE * o["gold"]


def seen(o, ways, eye=85.0):
    """The sky, and the haze where the land is farther off than the domes."""
    up = np.degrees(np.arcsin(ways[..., 1]))
    beside = np.degrees(np.arccos(np.clip(ways @ o["sun"], -1, 1)))
    dome = lambda rows: np.interp(up, rows, np.append(1 - smoothstep(np.array(rows[:11]) / rows[10]), 0))
    sheen = lambda b: sum(light * np.exp(-b / reach) for light, reach in [(3, 1.5), (0.9, 6), (0.4, 18)])
    fog, dark, shining = in_the_haze(o, ways), o["dark"], o["shining"]
    view = air(ways, o["sun"], o["light"], eye)[0]
    blue = np.interp(up, DARK, np.append(0, 1 - smoothstep(np.array(DARK[1:]) / 36)))
    view = view + o["night_sky"] * (dark * blue)[..., None]
    view = mix(view, fog, ((1 - dark) * dome(LOW))[..., None])
    view = mix(view, fog, (min(6 * dark, 1) * dome(EDGE))[..., None])
    glow = np.interp(beside, BESIDE, sheen(BESIDE) - sheen(54.0), right=0)
    view = view + o["glow"] * (glow * shining)[..., None]
    view = mix(view, fog, (min(32 * shining, 1) * dome(LAND))[..., None])
    return mix(view, o["air"], (o["air_share"] * dome(LOW))[..., None])


def rays(yaw, pitch, x, y, wide=16 / 9):
    """The directions of these places in a picture, x and y in shares of it, as `tp` turns the view."""
    x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
    half, yaw, pitch = np.tan(np.radians(35)), np.radians(yaw), np.radians(pitch)
    ahead = np.array([-np.sin(yaw) * np.cos(pitch), np.sin(pitch), -np.cos(yaw) * np.cos(pitch)])
    right = np.array([np.cos(yaw), 0, -np.sin(yaw)])
    ways = ahead + ((2 * x - 1) * wide * half)[..., None] * right
    ways = ways + ((1 - 2 * y) * half)[..., None] * np.cross(right, ahead)
    return ways / np.linalg.norm(ways, axis=-1, keepdims=True)


def picture(o, yaw, pitch, eye=85.0, sight=700.0, size=(640, 360)):
    """The view with a plain of brown squares, 16 m broad, for the roofs under the eye."""
    x, y = np.meshgrid((np.arange(size[0]) + 0.5) / size[0], (np.arange(size[1]) + 0.5) / size[1])
    ways = rays(yaw, pitch, x, y)
    far = np.where(ways[..., 1] < -1e-3, eye / np.maximum(-ways[..., 1], 1e-3), 1e5)
    square = np.floor(ways[..., 0] * far / 16) * 7 + np.floor(ways[..., 2] * far / 13) * 5
    roof = linear(np.array([0.36, 0.30, 0.26])) * (0.1 + 1.3 * o["lit"] * max(o["sun"][1] + 0.3, 0.2))
    roof = roof * (0.7 + 0.2 * (square % 4))[..., None]
    left = np.exp(np.log(0.05) * (far / sight) ** 2)[..., None]
    added, through = air(ways, o["sun"], o["light"], eye, np.minimum(far, 2300))
    land = mix(in_the_haze(o, ways), roof, left) * through + added
    return np.uint8(screen(np.where((far < 2300)[..., None], land, seen(o, ways, eye))) + 0.5)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--hour", type=float, default=12.1)
    p.add_argument("--yaw", type=float, default=90)
    p.add_argument("--pitch", type=float, default=-10)
    p.add_argument("--cloud", type=float, default=0.06, help="0.06 is `weather clear`, 0.48 `weather broken_cloud`")
    p.add_argument("--eye", type=float, default=85, help="metres over the land, 85 on the towers of the climbing city")
    p.add_argument("--fair-haze", type=float, default=FAIR_HAZE, help="try another FAIR_HAZE")
    p.add_argument("--at", action="append", default=[], metavar="X,Y")
    p.add_argument("--picture", help="write both beside each other there")
    a = p.parse_args()
    both = [compose(a.hour, a.cloud, True), compose(a.hour, a.cloud, False, a.fair_haze)]
    for place in a.at or ["0.5,0.4"]:
        ways = rays(a.yaw, a.pitch, *map(float, place.split(",")))[None]
        before, after = (screen(seen(o, ways, a.eye))[0].round().astype(int).tolist() for o in both)
        print(place, *before, "->", *after)
    if a.picture:
        from PIL import Image

        Image.fromarray(np.hstack([picture(o, a.yaw, a.pitch, a.eye) for o in both])).save(a.picture)
