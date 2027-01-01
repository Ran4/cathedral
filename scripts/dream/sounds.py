"""The sounds of the dream, made from noise and sines. Nothing is recorded.

    uv run --with numpy scripts/dream/sounds.py assets/sounds/dream

writes eighteen mono files of 16 bits at 32 kHz. The names are those of `Sound` in
src/dream/sounds.rs, and `wind`, which goes round."""

import sys
import wave
from pathlib import Path

import numpy as np

RATE = 32_000
rng = np.random.default_rng(1390)


def t(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def noise(seconds):
    return rng.standard_normal(int(seconds * RATE))


def band(sound, low, high, order=3):
    """Only what lies between two pitches, with soft edges."""
    spectrum = np.fft.rfft(sound)
    hz = np.fft.rfftfreq(len(sound), 1 / RATE)
    keeps = 1 / np.sqrt(1 + (low / np.maximum(hz, 1e-3)) ** (2 * order))
    keeps *= 1 / np.sqrt(1 + (hz / high) ** (2 * order))
    return np.fft.irfft(spectrum * keeps, len(sound))


def level(sound, peak=0.9):
    return sound / np.max(np.abs(sound)) * peak


def dies(seconds, half, attack=0.002):
    at = t(seconds)
    return np.minimum(at / attack, 1) * 0.5 ** (at / half)


def put(into, sound, second, loud=1.0):
    first = int(second * RATE)
    last = min(first + len(sound), len(into))
    if first < last:
        into[first:last] += sound[: last - first] * loud


def ends(sound, fade=0.03):
    n = int(fade * RATE)
    sound[-n:] *= np.linspace(1, 0, n)
    return sound


def knock(hz, half, seconds, wood=0.5):
    """Something hard on wood: a few tones that do not fit together, and the blow itself."""
    at = t(seconds)
    sound = sum(
        np.sin(2 * np.pi * hz * ratio * at + phase) * 0.5 ** (at / (half / ratio**0.7)) * part
        for ratio, part, phase in ((1, 1, 0), (1.71, 0.6, 1.1), (2.63, 0.45, 0.4), (4.1, 0.25, 2))
    )
    blow = band(noise(seconds), hz * 2, hz * 9) * 0.5 ** (at / 0.006)
    return sound * np.minimum(at / 0.001, 1) + wood * blow * 2


def claws():
    out = np.zeros(int(0.9 * RATE))
    for second, loud in ((0.02, 1), (0.055, 0.7), (0.19, 0.5), (0.31, 0.8), (0.335, 0.45), (0.52, 0.3)):
        put(out, knock(rng.uniform(900, 1500), 0.014, 0.12, 1.3), second, loud)
    scratch = band(noise(0.16), 2200, 6500) * np.hanning(int(0.16 * RATE)) * 0.12
    put(out, scratch, 0.6)
    return out


def flap(seconds, high, soft):
    """One stroke of a wing: air that is pressed away, and the feathers that rustle after it."""
    at = t(seconds)
    shape = np.sin(np.pi * np.minimum(at / (seconds * 0.72), 1)) ** soft
    low = band(noise(seconds), 60, 260) * shape * 3.0
    rustle = band(noise(seconds), 900, high) * shape**2
    flutter = 1 + 0.5 * np.sin(2 * np.pi * 47 * at)
    return low + rustle * flutter * 0.55


def leaves():
    out = np.zeros(int(1.3 * RATE))
    for n, second in enumerate((0.0, 0.17, 0.35, 0.56, 0.80)):
        put(out, flap(0.24, 3800, 1.4), second, 1.0 - 0.15 * n)
    return out


def bump():
    at = t(0.5)
    body = np.sin(2 * np.pi * (95 * at - 40 * at**2)) * 0.5 ** (at / 0.05)
    return body + band(noise(0.5), 200, 1600) * 0.5 ** (at / 0.02) * 1.5


def creak(seconds, low, high, roughness=1.0):
    """Wood that sticks and slips: small ticks close on each other, heard through a beam."""
    out = np.zeros(int(seconds * RATE))
    second = 0.0
    while second < seconds - 0.05:
        share = second / seconds
        every = 1 / (low + (high - low) * np.sin(np.pi * share) ** 0.8)
        second += every * rng.uniform(1 - 0.25 * roughness, 1 + 0.25 * roughness)
        put(out, knock(rng.uniform(310, 345), 0.02, 0.07, 0.4), second, np.sin(np.pi * share) + 0.1)
    return band(out, 180, 3200)


def tug():
    out = np.zeros(int(0.5 * RATE))
    put(out, level(creak(0.34, 38, 96)), 0.0, 0.8)
    put(out, knock(420, 0.03, 0.2, 0.8), 0.30, 0.5)
    return out


def loose():
    out = np.zeros(int(0.9 * RATE))
    put(out, knock(520, 0.05, 0.4, 1.0), 0.0, 1.0)
    put(out, flap(0.25, 2600, 1.0), 0.05, 0.25)
    put(out, knock(390, 0.05, 0.4, 0.7), 0.33, 0.5)
    put(out, knock(450, 0.04, 0.3, 0.7), 0.5, 0.25)
    return out


def slips():
    out = np.zeros(int(2.6 * RATE))
    put(out, level(creak(0.5, 60, 180)), 0.0, 0.6)
    put(out, knock(130, 0.16, 1.2, 0.8), 0.46, 1.1)
    put(out, knock(104, 0.2, 1.4, 0.6), 0.98, 0.9)
    put(out, knock(170, 0.1, 0.8, 0.6), 1.33, 0.5)
    return out


def rumble(seconds, low=24, high=120):
    return band(noise(seconds), low, high, 2)


def groans():
    """A wall that leans: stone on stone, far down, and grains that trickle after it."""
    seconds = 4.2
    at = t(seconds)
    shape = np.minimum(at / 0.7, 1) * 0.5 ** (np.maximum(at - 1.5, 0) / 0.8)
    out = level(rumble(seconds, 30, 110)) * shape
    pitch = 52 + 9 * np.sin(2 * np.pi * 0.31 * at) + 3 * np.sin(2 * np.pi * 1.7 * at)
    grinds = np.sign(np.sin(2 * np.pi * np.cumsum(pitch) / RATE)) * shape
    out += band(grinds, 50, 420) * (0.5 + 0.5 * band(noise(seconds), 2, 9) * 8) * 0.28
    for _ in range(90):
        second = rng.beta(1.6, 2.4) * seconds
        put(out, knock(rng.uniform(1300, 3600), 0.006, 0.05, 1.2), second, rng.uniform(0.01, 0.07))
    return out


def snaps():
    out = np.zeros(int(1.9 * RATE))
    put(out, level(creak(0.35, 120, 420)), 0.0, 0.35)
    for second, loud in ((0.33, 1.0), (0.345, 0.8), (0.37, 0.6), (0.42, 0.45), (0.5, 0.2)):
        crack = band(noise(0.14), 500, 7000) * 0.5 ** (t(0.14) / 0.008)
        put(out, crack, second, loud * 1.3)
    put(out, knock(88, 0.2, 1.3, 0.5), 0.34, 1.2)
    return out


def falls():
    """Twelve seconds: the wall lets go, comes down the front, strikes the square and settles."""
    seconds = 12.0
    at = t(seconds)
    swell = np.interp(at, [0, 0.3, 1.6, 2.7, 3.4, 5.0, 7.5, 12], [0, 0.5, 0.45, 1, 1, 0.5, 0.14, 0])
    out = level(rumble(seconds, 20, 95)) * swell * 1.25
    out += level(band(noise(seconds), 90, 700, 1)) * swell**1.4 * 0.55
    out += level(band(noise(seconds), 900, 5200, 1)) * swell**2.2 * 0.20
    for _ in range(330):
        second = float(np.clip(rng.normal(3.3, 1.35), 0.15, 9.5))
        hz = np.exp(rng.uniform(np.log(55), np.log(420)))
        loud = rng.uniform(0.05, 0.42) * np.interp(second, at, swell)
        put(out, knock(hz, 0.05, 0.35, 1.1), second, loud)
    for _ in range(260):
        second = float(np.clip(rng.gamma(4.0, 1.25) + 1.0, 0, 11))
        put(out, knock(rng.uniform(1200, 3900), 0.006, 0.05, 1.3), second, rng.uniform(0.01, 0.05))
    return np.tanh(out * 1.15)


def lands():
    at = t(1.3)
    body = np.sin(2 * np.pi * (62 * at - 14 * at**2)) * 0.5 ** (at / 0.11)
    out = body * 1.2 + band(noise(1.3), 70, 900) * 0.5 ** (at / 0.05) * 1.9
    for _ in range(26):
        second = 0.05 + rng.gamma(1.6, 0.16)
        put(out, knock(rng.uniform(500, 2600), 0.01, 0.06, 1.2), second, rng.uniform(0.02, 0.13))
    return out


def glass():
    """A body against leaded glass: it gives a thud and a rattle, and some panes break."""
    out = np.zeros(int(1.9 * RATE))
    at = t(0.4)
    put(out, np.sin(2 * np.pi * 118 * at) * 0.5 ** (at / 0.05) * 1.3, 0)
    for _ in range(70):
        second = 0.004 + rng.gamma(1.1, 0.13)
        hz, half = rng.uniform(1700, 7200), rng.uniform(0.02, 0.10)
        ring = t(0.5)
        tone = np.sin(2 * np.pi * hz * ring) * 0.5 ** (ring / half)
        put(out, tone, second, rng.uniform(0.03, 0.17))
    for k in range(9):
        put(out, knock(760, 0.016, 0.1, 0.7), 0.02 + 0.045 * k, 0.35 * 0.7**k)
    return out


def ground():
    at = t(0.9)
    body = np.sin(2 * np.pi * (74 * at - 30 * at**2)) * 0.5 ** (at / 0.07)
    out = body * 1.5 + band(noise(0.9), 60, 420) * 0.5 ** (at / 0.05) * 1.6
    put(out, flap(0.3, 2600, 0.8), 0.05, 0.22)
    return out


def caw():
    out = np.zeros(int(1.5 * RATE))
    for second, loud, hz in ((0.0, 1.0, 590), (0.52, 0.85, 560)):
        long = 0.36
        at = t(long)
        pitch = hz * (1 + 0.16 * np.sin(np.pi * np.minimum(at / long, 1) ** 0.7) - 0.18 * at / long)
        phase = 2 * np.pi * np.cumsum(pitch) / RATE
        voice = np.sign(np.sin(phase)) * 0.5 + np.sign(np.sin(phase * 0.5 + 0.6)) * 0.35
        voice = voice * (1 + 0.55 * np.sin(2 * np.pi * 71 * at)) + band(noise(long), 700, 4200) * 0.5
        throat = band(voice, 850, 1750, 2) + 0.55 * band(voice, 2300, 3300, 2)
        put(out, throat * np.sin(np.pi * np.minimum(at / long, 1)) ** 0.55, second, loud)
    return out


def bell():
    """One stroke, as a large bell far off hears itself: the strike, and the hum under it."""
    seconds = 7.0
    at = t(seconds)
    out = np.zeros(len(at))
    for ratio, part, half in (
        (0.5, 0.55, 2.4), (1, 1.0, 1.5), (1.19, 0.75, 1.1), (1.5, 0.35, 0.7), (2, 0.8, 0.8),
        (2.52, 0.3, 0.4), (3.01, 0.33, 0.33), (4.1, 0.22, 0.2), (5.43, 0.13, 0.13),
    ):
        for beat in (-0.35, 0.35):
            out += np.sin(2 * np.pi * (164 * ratio + beat) * at) * part * 0.5 ** (at / half)
    return out * np.minimum(at / 0.004, 1) + band(noise(seconds), 800, 4000) * 0.5 ** (at / 0.01)


def wind():
    """Eight seconds that go round: the last of it is laid over the first."""
    seconds, over = 8.0, 1.5
    long = seconds + over
    at = t(long)
    body = level(band(noise(long), 90, 520, 1))
    hiss = level(band(noise(long), 700, 3600, 1))
    gusts = 0.72 + 0.28 * level(band(noise(long), 0.12, 0.7, 2), 1)
    sound = body * gusts + hiss * gusts**3 * 0.30
    first, n = int(seconds * RATE), int(over * RATE)
    share = np.linspace(0, 1, n)
    loop = sound[:first].copy()
    loop[:n] = sound[:n] * np.sqrt(share) + sound[first : first + n] * np.sqrt(1 - share)
    return loop


def clink():
    """A coin or a spoon that touches something hard, and lies still."""
    out = np.zeros(int(0.8 * RATE))
    at = t(0.5)
    for second, loud in ((0.0, 1.0), (0.085, 0.45), (0.14, 0.2)):
        for hz, part, half in ((3120, 1.0, 0.07), (4870, 0.6, 0.045), (7350, 0.35, 0.02), (1960, 0.25, 0.03)):
            put(out, np.sin(2 * np.pi * hz * at) * part * 0.5 ** (at / half), second, loud)
        put(out, knock(900, 0.01, 0.08, 0.6), second, 0.35 * loud)
    return out


def creaks():
    """The wall settles by a hair: wood that takes the weight, a tick in the stone, and grit."""
    out = np.zeros(int(3.0 * RATE))
    put(out, level(creak(1.1, 14, 46, 1.4)), 0.0, 0.8)
    put(out, level(rumble(1.6, 34, 130)) * np.hanning(int(1.6 * RATE)), 0.2, 0.55)
    put(out, knock(240, 0.05, 0.4, 0.6), 1.12, 0.6)
    for _ in range(55):
        second = 1.15 + rng.gamma(1.7, 0.27)
        put(out, knock(rng.uniform(1700, 4300), 0.005, 0.04, 1.3), second, rng.uniform(0.02, 0.10))
    return out


SOUNDS = {
    "claws": claws, "leaves": leaves, "wing": lambda: flap(0.27, 3200, 1.3), "bump": bump, "tug": tug,
    "loose": loose, "slips": slips, "groans": groans, "snaps": snaps, "falls": falls, "lands": lands,
    "glass": glass, "ground": ground, "caw": caw, "bell": bell, "wind": wind,
    "clink": clink, "creaks": creaks,
}

if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, make in SOUNDS.items():
        sound = level(make())
        if name != "wind":
            sound = ends(sound)
        with wave.open(str(out / f"{name}.wav"), "wb") as file:
            file.setnchannels(1)
            file.setsampwidth(2)
            file.setframerate(RATE)
            file.writeframes((sound * 32_767).astype("<i2").tobytes())
        rms = 20 * np.log10(np.sqrt(np.mean(sound**2)))
        print(f"{name:7} {len(sound) / RATE:5.2f} s  rms {rms:6.1f} dB")
