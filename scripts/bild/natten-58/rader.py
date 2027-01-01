#!/usr/bin/env python3
"""Gör raderna till den gemensamma natten för bygge 56, 57 och 58: `matning.tsv` med `matkameror.tsv`, `vem-spakar.tsv`, `glesa.tsv`, `bilder.tsv` i den
ordning de ska tas, och `samma.tsv` med de bilder som inte tas för att de redan finns i en annan rad.

    python3 scripts/bild/natten-58/rader.py

Kamerorna hämtas där de redan står: `natten-56/rader.py`, `natten-57/kameror.tsv`, `natten-tyg/bilder.tsv`, `scripts/afar/bilder.tsv` och
`indata/`. Bara Reed Postern har egna här. Alla lägen är sedda i stadens riktiga former i bygge 58, i båda städerna. Allt är redan gjort
och incheckat: skriptet behövs bara om något ska ändras.
"""
import csv
import importlib.util
import itertools
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
DATA = HERE.parent / "indata"
spec = importlib.util.spec_from_file_location("natten56", HERE.parent / "natten-56/rader.py")
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)

SIZE = "CATHEDRAL_EXTRA_NPCS=0 CATHEDRAL_DRIVE_RES=1920x1080"
CROWD = "CATHEDRAL_EXTRA_NPCS=1000 CATHEDRAL_DRIVE_RES=1920x1080"
NO_CLOTH = "CATHEDRAL_NO_SHEER=1"
GATES = ("CATHEDRAL_WOOL_GATE", "CATHEDRAL_HARNE_GATE", "CATHEDRAL_REED_POSTERN")
# De sexton filerna med fronter som är nya i 57.
NEW = ("reed_cross", "river_east_lane", "eelback", "cut_south_mid", "river_ward_cross", "cut_south_west", "west_cut_link",
       "wick_north", "west_residential_1", "west_residential_2",
       "north_east_arc", "north_arc_upper", "north_inner_wall", "north_ring_lower", "east_inner_wall", "east_ring_lower")
# Tre av tygets kameror är flyttade: två stod inne i ett hus, och den tredje såg en duk som en ny front i 57 har tagit bort (`dorr-sol`
# på eftermiddagen). De nya lägena är sedda i stadens former, och den nya duken har solen på sig klockan 15:28.
MOVED = {"-50.26 0.91 292.25 105 30": "-90.03 0.91 319.35 20.7 30",
         "-312.5 0.91 -82 0 25": "-314 0.91 -95.5 170 26", "-231.35 0.91 50.92 -150 44": "-229.6 0.91 51.2 -150 46"}
STAY = 14
START_S, ACTION_S = 15, 0.5  # uppmätt 2026-12-31: 9 s till första steget, och en sömn tar precis sin tid


# ---- Reed Postern --------------------------------------------------------------------------------------------------------

# Samma mått som i `src/city/gates/postern.rs`: tornets mitt, vägen in mot staden och tvärs över gången.
MIDDLE, INTO, ACROSS = (-318.5, -374.5), (0.992546, -0.121869), (0.121869, 0.992546)
INWARD, OUTWARD = -83.0, 97.0


def reed(d, v, yaw=None, pitch=0.0, to=None, up=0.95):
    """Ett läge `d` meter in mot staden från tornets mitt och `v` åt sidan. `to` är en punkt i samma mått att titta mot."""
    x, z = (MIDDLE[k] + INTO[k] * d + ACROSS[k] * v for k in (0, 1))
    if to:
        dx, dz = (MIDDLE[k] + INTO[k] * to[0] + ACROSS[k] * to[1] - at for k, at in ((0, x), (1, z)))
        yaw = math.degrees(math.atan2(-dx, -dz))
    return f"{x:.2f} {up} {z:.2f} {yaw:.1f} {pitch}"


REED_IN = [("reed-gatan", reed(17, 9, to=(10, 0), pitch=5)), ("reed-gangen", reed(12.5, 0, OUTWARD, 1)), ("reed-dorren", reed(-4.2, -0.75, to=(-8.6, 0.5), pitch=3))]
REED_OUT = [("reed-ut", reed(-32, -5, to=(-10, 0), pitch=6)), ("reed-ut-nara", reed(-14.5, 0, INWARD, 5))]
REED = REED_IN + REED_OUT
# Från floden. Tornet byter till sin enkla form på 120 m, och dörrbladet på 129.
REED_FAR = [(f"reed-byte-{away}", reed(-away, -8, to=(-10, 0), pitch=3)) for away in (116, 124, 132)]


