#!/usr/bin/env python3
"""Gör raderna till natten för bygge 60: `matning.tsv` och `lykta.tsv` med `matkameror.tsv`, och `bilder.tsv` i den ordning de ska tas.

    python3 scripts/bild/natten-60/rader.py

Allt är redan gjort och incheckat: skriptet behövs bara om något ska ändras. Verktygen är natten-58:s.
"""
import importlib.util
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("natten58", HERE.parent / "natten-58/rader.py")
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)
old.HERE = HERE  # dit `old.write` skriver

SIZE, CROWD, shots, forward, until = old.SIZE, old.CROWD, old.shots, old.forward, old.until
TALL = "CATHEDRAL_EXTRA_NPCS=0 CATHEDRAL_DRIVE_RES=1920x1080"
HEAD = ("namn", "bygge", "spak", "kontor", "sekunder", "CATHEDRAL_DRIVE")

# ---- Ställena ------------------------------------------------------------------------------------------------------------

STONE = "-207.35 0.91 22.86 90 -62"  # där den som svarar står, med brädet under sig
LANE = "-126.3 0.91 -306 -20 -10"  # gränden norr om Saint Maren, den mörkaste nära en kyrka
MARKET = "-17.4 0.95 262 0 -4"
SHOP = "-193.5 1.1 44.3 35"  # pantbankens butik
# Uträknade efter platserna i `round/players.rs` och `round/ox_room.rs`, och inte prövade.
OX = "-234.9 1.5 -328.2 -10 -11"  # rummet på The Hungry Ox, över huvudet på dem som sitter: bandet står framför luckan med ansiktet hitåt
OX_LANE = "-233.85 0.9 -323.31 0 -1.5"  # bandet genom fönstren, från gränden
COLM = "-6 0.95 245.5 -6 -5"  # Colm Sedge i luckan mellan dem som lyssnar, med pojken som dansar till höger
CHAMBER = "-230.54 4.81 -331.28 -168 -11"  # kammaren över krogrummet, från dörren
WINDOW = "-220.91 0.91 -332.52 104 28"  # dess fönster, från The Cut
BELL = "26.4 0.95 -171.6 157 -4"  # Colm vid Bell and Ladle på kvällen
# Så länge går det innan de är på plats. Varje körning börjar med att alla går hemifrån, och ingen går fortare för att klockan gör det.
# Prövat med `cathedral-headless --fake --weather clear --watch-clock --trace-work`, dag 3: raderna `[music]` säger när en låt börjar.
RAIL = "31 54 82.2 180 -18"  # räcket där man vaknar som korp, ur features/implemented/korpdrommen.md
BAND = {"terraces": 485, "level": 668}  # alla fyra börjar på en låt efter 477 och 664 sekunder
WHEEL = {"terraces": 300, "level": 342}  # Colm, pojken och två som lyssnar

MEASURED = [  # mitt på dagen, 60 mot 59. De sista är där något är nytt
    ("wickmarket", MARKET), ("cut-bell", "-215.5 0.91 -166 180 7"), ("cut-mitt", "-212.9 0.91 150 180 3"), ("hojden", "0 40 330 0 -4"),
    ("gradine", "2 0.9 173 180 -10"), ("tornet", "-46 55.35 72 90 -10"), ("valv-stone", "331 0.95 95 -90 -14"), ("cut-syd", "-212.9 0.91 97.1 180 3"),
    ("bradet", STONE), ("vevliran", COLM), ("oxen-inne", OX), ("oxen-granden", OX_LANE), ("kammarens-fonster", WINDOW),
]
DARK = [("lykta-wickmarket", MARKET), ("lykta-granden", LANE), ("lykta-butiken", SHOP), ("lykta-oxen", OX), ("lykta-bradet", STONE), ("lykta-kammaren", CHAMBER)]


