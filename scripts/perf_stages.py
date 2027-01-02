#!/usr/bin/env python3
"""Where the frames of one or two runs went (CATHEDRAL_PERF=1 or =systems).

Usage: perf_stages.py [--program BINARY] [--place TEXT] [--rows N] [--slow] SESSION [SESSION]

SESSION is a session directory with perf_stages.jsonl. A second one is set beside the
first, with the difference. Windows from before the first `tp` of a drive are left out.
--place "5 3 -176" keeps only the windows from that `tp` to the next one.
--slow tells only of the frames over 20 ms.

BINARY is the program that made the sessions, the very same build. Its symbols name most of
the systems. Of some it only shows which function of the game they call, or what they may
be, and "place 7" is the eighth system that was added to its schedule. Needs nm and
readelf.
"""

import argparse
import json
import re
import struct
import subprocess
from pathlib import Path

KNOWN = re.compile(r"4perf7systems9time_each(17h|$)")
# The place of `System::run_unsafe` among the methods of a system, after three words about
# its type.
RUN = 10 * 8


def read(session: Path, place: str | None) -> tuple[dict | None, list[dict]]:
    """The list of systems, if there is one, and the windows that count."""
    path = session / "perf_stages.jsonl"
    if not path.exists():
        raise SystemExit(f"{session.name} has no {path.name}")
    lines = [json.loads(line) for line in path.open()]
    table = next((line for line in lines if "time_each" in line), None)
    windows = [line for line in lines if "stages" in line]
    log = [json.loads(line) for line in (session / "logs.jsonl").open()]
    drive = [row for row in log if row["source"] == "drive"]
    moves = [row for row in drive if re.search(r"s (tp|quit)\b", row["message"])]
    if not moves:
        return table, windows
    first = 0
    if place:
        there = [i for i, row in enumerate(moves) if f"tp {place} " in row["message"] + " "]
        if not there:
            raise SystemExit(f"{session.name}: no tp {place}")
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
    if symbol.startswith("_R"):
        # So does a newer compiler write it, and binutils can read that.
        symbol = tool("c++filt", symbol)[0].replace("->", "to")
        symbol = re.sub(r"\[[0-9a-f]{6,}\]", "", symbol)
    symbol = re.sub(r"17h[0-9a-f]{16}E?(\.llvm\.\d+)?$", "", symbol)
    symbol = symbol.replace("$u20$.$GT$$u20$", " to ")
    signs = {"LT": "<", "GT": ">", "LP": "(", "RP": ")", "C": ",", "RF": "&", "BP": "*"}
    for word, sign in signs.items():
        symbol = symbol.replace(f"${word}$", sign)
    symbol = re.sub(r"\$u([0-9a-f]+)\$", lambda code: chr(int(code[1], 16)), symbol)
    symbol = symbol.replace("..", "::")
    kinds = r"(?:FunctionSystem|ExclusiveFunctionSystem)<"
    lists = [arguments(symbol[found.end() :]) for found in re.finditer(kinds, symbol)]
    functions = [found[-1].strip() for found in lists if found]
    return " | ".join(functions)[:160] or symbol[-80:]


class Program:
    """The functions of a program, and the words in it that point somewhere."""

    def __init__(self, path: Path):
        self.symbols: dict[int, list[str]] = {}
        self.sizes: dict[int, int] = {}
        self.words: dict[int, int] = {}
        for line in tool("nm", "-S", path):
            parts = line.split()
            if len(parts) == 4:
                address = int(parts[0], 16)
                self.symbols.setdefault(address, []).append(parts[3])
                self.sizes[address] = int(parts[1], 16)
        for line in tool("readelf", "-rW", path):
            parts = line.split()
            if len(parts) == 4 and parts[2] == "R_X86_64_RELATIVE":
                self.words[int(parts[0], 16)] = int(parts[3], 16)
        text = next(line for line in tool("readelf", "-SW", path) if " .text " in line)
        address, offset = text.split(" .text ")[1].split()[1:3]
        self.shift = int(offset, 16) - int(address, 16)
        self.file = path.open("rb")
        # All systems by what drops them. The compiler makes one function of two alike, and
        # then its name is that of only one of them.
        self.dropped: dict[int, set[int]] = {}
        for place, target in self.words.items():
            if any("10run_unsafe17h" in symbol for symbol in self.symbols.get(target, [])):
                drop = self.words.get(place - RUN)
                if drop is not None:
                    self.dropped.setdefault(drop, set()).add(target)

    def calls(self, function: int) -> list[int]:
        """The functions that it calls, near ones and those by way of a table."""
        self.file.seek(function + self.shift)
        code = self.file.read(self.sizes.get(function, 0))
        found = []
        for i in range(len(code) - 5):
            if code[i] in (0xE8, 0xE9):
                [step] = struct.unpack_from("<i", code, i + 1)
                found.append(function + i + 5 + step)
            elif code[i] == 0xFF and code[i + 1] in (0x15, 0x25):
                [step] = struct.unpack_from("<i", code, i + 2)
                found.append(self.words.get(function + i + 6 + step))
        return [target for target in found if target in self.symbols]

    def own(self, function: int, deeper: int = 1) -> set[str]:
        """The functions of the game that it calls, past the shells of the engine."""
        found = set()
        for target in self.calls(function):
            for symbol in self.symbols[target]:
                if game := re.match(r"_ZN13cathedralbevy((?:\d+[A-Za-z]\w*)+?)17h", symbol):
                    found.add("::".join(re.split(r"\d+", game[1])[1:]))
                elif deeper and re.search(r"call_(mut|once|inner)|SystemParamFunction", symbol):
                    found |= self.own(target, deeper - 1)
        return found

    def name(self, methods: int) -> str:
        """Of the system with these methods: sure, or at least where to look."""
        drop, run = self.words.get(methods), self.words.get(methods + RUN)
        # In the newer names the whole type of the system stands before its method.
        whole = [symbol for symbol in self.symbols.get(run, []) if symbol.startswith("_R")]
        if whole:
            found = " or ".join(named(symbol) for symbol in whole[:3])
            return found if len(whole) == 1 else f"perhaps {found}"
        symbols = [symbol for symbol in self.symbols.get(drop, []) if "drop_in_place" in symbol]
        if len(symbols) == 1 and len(self.dropped.get(drop, ())) == 1:
            return named(symbols[0])
        calls = self.own(run) if run in self.symbols else set()
        if calls:
            return "calls " + " and ".join(sorted(calls)[:3])
        return "perhaps " + " or ".join(named(symbol) for symbol in symbols[:3]) if symbols else "?"


