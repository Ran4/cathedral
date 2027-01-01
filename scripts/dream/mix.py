"""What is heard in a scene of the film that `dream::tests::film` has written, as a sound file.

    uv run --with numpy scripts/dream/mix.py /tmp/film shores:0:427 /tmp/shores.wav

Each sound is as loud as the game would play it: one over the square of how far off it is, in the
measure of its own sound, and never louder than it is made."""

import json
import sys
import wave
from pathlib import Path

import numpy as np

RATE = 32_000
OWN = Path(__file__).resolve().parents[2] / "assets" / "sounds" / "dream"
# From one ear to the other, in metres, as the game's listener has them.
EARS = 0.18


def sound(name):
    with wave.open(str(OWN / f"{name}.wav"), "rb") as file:
        assert file.getframerate() == RATE
        return np.frombuffer(file.readframes(file.getnframes()), "<i2").astype(float) / 32_768


def paced(samples, pace):
    if abs(pace - 1) < 1e-3:
        return samples
    at = np.arange(0, len(samples) - 1, pace)
    return np.interp(at, np.arange(len(samples)), samples)


def main():
    film, scene, out = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    clip, *ends = scene.split(":")
    first, last = [int(end) for end in ends] if ends else (0, 10**9)
    # The same dream can be seen from two places, and its sounds are told only once.
    frames, pending, told = [], [], 0
    with (film / "film.jsonl").open() as lines:
        for line in lines:
            frame = json.loads(line)
            pending += [(frame["seconds"], one) for one in frame["sounds"]]
            if frame["clip"] == clip:
                if first <= told < last:
                    frames.append((frame["seconds"], frame["eye"], frame["wind"], pending))
                pending = []
                told += 1
    begins, ends_at = frames[0][0], frames[-1][0]
    mixed = np.zeros((int((ends_at - begins + 3) * RATE), 2))
    at = np.arange(len(mixed)) / RATE
    wind = np.resize(sound("wind"), len(mixed))
    blows = np.interp(at, [f[0] - begins for f in frames] + [ends_at - begins + 0.6],
                      [f[2] for f in frames] + [0])
    mixed += (wind * blows)[:, None]
    eyes = [(seconds, np.array(eye).reshape(4, 4)) for seconds, eye, *_ in frames]
    for _, _, _, sounds in frames:
        for seconds, one in sounds:
            start = int((seconds - begins) * RATE)
            samples = paced(sound(one["name"]), one["pace"]) * one["loud"]
            samples = samples[max(-start, 0):]
            start = max(start, 0)
            samples = samples[: len(mixed) - start]
            # Where the ears are changes while it is heard.
            loud = np.zeros((len(samples), 2))
            steps = np.arange(0, len(samples) + 3200, 3200)
            for side, out_to in enumerate((-EARS / 2, EARS / 2)):
                heard = []
                for step in steps:
                    now = begins + (start + step) / RATE
                    eye = min(eyes, key=lambda own: abs(own[0] - now))[1]
                    ear = eye[3, :3] + eye[0, :3] * out_to
                    other = eye[3, :3] - eye[0, :3] * out_to
                    far = np.linalg.norm(np.array(one["at"]) - ear)
                    more = (np.linalg.norm(np.array(one["at"]) - other) - far) / EARS
                    heard.append(min(1, 1 / max(far * one["scale"], 1e-3) ** 2)
                                 * min((more + 1) / 4 + 0.5, 1))
                loud[:, side] = np.interp(np.arange(len(samples)), steps, heard)
            mixed[start : start + len(samples)] += samples[:, None] * loud
    mixed = np.tanh(mixed * 0.9)
    with wave.open(out, "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes((mixed * 32_000).astype("<i2").tobytes())
    print(f"{len(frames)} frames, {ends_at - begins:.1f} s")


if __name__ == "__main__":
    main()