def measuring():
    """Tre mätningar. `matning.tsv`: 60 mot 59 klockan 12. `lykta.tsv`: bara 60, efter klockan nio på kvällen, med lyktan i bältet, tänd med
    skuggor och tänd utan, och med kartan uppe. `drommen.tsv`: bara 60, räcket vaken och i drömmen, raset och varvet med flocken."""
    drive = old.tour(MEASURED)
    old.write("matning.tsv", HEAD, [(name, name, "", "high_wick", round(old.lasts(drive)), drive) for name in ("60", "59")])
    dark = "; ".join(["wait-online", "weather clear", forward(150), *[f"tp {at}; sleep 12; lantern lit; sleep 12; lantern away; key KeyM; sleep 12; key KeyM" for _, at in DARK], "quit"])
    old.write("lykta.tsv", HEAD, [(name, "60", lever, "snuffing", round(old.lasts(dark)), dark) for name, lever in (("skuggor", ""), ("utan-skuggor", "CATHEDRAL_LANTERN_SHADOWS=0"))])
    old.write("matkameror.tsv", ("namn", "tp", "plan"), [(*place, "60") for place in MEASURED] + [(*place, "lyktan") for place in DARK])
    asleep = f"wait-online; weather clear; tp {RAIL}; sleep 24; dream; sleep 24; dream fly shores; sleep 45; key Escape; sleep 4; dream; sleep 4; dream fly flock; sleep 90; quit"
    old.write("drommen.tsv", HEAD, [("drommen", "60", "", "high_wick", round(old.lasts(asleep)), asleep)])
    for name, drive, runs, laps in (("60 mot 59", drive, 2, 4), ("lyktan", dark, 2, 3), ("drömmen", asleep, 1, 3)):
        print(f"{name}: {runs * old.lasts(drive) / 60:.1f} min per varv, {runs * laps * old.lasts(drive) / 60:.0f} min för {laps}")


# ---- Bilderna ------------------------------------------------------------------------------------------------------------

def play():
    """Kvarnspelet på dagen: gatans parti, handen, ett drag, någon som svarar, och vem det är."""
    return (f"wait-online; weather clear; sleep-sim 300; tp {STONE}; sleep 1.5; shot bradet-gatans-parti; stone middle; sleep 1; shot bradet-mitten; hold KeyE 2; sleep 1; shot bradet-sopat; "
            f"stone D6; sleep 1; shot bradet-ringen; key KeyE; sleep 1; tp {STONE}; sleep 1; shot bradet-lagd; stone A7; key KeyE; sleep 1; shot bradet-inte-din-tur; "
            f"tp -207.35 7 40 0 -28; sleep-sim 12; shot bradet-svarar-1; sleep-sim 8; shot bradet-svarar-2; sleep-sim 8; shot bradet-svarar-3; sleep-sim 50; tp {STONE}; sleep 1.5; shot bradet-svarat; "
            f"stone D6; key KeyE; sleep 0.5; shot bradet-lyft; key KeyM; sleep 1.5; shot bradet-med-kartan; key KeyM; sleep 1.5; shot bradet-efter-kartan; quit")


def map_by_day():
    """Kartan: upp, ett finger, en fråga, den andres arm och ett löfte. Skriptet i `.claude/rules/CATHEDRAL_DRIVE.md`, med den andre från flera håll."""
    return ("wait-online; weather clear; frame Ilse 1.7; shot karta-utan; key KeyM; sleep 0.5; shot karta-pa-vag; sleep 1; shot karta-uppe; map point The Tallage; sleep 1; shot karta-finger; map lift; "
            "key Enter; type Where is the Bellstand?; key Enter; sleep 8; shot karta-svar; map point The Wickmarket; key Enter; type Will you meet me here now?; key Enter; sleep 8; shot karta-lofte; "
            "key KeyM; sleep 1; shot karta-borta; "
            f"tp {MARKET}; key KeyM; sleep 1.5; shot karta-wickmarket; hold KeyW 2; shot karta-gar; key KeyM; sleep 1; frame bnrse 1.9; key KeyM; map point The Cut; sleep 1; shot karta-rohese; "
            "key Enter; type Where is the Tallage?; key Enter; sleep 8; shot karta-rohese-svar; quit")


