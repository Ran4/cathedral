# /// script
# requires-python = ">=3.11"
# ///
"""How long the player waited for a voice, out of a session's logs.jsonl.

  uv run --no-project features/implemented/elevenlabs_roster/first_sound.py logs/latest_session

Two waits, both from the moment the line was said: to the provider's first sound, and to the
moment the game began to play it (which includes a line before it that was still being spoken).
"""
import collections, json, pathlib, re, statistics, sys

path = pathlib.Path(sys.argv[1])
path = path / "logs.jsonl" if path.is_dir() else path
sound, connect, played, voices, other = [], [], [], collections.Counter(), collections.Counter()
for line in path.open(encoding="utf-8"):
    row = json.loads(line)
    if row.get("source") != "tts":
        continue
    said = row["message"]
    if m := re.search(r"voice (\S+) \((\w+)\), first sound after (\d+) ms, (\d+) ms of them to connect", said):
        voices[f"{m[1]} ({m[2]})"] += 1
        sound.append(int(m[3]))
        connect.append(int(m[4]))
    elif m := re.search(r"starting NPC voice \S+ (-?\d+) ms after its text", said):
        played.append(int(m[1]))
    elif m := re.search(r"only read|failed after|not spoken|is gone|no line held", said):
        other[m[0]] += 1


def tell(name, values):
    if values:
        values = sorted(values)
        print(f"{name}: {len(values)} lines, median {statistics.median(values):.0f} ms, worst {values[-1]} ms, "
              f"under 200 ms {sum(v < 200 for v in values)}, under 300 ms {sum(v < 300 for v in values)}")


tell("first sound", sound)
tell("  of it to connect", connect)
tell("played", played)
print("on a line held open:", sum(v < 5 for v in connect), "of", len(connect))
print("voices:", len(voices), dict(voices.most_common()))
print("not heard:", dict(other) or "none")
