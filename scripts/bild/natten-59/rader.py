#!/usr/bin/env python3
"""Gör raderna till den gemensamma natten för bygge 56 till 59: `matning.tsv` med `matkameror.tsv`, `vem-spakar.tsv`, `glesa.tsv`, `bilder.tsv` i den
ordning de ska tas, och `samma.tsv` med de bilder som inte tas för att de redan finns i en annan rad.

    python3 scripts/bild/natten-59/rader.py

Allt för 56 till 58 tas som det står i `natten-58`, och ändras inte här. Det nya i 59 står i `kameror.tsv` och i den här filen. Alla nya lägen är
sedda i den klättrande stadens riktiga former i bygge 59. Allt är redan gjort och incheckat: skriptet behövs bara om något ska ändras.
"""
import importlib.util
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("natten58", HERE.parent / "natten-58/rader.py")
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)
old.HERE = HERE  # dit `old.write` skriver

SIZE, CROWD, shots, forward, until = old.SIZE, old.CROWD, old.shots, old.forward, old.until
# De femton filerna med fronter som är nya i 59. `west_cut_link` fanns i 57 och har fått fyra väggar till.
NEW = ("south_service", "south_service_low", "north_service", "weigh_north_lane", "tallage_to_gradine", "needle_foot", "apse_lane",
       "east_residential_2", "east_wall_upper", "east_wall_lower", "maren_north_lane", "loft_lane", "stone_west_spur", "sluice_lane", "shambles_lane")
CAMERAS = old.rows(HERE / "kameror.tsv")


def of(group):
    return [(row["namn"], row["tp"]) for row in CAMERAS if group in row["grupper"].split()]


# ---- Mätningen -----------------------------------------------------------------------------------------------------------

MEASURED = old.MEASURED + of("fart")


def measuring():
    drive = old.tour(MEASURED)
    head = ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE")
    old.write("matning.tsv", head, [(name, name, "", round(old.lasts(drive)), drive) for name in ("59", "55")])
    was = {row["namn"]: row["plan"] for row in old.rows(HERE.parent / "natten-58/matkameror.tsv")}
    old.write("matkameror.tsv", ("namn", "tp", "plan"), [(*place, was.get(place[0], "59")) for place in MEASURED])
    # Bara om något ställe är sämre än 55 (`natt.py`, `blame`): körningarna som säger vilket bygge det kommer från.
    without = lambda names: "CATHEDRAL_NO_FRONTS=" + ",".join(names)
    old.write("vem-spakar.tsv", ("namn", "bygge", "spak"), [("59", "59", ""), ("55", "55", ""), ("56", "56", ""), ("utan-59", "59", without(NEW)),
                                                           ("utan-nya", "59", without(old.NEW + NEW)), ("utan-tyg", "59", old.NO_CLOTH)])
    lap = 2 * old.lasts(drive) / 60
    print(f"mätning: {len(MEASURED)} kameror, två körningar per varv, {lap:.0f} min per varv, {4 * lap:.0f} min för fyra och {8 * lap:.0f} för åtta")
    old.write("glesa.tsv", head, [(row["namn"], "59", row["spak"], row["sekunder"], row["CATHEDRAL_DRIVE"]) for row in old.rows(HERE.parent / "natten-58/glesa.tsv")])


# ---- Bilderna av det nya i 59 --------------------------------------------------------------------------------------------

# Eldkorgarna som är flyttade, och den vid Wool Gate som står där den stod.
FIRES = [("eld-stone", "326 0.91 93 -90 3"), ("eld-river", "-330 0.91 -106 54 2"), ("eld-reed", "-302.5 0.91 -371.5 18 0"), ("eld-harne", "11 0.91 -453 -34 0")]
# Grigor Vell (`p000v`) går hem när klockan slår 21, och är framme vid sin dörr på Fabric Way 32 s senare, 21:13, i båda städerna (räknat med
# `cathedral-headless`). Han går dit klockan 18 också, men då är det för ljust: rummet får sitt ljus först från 19:26, och hela ljuset från 20:17.
HOME = "300.5 0.91 99 180 0"
# De som arbetar, från sidan på 4 m och händerna på nära håll: eldarna och glaset i Cinder Row, städet, saxen och tyget i hallarna, graven.
AT_WORK = (("p004j", 90), ("p004i", -90), ("sv3n1", 90), ("p006k", -90), ("p006l", 90), ("a8ewf", 90))
IDLE = ("p006e", "p004k")


def sun():
    """Soluret klockan 09, 12 och 15, från ett och samma ställe."""
    at = dict(of("egna"))["solur"]
    drive = f"wait-online; weather clear; tp {at}; {forward(300 - 2)}; sleep 1; shot solur-09"
    for office, seconds in (("12", 750), ("15", 1200)):
        left = seconds - old.clock(drive)
        drive += f"; {forward(left)}; sleep 1; shot solur-{office}"
    return f"{drive}; quit"


def fires(seconds, last=""):
    return f"wait-online; weather clear; {forward(seconds)}; sleep 1; {shots(FIRES)}; {last}quit"


def dusk():
    """Klockan 19:30 eldkorgarna, 19:38 de nya gatorna och sakerna i lyktljus."""
    return f"wait-online; weather clear; {forward(225)}; sleep 1; {shots(FIRES)}; {shots([(f'kvall-{name}', at) for name, at in of('kvall')])}; quit"


