"""Puts the songs that ElevenLabs sang on the notes of the tunes, a track for each who sings.

    python scripts/music/voices.py SCORES [WHO…]

SCORES is a directory with `TUNE.band.tsv` and `TUNE.alone.tsv`, written by

    cargo run --release -p cathedral-music --example score -- TUNE band|alone

Reads `crates/cathedral-music/assets/takes/voices/*.mp3` and writes `assets/sung/TUNE.WHO.sung`.
Every syllable of a take is found by a listener of letters (wav2vec2), and then the vocoder WORLD
moves its vowel to its beat and to its pitch. What makes it a voice, its colour, its breath and its
small unsteadiness, is the recording's. Needs torch, transformers, librosa, pyworld (with
setuptools < 80), cmudict, soundfile and ffmpeg.
"""

import json
import re
import struct
import subprocess
import sys
import warnings
from pathlib import Path

warnings.filterwarnings("ignore")
import librosa
import numpy as np
import pyworld

CRATE = Path(__file__).resolve().parents[2] / "crates/cathedral-music"
TAKES, SUNG = CRATE / "assets/takes/voices", CRATE / "assets/sung"
CACHE = Path("/tmp/cathedral-voices")
SR, STEP = 48000, 0.005
OUT = 32000

TEXT = {
    "maren": """old maren came floating the wrong way home
upstream to her mooring through the weir and the foam
the river cried pardon the reeds took her in
and she keeps the drowned tidy till we're drowned again""",
    "frost": """the year of the great frost they roasted an ox
the butchers ate brisket in their holiday smocks
the boats stood in ice and the boatmen stood by
we'll pay for that dinner when the river runs dry""",
    "gate": """so drink to the east gate that empties the town
it lets the freight seaward and it let a man down
sing low by the sluice boys and pole for the sun
the water knows one boys the water knows one""",
    "haul": """haul on the dry rope pole on the stone
the water knows one boys the water knows one
let the tall house keep what the tall house has won
the serle never carried but the one boys the one""",
    "rain": """rain on the reeds and rain on the wall
three weeks raining and no sun at all
one little candle in the big stone room""",
    "whom": "who kept it burning don't say whom",
    "three": """three went in walking walking walking
three went in walking and nobody talking
two came out riding and one came out cold
and the glass was good as gold gold gold""",
}
# What is sung in each take, in order.
SAID = {
    "petronel_water_1": ["maren", "haul"],
    "petronel_water_2": ["frost", "haul", "gate", "haul"],
    "petronel_rain": ["rain", "whom", "whom"],
    "petronel_three": ["three", "three"],
    "colm_water": ["maren", "haul", "frost", "gate", "haul"],
    "colm_rain": ["rain", "whom", "whom"],
    "colm_three": ["three"],
    "gude": ["haul", "haul", "three"],
    "guest_1": ["haul", "three"],
    "guest_2": ["haul", "three"],
}
WOMAN, MAN = (110, 800), (60, 480)
RANGE = {"petronel": WOMAN, "gude": WOMAN, "colm": MAN, "guest": MAN}
# Each singer's own colour is that of this take, and the others of theirs are brought to it.
COLOUR = {"petronel": "petronel_water_1", "colm": "colm_water"}

