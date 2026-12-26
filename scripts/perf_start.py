#!/usr/bin/env python3
"""How long a player waits for the city, from the start of the program.

Usage: perf_start.py [--steps] [--json FILE] RUN [RUN ...]

RUN is a session directory, or a directory with several below it. A run in `spel-NAME-2-kall/logs/...`
is the second cold start of NAME, and one that ends in `-varm` found the programs of the graphics
card that a run before it had left. A run without either word is a cold one, for the jobs begin
with an empty cache. The rounds of a name are put together.

For each name, cold and warm, it tells the median of the rounds and each of them, in seconds

  wait     from the first line of the log, a few milliseconds into the program, until the opening
           picture begins to fade. This is the number to follow
  opening  what `[opening]` says. It counts from the first frame, when the city is already built

--steps adds when each step was done, from the line `[start]` or, before build 50, from what else
the log tells. The two do not have the same steps.
"""

import argparse
import json
import re
from collections import defaultdict
from pathlib import Path
from statistics import median

READY = re.compile(r"\[opening\] the city was ready after ([\d.]+) s")
STEPS = re.compile(r"([a-z][a-z: ]*) (\d+)(?:, |\. )")
# What a log before build 50 has to go by.
SIGNS = [
    ("card", r"AdapterInfo"),
    ("ground and plugins", r"Cathedral session"),
    ("window", r"Creating new window"),
    ("houses and paving", r"lit \d+ of"),
    ("passages", r"rigged \d+ hoist"),
    ("simple shapes", r"\[afar\]"),
]


def sessions(paths: list[Path]) -> list[tuple[str, str, Path]]:
    found = []
    for path in paths:
        logs = [path / "logs.jsonl"]
        if not logs[0].exists():
            # `latest_session` is another name of one of them.
            logs = [log for log in sorted(path.rglob("logs.jsonl")) if not log.parent.is_symlink()]
        for log in logs:
            run = re.search(r"/spel-([^/]+)/", f"{log.resolve()}")
            name = run[1] if run else log.parent.name
            kind = "warm" if name.endswith("-varm") else "cold"
            name = re.sub(r"-(kall|varm)$", "", name)
            found.append((re.sub(r"-\d+$", "", name) if run else name, kind, log))
    return found


def start(log: Path) -> dict | None:
    """One start, or None for a run that never showed the city."""
    rows = [json.loads(line) for line in log.open()]
    began, steps = rows[0]["ts_ms"], {}
    for i, row in enumerate(rows):
        after, message = row["ts_ms"] - began, row["message"]
        for step, sign in SIGNS:
            if re.match(sign, message):
                steps.setdefault(step, after)
        if ready := READY.match(message):
            # The line with all the steps comes right after it.
            for later in (row["message"] for row in rows[i + 1 : i + 20]):
                if later.startswith("[start]"):
                    steps = {step: int(ms) for step, ms in STEPS.findall(later.partition(": ")[2])}
            return {"wait": after / 1000, "opening": float(ready[1]), "steps": steps}
    return None


def as_told(values: list[float]) -> str:
    each = ", ".join(f"{value:.1f}" for value in values)
    return f"{median(values):6.1f} ({each})"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("runs", nargs="+", type=Path)
    parser.add_argument("--steps", action="store_true")
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    starts, without = defaultdict(list), []
    for name, kind, log in sessions(args.runs):
        if found := start(log):
            starts[name, kind].append(found)
        else:
            without.append(name)
    width = max((len(name) for name, _ in starts), default=4)
    print(f"{'':{width}}       {'wait, s':28} opening, s")
    for (name, kind), rounds in sorted(starts.items()):
        wait, opening = ([found[what] for found in rounds] for what in ("wait", "opening"))
        print(f"{name:{width}}  {kind}  {as_told(wait):28} {as_told(opening)}")
        if args.steps:
            for step in rounds[0]["steps"]:
                if all(step in found["steps"] for found in rounds):
                    done = median(found["steps"][step] for found in rounds) / 1000
                    print(f"{'':{width}}    {done:7.2f}  {step}")
    if without:
        print(f"{len(without)} runs never showed the city: {', '.join(sorted(set(without)))}")
    if args.json:
        rows = [{"name": name, "kind": kind, "rounds": found} for (name, kind), found in starts.items()]
        args.json.write_text(json.dumps(rows, indent=1))


if __name__ == "__main__":
    main()