def near():
    """`nacke-nara` ur 55, och därefter de som arbetar och de som står. Alla är på sina platser klockan 10:00."""
    drive = next(row["CATHEDRAL_DRIVE"] for row in old.rows(old.DATA / "nacke-nara.tsv")).removesuffix("; quit")
    for who, side in AT_WORK:
        drive += f"; frame {who} 4 {side}; sleep 1.5; shot arbete-{who}-sida; frame {who} 1.4 {side // 2}; sleep 0.5; shot arbete-{who}-hander"
    for who in IDLE:
        drive += f"; frame {who} 1.4 15; sleep 1; shot star-{who}-hander; frame {who} 3 30; sleep 0.5; shot star-{who}"
    return f"{drive}; quit"


def dresses():
    """Alla sätt att klä sig, fram- och bakifrån, och sedan kjolar som går, i en folksamling."""
    ranks = [(f"rad-{k}-{side}-{n}", f"{x} 0.95 {z:.1f} {yaw} -6") for k in range(6) for side, z, yaw in (("fram", 96.6 + 4 * k, 180), ("bak", 103.4 + 4 * k, 0)) for n, x in enumerate((-5.6, 0, 5.6), 1)]
    return f"wait-online; weather clear; sleep-sim 30; {shots(ranks)}; quit"


def crowd():
    walking = "; ".join(f"frame @resident-moving 3 {side}; sleep 0.2; shot gar-{k}-a; frame @last 3 {side}; shot gar-{k}-b; frame @last 3 {side}; shot gar-{k}-c" for k, side in enumerate((90, -90, 180, 45), 1))
    return f"wait-online; weather clear; sleep-sim 90; {shots(of('folk'))}; tp -17.4 0.95 262 0 -4; sleep 2; shot wickmarket; {walking}; quit"


def door():
    """Dörren från 6 s innan han är framme till 11 s efter, en bild varje halv sekund."""
    return f"wait-online; weather clear; tp {HOME}; sleep-sim 25; {'; '.join(f'shot hem-{k:02}' for k in range(34))}; quit"


def pictures():
    plain = lambda places, wait=30, weather="clear": f"wait-online; weather {weather}; sleep-sim {wait}; {shots(places)}; quit"
    day = lambda name, town, office, env, drive, date="3": (name, town, office, date, env, drive)
    new = [
        day("nya-egna-klattrande", "terraces", "high_wick", SIZE, plain(of("egna"))),
        day("nya-gator-klattrande", "terraces", "high_wick", SIZE, plain(of("gator"))),
        day("nya-platt", "level", "high_wick", SIZE, plain(of("platt"))),
        day("nya-byte-klattrande", "terraces", "high_wick", SIZE, plain(of("byte"))),
        day("nya-regn-klattrande", "terraces", "high_wick", SIZE, plain(of("regn"), 60, "rain 0.8")),
        day("nya-eftermiddag-klattrande", "terraces", "waning", SIZE, plain(of("eftermiddag"), 70)),
        day("nya-kvall-klattrande", "terraces", "lamplight", SIZE, dusk()),
        day("eldar-1930-platt", "level", "lamplight", SIZE, fires(225)),
        day("eldar-2200-klattrande", "terraces", "snuffing", SIZE, fires(150, f"{shots([(f'natt-{name}', at) for name, at in of('natt')])}; ")),
        day("eldar-2200-platt", "level", "snuffing", SIZE, fires(150)),
        day("hemdorren-klattrande", "terraces", "snuffing", SIZE, door()),
        day("solur-klattrande", "terraces", "dayspring", SIZE, sun()),
        day("klader-rader", "terraces", "high_wick", f"{SIZE} CATHEDRAL_BODY_LINEUP=6", dresses()),
        day("nya-folk-klattrande", "terraces", "high_wick", CROWD, crowd()),
        day("figurer-nara", "terraces", "dayspring", SIZE, near()),
    ]
    was = [(row["del"], tuple(row[k] for k in ("namn", "stad", "kontor", "dag", "miljo", "CATHEDRAL_DRIVE"))) for row in old.rows(HERE.parent / "natten-58/bilder.tsv")]
    # `figurer-nara` har `nacke-nara` i sig: båda väntar sju minuter på att folk ska komma till sina platser.
    parts = {part: [row for at, row in was if at == str(part) and row[0] != "nacke-nara"] for part in (1, 2, 3)}
    parts[1] += new
    out, clock_s, many, nr = [], 0, 0, 0
    for part, made in parts.items():
        began, before = clock_s, many
        for name, town, office, date, env, drive in made:
            nr += 1
            names = [step[1] for step in old.steps(drive) if step[0] == "shot"]
            assert len(names) == len(set(names)), (name, [n for n in names if names.count(n) > 1])
            clock_s, many = clock_s + old.lasts(drive), many + len(names)
            out.append((nr, part, name, town, office, date, env, len(names), round(old.lasts(drive)), drive))
            print(f"{part} {nr:3} {name:34} {len(names):3} bilder  {old.lasts(drive) / 60:4.1f} min   summa {many:3} bilder, {clock_s / 60:4.0f} min")
        print(f"del {part}: {many - before} bilder, {(clock_s - began) / 60:.0f} min")
    old.write("bilder.tsv", ("nr", "del", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), out)
    (HERE / "samma.tsv").write_bytes((HERE.parent / "natten-58/samma.tsv").read_bytes())


if __name__ == "__main__":
    measuring()
    pictures()