WATER, RAIN, THREE = "the_water_knows_one", "rain_on_the_reeds", "three_went_in_walking"
# What a track is put together of: (take, which of its parts) for every time it is sung.
TRACKS = {
    (WATER, "petronel"): ("band", "Singer", [[
        ("petronel_water_1", 0), ("petronel_water_1", 1), ("petronel_water_2", 0),
        ("petronel_water_2", 1), ("petronel_water_2", 2), ("petronel_water_2", 3)]]),
    (RAIN, "petronel"): ("band", "Singer", [[("petronel_rain", 0), ("petronel_rain", 1), ("petronel_rain", 2)]]),
    (THREE, "petronel"): ("band", "Singer", [[("petronel_three", 0), ("petronel_three", 1)]]),
    (WATER, "gude"): ("band", "Gittern", [[("gude", 0), ("gude", 1), ("gude", 0)]]),
    (THREE, "gude"): ("band", "Gittern", [[("gude", 2)]]),
    (WATER, "colm"): ("alone", "HurdyGurdy", [[
        ("colm_water", 0), ("colm_water", 1), ("colm_water", 2),
        ("colm_water", 4), ("colm_water", 3), ("colm_water", 1)]]),
    (RAIN, "colm"): ("alone", "HurdyGurdy", [[("colm_rain", 0), ("colm_rain", 1), ("colm_rain", 1)]]),
    (THREE, "colm"): ("alone", "HurdyGurdy", [[("colm_three", 0), ("colm_three", 0)]]),
    # A list for each of those at the tables, who get a file of their own. Nobody keeps quite with the others. The
    # first four are men, and the last three women or children.
    (WATER, "guests"): ("band", "Guest(0)", [
        [("guest_1", 0)] * 3, [("guest_2", 0)] * 3, [("guest_1", 0)] * 3,
        [("colm_water", 4), ("colm_water", 1), ("colm_water", 4)],
        [("gude", 1), ("gude", 0), ("gude", 1)], [("gude", 0), ("gude", 1), ("gude", 1)],
        [("petronel_water_2", 3), ("petronel_water_1", 1), ("petronel_water_2", 1)]]),
    (THREE, "guests"): ("band", "Guest(0)", [
        [("guest_1", 1)], [("guest_2", 1)], [("guest_1", 1)], [("colm_three", 0)],
        [("gude", 2)], [("gude", 2)], [("petronel_three", 1)]]),
}
# How each of the guests differs from the take: the length of the throat, semitones off, seconds
# late, an octave up.
GUESTS = [
    (1.00, 0.04, 0.012, 0), (1.00, -0.07, 0.030, 0), (0.93, -0.10, 0.045, 0), (1.05, -0.03, 0.022, 0),
    (1.03, 0.05, 0.018, 12), (0.95, -0.08, -0.008, 12), (0.96, -0.06, 0.034, 12),
]
# How many syllables there are in the words that the dictionary lacks.
SYLLABLES = {"maren": 2, "we're": 1, "serle": 1, "seaward": 2, "boatmen": 2, "smocks": 1}


def lines(take):
    """The words of a take, a list for each line, and the line that every part begins with."""
    all_lines, starts = [], []
    for name in SAID[take]:
        starts.append(len(all_lines))
        all_lines += [line.split() for line in TEXT[name].split("\n")]
    return all_lines, starts


def vowels(word, heard):
    """Where the letters of the vowel of every syllable are in `word`."""
    groups = [m.span() for m in re.finditer("[aeiouy]+", word)]
    groups = [g for g in groups if g != (0, 1) or word[0] != "y"]
    count = SYLLABLES.get(word) or sum(sound[-1].isdigit() for sound in heard[word][0])
    return groups[:count]


