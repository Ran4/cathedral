#!/usr/bin/env python3
"""What each place on a drive costs, from one or more runs with CATHEDRAL_PERF=1.

Usage: perf_places.py [--place TEXT] [--passes] [--all] [--json FILE] RUN [RUN ...]

RUN is a session directory, or a directory with several below it. A run in `spel-NAME-2/logs/...`
is the second round of NAME, and the rounds of a name are put together. Any other session has the
name of its directory.

A place begins three seconds after a `tp` or a word to the `dream`, and again after each thing that changes the picture there.
For each place and name it tells

  frame    milliseconds for a frame. The median of the windows of two seconds that count, and
           the median of the rounds, with half the way from the lowest of them to the highest
  windows  how many of them count, of how many
  card     what the passes take of the graphics card, all windows. The shadow maps are apart
  corners  millions of them that the card works out for the picture, and for the shadow maps

A window counts if the computer was as fast in it as it can be (src/perf/machine.rs): the main thread
on the large cores for nine tenths of it, and not on one that it shared or that had a low clock, no
more than 1.5 cores taken by other programs, and next to no slowing down for the heat. --all counts
all of them. Last it tells what was the matter with the others.

--passes lists every pass. --place "262 0 -4" keeps the places with that in their name.
"""

import argparse
import json
import re
from collections import defaultdict
from pathlib import Path
from statistics import median

SETTLING_MS = 3000
CHANGES = re.compile(
    r"^\[drive\] [\d.]+s (tp|quit|shot|weather|frame|key|click|mouse|hold|load|lantern|dream)\b ?(.*)"
)
# After these one is somewhere else.
LEAVES = ("quit", "frame", "hold", "load")
# These can change the clock or open the map, so what is seen then is told apart. Quote only lands.
TOUCHES = ("key", "click", "mouse")
# So much longer than at the best of times may the yardsticks take.
YARDSTICKS = {"chain_us": (1.15, "low clock"), "wide_us": (1.25, "shared core")}
ON_SMALL_CORES = 0.1
OTHERS = 1.5
THROTTLED_MS = 100


def sessions(paths: list[Path]) -> list[tuple[str, Path]]:
    found = []
    for path in paths:
        inside = [path] if (path / "logs.jsonl").exists() else []
        for log in sorted(path.rglob("logs.jsonl")) if not inside else []:
            # `latest_session` is another name of one of them.
            if not log.parent.is_symlink():
                inside.append(log.parent)
        for session in inside:
            if (session / "perf_stages.jsonl").exists():
                round_of = re.search(r"/spel-(.+)-\d+/", f"{session.resolve()}/")
                found.append((round_of[1] if round_of else session.name, session))
    return found


def places(session: Path) -> list[tuple[str, dict]]:
    """The windows of a run, each with its place."""
    rows = [json.loads(line) for line in (session / "logs.jsonl").open()]
    drive = [row for row in rows if row["source"] == "drive"]
    changes = [(row["ts_ms"], found) for row in drive if (found := CHANGES.match(row["message"]))]
    windows = [json.loads(line) for line in (session / "perf_stages.jsonl").open()]
    windows = [window for window in windows if "stages" in window]
    out, place, weather, lantern, touched = [], None, "", "", ""
    ends = [time for time, _ in changes[1:]] + [float("inf")]
    for (time, change), end in zip(changes, ends):
        action, what = change.groups()
        if action == "weather":
            weather = "" if what.startswith("clear") else f" ({what})"
        elif action == "lantern":
            lantern = "" if what == "away" else f" (lantern {what})"
        elif action == "tp":
            place, touched = what, ""
        elif action == "dream":
            place, touched = f"dream {what}".strip(), ""
        elif action in TOUCHES and what != "Quote":
            touched += f" [{what}]"
        elif action in LEAVES:
            place = None
        if place is None:
            continue
        for window in windows:
            began = window["ts_ms"] - 1000 * (window["to"] - window["from"])
            if began >= time + SETTLING_MS and window["ts_ms"] <= end:
                out.append((place + weather + lantern + touched, window))
    return out


def card(window: dict) -> dict[str, float]:
    """Milliseconds by pass, without those that lie within another."""
    passes = window.get("gpu", {}).get("ms", {})
    return {name: ms for name, ms in passes.items() if name.rpartition("/")[0] not in passes}


def is_shadow(name: str) -> bool:
    return name.startswith("shadow_")


def halves(values: dict[str, float]) -> tuple[float, float]:
    shadows = sum(value for name, value in values.items() if is_shadow(name))
    return sum(values.values()) - shadows, shadows