def tool(*command) -> list[str]:
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout.splitlines()


def names(path: Path, table: dict) -> list[str]:
    program = Program(path)
    known = [a for a, symbols in program.symbols.items() if any(KNOWN.search(s) for s in symbols)]
    if not known:
        raise SystemExit(f"{path} has no perf::systems::time_each")
    base = table["time_each"] - known[0]
    methods = [row["methods"] - base for row in table["systems"]]
    runs = [program.symbols.get(program.words.get(place + RUN), [""])[0] for place in methods]
    if base % 4096 or not all("run_unsafe" in run for run in runs):
        raise SystemExit(f"{path} is not the build that made the session")
    found = [program.name(place) for place in methods]
    unsure = sum(name.startswith(("calls ", "perhaps ", "?")) for name in found)
    print(f"{len(found)} systems, {unsure} without a sure name")
    return found


def labels(table: dict, program: Path | None) -> list[str]:
    who = names(program, table) if program else None
    seen: dict = {}
    out = []
    for number, row in enumerate(table["systems"]):
        name = f"{row['schedule']}: {who[number] if who else '?'}"
        if name.split(": ", 1)[1].startswith(("calls ", "perhaps ", "?")):
            name += f" (place {row['place']})"
        # The same system can be there twice.
        seen[name] = seen.get(name, 0) + 1
        out.append(name if seen[name] == 1 else f"{name} (again, {seen[name]})")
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
    parser.add_argument("--slow", action="store_true")
    options = parser.parse_args()
    if len(options.sessions) > 2:
        parser.error("one session, or two to compare")

    stages, between, systems = [], [], []
    for session in options.sessions:
        table, windows = read(session, options.place)
        if not windows:
            raise SystemExit(f"{session.name}: no whole window there")
        frames = sum(window["frames"] for window in windows)
        seconds = sum(window["to"] - window["from"] for window in windows)
        cpu = sum(window["cpu"] * window["frames"] for window in windows) / frames
        print(
            f"{session.name}: {frames} frames in {seconds:.0f} s, "
            f"{1000 * seconds / frames:.2f} ms each, {cpu:.2f} ms on all processors"
        )
        if options.slow:
            if "slow" not in windows[0]:
                raise SystemExit(f"{session.name} is from before the slow frames were counted")
            windows = [window["slow"] for window in windows if window["slow"]["frames"]]
            if not windows:
                raise SystemExit(f"{session.name}: no slow frame there")
            slow = sum(window["frames"] for window in windows)
            long = sum(sum(w["stages"].values()) * w["frames"] for w in windows) / slow
            print(f"  {slow} of them slow, {long:.2f} ms each")
        stages.append(
            mean([(w["frames"], {k: [ms] for k, ms in w["stages"].items()}) for w in windows])
        )
        if all("between" in window for window in windows):
            between.append(
                mean([(w["frames"], {k: [ms] for k, ms in w["between"].items()}) for w in windows])
            )
        if table:
            who = labels(table, options.program)
            systems.append(
                mean([(w["frames"], {who[n]: rest for n, *rest in w["systems"]}) for w in windows])
            )
    if systems and len(systems) < len(options.sessions):
        print("Only one of them timed its systems, which costs a little: do not compare.")
    show("ms a frame by schedule", stages, 0, options.rows)
    if len(between) == len(options.sessions):
        show("of that between frames", between, 0, options.rows)
    if len(systems) == len(options.sessions):
        columns = "wall, its own processor, runs"
        show(f"ms a frame by system ({columns}), by the wall clock", systems, 0, options.rows)
        show(f"ms a frame by system ({columns}), by its processor", systems, 1, options.rows)


if __name__ == "__main__":
    main()
