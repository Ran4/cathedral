#!/usr/bin/env python3
"""Läser nattens fartmätning. Kräver inget grafikkort: går att köra om i molnet på filerna som skickades.

    las.py fart UT          UT/siffror-fart.md: hela bildrutan mot 55, tyget, katedralen på håll och starten
    las.py portar UT        UT/siffror-portar.md: stadsportarnas valv med och utan CATHEDRAL_OLD_GATES=1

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
GATE = "331 0.95 95 -90 -14"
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
        return [(row["namn"], spot(row["tp"]), row["mater"].split()) for row in csv.DictReader(file, delimiter="\t")]


def timing(night):
    out = [f"# Fartmätningen av 56\n\n{night.told}\n", "\n## Hela bildrutan, 56 mot 55 (gränsen är 0,2 ms)\n",
           "| Kamera | 55, ms | 56, ms | Skillnad | ± | Varven | Mot gränsen | Grafikkortet |", "|---|---:|---:|---:|---:|---|---|---:|"]
    every = []
    for camera, at, _ in cameras():
        found, on_card = night.differ("56", "55", at), night.differ("56", "55", at, card)
        every += [median(found)] if found else []
        out.append(f"| {camera} | {number(night.level('55', at))} | {number(night.level('56', at))} | {told(found, LIMIT)} | {f'{median(on_card):+.2f}' if on_card else '–'} |")
    if every:
        out.append(f"\nMedian av alla platser: {median(every):+.2f} ms. Som mest: {max(every):+.2f} ms.")
    for title, a, b, group, limit in (("Det genomlysta tyget, med minus `CATHEDRAL_NO_SHEER=1` (gränsen är 0,2 ms)", "56", "utan-tyg", "tyg", LIMIT),
                                      ("Katedralen grövre på håll, med minus `CATHEDRAL_FINE_EVERYWHERE=3` (ska vara noll eller mindre)", "56", "fin-kyrka", "kyrka", 0.0),
                                      ("Glesare väggar på håll, `CATHEDRAL_FAR_WALLS=1` minus utan (värd att slå på från -0,1 ms)", "glesa-vaggar", "56", "kyrka", None)):
        out += [f"\n## {title}\n", "| Kamera | Skillnad | ± | Varven | Mot gränsen | Grafikkortet |", "|---|---:|---:|---|---|---:|"]
        for camera, at, what in cameras():
            if group in what:
                on_card = night.differ(a, b, at, card)
                out.append(f"| {camera} | {told(night.differ(a, b, at), limit)} | {f'{median(on_card):+.2f}' if on_card else '–'} |")
    out += ["\n## Väntan från start tills staden syns, s. Alla starter är kalla, och `scripts/perf_start.py --steps` säger mer\n", "| Körning | Median | Varven |", "|---|---:|---|"]
    for name in ("55", "56", "utan-tyg", "fin-kyrka"):
        found = [(row["ts_ms"] - log[0]["ts_ms"]) / 1000 for (run, _), (_, log) in sorted(night.runs.items()) if run == name for row in log if READY in row["message"]]
        out.append(f"| {name} | {number(median(found) if found else None)} | {' '.join(f'{v:.2f}' for v in found)} |")
    return out


def number(value):
    return "–" if value is None else f"{value:.2f}"


def gates(night):
    out = [f"# Stadsportarnas valv\n\n{night.told} Grafikkortet står sist.\n", "| Port | Nya minus gamla | ± | Varven | Mot 0,2 | Grafikkortet |", "|---|---:|---:|---|---|---:|"]
    for gate, at in {"Stone Gate": GATE, "River Gate": "-338 0.95 -95 90 -14", "Wool Gate": "-25 0.95 341.5 180 -14", "Harne Gate": "11 0.95 -450 0 -14"}.items():
        on_card = night.differ("porten", "utanportar", spot(at), card)
        out.append(f"| {gate} | {told(night.differ('porten', 'utanportar', spot(at)), LIMIT)} | {number(median(on_card)) if on_card else '–'} |")
    return out


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
    text = "\n".join({"fart": timing, "portar": gates}[what](Night(where / what)))
    (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


if __name__ == "__main__":
    main()