def map_at_night():
    return (f"wait-online; weather clear; {forward(225)}; sleep 1; tp {MARKET}; key KeyM; sleep 1.5; shot karta-kvall; key KeyM; sleep 1; tp {LANE}; key KeyM; sleep 1.5; shot karta-morker; key KeyM; sleep 1; "
            "lantern lit; sleep 4; shot karta-lykta-hand; key KeyM; sleep 1.5; shot karta-lykta-nere; key KeyM; sleep 1.5; shot karta-lykta-igen; quit")


def lantern():
    """Raderna 1 till 5 i `features/implemented/egen_lykta.md`, och lyktan bredvid brädet. Klockan är 22:12."""
    walk = "; ".join(f"hold KeyW 0.5; shot lykta-gar-{k}" for k in range(1, 7))
    return (f"wait-online; weather clear; key KeyT; key KeyT; sleep-sim 2.5; key KeyT; tp {LANE}; key Quote; sleep 1.5; shot lykta-utan; lantern up; sleep 1; shot lykta-slackt; lantern lit; sleep 4; shot lykta-hand; "
            "lantern down; sleep 2; shot lykta-nere; lantern up; sleep 1; hold KeyW 0.5; "
            f"{walk}; sleep 2; shot lykta-star; lantern away; sleep 1; shot lykta-baltet; tp {MARKET}; lantern lit; sleep 4; shot lykta-wickmarket; "
            f"frame Ilse 2.6; sleep 0.3; shot lykta-ansikte-1; frame Ilse 1.6 30; sleep 0.3; shot lykta-ansikte-2; frame Ilse 6; sleep 0.3; shot lykta-ansikte-3; "
            f"tp {SHOP}; key Quote; sleep 3; shot lykta-butiken; tp {STONE}; sleep 2; shot lykta-bradet-hand; stone B6; key KeyE; sleep 1.5; tp {STONE}; sleep 1.5; shot lykta-bradet-nere; "
            f"tp {LANE}; lantern lit; weather fog; sleep 6; shot lykta-dimma; weather rain 0.7; sleep 6; shot lykta-regn; lantern down; sleep 2; shot lykta-regn-nere; quit")


def styles():
    """Gränden och ansiktet i alla tre stilar: Semicolon byter."""
    one = lambda name: f"shot lykta-{name}-hand; lantern down; sleep 2; shot lykta-{name}-nere; lantern up; sleep 2"
    return (f"wait-online; weather clear; key KeyT; key KeyT; sleep-sim 2.5; key KeyT; tp {LANE}; lantern lit; sleep 4; {one('stil-1')}; key Semicolon; sleep 3; {one('stil-2')}; key Semicolon; sleep 3; {one('stil-3')}; "
            f"tp {MARKET}; sleep 3; shot lykta-stil-3-wickmarket; key KeyM; sleep 1.5; shot karta-stil-3; key KeyM; key Semicolon; key Semicolon; sleep 3; shot lykta-stil-2-wickmarket; key KeyM; sleep 1.5; shot karta-stil-2; quit")


def band(town):
    """Bandet på The Hungry Ox en stund efter nio: alla fyra, var och en på nära håll, och i rörelse. Sist Colm Sedge vid sin kvällsplats."""
    players = (("p009j", "fiolen"), ("p009o", "flojten"), ("p009h", "gittern"), ("p009i", "tamburinen"))
    near = "; ".join(f"frame {who} 1.9 {side}; sleep 0.6; shot band-{name}-{side}" for who, name in players for side in (10, 70))
    moves = "; ".join(f"shot band-rorelse-{k}" for k in range(1, 7))
    return (f"wait-online; weather clear; sleep-sim {BAND[town]}; tp {OX}; sleep 1.5; {moves}; {near}; tp {OX_LANE}; sleep 1.5; shot band-granden; "
            f"tp {BELL}; sleep 1.5; shot vevliran-kvall-1; sleep 0.4; shot vevliran-kvall-2; frame p009k 1.9 20; sleep 0.5; shot vevliran-kvall-nara; quit")


