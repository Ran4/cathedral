#!/usr/bin/env python3
"""Läser mätningen av de överblivna skuggvyerna. Kräver inget grafikkort.

    las.py fart UT      UT/siffror-fart.md: vad rättningen ger, vad som är kvar mot 59, och hur många vyer av lampor varje körning gick igenom
    las.py system UT    UT/siffror-system.md: vilka system som tar mer än i 59, i 60 och med rättningen. Kräver programmen, som `UT/../program-*.json` säger var de ligger

Som `../natten-60/las.py`, som räknar.
"""
import csv
import importlib.util
import json
import re
import sys
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("las", HERE.parent / "natten-60/las.py")
las = importlib.util.module_from_spec(spec)
spec.loader.exec_module(las)

spec = importlib.util.spec_from_file_location("perf_stages", HERE.parents[1] / "perf_stages.py")
stages = importlib.util.module_from_spec(spec)
spec.loader.exec_module(stages)

WHERE = ("wickmarket", "cut-mitt", "gradine", "tornet", "valv-stone", "oxen-inne")


def views(log):
    """Hur många vyer av lampor som gicks igenom, i den sista raden `[sets]`. 59 säger det inte."""
    found = [re.search(r"and (\d+) views of lamps", line["message"]) for line in log if line["message"].startswith("[sets]")]
    return next((int(seen[1]) for seen in reversed(found) if seen), None)


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
    if what == "system":
        return tell(where, what, systems(where / what, where.parent))
    night = las.Night(where / what)
    places = [camera for camera in las.cameras() if camera[0] in WHERE and camera[2] == "60"]
    out = [f"# Vad de överblivna skuggvyerna kostar\n\n{night.told}\n\n`med` är develop med rättningen, `utan` samma program med `CATHEDRAL_SPENT_VIEWS=1`.\n"]
    out += ["| Körning | Vyer av lampor som gicks igenom, varv för varv |", "|---|---|"]
    for name in ("med", "utan", "59"):
        out.append(f"| {name} | {' '.join(str(views(log) if views(log) is not None else '–') for (run, _), (_, log) in sorted(night.runs.items()) if run == name)} |")
    out += las.compare(night, "Vad rättningen ger: med mot utan (ska vara under noll)", "med", "utan", 0.0, places)
    out += las.compare(night, "Vad som är kvar mot 59 (gränsen är 0,2 ms)", "med", "59", las.LIMIT, places)
    out += las.compare(night, "Utan rättningen mot 59 (60 var +0,80)", "utan", "59", las.LIMIT, places)
    out += parts(night, places)
    tell(where, what, out)


def tell(where, what, out):
    text = "\n".join(out)
    (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


def systems(folder, builds):
    """Vad varje system tar per bildruta, µs på sin egen tråd, medel av ställena och varven. Klockan om vart och ett är med, omkring 1 µs i alla byggen."""
    with open(HERE / "system.tsv", encoding="utf8", newline="") as file:
        runs = list(csv.DictReader(file, delimiter="\t"))
    spent, whole, asked = {}, {}, None
    for run in runs:
        asked = re.findall(r"tp ([^;]+)", run["CATHEDRAL_DRIVE"])
        program, who, windows = Path(json.loads((builds / f"program-{run['bygge']}.json").read_text())["program"]), None, []
        for path in sorted(folder.glob(f"spel-{run['namn']}-*")):
            for _, session in las.places.sessions([path]):
                for place in asked:
                    table, found = stages.read(session, place)
                    who = who or stages.names(program, table)
                    windows += [window for window in found if las.calm(window)]
        if windows:
            total = stages.mean([(w["frames"], {(table["systems"][n]["schedule"], who[n], table["systems"][n]["place"]): rest for n, *rest in w["systems"]}) for w in windows])
            # Samma system kan stå två gånger i ett schema, och platsen i det är inte densamma i två byggen.
            added = {}
            for (schedule, name, _), (_, cpu, _) in total.items():
                added[schedule, name] = added.get((schedule, name), 0.0) + 1e3 * cpu
            spent[run["namn"]], whole[run["namn"]] = added, stages.mean([(w["frames"], {k: [ms] for k, ms in w["stages"].items()}) for w in windows])
    out = [f"# Vad varje system tar, µs per bildruta på sin egen tråd\n\nStällen: {'; '.join(asked)}. Klockan om varje system är med i siffrorna.\n"]
    for name in ("60", "med"):
        if name not in spent or "59" not in spent:
            continue
        mine, before = spent[name], spent["59"]
        out += [f"\n## {name} mot 59\n", "| Schema | 59, ms | " + name + ", ms | Skillnad |", "|---|---:|---:|---:|"]
        for schedule in ("PreUpdate", "RunFixedMainLoop", "Update", "PostUpdate"):
            old, new = (whole[run].get(schedule, [0.0])[0] for run in ("59", name))
            out.append(f"| {schedule} | {old:.2f} | {new:.2f} | {new - old:+.2f} |")
        new = [cost for key, cost in mine.items() if key not in before and "::run_" not in key[1]]
        out.append(f"\n{len(new)} system finns inte i 59. Tillsammans tar de {sum(new):.0f} µs, och dessutom kostar det att sätta i gång vart och ett.")
        out += ["\n| System | 59 | " + name + " | Skillnad |", "|---|---:|---:|---:|"]
        ranked = sorted(mine.keys() | before.keys(), key=lambda key: -abs(mine.get(key, 0.0) - before.get(key, 0.0)))
        # `Main` och de andra som kör hela scheman räknar allt en gång till.
        for key in [key for key in ranked if "::run_" not in key[1]][:30]:
            old, new = before.get(key), mine.get(key)
            shown = ["–" if v is None else f"{v:.1f}" for v in (old, new)]
            out.append(f"| {key[0]}: `{key[1].replace('|', 'och')}` | {' | '.join(shown)} | {(new or 0.0) - (old or 0.0):+.1f} |")
    return out


def parts(night, places):
    """Delarna av bildrutan, medianen av alla ställen."""
    names = sorted({stage for by_place, _ in night.runs.values() for own in by_place.values() for window in own for stage in window["stages"]})
    out = ["\n## Del för del, medianen av ställena, ms\n", "| Del | med − utan | med − 59 |", "|---|---:|---:|"]
    for stage in names:
        value = lambda window: window["stages"].get(stage)
        found = [[median(d) for _, tp, _ in places if (d := night.differ("med", other, las.spot(tp), value))] for other in ("utan", "59")]
        out.append(f"| {stage} | {' | '.join(f'{median(each):+.2f}' if each else '–' for each in found)} |")
    return out


if __name__ == "__main__":
    main()
