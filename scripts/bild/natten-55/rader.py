#!/usr/bin/env python3
"""Gör nattens rader: `matning.tsv` (fartmätningen, med `matkameror.tsv`), `portar.tsv` och `bilder.tsv` (bilderna i den ordning de ska tas).

    python3 scripts/bild/natten-55/rader.py

Kamerorna och bildkörningarna kommer ur `scripts/bild/indata/kameror-55.tsv` och `korningar-55.tsv`. Raderna är redan
gjorda och incheckade: skriptet behövs bara om något ska ändras.
"""
import csv
from pathlib import Path

HERE = Path(__file__).resolve().parent
DATA = HERE.parent / "indata"
START_S, ACTION_S, HOUR_S = 40, 0.5, 150

# Sträckorna vid muren, varannan i A och varannan i B i den ordning de ligger runt staden, så att två grannar aldrig stängs av
# samtidigt. C är fronterna mitt emot.
A = "masons wheels muster fire rakers leases river_gates boat watch loads yarn corner mended ovens shores slips"
B = "stone_gate kiln sleeper moulds bakers low_leases reed bark river barrow byre west alley saddles stair sacks"
C = "masons kiln moulds river_gates loads sacks bark"
OFF = {"utan-a": [f"wall_{n}" for n in A.split()], "utan-b": [f"wall_{n}" for n in B.split()], "utan-c": [f"across_{n}" for n in C.split()]}

# Först tre platser för antalet meshar, sedan ringen. De tre där ärendena går förbi ligger i mitten: då är klockan omkring 13:30,
# och folk går bara ärenden mellan 12:30 och 15:30. Efter namnet: vilka sträckor kameran mäter.
OVER = [("himlen", "tp -46 70 72 90 89"), ("tornet", "tp -46 55.35 72 90 -10"), ("wickmarket", "tp -17.4 0.95 262 0 -4")]
FIRST = {"kv-N-03": "wall_masons across_masons", "mf-stone_gate-trappan": "wall_stone_gate", "mf-wheels-kvN06": "wall_wheels", "kv-N-07": "wall_kiln across_kiln",
         "mf-muster-kvN09": "wall_muster", "mf-fire-kvO01": "wall_fire", "kv-O-03": "wall_moulds across_moulds", "mf-rakers-kvO04": "wall_rakers",
         "mf-bakers-kvO06": "wall_bakers", "mf-leases-ovan": "wall_leases", "kv-O-07": "wall_low_leases across_river_gates"}
ERRANDS = {"kv2-V-05": "wall_saddles", "cut-syd": "", "cut-mitt": ""}
LAST = {"mf-river_gates-kvO08": "wall_river_gates", "SM13-baten": "wall_boat", "mitt-bark-b2": "wall_bark across_bark", "kv-S-07": "wall_river",
        "SM04-bommen": "wall_loads", "kv-S-08": "wall_barrow across_loads", "kv2-V-03": "wall_shores", "kv-V-01": "wall_stair", "SM07-tapporna": "wall_slips",
        "SM05-sackarna": "wall_sacks across_sacks"}
STAY, STAY_ERRANDS = 14, 20

# Bilderna, de viktigaste först. Bryts natten är det de sista som fattas.
ORDER = """platser-dag-klattrande ringen-dag-1000 kvall-klattrande natt-klattrande regn-klattrande tak-och-mark-klattrande platser-dag-platt
byte-pa-hall hall-gator-klattrande hall-muren-klattrande cut-1000 dis-dag-platt dis-dag-125-platt dis-dag-forut-platt dis-dag-klattrande dis-dag-125-klattrande
dis-dag-forut-klattrande natt-platt kvall-platt regn-platt tak-och-mark-platt alltid-dag-klattrande alltid-dag-platt hall-platt
hall-muren-fin-klattrande dis-kvall-klattrande dis-kvall-forut-klattrande dis-morgon-klattrande dis-morgon-forut-klattrande dis-eftermiddag-klattrande
dis-eftermiddag-forut-klattrande dis-kvall-platt dis-kvall-forut-platt""".split()


