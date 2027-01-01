"""Cuts bow strokes of real violins out of free recordings and packs them for `crates/cathedral-music`.

    python3 -m venv /tmp/v && /tmp/v/bin/pip install numpy scipy soundfile
    /tmp/v/bin/python scripts/music/strokes.py CACHE

Fetches the recordings into the directory CACHE, unless they are there, and writes `assets/learner.strokes` and
`assets/fiddler.strokes` in the crate. Nothing of the recordings is kept but the strokes below.

Sources, and what their own pages said of the licence on 2027-01-01:

- learner: BigSoundBank 1559 to 1562, "Violin exercise, beginner", by Joseph Sardin. "CC0 (public domain): Free and
  royalty-free". A beginner's scales on a quarter-size violin. https://bigsoundbank.com/violin-exercise-beginner-1-s1561.html
- fiddler: University of Iowa Musical Instrument Samples, violin 2012, recorded without an echo. "may be downloaded and
  used for any projects, without restrictions". https://theremin.music.uiowa.edu/MISviolin2012.html

The file, little-endian: `STROKES1`, u16 count, and for each stroke u8 midi, u8 kind (0 a stroke, 1 a leap that lands
sharp, 2 one that lands flat), i16 how far it is off `midi` in hundredths of a semitone, u32 samples, u32 from and u32 to
of a stretch that can go round and round (0 and 0: none), u16 points, the points (i8, two hundredths of a semitone each,
every 10 ms, against that same mean), the samples (i16, mono, 32 kHz). Each stroke takes hold of the string at 60 ms.
"""

import struct
import sys
import urllib.parse
import urllib.request
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, fftconvolve, resample_poly, sosfiltfilt

SR = 44_100
RATE = 32_000
LEAD = 0.060
OUT = Path(__file__).resolve().parents[2] / "crates/cathedral-music/assets"
BSB = "https://bigsoundbank.com/UPLOAD/flac/"
IOWA = "https://theremin.music.uiowa.edu/sound files/MIS/Strings/violin2012/Violin.arco."

# midi, recording, from and to in seconds. What is earlier in the list of a pitch is steadier.
LEARNER = [
    (57, "1562", 1.84, 3.46), (57, "1561", 45.75, 47.37), (60, "1562", 4.89, 6.48), (60, "1561", 42.70, 44.21),
    (62, "1561", 41.21, 42.70), (62, "1562", 51.96, 53.43), (62, "1561", 6.99, 8.35), (64, "1562", 16.63, 18.11),
    (64, "1561", 39.67, 41.21), (66, "1561", 9.89, 11.43), (66, "1562", 18.11, 19.62), (67, "1561", 11.43, 12.95),
    (67, "1562", 19.62, 21.20), (69, "1562", 21.20, 22.72), (69, "1561", 35.40, 36.81), (69, "1561", 12.95, 14.57),
    (71, "1562", 44.40, 45.90), (71, "1561", 14.57, 16.10), (72, "1561", 16.10, 17.67), (72, "1562", 43.76, 44.40),
    (74, "1561", 17.67, 19.13), (74, "1562", 41.63, 42.91),
]  # fmt: skip
# Two of the beginner's own failed leaps, each with the pitch that it lands on.
SLIPS = [(1, 75.5, "1562", 39.69, 40.62), (2, 73.35, "1562", 37.29, 38.05)]
FIDDLER = [
    (55, "mf.sulG.G3B3", 0.0, 5.6), (57, "mf.sulG.G3B3", 12.52, 18.2), (59, "mf.sulG.G3B3", 25.76, 31.4),
    (60, "mf.sulG.C4B5", 0.30, 6.5), (62, "mf.sulD.D4B4", 0.0, 5.9), (62, "pp.sulD.D4B4", 0.0, 6.3),
    (64, "mf.sulD.D4B4", 12.65, 18.1), (64, "pp.sulD.D4B4", 14.34, 20.8), (65, "mf.sulD.D4B4", 18.98, 22.6),
    (67, "mf.sulD.D4B4", 32.71, 38.4), (67, "pp.sulD.D4B4", 35.5, 41.9), (69, "mf.sulA.A4B4", 0.0, 5.4),
    (69, "mf.sulD.D4B4", 46.6, 52.9), (71, "mf.sulA.A4B4", 18.24, 23.9), (71, "pp.sulA.A4B5", 16.2, 23.0),
    (72, "mf.sulA.C5B5", 0.39, 6.5), (74, "mf.sulA.C5B5", 18.33, 23.5), (74, "pp.sulA.A4B5", 41.06, 48.0),
    (76, "mf.sulA.C5B5", 35.65, 40.3), (79, "mf.sulA.C5B5", 61.68, 66.5),
]  # fmt: skip


