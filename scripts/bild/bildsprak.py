#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Körningarna som prövar Målad kalk och Blyglas i spelet, och läsningen av deras loggar.

    uv run scripts/bild/bildsprak.py                    # skriver indata/korningar-bildsprak.tsv
    uv run scripts/bild/bildsprak.py --lista            # skriver bara ut hur många bilder det blir
    uv run scripts/bild/bildsprak.py --logg SESSION...  # stilbytena och felen i körda sessioner

Kolumnerna är desamma som i `korningar.tsv`. Varje kamera tas i Original, kalk och glas direkt efter varandra (`-o`, `-k`, `-g`),
och tredje trycket ger Original igen. Frågorna till bilderna står i `features/implemented/bildsprak_malad_kalk_och_blyglas.md`.
"""
import csv
import json
import math
import re
import sys
from pathlib import Path

OUT = Path(__file__).parent / "indata" / "korningar-bildsprak.tsv"
SWAP = "key Semicolon"

# De sex ur specens tabell, med filmrutans nummer, och några platser ur 55.
VIEWS = {
    "075-marknaden": "-16.610 1.010 252.658 205.098 15.531",
    "215-granden": "60.507 0.995 125.589 -22.898 28.411",
    "362-stallningen": "28.126 27.819 116.107 19.615 23.415",
    "495-over-taken": "54.386 30.815 211.430 19.276 2.544",
    "637-kvallsljus": "-19.900 1.350 145.500 -22.500 26.000",
    "818-mansken": "-13.914 1.090 295.033 215.429 41.387",
    "torget": "17 1 273 59.2 1",
    "crookneck": "180.0 0.90 36.7 57.7 6",
    "cut-norr": "-212.0 0.90 178.0 2 6",
    "tornet": "-46 55.35 72 90 -10",
    "granden-vaggen": "60.51 0.95 125.59 -80 5",
    "krogen": "-231.1 1.6 -334.4 -170 -16",
    "langbordet": "-236.2 0.91 -329 -90 -4",
}


def three(name, stand, settle=1.5):
    """`stand` görs om före varje bild när den är en människa, som går medan man byter."""
    walks = stand.startswith("frame")
    words = [stand, f"sleep {settle}"]
    for turn, style in enumerate("okg"):
        if turn:
            words += [SWAP, stand if walks else "sleep 0.5"]
        words.append(f"shot {name}-{style}")
    return [*words, SWAP]


def views(*names):
    return [word for name in names for word in three(name, f"tp {VIEWS[name]}")]


def along_the_wall():
    """Sex halva steg längs gränden med blicken i högra väggen, först i kalk och sedan i glas."""
    x, _, z, yaw, _ = map(float, VIEWS["215-granden"].split())
    ahead = math.radians(yaw)
    steps = [f"tp {x - math.sin(ahead) * s / 2:.2f} 0.95 {z - math.cos(ahead) * s / 2:.2f} -80 5" for s in range(6)]
    words = []
    for style in "kg":
        words.append(SWAP)
        for number, step in enumerate(steps):
            words += [step, "sleep 1", f"shot vagg-{number}-{style}"]
    return [*words, SWAP]


def the_keys():
    """Specens tangentprov: tre byten och inte fler, fast Ö trycks åtta gånger och hålls en."""
    market, roofs = VIEWS["075-marknaden"], VIEWS["362-stallningen"]
    text = f"""tp {market}; sleep 2; shot stil-0; {SWAP}; sleep 1; shot stil-1; hold Semicolon 2; sleep 1; shot stil-2;
        tp {roofs}; sleep 2; shot stil-tak; tp {market}; {SWAP}; sleep 1; shot stil-3;
        key Enter; type öl Örebro; {SWAP}; shot stil-chatt; key Escape;
        key Escape; {SWAP}; shot stil-meny; key Escape; key KeyM; {SWAP}; shot stil-karta; key KeyM;
        key KeyI; {SWAP}; shot stil-fickor; key KeyI; key KeyJ; {SWAP}; shot stil-journal; key KeyJ;
        key BracketLeft; key Quote; key Quote; sleep 1; shot stil-efter"""
    return [word.strip() for word in text.split(";")]


def measured():
    words = []
    for name in ("075-marknaden", "215-granden", "362-stallningen", "torget", "tornet", "krogen"):
        words += [f"tp {VIEWS[name]}", "sleep 14", SWAP, "sleep 14", SWAP, "sleep 14", SWAP]
    return words


def runs():
    dry = ["weather clear", "sleep-sim 10"]
    size = "CATHEDRAL_DRIVE_RES=1920x1080"
    people = three("ilse", "frame Ilse 1.2", 0.2) + three("lise-copp", "frame fl5cp 1.2", 0.2)
    day = views("075-marknaden", "215-granden", "362-stallningen", "torget", "crookneck", "cut-norr", "krogen", "langbordet")
    yield "a-stil", "tangenter", "high_wick", size, dry + the_keys()
    yield "a-stil", "dag", "high_wick", size, dry + day + people + along_the_wall()
    yield "a-stil", "kvall", "lamplight", size, ["weather broken", "sleep-sim 10", *views("495-over-taken", "637-kvallsljus", "torget")]
    yield "a-stil", "natt", "snuffing", size, dry + views("818-mansken", "torget", "langbordet")
    # Dimman och regnet i stilarna kom efter 55: på ett bygge utan dem visar raderna det gamla.
    yield "b-vader", "regn", "high_wick", size, ["weather rain 0.7", "sleep-sim 60", *views("075-marknaden", "215-granden", "granden-vaggen", "637-kvallsljus", "torget", "495-over-taken")]
    yield "b-vader", "duggregn", "high_wick", size, ["weather drizzle 0.2", "sleep-sim 60", *views("075-marknaden", "granden-vaggen", "torget")]
    yield "b-vader", "dimma", "high_wick", size, ["weather fog", "sleep-sim 60", *views("075-marknaden", "215-granden", "torget", "crookneck", "495-over-taken", "tornet")]
    for wide in ("1280x720", "2560x1440"):
        yield "c-storlek", f"storlek-{wide}", "high_wick", f"CATHEDRAL_DRIVE_RES={wide}", dry + views("075-marknaden", "362-stallningen")
    for turn in (1, 2):
        for wide in ("1280x720", "2560x1440"):
            yield "d-fart", f"fart-{wide}-{turn}", "high_wick", f"CATHEDRAL_PERF=1 CATHEDRAL_DRIVE_RES={wide}", dry + measured()


FAULT = re.compile(r"Shader (?:processing|translation) error|Validation Error|panicked at|(?:[Ff]ailed to|Unable to) load.*(?:art_style|vitraux)")


def read(sessions):
    for session in sessions:
        path = Path(session)
        log = path / "logs.jsonl" if path.is_dir() else path
        said = [json.loads(line).get("message", "") for line in log.read_text(encoding="utf8").splitlines() if line.strip()]
        styles = [line.removeprefix("Art style: ") for line in said if line.startswith("Art style: ")]
        faults = [line for line in said if FAULT.search(line)]
        print(f"{session}: {len(styles)} byten: {', '.join(styles[:3])}{' …' if len(styles) > 3 else ''}")
        if any(line.startswith("[drive]") and "stil-efter" in line for line in said):
            print("  tangentprovet:", "rätt" if styles == ["Målad kalk", "Blyglas", "Original"] else f"FEL: {styles}")
        for fault in faults:
            print("  FEL:", fault[:300])


def main():
    if "--logg" in sys.argv:
        return read(sys.argv[sys.argv.index("--logg") + 1 :])
    made = []
    for job, name, office, env, words in runs():
        text = "; ".join(["wait-online", *words, "quit"])
        limit = 900
        made.append((f"bildsprak-{job}", name, "terraces", limit, office, 3, f"CATHEDRAL_EXTRA_NPCS=0 {env}", text))
        told = sum(float(t) for t in re.findall(r"\bsleep(?:-sim)? ([\d.]+)", text)) + 0.5 * text.count(";")
        print(f"{job:10} {name:20} {office:10} {text.count('; shot '):3} bilder  {told:4.0f} s")
        assert told < limit * 0.8, name
    if "--lista" not in sys.argv:
        with open(OUT, "w", encoding="utf8", newline="") as file:
            out = csv.writer(file, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\")
            out.writerow(("jobb", "namn", "stad", "tak_s", "kontor", "dag", "miljo", "CATHEDRAL_DRIVE"))
            out.writerows(made)


if __name__ == "__main__":
    main()
