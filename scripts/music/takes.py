"""Cuts notes and strokes out of the takes of ElevenLabs and packs them for `crates/cathedral-music`.

    python3 -m venv /tmp/v && /tmp/v/bin/pip install numpy scipy soundfile
    /tmp/v/bin/python scripts/music/takes.py [INSTRUMENT…]

Reads `assets/takes/*.mp3` in the crate (`git lfs pull --include="crates/cathedral-music/assets/takes/*"`) and writes
`assets/*.notes`. `assets/SOURCES.md` says how each take was asked for. The game reads only the packs.

A pack, little-endian: `NOTES001`, u16 count, and for each sound u8 midi, u8 kind (see `PACKS`), i16 how far it is off
`midi` in hundredths of a semitone, u32 samples, u32 from and u32 to of a stretch that can go round and round (0 and 0:
none), u16 points, the points (i8, two hundredths of a semitone each, every 10 ms, against that same mean), the samples
(i16, mono, 32 kHz). What is held begins 60 ms before the bow, the breath or the wheel takes hold, and the rest at once.
"""

import struct
import sys
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, fftconvolve, firwin2, resample_poly, sosfiltfilt

SR = 44_100
RATE = 32_000
LEAD = 0.060
ASSETS = Path(__file__).resolve().parents[2] / "crates/cathedral-music/assets"

# What is held: midi, take, from and to in seconds, kind. A kind of 1 is a drone. The ones of a pitch take turns.
HELD = {
    "fiddle": [
        (50, "fiddle_d3", 9.25, 11.30), (55, "fiddle_g3", 0.30, 2.60), (59, "fiddle_b3_2", 0.20, 3.60),
        (59, "fiddle_b3_1", 0.20, 3.60), (62, "fiddle_d4_1", 0.08, 3.30), (62, "fiddle_d4_2", 0.08, 3.30),
        (64, "fiddle_e4_1", 0.60, 2.90), (64, "fiddle_e4_2", 0.10, 3.40), (67, "fiddle_g4_1", 0.20, 3.60),
        (67, "fiddle_g4_2", 0.46, 3.30), (67, "fiddle_g4_3", 5.20, 9.60), (69, "fiddle_high", 3.74, 4.38),
        (69, "fiddle_high", 10.22, 10.64), (71, "fiddle_high", 5.08, 5.52), (71, "fiddle_high", 9.24, 10.14),
        (73, "fiddle_high", 5.62, 6.34), (73, "fiddle_high", 8.56, 9.16), (76, "fiddle_high", 6.42, 7.74),
    ],
    "pipe": [
        (69, "pipe_a4", 0.85, 3.40), (74, "pipe_d5_1", 0.00, 3.40), (74, "pipe_d5_2", 0.00, 3.40),
        (80, "pipe_g5", 0.00, 8.00), (81, "pipe_a5_1", 0.00, 3.40), (81, "pipe_a5_2", 0.00, 3.40),
        (86, "pipe_d6_1", 0.00, 3.40), (86, "pipe_d6_2", 0.00, 3.40), (91, "pipe_g6", 0.00, 8.00),
    ],
    "wheel": [
        (60, "wheel_c4", 0.60, 3.30), (67, "wheel_g4", 0.55, 3.30), (69, "wheel_a4_1", 0.55, 2.70),
        (69, "wheel_a4_2", 0.30, 4.20), (74, "wheel_d5", 0.45, 3.05), (81, "wheel_a5", 0.35, 4.10),
        (40, "drone_e2", 0.55, 2.00, 1), (47, "drone_b2", 1.00, 3.50, 1), (50, "drone_d3", 3.40, 8.00, 1),
        (52, "drone_e3", 0.90, 3.90, 1),
    ],
}  # fmt: skip
# What is struck or plucked and dies away: midi (0 where it has none), take, from, seconds, kind.
STRUCK = {
    "gittern": [
        (50, "gittern_d3", 0.0, 1.9), (59, "gittern_b3", 0.006, 1.9), (62, "gittern_d4_1", 0.0, 1.9),
        (62, "gittern_d4_2", 0.0, 1.9), (65, "gittern_f4", 0.0, 1.9), (67, "gittern_g4_1", 0.0, 1.9),
        (67, "gittern_g4_2", 0.0, 1.9), (69, "gittern_a4", 0.0, 1.9), (76, "gittern_e5", 0.0, 1.5),
    ],
    # Hard ones, then soft ones as kind 1.
    "tabor": [
        (0, "tabor_hard_1", 0.0, 0.6), (0, "tabor_hard_2", 0.0, 0.6), (0, "tabor_soft_1", 0.0, 0.45, 1),
        (0, "tabor_soft_2", 0.0, 0.45, 1), (0, "tabor_soft_3", 0.0, 0.45, 1),
    ],
    "timbrel": [
        (0, "timbrel_2", 0.400, 0.35), (0, "timbrel_2", 5.780, 0.35), (0, "timbrel_2", 6.736, 0.35),
        (0, "timbrel_1", 6.866, 0.35),
    ],
    # One pair of hands, then another as kind 1. The loudest of a clap is at 10 ms.
    "claps": [
        (0, "clap_1", 1.25, 0.25), (0, "clap_1", 2.29, 0.25), (0, "clap_1", 3.36, 0.25), (0, "clap_1", 7.39, 0.25),
        (0, "clap_2", 1.68, 0.25, 1), (0, "clap_2", 2.55, 0.25, 1), (0, "clap_2", 3.43, 0.25, 1),
        (0, "clap_2", 4.34, 0.25, 1), (0, "clap_2", 6.89, 0.25, 1),
    ],
    "applause": [(0, "applause_room", 0.0, 6.6), (0, "applause_square", 0.3, 4.6, 1)],
}  # fmt: skip


