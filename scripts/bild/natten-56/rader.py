#!/usr/bin/env python3
"""Gör raderna till natten med bygge 56: `matning.tsv` (med `matkameror.tsv`), `portar.tsv` och `bilder.tsv` (i den ordning de ska tas).

    python3 scripts/bild/natten-56/rader.py

Fem trådar har skrivit var sin körplan. Deras rader hämtas oförändrade ur `indata/korningar-bildsprak.tsv`, `natten-tyg/bilder.tsv`,
`scripts/afar/bilder.tsv`, `indata/nacke-nara.tsv` och `indata/korningar-55.tsv`. Portarna på natten och gatan mot Wickmarket hade bara kameror eller en lista att
titta på: de raderna görs här. Allt är redan gjort och incheckat: skriptet behövs bara om något ska ändras.
"""
import csv
from pathlib import Path

HERE = Path(__file__).resolve().parent
DATA = HERE.parent / "indata"
START_S, ACTION_S = 40, 0.5
SIZE = "CATHEDRAL_EXTRA_NPCS=0 CATHEDRAL_DRIVE_RES=1920x1080"

# ---- Mätningen -----------------------------------------------------------------------------------------------------------

STAY = 14
# De fem första mäter tyget och tas också i `utan-tyg`. De fyra nästa och de fem mäter katedralen på håll, `fin-kyrka`. Alla körningar
# börjar likadant, så att en plats alltid mäts på samma tid av dagen. Sist portarna och ringen runt staden.
CLOTH = [("wickmarket", "-17.4 0.95 262 0 -4"), ("cut-bell", "-215.5 0.91 -166 180 7"), ("cut-mitt", "-212.9 0.91 150 180 3"),
         ("under-cut", "-203.2 0.91 -73 80 38"), ("under-wick", "-5.84 0.91 263.5 165 36.7")]
CHURCH = [("himlen", "-46 70 72 90 89"), ("vaster", "-247.2 0.95 47.6 -79 8"), ("hojden", "0 40 330 0 -4"), ("gradine", "2 0.9 173 180 -10")]
GATES = [("valv-harne", "11 0.95 -450 0 -14"), ("valv-wool", "-25 0.95 341.5 180 -14"), ("valv-stone", "331 0.95 95 -90 -14"), ("valv-river", "-338 0.95 -95 90 -14")]
# De fyra sista är de ställen där 55 kostade mest i sitt första varv.
REST = [("tornet", "-46 55.35 72 90 -10"), ("tavlan", "-135.51 0.91 201.09 166 2"), ("cut-syd", "-212.9 0.91 97.1 180 3"),
        ("bagarna", "-14.56 0.9 -447.14 54.2 -0.1"), ("overlaten", "315.63 0.9 -157.39 -29.1 -0.5"), ("tapporna", "319.0 0.9 284.0 -92.0 -6.0"),
        ("sluttningen", "-82.4 0.91 -445.7 91.4 3.0")]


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


