#!/usr/bin/env python3
"""Läser mätningen av de överblivna skuggvyerna. Kräver inget grafikkort.

    las.py fart UT    UT/siffror-fart.md: vad rättningen ger, vad som är kvar mot 59, och hur många vyer av lampor varje körning gick igenom

Som `../natten-60/las.py`, som räknar.
"""
import importlib.util
import re
import sys
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("las", HERE.parent / "natten-60/las.py")
las = importlib.util.module_from_spec(spec)
spec.loader.exec_module(las)

WHERE = ("wickmarket", "cut-mitt", "gradine", "tornet", "valv-stone", "oxen-inne")


def views(log):
    """Hur många vyer av lampor som gicks igenom, i den sista raden `[sets]`. 59 säger det inte."""
    found = [re.search(r"and (\d+) views of lamps", line["message"]) for line in log if line["message"].startswith("[sets]")]
    return next((int(seen[1]) for seen in reversed(found) if seen), None)


def main():
    what, where = sys.argv[1], Path(sys.argv[2])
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
    text = "\n".join(out)
    (where / f"siffror-{what}.md").write_text(text + "\n", encoding="utf8")
    print(text)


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