def reed_on_foot():
    """På dagen ut genom gången och hem igen. `tp` flyger och `key Quote` ställer ner en."""
    return (f"tp {reed(15, 0, OUTWARD)}; key Quote; sleep 1; hold KeyW 2.2; shot fot-1-i-gangen; hold KeyW 1.8; shot fot-2-ute; "
            f"tp {reed(-15, 0, INWARD)}; key Quote; sleep 1; hold KeyW 1.8; shot fot-3-i-gangen; hold KeyW 2.2; shot fot-4-hemma")


def reed_at_night():
    """Utifrån på natten: stängd, knackningen, dörren på väg upp, in till fots och dörren igen bakom en. Sedan inifrån: ingen släpps ut.
    Nyckeln vrids i 1,1 s och dörren går på 2,5 s. Ingen ruta får öppnas före, för då svarar O inte i ett dolt fönster."""
    return (f"tp {reed(-15, 0, INWARD)}; key Quote; sleep 1.5; shot natt-1-stangd; key KeyO; sleep 1.3; shot natt-2-pa-vag; shot natt-3-pa-vag; shot natt-4-pa-vag; "
            f"sleep 1.5; shot natt-5-oppen; hold KeyW 1.9; shot natt-6-inne; tp {reed(-1, -0.6, to=(-8.6, 0.3))}; sleep 1; "
            + "; ".join(f"shot natt-7-gar-igen-{i}" for i in range(8)) + f"; sleep 2; shot natt-8-stangd; tp {reed(-6.2, 0, OUTWARD)}; key Quote; sleep 1; key KeyO; sleep 0.5; shot natt-9-nej")


# ---- Manus ---------------------------------------------------------------------------------------------------------------