def measuring():
    tour = lambda places: "; ".join(["wait-online", "weather clear", "sleep-sim 10", *[f"tp {at}; sleep {STAY}" for _, at in places], "quit"])
    far = CLOTH + CHURCH
    every = far + GATES + REST
    runs = [("56", "56", "", tour(every)), ("55", "55", "", tour(every)), ("utan-tyg", "56", "CATHEDRAL_NO_SHEER=1", tour(CLOTH)),
            ("fin-kyrka", "56", "CATHEDRAL_FINE_EVERYWHERE=3", tour(far)), ("glesa-vaggar", "56", "CATHEDRAL_FAR_WALLS=1", tour(far))]
    write("matning.tsv", ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE"), [(n, b, s, round(lasts(d)), d) for n, b, s, d in runs])
    write("matkameror.tsv", ("namn", "tp", "mater"), [(name, at, " ".join(what for what, places in (("tyg", CLOTH), ("kyrka", far)) if (name, at) in places)) for name, at in every])
    lap = sum(lasts(d) for *_, d in runs)
    print(f"mätning: {len(every)} kameror, {len(runs)} körningar per varv, {lap / 60:.0f} min per varv, {8 * lap / 60:.0f} min för åtta")
    # Porttrådens rader, `scripts/integr/indata/portvalven.json`: bara om svaret saknas från natten med 55.
    at = ["331 0.95 95 -90 -14", "-338 0.95 -95 90 -14", "-25 0.95 341.5 180 -14", "11 0.95 -450 0 -14", "331 0.95 95 -90 -14"]
    drive = "; ".join(["wait-online", "weather clear", "sleep-sim 10", *[f"tp {tp}; sleep 20" for tp in at], "quit"])
    runs = [("porten", "56", "", round(lasts(drive)), drive), ("utanportar", "56", "CATHEDRAL_OLD_GATES=1", round(lasts(drive)), drive)]
    write("portar.tsv", ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE"), runs)
    print(f"portar: {8 * 2 * lasts(drive) / 60:.0f} min för åtta varv")


# ---- Bilderna ------------------------------------------------------------------------------------------------------------

def shots(places, wait=1.5):
    return "; ".join(f"tp {at}; sleep {wait}; shot {name}" for name, at in places)


# Från gatan, utifrån och tätt inpå, i Wool Gate och Harne Gate. Samma kameror som när portarna dömdes i 53.
ARCHES = [("wool-stad", "-22 0.95 324 180 11"), ("wool-nara", "-24.5 0.95 350 180 12"), ("wool-ut", "-26.5 0.95 386 0 12"), ("wool-ut-nara", "-24.5 0.95 366 0 12"),
          ("harne-stad", "13.0 0.95 -434 2 12"), ("harne-nara", "10.5 0.95 -459 0 25"), ("harne-ut", "9.0 0.95 -495 180 12"), ("harne-ut-nara", "10.5 0.95 -477 180 20"),
          ("harne-gluggen", "6 0.95 -462 -62 3")]
# På var sida om bytet till den enkla formen, från landet.
FAR = [("wool-byte-nara", "-24.5 22 471.5 0 -7"), ("wool-byte-hall", "-24.5 22 477 0 -7"), ("harne-byte-nara", "10.5 22 -580 180 -7"), ("harne-byte-hall", "10.5 22 -585.5 180 -7")]
# Soldaterna ska stå på stadens sida om bladen i Stone Gate, och ingen i dem.
LEAVES = [("stone-soldaterna", "329 0.95 95 -90 0"), ("stone-stad", "318 0.95 97 -90 6"), ("stone-ut", "372 0.95 95.5 90 5"), ("river-stad", "-334 0.95 -95 90 2"), ("river-ut", "-376 0.95 -96 -90 5")]
# Sex steg om 15 cm mot de dubbla stängerna i Harne Gates spets: flimrar de?
FLICKER = [(f"harne-flimmer-{i}", f"10.5 0.95 {-440 - 0.15 * i:.2f} 0 16") for i in range(6)]
# Nyckeln, tavlan och ugnsjärnen på vägen från The Cut till Wickmarket.
STREET = [("nyckeln-torget", "-49 0.91 227.5 62 5"), ("nyckeln-nara", "-55.16 0.91 227.6 143.5 2"), ("tavlan", "-135.51 0.91 201.09 166 2")]


def on_foot():
    """Utifrån och in på natten i båda portarna: ropet, gallret halvvägs, uppe, in till fots, och nere igen bakom en.
    `tp` flyger och `key Quote` ställer ner en. Ingen ruta får öppnas före, för då svarar O inte i ett dolt fönster."""
    out = []
    for gate, outside, back in (("wool", "-24.5 0.95 364.5 0 8", "-24.5 0.95 340 180 11"), ("harne", "10.5 0.95 -474.7 180 8", "10.5 0.95 -450 0 11")):
        out += [f"tp {outside}; key Quote; sleep 1.5; shot rop-{gate}-1-nere; key KeyO; sleep 2.5; shot rop-{gate}-2-halvvags; sleep 5.5; shot rop-{gate}-3-uppe",
                f"hold KeyW 2.2; shot rop-{gate}-4-inne; tp {back}; sleep 0.5; shot rop-{gate}-5-gar-ner; sleep 0.5; shot rop-{gate}-6-gar-ner; sleep 7; shot rop-{gate}-7-nere"]
    return "; ".join(out)


def evening():
    """Lyktljuset klockan 19:42 på gatan och i portarna, och sedan gallret i Wool Gate när klockan slår 21, 450 s in i körningen:
    fjorton bilder på 21 s, från sju sekunder före."""
    head = "wait-online; weather clear; sleep-sim 255; " + shots([(f"kvall-{n}", at) for n, at in ARCHES[:1] + ARCHES[4:5] + STREET])
    gone = lasts(head) - START_S
    wait = f"tp -22 0.95 324 180 11; sleep-sim {443 - gone - 2 * ACTION_S:.1f}"
    return f"{head}; {wait}; " + "; ".join(f"sleep 0.5; shot wool-21-{i:02}" for i in range(14)) + "; quit"


def pictures():
    clear = lambda places, wait=30: f"wait-online; weather clear; sleep-sim {wait}; {shots(places)}; quit"
    down, half = "CATHEDRAL_WOOL_GATE=0 CATHEDRAL_HARNE_GATE=0", "CATHEDRAL_WOOL_GATE=0.5 CATHEDRAL_HARNE_GATE=0.5"
    gates = [
        ("portar-natt-klattrande", "terraces", "snuffing", SIZE, clear(ARCHES + LEAVES + FAR, 75)),
        ("portar-rop-klattrande", "terraces", "snuffing", SIZE, f"wait-online; weather clear; sleep-sim 30; {on_foot()}; quit"),
        ("portar-dag-klattrande", "terraces", "high_wick", SIZE, clear(ARCHES + FAR + FLICKER)),
        ("portar-dag-nere-klattrande", "terraces", "high_wick", f"{SIZE} {down}", clear(ARCHES + FAR)),
        ("portar-dag-halv-klattrande", "terraces", "high_wick", f"{SIZE} {half}", clear(ARCHES)),
        ("portar-kvall-klattrande", "terraces", "lamplight", SIZE, evening()),
        ("portar-natt-platt", "level", "snuffing", SIZE, clear(ARCHES + LEAVES + FAR, 75)),
        ("portar-rop-platt", "level", "snuffing", SIZE, f"wait-online; weather clear; sleep-sim 30; {on_foot()}; quit"),
        ("portar-dag-platt", "level", "high_wick", SIZE, clear(ARCHES + FAR)),
        ("gatan-dag-klattrande", "terraces", "high_wick", SIZE, clear(STREET)), ("gatan-dag-platt", "level", "high_wick", SIZE, clear(STREET)),
    ]
    own = {name: dict(namn=name, stad=town, kontor=office, dag="3", miljo=env, CATHEDRAL_DRIVE=drive) for name, town, office, env, drive in gates}
    cloth = {row["namn"]: row for row in rows(HERE.parent / "natten-tyg/bilder.tsv")}
    style = {f"stil-{row['namn']}": row for row in rows(DATA / "korningar-bildsprak.tsv")}
    nape = {row["namn"]: row for row in rows(DATA / "nacke-nara.tsv")}
    always = {row["namn"]: row for row in rows(DATA / "korningar-55.tsv") if row["namn"].startswith("alltid-")}
    church = {f"kyrkan-{row['namn']}": row for row in rows(HERE.parents[1] / "afar/bilder.tsv")}
    timed = [name for name in style if name.startswith("stil-fart-")]
    first = [name for name in cloth if name.startswith(("tyg-eftermiddag-klattrande", "tyg-middag-klattrande", "tyg-kvall-klattrande"))]
    # De viktigaste först. Efter `part` kommer det som tas sist och först stryks.
    part = [*own, *first, *[name for name in style if name not in timed], *church, *nape, *always, *timed]
    order = part + [name for name in cloth if name not in first]
    every = own | cloth | style | church | nape | always
    assert len(order) == len(set(order)) == len(every), set(every) ^ set(order)
    out, clock, many = [], 0, 0
    for nr, name in enumerate(order, 1):
        row, drive = every[name], every[name]["CATHEDRAL_DRIVE"]
        count = drive.count("; shot ")
        clock, many = clock + lasts(drive), many + count
        out.append((nr, name, row["stad"], row["kontor"], row["dag"], row["miljo"], count, round(lasts(drive)), drive))
        print(f"{nr:3} {name:34} {count:3} bilder  {lasts(drive) / 60:4.1f} min   summa {many:3} bilder, {clock / 60:4.0f} min{'   <- SPLIT' if nr == len(part) else ''}")
    write("bilder.tsv", ("nr", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), out)


if __name__ == "__main__":
    measuring()
    pictures()
