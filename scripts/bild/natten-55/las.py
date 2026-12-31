#!/usr/bin/env python3
"""Läser nattens fartmätning. Kräver inget grafikkort: går att köra om i molnet på filerna som skickades.

    las.py fart UT          UT/siffror-fart.md: varje plats, ärendena, hela bildrutan mot 54 och vad meshar kostar
    las.py portar UT        UT/siffror-portar.md: stadsportarnas valv med och utan CATHEDRAL_OLD_GATES=1
    las.py stenporten MAPP  Stone Gates valv i en gammal mätning, till exempel den av 53. Bara läsning

UT har mapparna `fart/spel-NAMN-VARV`. Talet för ett varv är medianen av fönstren på två sekunder där andra program tog under två
kärnor, och minst tre sådana krävs. Skillnaden är medianen av varvens, och ± är medelfelet mellan varven.
"""
import csv
import importlib.util
import json
import re
import sys
from pathlib import Path
from statistics import mean, median, stdev

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("perf_places", HERE.parents[1] / "perf_places.py")
places = importlib.util.module_from_spec(spec)
spec.loader.exec_module(places)

OTHERS, FEWEST, LIMIT, LIMIT_ERRANDS = 2.0, 3, 0.2, 0.3
# Meshar i staden, ur provet batched_city_keeps_render_entity_count_bounded. Byggtrådens tal på 3b9ddc79, 2026-12-31.
MESHES = {"55": 3924, "54": 3776, "utan-fronter": 3108, "utan-mer": 2940}
GATE = "331 0.95 95 -90 -14"
FRONTS = re.compile(r"\[fronts\] (\w+): (\d+) meshes with (\d+) triangles, and far away (\d+) with (\d+)")


def spot(text):
    """Läget som tal, så att 95 och 95.0 är samma. Ett läge efter `weather` eller en tangent har ord efter sig."""
    numbers = tuple(float(n) for n in re.findall(r"-?\d+(?:\.\d+)?", text.split(" (")[0].split(" [")[0]))
    return (numbers + (0.0, 0.0))[:5]


def total(window):
    return sum(window["stages"].values())


def waits(window):
    return window.get("between", {}).get("wait for the renderer", 0.0)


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

    def fronts(self, name):
        """Meshar per sträcka enligt loggen, nära och på håll."""
        for (run, _), (_, log) in self.runs.items():
            if run == name:
                return {m[1]: int(m[2]) + int(m[4]) for row in log if (m := FRONTS.search(row["message"]))}
        return {}


def told(found, limit=None):
    if not found:
        return "– | – | – | för få lugna fönster"
    middle, wrong = median(found), stdev(found) / len(found) ** 0.5 if len(found) > 1 else 0.0
    verdict = "" if limit is None else "över" if middle - wrong > limit else "under" if middle + wrong <= limit else "osäkert"
    return f"{middle:+.2f} | {wrong:.2f} | {' '.join(f'{v:+.2f}' for v in found)} | {verdict}"


def cameras():
    with open(HERE / "matkameror.tsv", encoding="utf8", newline="") as file:
        return [(row["namn"], spot(row["tp"]), row["mater"].split()) for row in csv.DictReader(file, delimiter="\t")]


def groups():
    with open(HERE / "matning.tsv", encoding="utf8", newline="") as file:
        rows = {row["namn"]: row["spak"] for row in csv.DictReader(file, delimiter="\t")}
    return {file: name for name in ("utan-a", "utan-b", "utan-c") for file in rows[name].partition("=")[2].split(",")}


def timing(night):
    out, whose = [f"# Fartmätningen av 55\n\n{night.told}\n"], groups()
    out += ["\n## Varje plats, ms per bildruta (gränsen är 0,2)\n", "| Plats | Kamera | Med minus utan | ± | Varven | Mot gränsen |", "|---|---|---:|---:|---|---|"]
    seen = {}
    for camera, at, files in cameras():
        for file in files:
            seen[file] = 1
            out.append(f"| `{file}` | {camera} | {told(night.differ('55', whose[file], at), LIMIT)} |")
    out.append(f"\nInte mätta var för sig: {', '.join(sorted(set(whose) - set(seen)))}. Små sträckor mellan platserna. De stängs av i samma grupper.")
    out += [f"\n## Ärendena, ms per bildruta klockan 13:30 (gränsen är {LIMIT_ERRANDS:.1f})\n".replace("0.3", "0,3"), "| Kamera | Med minus utan | ± | Varven | Mot gränsen |", "|---|---:|---:|---|---|"]
    # Bara mot en körning med samma manus: se `rader.py`.
    for camera, at, _ in cameras():
        if camera in ("kv2-V-05", "cut-syd", "cut-mitt"):
            out.append(f"| {camera} | {told(night.differ('med-arenden', 'utan-arenden', at), LIMIT_ERRANDS)} |")
    out += ["\n## Hela bildrutan, 55 mot 54\n", "| Kamera | 54, ms | 55, ms | Skillnad | ± | Varven | | Grafikkortet |", "|---|---:|---:|---:|---:|---|---|---:|"]
    every = []
    for camera, at, _ in cameras():
        a, b, found = night.level("54", at), night.level("55", at), night.differ("55", "54", at)
        on_card = night.differ("55", "54", at, card)
        every += [median(found)] if found else []
        out.append(f"| {camera} | {number(a)} | {number(b)} | {told(found)} | {median(on_card):+.2f} |" if on_card else f"| {camera} | {number(a)} | {number(b)} | {told(found)} | – |")
    if every:
        out.append(f"\nMedian av alla platser: {median(every):+.2f} ms. Som mest: {max(every):+.2f} ms.")
    return out + meshes(night)