def rows(path):
    with open(path, encoding="utf8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def steps(drive):
    return [step.split() for step in drive.split(";") if step.strip()]


def takes(drive):
    """Sekunder från det att staden syns: en sömn tar sin tid, och varje annat steg en halv sekund."""
    return sum(float(s[1]) if s[0].startswith("sleep") else ACTION_S + (float(s[2]) if s[0] == "hold" else 0.0) for s in steps(drive) if s[0] != "wait-online")


def lasts(drive):
    return START_S + takes(drive)


def write(name, head, made):
    with open(HERE / name, "w", encoding="utf8", newline="") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\")
        out.writerow(head)
        out.writerows(made)


def shots(places, wait=1.5):
    return "; ".join(f"tp {at}; sleep {wait}; shot {name}" for name, at in places)


def shots_of(drive):
    """Lägena i ett färdigt manus, i ordning."""
    found, at = [], None
    for step in steps(drive):
        at = " ".join(step[1:]) if step[0] == "tp" else at
        found += [(step[1], at)] if step[0] == "shot" else []
    return found


CAMERAS = rows(HERE.parent / "natten-57/kameror.tsv")


def of(group):
    return [(row["namn"], row["tp"]) for row in CAMERAS if group in row["grupper"].split()]


# ---- Mätningen -----------------------------------------------------------------------------------------------------------

# Ur 56:s plan: tygets fem, katedralen på håll, valven och de ställen där 55 kostade mest. Bort är `himlen`, som inte har något av det nya,
# och `tavlan`, som `galleri-tavlan` ser. Ur 57:s: ett ställe i varje ny gata, och galleriet.
FROM_56 = [place for place in old.CLOTH + old.CHURCH + old.GATES + old.REST if place[0] not in ("himlen", "tavlan")]
FROM_57 = [place for place in of("fart") if place[0].startswith("gata-") or place[0] == "galleri-tavlan"]
MEASURED = FROM_56 + FROM_57 + [("reed-gatan", REED_IN[0][1]), ("reed-ut", REED_OUT[0][1])]


def tour(places):
    return "; ".join(["wait-online", "weather clear", "sleep-sim 10", *[f"tp {at}; sleep {STAY}" for _, at in places], "quit"])


def measuring():
    drive = tour(MEASURED)
    head = ("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE")
    write("matning.tsv", head, [(name, name, "", round(lasts(drive)), drive) for name in ("58", "55")])
    part = lambda place: "56" if place in FROM_56 else "57" if place in FROM_57 else "58"
    write("matkameror.tsv", ("namn", "tp", "plan"), [(*place, part(place)) for place in MEASURED])
    # Bara om något ställe är sämre än 55 (`natt.py`, `blame`): körningarna som säger vilket bygge det kommer från.
    write("vem-spakar.tsv", ("namn", "bygge", "spak"), [("58", "58", ""), ("55", "55", ""), ("56", "56", ""), ("utan-nya", "58", "CATHEDRAL_NO_FRONTS=" + ",".join(NEW)), ("utan-tyg", "58", NO_CLOTH)])
    lap = 2 * lasts(drive) / 60
    print(f"mätning: {len(MEASURED)} kameror, två körningar per varv, {lap:.0f} min per varv, {4 * lap:.0f} min för fyra och {8 * lap:.0f} för åtta")
    # Husens väggar utan rinnmärken bortom 190 m, ur 56:s plan. Är aldrig mätt, och slås på om den ger minst 0,1 ms.
    far = tour([place for place in old.CLOTH + old.CHURCH if place in FROM_56])
    write("glesa.tsv", head, [("tata", "58", "", round(lasts(far)), far), ("glesa", "58", "CATHEDRAL_FAR_WALLS=1", round(lasts(far)), far)])
    print(f"glesa väggar: {4 * 2 * lasts(far) / 60:.0f} min för fyra varv")


# ---- Bilderna ------------------------------------------------------------------------------------------------------------

# Från 1x till 60x och tillbaka: en halv sekund i 10x på vägen, och sedan 60 s av klockan för varje sekund.
def forward(seconds):
    return f"key KeyT; key KeyT; sleep-sim {(seconds - 10 * ACTION_S) / 60 - ACTION_S:.2f}; key KeyT"


def evening(cloth, streets):
    """Från 18:00. Klockan 19:42 allt i lyktljus, 20:18 skymningen, 20:48 lyktorna i Tanners' Slip, 21:00 gallret i Wool Gate, och
    21:10 lyktorna igen. Klockan går 150 s i timmen."""
    lanterns = [("slip", "-256.4 0.97 -189.5 57.8 4"), ("garvarna", "-289.8 0.97 -210.9 14.9 5")]
    gate = "-22 0.95 324 180 11"
    drive = "; ".join([f"wait-online; weather clear; {forward(254)}; sleep 1", shots(old_evening()), shots([("kvall-reed-gatan", REED_IN[0][1]), ("kvall-reed-gangen", REED_IN[1][1])]), shots(cloth), shots(streets)])
    drive += "; " + shots(of("skymning"))
    drive = until(drive, 418)
    drive += "; " + shots([(f"{name}-lyktor-fore", at) for name, at in lanterns], 2) + f"; tp {gate}"
    drive = until(drive, 447)
    drive += "; " + "; ".join(f"sleep 0.5; shot wool-21-{i:02}" for i in range(14))
    drive = until(drive, 475)
    return drive + "; " + shots([(f"{name}-lyktor-efter", at) for name, at in lanterns], 2) + "; quit"


def old_evening():
    return [(f"kvall-{name}", at) for name, at in old.ARCHES[:1] + old.ARCHES[4:5] + old.STREET]


def clock(drive):
    """Hur långt klockan har gått i ett manus, i sekunder vid 1x."""
    pace, gone = 0, 0.0
    for step in steps(drive):
        if step[0] == "wait-online":
            continue
        if step[0] == "key" and step[1] == "KeyT":
            pace = (pace + 1) % 3
        long = float(step[1]) if step[0].startswith("sleep") else ACTION_S
        gone += long * (1, 10, 60)[pace]
    return gone


def until(drive, seconds):
    left = seconds - clock(drive)
    assert left > 0, (seconds, left)
    return f"{drive}; sleep-sim {left:.1f}"


def without_cloth(cloth):
    """Tyget 19:42 utan genomlysning, och när klockan slår 21 dörren i Reed Postern inifrån gången. Tyget syns inte där."""
    drive = f"wait-online; weather clear; {forward(254)}; sleep 1; {shots(cloth)}; tp {reed(-1, -0.6, to=(-8.6, 0.3))}"
    drive = until(drive, 448)
    return drive + "; " + "; ".join(f"shot reed-21-{i:02}" for i in range(16)) + f"; sleep 1; {shots(REED_IN[:2])}; quit"


def pictures():
    plain = lambda places, wait=30, weather="clear", last="": f"wait-online; weather {weather}; sleep-sim {wait}; {shots(places)}; {last}quit"
    held = lambda value: f"{SIZE} " + " ".join(f"{gate}={value}" for gate in GATES)
    cloth = {row["namn"]: row for row in rows(HERE.parent / "natten-tyg/bilder.tsv")}
    for row, (was, now) in itertools.product(cloth.values(), MOVED.items()):
        row["CATHEDRAL_DRIVE"] = row["CATHEDRAL_DRIVE"].replace(f"tp {was};", f"tp {now};")
    style = {f"stil-{row['namn']}": row for row in rows(DATA / "korningar-bildsprak.tsv")}
    always = {row["namn"]: row for row in rows(DATA / "korningar-55.tsv") if row["namn"].startswith("alltid-dag-")}
    church = {f"kyrkan-{row['namn']}": row for row in rows(HERE.parents[1] / "afar/bilder.tsv")}
    others = {**cloth, **style, **church, **{row["namn"]: row for row in rows(DATA / "nacke-nara.tsv")}}
    in_cloth = lambda name: shots_of(cloth[name]["CATHEDRAL_DRIVE"])
    in_always = lambda name: shots_of(always[name]["CATHEDRAL_DRIVE"])
    galleries = [place for place in of("rest") if place[0].startswith("galleri-")]
    lit = in_cloth("tyg-kvall-klattrande")
    # Ropet vid Wool Gate och Harne Gate står i 56:s plan. Knackningen vid Reed Postern går efter dem.
    late = f"wait-online; weather clear; sleep-sim 30; {old.on_foot()}; {reed_at_night()}; quit"
    own = lambda name, day="3": (name, others[name]["stad"], others[name]["kontor"], others[name]["dag"], others[name]["miljo"], others[name]["CATHEDRAL_DRIVE"])
    day = lambda name, town, office, env, drive: (name, town, office, "3", env, drive)
    parts = {1: [
        day("egna-klattrande", "terraces", "high_wick", SIZE, plain(of("egna"))),
        day("gator-klattrande", "terraces", "high_wick", SIZE, plain(of("gator"))),
        day("portar-dag-klattrande", "terraces", "high_wick", SIZE, plain(REED + old.ARCHES + old.FAR + REED_FAR + old.FLICKER + old.STREET, last=f"{reed_on_foot()}; ")),
        day("portar-dag-nere-klattrande", "terraces", "high_wick", held("0"), plain(REED + old.ARCHES + old.FAR + REED_FAR)),
        day("portar-dag-halv-klattrande", "terraces", "high_wick", held("0.5"), plain(REED + old.ARCHES)),
        day("portar-rop-klattrande", "terraces", "snuffing", SIZE, late),
        day("portar-natt-klattrande", "terraces", "snuffing", SIZE, plain(REED + old.ARCHES + old.LEAVES + old.FAR, 75)),
        day("kvall-klattrande", "terraces", "lamplight", SIZE, evening(lit, of("kvall"))),
        day("dag-platt", "level", "high_wick", SIZE, plain(REED + old.ARCHES + old.STREET + galleries + [p for p in FROM_57 if p[0].startswith("gata-")] + in_always("alltid-dag-platt"), last=f"{reed_on_foot()}; ")),
        day("portar-dag-nere-platt", "level", "high_wick", held("0"), plain(REED + old.ARCHES[1:2] + old.ARCHES[5:6])),
        day("portar-dag-halv-platt", "level", "high_wick", held("0.5"), plain(REED)),
        day("portar-rop-platt", "level", "snuffing", SIZE, late),
        day("portar-natt-platt", "level", "snuffing", SIZE, plain(REED + old.ARCHES + old.LEAVES, 75)),
        day("rest-klattrande", "terraces", "high_wick", SIZE, plain(of("rest") + in_always("alltid-dag-klattrande"))),
        day("byte-klattrande", "terraces", "high_wick", SIZE, plain(of("byte"))),
        day("regn-klattrande", "terraces", "high_wick", SIZE, plain(of("regn") + in_cloth("tyg-regn-klattrande") + REED[:2] + REED[3:4], 60, "rain 0.8")),
        day("eftermiddag-klattrande", "terraces", "waning", SIZE, plain(in_cloth("tyg-eftermiddag-klattrande") + of("eftermiddag"), 70)),
        own("tyg-eftermiddag-klattrande-fore"),
        day("folk-klattrande", "terraces", "high_wick", CROWD, plain(of("folk") + REED[:1], 90)),
        own("stil-dag"), own("stil-dimma"), own("stil-regn"), own("stil-tangenter"), own("kyrkan-dag-grov"), own("kyrkan-dag-fin"),
    ], 2: [
        own("tyg-middag-klattrande"), own("tyg-middag-klattrande-fore"),
        day("tyg-kvall-klattrande-fore", "terraces", "lamplight", f"{SIZE} {NO_CLOTH}", without_cloth(lit)),
        own("tyg-eftermiddag-klattrande-03"), own("tyg-eftermiddag-klattrande-055"),
        own("stil-kvall"), own("stil-natt"), own("stil-duggregn"), own("stil-storlek-1280x720"), own("stil-storlek-2560x1440"),
        own("kyrkan-morgon-grov"), own("kyrkan-morgon-fin"), own("kyrkan-kvall-grov"), own("kyrkan-kvall-fin"),
        own("tyg-fanor-klattrande"), own("tyg-fanor-klattrande-fore"), own("tyg-eftermiddag-platt"), own("nacke-nara"),
    ], 3: [
        own("kyrkan-platt-grov"), own("kyrkan-platt-fin"), own("tyg-mulet-klattrande"), own("tyg-mulet-klattrande-fore"), own("tyg-regn-klattrande-fore"),
        *[own(name) for name in style if name.startswith("stil-fart-")],
    ]}
    out, same, taken, clock_s, many, nr = [], [], {}, 0, 0, 0
    for part, made in parts.items():
        began, before = clock_s, many
        for name, town, office, date, env, drive in made:
            nr += 1
            # På kvällen går ljuset vidare under körningen, och i stilarnas rader byter en tangent bilden: där är inget läge det andra likt.
            drive, gone = (drive, []) if office == "lamplight" or name.startswith("stil-") else once(name, (town, office, date, env, steps(drive)[1][1]), drive, taken)
            same += gone
            names = [step[1] for step in steps(drive) if step[0] == "shot"]
            assert len(names) == len(set(names)), (name, [n for n in names if names.count(n) > 1])
            clock_s, many = clock_s + lasts(drive), many + len(names)
            out.append((nr, part, name, town, office, date, env, len(names), round(lasts(drive)), drive))
            print(f"{part} {nr:3} {name:34} {len(names):3} bilder  {lasts(drive) / 60:4.1f} min   summa {many:3} bilder, {clock_s / 60:4.0f} min")
        print(f"del {part}: {many - before} bilder, {(clock_s - began) / 60:.0f} min")
    write("bilder.tsv", ("nr", "del", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), out)
    write("samma.tsv", ("bilden", "finns_som", "tp"), same)
    print(f"{len(same)} bilder tas inte, för samma läge i samma ljus finns redan")


def once(name, light, drive, taken):
    """Manuset utan de bilder som en tidigare rad redan har från samma läge, i samma stad och ljus. Bara `tp; sleep; shot` tas bort."""
    parts, kept, gone, k = [part.strip() for part in drive.split(";")], [], [], 0
    fixed = lambda i: i + 2 < len(parts) and parts[i].startswith("tp ") and parts[i + 1].startswith("sleep ") and parts[i + 2].startswith("shot ")
    alone = lambda i: i + 3 >= len(parts) or parts[i + 3].startswith("tp ") or parts[i + 3] == "quit"
    while k < len(parts):
        if fixed(k) and alone(k):
            key = (light, tuple(float(n) for n in parts[k][3:].split()))
            if key in taken:
                gone.append((f"{name}/{parts[k + 2][5:]}", taken[key], parts[k][3:]))
                k += 3
                continue
            taken[key] = f"{name}/{parts[k + 2][5:]}"
            kept += parts[k:k + 3]
            k += 3
        else:
            kept.append(parts[k])
            k += 1
    return "; ".join(kept), gone


if __name__ == "__main__":
    measuring()
    pictures()
