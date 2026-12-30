#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Gör de färdiga körningarna till bygge 55 av kamerorna i `indata/kameror-55.tsv` och `indata/alltid.tsv`.

    uv run scripts/bild/korningar55.py            # skriver indata/korningar-55.tsv
    uv run scripts/bild/korningar55.py --lista    # skriver bara ut hur många bilder det blir

Kolumnerna är desamma som i `korningar.tsv`. En kamera hör till en eller flera grupper, och gruppen säger ljuset:
0930, 13, 15, 1736 (då solen når just den väggen), kväll, natt, regn, byte och folk. `avgör` tas i båda städerna.
`tak` (husens nya tak och gatan runt tornen i väster) tas mitt på dagen.
`muren` (stadsmuren på håll och från tornen) och `gator` (gator från 54 på var sida om bytet till enkel form) tas klockan 13.
`muren` tas en gång till med `CATHEDRAL_FINE_EVERYWHERE=1`, som visar murens riktiga form hur långt bort den än är.
"""
import csv
import sys
from pathlib import Path

HERE = Path(__file__).parent / "indata"
HOUR = 150.0  # så många sekunder är en speltimme på 1x
SHOT = 3.0  # så lång tid tar en bild: flytta, vänta, ta


def rows(name):
    with open(HERE / name, encoding="utf8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def shots(cameras, end=""):
    return [f"tp {c['x']} {c['y']} {c['z']} {c['yaw']} {c['pitch']}; sleep 1.5; shot {c['namn']}{end}" for c in cameras]


def leap(hours):
    """Fram i tiden på 60x. Tangenterna tar själva omkring en kvart."""
    return [f"key KeyT; key KeyT; sleep-sim {max(0.2, hours * HOUR / 60 - 0.7):.1f}; key KeyT; sleep 1"]


def main():
    cameras = rows("kameror-55.tsv")
    always = [dict(zip(("x", "y", "z", "yaw", "pitch"), (a["tp"].split()[1:] + ["0"])[:5]), namn="alltid-" + a["namn"], stad=a["stad"], tid=a["tid"]) for a in rows("alltid.tsv")]
    of = lambda *groups: [c for c in cameras if set(groups) <= set(c["grupper"].split())]
    made = []

    def run(job, name, city, office, folk, words, limit=1200, day=3, lever=""):
        text = "; ".join(["wait-online", *words, "quit"])
        made.append((job, name, city, limit, office, day, f"CATHEDRAL_EXTRA_NPCS={folk} CATHEDRAL_DRIVE_RES=1920x1080{lever}", text))

    run("55-a-ringen", "ringen-dag-1000", "terraces", "high_wick", 1000, ["weather clear", "sleep-sim 10", *shots(of("ringen"))])
    for city, word in (("terraces", "klattrande"), ("level", "platt")):
        both = city == "level"
        words, clock = ["weather clear"], 7.0
        for group, hour in (("0930", 9.5), ("13", 13.0), ("15", 15.0), ("1736", 17.6)):
            some = of(group, "avgör") if both else of(group)
            words += leap(hour - clock) + shots(some)
            clock = hour + len(some) * SHOT / HOUR
        run("55-b-platser", f"platser-dag-{word}", city, "dayspring", 0, words, 1500)
    for city, word in (("terraces", "klattrande"), ("level", "platt")):
        run("55-b-platser", f"tak-och-mark-{word}", city, "high_wick", 0, ["weather clear", "sleep-sim 10", *shots(of("tak") if city == "terraces" else of("tak", "avgör"))])
    there = lambda c, city: c["stad"] == "båda" or (c["stad"] == "klättrande") == (city == "terraces")
    for city, word in (("terraces", "klattrande"), ("level", "platt")):
        some = lambda light: [c for c in always if there(c, city) and light in c["tid"].split()]
        own = lambda group: of(group) if city == "terraces" else of(group, "avgör")
        run("55-c-ljus", f"alltid-dag-{word}", city, "high_wick", 0, ["weather clear", "sleep-sim 10", *shots(some("dag"))])
        first, last = [c for c in always if there(c, city) and c["tid"] == "19:30"], [c for c in always if there(c, city) and c["tid"] == "19:51"]
        wait = max(1.0, 0.35 * HOUR - (len(first) + len(some("kväll"))) * SHOT)
        run("55-c-ljus", f"kvall-{word}", city, "lamplight", 1000 if city == "terraces" else 0,
            ["weather clear", f"sleep-sim {1.5 * HOUR:.0f}", *shots(first + some("kväll")), *([f"sleep-sim {wait:.0f}", *shots(last)] if last else []), *shots(own("kväll"))], 1800)
        run("55-c-ljus", f"natt-{word}", city, "snuffing", 0, ["weather clear", *leap(2.4), *shots(some("natt") + own("natt"))])
        run("55-c-ljus", f"regn-{word}", city, "high_wick", 0, ["weather rain 0.7", "sleep-sim 60", *shots(some("regn") + own("regn"))])
    run("55-d-byte", "byte-pa-hall", "terraces", "high_wick", 0, ["weather clear", "sleep-sim 10", *shots(of("byte"))], 900)
    cut = [[s + f"-{i}" for s in shots(of("folk"))] for i in (1, 2, 3)]
    run("55-e-folk", "cut-1000", "terraces", "dayspring", 1000, ["weather clear", f"sleep-sim {3 * HOUR:.0f}", *cut[0], "sleep-sim 63", *cut[1], "sleep-sim 63", *cut[2]], 1800)

    # Den enkla formen på håll. Dag 2 klockan 13, som bilderna av muren i 54, så att de går att lägga bredvid.
    noon = ["weather clear", *leap(6.0)]
    run("55-g-hall", "hall-muren-klattrande", "terraces", "dayspring", 0, noon + shots(of("muren")), day=2)
    run("55-g-hall", "hall-muren-fin-klattrande", "terraces", "dayspring", 0, noon + shots(of("muren"), "-fin"), day=2, lever=" CATHEDRAL_FINE_EVERYWHERE=1")
    run("55-g-hall", "hall-gator-klattrande", "terraces", "dayspring", 0, noon + shots(of("gator")), day=2)
    run("55-g-hall", "hall-platt", "level", "dayspring", 0, noon + shots(of("muren", "avgör") + of("gator", "avgör")), day=2)

    # Diset: som det är, med `CATHEDRAL_FAIR_HAZE=1.25` och med det gamla (`CATHEDRAL_DARK_HAZE`), efter varandra. Raderna är de i
    # `scripts/integr/indata/55/dis-korningar.tsv`; det som dömer ljusa hus och tak på håll kommer först, och den platta staden allra först.
    haze = [tuple(row.values()) for row in rows("dis-55.tsv")]
    first = [f"dis-dag{lever}-{city}" for city in ("platt", "klattrande") for lever in ("", "-125", "-forut")] + ["dis-kvall-klattrande", "dis-kvall-forut-klattrande"]
    haze.sort(key=lambda row: first.index(row[1]) if row[1] in first else len(first))
    made += [("55-f-dis", *row[1:]) for row in haze]

    total = 0
    for job, name, city, limit, office, day, env, text in made:
        n = text.count("; shot ")
        total += n
        print(f"{job:14} {name:28} {city:9} {office:10} {n:3} bilder")
    print(f"{len(made)} körningar, {total} bilder")
    if "--lista" not in sys.argv:
        with open(HERE / "korningar-55.tsv", "w", encoding="utf8", newline="") as file:
            out = csv.writer(file, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\")
            out.writerow(("jobb", "namn", "stad", "tak_s", "kontor", "dag", "miljo", "CATHEDRAL_DRIVE"))
            out.writerows(made)


if __name__ == "__main__":
    main()
