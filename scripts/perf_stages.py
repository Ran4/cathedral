#!/usr/bin/env python3
"""Where the frames of one or two runs went (CATHEDRAL_PERF=1 or =systems).

Usage: perf_stages.py [--program BINARY] [--place TEXT] [--rows N] SESSION [SESSION]

SESSION is a session directory with perf_stages.jsonl. A second one is set beside the
first, with the difference. Windows from before the first `tp` of a drive are left out.
--place keeps only the windows from the first `tp` with this text to the next one.

BINARY is the program that made the sessions. Its symbols name the systems, so it must be
the very same build. Without it they are only numbers. Needs nm and readelf.
"""

import argparse
import json
import re
import subprocess
from pathlib import Path

KNOWN = "4perf7systems9time_each17h"


def read(session: Path, place: str | None) -> tuple[dict | None, list[dict]]:
    """The list of systems, if there is one, and the windows that count."""
    lines = [json.loads(line) for line in (session / "perf_stages.jsonl").open()]
    table = next((line for line in lines if "time_each" in line), None)
    windows = [line for line in lines if "stages" in line]
    log = [json.loads(line) for line in (session / "logs.jsonl").open()]
    drive = [row for row in log if row["source"] == "drive"]
    moves = [row for row in drive if re.search(r"s (tp|quit)\b", row["message"])]
    if not moves:
        return table, windows
    first = 0
    if place:
        there = [i for i, row in enumerate(moves) if place in row["message"]]
        if not there:
            raise SystemExit(f"{session.name}: no tp with {place!r}")
        first = there[0]
    start, end = moves[first]["ts_ms"], float("inf")
    if place and first + 1 < len(moves):
        end = moves[first + 1]["ts_ms"]

    def inside(window: dict) -> bool:
        length = (window["to"] - window["from"]) * 1000
        return window["ts_ms"] - length >= start and window["ts_ms"] <= end

    return table, [window for window in windows if inside(window)]


def arguments(text: str) -> list[str]:
    """What stands between commas up to the bracket that closes this list."""
    depth, start, out = 0, 0, []
    for i, sign in enumerate(text):
        if sign in "<(":
            depth += 1
        elif sign in ">)" and depth:
            depth -= 1
        elif sign == ">" or sign == "," and not depth:
            out.append(text[start:i])
            start = i + 1
            if sign == ">":
                break
    return out


def named(symbol: str) -> str:
    """The functions in the symbol of a system's type, each the last argument of its own."""
    symbol = re.sub(r"17h[0-9a-f]{16}E?(\.llvm\.\d+)?$", "", symbol)
    symbol = symbol.replace("$u20$.$GT$$u20$", " to ")
    signs = {"LT": "<", "GT": ">", "LP": "(", "RP": ")", "C": ",", "RF": "&", "BP": "*"}
    for word, sign in signs.items():
        symbol = symbol.replace(f"${word}$", sign)
    symbol = re.sub(r"\$u([0-9a-f]+)\$", lambda code: chr(int(code[1], 16)), symbol)
    symbol = symbol.replace("..", "::")
    kinds = r"(?:FunctionSystem|ExclusiveFunctionSystem)<"
    lists = [arguments(symbol[found.end() :]) for found in re.finditer(kinds, symbol)]
    functions = [found[-1] for found in lists if found]
    return " | ".join(functions)[:120] or symbol[-80:]