def rows(name):
    with open(DATA / name, encoding="utf8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def lasts(drive):
    """Sekunder för ett manus: pauserna, en halv sekund för varje steg och starten."""
    steps = [step.split() for step in drive.split(";") if step.strip()]
    return START_S + ACTION_S * len(steps) + sum(float(s[1]) for s in steps if s[0] in ("sleep", "sleep-sim"))


def write(name, head, made):
    with open(HERE / name, "w", encoding="utf8", newline="") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\")
        out.writerow(head)
        out.writerows(made)


def measuring():
    at = {c["namn"]: f"tp {c['x']} {c['y']} {c['z']} {c['yaw']} {c['pitch']}" for c in rows("kameror-55.tsv")}
    here = lambda names, stay: [f"{at[name]}; sleep {stay}" for name in names]
    begin = ["wait-online", "weather clear", "sleep-sim 10"]
    over = [f"{tp}; sleep {STAY}" for _, tp in OVER]
    before = over + here(FIRST, STAY)
    tour = "; ".join([*begin, *before, *here(ERRANDS, STAY_ERRANDS), *here(LAST, STAY), "quit"])
    # Lika långt fram på dagen som i hela rundan.
    wait = 10 + len(before) * (STAY + 2 * ACTION_S)
    errands = "; ".join([*begin[:2], f"sleep-sim {wait:.0f}", *here(ERRANDS, STAY_ERRANDS), "quit"])
    short = "; ".join([*begin, *over, "quit"])
    off = lambda key: "CATHEDRAL_NO_FRONTS=" + ",".join(OFF[key])
    less = "CATHEDRAL_NO_LANTERNS=all CATHEDRAL_NO_GREEN=1 CATHEDRAL_NO_TANNERS=1 CATHEDRAL_NO_SKINNERS=1 CATHEDRAL_NO_LOFT=1 CATHEDRAL_NO_WEST=1"
    runs = [
        ("55", "55", "", tour), ("54", "54", "", tour), *[(key, "55", off(key), tour) for key in OFF],
        # De två efter varandra och med samma manus. Mot den långa rundan går det inte att jämföra: i de första två varven väntade
        # spelet 0,6 ms längre på renderaren i den korta körningen, vid samma kameror och med lika mycket att rita.
        ("med-arenden", "55", "", errands), ("utan-arenden", "55", "CATHEDRAL_NO_VISITS=1", errands),
        ("utan-fronter", "55", "CATHEDRAL_NO_FRONTS=all", short), ("utan-mer", "55", "CATHEDRAL_NO_FRONTS=all " + less, short),
    ]
    write("matning.tsv", ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE"), [(n, b, s, round(lasts(d)), d) for n, b, s, d in runs])
    cameras = [(name, tp[3:], "") for name, tp in OVER] + [(n, at[n][3:], what) for n, what in (FIRST | ERRANDS | LAST).items()]
    write("matkameror.tsv", ("namn", "tp", "mater"), cameras)
    lap = sum(lasts(d) for *_, d in runs)
    print(f"mätning: {len(cameras)} kameror, {len(runs)} körningar per varv, {lap / 60:.0f} min per varv, {4 * lap / 60:.0f} min för fyra")


def gates():
    """Porttrådens rader, `scripts/integr/indata/portvalven.json` på dess gren (`191b61e0`): samma ställe i alla fyra valven."""
    at = ["331 0.95 95 -90 -14", "-338 0.95 -95 90 -14", "-25 0.95 341.5 180 -14", "11 0.95 -450 0 -14", "331 0.95 95 -90 -14"]
    drive = "; ".join(["wait-online", "weather clear", "sleep-sim 10", *[f"tp {tp}; sleep 20" for tp in at], "quit"])
    runs = [("porten", "55", "", round(lasts(drive)), drive), ("utanportar", "55", "CATHEDRAL_OLD_GATES=1", round(lasts(drive)), drive)]
    write("portar.tsv", ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE"), runs)
    print(f"portar: {8 * 2 * lasts(drive) / 60:.0f} min för åtta varv")


def pictures():
    made = {row["namn"]: row for row in rows("korningar-55.tsv")}
    assert set(ORDER) == set(made) and len(ORDER) == len(made), set(made) ^ set(ORDER)
    out, clock, many = [], 0, 0
    for nr, name in enumerate(ORDER, 1):
        row = made[name]
        drive, shots = row["CATHEDRAL_DRIVE"], row["CATHEDRAL_DRIVE"].count("; shot ")
        clock, many = clock + lasts(drive), many + shots
        out.append((nr, name, row["stad"], row["kontor"], row["dag"], row["miljo"], shots, round(lasts(drive)), drive))
        print(f"{nr:3} {name:34} {shots:3} bilder  {lasts(drive) / 60:4.1f} min   summa {many:3} bilder, {clock / 60:4.0f} min")
    write("bilder.tsv", ("nr", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), out)


if __name__ == "__main__":
    measuring()
    gates()
    pictures()