def wheel(town):
    """Colm Sedge på Wickmarket mitt på dagen, med Tobin som dansar och de som lyssnar."""
    return (f"wait-online; weather clear; sleep-sim {WHEEL[town]}; tp {COLM}; sleep 1.5; {'; '.join(f'shot vevliran-{k}' for k in range(1, 7))}; frame p009k 1.9 20; sleep 0.5; shot vevliran-nara-1; frame p009k 1.6 -40; sleep 0.5; shot vevliran-nara-2; "
            "frame p009l 2.4 -20; sleep 0.3; shot dansar-1; frame p009l 2.4 -70; sleep 0.3; shot dansar-2; tp -12 0.95 252 -28 -3; sleep 1.5; shot vevliran-fran-torget; quit")


def room(more):
    """Kammaren: uppför trappan, dagen, kvällen med lyktan, en natts sömn och morgonen. Raderna är ur `.claude/rules/CATHEDRAL_DRIVE.md`."""
    at = lambda where, name, wait=1: f"tp {where}; key Quote; sleep {wait}; shot {name}"
    day = [("-238.28 0.91 -348.67 -85", "rum-trappan"), ("-236.01 4.81 -342.85 -175 -2", "rum-korridoren"), ("-233.76 4.81 -332.60 -97 -2", "rum-roda-dorren"), ("-232.09 4.81 -332.95 -179", "rum-licensen")]
    within = [(CHAMBER, "rum-dag"), ("-229.80 4.81 -328.03 114 -38", "rum-sangen"), ("-230.22 4.81 -330.00 97 -41", "rum-kistan"), ("-228.99 4.81 -328.50 -85 -28", "rum-bordet"), ("-229.21 4.81 -329.89 -124 -44", "rum-linnet")]
    steps = ["wait-online; weather clear; room let; room licence; room linen; sleep 2", *[at(*place) for place in day],
             "tp -231.10 4.81 -333.09 -175 -12; key Quote; sleep 1; key KeyO; sleep 2; shot rum-oppen-dorr", *[at(*place) for place in within], f"tp {WINDOW}; sleep 1; shot rum-fonstret-dag",
             "tp -238.28 0.91 -348.67 -85; key Quote; sleep 1; hold KeyW 2; shot rum-till-fots-1; hold KeyW 2; shot rum-till-fots-2", forward(1780), f"tp {WINDOW}; sleep 1.5; shot rum-fonstret-kvall", at(CHAMBER, "rum-kvall"),
             "lantern lit; sleep 4; shot rum-lykta-hand; lantern down; sleep 2; shot rum-lykta-nere; lantern up; sleep 1", "tp -229.80 4.81 -328.03 114 -38; key Quote; sleep 1; key KeyP; sleep 3; shot rum-pa-kudden; "
             # Första natten drömmer man alltid. Esc väcker, och samma natt drömmer man inte en gång till.
             "key KeyP; sleep 9; shot rum-drommen; key Escape; sleep 3; shot rum-rycker-till; key KeyP; sleep 20; shot rum-morgon"]
    if more:
        steps.append("hold KeyW 0.5; sleep 2; shot rum-uppe; room late 2.5; tp -231.10 4.81 -333.09 -175 -12; key Quote; sleep 2; shot rum-krita")
    return "; ".join([*steps, "quit"])


