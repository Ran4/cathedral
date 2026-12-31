#!/usr/bin/env python3
"""Läser nattens fartmätning. Kräver inget grafikkort: går att köra om i molnet på filerna som skickades.

    las.py fart UT          UT/siffror-fart.md: hela bildrutan mot 56, de nya fronterna och starten

UT har mapparna `fart/spel-NAMN-VARV`. Talet för ett varv är medianen av fönstren på två sekunder där andra program tog under två
kärnor, och minst tre sådana krävs. Skillnaden är medianen av varvens, och ± är medelfelet mellan varven.
"""
import csv
import importlib.util
import json
import re
import sys
from pathlib import Path
from statistics import median, stdev

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("perf_places", HERE.parents[1] / "perf_places.py")
places = importlib.util.module_from_spec(spec)
spec.loader.exec_module(places)

OTHERS, FEWEST, LIMIT = 2.0, 3, 0.2
READY = "[opening] the city was ready after"


def spot(text):
    """Läget som tal, så att 95 och 95.0 är samma. Ett läge efter `weather` eller en tangent har ord efter sig."""
    numbers = tuple(float(n) for n in re.findall(r"-?\d+(?:\.\d+)?", text.split(" (")[0].split(" [")[0]))
    return (numbers + (0.0, 0.0))[:5]


def total(window):
    return sum(window["stages"].values())


def card(window):
    return sum(places.halves(places.card(window))) if places.card(window) else None


def calm(window):
    others = (window.get("machine") or {}).get("cores_of_others")
    return others is None or others < OTHERS


def sessions(folder):
    """(namn, varv): fönstren per läge, loggens rader."""
    found = {}
    for path in sorted(folder.glob("spel-*")):
        name, _, lap = path.name[5:].rpartition("-")
        for _, session in places.sessions([path]):
            by_place = {}
            for place, window in places.places(session):
                by_place.setdefault(spot(place), []).append(window)
            found[name, int(lap)] = by_place, [json.loads(line) for line in (session / "logs.jsonl").open()]
    return found


class Night:
    def __init__(self, folder):
        self.runs = sessions(folder)
        self.laps = sorted({lap for _, lap in self.runs})
        windows = [w for by_place, _ in self.runs.values() for own in by_place.values() for w in own]
        self.told = f"{len(self.runs)} körningar, {len(windows)} fönster, {sum(not calm(w) for w in windows)} strukna för att andra tog två kärnor eller mer."

    def lap(self, name, lap, at, value=total):
        by_place, _ = self.runs.get((name, lap), ({}, []))
        found = [v for w in by_place.get(at, []) if calm(w) and (v := value(w)) is not None]
        return median(found) if len(found) >= FEWEST else None

    def level(self, name, at, value=total):
        found = [v for lap in self.laps if (v := self.lap(name, lap, at, value)) is not None]
        return median(found) if found else None

    def differ(self, name, other, at, value=total):
        """Skillnaden per varv, bara där båda finns i samma varv."""
        pairs = [(self.lap(name, lap, at, value), self.lap(other, lap, at, value)) for lap in self.laps]
        return [a - b for a, b in pairs if a is not None and b is not None]


def told(found, limit=None):
    if not found:
        return "– | – | – | för få lugna fönster"
    middle, wrong = median(found), stdev(found) / len(found) ** 0.5 if len(found) > 1 else 0.0
    verdict = "" if limit is None else "över" if middle - wrong > limit else "under" if middle + wrong <= limit else "osäkert"
    return f"{middle:+.2f} | {wrong:.2f} | {' '.join(f'{v:+.2f}' for v in found)} | {verdict}"


def cameras():
    with open(HERE / "matkameror.tsv", encoding="utf8", newline="") as file:
        return [(row["namn"], spot(row["tp"])) for row in csv.DictReader(file, delimiter="\t")]


def timing(night):
    out = [f"# Fartmätningen av 57\n\n{night.told}\n"]
    for title, a, b, limit in (("Hela bildrutan, 57 mot 56 (gränsen är 0,2 ms)", "57", "56", LIMIT),
                               ("De nya fronterna, med minus `CATHEDRAL_NO_FRONTS` för de sexton filerna (gränsen är 0,2 ms)", "57", "utan-nya", LIMIT)):
        out += [f"\n## {title}\n", f"| Kamera | {b}, ms | {a}, ms | Skillnad | ± | Varven | Mot gränsen | Grafikkortet |", "|---|---:|---:|---:|---:|---|---|---:|"]
        every = []
        for camera, at in cameras():
            found, on_card = night.differ(a, b, at), night.differ(a, b, at, card)
            every += [median(found)] if found else []
            out.append(f"| {camera} | {number(night.level(b, at))} | {number(night.level(a, at))} | {told(found, limit)} | {f'{median(on_card):+.2f}' if on_card else '–'} |")
        if every:
            out.append(f"\nMedian av alla platser: {median(every):+.2f} ms. Som mest: {max(every):+.2f} ms.")
    out += ["\n## Väntan från start tills staden syns, s. Alla starter är kalla, och `scripts/perf_start.py --steps` säger mer\n", "| Körning | Median | Varven |", "|---|---:|---|"]
    for name in ("56", "57", "utan-nya"):
        found = [(row["ts_ms"] - log[0]["ts_ms"]) / 1000 for (run, _), (_, log) in sorted(night.runs.items()) if run == name for row in log if READY in row["message"]]
        out.append(f"| {name} | {number(median(found) if found else None)} | {' '.join(f'{v:.2f}' for v in found)} |")
    return out


def number(value):
    return "–" if value is None else f"{value:.2f}"


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
    text = "\n".join({"fart": timing}[what](Night(where / what)))
    (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


if __name__ == "__main__":
    main()