def take(name):
    path = ASSETS / f"takes/{name}.mp3"
    if path.stat().st_size < 1000:
        sys.exit(f"{path} is only a pointer: git lfs pull")
    x, rate = sf.read(path)
    assert rate == SR, (name, rate)
    return sosfiltfilt(butter(2, 70, "hp", fs=SR, output="sos"), x.mean(1) if x.ndim > 1 else x)


def ease(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def strength(x, ms):
    k = np.hanning(int(SR * ms / 1000))
    return np.sqrt(np.maximum(fftconvolve(x * x, k / k.sum(), "same"), 1e-14))


def pitches(x, midi):
    """Semitones from `midi` every 10 ms, and whether it can be trusted (the YIN method)."""
    f = 440 * 2 ** ((midi - 69) / 12)
    low, high, hop = f / 2 ** (1.5 / 12), f * 2 ** (1.5 / 12), SR // 100
    top, bottom = int(SR / low) + 2, int(SR / high) - 1
    window = max(int(0.03 * SR), 2 * top)
    out = []
    for s in range(0, len(x) - window - top, hop):
        d = np.array([np.sum((x[s : s + window] - x[s + lag : s + lag + window]) ** 2) for lag in range(1, top + 1)])
        d = d * np.arange(1, top + 1) / (np.cumsum(d) + 1e-12)
        k = bottom + int(np.argmin(d[bottom - 1 : top - 1]))
        a, b, c = d[k - 2], d[k - 1], d[min(k, top - 1)]
        bend = a - 2 * b + c
        lag = k + (0.5 * (a - c) / bend if abs(bend) > 1e-9 else 0)
        out.append((69 + 12 * np.log2(SR / lag / 440) - midi, b, (s + (window + lag) / 2) / SR) if lag > 0 else (0, 1, 0))
    return np.array(out).reshape(-1, 3)


def held(x, midi, most):
    """One note that goes on for as long as somebody wants it."""
    track = pitches(x, midi)
    sure = track[track[:, 1] < 0.3]
    assert len(sure) >= 8, "no pitch"
    mean = float(np.median(sure[:, 0]))
    loud = strength(x, 12)
    steady = np.median(strength(x, 50))
    hold = int(np.argmax(loud > 0.5 * steady))
    first = hold - int(LEAD * SR)
    when = sure[:, 2]
    if first < 0:
        x, when, first = np.r_[np.zeros(-first), x], when - first / SR, 0
    y = x[first:] / steady
    t = np.arange(len(y)) / SR - 0.015
    # It is to be there at once, and not to swell each time it comes round.
    even = np.clip(0.95 / np.maximum(strength(y, 50), 0.15), 0.35, 2.5)
    y = y * (1 + (even - 1) * ease((t - 0.015) / 0.05))
    seconds = min(most, len(y) / SR - 0.02)
    points = np.interp(np.arange(int(seconds * 100) + 1) * 0.01 + first / SR, when, sure[:, 0]) - mean
    y = resample_poly(y, 320, 441)[: int(seconds * RATE)]
    y[:160] *= ease(np.arange(160) / 160)
    return y, mean, np.clip(points, -0.6, 0.6), go_round(y)


def go_round(y):
    """Joins the end to a place in the middle that looks the same. What is too short for that has no such place."""
    window, end = int(0.045 * RATE), len(y)
    early, late = int(0.28 * RATE), min(int(1.00 * RATE), end - int(0.60 * RATE))
    if late - early < int(0.1 * RATE):
        return 0, 0
    tail = y[end - window :]
    spots = range(early, late)
    alike = [np.dot(tail, y[s - window : s]) / np.linalg.norm(y[s - window : s]) for s in spots]
    start = spots[int(np.argmax(alike))]
    print(f"  round {start / RATE:.2f} to {end / RATE:.2f} s, alike {max(alike) / np.linalg.norm(tail):.2f}", end="")
    fade = ease(np.arange(window) / window)
    y[end - window :] = tail * (1 - fade) + y[start - window : start] * fade
    return start, end


def struck(x, midi, seconds, dull=0.0):
    """One that dies away by itself. What is over 2500 Hz in it is gone `dull` seconds after the beginning, for some
    of the takes ring there as no gut and no skin does."""
    y = x[: int(seconds * SR)].copy()
    if dull:
        low = sosfiltfilt(butter(4, 2500, fs=SR, output="sos"), y)
        y = low + (y - low) * ease(1.6 - 1.6 * np.arange(len(y)) / SR / dull)
    mean = 0.0
    if midi:
        # A string sounds a little high while it is loud, and that is where it is heard.
        track = pitches(y[: int(0.35 * SR)], midi)
        mean = float(np.median(track[track[:, 1] < 0.3, 0]))
    y *= ease((len(y) - np.arange(len(y))) / (0.15 * SR))
    y = resample_poly(y, 320, 441)
    y[:32] *= ease(np.arange(32) / 32)
    y /= np.sqrt(np.mean(y[: int(0.25 * RATE)] ** 2))
    return y * min(1, 6.2 / abs(y).max()), mean


BANDS = 250 * 2 ** (np.arange(0, 11) / 2)


def colour(y):
    """How strong it is from half an octave to the next, in dB."""
    part = y[: int(0.5 * RATE)] if len(y) > RATE // 2 else y
    power = np.abs(np.fft.rfft(part * np.hanning(len(part)), 1 << 16)) ** 2
    f = np.fft.rfftfreq(1 << 16, 1 / RATE)
    level = [power[(f >= b / 1.414) & (f < b * 1.414)].sum() for b in BANDS]
    return 10 * np.log10(np.array(level) / power.sum() + 1e-7)


def of_one_kind(sounds, most):
    """Every take is another instrument. Brings what is duller than the brighter of them nearer to those."""
    colours = np.array([colour(s[2]) for s in sounds])
    bright = np.percentile(colours, 70, axis=0)
    for s, own in zip(sounds, colours, strict=True):
        lowest = 440 * 2 ** ((s[0] - 69) / 12)
        gain = np.clip(0.8 * (bright - own), -most, most) * (BANDS > 1.3 * lowest)
        f = np.r_[0, BANDS, RATE / 2] / (RATE / 2)
        fir = firwin2(513, f, 10 ** (np.r_[gain[0], gain, gain[-1]] / 20))
        before = np.sqrt(np.mean(s[2] ** 2))
        y = fftconvolve(s[2], fir, "same")
        s[2] = y * before / np.sqrt(np.mean(y**2))


def pack(name, sounds):
    data = b"NOTES001" + struct.pack("<H", len(sounds))
    for midi, kind, y, mean, points, (a, b) in sounds:
        points = np.clip(np.round(np.asarray(points) * 50), -127, 127).astype("<i1")
        full = np.round(y * 0.16 * 32767)
        clipped = np.mean(abs(full) > 32767)
        assert clipped < 0.002, (name, midi, clipped)
        samples = np.clip(full, -32767, 32767).astype("<i2")
        data += struct.pack("<BBhIIIH", midi, kind, round(mean * 100), len(samples), a, b, len(points))
        data += points.tobytes() + samples.tobytes()
    (ASSETS / f"{name}.notes").write_bytes(data)
    print(f"{name}: {len(sounds)} sounds, {len(data) / 1e6:.2f} MB\n")


def main():
    wanted = sys.argv[1:] or [*HELD, *STRUCK]
    for name in wanted:
        sounds = []
        for midi, source, a, b, *kind in HELD.get(name, []) + STRUCK.get(name, []):
            print(f"  {midi} {source}", end="")
            x = take(source)
            if name in HELD:
                sound = held(x[int(a * SR) : int(b * SR)], midi, 2.0 if kind else 1.5)
            else:
                if name == "claps":
                    a += np.argmax(strength(x[int(a * SR) : int((a + 0.16) * SR)], 8)) / SR - 0.010
                dull = 0.20 if name == "gittern" else 0.03 if name == "tabor" and kind else 0.0
                sound = (*struck(x[int(a * SR) :], midi, b, dull), [], (0, 0))
            sounds.append([midi, (kind or [0])[0], *sound])
            print(f"  {len(sound[0]) / RATE:.2f} s, {sound[1] * 100:+.0f} cents, top {abs(sound[0]).max():.1f}")
        if name in ("fiddle", "gittern"):
            of_one_kind(sounds, 9.0)
        elif name == "wheel":
            of_one_kind(sounds[:6], 12.0)
        pack(name, sounds)


if __name__ == "__main__":
    main()
