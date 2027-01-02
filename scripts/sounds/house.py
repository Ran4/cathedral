#!/usr/bin/env python3
"""Synthesize the sounds of the house over the Hungry Ox (features/implemented/eget_rum.md, R5).

Writes assets/sounds/stair_creak.mp3 and assets/sounds/door_knock.mp3 with numpy and ffmpeg alone:

    uv run --with numpy python3 scripts/sounds/house.py

A creak is wood that sticks and slips: a quick row of small blows, closer together as the foot bears
down and farther apart as it goes on, on a plank that rings at a few notes of its own.
"""

import subprocess
from pathlib import Path

import numpy as np

RATE = 44100
OUT = Path(__file__).resolve().parents[2] / "assets" / "sounds"


def ring(notes, seconds):
    """What a blow on wood leaves behind it: notes of (hertz, how strong, seconds until it has died down)."""
    t = np.arange(int(RATE * seconds)) / RATE
    return sum(strong * np.sin(2 * np.pi * hertz * t) * np.exp(-t / dies) for hertz, strong, dies in notes)


def strike(out, at, blow, strong):
    at = int(at * RATE)
    n = min(len(blow), len(out) - at)
    if n > 0:
        out[at : at + n] += blow[:n] * strong


def dull(sound, hertz):
    """A wall or a few metres of air take the top off it."""
    spectrum = np.fft.rfft(sound)
    at = np.fft.rfftfreq(len(sound), 1 / RATE)
    return np.fft.irfft(spectrum / np.sqrt(1 + (at / hertz) ** 4), len(sound))


def stairwell(sound, r, seconds=0.35, wet=0.22):
    """A narrow place of boards: a short tail that is soon dark."""
    t = np.arange(int(RATE * seconds)) / RATE
    tail = dull(r.normal(size=len(t)) * np.exp(-t / 0.06), 2400)
    tail /= np.sqrt((tail**2).sum())
    n = len(sound) + len(tail)
    far = np.fft.irfft(np.fft.rfft(sound, n) * np.fft.rfft(tail, n), n)[: len(sound)]
    return sound + wet * far


def foot(r):
    """A shoe on a tread: low and soft."""
    thud = ring([(74, 1.0, 0.045), (118, 0.6, 0.035), (205, 0.25, 0.02)], 0.3)
    scuff = dull(r.normal(size=len(thud)) * np.exp(-np.arange(len(thud)) / RATE / 0.012), 1500)
    return thud + 0.25 * scuff


def creak(r):
    out = np.zeros(int(RATE * 1.25))
    strike(out, 0.03, foot(r), 0.55)
    wood = ring([(310, 1.0, 0.010), (640, 0.8, 0.007), (1130, 0.65, 0.005), (1840, 0.35, 0.003), (2750, 0.15, 0.002)], 0.06)
    # How many slips a second there are, and how loud, from when the weight comes on till it is off again.
    for start, long, low, high, strong in ((0.10, 0.50, 64, 150, 0.42), (0.74, 0.16, 120, 88, 0.20)):
        t = 0.0
        while t < long:
            s = t / long
            pace = low + (high - low) * np.sin(np.pi * min(s * 1.15, 1.0)) ** 0.8
            loud = np.sin(np.pi * s) ** 0.6 * (0.75 + 0.25 * r.random())
            strike(out, start + t, wood, strong * loud)
            t += (1 + 0.10 * r.normal()) / pace
    return dull(stairwell(out, r), 4200)


def knock(r):
    out = np.zeros(int(RATE * 1.2))
    for at, strong in ((0.03, 0.8), (0.25, 1.0), (0.48, 0.85)):
        plank = ring([(143, 1.0, 0.050), (232, 0.8, 0.036), (395, 0.55, 0.022), (720, 0.30, 0.010), (1480, 0.18, 0.004)], 0.35)
        knuckle = dull(r.normal(size=len(plank)) * np.exp(-np.arange(len(plank)) / RATE / 0.0025), 3200)
        strike(out, at + 0.004 * r.normal(), plank + 0.35 * knuckle, strong)
    return dull(stairwell(out, r), 5200)


def write(name, sound, peak):
    sound = sound / np.abs(sound).max() * peak
    edge = int(RATE * 0.02)
    sound[-edge:] *= np.linspace(1, 0, edge)
    raw = (sound * 32767).astype("<i2").tobytes()
    path = OUT / f"{name}.mp3"
    command = ["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-"]
    subprocess.run([*command, "-codec:a", "libmp3lame", "-q:a", "3", str(path)], input=raw, check=True)
    print(path.name, path.stat().st_size, "bytes", round(len(sound) / RATE, 2), "s")


if __name__ == "__main__":
    write("stair_creak", creak(np.random.default_rng(3)), 0.5)
    write("door_knock", knock(np.random.default_rng(7)), 0.7)