def listen(take):
    """When every syllable of `take` is sung: where its consonant begins, its vowel, its end."""
    import cmudict
    import torch
    from transformers import Wav2Vec2ForCTC, Wav2Vec2Processor

    kept = CACHE / f"{take}.json"
    if kept.exists():
        return json.loads(kept.read_text())
    heard = cmudict.dict()
    sound, _ = librosa.load(TAKES / f"{take}.mp3", sr=16000)
    name = "facebook/wav2vec2-large-960h-lv60-self"
    ear = Wav2Vec2Processor.from_pretrained(name)
    model = Wav2Vec2ForCTC.from_pretrained(name).eval()
    with torch.no_grad():
        values = ear(sound, sampling_rate=16000, return_tensors="pt").input_values
        likely = torch.log_softmax(model(values).logits[0], -1).numpy()
    hop, letters = len(sound) / 16000 / len(likely), ear.tokenizer.get_vocab()
    blank = letters["<pad>"]
    all_lines, _ = lines(take)
    words = [word for line in all_lines for word in line]
    marks = [blank]
    for word in words:
        for letter in word.upper() + "|":
            marks += [letters[letter], blank]
    far = len(marks)
    best, back = np.full((len(likely), far), -np.inf), np.zeros((len(likely), far), np.int8)
    best[0, :2] = likely[0, marks[:2]]
    may_skip = np.array([s > 1 and marks[s] != blank and marks[s] != marks[s - 2] for s in range(far)])
    for t in range(1, len(likely)):
        before = best[t - 1]
        ways = np.array([before, np.r_[-np.inf, before[:-1]], np.r_[-np.inf, -np.inf, before[:-2]]])
        ways[2, ~may_skip] = -np.inf
        back[t] = np.argmax(ways, 0)
        best[t] = np.max(ways, 0) + likely[t, marks]
    s = far - 1 if best[-1, -1] > best[-1, -2] else far - 2
    first, last = {}, {}
    for t in range(len(likely) - 1, -1, -1):
        if s % 2:
            first[s // 2] = t
            last.setdefault(s // 2, t)
        s -= int(back[t, s])
    out, base = [], 0
    for i, line in enumerate(all_lines):
        for word in line:
            spans = vowels(word, heard)
            for k, (a, b) in enumerate(spans):
                out.append({
                    "word": word, "line": i, "vowel": first[base + a] * hop,
                    "from": first[base + (a - 1 if k else 0)] * hop, "to": last[base + b - 1] * hop,
                })
            base += len(word) + 1
    CACHE.mkdir(exist_ok=True)
    kept.write_text(json.dumps(out))
    print(f"{take}: {len(out)} syllables, heard with {best[-1].max() / len(likely):.3f}")
    return out


def without_gaps(sound, pitch):
    """A rough voice loses its pitch in the middle of a vowel. Wherever most of the sound lies under 1000 Hz somebody
    hums, whatever can be told of the pitch, and then it goes on from before the gap to after it."""
    wide, hop = 2048, int(SR * STEP)
    padded = np.pad(sound, wide // 2)
    frames = np.lib.stride_tricks.sliding_window_view(padded, wide)[::hop][: len(pitch)]
    power = np.abs(np.fft.rfft(frames * np.hanning(wide), axis=1)) ** 2
    under, over = power[:, 3:43].sum(1), power[:, 43:].sum(1)
    around = np.array([under[max(0, i - 60): i + 61].max() for i in range(len(under))])
    hums = (under > around * 0.01) & (under > 2 * over) & (under > under.max() * 1e-4)
    hums = np.r_[hums, np.zeros(len(pitch) - len(hums), bool)]
    known = np.flatnonzero(pitch > 0)
    filled = np.exp(np.interp(np.arange(len(pitch)), known, np.log(pitch[known])))
    return np.where((pitch > 0) | hums, filled, 0.0)


class Take:
    """A recording, apart in pitch, colour and breath."""

    kept = {}

    def __init__(self, name):
        kept = CACHE / f"{name}.npz"
        if not kept.exists():
            sound, _ = librosa.load(TAKES / f"{name}.mp3", sr=SR)
            sound = sound.astype(np.float64)
            low, high = RANGE[name.split("_")[0]]
            pitch, at = pyworld.harvest(sound, SR, f0_floor=low, f0_ceil=high, frame_period=STEP * 1000)
            pitch = without_gaps(sound, pyworld.stonemask(sound, pitch, at, SR))
            colour = pyworld.cheaptrick(sound, pitch, at, SR)
            breath = pyworld.d4c(sound, pitch, at, SR, threshold=0.0)
            CACHE.mkdir(exist_ok=True)
            np.savez(kept, pitch=pitch, colour=colour.astype(np.float32), breath=breath.astype(np.float32))
        data = np.load(kept)
        self.pitch, self.colour, self.breath = data["pitch"], data["colour"], data["breath"]
        self.syllables = listen(name)
        loud = self.colour.sum(1)
        sings = (self.pitch > 0) & (loud > np.percentile(loud[self.pitch > 0], 30))
        mean = np.log((self.colour[sings] / loud[sings][:, None]).mean(0))
        # Over a third of an octave.
        bins = np.arange(len(mean))
        total = np.r_[0, np.cumsum(mean)]
        a = np.floor(bins * 0.89).astype(int)
        b = np.minimum(np.ceil(bins * 1.12).astype(int) + 1, len(mean))
        self.mean = (total[b] - total[a]) / (b - a)
        self.semitones = np.where(self.pitch > 0, 69 + 12 * np.log2(np.maximum(self.pitch, 1) / 440), np.nan)

    @classmethod
    def of(cls, name):
        if name not in cls.kept:
            cls.kept[name] = cls(name)
        return cls.kept[name]

    def part(self, name, nth):
        """The syllables of one part, each with whether its line ends there, and where the next begins."""
        _, starts = lines(name)
        upto = starts[nth + 1] if nth + 1 < len(starts) else 10**6
        mine = [i for i, s in enumerate(self.syllables) if starts[nth] <= s["line"] < upto]
        after = self.syllables[mine[-1] + 1]["from"] if mine[-1] + 1 < len(self.syllables) else len(self.pitch) * STEP
        out = [self.syllables[i] for i in mine]
        ends = [k + 1 == len(out) or out[k + 1]["line"] != s["line"] for k, s in enumerate(out)]
        return out, ends, after

    def sounds_until(self, at, limit):
        """How long the voice goes on from `at`."""
        i = last = int(at / STEP)
        while i < len(self.pitch) and i * STEP < limit:
            if self.pitch[i] > 0:
                last = i
            elif (i - last) * STEP > 0.12:
                break
            i += 1
        return last * STEP


def put_on_notes(name, nth, notes, seed, throat=1.0, off=0.0, late=0.0):
    """One part of a take on `notes` (at, length, midi, loud): when its sound begins, and it."""
    take = Take.of(name)
    syllables, ends, after = take.part(name, nth)
    assert len(syllables) == len(notes), (name, nth, len(syllables), len(notes))
    lead = 0.03
    there, here = [], []  # when in the recording, when in the song

    def put(at, source):
        if not here or at > here[-1] + 1e-3:
            here.append(at)
            there.append(source)

    sung, rests = [], []
    for i, (s, (at, length, midi, loud)) in enumerate(zip(syllables, notes)):
        vowel = s["vowel"] - lead
        begins = min(s["from"] - lead, vowel)
        first = i == 0 or ends[i - 1]
        before = notes[i - 1][1] if i else 0.3
        early = min(vowel - begins, 0.24) if first else min((vowel - begins) * 0.9, 0.24, before * 0.45)
        put(at - early, max(begins, vowel - 0.28))
        put(at, vowel)
        nxt = syllables[i + 1]["from"] - lead if i + 1 < len(syllables) else after - lead
        if ends[i]:
            stop, source = at + length - 0.08, take.sounds_until(vowel, nxt)
        else:
            following = syllables[i + 1]
            early = min((following["vowel"] - following["from"]) * 0.9, 0.24, length * 0.45)
            stop, source = notes[i + 1][0] - early, nxt
        have, want = source - vowel, stop - at
        if want > have * 1.15 and have > 0.2:
            # It is the middle of the vowel that is held, and not the consonants.
            head, tail = min(0.10, have * 0.3), min(0.15, have * 0.35)
            put(at + head, vowel + head)
            put(stop - tail, source - tail)
        elif have > want * 1.6 and have > 0.35:
            tail = min(0.14, want * 0.4)
            put(at + want - tail - 0.03, vowel + want - tail - 0.03)
            put(at + want - tail + 0.03, source - tail + 0.03)
        put(stop, source)
        if ends[i]:
            put(stop + 0.05, source + 0.06)
            rests.append((stop + 0.05, i))
        sung.append((at, stop, midi, loud))

    begin = here[0]
    t = np.arange(begin, here[-1] + 0.2, STEP)
    source = np.interp(t, here, np.maximum.accumulate(there))
    quiet = np.zeros(len(t), bool)
    for stop, i in rests:
        again = notes[i + 1][0] - 0.24 if i + 1 < len(notes) else np.inf
        quiet |= (t > stop) & (t < max(again, stop + 0.01))
    place = np.clip(source / STEP, 0, len(take.pitch) - 2)
    low = place.astype(int)
    part = place - low
    voiced = take.pitch[np.round(place).astype(int)] > 0

    # The singer's own small movements, without their tune.
    own = np.zeros(len(take.pitch))
    wide = int(0.14 / STEP)
    for i in np.flatnonzero(take.pitch > 0):
        own[i] = take.semitones[i] - np.nanmedian(take.semitones[max(0, i - wide): i + wide + 1])
    own = np.clip(own, -0.30, 0.30)

    chance = np.random.default_rng(seed)
    goal = np.full(len(t), float(notes[0][2]))
    strong = np.full(len(t), float(notes[0][3]))
    for at, stop, midi, loud in sung:
        goal[t >= at - 0.035] = midi
        strong[t >= at - 0.10] = loud
    bell = np.hanning(int(0.075 / STEP) | 1)
    goal = np.convolve(np.pad(goal, len(bell) // 2, "edge"), bell / bell.sum(), "valid")
    slow = np.convolve(chance.normal(0, 1, len(t) + 162), np.hanning(163), "valid")
    goal += off + 0.05 * slow / slow.std()
    for at, stop, _, _ in sung:
        if stop - at > 0.33:
            held = (t > at + 0.15) & (t < stop)
            rate = chance.uniform(5.0, 5.8)
            goal[held] += 0.20 * np.clip((t[held] - at - 0.15) / 0.3, 0, 1) * np.sin(2 * np.pi * rate * (t[held] - at))
    goal += own[low]
    pitch = np.where(voiced & ~quiet, 440 * 2 ** ((goal - 69) / 12), 0.0)
    moved = float(np.nanmedian((goal - np.where(voiced, take.semitones[low], np.nan))[voiced & ~quiet]))

    colour = (1 - part)[:, None] * np.log(take.colour[low] + 1e-16) + part[:, None] * np.log(take.colour[low + 1] + 1e-16)
    who = name.split("_")[0]
    if who in COLOUR and COLOUR[who] != name:
        bins = np.arange(take.colour.shape[1]) * SR / 2 / (take.colour.shape[1] - 1)
        change = Take.of(COLOUR[who]).mean - take.mean
        # What lies over 10 kHz is mostly the noise of the take.
        change = np.clip(change, -1.6, 2.6) * np.interp(bins, [0, 150, 300, 9000, 12000], [0, 0, 1, 1, 0])
        colour += change
    # A throat is a little shorter when it sings higher.
    warp = throat * 2 ** (np.clip(moved, -6, 9) / 12 * 0.10)
    bins = np.arange(colour.shape[1])
    colour = np.exp(np.array([np.interp(bins / warp, bins, row) for row in colour]))
    colour[quiet] = 1e-14
    breath = (1 - part)[:, None] * take.breath[low] + part[:, None] * take.breath[low + 1]
    sound = pyworld.synthesize(
        pitch, np.ascontiguousarray(colour, np.float64), np.ascontiguousarray(np.clip(breath, 0, 1), np.float64),
        SR, STEP * 1000)
    # A singer who is heard over a band is almost as loud on every note. What is left of the difference is a third.
    clock = np.arange(len(sound)) / SR + begin
    middles = np.array([(at + stop) / 2 for at, stop, _, _ in sung])
    power = np.array([np.mean(sound[int((at - begin) * SR): int((stop - begin) * SR)] ** 2) for at, stop, _, _ in sung])
    usual = np.exp(np.average(np.log(power + 1e-12), weights=[stop - at for at, stop, _, _ in sung]))
    evened = np.clip((usual / (power + 1e-12)) ** (0.5 * 0.66), 0.35, 2.8)
    sound *= np.interp(clock, middles, evened) / np.sqrt(usual)
    sound *= np.interp(clock, t, strong)
    return begin + late, sound, moved


def score(scores, tune, company, player):
    rows = [line.rstrip("\n").split("\t") for line in open(scores / f"{tune}.{company}.tsv")]
    seconds = float(rows[0][1])
    return seconds, [(float(r[1]), float(r[2]), int(r[3]), float(r[4])) for r in rows[1:] if r[0] == player]


def measure(sound, notes):
    """How many of the notes are within a third of a semitone of what is written."""
    low = librosa.resample(sound, orig_sr=SR, target_sr=16000)
    heard, _, _ = librosa.pyin(low, fmin=60, fmax=900, sr=16000, frame_length=1024, hop_length=160)
    heard = 69 + 12 * np.log2(heard / 440)
    away = []
    for at, length, midi, _ in notes:
        part = heard[int((at + length * 0.3) * 100): int((at + length * 0.8) * 100)]
        part = part[~np.isnan(part)]
        away.append(np.median(part) - midi if len(part) else np.nan)
    away = np.array(away)
    worst = [(i, round(float(x), 1)) for i, x in enumerate(away) if not abs(x) < 0.5]
    return f"{(abs(away) < 0.34).sum()} of {len(notes)} in tune, worst {worst[:14]}"


def write(path, sound, notes):
    """The notes that it was sung to, and the sound as an mp3."""
    sound = librosa.resample(sound, orig_sr=SR, target_sr=OUT)
    sound *= 0.8 / abs(sound).max()
    # Into a file, for it is only there that the coder can tell where the sound begins.
    made = CACHE / "sung.mp3"
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(OUT), "-ac", "1", "-i", "-",
         "-map_metadata", "-1", "-id3v2_version", "0", "-c:a", "libmp3lame", "-q:a", "4", str(made)],
        input=sound.astype("<f4").tobytes(), check=True)
    made = made.read_bytes()
    body = b"SUNG0001" + struct.pack("<I", len(notes))
    body += b"".join(struct.pack("<IB", round(at * 1000), midi) for at, _, midi, _ in notes)
    path.parent.mkdir(exist_ok=True)
    path.write_bytes(body + made)
    print(f"  {path.name}: {len(body + made) / 1000:.0f} kB")


def main():
    scores, only = Path(sys.argv[1]), sys.argv[2:]
    for (tune, who), (company, player, singers) in TRACKS.items():
        if only and who not in only:
            continue
        seconds, notes = score(scores, tune, company, player)
        for person, parts in enumerate(singers):
            track = np.zeros(int((seconds + 1) * SR))
            throat, off, late, up = GUESTS[person] if who == "guests" else (1.0, 0.0, 0.0, 0)
            at = 0
            for turn, (name, nth) in enumerate(parts):
                count = len(Take.of(name).part(name, nth)[0])
                mine = [(a, n, m + up, v) for a, n, m, v in notes[at: at + count]]
                at += count
                begin, sound, moved = put_on_notes(name, nth, mine, person * 97 + turn * 7 + 3, throat, off, late)
                print(f"  {name} {nth}: moved {moved:+.1f} semitones")
                start = int(begin * SR)
                sound = sound[max(0, -start): len(track) - start]
                track[max(0, start): max(0, start) + len(sound)] += sound
            assert at == len(notes), (tune, who, at, len(notes))
            name = f"guest_{person}" if who == "guests" else who
            print(f"{tune} {name}:", measure(track, [(a, n, m + up, v) for a, n, m, v in notes]))
            write(SUNG / f"{tune}.{name}.sung", track, notes)


main()
