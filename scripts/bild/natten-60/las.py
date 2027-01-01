#!/usr/bin/env python3
"""Läser nattens fartmätning. Kräver inget grafikkort: går att köra om i molnet på filerna som skickades.

    las.py fart UT          UT/siffror-fart.md: hela bildrutan i 60 mot 59, plats för plats, och starten. UT/dom-fart.json: domen, för natt.py
    las.py lykta UT         UT/siffror-lykta.md: vad lyktan, dess skuggor och kartan kostar, plats för plats, klockan tio på kvällen
    las.py drommen UT       UT/siffror-drommen.md: räcket i drömmen, raset och varvet med flocken, mot samma räcke vaken

UT har mapparna `fart/spel-NAMN-VARV`, `lykta/…` och `drommen/…`. Talet för ett varv är medianen av fönstren på två sekunder där andra program tog under två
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
    """Läget som tal, så att 95 och 95.0 är samma, och sist vad spelaren håller i: lyktan, kartan eller inget. Drömmen har inget läge, bara sitt ord."""
    if text.startswith("dream"):
        return (0.0,) * 5 + (text,)
    numbers = tuple(float(n) for n in re.findall(r"-?\d+(?:\.\d+)?", text.split(" (")[0].split(" [")[0]))
    return (numbers + (0.0, 0.0))[:5] + ("lyktan" if "(lantern lit)" in text else "kartan" if "[KeyM]" in text else "",)


def holding(at, what):
    return (*at[:5], what)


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

    def differ(self, name, other, at, value=total, than=None):
        """Skillnaden per varv, bara där båda finns i samma varv. `than` är den andras läge, om det är ett annat."""
        pairs = [(self.lap(name, lap, at, value), self.lap(other, lap, than or at, value)) for lap in self.laps]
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
    for camera, tp, plan in (c for c in cameras() if c[2] == "60"):
        found = night.differ("60", "59", spot(tp))
        middle, wrong = middle_of(found) if found else (None, None)
        dom.append(dict(kamera=camera, tp=tp, plan=plan, skillnad=middle, fel=wrong, varv=len(found), dom=judge(found, LIMIT) if found else "saknas"))
    (where / "dom-fart.json").write_text(json.dumps(dom, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
    return [f"# Fartmätningen av 60\n\n{night.told}\n", *compare(night, "Hela bildrutan, 60 mot 59 (gränsen är 0,2 ms)", "60", "59", LIMIT, [c for c in cameras() if c[2] == "60"]), *starts(night, ("59", "60"))]


# Vad som jämförs i `lykta`: körning och vad spelaren håller i, mot körning och vad spelaren håller i.
HELD = (("lyktan tänd, mot inget i handen", "skuggor", "lyktan", "skuggor", ""), ("varav dess skuggor", "skuggor", "lyktan", "utan-skuggor", "lyktan"), ("kartan uppe, mot inget i handen", "skuggor", "kartan", "skuggor", ""))


def lantern(night, where):
    out = [f"# Vad lyktan och kartan kostar, klockan tio på kvällen\n\n{night.told}\n\n`utan-skuggor` är samma bygge med `CATHEDRAL_LANTERN_SHADOWS=0`. Gränsen för nya saker är 0,2 ms, men lyktan får kosta mer när den är tänd: det säger Rasmus.\n"]
    for what, a, held, b, than in HELD:
        out += [f"\n## {what}\n", "| Kamera | Utan, ms | Med, ms | Skillnad | ± | Varven | | Grafikkortet |", "|---|---:|---:|---:|---:|---|---|---:|"]
        every = []
        for camera, tp, _ in (c for c in cameras() if c[2] == "lyktan"):
            at, other = holding(spot(tp), held), holding(spot(tp), than)
            found, on_card = night.differ(a, b, at, than=other), night.differ(a, b, at, card, other)
            every += [median(found)] if found else []
            out.append(f"| {camera} | {number(night.level(b, other))} | {number(night.level(a, at))} | {told(found)} | {f'{median(on_card):+.2f}' if on_card else '–'} |")
        if every:
            out.append(f"\nMedian av alla platser: {median(every):+.2f} ms. Som mest: {max(every):+.2f} ms.")
    return out


RAIL = "31 54 82.2 180 -18"
DREAMT = (("dream", "räcket i drömmen"), ("dream fly shores", "kilarna och raset"), ("dream fly flock", "varvet med flocken"))


def dream(night, where):
    awake = spot(RAIL)
    out = [f"# Vad korpdrömmen kostar mitt på dagen, mot samma räcke vaken\n\n{night.told}\n\nMålet är att räcket i drömmen inte kostar mer än vaken. Det som rör sig har ingen egen gräns, men ska inte hacka: se det längsta fönstret.\n",
           "| Vad | Vaken, ms | I drömmen, ms | Skillnad | ± | Varven | | Längsta fönstret, ms |", "|---|---:|---:|---:|---:|---|---|---:|"]
    for word, what in DREAMT:
        at = spot(word)
        longest = [total(w) for by_place, _ in night.runs.values() for w in by_place.get(at, []) if calm(w)]
        out.append(f"| {what} | {number(night.level('drommen', awake))} | {number(night.level('drommen', at))} | {told(night.differ('drommen', 'drommen', at, than=awake), 0.0 if word == 'dream' else None)} | {number(max(longest, default=None))} |")
    return out


def number(value):
    return "–" if value is None else f"{value:.2f}"


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
    text = "\n".join({"fart": timing, "lykta": lantern, "drommen": dream}[what](Night(where / what), where))
    (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


if __name__ == "__main__":
    main()