def fetch(cache, name):
    learner = name.startswith("15")
    path = cache / (f"{name}.flac" if learner else f"Violin.arco.{name}.aif")
    if not path.exists():
        string, span = name.split(".")[1:] if not learner else ("", "")
        loud = name.split(".")[0]
        url = BSB + path.name if learner else f"{IOWA}{loud}.{string}.{span}.mono.aif"
        urllib.request.urlretrieve(urllib.parse.quote(url, safe=":/"), path)
    x, rate = sf.read(path)
    x = x.mean(1) if x.ndim > 1 else x
    if rate != SR:
        x = resample_poly(x, SR // 300, rate // 300)
    return sosfiltfilt(butter(2, 120, "hp", fs=SR, output="sos"), x)


def ease(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def strength(x, ms):
    k = np.hanning(int(SR * ms / 1000))
    return np.sqrt(np.maximum(fftconvolve(x * x, k / k.sum(), "same"), 1e-14))


def pitches(x, midi):
    """Semitones from `midi` every 10 ms, and whether it can be trusted (the YIN method)."""
    f = 440 * 2 ** ((midi - 69) / 12)
    low, high, window, hop = f / 2 ** (2.2 / 12), f * 2 ** (2.2 / 12), int(0.03 * SR), SR // 100
    top, bottom = int(SR / low), int(SR / high)
    out = []
    for s in range(0, len(x) - window - top, hop):
        d = np.array([np.sum((x[s : s + window] - x[s + lag : s + lag + window]) ** 2) for lag in range(1, top + 1)])
        d = d * np.arange(1, top + 1) / (np.cumsum(d) + 1e-12)
        k = bottom + int(np.argmin(d[bottom - 1 : top - 1]))
        a, b, c = d[k - 2], d[k - 1], d[min(k, top - 1)]
        bend = a - 2 * b + c
        lag = k + (0.5 * (a - c) / bend if abs(bend) > 1e-9 else 0)
        out.append((69 + 12 * np.log2(SR / lag / 440) - midi, b) if lag > 0 and low < SR / lag < high else (0.0, 1.0))
    return np.array(out)


def stroke(x, midi, seconds, loop):
    track = pitches(x, midi)
    sure = track[:, 1] < 0.25
    mean = float(np.median(track[sure, 0][:80])) if sure.sum() >= 8 else 0.0
    at = np.arange(len(track)) * 0.01 + 0.015
    wide = np.clip(track[sure, 0], mean - 0.6, mean + 0.6) if sure.sum() >= 8 else np.zeros(2)
    when = at[sure] if sure.sum() >= 8 else np.array([0.0, 1.0])
    loud = strength(x, 12)
    steady = np.median(loud[int(0.2 * SR) : int(0.9 * SR)])
    hold = int(np.argmax(loud > 0.5 * steady))
    first = hold - int(LEAD * SR)
    if first < 0:
        x, first, hold = np.r_[np.zeros(-first), x], 0, hold - first
        when = when - first / SR
    y = x[first : first + int((seconds + 0.3) * SR)] / steady
    t = np.arange(len(y)) / SR - 0.015
    # A short stroke is quicker than these. Let it be heard at once, and even out how hard the arm leans.
    lift = np.clip(1 / np.maximum(strength(y, 25), 0.25), 1, 2.0)
    y = y * (1 + (lift - 1) * ease((t - 0.02) / 0.04) * ease((0.32 - t) / 0.1))
    # One that is held for long must not swell each time it comes round.
    y = y * np.clip(0.9 / np.maximum(strength(y, 60), 0.2), 0.3 if loop else 0.55, 1.6) ** (0.9 if loop else 0.6)
    points = np.interp(np.arange(int(seconds * 100) + 1) * 0.01 + first / SR, when, wide) - mean
    y = resample_poly(y, 320, 441)[: int(seconds * RATE)]
    y[:160] *= ease(np.arange(160) / 160)
    turn = (0, 0)
    if loop and len(y) == int(seconds * RATE):
        turn = go_round(y)
    return y, mean, points, turn


def go_round(y):
    """Joins the end of a stroke to a place in its middle that looks the same, so that it can be held for long."""
    window, end = int(0.045 * RATE), len(y)
    tail = y[end - window :]
    spots = range(int(0.50 * RATE), int(1.00 * RATE))
    alike = [np.dot(tail, y[s - window : s]) / np.linalg.norm(y[s - window : s]) for s in spots]
    start = spots[int(np.argmax(alike))]
    print(f"   round from {start / RATE:.3f} s, alike {max(alike) / np.linalg.norm(tail):.2f}", end="")
    fade = ease(np.arange(window) / window)
    y[end - window :] = tail * (1 - fade) + y[start - window : start] * fade
    return start, end


def pack(name, strokes):
    data = b"STROKES1" + struct.pack("<H", len(strokes))
    for midi, kind, y, mean, points, (a, b) in strokes:
        points = np.clip(np.round(points * 50), -127, 127).astype("<i1")
        samples = np.clip(np.round(y * 0.22 * 32767), -32767, 32767).astype("<i2")
        data += struct.pack("<BBhIIIH", midi, kind, round(mean * 100), len(samples), a, b, len(points))
        data += points.tobytes() + samples.tobytes()
    (OUT / name).write_bytes(data)
    print(f"{name}: {len(strokes)} strokes, {len(data) / 1e6:.2f} MB")


def main():
    cache = Path(sys.argv[1])
    cache.mkdir(parents=True, exist_ok=True)
    whole = {name: fetch(cache, name) for name in sorted({row[-3] for row in LEARNER + SLIPS + FIDDLER})}
    for name, rows, seconds, loop in (("learner", LEARNER, 1.2, False), ("fiddler", FIDDLER, 1.5, True)):
        out = []
        for midi, source, a, b in rows:
            y, mean, points, turn = stroke(whole[source][int(a * SR) : int(b * SR)], midi, seconds, loop)
            out.append((midi, 0, y, mean, points, turn))
            print(f"  {midi} {source} {len(y) / RATE:.2f} s, {mean * 100:+.0f} cents, top {abs(y).max():.1f}")
        for kind, lands, source, a, b in SLIPS if name == "learner" else []:
            x = whole[source][int(a * SR) : int(b * SR)]
            y = resample_poly(x / np.median(strength(x, 12)[int(0.1 * SR) :]), 320, 441)
            y = np.tanh(y / 2.4) * 2.4
            y[:400] *= ease(np.arange(400) / 400)
            y[-2200:] *= ease(np.arange(2200)[::-1] / 2200)
            out.append((74, kind, y, lands - 74, np.zeros(1), (0, 0)))
        pack(f"{name}.strokes", out)


if __name__ == "__main__":
    main()