def names(program: Path, table: dict) -> list[str]:
    """The first method of every system drops it, and that symbol has the name of its type."""
    symbols, base = {}, None
    listing = subprocess.run(["nm", program], capture_output=True, text=True, check=True)
    for line in listing.stdout.splitlines():
        address, _, symbol = line.rpartition(" ")
        if KNOWN in symbol:
            base = table["time_each"] - int(address.split()[0], 16)
        elif "drop_in_place" in symbol:
            symbols[int(address.split()[0], 16)] = symbol
    if base is None:
        raise SystemExit(f"{program} has no perf::systems::time_each")
    wanted = {row["methods"] - base for row in table["systems"]}
    drops = {}
    command = ["readelf", "-rW", program]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as relocations:
        for line in relocations.stdout:
            parts = line.split()
            if len(parts) == 4 and parts[2] == "R_X86_64_RELATIVE":
                place = int(parts[0], 16)
                if place in wanted:
                    drops[place] = int(parts[3], 16)
    found = [symbols.get(drops.get(row["methods"] - base)) for row in table["systems"]]
    if not any(found):
        raise SystemExit(f"{program} is not the build that made the session")
    return [named(symbol) if symbol else "?" for symbol in found]


def labels(table: dict, program: Path | None) -> list[str]:
    who = names(program, table) if program else None
    seen: dict = {}
    out = []
    for number, row in enumerate(table["systems"]):
        name = who[number] if who else "?"
        if name == "?":
            name = f"number {row['place']}"
        name = f"{row['schedule']}: {name}"
        # The same system can be there twice.
        seen[name] = seen.get(name, 0) + 1
        out.append(name if seen[name] == 1 else f"{name} ({seen[name]})")
    return out


def mean(windows: list[tuple[int, dict]]) -> dict[str, list[float]]:
    """Of the values of every window, weighed by its frames."""
    frames = sum(count for count, _ in windows)
    total: dict = {}
    for count, values in windows:
        for key, value in values.items():
            old = total.get(key, [0.0] * len(value))
            total[key] = [a + b * count / frames for a, b in zip(old, value)]
    return total


def show(title: str, runs: list[dict], column: int, rows: int) -> None:
    """Two runs are ranked by their difference in a column, one by its size."""
    width = max((len(value) for run in runs for value in run.values()), default=1)
    keys = {key for run in runs for key in run}
    lines = {key: [run.get(key, [0.0] * width) for run in runs] for key in keys}

    def weight(key: str) -> float:
        first, *second = (value[column] for value in lines[key])
        return abs(second[0] - first) if second else first

    print(f"\n{title}")
    for key in sorted(keys, key=weight, reverse=True)[:rows]:
        text = "   ".join(" ".join(f"{part:7.3f}" for part in value) for value in lines[key])
        if len(runs) == 2:
            text += f"   {lines[key][1][column] - lines[key][0][column]:+7.3f}"
        print(f"{text}   {key}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("sessions", nargs="+", type=Path)
    parser.add_argument("--program", type=Path)
    parser.add_argument("--place")
    parser.add_argument("--rows", type=int, default=40)
    options = parser.parse_args()
    if len(options.sessions) > 2:
        parser.error("one session, or two to compare")

    stages, systems = [], []
    for session in options.sessions:
        table, windows = read(session, options.place)
        if not windows:
            raise SystemExit(f"{session.name}: no whole window of five seconds there")
        frames = sum(window["frames"] for window in windows)
        seconds = sum(window["to"] - window["from"] for window in windows)
        cpu = sum(window["cpu"] * window["frames"] for window in windows) / frames
        print(
            f"{session.name}: {frames} frames in {seconds:.0f} s, "
            f"{1000 * seconds / frames:.2f} ms each, {cpu:.2f} ms on all processors"
        )
        stages.append(
            mean([(w["frames"], {k: [ms] for k, ms in w["stages"].items()}) for w in windows])
        )
        if table:
            who = labels(table, options.program)
            systems.append(
                mean([(w["frames"], {who[n]: rest for n, *rest in w["systems"]}) for w in windows])
            )
    show("ms a frame by schedule", stages, 0, options.rows)
    if len(systems) == len(options.sessions):
        columns = "wall, its own processor, runs"
        show(f"ms a frame by system ({columns}), by the wall clock", systems, 0, options.rows)
        show(f"ms a frame by system ({columns}), by its processor", systems, 1, options.rows)


if __name__ == "__main__":
    main()
