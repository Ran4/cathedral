#!/usr/bin/env python3
"""Gör raderna till natten med bygge 57 ur `kameror.tsv`: `matning.tsv` med `matkameror.tsv`, och `bilder.tsv` i den ordning de ska tas.

    python3 scripts/bild/natten-57/rader.py

`kameror.tsv` har en rad per läge, med vad som ska synas och i vilka körningar läget är med. Lägena är räknade mot husen och hindren i
bygge 57 och sedda i stadens riktiga former (`scripts/afar/look.py`). Allt är redan gjort och incheckat: skriptet behövs bara om något
ska ändras.
"""
import csv
from pathlib import Path

HERE = Path(__file__).resolve().parent
START_S, ACTION_S = 40, 0.5
SIZE = "CATHEDRAL_EXTRA_NPCS=0 CATHEDRAL_DRIVE_RES=1920x1080"
CROWD = "CATHEDRAL_EXTRA_NPCS=1000 CATHEDRAL_DRIVE_RES=1920x1080"
# De sexton filerna med fronter som är nya i 57.
NEW = ("reed_cross", "river_east_lane", "eelback", "cut_south_mid", "river_ward_cross", "cut_south_west", "west_cut_link",
       "wick_north", "west_residential_1", "west_residential_2",
       "north_east_arc", "north_arc_upper", "north_inner_wall", "north_ring_lower", "east_inner_wall", "east_ring_lower")
STAY = 14


def rows(path):
    with open(path, encoding="utf8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def lasts(drive):
    """Sekunder för ett manus: pauserna, en halv sekund för varje steg och starten."""
    steps = [step.split() for step in drive.split(";") if step.strip()]
    return START_S + ACTION_S * len(steps) + sum(float(s[1]) for s in steps if s[0] in ("sleep", "sleep-sim")) + sum(float(s[2]) for s in steps if s[0] == "hold")


def write(name, head, made):
    with open(HERE / name, "w", encoding="utf8", newline="") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\")
        out.writerow(head)
        out.writerows(made)


CAMERAS = rows(HERE / "kameror.tsv")


def of(group):
    return [(row["namn"], row["tp"]) for row in CAMERAS if group in row["grupper"].split()]


def measuring():
    every = of("fart")
    tour = "; ".join(["wait-online", "weather clear", "sleep-sim 10", *[f"tp {at}; sleep {STAY}" for _, at in every], "quit"])
    runs = [("57", "57", ""), ("56", "56", ""), ("utan-nya", "57", "CATHEDRAL_NO_FRONTS=" + ",".join(NEW))]
    write("matning.tsv", ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE"), [(*run, round(lasts(tour)), tour) for run in runs])
    write("matkameror.tsv", ("namn", "tp"), every)
    lap = len(runs) * lasts(tour)
    print(f"mätning: {len(every)} kameror, {len(runs)} körningar per varv, {lap / 60:.0f} min per varv, {8 * lap / 60:.0f} min för åtta")


def shots(places, wait=1.5):
    return "; ".join(f"tp {at}; sleep {wait}; shot {name}" for name, at in places)


def lanterns():
    """De sju lyktorna i Tanners' Slip och vid garvarna klockan 20:50, och efter att de har släckts klockan 21."""
    at = [("slip", "-256.4 0.97 -189.5 57.8 4"), ("garvarna", "-289.8 0.97 -210.9 14.9 5")]
    before, after = (shots([(f"{name}-lyktor-{when}", tp) for name, tp in at], 2) for when in ("fore", "efter"))
    return f"wait-online; weather clear; sleep-sim 420; {before}; sleep-sim 45; {after}; quit"


def pictures():
    drive = lambda group, weather="clear", wait=30: f"wait-online; weather {weather}; sleep-sim {wait}; {shots(of(group))}; quit"
    # `lamplight` börjar 18:00: 255 s till är 19:42, i lyktljuset. `waning` börjar 15:00.
    day = [
        ("egna-klattrande", "terraces", "high_wick", SIZE, drive("egna")),
        ("gator-klattrande", "terraces", "high_wick", SIZE, drive("gator")),
        ("rest-klattrande", "terraces", "high_wick", SIZE, drive("rest")),
        ("rest-skymning-klattrande", "terraces", "lamplight", SIZE, drive("skymning", wait=345)),
        ("gator-kvall-klattrande", "terraces", "lamplight", SIZE, drive("kvall", wait=255)),
        ("eftermiddag-klattrande", "terraces", "waning", SIZE, drive("eftermiddag", wait=70)),
        ("regn-klattrande", "terraces", "high_wick", SIZE, drive("regn", "rain 0.8", 60)),
        ("byte-klattrande", "terraces", "high_wick", SIZE, drive("byte")),
        ("lyktor-21-klattrande", "terraces", "lamplight", SIZE, lanterns()),
        ("folk-klattrande", "terraces", "high_wick", CROWD, drive("folk", wait=90)),
    ]
    always = {row["namn"]: row for row in rows(HERE.parent / "indata/korningar-55.tsv") if row["namn"].startswith("alltid-dag-")}
    same = [(name, row["stad"], row["kontor"], row["miljo"], row["CATHEDRAL_DRIVE"]) for name, row in always.items()]
    flat = [
        ("egna-platt", "level", "high_wick", SIZE, drive("egna")),
        ("gator-platt", "level", "high_wick", SIZE, drive("gator")),
        ("rest-platt", "level", "high_wick", SIZE, drive("rest")),
        ("gator-kvall-platt", "level", "lamplight", SIZE, drive("kvall", wait=255)),
        ("regn-platt", "level", "high_wick", SIZE, drive("regn", "rain 0.8", 60)),
    ]
    order, out, clock, many = [*day, *same, *flat], [], 0, 0
    for nr, (name, town, office, env, script) in enumerate(order, 1):
        count = script.count("; shot ")
        clock, many = clock + lasts(script), many + count
        out.append((nr, name, town, office, "3", env, count, round(lasts(script)), script))
        print(f"{nr:3} {name:28} {count:3} bilder  {lasts(script) / 60:4.1f} min   summa {many:3} bilder, {clock / 60:4.0f} min{'   <- SPLIT' if nr == len(day) + len(same) else ''}")
    write("bilder.tsv", ("nr", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), out)


if __name__ == "__main__":
    measuring()
    pictures()