def number(value):
    return "–" if value is None else f"{value:.2f}"


def meshes(night):
    count = dict(MESHES)
    fronts = sum(night.fronts("55").values())
    if fronts:
        count["utan-fronter"] = count["utan-fronter"] or count["55"] - fronts
    out = ["\n## Vad meshar kostar\n", f"Fronterna i 55 är {fronts} meshar enligt loggen, nära och på håll. Priset gäller meshar som de vi bygger, med sina trianglar.\n",
           "| Kamera | Jämfört med | Meshar färre | ms mindre | ± | Varven | | ms per 100 meshar | därav grafikkortet |", "|---|---|---:|---:|---:|---|---|---:|---:|"]
    prices = {}
    for camera, at, _ in cameras()[:3]:
        for name in ("utan-fronter", "utan-mer", "54"):
            found, on_card = night.differ("55", name, at), night.differ("55", name, at, card)
            fewer = count[name] and count["55"] - count[name]
            price = f"{100 * median(found) / fewer:+.3f}" if found and fewer else "–"
            graphic = f"{100 * median(on_card) / fewer:+.3f}" if on_card and fewer else "–"
            if found and fewer and name != "54":
                prices.setdefault(camera, []).append(100 * median(found) / fewer)
            out.append(f"| {camera} | {name} | {fewer or 'okänt'} | {told(found)} | {price} | {graphic} |")
    if prices:
        out += ["\n**Räknat ur priset, inte mätt:** bildrutan i 55 med fler meshar av samma slag.\n", "| Kamera | 3 924 (mätt) | 4 000 | 4 500 | 5 000 |", "|---|---:|---:|---:|---:|"]
        for camera, at, _ in cameras()[:3]:
            now, price = night.level("55", at), prices.get(camera) and mean(prices[camera])
            if now and price is not None:
                out.append(f"| {camera} | {now:.2f} | " + " | ".join(f"{now + price * (n - count['55']) / 100:.2f}" for n in (4000, 4500, 5000)) + " |")
        out.append("\n`himlen` ser rakt upp från 70 m höjd: där är nästan inget i bild, så priset är det en mesh kostar bara av att finnas.")
    return out


def gates(night):
    out = [f"# Stadsportarnas valv\n\n{night.told} Grafikkortet står sist.\n", "| Port | Nya minus gamla | ± | Varven | Mot 0,2 | Grafikkortet |", "|---|---:|---:|---|---|---:|"]
    for gate, at in {"Stone Gate": GATE, "River Gate": "-338 0.95 -95 90 -14", "Wool Gate": "-25 0.95 341.5 180 -14", "Harne Gate": "11 0.95 -450 0 -14"}.items():
        on_card = night.differ("porten", "utanportar", spot(at), card)
        out.append(f"| {gate} | {told(night.differ('porten', 'utanportar', spot(at)), LIMIT)} | {number(median(on_card)) if on_card else '–'} |")
    return out


def stone_gate(folder):
    """Porttrådens fråga: skiljer 52 och `utanportar` lika mycket från varandra som `53` från `utanportar`? Då är 0,34 inte porten."""
    night, at = Night(folder), spot(GATE)
    out = [f"# Stone Gates valv i {folder.name}\n\n{night.told}\n", "| Körning | Bildruta | Väntan på renderaren | Grafikkortet | Hörn, miljoner | `[sets]` |", "|---|---:|---:|---:|---:|---|"]
    for (name, lap), (by_place, log) in sorted(night.runs.items()):
        own = [w for w in by_place.get(at, []) if calm(w)]
        if not own:
            continue
        span = own[0]["ts_ms"] - 2000, own[-1]["ts_ms"]
        sets = {row["message"].split("[sets] ")[1] for row in log if "[sets]" in row["message"] and span[0] <= row["ts_ms"] <= span[1]}
        on_card, corners = [c for w in own if (c := card(w)) is not None], [sum(w["gpu"].get("corners", {}).values()) / 1e6 for w in own]
        out.append(f"| {name}-{lap} | {median(map(total, own)):.2f} | {median(map(waits, own)):.2f} | {number(median(on_card) if on_card else None)} | {median(corners):.2f} | {'; '.join(sorted(sets))} |")
    names = sorted({name for name, _ in night.runs})
    out += ["\n| Par | Skillnad | ± | Varven | |", "|---|---:|---:|---|---|"]
    out += [f"| {a} minus {b} | {told(night.differ(a, b, at))} |" for i, a in enumerate(names) for b in names[i + 1:]]
    return out


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
    if what == "stenporten":
        text = "\n".join(stone_gate(where))
    else:
        text = "\n".join({"fart": timing, "portar": gates}[what](Night(where / what)))
        (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


if __name__ == "__main__":
    main()
