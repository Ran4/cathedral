#!/usr/bin/env python3
"""Läser nattens fartmätning. Kräver inget grafikkort: går att köra om i molnet på filerna som skickades.

    las.py fart UT          UT/siffror-fart.md: hela bildrutan i 59 mot 55, plats för plats, och starten. UT/dom-fart.json: domen, för natt.py
    las.py vem UT           UT/siffror-vem.md: de platser som inte klarade gränsen, delade på byggena
    las.py glesa UT         UT/siffror-glesa.md: husens väggar utan rinnmärken på håll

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


def judge(found, limit):
    middle, wrong = middle_of(found)
    return "över" if middle - wrong > limit else "under" if middle + wrong <= limit else "osäkert"


def middle_of(found):
    return median(found), stdev(found) / len(found) ** 0.5 if len(found) > 1 else 0.0


def told(found, limit=None):
    if not found:
        return "– | – | – | för få lugna fönster"
    middle, wrong = middle_of(found)
    return f"{middle:+.2f} | {wrong:.2f} | {' '.join(f'{v:+.2f}' for v in found)} | {'' if limit is None else judge(found, limit)}"


def cameras():
    with open(HERE / "matkameror.tsv", encoding="utf8", newline="") as file:
        return [(row["namn"], row["tp"], row["plan"]) for row in csv.DictReader(file, delimiter="\t")]


def compare(night, title, a, b, limit, places):
    out = [f"\n## {title}\n", f"| Kamera | Ur planen för | {b}, ms | {a}, ms | Skillnad | ± | Varven | Mot gränsen | Grafikkortet |", "|---|---|---:|---:|---:|---:|---|---|---:|"]
    every = []
    for camera, tp, plan in places:
        at = spot(tp)
        found, on_card = night.differ(a, b, at), night.differ(a, b, at, card)
        every += [median(found)] if found else []
        out.append(f"| {camera} | {plan} | {number(night.level(b, at))} | {number(night.level(a, at))} | {told(found, limit)} | {f'{median(on_card):+.2f}' if on_card else '–'} |")
    if every:
        out.append(f"\nMedian av alla platser: {median(every):+.2f} ms. Som mest: {max(every):+.2f} ms.")
    return out


def starts(night, names):
    out = ["\n## Väntan från start tills staden syns, s. Alla starter är kalla, och `scripts/perf_start.py --steps` säger mer\n", "| Körning | Median | Varven |", "|---|---:|---|"]
    for name in names:
        found = [(row["ts_ms"] - log[0]["ts_ms"]) / 1000 for (run, _), (_, log) in sorted(night.runs.items()) if run == name for row in log if READY in row["message"]]
        out.append(f"| {name} | {number(median(found) if found else None)} | {' '.join(f'{v:.2f}' for v in found)} |")
    return out


def timing(night, where):
    dom = []
    for camera, tp, plan in cameras():
        found = night.differ("59", "55", spot(tp))
        middle, wrong = middle_of(found) if found else (None, None)
        dom.append(dict(kamera=camera, tp=tp, plan=plan, skillnad=middle, fel=wrong, varv=len(found), dom=judge(found, LIMIT) if found else "saknas"))
    (where / "dom-fart.json").write_text(json.dumps(dom, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
    return [f"# Fartmätningen av 59, med 56, 57 och 58 i\n\n{night.told}\n", *compare(night, "Hela bildrutan, 59 mot 55 (gränsen är 0,2 ms)", "59", "55", LIMIT, cameras()), *starts(night, ("55", "59"))]


# Vad som skiljer två körningar i `vem`, och vems det är.
SHARES = (("59", "55", "allt"), ("56", "55", "56"), ("utan-59", "utan-nya", "57:s fronter på sexton gator"), ("59", "utan-59", "59:s fronter på femton gator"),
          ("utan-nya", "56", "resten: småfelen, Reed Postern, figurerna och eldkorgarna"), ("59", "utan-tyg", "varav ljuset genom tyget, ur 56"))


def blame(night, where):
    seen = {at for by_place, _ in night.runs.values() for at in by_place}
    places = [(camera, spot(tp)) for camera, tp, _ in cameras() if spot(tp) in seen]
    out = [f"# Vilket bygge skillnaden kommer från\n\n{night.told}\n\nBara de platser där 59 inte klarade gränsen mot 55. Raderna 2 till 5 blir tillsammans den första.\n"]
    for camera, at in places:
        out += [f"\n## {camera}\n", "| Kommer med | Körningar | ms | ± | Varven | |", "|---|---|---:|---:|---|---|"]
        out += [f"| {what} | `{a}` minus `{b}` | {told(night.differ(a, b, at))} |" for a, b, what in SHARES]
    return out


def sparse(night, where):
    return [f"# Husens väggar utan rinnmärken bortom 190 m (`CATHEDRAL_FAR_WALLS=1`)\n\n{night.told} Slås på om den ger minst 0,1 ms.\n", *compare(night, "Med spaken mot utan", "glesa", "tata", None, [c for c in cameras() if any(spot(c[1]) in by_place for by_place, _ in night.runs.values())])]


def number(value):
    return "–" if value is None else f"{value:.2f}"


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
    text = "\n".join({"fart": timing, "vem": blame, "glesa": sparse}[what](Night(where / what), where))
    (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


if __name__ == "__main__":
    main()