def dream():
    """Korpdrömmen: räcket där man vaknar som korp, kilen, tornet som rasar, vägen till boet, och flocken in i rosfönstret. Korpen flyger själv."""
    falls = "; ".join(f"shot drom-ras-{k:02}; sleep 1" for k in range(1, 15))
    flock = "; ".join(f"shot drom-rosen-{k:02}; sleep 1" for k in range(1, 15))
    return (f"wait-online; weather clear; dream; sleep 5; shot drom-racket; dream fly shores; sleep 12; shot drom-kilen; sleep 6; {falls}; key Escape; sleep 4; shot drom-vaken-esc; "
            "dream; sleep 4; dream fly nest; " + "; ".join(f"sleep 15; shot drom-boet-{k}" for k in range(1, 6)) + "; key Escape; sleep 4; "
            f"dream; sleep 4; dream fly flock; sleep 30; shot drom-flocken-1; sleep 30; shot drom-flocken-2; sleep 40; {flock}; sleep 8; shot drom-vaken-slagen; "
            "dream; sleep 4; dream fly window; sleep 30; shot drom-fonstret; quit")


def sleepers():
    """De fyra som sover på loftet, strax efter klockan två. Rummen ligger på fel sida om stängda dörrar, så kameran står i dem."""
    return ("wait-online; weather clear; sleep-sim 240; tp -230.77 4.81 -340.89 -135 -34; sleep 1.5; shot rum-gude; frame p001f 1.4 30; sleep 0.5; shot rum-lise; frame p001d 1.4 30; sleep 0.5; shot rum-rohese; "
            "frame p001m 1.4 30; sleep 0.5; shot rum-jonet; quit")


def pictures():
    made = {
        1: [
            ("bradet-klattrande", "terraces", "dayspring", TALL, play()),
            ("kartan-klattrande", "terraces", "high_wick", TALL, map_by_day()),
            ("kartan-kvall-klattrande", "terraces", "lamplight", TALL, map_at_night()),
            ("lyktan-klattrande", "terraces", "snuffing", TALL, lantern()),
            ("bandet-klattrande", "terraces", "lamplight", TALL, band("terraces")),
            ("vevliran-klattrande", "terraces", "high_wick", TALL, wheel("terraces")),
            ("rummet-klattrande", "terraces", "dayspring", TALL, room(True)),
            ("rummet-sovande", "terraces", "watch", TALL, sleepers()),
            ("drommen-klattrande", "terraces", "dayspring", TALL, dream()),
        ],
        2: [
            ("lyktan-stilar", "terraces", "snuffing", TALL, styles()),
            ("bradet-platt", "level", "dayspring", TALL, play()),
            ("lyktan-platt", "level", "snuffing", TALL, lantern()),
            ("bandet-platt", "level", "lamplight", TALL, band("level")),
            ("vevliran-platt", "level", "high_wick", TALL, wheel("level")),
            ("rummet-platt", "level", "dayspring", TALL, room(False)),
            ("drommen-platt", "level", "dayspring", TALL, dream()),
            ("lyktan-utan-skuggor", "terraces", "snuffing", f"{TALL} CATHEDRAL_LANTERN_SHADOWS=0", lantern()),
        ],
    }
    out, clock_s, many, nr = [], 0, 0, 0
    for part, runs in made.items():
        began, before = clock_s, many
        for name, town, office, env, drive in runs:
            nr += 1
            names = [step[1] for step in old.steps(drive) if step[0] == "shot"]
            assert len(names) == len(set(names)), (name, [n for n in names if names.count(n) > 1])
            clock_s, many = clock_s + old.lasts(drive), many + len(names)
            out.append((nr, part, name, town, office, "3", env, len(names), round(old.lasts(drive)), drive))
            print(f"{part} {nr:3} {name:34} {len(names):3} bilder  {old.lasts(drive) / 60:4.1f} min   summa {many:3} bilder, {clock_s / 60:4.0f} min")
        print(f"del {part}: {many - before} bilder, {(clock_s - began) / 60:.0f} min")
    old.write("bilder.tsv", ("nr", "del", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), out)


if __name__ == "__main__":
    measuring()
    pictures()