def best_of(windows: list[dict]) -> dict[str, float]:
    """What each yardstick takes when nothing is the matter: a tenth of the windows are as fast."""
    best = {}
    for name in YARDSTICKS:
        times = sorted(us for w in windows if (us := (w.get("machine") or {}).get(name)))
        if times:
            best[name] = times[len(times) // 10]
    return best


def matter(window: dict, best: dict[str, float]) -> list[str]:
    """What the computer was at in a window that does not count."""
    machine = window.get("machine") or {}
    found = []
    if (machine.get("on_small_cores") or 0) > ON_SMALL_CORES:
        found.append("small cores")
    else:
        for name, (slower, what) in YARDSTICKS.items():
            if (machine.get(name) or 0) > slower * best.get(name, float("inf")):
                found.append(what)
    if (machine.get("cores_of_others") or 0) > OTHERS:
        found.append("other programs")
    if (machine.get("throttled_ms") or 0) > THROTTLED_MS:
        found.append("too hot")
    return found


def mean(rows: list[dict[str, float]]) -> dict[str, float]:
    names = {name for row in rows for name in row}
    return {name: sum(row.get(name, 0.0) for row in rows) / len(rows) for name in names}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("runs", nargs="+", type=Path)
    parser.add_argument("--place", default="")
    parser.add_argument("--passes", action="store_true")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--json", type=Path)
    options = parser.parse_args()

    runs = [(name, places(session)) for name, session in sessions(options.runs)]
    runs = [(name, windows) for name, windows in runs if windows]
    if not runs:
        raise SystemExit("no run there has both a drive with a tp and perf_stages.jsonl")
    windows = [window for _, windows in runs for _, window in windows]
    best = best_of(windows)
    if not any(window.get("machine") for window in windows):
        print("These runs are from before the computer was measured too: every window counts.")
    elif not all(window.get("machine") for window in windows):
        print("Some of these runs are from before the computer was measured too. All their windows")
        print("count, the slow ones as well: do not compare their frames with the others.")

    # By place and name: the windows of each round.
    table: dict = defaultdict(lambda: defaultdict(list))
    for name, found in runs:
        by_place = defaultdict(list)
        for place, window in found:
            by_place[place].append(window)
        for place, own in by_place.items():
            if options.place in place:
                table[place][name].append(own)

    told: dict = defaultdict(dict)
    for place, names in table.items():
        print(f"\ntp {place}")
        print(f"  {'':16} {'frame ms':>13} {'windows':>8} {'card ms':>8} {'shadows':>8}", end="")
        print(f" {'corners':>8} {'shadows':>8}")
        for name, rounds in names.items():
            every = [window for own in rounds for window in own]
            calm = [[w for w in own if options.all or not matter(w, best)] for own in rounds]
            frames = [median(sum(w["stages"].values()) for w in own) for own in calm if own]
            passes = mean([card(w) for w in every if card(w)] or [{}])
            corners = mean([w["gpu"]["corners"] for w in every if card(w)] or [{}])
            row = {
                "frame_ms": median(frames) if frames else None,
                "spread_ms": (max(frames) - min(frames)) / 2 if frames else None,
                "windows": [sum(map(len, calm)), len(every)],
                "card_ms": halves(passes)[0] if passes else None,
                "card_shadows_ms": halves(passes)[1] if passes else None,
                "corners": halves(corners)[0] if passes else None,
                "corners_shadows": halves(corners)[1] if passes else None,
                "passes": passes,
            }
            told[place][name] = row
            frame = f"{row['frame_ms']:.2f} ± {row['spread_ms']:.2f}" if frames else "-"
            text = f"  {name[:16]:16} {frame:>13} {'{}/{}'.format(*row['windows']):>8}"
            for key, unit in (
                ("card_ms", 1),
                ("card_shadows_ms", 1),
                ("corners", 1e6),
                ("corners_shadows", 1e6),
            ):
                value = row[key]
                text += f" {'-' if value is None else format(value / unit, '.2f'):>8}"
            print(text)
            if options.passes:
                for own, ms in sorted(passes.items(), key=lambda part: -part[1]):
                    many = f" {corners[own] / 1e6:8.2f} million corners" if own in corners else ""
                    print(f"      {ms:7.3f} {own}{many}")

    if any(window.get("machine") for window in windows):
        disturbed(runs, best)
    if options.json:
        options.json.write_text(json.dumps(told, indent=1, ensure_ascii=False))


def disturbed(runs: list, best: dict[str, float]) -> None:
    """How much slower the slow windows are than the others of their place and round, and why."""
    kinds = defaultdict(list)
    for _, found in runs:
        by_place = defaultdict(list)
        for place, window in found:
            if window.get("machine"):
                by_place[place].append(window)
        for own in by_place.values():
            frames = [sum(window["stages"].values()) for window in own]
            calm = [ms for ms, window in zip(frames, own) if not matter(window, best)]
            for ms, window in zip(frames, own):
                machine = window["machine"]
                slower = ms / median(calm) if calm else None
                yards = [
                    machine[name] / best[name] if machine.get(name) and name in best else None
                    for name in YARDSTICKS
                ]
                kind = " and ".join(matter(window, best))
                if not kind:
                    kind = "none, but slow" if slower > 1.15 else "calm"
                kinds[kind].append(
                    [
                        slower,
                        *yards,
                        machine.get("on_small_cores"),
                        machine.get("cores_of_others"),
                        machine.get("throttled_ms"),
                        machine.get("degrees"),
                    ]
                )
    whole = sum(map(len, kinds.values()))
    print("\nWhat was the matter with the computer (medians)")
    heads = ("part", "frame", "chain", "wide", "small", "others", "hot ms", "°C")
    print("  " + " ".join(f"{head:>7}" for head in heads))
    for kind, rows in sorted(kinds.items(), key=lambda kind: -len(kind[1])):
        text = f"  {100 * len(rows) / whole:6.0f}%"
        for column in range(len(heads) - 1):
            values = [row[column] for row in rows if row[column] is not None]
            text += f" {median(values):7.2f}" if values else f" {'-':>7}"
        print(f"{text}  {kind}")


if __name__ == "__main__":
    main()
